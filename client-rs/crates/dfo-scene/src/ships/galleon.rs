//! `src/world/ships/galleonModel.js`: the galleon's parts built on the bench alone (her hatch covers, doors, gunport
//! shutters, guns, chasers, wheel and binnacle, stove flue, companions and rope ladders), with the measurements and
//! pictures they read (`src/world/ships/galleonArt.js` TEX and GALLEON_TILE). Her hull and castle come out of the Come Sail Away bake,
//! which this does not read.

use super::bench::{add, box_, cross, norm, prism, rope, scl, sub, BoxOpts, Geometry, MeshBench, PrismOpts, Uv, V3};
use crate::makers::js::{cos, round, sin, PI};

/// GALLEON_ARCHIVE: the texture archive her pictures stand in.
pub const GALLEON_ARCHIVE: u32 = 38131;

/// src/world/ships/galleonArt.js TEX: the records, by what wears them.
pub mod tex {
    pub const DECK: u32 = 3;
    pub const TRIM: u32 = 4;
    pub const SPAR: u32 = 7;
    pub const IRON: u32 = 8;
    pub const ROPE: u32 = 10;
    pub const GILT: u32 = 11;
    pub const GRATE: u32 = 12;
    pub const LID: u32 = 13;
    pub const DOOR: u32 = 14;
}

/// src/world/ships/galleonArt.js GALLEON_TILE: metres a tile, u then v.
pub mod tile {
    pub const DECK: [f64; 2] = [2.0, 2.0];
    pub const TRIM: [f64; 2] = [2.0, 2.0];
    pub const SPAR: [f64; 2] = [2.0, 2.0];
    pub const IRON: [f64; 2] = [2.0, 2.0];
    pub const GILT: [f64; 2] = [1.0, 1.0];
    pub const GRATE: [f64; 2] = [1.0, 1.0];
}

/// MEASURED: her measurements in the boat's frame (metres), the ones these parts read.
pub mod measured {
    pub const MAIN_DECK_Y: f64 = 6.202;
    pub const GUN_DECK_Y: f64 = 1.0829;
    pub const CASTLE_ROOF_Y: f64 = 11.018;
    pub const PORT_Z: [f64; 5] = [-7.595, -4.417, -0.714, 2.8105, 6.5135];
    pub const PORT_SILL_Y: f64 = 1.561;
    pub const PORT_TOP_Y: f64 = 2.926;
    pub const KNUCKLE_Y: f64 = 2.484;
    pub const HATCH_COVER_UNDER_Y: f64 = 6.09;
    /// hatchAft / hatchFore: (z0, z1, halfX).
    pub const HATCH_AFT: [f64; 3] = [-5.971, -3.178, 1.071];
    pub const HATCH_FORE: [f64; 3] = [3.318, 6.111, 1.071];
    /// gangway: (z0, z1, sillY).
    pub const GANGWAY: [f64; 3] = [-0.5818, 1.5781, 6.3156];
}

/// HELM: the wheel's hub on the castle's roof, and its radius.
pub const HELM_HUB: [f64; 3] = [0.0, measured::CASTLE_ROOF_Y + 0.72, -12.9];
pub const HELM_WHEEL_R: f64 = 0.4;
/// GUN: the barrel's muzzle (its frame) and its axis's height over the waterline; the chasers' height.
pub const GUN_MUZZLE_X: f64 = 1.75;
pub const GUN_AXIS_Y: f64 = 2.2435;
pub const GUN_CHASER_Y: f64 = 7.45;
/// STOVE.r and STOVE.seat: the flue's radius and how far it seats into the cowl.
pub const STOVE_R: f64 = 0.14;
pub const STOVE_SEAT: f64 = 0.03;
/// MANROPE: a manrope's radius and its clearance under a shut hatch cover.
pub const MANROPE_R: f64 = 0.03;
pub const MANROPE_CLEAR: f64 = 0.02;
/// DOOR_THICK: a door leaf's thickness.
pub const DOOR_THICK: f64 = 0.08;
/// HATCH_OPEN_DEG: how far a hatch cover swings open.
pub const HATCH_OPEN_DEG: f64 = -178.0;

