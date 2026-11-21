//! The landmarks' law (`src/world/lands/landProps.js`): where they stand and what each is.
//!
//! A zone names its kinds and looks, each a rate, a where (woods, plains, any, the water's edge) and maybe a patch; a
//! site is a cell of its kind's size on the world's lattice, every draw a hash of its world tile, so every client lays
//! the same. Its foot stands wholly on land a landmark may, at the lowest ground about it; the larger stand first.

// the JS's own literals (6.283, 6.283185307, 1.5708): the draws round as its do
#![allow(clippy::approx_constant)]

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use super::mesh::{land_prop_mesh, LandPart, LAND_KINDS, LAND_VARIANTS, VINE_SPAN};
use crate::makers::js::{cos, sin, PI};

/// A landmark's floats, in a set: x, y, z (pixel-local m), yaw (radians), scale, kind (LAND_KINDS' index), variant,
/// look (LAND_LOOKS' index).
pub const LAND_PROP_FLOATS: usize = 8;

/// Each kind's law: its site's cell (tiles) and where in it a site stands, its LODs' reaches (m over its scale) and
/// its farthest draw (m), its steepest ground (degrees), how far its foot sinks (m), whether it has a body, the wind's
/// share its draw takes, and its draw order (the larger first).
#[derive(Clone, Copy, Debug)]
pub struct KindLaw {
    pub cell: usize,
    pub inset: [f64; 2],
    pub lod: [f64; 2],
    pub far: f64,
    pub steep: f64,
    pub sink: f64,
    pub body: bool,
    pub sway: f64,
    pub rank: u32,
}
#[allow(clippy::too_many_arguments)]
const fn law(
    cell: usize,
    inset: [f64; 2],
    lod: [f64; 2],
    far: f64,
    steep: f64,
    sink: f64,
    body: bool,
    sway: f64,
    rank: u32,
) -> KindLaw {
    KindLaw { cell, inset, lod, far, steep, sink, body, sway, rank }
}
/// LAND_KINDS' order: parasol, spire, hist, reeds, vines, grove.
pub const LAND_KIND_LAW: [KindLaw; 6] = [
    law(4, [0.2, 0.8], [100.0, 300.0], 1500.0, 30.0, 0.3, true, 0.03, 2),
    law(8, [0.25, 0.75], [150.0, 480.0], 2200.0, 40.0, 0.6, true, 0.0, 1),
    law(16, [0.3, 0.7], [240.0, 760.0], 2600.0, 26.0, 1.2, true, 0.04, 0),
    law(1, [0.15, 0.85], [30.0, 90.0], 260.0, 20.0, 0.1, false, 0.35, 5),
    law(1, [0.5, 0.5], [40.0, 130.0], 420.0, 6.0, 0.1, false, 0.06, 4),
    law(2, [0.25, 0.75], [70.0, 220.0], 1200.0, 32.0, 0.3, true, 0.14, 3),
];
/// The vines' block (tiles): a vineyard drawn whole, its rows two a tile.
pub const VINE_BLOCK: usize = 8;
/// A patch's block (tiles): a kind with a `patch` stands only in the blocks it draws.
pub const PATCH_BLOCK: usize = 16;
/// The flats keep off a foot by this past its body (m, at its scale).
pub const FLAT_CLEAR: f64 = 1.5;
/// The draws' salts: a band of their own, past the graht-oaks' 70.
pub const LAND_SALT: u32 = 90;
/// The Hist's roots' reach (m, at scale 1): its sink's.
pub const HIST_ROOTS: f64 = 9.0;

