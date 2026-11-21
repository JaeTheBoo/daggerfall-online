//! src/world/dungeon/dungeonFires.js: the dungeon's own fires, a pure law over the layout (its markers, blocks, water and doors) with the
//! collider's answers handed in, so every client stands the same fires and nothing rides the wire.
//!
//! Candidates: every start, enter, treasure and quest marker and fixed treasure (a marker's fire on a ring 2 m out,
//! never on the marker), and every non-border block's centre. Valid: a flat, level floor that looks up, inside a room,
//! over the water, clear of doors, enemies and item markers. Chosen: the entrance fire (or the layout's own by the
//! door), the deep fire, then a farthest-point spread 80 m apart, until clamp(round(blocks / 3), 2, 7); an elite half.
//! Every comparison is a squared distance in plain arithmetic, so a tie is the same tie on every client.

use std::collections::HashSet;

use super::{DressBlock, Hearth, Marker, V3};
use crate::dungeon::{hash32, RDB_SIDE};
use crate::makers::js::round;
use crate::GLOBAL_SCALE;

/// The flame a placed fire draws: TEXTURE.210 record 1, the camp's own.
pub const DUNGEON_FIRE_FLAT: (u32, u32) = (210, 1);
/// The editor markers a fire may stand by (archive 199): start, enter, random treasure, quest spawn, quest item.
pub const FIRE_MARKER_RECORDS: [u32; 5] = [10, 8, 19, 11, 18];
/// The enemy markers a fire keeps clear of (archive 199): random and fixed.
pub const ENEMY_MARKER_RECORDS: [u32; 2] = [15, 16];
/// Fixed treasure's archive: its entries carry an archive, a 199 marker none.
pub const FIXED_TREASURE_ARCHIVE: u32 = 216;
/// src/systems/survival/hearth.js: the archive-210 records that are a fire you can cook over.
pub const HEARTH_ARCHIVE: u32 = 210;
pub const HEARTH_RECORDS: [u32; 3] = [0, 1, 20];

/// DFIRE: the law's measures (metres).
pub mod dfire {
    pub const FLOOR_M: f64 = 4.0;
    pub const FLAT_NY: f64 = 0.99;
    pub const LEVEL_R: f64 = 0.5;
    pub const LEVEL_M: f64 = 0.05;
    pub const ROOM_M: f64 = 1.5;
    pub const REACH_R: f64 = 1.4;
    pub const ITEM_M: f64 = 1.5;
    pub const RING_M: f64 = 2.0;
    pub const DRY_M: f64 = 0.5;
    pub const DOOR_M: f64 = 3.0;
    pub const ENEMY_M: f64 = 8.0;
    pub const ENTRANCE_M: f64 = 25.0;
    pub const SPACING_M: f64 = 80.0;
    pub const STOREY_M: f64 = 6.0;
    pub const WARD_M: f64 = 15.0;
    pub const ANCHOR_M: f64 = 12.0;
    pub const CEILING_M: f64 = 10.0;
    pub const ENCLOSED_M: f64 = 30.0;
    pub const ENCLOSED_RAYS: usize = 4;
    pub const MIN: i64 = 2;
    pub const MAX: i64 = 7;
    pub const PER_BLOCKS: f64 = 3.0;
}
use dfire as D;

const WATER_NONE: f64 = 10000.0;

/// src/systems/survival/hearth.js isHearthFlat: one of the world's own cooking fires.
pub fn is_hearth_flat(archive: u32, record: u32) -> bool {
    archive == HEARTH_ARCHIVE && HEARTH_RECORDS.contains(&record)
}

/// A border block (its name starts with B).
pub fn is_border_block(name: &str) -> bool {
    name.starts_with(['B', 'b'])
}

