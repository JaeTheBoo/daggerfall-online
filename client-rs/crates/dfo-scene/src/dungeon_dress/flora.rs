//! src/world/dungeon/dungeonFlora.js: the seabed under a dungeon's water. Daggerfall ships seabed flats (TEXTURE.105 and .106) and
//! stands them nowhere; every flooded block grows them on its submerged floors. A spot is in its own block, a metre
//! under that block's water, on a floor level a metre all round, clear of doors, markers and the layout's flats,
//! inside a room with space for the plant; the spread takes the least hash first, then the farthest spot, 2.4 m from
//! every plant in the dungeon. Sizes are the classic records', never a texture mod's.

use super::fires::{d2, enemy_marks, item_marks, ring_of, transform_point, Collider};
use super::{DressBlock, V3};
use crate::dungeon::{hash32, RDB_SIDE};
use crate::mat::{multiply, trs};
use crate::GLOBAL_SCALE;

/// SEABED: the law's measures (metres).
pub mod seabed {
    pub const DEPTH_M: f64 = 1.0;
    pub const FLAT_NY: f64 = 0.99;
    pub const LEVEL_R: f64 = 0.5;
    pub const REACH_R: f64 = 1.0;
    pub const LEVEL_M: f64 = 0.05;
    pub const DOOR_M: f64 = 1.5;
    pub const MARKER_M: f64 = 1.5;
    pub const FLAT_M: f64 = 1.0;
    pub const STOREY_M: f64 = 3.0;
    pub const SPACING_M: f64 = 2.4;
    pub const CEILING_M: f64 = 10.0;
    pub const ENCLOSED_M: f64 = 30.0;
    pub const ENCLOSED_RAYS: usize = 4;
    pub const CLEAR_M: f64 = 0.1;
    pub const FOOT_M: f64 = 0.06;
    pub const GAP_M: f64 = 0.15;
    pub const PER_BLOCK: usize = 14;
}
use seabed as S;

/// A kind of seabed flat: its name, how often it is picked (out of the weights' sum) and its (archive, record)s.
pub struct FloraKind {
    pub kind: &'static str,
    pub weight: u32,
    pub records: &'static [(u32, u32)],
}

/// FLORA_KINDS. TEXTURE.106 record 6 is a column of bubbles, no plant, and stands nowhere.
pub const FLORA_KINDS: [FloraKind; 5] = [
    FloraKind { kind: "kelp", weight: 4, records: &[(106, 2), (106, 3), (106, 4)] },
    FloraKind {
        kind: "bed",
        weight: 3,
        records: &[(105, 5), (105, 6), (105, 7), (105, 8), (105, 9), (105, 10), (106, 0), (106, 1)],
    },
    FloraKind { kind: "fan", weight: 2, records: &[(105, 1), (105, 2)] },
    FloraKind { kind: "star", weight: 1, records: &[(105, 3), (105, 4)] },
    FloraKind { kind: "reef", weight: 1, records: &[(106, 5), (105, 0)] },
];
pub const FLORA_ARCHIVES: [u32; 2] = [105, 106];
const WEIGHTS: u32 = 11;
const WATER_NONE: f64 = 10000.0;

/// Where round a seed a plant may stand, in order: the seed's own floor, then two rings.
fn spots() -> Vec<[f64; 2]> {
    std::iter::once([0.0, 0.0]).chain(ring_of(1.8)).chain(ring_of(3.6)).collect()
}
fn level_rings() -> Vec<[f64; 2]> {
    ring_of(S::LEVEL_R).into_iter().chain(ring_of(S::REACH_R)).collect()
}

/// N bearings round a spot, turned by a literal cosine and sine (plain products, no sine).
#[allow(clippy::approx_constant)] // the JS's literals, kept to the digit
fn bearings_of(n: usize) -> Vec<[f64; 2]> {
    let (c, s) = match n {
        8 => (0.7071067811865476, 0.7071067811865475),
        16 => (0.9238795325112867, 0.3826834323650898),
        32 => (0.9807852804032304, 0.19509032201612825),
        _ => (0.9951847266721969, 0.0980171403295606),
    };
    let mut out = vec![[0.0, 1.0]];
    while out.len() < n {
        let [x, z] = out[out.len() - 1];
        out.push([x * c + z * s, z * c - x * s]);
    }
    out
}

/// clearanceBearings: enough bearings that no gap at a plant's edge is wider than SEABED.gapM.
pub fn clearance_bearings(half: f64) -> Vec<[f64; 2]> {
    let n = [8, 16, 32].into_iter().find(|&n| (2.0 * std::f64::consts::PI * half) / n as f64 <= S::GAP_M).unwrap_or(64);
    bearings_of(n)
}

/// clearanceHeights: from SEABED.footM to the top, none further apart than SEABED.gapM.
pub fn clearance_heights(height: f64) -> Vec<f64> {
    let n = ((height - S::FOOT_M) / S::GAP_M).ceil().max(1.0);
    (0..=n as usize).map(|i| S::FOOT_M + ((height - S::FOOT_M) * i as f64) / n).collect()
}