/// LID: a gunport shutter's stations, rows (heights, top down) by columns (along her), its thickness, its inner
/// face's gap off her planking and its hinge eyes' radius.
pub fn lid_rows() -> [f64; 4] {
    let top = measured::PORT_TOP_Y + 0.07;
    [top, measured::KNUCKLE_Y, measured::PORT_SILL_Y, top - 1.554]
}
pub const LID_COLS: [f64; 5] = [-0.434, -0.217, 0.0, 0.217, 0.434];
pub const LID_THICK: f64 = 0.098;
pub const LID_GAP: f64 = 0.003;
pub const LID_EYE_R: f64 = 0.04;

/// LID_FIT: each port's shutter fit, her half-breadth at each of LID's stations (rows by columns), aft to fore.
pub const LID_FIT: [[[f64; 5]; 4]; 5] = [
    [
        [5.788, 5.795, 5.795, 5.795, 5.795],
        [5.858, 5.858, 5.858, 5.858, 5.858],
        [5.773, 5.773, 5.774, 5.775, 5.775],
        [5.757, 5.758, 5.758, 5.758, 5.758],
    ],
    [
        [5.795, 5.795, 5.795, 5.795, 5.795],
        [5.858, 5.858, 5.858, 5.858, 5.858],
        [5.775, 5.775, 5.775, 5.775, 5.775],
        [5.758, 5.758, 5.758, 5.758, 5.758],
    ],
    [
        [5.795, 5.795, 5.795, 5.795, 5.795],
        [5.858, 5.858, 5.858, 5.858, 5.858],
        [5.775, 5.775, 5.775, 5.775, 5.775],
        [5.758, 5.758, 5.758, 5.758, 5.758],
    ],
    [
        [5.795, 5.795, 5.795, 5.795, 5.795],
        [5.858, 5.858, 5.858, 5.858, 5.858],
        [5.775, 5.775, 5.775, 5.775, 5.775],
        [5.758, 5.758, 5.758, 5.758, 5.758],
    ],
    [
        [5.795, 5.797, 5.797, 5.797, 5.797],
        [5.858, 5.857, 5.855, 5.853, 5.852],
        [5.775, 5.767, 5.759, 5.751, 5.743],
        [5.758, 5.741, 5.623, 5.505, 5.387],
    ],
];

fn bench() -> MeshBench {
    MeshBench::new(GALLEON_ARCHIVE)
}

fn tiled(tile: [f64; 2]) -> BoxOpts<'static> {
    BoxOpts { tile, ..BoxOpts::default() }
}

/// `hatchCoverGeometry`: a hatch cover of half sizes `half` in its hinge's frame, lying closed with its starboard
/// side on the hinge `drop` under its top and the rest of it to port.
pub fn hatch_cover_geometry(half: V3, drop: f64) -> Option<Geometry> {
    let mut b = bench();
    let [hx, hy, hz] = half;
    let c = [-hx, drop - hy, 0.0];
    box_(&mut b, tex::GRATE, c, half, &BoxOpts { tile: tile::GRATE, skip: &[0, 1, 4, 5], ..BoxOpts::default() });
    box_(&mut b, tex::TRIM, c, half, &BoxOpts { tile: tile::TRIM, skip: &[2, 3], ..BoxOpts::default() });
    for s in [-1.0, 1.0] {
        box_(&mut b, tex::TRIM, [-hx, drop + 0.02, s * (hz - 0.08)], [hx - 0.04, 0.02, 0.08], &tiled(tile::TRIM));
    }
    let x = -hx * 2.0 + 0.25;
    prism(&mut b, tex::IRON, [x, drop, 0.0], [x, drop + 0.06, 0.0], 0.09, 0.09, 6, PrismOpts::default());
    b.finish()
}

/// `hatchHingeDrop`: how far under a cover's top its hinge stands for the cover, opened to `deg`, to lie `clear`
/// over the deck its top stands `over` when shut.
pub fn hatch_hinge_drop(g: &Geometry, over: f64, clear: f64, deg: f64) -> f64 {
    let (s, c) = (sin((deg * PI) / 180.0), cos((deg * PI) / 180.0));
    let low = g.model.positions.chunks_exact(3).fold(f64::INFINITY, |m, p| m.min(p[0] as f64 * s + p[1] as f64 * c));
    (over + low - clear) / (1.0 - c)
}

