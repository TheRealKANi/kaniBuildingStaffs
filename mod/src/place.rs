//! Serverdelen: et højreklik med en stav på en blokflade (history/design.md §2-3).
//!
//! Rækkefølgen er: hvilken blok og hvilke positioner (`staff::plan`), så for hver position spawn-beskyttelse og
//! verdensgrænse (`may_interact`) og zoner/claims (`guard::may`), så items fra inventaret, så blokken, og til sidst
//! slid på staven og en linje i fortryd-loggen. Kun serveren gør noget; klienten viser højst forhåndsvisningen.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use mod_api::{
    BlockState, BlockUpdateFlags, GameMode, Hand, HostBlockStates, Identifier, ItemKey, ItemStack, PlayerRef, ServerHost,
    SoundSource,
};

use crate::guard;
use crate::staff::{self, Action, Pos, Refusal, Tier, UndoLog};
use crate::tr;

static TICKS: AtomicU64 = AtomicU64::new(0);
static UNDO: Mutex<Option<HashMap<u128, UndoLog<BlockState>>>> = Mutex::new(None);

pub fn tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

fn now() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

fn with_undo<R>(f: impl FnOnce(&mut HashMap<u128, UndoLog<BlockState>>) -> R) -> R {
    let mut g = UNDO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    f(g.get_or_insert_with(HashMap::new))
}

/// Glem en spillers fortryd-log (når spilleren logger ud).
pub fn forget(player: u128) {
    with_undo(|m| m.remove(&player));
}

fn prop(host: &dyn ServerHost, state: BlockState, name: &str) -> Option<String> {
    state.property(&host.block_states(), name).ok().flatten().map(str::to_owned)
}

fn item_key(host: &dyn ServerHost, id: &str) -> Option<ItemKey> {
    Identifier::parse(id).ok().and_then(|i| host.item_key(&i))
}

/// Hvorfor en blok ikke kan bruges med staven (`staff::refusal`), som tekst til actionbaren.
fn refusal(host: &dyn ServerHost, state: BlockState, block_id: &str) -> Option<String> {
    let has_entity = host.block_states().has_block_entity(state).unwrap_or(true);
    let (part, half) = (prop(host, state, "part"), prop(host, state, "half"));
    let why = staff::refusal(block_id, has_entity, part.as_deref(), half.as_deref(), item_key(host, block_id).is_some())?;
    Some(match why {
        Refusal::Air => tr!("click a block", "klik på en blok"),
        Refusal::HoldsThings => tr!("{block_id} holds things; a staff cannot copy it", "{block_id} rummer noget; en stav kan ikke kopiere den"),
        Refusal::TwoPart => tr!("{block_id} is two blocks tall or long; a staff cannot copy it", "{block_id} er to blokke høj eller lang; en stav kan ikke kopiere den"),
        Refusal::NoItem => tr!("{block_id} has no item of its own", "{block_id} har intet item af samme navn"),
    })
}

/// Antal af et item i spillerens inventar (alle pladser, også offhånden).
fn count(host: &dyn ServerHost, player: PlayerRef, key: ItemKey) -> u32 {
    player.inventory_slots(host).unwrap_or_default().iter().filter(|(_, s)| s.item() == key).map(|(_, s)| s.count()).sum()
}

/// Tag `n` af et item fra inventaret, offhånden først (slot 40), og sig, hvor mange der blev taget.
fn take(host: &mut dyn ServerHost, player: PlayerRef, key: ItemKey, n: u32) -> u32 {
    let Some(mut slots) = player.inventory_slots(&*host) else { return 0 };
    slots.retain(|(_, s)| s.item() == key);
    slots.sort_by_key(|(slot, _)| if *slot == OFFHAND_SLOT { 0 } else { 1 + *slot });
    let mut left = n;
    for (slot, mut stack) in slots {
        if left == 0 {
            break;
        }
        let k = stack.count().min(left);
        let rest = stack.count() - k;
        let new = if rest == 0 {
            None
        } else {
            let _ = stack.set_count(rest);
            Some(stack)
        };
        if player.set_inventory_slot(host, slot, new).is_ok() {
            left -= k;
        }
    }
    n - left
}

/// Offhåndens plads i spillerens inventar (vanilla: 0-8 hotbar, 9-35 inventar, 36-39 rustning, 40 offhånd).
const OFFHAND_SLOT: u32 = 40;