/// blockWaterY: a block's water plane's y in the dungeon's frame, or -inf for a dry block.
pub fn block_water_y(water_level: Option<f64>) -> f64 {
    match water_level {
        Some(w) if w.is_finite() && w != WATER_NONE => -w * GLOBAL_SCALE,
        _ => f64::NEG_INFINITY,
    }
}

/// dungeonFireCount: clamp(round(blocks / 3), 2, 7); an elite half, at least one.
pub fn dungeon_fire_count(blocks: usize, elite: bool) -> usize {
    let n = round(blocks as f64 / D::PER_BLOCKS).clamp(D::MIN as f64, D::MAX as f64) as usize;
    if elite {
        (n / 2).max(1)
    } else {
        n
    }
}

fn is_fire_marker(m: &Marker) -> bool {
    m.archive == Some(FIXED_TREASURE_ARCHIVE) || (m.archive.is_none() && FIRE_MARKER_RECORDS.contains(&m.record))
}
fn is_enemy_marker(m: &Marker) -> bool {
    m.archive.is_none() && ENEMY_MARKER_RECORDS.contains(&m.record)
}

/// A fire candidate: its spot (the dungeon's frame), its block, whether that block is the start, the block's water
/// plane, and whether it is a marker's (stood on a ring round it) or a block's centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    pub pos: V3,
    pub block: usize,
    pub start: bool,
    pub water: f64,
    pub marker: bool,
}

/// fireCandidates: the candidates in layout order (a palace's castle block stands none).
pub fn fire_candidates(blocks: &[DressBlock]) -> Vec<Candidate> {
    let mut out = Vec::new();
    for (bi, b) in blocks.iter().enumerate() {
        let Some(lay) = &b.layout else { continue };
        if lay.castle_block {
            continue;
        }
        let water = block_water_y(lay.water_level);
        for m in lay.markers.iter().filter(|m| is_fire_marker(m)) {
            let pos = [m.x + b.origin_x, m.y, m.z + b.origin_z];
            out.push(Candidate { pos, block: bi, start: b.starting, water, marker: true });
        }
        if !is_border_block(&b.name) {
            // a block's centre, at the height of its first marker, else zero
            let y0 = lay.markers.iter().find(|m| m.archive.is_none()).map_or(0.0, |m| m.y);
            let half = RDB_SIDE / 2.0;
            let pos = [b.origin_x + half, y0, b.origin_z + half];
            out.push(Candidate { pos, block: bi, start: b.starting, water, marker: false });
        }
    }
    out
}

/// dungeonStart: the starting block's first start marker, in the dungeon's frame.
pub fn dungeon_start(blocks: &[DressBlock]) -> Option<V3> {
    blocks.iter().filter(|b| b.starting).find_map(|b| {
        let m = b.layout.as_ref()?.start_markers.first()?;
        Some([m[0] + b.origin_x, m[1], m[2] + b.origin_z])
    })
}

fn marks(blocks: &[DressBlock], keep: fn(&Marker) -> bool) -> Vec<V3> {
    blocks
        .iter()
        .flat_map(|b| {
            let ms = b.layout.as_ref().map_or(&[][..], |l| &l.markers[..]);
            ms.iter().filter(move |m| keep(m)).map(move |m| [m.x + b.origin_x, m.y, m.z + b.origin_z])
        })
        .collect()
}
/// enemyMarks: every enemy marker, in the dungeon's frame.
pub fn enemy_marks(blocks: &[DressBlock]) -> Vec<V3> {
    marks(blocks, is_enemy_marker)
}
/// itemMarks: every start, enter, treasure, quest and fixed-treasure marker, in the dungeon's frame.
pub fn item_marks(blocks: &[DressBlock]) -> Vec<V3> {
    marks(blocks, is_fire_marker)
}

