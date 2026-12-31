//! Forhåndsvisningen på klienten (history/design.md §2): mens spilleren holder en stav og sigter på en blok, regnes
//! den samme `staff::plan` ud lokalt, og hver blok, staven ville sætte, får et omrids.
//!
//! Klienten spørger ikke serveren: den kender bloktilstandene, staven og inventaret selv. KANi Permissions' zoner og
//! claims kender den ikke, så serveren kan stadig afvise nogle af de viste blokke; det siger actionbaren efter klikket.

use std::sync::Mutex;

use mod_api::{BlockState, ClientHost, CrosshairTarget, GameMode, Hand, HostBlockStates, Identifier, WorldDepth, WorldLine};

use crate::staff::{self, Pos};

/// Omridsets farve (ARGB): lys cyan for byggestavene, rød for nivelleringsstaven, og en svag udgave gennem blokke.
const COLOR: u32 = 0xFF_66E0FF;
const REMOVE_COLOR: u32 = 0xFF_FF5050;
const THROUGH_ALPHA: u32 = 0x50;
const WIDTH: f32 = 2.0;

/// De viste blokke, farven og fladen, de blev regnet ud fra.
static SHOWN: Mutex<(Vec<Pos>, u32, Pos)> = Mutex::new((Vec::new(), COLOR, [0, 1, 0]));

fn set(v: (Vec<Pos>, u32, Pos)) {
    if let Ok(mut g) = SHOWN.lock() {
        *g = v;
    }
}

fn prop(host: &dyn ClientHost, state: BlockState, name: &str) -> Option<String> {
    state.property(&host.block_states(), name).ok().flatten().map(str::to_owned)
}

/// Regn forhåndsvisningen ud (hvert tick).
pub fn tick(host: &dyn ClientHost) {
    set(compute(host).unwrap_or_default());
}

fn compute(host: &dyn ClientHost) -> Option<(Vec<Pos>, u32, Pos)> {
    let Some(CrosshairTarget::Block { pos, state, hit }) = host.crosshair_target() else { return None };
    let pos: Pos = [pos.x, pos.y, pos.z];
    let face = hit.face;
    if !staff::is_face(face) {
        return None;
    }
    // staven i hovedhånden, ellers i offhånden (som når der højreklikkes)
    let held: Vec<_> = Hand::BOTH.iter().filter_map(|h| host.local_held_stack(*h)).collect();
    if held.first().is_some_and(|s| crate::is_leveler(s.item())) {
        return leveling(host, pos, face).map(|v| (v, REMOVE_COLOR, face));
    }
    let tier = held.iter().find_map(|s| crate::tier_of(s.item()))?;
    let block_id = state.block().id(host);
    let item = Identifier::parse(&block_id).ok().and_then(|i| host.item_key(&i));
    let states = host.block_states();
    let has_entity = states.has_block_entity(state).unwrap_or(true);
    let (part, half) = (prop(host, state, "part"), prop(host, state, "half"));
    if staff::refusal(&block_id, has_entity, part.as_deref(), half.as_deref(), item.is_some()).is_some() {
        return None;
    }
    let item = item?;
    let player = host.local_player()?;
    let level = player.level(host)?;
    let props: Vec<(String, String)> = prop(host, state, "type").map(|v| vec![("type".to_owned(), v)]).unwrap_or_default();
    let per_block = staff::cost(&props);
    let free = tier.free() || player.game_mode(host) == Some(GameMode::Creative);
    let have = if free {
        u32::MAX
    } else {
        player.inventory(host).unwrap_or_default().iter().filter(|s| s.item() == item).map(|s| s.count()).sum()
    };
    let limit = staff::layer_limit(tier, free, have, per_block);
    if limit == 0 {
        return None;
    }
    Some((staff::plan(
        pos,
        face,
        limit,
        |q| level.block_state(host, q) == Some(state),
        |q| level.block_state(host, q).is_some_and(|s| states.replaceable(s).unwrap_or(false)),
    ), COLOR, face))
}