/// Squared distance across for a mark within SEABED.storeyM of `p`'s height; inf off its storey.
fn across(m: V3, p: V3) -> f64 {
    if (m[1] - p[1]).abs() < S::STOREY_M {
        (m[0] - p[0]).powi(2) + (m[2] - p[2]).powi(2)
    } else {
        f64::INFINITY
    }
}

/// floraPick: the plant a spot's hash picks.
pub fn flora_pick(h: u32) -> (u32, u32) {
    let mut w = h % WEIGHTS;
    for k in &FLORA_KINDS {
        if w < k.weight {
            return k.records[(h >> 8) as usize % k.records.len()];
        }
        w -= k.weight;
    }
    FLORA_KINDS[0].records[0]
}

/// floraDoors: every action door's middle (its model's box under its matrix; its origin with no vertices) and every
/// exit door's face, in the dungeon's frame. `positions_of(model_id)` the model's vertices.
pub fn flora_doors(blocks: &[DressBlock], positions_of: &dyn Fn(u32) -> Option<Vec<f32>>) -> Vec<V3> {
    let mut out = Vec::new();
    for b in blocks {
        let Some(lay) = &b.layout else { continue };
        let om = trs([b.origin_x, 0.0, b.origin_z], 0.0, 0.0, 0.0, [1.0; 3]);
        for d in &lay.action_doors {
            let m = multiply(&om, &d.matrix);
            let p = positions_of(d.model_id).unwrap_or_default();
            if p.is_empty() {
                out.push([m[12] as f64, m[13] as f64, m[14] as f64]);
                continue;
            }
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for v in p.chunks(3) {
                for k in 0..v.len() {
                    lo[k] = lo[k].min(v[k] as f64);
                    hi[k] = hi[k].max(v[k] as f64);
                }
            }
            out.push(transform_point(&m, (lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0));
        }
        for d in lay.exit_doors.iter().filter(|d| d.exit) {
            let c = match d.centre {
                Some(c) => transform_point(&d.matrix, c[0], c[1], c[2]),
                None => [d.matrix[12] as f64, d.matrix[13] as f64, d.matrix[14] as f64],
            };
            out.push([c[0] + b.origin_x, c[1], c[2] + b.origin_z]);
        }
    }
    out
}

/// The collider's answers: `floor(p)` as (y, ny), `room(p, half_width, height)`.
pub struct FloraProbe<'a> {
    pub floor: &'a dyn Fn(V3) -> Option<(f64, f64)>,
    pub room: &'a dyn Fn(V3, f64, f64) -> bool,
}

fn level_at(probe: &FloraProbe, pos: V3, offsets: &[[f64; 2]]) -> bool {
    offsets.iter().all(|[dx, dz]| {
        (probe.floor)([pos[0] + dx, pos[1], pos[2] + dz])
            .is_some_and(|(y, ny)| ny >= S::FLAT_NY && (y - pos[1]).abs() <= S::LEVEL_M)
    })
}

/// A plant: its foot (the dungeon's frame) and its flat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    pub pos: V3,
    pub archive: u32,
    pub record: u32,
}

