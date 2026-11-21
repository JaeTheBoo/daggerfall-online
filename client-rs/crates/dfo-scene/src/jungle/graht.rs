//! The graht-oaks' sites (`src/world/jungle/grahtOaks.js`): where Valenwood's giant trees stand, the storeys' mask
//! under them and their bodies. Each variant's measures are read off its skeleton (`src/world/jungle/grahtOakMesh.js` grahtSkeleton,
//! grahtTrunkRadius and finSection's height and edge, ported here: their meshes are not).

// the JS's own literals (6.283, 6.283185307, 1.5708): the draws round as its do
#![allow(clippy::approx_constant)]

use std::sync::OnceLock;

use crate::lands::props::Body;
use crate::makers::js::{cos, hypot, round, sin, PI};
use crate::makers::meshkit::V3;
use crate::makers::trees::{bezier, tree_rng, within};

/// The graht-oaks' numbers (tiles are DFU's 6.4 m; metres else).
pub mod dials {
    /// a site's cell (tiles: 102.4 m - divides 128)
    pub const CELL: usize = 16;
    /// where in its cell a trunk stands, a share each way
    pub const INSET: [f64; 2] = [0.3, 0.7];
    /// a site's chance of a tree at a whole canopy
    pub const OCCUPANCY: f64 = 0.9;
    /// a tree's scale on its variant's own size
    pub const SCALE: [f64; 2] = [0.84, 1.2];
    /// the most the ground under a foot may rise over its lowest (m, at the tree's scale)
    pub const BURY: f64 = 16.0;
    /// how far under the lowest ground under its foot a tree stands (m)
    pub const SINK: f64 = 0.5;
    /// the jungle trees' own steepest (degrees) for the trunk's tile
    pub const STEEP: f64 = 34.0;
    /// the LODs' reach (m, over the tree's scale)
    pub const LOD: [f64; 2] = [420.0, 1250.0];
    /// the floor's plants keep off the trunk by its radius and this (m, at its scale)
    pub const FLOOR_CLEAR: f64 = 3.0;
    /// the draws' salts
    pub const SALT: u32 = 70;
}
use dials::*;

pub const GRAHT_VARIANTS: usize = 3;
/// A tree's floats, in a set: x, y, z (pixel-local m), yaw (radians), scale, variant.
pub const GRAHT_TREE_FLOATS: usize = 6;
/// A buttress's bodies: one every GRAHT_FIN_STEP along it (m, at scale 1).
pub const GRAHT_FIN_STEP: f64 = 2.5;
/// A body's least radius (m, at scale 1).
pub const GRAHT_FIN_BODY_R: f64 = 1.6;
/// The land a foot may cover: src/world/terrain/terrainTiles.js createLookupTable's rings past the water's (dirt, grass, stone and
/// their transitions).
pub const GRAHT_LAND_RECORDS: [u8; 11] = [1, 2, 3, 10, 11, 12, 15, 16, 17, 51, 53];

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// A skeleton's trunk (grahtSkeleton's `trunk`, the numbers its radius and axis read).
#[derive(Clone, Debug)]
pub struct Trunk {
    pub r0: f64,
    pub r_crown: f64,
    pub r_top: f64,
    pub crown_from: f64,
    pub leader_top: f64,
    pub flare: f64,
    pub flare_h: f64,
    pub lean: [f64; 2],
    pub lean_k: [f64; 2],
    pub lean_p: [f64; 2],
}
/// A buttress: its angle about the trunk, its reach, where it meets the trunk and its edge's snake.
#[derive(Clone, Copy, Debug)]
pub struct Fin {
    pub angle: f64,
    pub reach: f64,
    pub rise: f64,
    pub snake: f64,
}
/// What the law reads of a variant's skeleton.
#[derive(Clone, Debug)]
pub struct Skeleton {
    pub trunk: Trunk,
    pub fins: Vec<Fin>,
    pub height: f64,
    pub crown_r: f64,
}

/// grahtSeed: a variant's seed.
pub fn graht_seed(variant: usize) -> u32 {
    0x47524148 ^ (variant as u32 + 1).wrapping_mul(0x9e3779b1)
}

