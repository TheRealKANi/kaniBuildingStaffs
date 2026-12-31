//! Stavens kerne uden spillet: niveauerne, hvilke blokke et klik sætter, og fortryd-loggen (history/design.md §2).
//!
//! Serveren (`place.rs`) og forhåndsvisningen på klienten (`preview.rs`, B2) bruger den samme `plan`, så omridset
//! passer med det, der bliver sat. Serveren afgør altid det endelige resultat (beskyttelse, inventar, slid).

use std::collections::{HashSet, VecDeque};

pub const NS: &str = "kani_building_staffs";

pub type Pos = [i32; 3];

/// Stavens niveau. Tallene er vores egne (history/design.md §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tier {
    Wood,
    Stone,
    Iron,
    Gold,
    Diamond,
    Netherite,
    Creative,
}

impl Tier {
    pub const ALL: [Tier; 7] = [Tier::Wood, Tier::Stone, Tier::Iron, Tier::Gold, Tier::Diamond, Tier::Netherite, Tier::Creative];

    /// Navnet i item-id'et: `kani_building_staffs:<name>_staff`.
    pub fn name(self) -> &'static str {
        match self {
            Tier::Wood => "wooden",
            Tier::Stone => "stone",
            Tier::Iron => "iron",
            Tier::Gold => "golden",
            Tier::Diamond => "diamond",
            Tier::Netherite => "netherite",
            Tier::Creative => "creative",
        }
    }

    pub fn item_id(self) -> String {
        format!("{NS}:{}_staff", self.name())
    }

    pub fn of_item(id: &str) -> Option<Tier> {
        let name = id.strip_prefix(NS)?.strip_prefix(':')?.strip_suffix("_staff")?;
        Tier::ALL.into_iter().find(|t| t.name() == name)
    }

    /// Højst så mange blokke pr. klik.
    pub fn limit(self) -> usize {
        match self {
            Tier::Wood => 4,
            Tier::Stone => 8,
            Tier::Iron => 16,
            Tier::Gold => 24,
            Tier::Diamond => 32,
            Tier::Netherite => 64,
            Tier::Creative => 128,
        }
    }

    /// Holdbarhed (`minecraft:max_damage`); `None` for den kreative stav, som ikke slides.
    /// Hvor langt staven rækker (blokke), når den holdes: vanillas 4,5 plus item-komponentens
    /// `block_interaction_range`-modifier (tools/kbs_content.py). Spillet selv måler afstanden.
    pub fn reach(self) -> u32 {
        match self {
            Tier::Wood => 8,
            Tier::Stone => 12,
            Tier::Iron => 16,
            Tier::Gold => 20,
            Tier::Diamond => 32,
            Tier::Netherite => 48,
            Tier::Creative => 64,
        }
    }

    pub fn durability(self) -> Option<u32> {
        match self {
            Tier::Wood => Some(128),
            Tier::Stone => Some(256),
            Tier::Iron => Some(512),
            Tier::Gold => Some(96),
            Tier::Diamond => Some(1536),
            Tier::Netherite => Some(2048),
            Tier::Creative => None,
        }
    }

    /// Den kreative stav tager intet fra inventaret og slides ikke (ligesom creative-spilletilstand).
    pub fn free(self) -> bool {
        self == Tier::Creative
    }
}

/// De fire retninger i planet vinkelret på `face` (en enhedsvektor langs én akse).
fn in_plane(face: Pos) -> [Pos; 4] {
    match face {
        [_, 0, 0] => [[0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]],
        [0, _, 0] => [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]],
        _ => [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0]],
    }
}

pub fn is_face(face: Pos) -> bool {
    face.iter().map(|v| v.abs()).sum::<i32>() == 1 && face.iter().all(|v| v.abs() <= 1)
}