/// `doorLeafGeometry`: a door leaf in its hinge's frame, `w` wide to +x, `h` tall, `t` thick forward of it, the
/// whole picture on each face and a strip of it on the edges.
pub fn door_leaf_geometry(w: f64, h: f64, t: f64) -> Option<Geometry> {
    let mut b = bench();
    let uv = |fi: usize, k: usize| -> Uv {
        let q = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]][k];
        match fi {
            4 => [1.0 - q[0], q[1]],
            5 => q,
            _ => [q[0] * 0.08, q[1]],
        }
    };
    let o = BoxOpts { uv_face: Some(&uv), ..BoxOpts::default() };
    box_(&mut b, tex::DOOR, [w / 2.0, h / 2.0, t / 2.0], [w / 2.0, h / 2.0, t / 2.0], &o);
    b.finish()
}

/// `lidGeometry`'s answer: the shutter, its hinge's pin out from her centreline, and its solid plates.
pub struct Lid {
    pub geometry: Option<Geometry>,
    pub xh: f64,
    pub collider: Option<Geometry>,
}

/// `lidGeometry`: a gunport shutter on side `s` (1 starboard, -1 port) in its hinge's frame, its inner face LID_GAP
/// off her planking at the stations of `fit` (one port's LID_FIT).
pub fn lid_geometry(s: f64, fit: &[[f64; 5]; 4]) -> Lid {
    let rows = lid_rows();
    let (nr, nk, t) = (rows.len(), LID_COLS.len(), LID_THICK);
    let xh = fit[0].iter().fold(f64::NEG_INFINITY, |m, &x| m.max(x));
    let inner: Vec<Vec<V3>> = (0..nr)
        .map(|r| (0..nk).map(|k| [s * (fit[r][k] + LID_GAP - xh), rows[r] - rows[0], LID_COLS[k]]).collect())
        .collect();
    let quad_n = |r: usize, k: usize| {
        let n = norm(cross(sub(inner[r + 1][k + 1], inner[r][k]), sub(inner[r][k + 1], inner[r + 1][k])));
        if n[0] * s < 0.0 {
            scl(n, -1.0)
        } else {
            n
        }
    };
    let outer: Vec<Vec<V3>> = (0..nr)
        .map(|r| {
            (0..nk)
                .map(|k| {
                    let mut n = [0.0; 3];
                    for (rr, kk) in [
                        (r as isize - 1, k as isize - 1),
                        (r as isize - 1, k as isize),
                        (r as isize, k as isize - 1),
                        (r as isize, k as isize),
                    ] {
                        if rr >= 0 && kk >= 0 && rr < nr as isize - 1 && kk < nk as isize - 1 {
                            n = add(n, quad_n(rr as usize, kk as usize));
                        }
                    }
                    add(inner[r][k], scl(norm(n), t))
                })
                .collect()
        })
        .collect();
    let uv = |r: usize, k: usize| -> Uv {
        let u = k as f64 / (nk - 1) as f64;
        [if s > 0.0 { u } else { 1.0 - u }, (rows[r] - rows[nr - 1]) / (rows[0] - rows[nr - 1])]
    };
    let at = |r: usize, k: usize| [(r, k), (r, k + 1), (r + 1, k + 1), (r + 1, k)];
    let mut b = bench();
    for r in 0..nr - 1 {
        for k in 0..nk - 1 {
            let (n, a) = (quad_n(r, k), at(r, k));
            let uvs = a.map(|(i, j)| uv(i, j));
            let [o0, o1, o2, o3] = a.map(|(i, j)| outer[i][j]);
            b.quad(tex::LID, o0, o1, o2, o3, uvs, n);
            let [i0, i1, i2, i3] = a.map(|(i, j)| inner[i][j]);
            b.quad(tex::LID, i0, i1, i2, i3, uvs, scl(n, -1.0));
        }
    }
    let edge_uv = [[0.0, 0.0], [0.1, 0.0], [0.1, 0.1], [0.0, 0.1]];
    let edge = |b: &mut MeshBench, a: V3, bb: V3, c: V3, d: V3, out: V3| b.quad(tex::LID, a, bb, c, d, edge_uv, out);
    for k in 0..nk - 1 {
        edge(&mut b, inner[0][k], inner[0][k + 1], outer[0][k + 1], outer[0][k], sub(inner[0][k], inner[1][k]));
        let l = nr - 1;
        edge(&mut b, inner[l][k], inner[l][k + 1], outer[l][k + 1], outer[l][k], sub(inner[l][k], inner[l - 1][k]));
    }
    for r in 0..nr - 1 {
        edge(&mut b, inner[r][0], inner[r + 1][0], outer[r + 1][0], outer[r][0], sub(inner[r][0], inner[r][1]));
        let l = nk - 1;
        edge(&mut b, inner[r][l], inner[r + 1][l], outer[r + 1][l], outer[r][l], sub(inner[r][l], inner[r][l - 1]));
    }
    for z in [-0.26, 0.26] {
        prism(
            &mut b,
            tex::IRON,
            [0.0, 0.0, z - 0.07],
            [0.0, 0.0, z + 0.07],
            LID_EYE_R,
            LID_EYE_R,
            6,
            PrismOpts::default(),
        );
    }
    let mut solid = bench();
    for r in 0..2 {
        for k in 0..nk - 1 {
            let (n, a) = (quad_n(r, k), at(r, k));
            let [o0, o1, o2, o3] = a.map(|(i, j)| outer[i][j]);
            solid.quad(tex::LID, o0, o1, o2, o3, [[0.0; 2]; 4], n);
            let [i0, i1, i2, i3] = a.map(|(i, j)| inner[i][j]);
            solid.quad(tex::LID, i0, i1, i2, i3, [[0.0; 2]; 4], scl(n, -1.0));
        }
    }
    Lid { geometry: b.finish(), xh, collider: solid.finish() }
}