/// trunkAxis: the trunk's axis at height y (its gentle lean, nothing at the ground).
fn trunk_axis(t: &Trunk, y: f64) -> V3 {
    let yy = y.max(0.0);
    [
        t.lean[0] * (sin(yy / t.lean_k[0] + t.lean_p[0]) - sin(t.lean_p[0])),
        y,
        t.lean[1] * (sin(yy / t.lean_k[1] + t.lean_p[1]) - sin(t.lean_p[1])),
    ]
}

/// grahtTrunkRadius: the trunk's radius at height y, before its flutes.
pub fn graht_trunk_radius(t: &Trunk, y: f64) -> f64 {
    let yy = y.max(0.0);
    if yy >= t.crown_from {
        return lerp(t.r_crown, t.r_top, 1f64.min((yy - t.crown_from) / (t.leader_top - t.crown_from)));
    }
    t.r_crown + (t.r0 - t.r_crown) * libm::pow(1.0 - yy / t.crown_from, 1.4) + t.flare * libm::exp(-yy / t.flare_h)
}

/// finSection's height and edge (`y`, `out`) at `u` (0 its foot, under the ground; 1 its top, on the trunk).
pub fn fin_section(t: &Trunk, f: &Fin, u: f64) -> (f64, f64) {
    let y = -3.0 + (f.rise + 3.0) * u;
    let r0 = graht_trunk_radius(t, y);
    (y, r0 + (f.reach - r0) * libm::pow(1.0 - u, 1.7))
}