/// isPalaceLayout: a layout with a castle block in it.
pub fn is_palace_layout(blocks: &[DressBlock]) -> bool {
    blocks.iter().any(|b| b.layout.as_ref().is_some_and(|l| l.castle_block))
}
/// layoutFireCount: dungeonFireCount over the non-border blocks; none in a palace.
pub fn layout_fire_count(blocks: &[DressBlock], elite: bool) -> usize {
    if is_palace_layout(blocks) {
        return 0;
    }
    dungeon_fire_count(blocks.iter().filter(|b| !is_border_block(&b.name)).count(), elite)
}

/// src/world/mat4.js transformPoint over a stored (f32) matrix.
pub(crate) fn transform_point(m: &crate::mat::Mat4, x: f64, y: f64, z: f64) -> V3 {
    let e = |i: usize| m[i] as f64;
    [
        e(0) * x + e(4) * y + e(8) * z + e(12),
        e(1) * x + e(5) * y + e(9) * z + e(13),
        e(2) * x + e(6) * y + e(10) * z + e(14),
    ]
}

/// fireLayoutInputs: every action door and dungeon-exit door (at its face's centre, else its origin) and the layout's
/// own fires at their foot (a fire the law placed is never its own input).
pub fn fire_layout_inputs(blocks: &[DressBlock], hearths: &[Hearth]) -> (Vec<V3>, Vec<V3>) {
    let mut doors = Vec::new();
    for b in blocks {
        let Some(lay) = &b.layout else { continue };
        for d in lay.action_doors.iter().chain(lay.exit_doors.iter().filter(|d| d.exit)) {
            let p = match d.centre {
                Some(c) => transform_point(&d.matrix, c[0], c[1], c[2]),
                None => [d.matrix[12] as f64, d.matrix[13] as f64, d.matrix[14] as f64],
            };
            doors.push([p[0] + b.origin_x, p[1], p[2] + b.origin_z]);
        }
    }
    let existing =
        hearths.iter().filter(|h| !h.placed).map(|h| [h.x, h.law_foot.or(h.foot).unwrap_or(h.y), h.z]).collect();
    (doors, existing)
}

/// layoutHearths: the layout's own fires as rows (`foot` half the classic billboard's height under its centre).
/// `size_of(archive, record)` answers (w, h) in metres, or None.
pub fn layout_hearths(blocks: &[DressBlock], size_of: &dyn Fn(u32, u32) -> Option<(f64, f64)>) -> Vec<Hearth> {
    let mut out = Vec::new();
    for b in blocks {
        let Some(lay) = &b.layout else { continue };
        for f in lay.flats.iter().filter(|f| is_hearth_flat(f.archive, f.record)) {
            let size = size_of(f.archive, f.record);
            out.push(Hearth {
                x: f.x + b.origin_x,
                y: f.y,
                z: f.z + b.origin_z,
                foot: size.map(|(_, h)| f.y - h / 2.0),
                law_foot: None,
                w: size.map(|s| s.0),
                h: size.map(|s| s.1),
                placed: false,
            });
        }
    }
    out
}

pub(crate) fn d2(a: V3, b: V3) -> f64 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    x * x + y * y + z * z
}
/// The deep fire's measure: height counted twice.
fn deep(a: V3, b: V3) -> f64 {
    let (x, y, z) = (a[0] - b[0], 2.0 * (a[1] - b[1]), a[2] - b[2]);
    x * x + y * y + z * z
}
fn sq(m: f64) -> f64 {
    m * m
}

/// Eight points `r` out: the axis bearings, then the diagonals (one IEEE product, no sine).
pub(crate) fn ring_of(r: f64) -> [[f64; 2]; 8] {
    let d = r * std::f64::consts::FRAC_1_SQRT_2;
    [[r, 0.0], [-r, 0.0], [0.0, r], [0.0, -r], [d, d], [d, -d], [-d, d], [-d, -d]]
}

/// The collider's answers: `floor(p)` the floor within DFIRE.floorM under p as (y, ny), `room(p)` the room's rays.
pub struct FireProbe<'a> {
    pub floor: &'a dyn Fn(V3) -> Option<(f64, f64)>,
    pub room: &'a dyn Fn(V3) -> bool,
}