/// A look: its kind (LAND_KINDS' index), its variants (each equally drawn), its scale's range, and its submeshes'
/// colours (hex; None a picture in its own colours).
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub kind: usize,
    pub variants: &'static [u32],
    pub scale: [f64; 2],
    pub body: &'static str,
    pub crown: &'static str,
    pub detail: Option<&'static str>,
}
const fn lk(
    kind: usize,
    variants: &'static [u32],
    scale: [f64; 2],
    body: &'static str,
    crown: &'static str,
    detail: Option<&'static str>,
) -> Look {
    Look { kind, variants, scale, body, crown, detail }
}
const PA: usize = 0;
const SP: usize = 1;
/// The looks, by name, in their index order (a landmark's float).
pub const LAND_LOOKS: [(&str, Look); 30] = [
    ("ascadian", lk(PA, &[0, 0, 1], [0.85, 1.2], "#c9b89a", "#6e6040", Some("#d8c8a4"))),
    ("deshaan", lk(PA, &[0, 1], [0.8, 1.1], "#8f8a9c", "#5e4a7c", Some("#f0902a"))),
    ("glowstalk", lk(PA, &[2], [0.8, 1.3], "#7a7466", "#f0902a", Some("#f0902a"))),
    ("telvanni", lk(PA, &[2, 2, 0], [0.9, 1.4], "#9a8468", "#8a5c96", Some("#c8a8d0"))),
    ("xylaria", lk(PA, &[3], [0.8, 1.3], "#5c534c", "#231d1c", None)),
    ("frost", lk(SP, &[2, 0], [0.8, 1.3], "#7d838a", "#e6ecf0", None)),
    ("lichen", lk(SP, &[2, 3], [0.7, 1.1], "#7d7f78", "#a6a68a", None)),
    ("reachstone", lk(SP, &[0, 2, 3], [0.9, 1.4], "#8a7a68", "#9a8a74", None)),
    ("granite", lk(SP, &[2, 0], [0.9, 1.4], "#7c7e82", "#8e9094", None)),
    ("striated", lk(SP, &[1, 2], [0.8, 1.2], "#a46e4c", "#b8865e", None)),
    ("flint", lk(SP, &[2, 3], [0.8, 1.2], "#5f6266", "#767a64", None)),
    ("redstone", lk(SP, &[1, 0], [0.9, 1.4], "#a4583a", "#b8704a", None)),
    ("limestone", lk(SP, &[0, 1, 2], [0.9, 1.4], "#bab2a2", "#cfc8b8", None)),
    ("honey", lk(SP, &[2, 1], [0.8, 1.2], "#b47c4e", "#c4925e", None)),
    ("sandstone", lk(SP, &[1, 0, 2], [0.9, 1.5], "#c07a48", "#cc8c58", None)),
    ("mound", lk(SP, &[4], [0.8, 1.3], "#9c5e3c", "#a86c48", None)),
    ("karst", lk(SP, &[0, 2], [0.8, 1.2], "#9a9890", "#6e7a4e", None)),
    ("basalt", lk(SP, &[0, 2], [0.9, 1.4], "#2e2a28", "#3a3532", None)),
    ("scoria", lk(SP, &[2, 0], [0.9, 1.3], "#5a3a30", "#3a2c28", None)),
    ("menhir", lk(SP, &[3], [0.9, 1.3], "#6f7068", "#6a7a52", None)),
    ("hist", lk(2, &[0, 1, 2], [0.85, 1.15], "#5a4c3e", "#3f5a2c", Some("#6e7a4c"))),
    ("reed", lk(3, &[0, 0, 2], [0.85, 1.2], "#8a9a5a", "#6a7a40", None)),
    ("cane", lk(3, &[1], [0.9, 1.2], "#9aa860", "#6a7a40", None)),
    ("vine", lk(4, &[0, 1], [1.0, 1.0], "#6e5840", "#4e6a30", None)),
    ("cherry", lk(5, &[0], [0.85, 1.15], "#5c3a30", "#e2a6bc", Some("#eab4c8"))),
    ("ginkgo", lk(5, &[1], [0.85, 1.15], "#6a6050", "#d4b23c", Some("#dcbc48"))),
    ("maple", lk(5, &[2], [0.85, 1.15], "#5a4a40", "#a8382a", Some("#b84434"))),
    ("aspen", lk(5, &[1], [0.8, 1.1], "#d4d0c4", "#d8a834", Some("#e0b440"))),
    ("ember", lk(5, &[0, 2], [0.7, 1.0], "#4a3a30", "#d0702c", Some("#dc7c34"))),
    ("jester", lk(5, &[0, 2], [0.7, 1.0], "#4a3a30", "#8a4a9a", Some("#9a58a8"))),
];

/// A look's index by its name.
pub fn look_index(name: &str) -> Option<usize> {
    LAND_LOOKS.iter().position(|(n, _)| *n == name)
}

