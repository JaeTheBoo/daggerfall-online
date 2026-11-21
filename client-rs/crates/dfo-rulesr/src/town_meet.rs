//! A town's meet across its pixel's edge (src/world/terrain/townMeet.js): a Bay town standing over an edge its ground
//! cannot meet at the shape grade raises that edge, and the ground about it rises to meet it at the grade. Its meet is
//! read off its own pixel's samples before any meet (townMeetOf); each pixel takes the cones of the towns of its 3 x 3
//! before its own blend (applyTownMeets, meetLiftAt for one point); the meets about a pixel are kept while the ground
//! they were read on stands (townMeetsAbout).
//!
//! townStanding (src/world/terrain/terrainTiles.js) is the part of dfo-terrain's blend_shaped_terrain the meet reads
//! (the town's level and the distance to its stood samples); dfo-terrain keeps it inline, so [`town_standing`] spells it
//! over dfo-terrain's own town_ground_mask and tile_distance. Samples are `x * 129 + y`, y north; the JS's `hDim`
//! parameter is only ever HEIGHTMAP_DIMENSION, and this takes that one.

use dfo_terrain::sampler::{
    HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, SCALED_OCEAN_ELEVATION, STREAMING_TERRAIN_SCALE,
    TERRAIN_SIZE,
};
use dfo_terrain::tiles::WORLD_MAP_TILE_DIM;
use dfo_terrain::town::{shape_field_distance, tile_distance, town_ground_mask};
use indexmap::IndexMap;

const H: usize = HEIGHTMAP_DIMENSION;
const D: usize = WORLD_MAP_TILE_DIM;
const SPAN: usize = H - 1;

/// How far a meet's cone reaches at the most, in samples.
pub const MEET_REACH: f64 = 120.0;
/// The least a town must miss its edge by to raise it, metres.
pub const MEET_MIN_M: f64 = 0.5;
/// A pixel's sides.
pub const MEET_SIDES: [char; 4] = ['N', 'E', 'S', 'W'];
/// How many meets are kept.
pub const MEETS_KEPT: usize = 64;

/// terrainTiles.js SHAPE_GRADE.
const SHAPE_GRADE: f64 = 0.6;

/// shapeGrade(HEIGHTMAP_DIMENSION): the grade as a sample's rise in normalized heights.
pub fn shape_grade() -> f64 {
    SHAPE_GRADE * (TERRAIN_SIZE / SPAN as f64) / (MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE)
}

fn edge_at(side: char, k: usize) -> (usize, usize) {
    match side {
        'N' => (k, SPAN),
        'S' => (k, 0),
        'E' => (SPAN, k),
        _ => (0, k),
    }
}

fn is_water(s: f32) -> bool {
    (s as f64 * MAX_TERRAIN_HEIGHT) as f32 as f64 <= SCALED_OCEAN_ELEVATION
}

/// townStanding's two answers the meet reads: the town's target height (its land's mean, a step over the beach at the
/// least) and each sample's distance to the samples its buildings stand on (`y * 129 + x`). None for a town over no land.
pub fn town_standing(s: &[f32], shape: &[u8], ground: &[f32]) -> Option<(f32, Vec<f64>)> {
    let mask = town_ground_mask(shape, ground);
    let (mut sum, mut n) = (0.0f64, 0usize);
    for y in 0..H {
        for x in 0..H {
            let on = (0..2).any(|dy| {
                (0..2).any(|dx| {
                    let (tx, ty) = (x as i32 + dx - 1, y as i32 + dy - 1);
                    tx >= 0
                        && ty >= 0
                        && (tx as usize) < D
                        && (ty as usize) < D
                        && mask[tx as usize + ty as usize * D] != 0
                })
            });
            let idx = y + x * H;
            if on && !is_water(ground[idx]) {
                sum += f64::from(s[idx]);
                n += 1;
            }
        }
    }
    if n == 0 {
        return None;
    }
    let floor = ((SCALED_BEACH_ELEVATION + 1.0) / MAX_TERRAIN_HEIGHT) as f32;
    let target = ((sum / n as f64) as f32).max(floor);
    let mut stood_at = vec![0u8; H * H];
    for ty in 0..D {
        for tx in 0..D {
            if mask[tx + ty * D] == 0 || shape_field_distance(shape[tx + ty * D]) > 1.0 {
                continue;
            }
            for dy in 0..2 {
                for dx in 0..2 {
                    if ty + dy < H && tx + dx < H {
                        stood_at[(ty + dy) * H + tx + dx] = 1;
                    }
                }
            }
        }
    }
    Some((target, tile_distance(&stood_at, H, H)))
}