/// `gunGeometry`: a gun, its carriage and trucks under the barrel, its muzzle down +x, its foot at y 0.
pub fn gun_geometry() -> Option<Geometry> {
    let mut b = bench();
    let axis = GUN_AXIS_Y - measured::GUN_DECK_Y;
    let sm = PrismOpts::smooth();
    for s in [-1.0, 1.0] {
        box_(&mut b, tex::TRIM, [-0.05, axis * 0.46, s * 0.27], [0.62, axis * 0.42, 0.07], &tiled(tile::TRIM));
    }
    box_(&mut b, tex::TRIM, [-0.05, 0.26, 0.0], [0.6, 0.06, 0.22], &tiled(tile::TRIM));
    for x in [-0.48, 0.38] {
        prism(&mut b, tex::TRIM, [x, 0.17, -0.38], [x, 0.17, 0.38], 0.17, 0.17, 8, sm);
    }
    prism(&mut b, tex::IRON, [-0.62, axis, 0.0], [GUN_MUZZLE_X, axis, 0.0], 0.2, 0.13, 10, sm);
    for (x, r) in [(-0.5, 0.215), (0.15, 0.19), (0.8, 0.165)] {
        prism(&mut b, tex::IRON, [x, axis, 0.0], [x + 0.08, axis, 0.0], r, r, 10, sm);
    }
    prism(&mut b, tex::IRON, [GUN_MUZZLE_X - 0.16, axis, 0.0], [GUN_MUZZLE_X, axis, 0.0], 0.165, 0.16, 10, sm);
    prism(&mut b, tex::IRON, [-0.62, axis, 0.0], [-0.8, axis, 0.0], 0.09, 0.05, 8, sm);
    prism(&mut b, tex::IRON, [0.2, axis, -0.33], [0.2, axis, 0.33], 0.065, 0.065, 8, sm);
    for s in [-1.0, 1.0] {
        let line = [[-0.8, axis, 0.0], [-0.4, axis - 0.1, s * 0.5], [0.9, axis - 0.15, s * 0.62]];
        rope(&mut b, tex::ROPE, &line, 0.03);
    }
    b.finish()
}

/// `chaserGeometry`: a light gun on a swivel post `height` tall, its muzzle down +z.
pub fn chaser_geometry(height: f64) -> Option<Geometry> {
    let mut b = bench();
    let o = PrismOpts::default();
    prism(&mut b, tex::TRIM, [0.0; 3], [0.0, height - 0.12, 0.0], 0.11, 0.09, 6, o);
    box_(&mut b, tex::IRON, [0.0, height - 0.06, 0.0], [0.16, 0.06, 0.06], &tiled(tile::IRON));
    prism(&mut b, tex::IRON, [0.0, height, -0.55], [0.0, height, 0.95], 0.11, 0.08, 8, PrismOpts::smooth());
    prism(&mut b, tex::IRON, [0.0, height, -0.55], [0.0, height + 0.04, -0.9], 0.03, 0.03, 4, o);
    b.finish()
}