/// Giv spilleren `n` af et item (i stakke; resten kastes, som `/give` gør).
fn give(host: &mut dyn ServerHost, player: PlayerRef, key: ItemKey, mut n: u32) {
    let max = host.max_stack_size(key).unwrap_or(64).max(1);
    while n > 0 {
        let k = n.min(max);
        n -= k;
        if let Some(stack) = ItemStack::new(key, k) {
            let _ = player.give_stack(host, stack);
        }
    }
}

fn sound(host: &mut dyn ServerHost, dim: &str, at: Pos, name: &str, pitch: f32) {
    if let Some(level) = host.level(dim) {
        let c = [f64::from(at[0]) + 0.5, f64::from(at[1]) + 0.5, f64::from(at[2]) + 0.5];
        let _ = level.play_sound(host, name, c, SoundSource::Blocks, 0.8, pitch);
    }
}

fn actionbar(host: &mut dyn ServerHost, player: PlayerRef, line: String) {
    let _ = player.action_bar(host, mod_api::Text::literal(line));
}

/// Pladsen i inventaret for hånden: den valgte hotbar-plads eller offhånden.
fn hand_slot(host: &dyn ServerHost, player: PlayerRef, hand: Hand) -> Option<u32> {
    match hand {
        Hand::Off => Some(OFFHAND_SLOT),
        _ => player.selected_slot(host).and_then(|s| u32::try_from(s).ok()),
    }
}

/// Slid staven i hånden med `n` (alt i én skrivning). `true`, hvis den gik i stykker.
fn wear(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, tier: Tier, n: u32) -> bool {
    let Some(max) = tier.durability() else { return false };
    let Some(slot) = hand_slot(&*host, player, hand) else { return false };
    let Some(mut stack) = player.inventory_slots(&*host).unwrap_or_default().into_iter().find(|(i, _)| *i == slot).map(|(_, s)| s) else {
        return false;
    };
    if crate::tier_of(stack.item()) != Some(tier) {
        return false;
    }
    let damage = stack.damage().saturating_add(n);
    let broke = damage >= max;
    let new = if broke {
        None
    } else {
        stack.set_damage(damage);
        Some(stack)
    };
    let _ = player.set_inventory_slot(host, slot, new);
    broke
}

/// Højreklik med en stav på blokken `pos`, fladen `face`. `None`, hvis klikket ikke angår staven.
pub fn use_on(host: &mut dyn ServerHost, player: u128, hand: Hand, tier: Tier, pos: Pos, face: Pos) -> Option<mod_api::InteractionResult> {
    use mod_api::InteractionResult::{Fail, Success};
    let p = host.player(player)?;
    let level = p.level(&*host)?;
    let dim = level.dimension().id(&*host)?;
    crate::speak(&*host, player);
    let state = level.block_state(&*host, pos)?;
    let block_id = state.block().id(&*host);
    if let Some(why) = refusal(&*host, state, &block_id) {
        actionbar(host, p, why);
        return Some(Fail);
    }
    let item = item_key(&*host, &block_id)?;
    let props: Vec<(String, String)> = ["type"].iter().filter_map(|k| prop(&*host, state, k).map(|v| ((*k).to_owned(), v))).collect();
    let per_block = staff::cost(&props);
    let creative = p.game_mode(&*host) == Some(GameMode::Creative);
    let free = tier.free() || creative;
    let have = if free { u32::MAX } else { count(&*host, p, item) };
    let limit = staff::layer_limit(tier, free, have, per_block);
    if limit == 0 {
        actionbar(host, p, tr!("No {block_id} in your inventory", "Ingen {block_id} i dit inventar"));
        return Some(Fail);
    }
    let states = host.block_states();
    let targets = staff::plan(
        pos,
        face,
        limit,
        |q| level.block_state(&*host, q) == Some(state),
        |q| level.block_state(&*host, q).is_some_and(|s| states.replaceable(s).unwrap_or(false)),
    );
    let mut placed = Vec::new();
    let mut refused = 0usize;
    for q in targets {
        if p.may_interact(&*host, q) != Some(true) || !guard::may(host, player, "place", &dim, q) {
            refused += 1;
            continue;
        }
        if !free && take(host, p, item, per_block) < per_block {
            break;
        }
        match level.set_block(host, q, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS) {
            Ok(true) => placed.push(q),
            _ => {
                if !free {
                    give(host, p, item, per_block);
                }
            }
        }
    }
    if placed.is_empty() {
        let why = if refused > 0 { tr!("You may not build here", "Du må ikke bygge her") } else { tr!("No room in front of that face", "Ingen plads foran den flade") };
        actionbar(host, p, why);
        return Some(Fail);
    }
    sound(host, &dim, placed[0], "minecraft:block.stone.place", 1.0);
    let n = u32::try_from(placed.len()).unwrap_or(u32::MAX);
    let broke = !creative && wear(host, p, hand, tier, n);
    if broke {
        sound(host, &dim, pos, "minecraft:entity.item.break", 1.0);
    }
    let line = if refused > 0 {
        tr!("Placed {n} ({refused} not allowed here)", "Satte {n} ({refused} ikke tilladt her)")
    } else {
        tr!("Placed {n}", "Satte {n}")
    };
    actionbar(host, p, line);
    with_undo(|m| {
        m.entry(player).or_default().push(Action {
            dim,
            positions: placed,
            state,
            item: block_id,
            per_block: if free { 0 } else { per_block },
            tick: now(),
            restore: Vec::new(),
        })
    });
    Some(Success)
}

