//! Manualen (B2): `/kbs manual [kapitel]` åbner en vanilla-dialog (`show_dialog`) med korte kapitler og knapper.
//!
//! Formen er kopieret fra KANi Permissions' `mod/src/manual.rs` (samme forfatter, MIT). Staven har for lidt at forklare
//! til en hel manualskærm på klienten (som KANi Computers/Economy har); en dialog kræver hverken skærm eller payload.
//! Kan dialogen ikke vises, kommer teksten i chatten.

use mod_api::{Compound, Tag};

use crate::staff::{KEEP, Tier};
use crate::tr;

/// Et kapitel; `id` er ét ord, så det kan skrives i kommandoen.
pub struct Chapter {
    pub id: &'static str,
    pub title: String,
    pub body: Vec<String>,
    /// Items, der vises under teksten (item-id og beskrivelse), fx opskrifterne.
    pub items: Vec<(&'static str, String)>,
}

fn tiers_line() -> String {
    let names = |t: Tier| match t {
        Tier::Wood => tr!("wood", "træ"),
        Tier::Stone => tr!("stone", "sten"),
        Tier::Iron => tr!("iron", "jern"),
        Tier::Gold => tr!("gold", "guld"),
        Tier::Diamond => tr!("diamond", "diamant"),
        Tier::Netherite => "netherite".to_owned(),
        Tier::Creative => tr!("creative", "kreativ"),
    };
    Tier::ALL.iter().map(|t| format!("{} {}", names(*t), t.limit())).collect::<Vec<_>>().join(", ")
}

/// Stavene med deres opskrift, til kapitlet `recipes`.
fn recipe_items() -> Vec<(&'static str, String)> {
    let shaped = |m: String| tr!("3 × {} + 2 sticks", "3 × {} + 2 pinde", m);
    vec![
        ("kani_building_staffs:wooden_staff", shaped(tr!("planks", "planker"))),
        ("kani_building_staffs:stone_staff", shaped(tr!("cobblestone (or another stone tool material)", "brosten (eller andet stenværktøjsmateriale)"))),
        ("kani_building_staffs:iron_staff", shaped(tr!("iron ingots", "jernbarrer"))),
        ("kani_building_staffs:golden_staff", shaped(tr!("gold ingots", "guldbarrer"))),
        ("kani_building_staffs:diamond_staff", shaped(tr!("diamonds", "diamanter"))),
        ("kani_building_staffs:netherite_staff", tr!("Smithing table: diamond staff + netherite upgrade + netherite ingot", "Smedebænk: diamantstav + netherite-opgradering + netheritebarre")),
    ]
}

/// Kapitlerne på det aktuelle sprog.
pub fn chapters() -> Vec<Chapter> {
    let c = |id, title: String, body: Vec<String>| Chapter { id, title, body, items: Vec::new() };
    vec![
        c("use", tr!("Using a staff", "Sådan bruger du en stav"), vec![
            tr!("Hold a staff and right-click a block face. The staff adds one layer in front of the connected surface of identical blocks.", "Hold en stav, og højreklik på en blokflade. Staven sætter ét lag foran den sammenhængende flade af ens blokke."),
            tr!("The new blocks copy the clicked block exactly: stairs, slabs and logs keep their direction.", "De nye blokke er præcise kopier af den klikkede: trapper, halvplader og stammer vender samme vej."),
            tr!("While you aim, a cyan outline shows where the blocks will go.", "Mens du sigter, viser et cyan omrids, hvor blokkene kommer."),
            tr!("Chests, signs, doors, beds and blocks without an item of their own cannot be copied.", "Kister, skilte, døre, senge og blokke uden eget item kan ikke kopieres."),
        ]),
        c("tiers", tr!("Tiers", "Niveauer"), vec![
            tr!("Blocks per click: {}.", "Blokke pr. klik: {}.", tiers_line()),
            tr!("The recipes are in the next chapter. The creative staffs are only in the creative tab.", "Opskrifterne står i næste kapitel. De kreative stave findes kun i den kreative fane."),
        ]),
        Chapter { id: "recipes", title: tr!("Recipes", "Opskrifter"), body: vec![
            tr!("Crafting table: material in the top right corner and down the right side, a stick in the middle and one in the bottom left (3 material, 2 sticks).", "Arbejdsbord: materiale i øverste højre hjørne og ned langs højre side, en pind i midten og en nederst til venstre (3 materiale, 2 pinde)."),
            tr!("The recipe book shows a staff's recipe as soon as you pick up its material.", "Opskriftsbogen viser en stavs opskrift, så snart du samler dens materiale op."),
        ], items: recipe_items() },
        c("survival", tr!("Blocks and durability", "Blokke og slid"), vec![
            tr!("Each block placed takes one from your inventory (off hand first); a double slab takes two.", "Hver sat blok tager én fra dit inventar (offhånden først); en dobbelt halvplade tager to."),
            tr!("Each block placed costs one durability. The golden staff is fast to make but wears out quickly.", "Hver sat blok koster ét slid. Guldstaven er nem at lave, men slides hurtigt."),
            tr!("In creative mode, or with the creative staff, nothing is taken and nothing wears.", "I creative, eller med den kreative stav, tages intet, og intet slides."),
        ]),
        c("undo", tr!("Undo", "Fortryd"), vec![
            tr!("Ctrl+Z with a staff in hand, or /kbs undo, removes the last placement and gives the blocks back.", "Ctrl+Z med en stav i hånden, eller /kbs undo, fjerner den sidste placering og giver blokkene tilbage."),
            tr!("The last {KEEP} placements within 5 minutes can be undone. Blocks that were changed since are left alone.", "De sidste {KEEP} placeringer inden for 5 minutter kan fortrydes. Blokke, der er ændret siden, røres ikke."),
            tr!("The key can be changed under Options > Controls.", "Tasten kan ændres under Indstillinger > Styring."),
        ]),
        c("protection", tr!("Protection", "Beskyttelse"), vec![
            tr!("A staff only builds where you may build yourself: not at spawn, outside the world border or in someone else's claim (KANi Permissions).", "En stav bygger kun, hvor du selv må bygge: ikke ved spawn, uden for verdensgrænsen eller i en andens claim (KANi Permissions)."),
            tr!("Blocks that are not allowed are skipped; the action bar says how many.", "Blokke, der ikke er tilladt, springes over; actionbaren siger hvor mange."),
        ]),
        c("leveling", tr!("Leveling staff", "Nivelleringsstav"), vec![
            tr!("The creative leveling staff removes instead of placing: right-click a face and the exposed layer of blocks on that side disappears, without drops.", "Den kreative nivelleringsstav fjerner i stedet for at sætte: højreklik på en flade, og det blottede lag af blokke på den side forsvinder, uden drops."),
            tr!("Click the top of a hill to take it down one layer at a time. Up to {} blocks per click; the layer also jumps between treetops that touch diagonally.", "Klik på toppen af en bakke for at tage den ned ét lag ad gangen. Op til {} blokke pr. klik; laget springer også mellem trækroner, der rører hinanden på skrå.", crate::staff::LEVEL_LIMIT),
            tr!("Hold shift to remove only the kind of block you click (say the stone among the grass); the outline follows shift.", "Hold shift for kun at fjerne den slags blok, du klikker på (fx stenene mellem græsset); omridset følger shift."),
            tr!("A red outline shows what goes. Chests and other blocks that hold things, bedrock and liquids are left alone. Undo puts the blocks back.", "Et rødt omrids viser, hvad der forsvinder. Kister og andre blokke med indhold, bedrock og væsker får lov at blive. Fortryd sætter blokkene tilbage."),
        ]),
        c("language", tr!("Language", "Sprog"), vec![
            tr!("/kani language dansk or /kani language english. The choice applies to all KANi mods.", "/kani language dansk eller /kani language english. Valget gælder alle KANi-mods."),
        ]),
    ]
}

fn text(s: &str) -> Tag {
    Tag::Compound(Compound::from([("text".into(), Tag::String(s.into()))]))
}

fn message(s: &str) -> Tag {
    Tag::Compound(Compound::from([
        ("type".into(), Tag::String("minecraft:plain_message".into())),
        ("contents".into(), text(s)),
        ("width".into(), Tag::Int(300)),
    ]))
}

fn item(id: &str, description: &str) -> Tag {
    let stack = Compound::from([("id".into(), Tag::String(id.into())), ("count".into(), Tag::Int(1))]);
    let desc = Compound::from([("contents".into(), text(description)), ("width".into(), Tag::Int(260))]);
    Tag::Compound(Compound::from([
        ("type".into(), Tag::String("minecraft:item".into())),
        ("item".into(), Tag::Compound(stack)),
        ("description".into(), Tag::Compound(desc)),
        ("show_decoration".into(), Tag::Byte(0)),
    ]))
}

fn button(label: &str, command: &str) -> Tag {
    Tag::Compound(Compound::from([
        ("label".into(), text(label)),
        (
            "action".into(),
            Tag::Compound(Compound::from([("type".into(), Tag::String("minecraft:run_command".into())), ("command".into(), Tag::String(command.into()))])),
        ),
    ]))
}

/// Dialogen for `page` (`index` eller et kapitel); `None` for et ukendt kapitel.
pub fn dialog(page: &str) -> Option<Compound> {
    let chs = chapters();
    let (title, body, actions) = if page == "index" {
        let body = vec![message(&tr!(
            "Building staffs extend a surface of identical blocks by one layer, using blocks from your inventory.",
            "Byggestave forlænger en flade af ens blokke med ét lag, med blokke fra dit inventar."
        ))];
        let actions = chs.iter().map(|c| button(&c.title, &format!("kbs manual {}", c.id))).collect();
        ("KANi Building Staffs".to_owned(), body, actions)
    } else {
        let i = chs.iter().position(|c| c.id == page)?;
        let c = &chs[i];
        let mut actions = vec![button(&tr!("Contents", "Indhold"), "kbs manual")];
        if let Some(next) = chs.get(i + 1) {
            actions.push(button(&format!("{} →", next.title), &format!("kbs manual {}", next.id)));
        }
        let body = c.body.iter().map(|b| message(b)).chain(c.items.iter().map(|(id, d)| item(id, d))).collect();
        (c.title.clone(), body, actions)
    };
    Some(Compound::from([
        ("type".into(), Tag::String("minecraft:multi_action".into())),
        ("title".into(), text(&title)),
        ("body".into(), Tag::List(body)),
        ("actions".into(), Tag::List(actions)),
        ("columns".into(), Tag::Int(2)),
        ("exit_action".into(), Tag::Compound(Compound::from([("label".into(), text(&tr!("Close", "Luk")))]))),
        ("pause".into(), Tag::Byte(0)),
    ]))
}

/// Kapitlet som linjer i chatten (hvis dialogen ikke kan vises).
pub fn chat_lines(page: &str) -> Vec<String> {
    let chs = chapters();
    match chs.iter().find(|c| c.id == page) {
        Some(c) => std::iter::once(format!("== {} ==", c.title))
            .chain(c.body.iter().cloned())
            .chain(c.items.iter().map(|(id, d)| format!("{}: {d}", id.trim_start_matches("kani_building_staffs:"))))
            .collect(),
        None => std::iter::once("== KANi Building Staffs ==".to_owned()).chain(chs.iter().map(|c| format!("/kbs manual {}: {}", c.id, c.title))).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, with};

    fn list<'a>(d: &'a Compound, k: &str) -> &'a Vec<Tag> {
        match d.get(&k.into()) {
            Some(Tag::List(v)) => v,
            _ => panic!("{k} mangler"),
        }
    }

    #[test]
    fn every_chapter_has_text_in_both_languages() {
        let en = with(Lang::En, chapters);
        let da = with(Lang::Da, chapters);
        assert_eq!(en.len(), da.len());
        for (e, d) in en.iter().zip(&da) {
            assert_eq!(e.id, d.id);
            assert!(!e.body.is_empty() && e.body.len() == d.body.len());
            assert!(e.body.iter().chain(&d.body).all(|b| !b.is_empty() && b.chars().count() < 400), "korte afsnit");
        }
        assert!(with(Lang::Da, chapters)[1].body[0].contains("træ 4"), "niveauerne kommer fra staff.rs");
    }

    #[test]
    fn the_index_and_chapters_have_buttons() {
        let index = with(Lang::En, || dialog("index").unwrap());
        assert_eq!(list(&index, "actions").len(), chapters().len(), "en knap pr. kapitel");
        let first = with(Lang::En, || dialog("use").unwrap());
        assert_eq!(list(&first, "actions").len(), 2, "indhold og næste");
        let last = with(Lang::En, || dialog("language").unwrap());
        assert_eq!(list(&last, "actions").len(), 1, "sidste kapitel: kun indhold");
        assert!(dialog("nope").is_none());
        assert!(with(Lang::Da, || chat_lines("undo"))[0].contains("Fortryd"));
    }
    #[test]
    fn the_recipes_chapter_shows_every_recipe_and_each_has_an_unlock() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/kani_building_staffs");
        let items: Vec<&str> = recipe_items().iter().map(|(id, _)| *id).collect();
        let mut recipes = 0;
        for e in std::fs::read_dir(data.join("recipe")).unwrap() {
            let path = e.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let recipe = std::fs::read_to_string(&path).unwrap();
            let result = recipe.split("\"id\": \"").nth(1).and_then(|r| r.split('"').next()).unwrap();
            assert!(items.contains(&result), "{result} mangler i kapitlet recipes");
            let adv = std::fs::read_to_string(data.join(format!("advancement/recipes/tools/{name}.json")))
                .unwrap_or_else(|_| panic!("{name} har ingen advancement"));
            assert_eq!(adv.matches(&format!("\"kani_building_staffs:{name}\"")).count(), 2, "{name}: has_the_recipe og belønningen");
            assert!(adv.contains("minecraft:inventory_changed"), "{name}: låses op af materialet");
            recipes += 1;
        }
        assert_eq!(recipes, items.len(), "én vist stav pr. opskrift");
        let d = with(Lang::Da, || dialog("recipes").unwrap());
        let items = list(&d, "body").iter().filter(|b| matches!(b, Tag::Compound(c) if c.get(&"type".into()) == Some(&Tag::String("minecraft:item".into())))).count();
        assert_eq!(items, recipes);
        assert!(with(Lang::Da, || chat_lines("recipes")).iter().any(|l| l.contains("planker")));
    }
}