/// `wheelGeometry`: the ship's wheel, hub at the origin and axle along z: a rim on eight spokes with turned handles,
/// an inner ring, the hub and its brass cap.
pub fn wheel_geometry(rr: f64) -> Option<Geometry> {
    let mut b = bench();
    let n = 16u32;
    let ring_of = |b: &mut MeshBench, r: f64, w: f64, d: f64, rec: u32| {
        for k in 0..n {
            let a0 = (k as f64 / n as f64) * PI * 2.0;
            let a1 = ((k + 1) as f64 / n as f64) * PI * 2.0;
            let p = |a: f64, rr: f64, z: f64| [cos(a) * rr, sin(a) * rr, z];
            let (o0, o1, i0, i1) = (p(a0, r + w, -d), p(a1, r + w, -d), p(a0, r - w, -d), p(a1, r - w, -d));
            let (oo0, oo1, ii0, ii1) = (p(a0, r + w, d), p(a1, r + w, d), p(a0, r - w, d), p(a1, r - w, d));
            let mid = (a0 + a1) / 2.0;
            let out = [cos(mid), sin(mid), 0.0];
            let (u0, u1) = ((k as f64 / n as f64) * 4.0, ((k + 1) as f64 / n as f64) * 4.0);
            let uv = [[u0, 0.0], [u1, 0.0], [u1, 0.1], [u0, 0.1]];
            b.quad(rec, o0, o1, oo1, oo0, uv, out);
            b.quad(rec, i0, i1, ii1, ii0, uv, scl(out, -1.0));
            b.quad(rec, o0, o1, i1, i0, uv, [0.0, 0.0, -1.0]);
            b.quad(rec, oo0, oo1, ii1, ii0, uv, [0.0, 0.0, 1.0]);
        }
    };
    ring_of(&mut b, rr, 0.045, 0.05, tex::TRIM);
    ring_of(&mut b, rr * 0.5, 0.025, 0.035, tex::TRIM);
    let sm = PrismOpts::smooth();
    for k in 0..8 {
        let a = (k as f64 / 8.0) * PI * 2.0;
        let d = [cos(a), sin(a), 0.0];
        prism(&mut b, tex::TRIM, scl(d, 0.1), scl(d, rr + 0.05), 0.028, 0.024, 6, sm);
        prism(&mut b, tex::TRIM, scl(d, rr + 0.05), scl(d, rr + 0.22), 0.032, 0.026, 6, sm);
        let tip = PrismOpts { caps: [true, false], ..sm };
        prism(&mut b, tex::GILT, scl(d, rr + 0.22), scl(d, rr + 0.26), 0.036, 0.0, 6, tip);
    }
    prism(&mut b, tex::TRIM, [0.0, 0.0, -0.1], [0.0, 0.0, 0.1], 0.13, 0.13, 10, sm);
    prism(&mut b, tex::GILT, [0.0, 0.0, -0.1], [0.0, 0.0, -0.16], 0.08, 0.04, 10, sm);
    b.finish()
}

/// `helmPedestalGeometry`: the binnacle box forward of the wheel, the axle's iron to the hub, a lamp hood on top.
/// `hub` is HELM.hub and `y0` the deck it stands on, so the carrack's own binnacle is this one at her numbers.
pub(crate) fn pedestal(mut b: MeshBench, hub: V3, y0: f64) -> Option<Geometry> {
    let [hx, hy, hz] = hub;
    let sm = PrismOpts::smooth();
    box_(&mut b, tex::TRIM, [hx, y0 + 0.48, hz + 0.42], [0.26, 0.48, 0.22], &tiled(tile::TRIM));
    box_(&mut b, tex::GILT, [hx, y0 + 0.99, hz + 0.42], [0.28, 0.03, 0.24], &tiled(tile::GILT));
    prism(&mut b, tex::IRON, [hx, hy, hz + 0.2], [hx, hy, hz + 0.05], 0.05, 0.05, 6, sm);
    prism(&mut b, tex::GILT, [hx, y0 + 1.02, hz + 0.42], [hx, y0 + 1.3, hz + 0.42], 0.16, 0.06, 8, sm);
    b.finish()
}

/// `helmPedestalGeometry`, in her frame.
pub fn helm_pedestal_geometry() -> Option<Geometry> {
    pedestal(bench(), HELM_HUB, measured::CASTLE_ROOF_Y)
}