/// `/kbs undo`: fjern den sidste handlings blokke, der stadig står der, og giv items tilbage.
pub fn undo(host: &mut dyn ServerHost, player: u128) -> Result<String, String> {
    let Some(a) = with_undo(|m| m.get_mut(&player).and_then(|l| l.pop(now()))) else {
        return Err(tr!("nothing to undo (the last {} within 5 minutes can be undone)", "intet at fortryde (de sidste {} inden for 5 minutter kan fortrydes)", staff::KEEP));
    };
    let p = host.player(player).ok_or_else(|| tr!("only a player", "kun en spiller"))?;
    let level = host.level(&a.dim).ok_or_else(|| tr!("that world is not loaded", "den verden er ikke indlæst"))?;
    if !a.restore.is_empty() {
        return Ok(unlevel(host, player, level, &a));
    }
    let air = host.block_state_id("minecraft:air").ok_or_else(|| tr!("no air", "ingen luft"))?;
    let mut removed = 0usize;
    for q in &a.positions {
        // kun blokke, der stadig er staven's, og som spilleren stadig må ændre
        if level.block_state(&*host, *q) != Some(a.state) || !guard::may(host, player, "break", &a.dim, *q) {
            continue;
        }
        if matches!(level.set_block(host, *q, air, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS), Ok(true)) {
            removed += 1;
        }
    }
    let back = staff::refund(removed, a.per_block);
    if back > 0
        && let Some(key) = item_key(&*host, &a.item)
    {
        give(host, p, key, back);
    }
    if let Some(first) = a.positions.first() {
        sound(host, &a.dim, *first, "minecraft:block.stone.break", 1.0);
    }
    let total = a.positions.len();
    Ok(tr!("Undone: removed {removed} of {total} blocks", "Fortrudt: fjernede {removed} af {total} blokke"))
}

/// Fortryd en nivellering: sæt de fjernede blokke tilbage, hvor der stadig er luft (eller noget erstatteligt), og hvor
/// spilleren må bygge. Uden naboopdateringer, ligesom de blev fjernet.
fn unlevel(host: &mut dyn ServerHost, player: u128, level: mod_api::LevelRef, a: &Action<BlockState>) -> String {
    let mut back = 0usize;
    for (q, s) in a.positions.iter().zip(&a.restore) {
        let empty = open(&*host, level, *q);
        if !empty || !guard::may(host, player, "place", &a.dim, *q) {
            continue;
        }
        if matches!(level.set_block(host, *q, *s, BlockUpdateFlags::CLIENTS), Ok(true)) {
            back += 1;
        }
    }
    if let Some(first) = a.positions.first() {
        sound(host, &a.dim, *first, "minecraft:block.stone.place", 1.0);
    }
    let total = a.positions.len();
    tr!("Undone: put back {back} of {total} blocks", "Fortrudt: satte {back} af {total} blokke tilbage")
}