/// Nivelleringsstavens lag, med samme regler som serveren (`staff::removable`, `staff::level_layer`).
fn leveling(host: &dyn ClientHost, pos: Pos, face: Pos) -> Option<Vec<Pos>> {
    let player = host.local_player()?;
    let level = player.level(host)?;
    // shift: kun samme slags blok som den, der sigtes på (som serveren)
    let only = player.entity().is_shift_key_down(host) == Some(true);
    let kind = level.block_state(host, pos)?.block();
    let states = host.block_states();
    let removable = |s: BlockState| {
        staff::removable(&s.block().id(host), states.has_block_entity(s).unwrap_or(true), states.replaceable(s).unwrap_or(true))
    };
    Some(staff::level_layer(
        pos,
        face,
        staff::LEVEL_LIMIT,
        |q| level.block_state(host, q).is_some_and(removable),
        |q| level.block_state(host, q).is_some_and(|s| states.replaceable(s).unwrap_or(false)),
        |q| !only || level.block_state(host, q).is_some_and(|s| s.block() == kind),
    ))
}

type Edge = ([i32; 3], [i32; 3]);

/// Kanterne rundt om et lag af blokke i samme plan (vinkelret på `face`): for hver blok kvadratet på forsiden og
/// bagsiden, og kun de kanter, der ikke deles med en nabo i laget. Et lag på 1024 blokke bliver ét omrids (foran og
/// bagved) i stedet for 1024 kasser, som ville sprænge tegnegrænsen pr. billede.
pub fn outline(cells: &[Pos], face: Pos) -> Vec<Edge> {
    let axis = face.iter().position(|v| *v != 0).unwrap_or(1);
    let (u, v) = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let mut count: std::collections::HashMap<Edge, u32> = std::collections::HashMap::new();
    for c in cells {
        for side in [0, 1] {
            let corner = |du: i32, dv: i32| {
                let mut p = *c;
                p[axis] += side;
                p[u] += du;
                p[v] += dv;
                p
            };
            let (a, b, cc, d) = (corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1));
            for (x, y) in [(a, b), (b, cc), (cc, d), (d, a)] {
                let e = if x <= y { (x, y) } else { (y, x) };
                *count.entry(e).or_default() += 1;
            }
        }
    }
    let mut out: Vec<Edge> = count.into_iter().filter(|(_, n)| *n == 1).map(|(e, _)| e).collect();
    out.sort_unstable();
    out
}

/// Linjerne til de viste blokke i farven `color`: omridset både synligt og svagt gennem blokke, løftet en smule fra
/// blokkenes sider, så det ikke flimrer.
pub fn lines(shown: &[Pos], color: u32, face: Pos) -> Vec<WorldLine> {
    let through = (color & 0x00FF_FFFF) | (THROUGH_ALPHA << 24);
    let edges = outline(shown, face);
    let axis = face.iter().position(|v| *v != 0).unwrap_or(1);
    let back = shown.first().map_or(0, |c| c[axis]);
    // bagsiden lidt ind bagved, forsiden lidt ud foran
    let lift = |p: [i32; 3]| {
        let mut f = p.map(f64::from);
        f[axis] += if p[axis] == back { -0.01 } else { 0.01 };
        f
    };
    let mut out = Vec::with_capacity(edges.len() * 2);
    for (a, b) in edges {
        let (from, to) = (lift(a), lift(b));
        out.push(WorldLine::new(from, to, through, WIDTH, WorldDepth::ThroughWalls));
        out.push(WorldLine::new(from, to, color, WIDTH, WorldDepth::Tested));
    }
    out
}

/// Det, der skal tegnes nu.
pub fn current_lines() -> Vec<WorldLine> {
    SHOWN.lock().map(|g| lines(&g.0, g.1, g.2)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_block_is_two_squares() {
        assert_eq!(outline(&[[0, 0, 0]], [0, 1, 0]).len(), 8);
    }

    #[test]
    fn a_layer_is_one_outline_however_big() {
        let row: Vec<Pos> = (0..2).map(|x| [x, 0, 0]).collect();
        assert_eq!(outline(&row, [0, 1, 0]).len(), 2 * 6);
        let square: Vec<Pos> = (0..32).flat_map(|x| (0..32).map(move |z| [x, 5, z])).collect();
        // 1024 blokke: kun randen, 4 x 32 kanter foran og bagved
        assert_eq!(outline(&square, [0, 1, 0]).len(), 2 * 4 * 32);
        assert_eq!(lines(&square, COLOR, [0, 1, 0]).len(), 2 * 2 * 4 * 32);
        // en væg (flade mod øst) ligger i y/z-planet
        let wall: Vec<Pos> = (0..3).map(|y| [7, y, 0]).collect();
        assert!(outline(&wall, [1, 0, 0]).iter().all(|(a, b)| (a[0] == 7 || a[0] == 8) && a[0] == b[0]));
        assert!(lines(&[], REMOVE_COLOR, [0, 1, 0]).is_empty());
    }
}