/// grahtSkeleton: every draw of a variant's seed in its order, kept to what the law reads.
pub fn graht_skeleton(variant: usize) -> Skeleton {
    let mut rr = tree_rng(graht_seed(variant));
    let r = &mut rr;
    let r0 = within(r, [8.6, 10.2]);
    let r_crown = within(r, [4.8, 5.8]);
    let crown_from = within(r, [74.0, 88.0]);
    let leader_top = within(r, [140.0, 158.0]);
    let lean = [3.5 * (r() * 2.0 - 1.0), 3.5 * (r() * 2.0 - 1.0)];
    let lean_k = [lerp(55.0, 90.0, r()), lerp(55.0, 90.0, r())];
    let lean_p = [r() * 6.283, r() * 6.283];
    let _twist = r();
    let _flutes = r();
    let _flute_phase = r();
    let trunk =
        Trunk { r0, r_crown, r_top: 1.6, crown_from, leader_top, flare: 3.2, flare_h: 9.0, lean, lean_k, lean_p };
    // the buttresses, evenly about the trunk and pushed off even
    let n_fins = round(within(r, [6.0, 8.0])) as usize;
    let fin0 = r() * 6.283;
    let fins = (0..n_fins)
        .map(|k| {
            let angle = fin0 + (k as f64 + (r() - 0.5) * 0.55) * (6.283185307 / n_fins as f64);
            let reach = within(r, [20.0, 24.5]);
            let rise = within(r, [20.0, 32.0]);
            let snake = 3.0 * (r() * 2.0 - 1.0);
            let _root = r();
            let _root_turn = r();
            Fin { angle, reach, rise, snake }
        })
        .collect();
    // the limbs, spiralling up the crown's span; each forked twice; their masses at their ends
    let n_limbs = round(within(r, [7.0, 8.0])) as usize;
    let limb0 = r() * 6.283;
    let span = leader_top - crown_from;
    let mut blobs: Vec<(V3, f64, f64)> = Vec::new(); // c, r, squash
    let blob_at = |r: &mut dyn FnMut() -> f64, blobs: &mut Vec<(V3, f64, f64)>, c: V3, scale_r: f64| {
        let rad = lerp(16.0, 24.0, r()) * scale_r;
        let squash = lerp(0.42, 0.52, r());
        let _seed = r();
        blobs.push((c, rad, squash));
    };
    for k in 0..n_limbs {
        let at = lerp(0.0, 0.62, (k as f64 + r() * 0.8) / n_limbs as f64);
        let y0 = crown_from + at * span;
        let az = limb0 + (k as f64 + (r() - 0.5) * 0.6) * (6.283185307 / n_limbs as f64) * 2.618;
        let len = within(r, [50.0, 70.0]) * (1.0 - 0.35 * at);
        let rise = within(r, [0.28, 0.5]);
        let base = trunk_axis(&trunk, y0);
        let h = [cos(az), 0.0, sin(az)];
        let p0 = [base[0], y0, base[2]];
        let p1 = [p0[0] + h[0] * len * 0.38, y0 + len * rise * 0.5, p0[2] + h[2] * len * 0.38];
        let p2 = [p0[0] + h[0] * len * 0.78, y0 + len * rise * 0.86, p0[2] + h[2] * len * 0.78];
        let p3 = [p0[0] + h[0] * len, y0 + len * rise, p0[2] + h[2] * len];
        let path = [p0, p1, p2, p3];
        let _limb_r0 = r();
        let mut forks: Vec<V3> = Vec::new();
        for t in [0.5, 0.82] {
            let ft = t + (r() - 0.5) * 0.08;
            let side = if r() < 0.5 { -1.0 } else { 1.0 };
            let faz = az + side * within(r, [0.55, 0.95]);
            let flen = len * within(r, [0.36, 0.5]);
            let frise = within(r, [0.3, 0.6]);
            let q0 = bezier(&path, ft);
            let fh = [cos(faz), 0.0, sin(faz)];
            forks.push([q0[0] + fh[0] * flen, q0[1] + flen * frise, q0[2] + fh[2] * flen]);
        }
        // the masses: two at the limb's end, one over its middle, two at each fork's end
        for i in 0..2 {
            let a = r() * 6.283;
            let d = lerp(3.0, 11.0, r());
            let c = [p3[0] + cos(a) * d, p3[1] + lerp(1.0, 6.0, r()), p3[2] + sin(a) * d];
            blob_at(r, &mut blobs, c, if i != 0 { 0.88 } else { 1.08 });
        }
        let mid = bezier(&path, lerp(0.42, 0.6, r()));
        let c = [mid[0], mid[1] + lerp(6.0, 11.0, r()), mid[2]];
        blob_at(r, &mut blobs, c, 0.85);
        for e in &forks {
            for i in 0..2 {
                let a = r() * 6.283;
                let d = lerp(2.0, 9.0, r());
                let c = [e[0] + cos(a) * d, e[1] + lerp(1.0, 6.0, r()), e[2] + sin(a) * d];
                blob_at(r, &mut blobs, c, if i != 0 { 0.8 } else { 0.96 });
            }
        }
        for _ in 0..2 {
            let _p = r();
            let _length = r();
            let _turn = r();
        }
    }
    // the leader's own crown over the trunk's top
    let top = trunk_axis(&trunk, leader_top);
    for i in 0..3 {
        let a = r() * 6.283 + i as f64 * 2.09;
        let d = lerp(5.0, 12.0, r());
        let c = [top[0] + cos(a) * d, leader_top + lerp(2.0, 10.0, r()), top[2] + sin(a) * d];
        let rad = within(r, [16.0, 24.0]) * 1.05;
        let squash = within(r, [0.42, 0.52]);
        let _seed = r();
        blobs.push((c, rad, squash));
    }
    let (mut height, mut crown_r) = (0f64, 0f64);
    for (c, rad, squash) in &blobs {
        height = height.max(c[1] + rad * squash);
        crown_r = crown_r.max(hypot(&[c[0], c[2]]) + rad);
    }
    Skeleton { trunk, fins, height, crown_r }
}

/// A variant's measures at scale 1, off its skeleton.
#[derive(Clone, Debug)]
pub struct GrahtMeasures {
    pub height: f64,
    pub crown_r: f64,
    pub crown_from: f64,
    /// the trunk's radius at a man's height
    pub trunk: f64,
    /// the trunk's radius at the ground
    pub ground: f64,
    /// the farthest a buttress reaches
    pub foot: f64,
    /// every buttress's bodies: [x, z, height] each
    pub fin_bodies: Vec<[f64; 3]>,
}