/// What a collider ray meets: its distance, the face's normal (turned to face the ray), whether it struck the
/// face's back, and the bucket it belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub dist: f64,
    pub normal: Option<V3>,
    pub back: bool,
    pub key: String,
}

/// The collider calls the probes read (src/player/collider.js): `raycast_hit` reads every bucket; `raycast_dungeon` is
/// `raycast(.., { only: ['dungeon'] })` (inf for no hit); `penetration_at` findClearFloor's depth test.
pub trait Collider {
    fn raycast_hit(&self, from: V3, dir: V3, far: f64) -> Option<Hit>;
    fn raycast_dungeon(&self, from: V3, dir: V3, far: f64) -> f64;
    fn penetration_at(&self, p: V3) -> f64;
}

/// colliderFireProbe's floor: the first surface under a point a metre over p, the dungeon's own face that looks up.
pub fn collider_fire_floor(c: &dyn Collider, p: V3) -> Option<(f64, f64)> {
    let from = [p[0], p[1] + 1.0, p[2]];
    let hit = c.raycast_hit(from, [0.0, -1.0, 0.0], D::FLOOR_M + 1.0)?;
    let n = hit.normal?;
    (hit.dist.is_finite() && !hit.back && hit.key == "dungeon").then_some((from[1] - hit.dist, n[1]))
}

/// colliderFireProbe's room: a ceiling over it, no wall within DFIRE.roomM of eight chest-height rays, walls round it
/// on at least DFIRE.enclosedRays of them, and the body fits.
pub fn collider_fire_room(c: &dyn Collider, p: V3) -> bool {
    if !c.raycast_dungeon([p[0], p[1] + 0.2, p[2]], [0.0, 1.0, 0.0], D::CEILING_M).is_finite() {
        return false;
    }
    let mut walls = 0;
    for [dx, dz] in ring_of(1.0) {
        let d = c.raycast_dungeon([p[0], p[1] + 0.9, p[2]], [dx, 0.0, dz], D::ENCLOSED_M);
        if d < D::ROOM_M {
            return false;
        }
        if d.is_finite() {
            walls += 1;
        }
    }
    walls >= D::ENCLOSED_RAYS && c.penetration_at([p[0], p[1] + 0.05, p[2]]) < 0.03
}

/// Is the floor level all round `pos`: sixteen samples, DFIRE.levelR then DFIRE.reachR out.
fn level_round(probe: &FireProbe, pos: V3) -> bool {
    ring_of(D::LEVEL_R).into_iter().chain(ring_of(D::REACH_R)).all(|[dx, dz]| {
        (probe.floor)([pos[0] + dx, pos[1], pos[2] + dz])
            .is_some_and(|(y, ny)| ny > D::FLAT_NY && (y - pos[1]).abs() <= D::LEVEL_M)
    })
}

/// landCandidates: each candidate dropped onto its floor and kept only where every rule holds; a marker's lands on
/// the first spot of its ring that keeps every rule.
pub fn land_candidates(
    cands: &[Candidate],
    probe: &FireProbe,
    doors: &[V3],
    enemies: &[V3],
    items: &[V3],
) -> Vec<Candidate> {
    let mut out = Vec::new();
    for c in cands {
        let spots: Vec<V3> = if c.marker {
            ring_of(D::RING_M).iter().map(|[dx, dz]| [c.pos[0] + dx, c.pos[1], c.pos[2] + dz]).collect()
        } else {
            vec![c.pos]
        };
        for at in spots {
            let Some((fy, ny)) = (probe.floor)(at) else { continue };
            if !fy.is_finite() || ny.partial_cmp(&D::FLAT_NY) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            let pos = [at[0], fy, at[2]];
            if pos[1] < c.water + D::DRY_M || doors.iter().any(|&d| d2(d, pos) < sq(D::DOOR_M)) {
                continue;
            }
            let near =
                |m: &V3, r: f64| sq(m[0] - pos[0]) + sq(m[2] - pos[2]) < sq(r) && (m[1] - pos[1]).abs() < D::STOREY_M;
            if enemies.iter().any(|e| near(e, D::ENEMY_M)) || items.iter().any(|m| near(m, D::ITEM_M)) {
                continue;
            }
            if !level_round(probe, pos) || !(probe.room)(pos) {
                continue;
            }
            out.push(Candidate { pos, ..*c });
            break;
        }
    }
    out
}