fn add(a: Pos, b: Pos) -> Pos {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Så mange kilde-blokke undersøges højst pr. klik (også når de fleste ikke kan bruges).
pub const MAX_SCAN: usize = 4096;

/// Hvor staven sætter blokke, når man klikker på `face` af blokken `target`.
///
/// Fladen er de blokke, der hænger sammen med `target` i planet vinkelret på `face` (fire naboer: op/ned/sider),
/// er magen til den (`same`), og har plads foran sig (`free(p + face)`). Staven sætter én blok foran hver af dem,
/// de nærmeste først (bredde-først fra `target`), højst `limit`. Vejen går kun gennem blokke, der selv kan bruges,
/// så fladen ikke springer over et hul eller en anden blok.
pub fn plan(target: Pos, face: Pos, limit: usize, same: impl Fn(Pos) -> bool, free: impl Fn(Pos) -> bool) -> Vec<Pos> {
    let mut out = Vec::new();
    if !is_face(face) || limit == 0 || !same(target) || !free(add(target, face)) {
        return out;
    }
    let dirs = in_plane(face);
    let mut seen = HashSet::from([target]);
    let mut queue = VecDeque::from([target]);
    while let Some(p) = queue.pop_front() {
        out.push(add(p, face));
        if out.len() >= limit {
            break;
        }
        for d in dirs {
            let n = add(p, d);
            if seen.len() >= MAX_SCAN || !seen.insert(n) {
                continue;
            }
            if same(n) && free(add(n, face)) {
                queue.push_back(n);
            }
        }
    }
    out
}

/// Nivelleringsstaven (kun kreativ): højst så mange blokke pr. klik, og så langt rækker den.
pub const LEVEL_LIMIT: usize = 1024;
pub const LEVEL_REACH: u32 = 64;
/// Så mange positioner undersøges højst pr. klik med nivelleringsstaven (otte naboer pr. blok).
pub const LEVEL_SCAN: usize = 16384;

/// De otte retninger i planet vinkelret på `face`: de fire fra `in_plane` og diagonalerne.
fn in_plane8(face: Pos) -> [Pos; 8] {
    let [a, b, c, d] = in_plane(face);
    [a, b, c, d, add(a, c), add(a, d), add(b, c), add(b, d)]
}

/// Det lag, nivelleringsstaven fjerner, når man klikker på `face` af `target`: de blokke i planet vinkelret på
/// `face`, der hænger sammen med `target` (otte naboer, så laget også springer mellem træer, der kun rører hinanden
/// på skrå), kan fjernes (`solid`) og er blottede (`open(p + face)`). De nærmeste først, højst `limit`.
///
/// Kun de blokke, `keep` siger ja til, kommer med (shift: samme slags som den klikkede), men laget findes stadig hen
/// over alle faste blokke, så spredte sten mellem græs også kommer med.
pub fn level_layer(
    target: Pos,
    face: Pos,
    limit: usize,
    solid: impl Fn(Pos) -> bool,
    open: impl Fn(Pos) -> bool,
    keep: impl Fn(Pos) -> bool,
) -> Vec<Pos> {
    let mut out = Vec::new();
    if !is_face(face) || limit == 0 || !solid(target) || !open(add(target, face)) {
        return out;
    }
    let dirs = in_plane8(face);
    let mut seen = HashSet::from([target]);
    let mut queue = VecDeque::from([target]);
    while let Some(p) = queue.pop_front() {
        if keep(p) {
            out.push(p);
            if out.len() >= limit {
                break;
            }
        }
        for d in dirs {
            let n = add(p, d);
            if seen.len() >= LEVEL_SCAN || !seen.insert(n) {
                continue;
            }
            if solid(n) && open(add(n, face)) {
                queue.push_back(n);
            }
        }
    }
    out
}

/// Blokke, nivelleringsstaven aldrig fjerner, selv i creative.
const UNBREAKABLE: &[&str] = &[
    "minecraft:bedrock",
    "minecraft:barrier",
    "minecraft:light",
    "minecraft:end_portal",
    "minecraft:end_portal_frame",
    "minecraft:end_gateway",
    "minecraft:nether_portal",
    "minecraft:reinforced_deepslate",
    "minecraft:command_block",
    "minecraft:chain_command_block",
    "minecraft:repeating_command_block",
    "minecraft:structure_block",
    "minecraft:structure_void",
    "minecraft:jigsaw",
];

/// Kan nivelleringsstaven fjerne blokken? Ikke luft, væsker og planter (`replaceable`), ikke blokke med indhold
/// (de ville forsvinde uden drops) og ikke de ubrydelige.
pub fn removable(block_id: &str, has_block_entity: bool, replaceable: bool) -> bool {
    !replaceable && !has_block_entity && !block_id.ends_with("air") && !UNBREAKABLE.contains(&block_id)
}

/// Hvad en sat blok koster i items: en dobbelt halvplade (`type=double`) er to halvplader.
pub fn cost(props: &[(String, String)]) -> u32 {
    if props.iter().any(|(k, v)| k == "type" && v == "double") { 2 } else { 1 }
}

/// Én handling, der kan fortrydes: blokkene, der blev sat, og hvad de kostede.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action<S> {
    pub dim: String,
    pub positions: Vec<Pos>,
    /// Den tilstand, blokkene fik. Fortryd fjerner kun blokke, der stadig har den.
    pub state: S,
    /// Itemet, der blev brugt, og hvor mange pr. blok (0 for den kreative stav og i creative).
    pub item: String,
    pub per_block: u32,
    pub tick: u64,
    /// Nivelleringsstaven: de fjernede blokkes tilstande (samme rækkefølge som `positions`); fortryd sætter dem
    /// tilbage, hvor der stadig er luft. Tom for byggestavene.
    pub restore: Vec<S>,
}