/// A kind's variant's measures at scale 1: its LOD 0's top, reach and stalk; its foot (what stands on the ground);
/// how far round its middle the lowest ground is sought; and its solid parts (none for an unbodied kind).
#[derive(Clone, Debug)]
pub struct Measures {
    pub top: f64,
    pub reach: f64,
    pub stalk: f64,
    pub foot: f64,
    pub sink: f64,
    pub parts: Vec<LandPart>,
}

/// landMeasures: made once a variant (every kind's every variant at first ask), or None past the lists.
pub fn land_measures(kind: usize, variant: u32) -> Option<&'static Measures> {
    static ALL: OnceLock<Vec<Vec<Measures>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        (0..LAND_KINDS.len())
            .map(|k| {
                (0..LAND_VARIANTS[k])
                    .map(|v| {
                        let made = land_prop_mesh(k, v, 0).expect("a listed variant");
                        let sink = match LAND_KINDS[k] {
                            "hist" => HIST_ROOTS,
                            "vines" => 0.6,
                            _ => 0.5f64.max(made.stalk),
                        };
                        let bodied = LAND_KIND_LAW[k].body;
                        Measures {
                            top: made.top,
                            reach: made.reach,
                            stalk: made.stalk,
                            foot: if bodied { 0.5f64.max(made.foot) } else { sink },
                            sink,
                            parts: if bodied { made.parts } else { Vec::new() },
                        }
                    })
                    .collect()
            })
            .collect()
    });
    all.get(kind)?.get(variant as usize)
}

/// A landmark's LOD at `d` metres from the eye over its scale.
pub fn land_lod_of(kind: usize, d: f64) -> usize {
    let l = LAND_KIND_LAW[kind].lod;
    if d < l[0] {
        0
    } else if d < l[1] {
        1
    } else {
        2
    }
}

/// The tile records a foot may stand on: DFU's dirt, grass and stone and the edges between them.
pub const LAND_FOOT_RECORDS: [u8; 11] = [1, 2, 3, 10, 11, 12, 15, 16, 17, 51, 53];
/// The records with water in them (the reeds' `wet`).
pub const WATER_RECORDS: [u8; 5] = [0, 5, 6, 7, 48];
fn foot_ok_rec(r: u8) -> bool {
    LAND_FOOT_RECORDS.contains(&r)
}
fn wet_rec(r: u8) -> bool {
    WATER_RECORDS.contains(&r)
}

/// Where a zone's prop stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    Woods,
    Plains,
    Wet,
    Any,
}
/// One of a tile's owner's props (src/world/tamriel/tamrielLands.js LANDS' `props`): its kind, rate, where, patch and looks' names.
#[derive(Clone, Debug)]
pub struct OwnerProp {
    pub kind: usize,
    pub rate: f64,
    pub at: Where,
    pub patch: Option<f64>,
    pub looks: Vec<&'static str>,
}

/// What landSites asks of a pixel: its first world tile (ox, oz), its side in tiles, a tile's metres, and per tile
/// (index `y * tiles + x`) its owner's props, woods share, record, clearing, slope (degrees) and beach; the ground's
/// height at a point; the world tile's own dice; the kinds any owner names (None: all).
pub struct Sites<'a> {
    pub ox: f64,
    pub oz: f64,
    pub tiles: usize,
    pub tile_m: f64,
    pub owners: &'a dyn Fn(usize) -> Option<&'a [OwnerProp]>,
    pub wood: &'a dyn Fn(usize, usize, usize) -> f64,
    pub tile: &'a dyn Fn(usize) -> u8,
    pub clear: &'a dyn Fn(usize) -> bool,
    pub steep: &'a dyn Fn(usize) -> f64,
    pub beach: &'a dyn Fn(usize) -> bool,
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    pub draw: &'a dyn Fn(f64, f64, u32) -> f64,
    pub named: Option<&'a [usize]>,
}