/// The fire of `list` nearest `p`; a tie to the lesser x, then y, then z.
fn nearest_of(list: &[V3], p: V3) -> Option<V3> {
    list.iter().copied().fold(None, |best, q| match best {
        None => Some(q),
        Some(b) => {
            let (a, bb) = (d2(q, p), d2(b, p));
            let less = q[0] < b[0] || (q[0] == b[0] && (q[1] < b[1] || (q[1] == b[1] && q[2] < b[2])));
            Some(if a < bb || (a == bb && less) { q } else { b })
        }
    })
}

/// chooseFirePlan's answer: the fires in pick order (the index is the fire's key) and the layout's fire taken for the
/// entrance's, or None where the law stood its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirePlan {
    pub fires: Vec<V3>,
    pub door_fire: Option<V3>,
}

/// chooseFirePlan: the entrance fire, the deep fire, the spread. `seed` is the dungeon's locationId.
pub fn choose_fire_plan(valid: &[Candidate], seed: u32, existing: &[V3], start: Option<V3>, count: usize) -> FirePlan {
    struct P {
        pos: V3,
        start: bool,
        tie: u32,
    }
    let mut pool: Vec<P> = valid
        .iter()
        .enumerate()
        .map(|(i, c)| P { pos: c.pos, start: c.start, tie: hash32(&[seed, i as u32, 0x0f1e]) })
        .collect();
    if pool.is_empty() || count == 0 {
        return FirePlan::default();
    }
    let better = |a: &P, b: &P, sa: f64, sb: f64| if sa != sb { sa > sb } else { a.tie < b.tie };
    let clear_of = |p: V3, list: &[V3], m: f64| list.iter().all(|&q| d2(q, p) >= sq(m));
    // the best of `idx` by score, the JS's reduce
    let best_of = |pool: &[P], idx: &[usize], score: &dyn Fn(&P) -> f64| -> Option<usize> {
        idx.iter().copied().fold(None, |best, i| match best {
            Some(b) if !better(&pool[i], &pool[b], score(&pool[i]), score(&pool[b])) => Some(b),
            _ => Some(i),
        })
    };
    let mut chosen: Vec<V3> = Vec::new();
    let from = start.or_else(|| pool.iter().find(|c| c.start).map(|c| c.pos)).unwrap_or(pool[0].pos);
    let all: Vec<usize> = (0..pool.len()).collect();
    let clear: Vec<usize> = all.iter().copied().filter(|&i| clear_of(pool[i].pos, existing, D::ENTRANCE_M)).collect();
    let in_reach: Vec<usize> = clear.iter().copied().filter(|&i| d2(pool[i].pos, from) <= sq(D::ENTRANCE_M)).collect();
    let near_score = |c: &P| -d2(c.pos, from);
    let first = if in_reach.is_empty() {
        let starts: Vec<usize> = clear.iter().copied().filter(|&i| pool[i].start).collect();
        best_of(&pool, &starts, &near_score)
    } else {
        best_of(&pool, &in_reach, &near_score)
    }
    .or_else(|| best_of(&pool, &clear, &near_score));
    let reach = sq(D::ENTRANCE_M).max(first.map_or(f64::INFINITY, |i| d2(pool[i].pos, from)));
    let door_fire = existing.iter().any(|&q| d2(q, from) < reach);
    let adopted = if door_fire { nearest_of(existing, from) } else { None };
    if !door_fire {
        if let Some(i) = first {
            chosen.push(pool.remove(i).pos);
        }
    }
    let want = if door_fire { count - 1 } else { count };
    let anchors = |chosen: &[V3]| -> Vec<V3> { existing.iter().chain(chosen).copied().collect() };
    let anchor_from = chosen.first().copied().unwrap_or(from);
    // the deep fire: the far reach
    if chosen.len() < want {
        let a = anchors(&chosen);
        let idx: Vec<usize> = (0..pool.len()).filter(|&i| clear_of(pool[i].pos, &a, D::SPACING_M)).collect();
        if let Some(i) = best_of(&pool, &idx, &|c: &P| deep(c.pos, anchor_from)) {
            chosen.push(pool.remove(i).pos);
        }
    }
    // the spread: a height band with candidates and no fire first, then farthest-point
    let band = |p: V3| (p[1] / D::STOREY_M).floor() + 0.0; // -0 is 0's band, as in a JS Set
    while chosen.len() < want {
        let a = anchors(&chosen);
        let open: Vec<usize> = (0..pool.len()).filter(|&i| clear_of(pool[i].pos, &a, D::SPACING_M)).collect();
        if open.is_empty() {
            break;
        }
        let lit: HashSet<u64> = a.iter().map(|&p| band(p).to_bits()).collect();
        let unserved: Vec<usize> =
            open.iter().copied().filter(|&i| !lit.contains(&band(pool[i].pos).to_bits())).collect();
        let from2 = if unserved.is_empty() { &open } else { &unserved };
        let score = |c: &P| a.iter().map(|&q| d2(q, c.pos)).fold(f64::INFINITY, f64::min);
        let i = best_of(&pool, from2, &score).expect("open is not empty");
        chosen.push(pool.remove(i).pos);
    }
    FirePlan { fires: chosen, door_fire: adopted }
}

