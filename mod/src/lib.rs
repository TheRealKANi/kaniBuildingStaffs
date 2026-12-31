//! KANi Building Staffs: byggestave (history/design.md).

pub mod guard;
pub mod i18n;
pub mod manual;
pub mod place;
pub mod preview;
pub mod staff;

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use mod_api::{
    ClientHost, ClientModifiers, ClientTickPreEvent, Hand, KeyConflictContext, KeyRegistration, SubmitCustomGeometryEvent, Command, CommandSource, Flow, HostSide, InteractionResult, ItemKey, ItemPart, PlayerLoggedOutEvent, RegisterCommandsEvent, Registrar,
    RegistrationContext, RunModCommandEvent, ServerHost, ServerTickEvent, ServerTickPhase, Text, UseOnEvent,
};

use staff::Tier;

#[derive(Default)]
struct Staffs;

static ITEMS: OnceLock<HashMap<ItemKey, Tier>> = OnceLock::new();
static LEVELER: OnceLock<ItemKey> = OnceLock::new();

/// Id'et på nivelleringsstaven (kun kreativ, fjerner i stedet for at sætte).
pub const LEVELER_ID: &str = "kani_building_staffs:creative_leveling_staff";

/// Er itemet nivelleringsstaven?
pub fn is_leveler(key: ItemKey) -> bool {
    LEVELER.get() == Some(&key)
}
static LANGS: Mutex<Option<HashMap<u128, i18n::Lang>>> = Mutex::new(None);

/// Stavens niveau ud fra itemet, eller `None` for alt andet.
pub fn tier_of(key: ItemKey) -> Option<Tier> {
    ITEMS.get()?.get(&key).copied()
}

/// Spillerens sprog: tagget `kani_lang.*` (fælles for KANi-mods, se `i18n`), ellers engelsk.
pub(crate) fn lang_of(host: &dyn ServerHost, player: u128) -> i18n::Lang {
    let l = host.player(player).and_then(|p| p.entity().tags(host)).and_then(|t| i18n::Lang::from_tags(&t)).unwrap_or_default();
    if let Ok(mut g) = LANGS.lock() {
        g.get_or_insert_with(HashMap::new).insert(player, l);
    }
    l
}

/// Tal spillerens sprog resten af denne handling.
pub(crate) fn speak(host: &dyn ServerHost, player: u128) {
    i18n::set(lang_of(host, player));
}

/// `/kani language <english/dansk>` (fælles for KANi-mods): sæt spillerens tag.
fn set_language(host: &mut dyn ServerHost, player: u128, word: &str) -> Result<String, String> {
    let lang = i18n::Lang::parse(word).ok_or_else(|| tr!("{word}: english or dansk", "{word}: english eller dansk"))?;
    let p = host.player(player).ok_or_else(|| tr!("only a player", "kun en spiller"))?;
    let e = p.entity();
    for t in e.tags(&*host).unwrap_or_default().into_iter().filter(|t| t.starts_with(i18n::TAG_PREFIX)) {
        e.remove_tag(host, &t);
    }
    e.add_tag(host, &lang.tag());
    i18n::set(lang);
    Ok(tr!("Language: English (all KANi mods)", "Sprog: dansk (alle KANi-mods)"))
}

const COMMANDS: &[&str] = &["kbs undo", "kbs manual [page:word]"];
/// Ctrl+Z (kan ændres under Indstillinger > Styring): fortryd med en stav i hånden.
const UNDO_KEY: &str = "undo";
/// Kontrol-tasten i GLFW's modifier-bits (shift 1, control 2, alt 4).
const CTRL: u32 = 2;

/// `/kbs manual [kapitel]`: vanilla-dialogen, ellers teksten i chatten.
fn open_manual(host: &mut dyn ServerHost, player: u128, page: &str) -> Result<Vec<String>, String> {
    if page != "index" && !manual::chapters().iter().any(|c| c.id == page) {
        let ids: Vec<&str> = manual::chapters().iter().map(|c| c.id).collect();
        return Err(tr!("no chapter {page} ({})", "intet kapitel {page} ({})", ids.join(", ")));
    }
    let Some(p) = host.player(player) else { return Ok(Vec::new()) };
    if let Some(d) = manual::dialog(page)
        && p.show_dialog(host, &d)
    {
        return Ok(Vec::new());
    }
    Ok(manual::chat_lines(page))
}