/// One raised side: the edge it needs (`r`) beside the edge it has (`e`), 129 samples each.
#[derive(Clone, Debug, PartialEq)]
pub struct MeetEdge {
    pub r: Vec<f32>,
    pub e: Vec<f32>,
}

/// townMeetOf's answer: the town's target and each side's edge (N, E, S, W; None a side that needs none or could not
/// be met whole).
#[derive(Clone, Debug, PartialEq)]
pub struct TownMeet {
    pub target: f32,
    pub edges: [Option<MeetEdge>; 4],
}

/// townMeetOf: `s` the pass's samples, `ground` DFU's own (the blend's water and level).
pub fn town_meet_of(s: &[f32], shape: &[u8], ground: &[f32]) -> Option<TownMeet> {
    let (target, stood) = town_standing(s, shape, ground)?;
    let g = shape_grade();
    let top = g * MEET_REACH;
    let least = MEET_MIN_M / (MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE);
    let mut any = false;
    let edges = MEET_SIDES.map(|side| {
        let (mut e, mut r) = (vec![0f32; H], vec![0f32; H]);
        let (mut moved, mut beyond) = (false, false);
        for k in 0..=SPAN {
            let (x, y) = edge_at(side, k);
            let ev = s[x * H + y];
            let want = f64::from(target) - g * stood[y * H + x];
            e[k] = ev;
            r[k] = if want - f64::from(ev) > least { want as f32 } else { ev };
            if r[k] != ev {
                moved = true;
                beyond = beyond || want > top;
            }
        }
        any = any || moved;
        (moved && !beyond).then_some(MeetEdge { r, e })
    });
    any.then_some(TownMeet { target, edges })
}

/// A town of the 3 x 3 and its meet.
#[derive(Clone, Debug, PartialEq)]
pub struct MeetAt<'a> {
    pub px: i32,
    pub py: i32,
    pub meet: Option<&'a TownMeet>,
}

/// eachRaised: each raised edge sample of the towns about (px, py), in its samples, with its height.
fn each_raised(px: i32, py: i32, meets: &[MeetAt], mut f: impl FnMut(f64, f64, f32)) {
    for m in meets {
        let Some(meet) = m.meet else { continue };
        if (m.px - px).abs() > 1 || (m.py - py).abs() > 1 {
            continue;
        }
        let (ox, oy) = ((m.px - px) as f64 * SPAN as f64, (py - m.py) as f64 * SPAN as f64);
        for (si, side) in MEET_SIDES.iter().enumerate() {
            let Some(edge) = &meet.edges[si] else { continue };
            for k in 0..=SPAN {
                if edge.r[k] != edge.e[k] {
                    let (ex, ey) = edge_at(*side, k);
                    f(ox + ex as f64, oy + ey as f64, edge.r[k]);
                }
            }
        }
    }
}

/// applyTownMeets: `s` (a pixel's samples before any blend) raised to the highest cone a raised edge stands over each.
/// Answers how many samples it raised.
pub fn apply_town_meets(s: &mut [f32], px: i32, py: i32, meets: &[MeetAt]) -> usize {
    let g = shape_grade();
    let mut up = vec![0f32; H * H];
    let mut any = false;
    let last = SPAN as f64;
    each_raised(px, py, meets, |kx, ky, r| {
        let r = f64::from(r);
        let reach = r / g;
        let x0 = 0f64.max((kx - reach).ceil()) as usize;
        let x1 = last.min((kx + reach).floor());
        let y0 = 0f64.max((ky - reach).ceil()) as usize;
        let y1 = last.min((ky + reach).floor());
        if x1 < 0.0 || y1 < 0.0 {
            return;
        }
        for x in x0..=x1 as usize {
            for y in y0..=y1 as usize {
                let (dx, dy) = (x as f64 - kx, y as f64 - ky);
                let c = r - g * (dx * dx + dy * dy).sqrt();
                let i = x * H + y;
                if c > f64::from(up[i]) {
                    up[i] = c as f32;
                    any = true;
                }
            }
        }
    });
    let mut n = 0;
    if any {
        for (v, &u) in s.iter_mut().zip(&up) {
            if u > *v {
                *v = u;
                n += 1;
            }
        }
    }
    n
}