/// inFireWard: is a spawn's spot within DFIRE.wardM of a placed fire?
pub fn in_fire_ward(fires: &[V3], spot: V3) -> bool {
    fires.iter().any(|q| sq(q[0] - spot[0]) + sq(q[1] - spot[1]) + sq(q[2] - spot[2]) < sq(D::WARD_M))
}

/// dungeonFirePlan's answer, with the candidates' and the landed ones' counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DungeonFirePlan {
    pub fires: Vec<V3>,
    pub door_fire: Option<V3>,
    pub candidates: usize,
    pub valid: usize,
}

/// dungeonFirePlan: the whole law. `doors` and `existing` are fireLayoutInputs'; `anchors` the curated blocks'
/// encounters (src/world/dungeon/curatedBlocks.js curatedAnchors' `at`); `cold` a Super dungeon, which stands none.
#[allow(clippy::too_many_arguments)]
pub fn dungeon_fire_plan(
    blocks: &[DressBlock],
    probe: &FireProbe,
    doors: &[V3],
    existing: &[V3],
    seed: u32,
    elite: bool,
    cold: bool,
    anchors: &[V3],
) -> DungeonFirePlan {
    if cold {
        return DungeonFirePlan::default();
    }
    let count = layout_fire_count(blocks, elite);
    let cands = fire_candidates(blocks);
    let valid: Vec<Candidate> = if count > 0 {
        land_candidates(&cands, probe, doors, &enemy_marks(blocks), &item_marks(blocks))
            .into_iter()
            .filter(|c| anchors.iter().all(|&a| d2(a, c.pos) >= sq(D::ANCHOR_M)))
            .collect()
    } else {
        Vec::new()
    };
    let plan = choose_fire_plan(&valid, seed, existing, dungeon_start(blocks), count);
    DungeonFirePlan { fires: plan.fires, door_fire: plan.door_fire, candidates: cands.len(), valid: valid.len() }
}