/// De sidste handlinger pr. spiller (højst `KEEP`, ikke ældre end `MAX_AGE` ticks).
#[derive(Debug)]
pub struct UndoLog<S> {
    actions: VecDeque<Action<S>>,
}

impl<S> Default for UndoLog<S> {
    fn default() -> Self {
        UndoLog { actions: VecDeque::new() }
    }
}

pub const KEEP: usize = 3;
/// Fem minutter.
pub const MAX_AGE: u64 = 5 * 60 * 20;

impl<S> UndoLog<S> {
    pub fn push(&mut self, a: Action<S>) {
        if a.positions.is_empty() {
            return;
        }
        self.actions.push_back(a);
        while self.actions.len() > KEEP {
            self.actions.pop_front();
        }
    }

    /// Den nyeste handling, der ikke er for gammel (ældre handlinger glemmes).
    pub fn pop(&mut self, now: u64) -> Option<Action<S>> {
        self.actions.retain(|a| now.saturating_sub(a.tick) <= MAX_AGE);
        self.actions.pop_back()
    }

    pub fn len(&self) -> usize {
        self.actions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }
}

/// Hvor mange items fortryd giver tilbage: kun for blokke, der stadig var der.
pub fn refund(removed: usize, per_block: u32) -> u32 {
    u32::try_from(removed).unwrap_or(u32::MAX).saturating_mul(per_block)
}

/// Hvorfor staven ikke kan kopiere en blok (samme regel på serveren og i forhåndsvisningen).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Luft: der er intet at kopiere.
    Air,
    /// En blokentitet (kiste, skilt): en kopi ville være tom.
    HoldsThings,
    /// En to-blok-ting (dør, seng, høj plante): en kopi ville kun være den ene halvdel.
    TwoPart,
    /// Intet item med blokkens navn (vægfakkel, afgrøde): intet at betale med.
    NoItem,
}

/// Kan staven kopiere blokken `block_id`? `part`/`half` er tilstandens egenskaber af de navne, hvis den har dem.
pub fn refusal(block_id: &str, has_block_entity: bool, part: Option<&str>, half: Option<&str>, has_item: bool) -> Option<Refusal> {
    if block_id == "minecraft:air" || block_id == "minecraft:cave_air" || block_id == "minecraft:void_air" {
        return Some(Refusal::Air);
    }
    if has_block_entity {
        return Some(Refusal::HoldsThings);
    }
    if part.is_some() || matches!(half, Some("upper" | "lower")) {
        return Some(Refusal::TwoPart);
    }
    if !has_item {
        return Some(Refusal::NoItem);
    }
    None
}