/// A buttress's bodies in the tree's frame at scale 1, along its cross-section at the ground.
fn fin_bodies(t: &Trunk, f: &Fin) -> Vec<[f64; 3]> {
    let u0 = 3.0 / (f.rise + 3.0);
    let (_, g_out) = fin_section(t, f, u0);
    let rad = [cos(f.angle), sin(f.angle)];
    let mut out = Vec::new();
    let mut d = graht_trunk_radius(t, 0.0) + GRAHT_FIN_STEP * 0.5;
    while d < g_out - 1.0 {
        let (mut lo, mut hi) = (u0, 1.0);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if fin_section(t, f, mid).1 > d {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        out.push([rad[0] * d, rad[1] * d, fin_section(t, f, lo).0]);
        d += GRAHT_FIN_STEP;
    }
    out
}

/// GRAHT_MEASURES: every variant's measures, made once.
pub fn graht_measures() -> &'static [GrahtMeasures] {
    static ALL: OnceLock<Vec<GrahtMeasures>> = OnceLock::new();
    ALL.get_or_init(|| {
        (0..GRAHT_VARIANTS)
            .map(|v| {
                let sk = graht_skeleton(v);
                let t = &sk.trunk;
                GrahtMeasures {
                    height: sk.height,
                    crown_r: sk.crown_r,
                    crown_from: t.crown_from,
                    trunk: graht_trunk_radius(t, 1.5),
                    ground: graht_trunk_radius(t, 0.0),
                    foot: sk.fins.iter().fold(f64::NEG_INFINITY, |m, f| m.max(f.reach)),
                    fin_bodies: sk.fins.iter().flat_map(|f| fin_bodies(t, f)).collect(),
                }
            })
            .collect()
    })
}

/// The largest foot any tree stands (m).
pub fn graht_foot_max() -> f64 {
    graht_measures().iter().fold(f64::NEG_INFINITY, |m, g| m.max(g.foot)) * SCALE[1]
}

/// A tree's LOD at `d` metres from the eye over its scale.
pub fn graht_lod_of(d: f64) -> usize {
    if d < LOD[0] {
        0
    } else if d < LOD[1] {
        1
    } else {
        2
    }
}

/// What grahtSites asks of a pixel: its first world tile, its side in tiles, a tile's metres; the canopy's share at
/// a point, a tile a foot may cover, a tile past the trees' steepest, the ground's height, no trail within r, and the
/// world tile's own dice.
pub struct GrahtSites<'a> {
    pub ox: f64,
    pub oz: f64,
    pub tiles: usize,
    pub tile_m: f64,
    pub share: &'a dyn Fn(f64, f64) -> f64,
    pub grows_on: &'a dyn Fn(usize) -> bool,
    pub steep_at: &'a dyn Fn(usize) -> bool,
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    pub trail_ok: &'a dyn Fn(f64, f64, f64) -> bool,
    pub draw: &'a dyn Fn(f64, f64, u32) -> f64,
}