/// Er der en stav i en af den lokale spillers hænder?
fn holding_staff(host: &dyn ClientHost) -> bool {
    Hand::BOTH.iter().any(|h| host.local_held_stack(*h).is_some_and(|s| tier_of(s.item()).is_some() || is_leveler(s.item())))
}
const LANGUAGE_USAGE: &str = "kani language <language:word>";

struct StaffItem(Tier);
struct LevelerItem;

#[mod_api::horizon_part]
impl ItemPart for LevelerItem {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        place::level_on(host, event.player, event.pos, event.face)
    }
}

#[mod_api::horizon_part]
impl ItemPart for StaffItem {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        // klienten gør intet; serveren afgør alt
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        place::use_on(host, event.player, event.hand, self.0, event.pos, event.face)
    }
}

#[mod_api::horizon_mod]
impl mod_api::Hooks for Staffs {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let mut map = HashMap::new();
        for t in Tier::ALL {
            let key = r.item_key(&t.item_id());
            map.insert(key, t);
            r.item_part(key, StaffItem(t));
        }
        let _ = ITEMS.set(map);
        let lev = r.item_key(LEVELER_ID);
        let _ = LEVELER.set(lev);
        r.item_part(lev, LevelerItem);
        r.register_key_mapping(
            KeyRegistration::new(UNDO_KEY, "key.keyboard.z")
                .label(&format!("key.{}.undo", staff::NS))
                .modifiers(ClientModifiers::new(CTRL))
                .context(KeyConflictContext::InGame),
        );
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        preview::tick(&*host);
        // alle klik i dette tick tælles som ét; kun med en stav i hånden (ellers er Ctrl+Z bare en tast)
        let mut undo = false;
        while host.consume_click(staff::NS, UNDO_KEY) {
            undo = true;
        }
        if undo && holding_staff(&*host) {
            // samme kommando som at skrive den: samme tjek på serveren, ingen egen kanal
            let _ = host.send_chat("/kbs undo");
        }
    }

    fn submit_custom_geometry(&self, _host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
        let mut lines = preview::current_lines();
        // en portion over grænsen pr. billede afvises helt; tegn hellere en del end intet
        let usage = event.draw.usage();
        let room = usage.line_capacity.saturating_sub(usage.lines) as usize;
        lines.truncate(room);
        if !lines.is_empty() {
            let _ = event.draw.lines(&lines);
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            place::tick();
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        place::forget(event.player);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
        // fælles for KANi-mods: kun én af dem lægger den ind
        if !event.commands.iter().any(|c| c.usage.starts_with("kani language")) {
            event.commands.push(Command::new(LANGUAGE_USAGE));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let words: Vec<String> = event.command.literals.clone();
        let player = match event.source {
            CommandSource::Player { player, .. } => Some(player.uuid()),
            _ => None,
        };
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        if let Some(p) = player {
            speak(&*host, p);
        }
        let result = match words.as_slice() {
            ["kani", "language"] => {
                let Some(p) = player else { return Flow::Continue };
                let word = match event.command.argument("language") {
                    Some(mod_api::CommandArgumentValue::String(w)) => w.clone(),
                    _ => String::new(),
                };
                set_language(host, p, &word)
            }
            ["kbs", "manual"] => {
                let Some(p) = player else { return Flow::Continue };
                let page = match event.command.argument("page") {
                    Some(mod_api::CommandArgumentValue::String(w)) => w.clone(),
                    _ => "index".to_owned(),
                };
                match open_manual(host, p, &page) {
                    Ok(lines) => {
                        for line in lines {
                            let _ = host.commands().feedback(Text::literal(line));
                        }
                        return Flow::Cancel;
                    }
                    Err(e) => Err(e),
                }
            }
            ["kbs", "undo"] => match player {
                Some(p) => place::undo(host, p),
                None => Err(tr!("only a player", "kun en spiller")),
            },
            _ => return Flow::Continue,
        };
        let line = match result {
            Ok(m) => m,
            Err(e) => tr!("error: {e}", "fejl: {e}"),
        };
        let _ = host.commands().feedback(Text::literal(line));
        Flow::Cancel
    }
}