/// Hvor mange blokke et klik højst sætter: stavens grænse, og uden for creative højst det, der er råd til.
pub fn layer_limit(tier: Tier, free: bool, have: u32, per_block: u32) -> usize {
    if free {
        return tier.limit();
    }
    tier.limit().min(usize::try_from(have / per_block.max(1)).unwrap_or(usize::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// En lille verden: faste blokke (`#` = kilde, `x` = anden blok) i planet z = 0; resten er luft.
    fn world(rows: &[&str]) -> HashSet<(Pos, char)> {
        let mut s = HashSet::new();
        for (y, row) in rows.iter().rev().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c != '.' {
                    s.insert(([x as i32, y as i32, 0], c));
                }
            }
        }
        s
    }

    fn run(rows: &[&str], target: Pos, face: Pos, limit: usize) -> Vec<Pos> {
        let w = world(rows);
        let at = |p: Pos| w.iter().find(|(q, _)| *q == p).map(|(_, c)| *c);
        plan(target, face, limit, |p| at(p) == Some('#'), |p| at(p).is_none())
    }

    #[test]
    fn the_tiers_grow_and_only_the_creative_staff_is_free() {
        assert!(Tier::ALL.windows(2).all(|w| w[0].reach() < w[1].reach()), "hvert niveau rækker længere");
        let limits: Vec<usize> = Tier::ALL.iter().map(|t| t.limit()).collect();
        assert!(limits.windows(2).all(|w| w[0] < w[1]), "{limits:?}");
        assert_eq!(Tier::Creative.durability(), None);
        assert!(Tier::ALL.iter().filter(|t| t.free()).eq([Tier::Creative].iter()));
        assert!(Tier::Gold.durability() < Tier::Wood.durability(), "guld slides hurtigt");
        for t in Tier::ALL {
            assert_eq!(Tier::of_item(&t.item_id()), Some(t));
        }
        assert_eq!(Tier::of_item("kani_building_staffs:paper_staff"), None);
        assert_eq!(Tier::of_item("minecraft:stick"), None);
    }

    #[test]
    fn a_wall_grows_out_of_its_face_nearest_first() {
        // en 3 × 3 væg i z = 0; klik på midten fra z+ sætter 9 blokke i z = 1
        let got = run(&["###", "###", "###"], [1, 1, 0], [0, 0, 1], 64);
        assert_eq!(got.len(), 9);
        assert!(got.iter().all(|p| p[2] == 1));
        assert_eq!(got[0], [1, 1, 1], "først foran den klikkede blok");
        // de fire naboer kommer før hjørnerne
        let first5: HashSet<Pos> = got[..5].iter().copied().collect();
        assert_eq!(first5, HashSet::from([[1, 1, 1], [0, 1, 1], [2, 1, 1], [1, 0, 1], [1, 2, 1]]));
    }

    #[test]
    fn the_limit_caps_the_layer() {
        let got = run(&["#####", "#####", "#####", "#####", "#####"], [2, 2, 0], [0, 0, 1], 8);
        assert_eq!(got.len(), 8);
        assert!(got.iter().all(|p| (p[0] - 2).abs() + (p[1] - 2).abs() <= 2), "nærmest først: {got:?}");
    }

    #[test]
    fn only_matching_blocks_with_room_in_front_count() {
        // x er en anden blok: den bruges ikke, og fladen går ikke igennem den
        let got = run(&["#x#"], [0, 0, 0], [0, 0, 1], 64);
        assert_eq!(got, vec![[0, 0, 1]]);
        // en blok foran [1,0] (i z = 1) stopper netop den
        let mut w = world(&["###"]);
        w.insert(([1, 0, 1], 'x'));
        let at = |p: Pos| w.iter().find(|(q, _)| *q == p).map(|(_, c)| *c);
        let got = plan([0, 0, 0], [0, 0, 1], 64, |p| at(p) == Some('#'), |p| at(p).is_none());
        assert_eq!(got, vec![[0, 0, 1]], "vejen går kun gennem brugbare blokke");
    }

    #[test]
    fn an_l_shape_and_a_hole_follow_the_surface() {
        let got = run(&["#..", "#..", "###"], [0, 0, 0], [0, 0, 1], 64);
        assert_eq!(got.len(), 5);
        let got = run(&["###", "#.#", "###"], [0, 0, 0], [0, 0, 1], 64);
        assert_eq!(got.len(), 8, "hullet i midten fyldes ikke");
        assert!(!got.contains(&[1, 1, 1]));
    }

    #[test]
    fn a_floor_grows_up_and_a_wall_sideways() {
        // gulv: blokke i y = 0 over x/z; klik på toppen
        let floor: HashSet<Pos> = (0..3).flat_map(|x| (0..3).map(move |z| [x, 0, z])).collect();
        let got = plan([1, 0, 1], [0, 1, 0], 64, |p| floor.contains(&p), |p| !floor.contains(&p));
        assert_eq!(got.len(), 9);
        assert!(got.iter().all(|p| p[1] == 1));
        // væg langs x = 0, klik fra siden (x-)
        let wall: HashSet<Pos> = (0..2).flat_map(|y| (0..2).map(move |z| [0, y, z])).collect();
        let got = plan([0, 0, 0], [-1, 0, 0], 64, |p| wall.contains(&p), |p| !wall.contains(&p));
        assert_eq!(got.len(), 4);
        assert!(got.iter().all(|p| p[0] == -1));
    }

    #[test]
    fn nothing_without_room_or_a_bad_face() {
        assert!(run(&["##"], [0, 0, 0], [0, 0, 1], 0).is_empty());
        assert!(run(&["##"], [0, 0, 0], [1, 1, 0], 64).is_empty(), "ingen flade");
        assert!(run(&["##"], [5, 5, 0], [0, 0, 1], 64).is_empty(), "klik på luft");
        // klik på siden af et 2 × 1-stykke ud mod naboen: der er ikke plads
        assert!(run(&["##"], [0, 0, 0], [1, 0, 0], 64).is_empty());
    }

    #[test]
    fn a_huge_surface_is_scanned_only_so_far() {
        // en uendelig flade: højst MAX_SCAN kilder ses, og grænsen holder
        let got = plan([0, 0, 0], [0, 1, 0], 128, |p| p[1] == 0, |p| p[1] == 1);
        assert_eq!(got.len(), 128);
    }

    #[test]
    fn a_double_slab_costs_two() {
        let p = |k: &str, v: &str| (k.to_owned(), v.to_owned());
        assert_eq!(cost(&[p("type", "double"), p("waterlogged", "false")]), 2);
        assert_eq!(cost(&[p("type", "bottom")]), 1);
        assert_eq!(cost(&[p("axis", "y")]), 1);
    }

    fn action(tick: u64, n: usize) -> Action<u8> {
        Action { dim: "minecraft:overworld".into(), positions: vec![[0, 0, 0]; n], state: 1, item: "minecraft:stone".into(), per_block: 1, tick, restore: Vec::new() }
    }

    #[test]
    fn undo_keeps_the_last_three_for_five_minutes() {
        let mut log = UndoLog::default();
        for t in 0..5 {
            log.push(action(t, 1));
        }
        log.push(action(9, 0));
        assert_eq!(log.len(), KEEP, "en tom handling gemmes ikke");
        assert_eq!(log.pop(10).map(|a| a.tick), Some(4));
        assert_eq!(log.pop(10).map(|a| a.tick), Some(3));
        assert_eq!(log.pop(3 + MAX_AGE + 1), None, "for gammel");
        assert!(log.is_empty());
        assert_eq!(refund(5, 2), 10);
        assert_eq!(refund(5, 0), 0);
    }

    #[test]
    fn only_whole_plain_blocks_with_an_item_can_be_copied() {
        assert_eq!(refusal("minecraft:stone", false, None, None, true), None);
        // trapper og halvplader har half=top/bottom, ikke upper/lower
        assert_eq!(refusal("minecraft:oak_stairs", false, None, Some("bottom"), true), None);
        assert_eq!(refusal("minecraft:air", false, None, None, false), Some(Refusal::Air));
        assert_eq!(refusal("minecraft:chest", true, None, None, true), Some(Refusal::HoldsThings));
        assert_eq!(refusal("minecraft:oak_door", false, None, Some("lower"), true), Some(Refusal::TwoPart));
        assert_eq!(refusal("minecraft:red_bed", true, Some("foot"), None, true), Some(Refusal::HoldsThings));
        assert_eq!(refusal("minecraft:wall_torch", false, None, None, false), Some(Refusal::NoItem));
    }

    #[test]
    fn the_layer_is_capped_by_what_you_can_pay_for() {
        assert_eq!(layer_limit(Tier::Iron, false, 100, 1), 16);
        assert_eq!(layer_limit(Tier::Iron, false, 5, 1), 5);
        assert_eq!(layer_limit(Tier::Iron, false, 5, 2), 2);
        assert_eq!(layer_limit(Tier::Iron, true, 0, 1), 16);
        assert_eq!(layer_limit(Tier::Wood, false, 0, 1), 0);
    }

    #[test]
    fn the_leveler_takes_the_exposed_layer_across_diagonals() {
        // et "bjerg": alt med y <= 0 er fast; klik på toppen ved (0,0,0)
        let solid = |p: Pos| p[1] <= 0 && p[0].abs() <= 5 && p[2].abs() <= 5;
        let open = |p: Pos| !solid(p);
        let layer = level_layer([0, 0, 0], [0, 1, 0], 10_000, solid, open, |_| true);
        assert_eq!(layer.len(), 121, "hele toplaget 11x11");
        assert!(layer.iter().all(|p| p[1] == 0));
        assert_eq!(layer[0], [0, 0, 0], "nærmest først");
        // to "træer", der kun rører hinanden på skrå, tages i samme klik
        let trees = |p: Pos| p[1] == 5 && (p == [0, 5, 0] || p == [1, 5, 1]);
        assert_eq!(level_layer([0, 5, 0], [0, 1, 0], 100, trees, |p| !trees(p), |_| true).len(), 2);
        // grænsen og en lukket flade
        assert_eq!(level_layer([0, 0, 0], [0, 1, 0], 7, solid, open, |_| true).len(), 7);
        assert!(level_layer([0, -1, 0], [0, 1, 0], 100, solid, open, |_| true).is_empty(), "under toppen er der ikke blottet");
        // shift: kun "sten" (x deleligt med 3) tages, men laget findes hen over "græsset" imellem
        let stone = |p: Pos| p[0] % 3 == 0;
        let only = level_layer([0, 0, 0], [0, 1, 0], 10_000, solid, open, stone);
        assert_eq!(only.len(), 3 * 11, "rækkerne x = -3, 0 og 3");
        assert!(only.iter().all(|p| stone(*p)));
    }

    #[test]
    fn the_leveler_leaves_containers_plants_and_bedrock() {
        assert!(removable("minecraft:stone", false, false));
        assert!(removable("minecraft:oak_leaves", false, false));
        assert!(!removable("minecraft:air", false, true));
        assert!(!removable("minecraft:cave_air", false, false));
        assert!(!removable("minecraft:chest", true, false));
        assert!(!removable("minecraft:short_grass", false, true));
        assert!(!removable("minecraft:bedrock", false, false));
        assert!(!removable("minecraft:water", false, true));
    }
}