/// A pixel's landmarks: LAND_PROP_FLOATS each, pixel-local.
pub fn land_sites(a: &Sites) -> Vec<f32> {
    let tiles = a.tiles;
    let tile_m = a.tile_m;
    let mut out: Vec<f64> = Vec::new();
    let mut feet: Vec<f64> = Vec::new(); // [x, z, r] of every landmark stood (m): the smaller keep off them
    let mut kinds: Vec<usize> = (0..LAND_KINDS.len()).filter(|k| a.named.is_none_or(|n| n.contains(k))).collect();
    kinds.sort_by_key(|&k| LAND_KIND_LAW[k].rank);
    let ti_rec = |ti: usize| (a.tile)(ti) & 0x3f;
    let wet_at = |tx: usize, tz: usize| {
        for y in tz.saturating_sub(1)..=(tiles - 1).min(tz + 1) {
            for x in tx.saturating_sub(1)..=(tiles - 1).min(tx + 1) {
                if wet_rec(ti_rec(y * tiles + x)) {
                    return true;
                }
            }
        }
        false
    };
    // whether the foot of radius r about (mx, mz) stands wholly on land a landmark may (a reed's own tile alone)
    let foot_ok = |mx: f64, mz: f64, r: f64, wet: bool| {
        let reach = r + tile_m * 0.5;
        let rt = (reach / tile_m).ceil() as i64;
        let (cx, cz) = ((mx / tile_m).floor() as i64, (mz / tile_m).floor() as i64);
        let top = tiles as i64 - 1;
        for y in 0.max(cz - rt)..=top.min(cz + rt) {
            for x in 0.max(cx - rt)..=top.min(cx + rt) {
                let dx = (x as f64 + 0.5) * tile_m - mx;
                let dz = (y as f64 + 0.5) * tile_m - mz;
                if dx * dx + dz * dz > reach * reach && !(x == cx && y == cz) {
                    continue;
                }
                let ti = y as usize * tiles + x as usize;
                let rec = ti_rec(ti);
                if (a.clear)(ti) || !(foot_ok_rec(rec) || (wet && wet_rec(rec) && rec != 0)) {
                    return false;
                }
            }
        }
        true
    };
    // the lowest ground under the foot (its middle and four points round it)
    let lowest = |mx: f64, mz: f64, r: f64| {
        let mut lo = (a.ground)(mx, mz);
        if r > 0.5 {
            for k in 0..4 {
                let t = k as f64 * 1.5708;
                lo = lo.min((a.ground)(mx + cos(t) * r, mz + sin(t) * r));
            }
        }
        lo
    };
    let kept = |feet: &[f64], mx: f64, mz: f64, r: f64| {
        feet.chunks_exact(3).all(|f| {
            let (dx, dz, rr) = (f[0] - mx, f[1] - mz, f[2] + r);
            dx * dx + dz * dz >= rr * rr
        })
    };
    for &k in &kinds {
        let law = LAND_KIND_LAW[k];
        let s = LAND_SALT + k as u32 * 8;
        let c = law.cell;
        let cells = tiles / c;
        let [in0, in1] = law.inset;
        let cf = c as f64;
        for cy in 0..cells {
            for cx in 0..cells {
                let wx = a.ox + (cx * c) as f64;
                let wz = a.oz + (cy * c) as f64;
                let draw = |salt: u32| (a.draw)(wx, wz, salt);
                let tx = (cx * c) as f64 + cf * (in0 + (in1 - in0) * draw(s));
                let tz = (cy * c) as f64 + cf * (in0 + (in1 - in0) * draw(s + 1));
                let ix = (tiles - 1).min(tx.floor() as usize);
                let iz = (tiles - 1).min(tz.floor() as usize);
                let ti = iz * tiles + ix;
                let Some(prop) = (a.owners)(ti).and_then(|o| o.iter().find(|p| p.kind == k)) else { continue };
                if let Some(patch) = prop.patch {
                    let bx = ix / PATCH_BLOCK * PATCH_BLOCK;
                    let bz = iz / PATCH_BLOCK * PATCH_BLOCK;
                    if (a.draw)(a.ox + bx as f64, a.oz + bz as f64, s + 6) >= patch {
                        continue; // its block's dice: a stand, or none
                    }
                }
                if LAND_KINDS[k] == "vines" {
                    // a vineyard's block, drawn whole by its corner's dice
                    let bx = ix / VINE_BLOCK * VINE_BLOCK;
                    let bz = iz / VINE_BLOCK * VINE_BLOCK;
                    let bc = (bz + VINE_BLOCK / 2) * tiles + bx + VINE_BLOCK / 2;
                    let w = (a.wood)(bx + VINE_BLOCK / 2, bz + VINE_BLOCK / 2, bc);
                    if (a.draw)(a.ox + bx as f64, a.oz + bz as f64, s + 2) >= prop.rate * (1.0 - w) {
                        continue;
                    }
                } else {
                    let u = draw(s + 2);
                    if u >= prop.rate {
                        continue; // past its rate whatever its share
                    }
                    let w = if matches!(prop.at, Where::Woods | Where::Plains) { (a.wood)(ix, iz, ti) } else { 0.0 };
                    let share = match prop.at {
                        Where::Woods => w,
                        Where::Plains => 1.0 - w,
                        Where::Wet => {
                            if wet_at(ix, iz) {
                                1.0
                            } else {
                                0.0
                            }
                        }
                        Where::Any => 1.0,
                    };
                    if u >= prop.rate * share {
                        continue;
                    }
                }
                if (a.steep)(ti) > law.steep || ((a.beach)(ti) && LAND_KINDS[k] != "reeds") {
                    continue;
                }
                let n = prop.looks.len();
                if n == 0 {
                    continue;
                }
                let name = prop.looks[(n - 1).min((draw(s + 3) * n as f64).floor() as usize)];
                let Some(li) = look_index(name) else { continue };
                let look = &LAND_LOOKS[li].1;
                if look.kind != k {
                    continue;
                }
                let nv = look.variants.len();
                let variant = look.variants[(nv - 1).min((draw(s + 4) * nv as f64).floor() as usize)];
                if variant >= LAND_VARIANTS[k] {
                    continue;
                }
                let scale = look.scale[0] + (look.scale[1] - look.scale[0]) * draw(s + 5);
                let m = land_measures(k, variant).expect("a listed variant");
                let foot = m.foot * scale;
                let sink_r = m.sink * scale;
                if LAND_KINDS[k] == "vines" {
                    // two rows across the tile, along x, each off every foot along its length, at the lowest of
                    // its middle and its two ends
                    let (fx, fz) = ((ix as f64 + 0.5) * tile_m, (iz as f64 + 0.5) * tile_m);
                    if !foot_ok(fx, fz, 0.0, false) {
                        continue;
                    }
                    let half = VINE_SPAN / 2.0;
                    for f in [0.25, 0.75] {
                        let mx = (ix as f64 + 0.5) * tile_m;
                        let mz = (iz as f64 + f) * tile_m;
                        let q = half / 2.0;
                        if !kept(&feet, mx - q, mz, q) || !kept(&feet, mx, mz, q) || !kept(&feet, mx + q, mz, q) {
                            continue;
                        }
                        let y = lowest(mx, mz, 0.0).min((a.ground)(mx - half, mz)).min((a.ground)(mx + half, mz));
                        out.extend([mx, y - law.sink, mz, 0.0, 1.0, k as f64, variant as f64, li as f64]);
                    }
                    continue;
                }
                let (mx, mz) = (tx * tile_m, tz * tile_m);
                if !foot_ok(mx, mz, foot, LAND_KINDS[k] == "reeds") || !kept(&feet, mx, mz, foot) {
                    continue;
                }
                let yaw = draw(s + 7) * PI * 2.0;
                out.extend([
                    mx,
                    lowest(mx, mz, sink_r) - law.sink * scale,
                    mz,
                    yaw,
                    scale,
                    k as f64,
                    variant as f64,
                    li as f64,
                ]);
                if law.body {
                    feet.extend([mx, mz, foot]);
                }
            }
        }
    }
    out.into_iter().map(|v| v as f32).collect()
}