/// `stoveFlueGeometry`: an iron pipe from `foot` straight up `length`, open at both ends.
pub fn stove_flue_geometry(foot: V3, length: f64) -> Option<Geometry> {
    let mut b = bench();
    let o = PrismOpts { smooth: true, caps: [false, false], tile_v: tile::IRON[1], ..PrismOpts::default() };
    prism(&mut b, tex::IRON, foot, add(foot, [0.0, length, 0.0]), STOVE_R, STOVE_R, 8, o);
    b.finish()
}

/// `companionGeometry`'s answer.
pub struct Companion {
    pub geometry: Option<Geometry>,
    pub bottom_z: f64,
    pub steps: f64,
    pub rise: f64,
    pub run: f64,
}

/// `companionGeometry`: stairs down a hatchway from the main deck at `top_z` to the gun deck at `pitch` degrees,
/// `dir` the way they descend along z: treads, a stringer each side, and a manrope over each up to under the deck.
pub fn companion_geometry(top_z: f64, dir: f64, half_x: f64, pitch: f64, hole_half_x: f64) -> Companion {
    let mut b = bench();
    let (top, bottom) = (measured::MAIN_DECK_Y, measured::GUN_DECK_Y);
    let rise = 0.3;
    let steps = round((top - bottom) / rise);
    let r = (top - bottom) / steps;
    let run = r / libm::tan((pitch * PI) / 180.0);
    let mut i = 1.0;
    while i <= steps {
        let y = top - i * r;
        let (z0, z1) = (top_z + dir * (i - 1.0) * run, top_z + dir * i * run);
        let o = tiled(tile::DECK);
        box_(&mut b, tex::DECK, [0.0, y - 0.04, (z0 + z1) / 2.0], [half_x, 0.04, (z1 - z0).abs() / 2.0 + 0.02], &o);
        i += 1.0;
    }
    let z_end = top_z + dir * steps * run;
    let head_y = measured::HATCH_COVER_UNDER_Y - MANROPE_CLEAR - MANROPE_R;
    for s in [-1.0, 1.0] {
        let a = [s * (half_x + 0.05), top - 0.1, top_z];
        let bb = [s * (half_x + 0.05), bottom + 0.1, z_end];
        let o = PrismOpts { tile_v: 2.0, twist: PI / 4.0, ..PrismOpts::default() };
        prism(&mut b, tex::TRIM, a, bb, 0.09, 0.09, 4, o);
        let (foot, line) = (add(bb, [0.0, 0.95, 0.0]), add(a, [0.0, 0.95, 0.0]));
        let t = (head_y - foot[1]) / (line[1] - foot[1]);
        let head = [foot[0], head_y, foot[2] + (line[2] - foot[2]) * t];
        rope(&mut b, tex::ROPE, &[foot, head, [s * hole_half_x, head_y, head[2]]], MANROPE_R);
    }
    Companion { geometry: b.finish(), bottom_z: z_end, steps, rise: r, run }
}

/// `companionGeometry(topZ, dir)` with the JS's defaults (0.72 a side, 48 degrees, the fore hatch's half width).
pub fn companion_default(top_z: f64, dir: f64) -> Companion {
    companion_geometry(top_z, dir, 0.72, 48.0, measured::HATCH_FORE[2])
}

/// `ropeLadderGeometry`: a rope ladder down her side from the gangway to the water (`s` -1 mirrors it to port).
pub fn rope_ladder_geometry(s: f64) -> Option<Geometry> {
    let mut b = bench();
    let [z0, z1, sill_y] = measured::GANGWAY;
    let zc = (z0 + z1) / 2.0;
    for dz in [-0.24, 0.24] {
        let path = [[s * 5.38, sill_y + 0.15, zc + dz], [s * 5.93, 2.45, zc + dz], [s * 5.93, 0.05, zc + dz]];
        rope(&mut b, tex::ROPE, &path, 0.03);
    }
    let mut y = 0.35;
    while y < sill_y - 0.1 {
        let x = if y > 2.45 { 5.93 - ((y - 2.45) / (sill_y + 0.15 - 2.45)) * (5.93 - 5.38) } else { 5.93 };
        box_(&mut b, tex::TRIM, [s * (x + 0.04), y, zc], [0.03, 0.025, 0.25], &tiled(tile::TRIM));
        y += 0.34;
    }
    b.finish()
}