/// Kan nivelleringsstaven fjerne blokken i tilstanden `s` (`staff::removable`)?
fn removable(host: &dyn ServerHost, s: BlockState) -> bool {
    let states = host.block_states();
    let id = s.block().id(host);
    staff::removable(&id, states.has_block_entity(s).unwrap_or(true), states.replaceable(s).unwrap_or(true))
}

/// Er positionen åben foran en blok (luft, væske, plante)?
fn open(host: &dyn ServerHost, level: mod_api::LevelRef, q: Pos) -> bool {
    level.block_state(host, q).is_some_and(|s| host.block_states().replaceable(s).unwrap_or(false))
}

/// Højreklik med nivelleringsstaven: fjern det blottede lag (`staff::level_layer`) uden drops.
///
/// Blokkene sættes til luft uden naboopdateringer, så planter, fakler og blade ikke falder af og dropper; en plante
/// eller et snelag lige foran en fjernet blok fjernes med. Hver position tjekkes som at bryde den selv
/// (`may_interact`, `kp may … break`).
pub fn level_on(host: &mut dyn ServerHost, player: u128, pos: Pos, face: Pos) -> Option<mod_api::InteractionResult> {
    use mod_api::InteractionResult::{Fail, Success};
    let p = host.player(player)?;
    let level = p.level(&*host)?;
    let dim = level.dimension().id(&*host)?;
    crate::speak(&*host, player);
    let state = level.block_state(&*host, pos)?;
    if !removable(&*host, state) {
        let id = state.block().id(&*host);
        actionbar(host, p, tr!("The leveling staff leaves {id} alone", "Nivelleringsstaven lader {id} være"));
        return Some(Fail);
    }
    let air = host.block_state_id("minecraft:air")?;
    // shift: kun samme slags blok som den klikkede (alle retninger og tilstande)
    let only = p.entity().is_shift_key_down(&*host) == Some(true);
    let kind = state.block();
    let layer = staff::level_layer(
        pos,
        face,
        staff::LEVEL_LIMIT,
        |q| level.block_state(&*host, q).is_some_and(|s| removable(&*host, s)),
        |q| open(&*host, level, q),
        |q| !only || level.block_state(&*host, q).is_some_and(|s| s.block() == kind),
    );
    let mut positions = Vec::new();
    let mut restore = Vec::new();
    let mut refused = 0usize;
    let mut removed = 0usize;
    for q in layer {
        if p.may_interact(&*host, q) != Some(true) || !guard::may(host, player, "break", &dim, q) {
            refused += 1;
            continue;
        }
        let Some(s) = level.block_state(&*host, q) else { continue };
        // en plante eller et snelag ovenpå skal ikke stå og svæve (eller falde af med drops)
        let front = [q[0] + face[0], q[1] + face[1], q[2] + face[2]];
        if let Some(f) = level.block_state(&*host, front)
            && f != air
            && f.block().id(&*host) != "minecraft:water"
            && f.block().id(&*host) != "minecraft:lava"
            && !host.block_states().has_block_entity(f).unwrap_or(true)
            && matches!(level.set_block(host, front, air, BlockUpdateFlags::CLIENTS), Ok(true))
        {
            positions.push(front);
            restore.push(f);
        }
        if matches!(level.set_block(host, q, air, BlockUpdateFlags::CLIENTS), Ok(true)) {
            positions.push(q);
            restore.push(s);
            removed += 1;
        }
    }
    if removed == 0 {
        actionbar(host, p, if refused > 0 { tr!("You may not break here", "Du må ikke bryde her") } else { tr!("Nothing to remove", "Intet at fjerne") });
        return Some(Fail);
    }
    sound(host, &dim, pos, "minecraft:block.stone.break", 0.8);
    let what = if only { format!(" {}", kind.id(&*host)) } else { String::new() };
    let line = if refused > 0 {
        tr!("Removed {removed}{what} ({refused} not allowed here)", "Fjernede {removed}{what} ({refused} ikke tilladt her)")
    } else {
        tr!("Removed {removed}{what}", "Fjernede {removed}{what}")
    };
    actionbar(host, p, line);
    with_undo(|m| {
        m.entry(player).or_default().push(Action { dim, positions, state: air, item: String::new(), per_block: 0, tick: now(), restore })
    });
    Some(Success)
}