fn cell_key(v: f64, w: f64) -> i64 {
    ((v / w).floor() as i64 + 1024) * 2048
}

/// The landmarks' feet, a test: whether pixel-local (x, z) stands within a bodied landmark's foot and FLAT_CLEAR or in
/// a vineyard's tile. Its feet are kept in a grid of cells as wide as its widest.
pub struct FeetOff {
    vines: HashSet<i64>,
    cells: HashMap<i64, Vec<f64>>,
    c: f64,
    tile_m: f64,
}

impl FeetOff {
    /// landFeetOff: None for a set that has no bodied landmark and no vineyard.
    pub fn new(props: &[f32], tile_m: f64) -> Option<FeetOff> {
        if props.is_empty() {
            return None;
        }
        let mut vines = HashSet::new();
        let mut feet: Vec<f64> = Vec::new();
        let mut reach = 0f64;
        for p in props.chunks_exact(LAND_PROP_FLOATS) {
            let kind = p[5] as usize;
            if LAND_KINDS.get(kind) == Some(&"vines") {
                vines.insert(cell_key(p[0] as f64, tile_m) + (p[2] as f64 / tile_m).floor() as i64 + 1024);
                continue;
            }
            if !LAND_KIND_LAW.get(kind).is_some_and(|l| l.body) {
                continue;
            }
            let Some(m) = land_measures(kind, p[6] as u32) else { continue };
            let r = (m.foot + FLAT_CLEAR) * p[4] as f64;
            feet.extend([p[0] as f64, p[2] as f64, r]);
            reach = reach.max(r);
        }
        if feet.is_empty() && vines.is_empty() {
            return None;
        }
        let c = tile_m.max(reach);
        let mut cells: HashMap<i64, Vec<f64>> = HashMap::new();
        for f in feet.chunks_exact(3) {
            let k = cell_key(f[0], c) + (f[1] / c).floor() as i64 + 1024;
            cells.entry(k).or_default().extend_from_slice(f);
        }
        Some(FeetOff { vines, cells, c, tile_m })
    }