/// A pixel's graht-oaks: GRAHT_TREE_FLOATS each, pixel-local.
pub fn graht_sites(a: &GrahtSites) -> Vec<f32> {
    let c = CELL;
    let cells = a.tiles / c;
    let (tiles, tile_m) = (a.tiles, a.tile_m);
    let [in0, in1] = INSET;
    let s = SALT;
    let measures = graht_measures();
    let mut out: Vec<f64> = Vec::new();
    for cy in 0..cells {
        for cx in 0..cells {
            let wx = a.ox + (cx * c) as f64;
            let wz = a.oz + (cy * c) as f64;
            let draw = |salt: u32| (a.draw)(wx, wz, salt);
            let tx = (cx * c) as f64 + c as f64 * (in0 + (in1 - in0) * draw(s));
            let tz = (cy * c) as f64 + c as f64 * (in0 + (in1 - in0) * draw(s + 1));
            let (mx, mz) = (tx * tile_m, tz * tile_m);
            if draw(s + 2) >= OCCUPANCY * (a.share)(mx, mz) {
                continue;
            }
            let variant = (GRAHT_VARIANTS - 1).min((draw(s + 3) * GRAHT_VARIANTS as f64).floor() as usize);
            let scale = SCALE[0] + (SCALE[1] - SCALE[0]) * draw(s + 4);
            let foot = measures[variant].foot * scale;
            let (fx, fz) = (tx.floor() as i64, tz.floor() as i64);
            if (a.steep_at)((fz * tiles as i64 + fx) as usize) {
                continue;
            }
            // the whole foot on land a foot may cover: every tile whose middle lies within the foot and a half tile
            let reach = foot + tile_m * 0.5;
            let rt = (reach / tile_m).ceil() as i64;
            let top = tiles as i64 - 1;
            let (mut ok, mut lo, mut hi) = (true, f64::INFINITY, f64::NEG_INFINITY);
            'rows: for y in 0.max(fz - rt)..=top.min(fz + rt) {
                for x in 0.max(fx - rt)..=top.min(fx + rt) {
                    let dx = (x as f64 + 0.5) * tile_m - mx;
                    let dz = (y as f64 + 0.5) * tile_m - mz;
                    if dx * dx + dz * dz > reach * reach {
                        continue;
                    }
                    if !(a.grows_on)((y * tiles as i64 + x) as usize) {
                        ok = false;
                        break 'rows;
                    }
                    let g = (a.ground)((x as f64 + 0.5) * tile_m, (y as f64 + 0.5) * tile_m);
                    if g < lo {
                        lo = g;
                    }
                    if g > hi {
                        hi = g;
                    }
                }
            }
            if !ok || hi - lo > BURY * scale || !(a.trail_ok)(mx, mz, foot) {
                continue;
            }
            let y = lo.min((a.ground)(mx, mz)) - SINK;
            out.extend([mx, y, mz, draw(s + 5) * PI * 2.0, scale, variant as f64]);
        }
    }
    out.into_iter().map(|v| v as f32).collect()
}

/// The storeys' mask: a tile is 1 where its middle lies within a graht-oak's foot and 2 within its trunk (and
/// FLOOR_CLEAR); 0 elsewhere - or None for a pixel with none.
pub fn graht_foot_mask(trees: &[f32], tiles: usize, tile_m: f64) -> Option<Vec<u8>> {
    if trees.is_empty() {
        return None;
    }
    let measures = graht_measures();
    let mut mask = vec![0u8; tiles * tiles];
    let top = tiles as i64 - 1;
    for t in trees.chunks_exact(GRAHT_TREE_FLOATS) {
        let (mx, mz, s) = (t[0] as f64, t[2] as f64, t[4] as f64);
        let Some(m) = measures.get(t[5] as usize) else { continue };
        let foot = m.foot * s + tile_m * 0.5;
        let core = (m.ground + FLOOR_CLEAR) * s + tile_m * 0.5;
        let rt = (foot / tile_m).ceil() as i64;
        let (cx, cz) = ((mx / tile_m).floor() as i64, (mz / tile_m).floor() as i64);
        for y in 0.max(cz - rt)..=top.min(cz + rt) {
            for x in 0.max(cx - rt)..=top.min(cx + rt) {
                let dx = (x as f64 + 0.5) * tile_m - mx;
                let dz = (y as f64 + 0.5) * tile_m - mz;
                let d2 = dx * dx + dz * dz;
                let k = y as usize * tiles + x as usize;
                if d2 <= core * core {
                    mask[k] = 2;
                } else if d2 <= foot * foot && mask[k] == 0 {
                    mask[k] = 1;
                }
            }
        }
    }
    Some(mask)
}

/// A tree's bodies: the trunk to where its limbs begin, and each buttress a run of bodies from the trunk to its foot.
pub fn graht_bodies(trees: &[f32], i: usize) -> Vec<Body> {
    let t = |k: usize| trees[i + k] as f64;
    let (x, y, z, yaw, s) = (t(0), t(1), t(2), t(3), t(4));
    let Some(m) = graht_measures().get(t(5) as usize) else { return Vec::new() };
    let mut out = vec![Body { c: [x, y, z], r: m.trunk * s, h: (m.crown_from + 4.0) * s }];
    let (c, sn) = (cos(yaw), sin(yaw));
    for [bx, bz, bh] in &m.fin_bodies {
        out.push(Body {
            c: [x + (c * bx + sn * bz) * s, y, z + (-sn * bx + c * bz) * s],
            r: GRAHT_FIN_BODY_R * s,
            h: 2f64.max(bh * s + 1.0),
        });
    }
    out
}