/// meetLiftAt: the meets' cone at one sample (x, y) of the pixel, which may lie past its edges, over the land `v`.
pub fn meet_lift_at(px: i32, py: i32, meets: &[MeetAt], x: f64, y: f64, v: f64) -> f32 {
    let g = shape_grade();
    let mut up = v;
    each_raised(px, py, meets, |kx, ky, r| {
        let c = f64::from(r) - g * dfo_motor::jsmath::sqrt((x - kx).powi(2) + (y - ky).powi(2));
        if c > up {
            up = c;
        }
    });
    up as f32
}

/// shapeKey: a town's outline's key, its pixel and its bytes' FNV-1a (base 36).
pub fn shape_key(qx: i32, qy: i32, shape: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for (i, &v) in shape.iter().enumerate() {
        if v != 0 {
            h = (h ^ ((i as u32).wrapping_mul(31).wrapping_add(u32::from(v)))).wrapping_mul(0x01000193);
        }
    }
    format!("{qx},{qy}|{}", to_base36(h))
}

fn to_base36(mut v: u32) -> String {
    if v == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while v > 0 {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(v % 36) as usize]);
        v /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// A town about a pixel: its pixel and its outline (townShapeField's codes), as townMeetsHost.js hands them.
#[derive(Clone, Copy, Debug)]
pub struct TownAbout<'a> {
    pub px: i32,
    pub py: i32,
    pub shape: Option<&'a [u8]>,
}

/// A town's meets: on DFU's own ground (`plain`) and, where the shaped ground was asked, on it (`shaped`).
#[derive(Clone, Debug, PartialEq)]
pub struct TownMeets {
    pub px: i32,
    pub py: i32,
    pub plain: Option<TownMeet>,
    pub shaped: Option<TownMeet>,
}

/// The ground a meet was read on: the world (its token), and, on the shaped ground, the landforms' seven inputs
/// (woods, roads, sites, beyond, climates, hills, ranges: each its token).
#[derive(Clone, Debug, PartialEq)]
pub struct MeetGround {
    pub woods: u64,
    pub lf: Option<[u64; 7]>,
}

/// The samples a town's meet is read on: `(s, c)`, the pass's and DFU's own (the same on the plain ground).
pub type Samples = (Vec<f32>, Vec<f32>);

/// The meets read this session (townMeet.js `_meets`): the least recently read let go past MEETS_KEPT.
#[derive(Default)]
pub struct MeetsKept {
    kept: IndexMap<String, (MeetGround, TownMeets)>,
}

impl MeetsKept {
    /// townMeetsAbout: the meets of the towns of (px, py)'s 3 x 3. `shaped` whether the landforms are on; `own` this
    /// pixel's own samples `(s, c)`; `read(qx, qy)` a town's pixel's samples otherwise.
    #[allow(clippy::too_many_arguments)]
    pub fn about(
        &mut self,
        about: &[TownAbout],
        ground: &MeetGround,
        shaped: bool,
        px: i32,
        py: i32,
        own: Option<(&[f32], &[f32])>,
        read: &mut dyn FnMut(i32, i32) -> Samples,
    ) -> Vec<TownMeets> {
        let mut out = Vec::new();
        for q in about {
            let Some(shape) = q.shape else { continue };
            if (q.px - px).abs() > 1 || (q.py - py).abs() > 1 {
                continue;
            }
            let key = format!("{}|{}", shape_key(q.px, q.py, shape), u8::from(shaped));
            if let Some((had, m)) = self.kept.get(&key) {
                let same = had.woods == ground.woods && (!shaped || (had.lf.is_some() && had.lf == ground.lf));
                if same {
                    out.push(m.clone());
                    continue;
                }
            }
            let (s, c) = match own {
                Some((s, c)) if q.px == px && q.py == py => (s.to_vec(), c.to_vec()),
                _ => read(q.px, q.py),
            };
            let m = TownMeets {
                px: q.px,
                py: q.py,
                plain: town_meet_of(&c, shape, &c),
                shaped: if shaped { town_meet_of(&s, shape, &c) } else { None },
            };
            self.kept.shift_remove(&key);
            self.kept.insert(key, (ground.clone(), m.clone()));
            while self.kept.len() > MEETS_KEPT {
                self.kept.shift_remove_index(0);
            }
            out.push(m);
        }
        out
    }
}