/// dungeonFloraPlan: the dungeon's plants in pick order, block by block. `size_of(archive, record)` the classic size
/// (w, h) in metres; `doors` floraDoors' list.
pub fn dungeon_flora_plan(
    blocks: &[DressBlock],
    probe: &FloraProbe,
    size_of: &dyn Fn(u32, u32) -> Option<(f64, f64)>,
    doors: &[V3],
    seed: u32,
) -> Vec<Plant> {
    let mut out: Vec<Plant> = Vec::new();
    let marks: Vec<V3> = item_marks(blocks).into_iter().chain(enemy_marks(blocks)).collect();
    let flats: Vec<V3> = blocks
        .iter()
        .filter_map(|b| b.layout.as_ref().map(|l| (b, l)))
        .flat_map(|(b, l)| l.flats.iter().map(move |f| [f.x + b.origin_x, f.y, f.z + b.origin_z]))
        .collect();
    let (spot_offsets, rings) = (spots(), level_rings());
    for (bi, b) in blocks.iter().enumerate() {
        let Some(lay) = &b.layout else { continue };
        let Some(wl) = lay.water_level.filter(|w| w.is_finite() && *w != WATER_NONE) else { continue };
        let water = -wl * GLOBAL_SCALE;
        let seeds: Vec<V3> = lay
            .markers
            .iter()
            .map(|m| [m.x + b.origin_x, m.y, m.z + b.origin_z])
            .chain(lay.placements.iter().map(|m| [m[12] as f64 + b.origin_x, m[13] as f64, m[14] as f64 + b.origin_z]))
            .collect();
        struct Spot {
            plant: Plant,
            h: u32,
        }
        let mut cands: Vec<Spot> = Vec::new();
        for (si, s) in seeds.iter().enumerate() {
            for (oi, [dx, dz]) in spot_offsets.iter().enumerate() {
                let (x, z) = (s[0] + dx, s[2] + dz);
                if !(x >= b.origin_x && x < b.origin_x + RDB_SIDE && z >= b.origin_z && z < b.origin_z + RDB_SIDE) {
                    continue;
                }
                let Some((fy, ny)) = (probe.floor)([x, s[1], z]) else { continue };
                if ny.is_nan() || ny < S::FLAT_NY || fy > water - S::DEPTH_M {
                    continue;
                }
                let pos = [x, fy, z];
                if doors.iter().any(|&d| d2(d, pos) < S::DOOR_M * S::DOOR_M)
                    || marks.iter().any(|&m| across(m, pos) < S::MARKER_M * S::MARKER_M)
                    || flats.iter().any(|&f| across(f, pos) < S::FLAT_M * S::FLAT_M)
                    || !level_at(probe, pos, &rings)
                {
                    continue;
                }
                let h = hash32(&[seed, bi as u32, si as u32, oi as u32]);
                let fits = |(archive, record): (u32, u32)| {
                    let Some((w, ht)) = size_of(archive, record) else { return false };
                    let half = w / 2.0;
                    if half > S::REACH_R {
                        let foot: Vec<[f64; 2]> =
                            clearance_bearings(half).iter().map(|[x, z]| [x * half, z * half]).collect();
                        if !level_at(probe, pos, &foot) {
                            return false;
                        }
                    }
                    (probe.room)(pos, half + S::CLEAR_M, ht)
                };
                let kelp = FLORA_KINDS[0].records;
                let narrow = kelp[(h >> 16) as usize % kelp.len()];
                if let Some((archive, record)) = [flora_pick(h), narrow].into_iter().find(|&r| fits(r)) {
                    cands.push(Spot { plant: Plant { pos, archive, record }, h });
                }
            }
        }
        // the spread: the least hash first, then farthest-point, ties to the least hash
        let mut chosen: Vec<usize> = Vec::new();
        while chosen.len() < S::PER_BLOCK {
            let (mut best, mut best_d): (Option<usize>, f64) = (None, -1.0);
            for (ci, c) in cands.iter().enumerate() {
                if chosen.contains(&ci) {
                    continue;
                }
                let d = chosen
                    .iter()
                    .map(|&o| cands[o].plant.pos)
                    .chain(out.iter().map(|o| o.pos))
                    .fold(f64::INFINITY, |d, p| d.min(d2(p, c.plant.pos)));
                if d < S::SPACING_M * S::SPACING_M {
                    continue;
                }
                let ranked = if chosen.is_empty() { f64::INFINITY } else { d };
                if ranked > best_d || (ranked == best_d && best.is_some_and(|b| c.h < cands[b].h)) {
                    best = Some(ci);
                    best_d = ranked;
                }
            }
            let Some(b) = best else { break };
            chosen.push(b);
        }
        out.extend(chosen.iter().map(|&c| cands[c].plant));
    }
    out
}

/// colliderFloraProbe's floor: the first surface under a point a metre over p, the dungeon's own face that looks up.
pub fn collider_flora_floor(c: &dyn Collider, p: V3) -> Option<(f64, f64)> {
    let from = [p[0], p[1] + 1.0, p[2]];
    let hit = c.raycast_hit(from, [0.0, -1.0, 0.0], 6.0)?;
    let n = hit.normal?;
    (hit.dist.is_finite() && !hit.back && hit.key == "dungeon").then_some((from[1] - hit.dist, n[1]))
}

/// colliderFloraProbe's room: no face inside the plant's half width from its foot to its top nor over it, a face met
/// from behind refused, a ceiling within SEABED.ceilingM and walls round it.
pub fn collider_flora_room(c: &dyn Collider, p: V3, half: f64, height: f64) -> bool {
    match c.raycast_hit([p[0], p[1] + 0.05, p[2]], [0.0, 1.0, 0.0], S::CEILING_M) {
        Some(up) if up.dist.is_finite() && !up.back && up.dist >= height => {}
        _ => return false,
    }
    let bearings = clearance_bearings(half);
    for y in clearance_heights(height) {
        for &[dx, dz] in &bearings {
            if c.raycast_hit([p[0], p[1] + y, p[2]], [dx, 0.0, dz], half).is_some_and(|h| h.dist.is_finite()) {
                return false;
            }
        }
    }
    let mut walls = 0;
    for [dx, dz] in ring_of(1.0) {
        let Some(hit) = c.raycast_hit([p[0], p[1] + (height / 2.0).min(1.0), p[2]], [dx, 0.0, dz], S::ENCLOSED_M)
        else {
            continue;
        };
        if !hit.dist.is_finite() {
            continue;
        }
        if hit.back {
            return false;
        }
        walls += 1;
    }
    walls >= S::ENCLOSED_RAYS
}