    /// Whether (x, z) stands on a landmark's foot.
    pub fn stands(&self, x: f64, z: f64) -> bool {
        if !self.vines.is_empty()
            && self.vines.contains(&(cell_key(x, self.tile_m) + (z / self.tile_m).floor() as i64 + 1024))
        {
            return true;
        }
        let (cx, cz) = ((x / self.c).floor() as i64, (z / self.c).floor() as i64);
        for dx in -1..=1 {
            for dz in -1..=1 {
                if let Some(a) = self.cells.get(&((cx + dx + 1024) * 2048 + cz + dz + 1024)) {
                    for f in a.chunks_exact(3) {
                        let (ex, ez) = (x - f[0], z - f[1]);
                        if ex * ex + ez * ez < f[2] * f[2] {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

/// The flats kept off the feet: `flats` less any that stands on a landmark, the rest in their order.
pub fn flats_off_props<F>(flats: &mut Vec<F>, xz: impl Fn(&F) -> (f64, f64), props: &[f32], tile_m: f64) {
    if flats.is_empty() {
        return;
    }
    if let Some(off) = FeetOff::new(props, tile_m) {
        flats.retain(|f| {
            let (x, z) = xz(f);
            !off.stands(x, z)
        });
    }
}

/// A solid body (src/world/propBodies.js's shape, less its flags): its foot `c` pixel-local, its radius and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub c: [f64; 3],
    pub r: f64,
    pub h: f64,
}

/// A landmark's bodies: each solid part one, turned by its yaw as the draw turns its mesh (x' = c x + s z,
/// z' = -s x + c z); none for the reeds and the vines.
pub fn land_prop_bodies(props: &[f32], i: usize) -> Vec<Body> {
    let p = |k: usize| props[i + k] as f64;
    if !(p(5) >= 0.0 && p(6) >= 0.0) {
        return Vec::new(); // a negative or NaN kind or variant is no landmark
    }
    let Some(m) = land_measures(p(5) as usize, p(6) as u32) else { return Vec::new() };
    let (s, c, sn) = (p(4), cos(p(3)), sin(p(3)));
    m.parts
        .iter()
        .map(|q| Body {
            c: [p(0) + (c * q.x + sn * q.z) * s, p(1), p(2) + (-sn * q.x + c * q.z) * s],
            r: 0.3f64.max(q.r) * s,
            h: q.h * s,
        })
        .collect()
}

/// A pixel's landmarks stood: `raw` LAND_PROP_FLOATS a landmark, each kept whole where `keep(x, z)` keeps its foot;
/// the kept set and its bodies, or None for none.
pub fn stand_land_props(raw: &[f32], keep: impl Fn(f64, f64) -> bool) -> Option<(Vec<f32>, Vec<Body>)> {
    let props: Vec<f32> =
        raw.chunks_exact(LAND_PROP_FLOATS).filter(|p| keep(p[0] as f64, p[2] as f64)).flatten().copied().collect();
    if props.is_empty() {
        return None;
    }
    let bodies = (0..props.len()).step_by(LAND_PROP_FLOATS).flat_map(|i| land_prop_bodies(&props, i)).collect();
    Some((props, bodies))
}
