//! The Spire's underside: `src/world/eliteGates/egUndersideModel.js` egUndersidePlan and buildEgUndersideModel. The
//! torn floor, the rock hanging under it ring by ring, the spires of rock round it, the galleries' broken floors, the
//! colonnade hanging upside down and the girders, laid with the mesh kit from one seeded plan (the same on every
//! screen) and packed under the band's archive. Its four pictures (src/world/eliteGates/egBandArt.js) are not painted here.

use super::band_archive;
use super::kit::{MeshKit, Out, V3};
use crate::makers::js::{cos, hypot, round, sin, PI};
use crate::makers::paint::rng;

const TAU: f64 = PI * 2.0;

// EG_UNDERSIDE: the floor's radius, rim corners, rag, slab, depth, rings, waist, taper, jitter, step and seed.
const R: f64 = 44.0;
const SIDES: usize = 32;
const RAG: f64 = 0.1;
const SLAB: f64 = 4.5;
const DEPTH: f64 = 40.0;
const RINGS: usize = 8;
const WAIST: f64 = 0.9;
const TAPER: f64 = 1.35;
const JITTER: f64 = 0.14;
const STEP: f64 = 0.12;
const SEED: u32 = 0xe60f;

// EG_UNDERSIDE_SPIRES.
const SPIRE_N: usize = 10;
const SPIRE_LEN: [f64; 2] = [14.0, 30.0];
const SPIRE_R: [f64; 2] = [2.4, 5.2];
const SPIRE_SIDES: usize = 6;
const SPIRE_RINGS: usize = 5;
const SPIRE_BEND: f64 = 0.08;
const SPIRE_TIP: f64 = 0.2;
const SPIRE_AT: [f64; 2] = [0.45, 0.8];

// EG_UNDERSIDE_GALLERIES.
const GALLERY_N: usize = 6;
const GALLERY_Y: [f64; 2] = [-8.0, -24.0];
const GALLERY_OUT: [f64; 2] = [4.0, 9.0];
const GALLERY_W: [f64; 2] = [6.0, 10.0];
const GALLERY_THICK: f64 = 0.8;

// EG_UNDERSIDE_COLUMNS.
const COLUMN_N: usize = 7;
const COLUMN_LEN: [f64; 2] = [4.0, 9.0];
const COLUMN_R: f64 = 0.6;
const COLUMN_CAP: f64 = 0.85;
const COLUMN_SIDES: u32 = 8;

// EG_UNDERSIDE_GIRDERS.
const GIRDER_N: usize = 6;
const GIRDER_Y: [f64; 2] = [-6.0, -20.0];
const GIRDER_OUT: [f64; 2] = [3.0, 6.0];
const GIRDER_DROOP: f64 = 1.5;
const GIRDER_W: f64 = 0.6;
const GIRDER_H: f64 = 0.8;

/// EG_UNDERSIDE_HAZE: where a spire's broken tip fades into the haze, at the least (the strata's v).
const HAZE: f64 = 0.84;

/// The record each part lays its faces in (EG_UNDERSIDE_DRESS's shape).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dress {
    pub floor: u32,
    pub metal: u32,
    pub rock: u32,
    pub stone: u32,
}

/// EG_UNDERSIDE_DRESS, the fall's: the band's flags, metal, strata and ashlar (src/world/eliteGates/egBandArt.js EG_DRESS).
pub const FALL_DRESS: Dress = Dress { floor: 0, metal: 1, rock: 2, stone: 56 };
/// src/world/eliteGates/egVista.js EG_VISTA_UNDER_DRESS, THE WRECK's overhead copy: the kit's far stone and foundations.
pub const WRECK_DRESS: Dress = Dress { floor: 69, metal: 69, rock: 68, stone: 69 };

fn lerp(r: [f64; 2], u: f64) -> f64 {
    r[0] + (r[1] - r[0]) * u
}

/// egUndersideRockR: the rock's radius `t` down its depth, before its jitter.
pub fn rock_r(t: f64) -> f64 {
    WAIST * R * libm::pow(1.0 - t.clamp(0.0, 1.0), TAPER)
}

/// The strata's v at height `y` (0 the torn lip, 1 the main tip's haze).
fn v_of(y: f64) -> f64 {
    (-y / (SLAB + DEPTH)).clamp(0.0, 1.0)
}

pub struct Ring {
    pub y: f64,
    pub corners: Vec<V3>,
    pub step: f64,
}

pub struct Spire {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub len: f64,
    pub r: f64,
    pub bend_a: f64,
    pub jit: Vec<f64>,
    pub steps: Vec<f64>,
}

pub struct Gallery {
    pub y: f64,
    pub poly: Vec<[f64; 2]>,
}

pub struct Column {
    pub x: f64,
    pub z: f64,
    pub len: f64,
}

/// egUndersidePlan: every draw from one stream, in the JS's order.
pub struct Plan {
    pub rim: Vec<[f64; 2]>,
    pub rings: Vec<Ring>,
    pub tip: V3,
    pub spires: Vec<Spire>,
    pub galleries: Vec<Gallery>,
    pub columns: Vec<Column>,
    pub girders: Vec<(V3, V3)>,
}

pub fn plan() -> Plan {
    let mut rnd = rng(SEED);
    let n = SIDES as f64;
    let rim: Vec<[f64; 2]> = (0..SIDES)
        .map(|k| {
            let a = (k as f64 / n) * TAU;
            let rr = R * (1.0 + RAG * (2.0 * rnd() - 1.0));
            [cos(a) * rr, sin(a) * rr]
        })
        .collect();
    let mut rings = Vec::with_capacity(RINGS);
    for i in 0..RINGS {
        let t = i as f64 / RINGS as f64;
        let y = -SLAB - DEPTH * t;
        let corners = (0..SIDES)
            .map(|k| {
                if i == 0 {
                    // Under the floor, inside its rim.
                    let s = WAIST * (1.0 - 0.04 * rnd());
                    return [rim[k][0] * s, y, rim[k][1] * s];
                }
                let a = (k as f64 / n) * TAU + i as f64 * 0.07;
                let rr = rock_r(t) * (1.0 + JITTER * (2.0 * rnd() - 1.0));
                [cos(a) * rr, y, sin(a) * rr]
            })
            .collect();
        let step = if i > 0 { 1.0 + STEP * (0.6 + 0.8 * rnd()) } else { 1.0 };
        rings.push(Ring { y, corners, step });
    }
    let tx = (rnd() - 0.5) * 3.0;
    let ty = -SLAB - DEPTH - 2.0 * rnd();
    let tip = [tx, ty, (rnd() - 0.5) * 3.0];
    let spires = (0..SPIRE_N)
        .map(|j| {
            let a = (j as f64 / SPIRE_N as f64) * TAU + (rnd() - 0.5) * 0.4;
            let rho = R * lerp(SPIRE_AT, rnd());
            let len = lerp(SPIRE_LEN, rnd());
            let r = lerp(SPIRE_R, rnd());
            let jit = (0..SPIRE_RINGS * SPIRE_SIDES).map(|_| rnd()).collect();
            let steps = (0..SPIRE_RINGS).map(|_| rnd()).collect();
            Spire { x: cos(a) * rho, z: sin(a) * rho, y: -SLAB + 0.5, len, r, bend_a: a, jit, steps }
        })
        .collect();
    let galleries = (0..GALLERY_N)
        .map(|g| {
            let a = (g as f64 / GALLERY_N as f64) * TAU + 0.5 + (rnd() - 0.5) * 0.6;
            let y = lerp(GALLERY_Y, rnd());
            let flank = rock_r((-y - SLAB) / DEPTH);
            let inner = flank - 3.0;
            let outer = flank + lerp(GALLERY_OUT, rnd());
            let w = lerp(GALLERY_W, rnd());
            let (c, s) = (cos(a), sin(a));
            // u out along a, v across it: a convex slab, its inner edge in the rock, its torn outer edge to a point.
            let at = |u: f64, v: f64| [c * u - s * v, s * u + c * v];
            let poly = vec![
                at(inner, -w / 2.0),
                at(outer, -w * 0.3),
                at(outer + 1.2, w * 0.05),
                at(outer - 0.4, w * 0.36),
                at(inner, w / 2.0),
            ];
            Gallery { y, poly }
        })
        .collect();
    let columns = (0..COLUMN_N)
        .map(|k| {
            let i = (((k as f64 + rnd() * 0.6) / COLUMN_N as f64) * n).floor() as usize % SIDES;
            let ring0 = rings[0].corners[i];
            // Between the rock's top ring and the rim, under the floor.
            Column { x: (rim[i][0] + ring0[0]) / 2.0, z: (rim[i][1] + ring0[2]) / 2.0, len: lerp(COLUMN_LEN, rnd()) }
        })
        .collect();
    let girders = (0..GIRDER_N)
        .map(|k| {
            let a = (k as f64 / GIRDER_N as f64) * TAU + 0.25 + (rnd() - 0.5) * 0.5;
            let y = lerp(GIRDER_Y, rnd());
            let flank = rock_r((-y - SLAB) / DEPTH);
            let out = lerp(GIRDER_OUT, rnd());
            (
                [cos(a) * (flank - 2.0), y, sin(a) * (flank - 2.0)],
                [cos(a) * (flank + out), y - GIRDER_DROOP, sin(a) * (flank + out)],
            )
        })
        .collect();
    Plan { rim, rings, tip, spires, galleries, columns, girders }
}

/// layRock: the floor's top fanned from the axis, its torn edge, its underside out to the rock, the rock's flank
/// ring by ring with its cake steps (each ledge facing down), and the main tip.
fn lay_rock(kit: &mut MeshKit, plan: &Plan, recs: Dress) {
    let (n, rim, rings) = (SIDES, &plan.rim, &plan.rings);
    for k in 0..n {
        let (p, q) = (rim[k], rim[(k + 1) % n]);
        let uv = [[0.0, 0.0], [p[0] * 0.5, p[1] * 0.5], [q[0] * 0.5, q[1] * 0.5]];
        kit.tri(recs.floor, [0.0; 3], [p[0], 0.0, p[1]], [q[0], 0.0, q[1]], Out::Dir([0.0, 1.0, 0.0]), uv);
    }
    kit.prism(recs.stone, rim, -SLAB, 0.0, false, false, 0.5);
    let circ = (0..n).fold(0.0, |s, k| {
        let (p, q) = (rim[k], rim[(k + 1) % n]);
        s + hypot(&[q[0] - p[0], q[1] - p[1]])
    });
    // The strata's texels square across.
    let ur = round((circ * 2.0) / (SLAB + DEPTH)).max(1.0);
    let us = |k: usize| (k as f64 / n as f64) * ur;
    let (ring0, v0) = (&rings[0].corners, v_of(-SLAB));
    for k in 0..n {
        let k1 = (k + 1) % n;
        let (u0, u1) = (us(k), us(k + 1));
        kit.quad(
            recs.rock,
            [rim[k][0], -SLAB, rim[k][1]],
            [rim[k1][0], -SLAB, rim[k1][1]],
            ring0[k1],
            ring0[k],
            Out::Dir([0.0, -1.0, 0.0]),
            [[u0, 0.0], [u1, 0.0], [u1, v0], [u0, v0]],
        );
    }
    for w in rings.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let outer: Vec<V3> = b.corners.iter().map(|p| [p[0] * b.step, p[1], p[2] * b.step]).collect();
        let mid = [0.0, (a.y + b.y) / 2.0, 0.0];
        let (va, vb) = (v_of(a.y), v_of(b.y));
        for k in 0..n {
            let k1 = (k + 1) % n;
            let (u0, u1) = (us(k), us(k + 1));
            let uv = [[u0, va], [u1, va], [u1, vb], [u0, vb]];
            kit.quad(recs.rock, a.corners[k], a.corners[k1], outer[k1], outer[k], Out::From(mid), uv);
            let uv = [[u0, vb], [u1, vb], [u1, vb], [u0, vb]];
            kit.quad(recs.rock, outer[k], outer[k1], b.corners[k1], b.corners[k], Out::Dir([0.0, -1.0, 0.0]), uv);
        }
    }
    let last = &rings[rings.len() - 1];
    let above = [0.0, last.y + 1.0, 0.0];
    let vl = v_of(last.y);
    for k in 0..n {
        let k1 = (k + 1) % n;
        let uv = [[us(k), vl], [us(k + 1), vl], [((k as f64 + 0.5) / n as f64) * ur, 1.0]];
        kit.tri(recs.rock, last.corners[k], last.corners[k1], plan.tip, Out::From(above), uv);
    }
}

struct SpireRing {
    x: f64,
    y: f64,
    z: f64,
    r: f64,
}

/// egUndersideSpireRing: ring `i`'s centre and radius before the jitter, bending away from the axis as it falls.
fn spire_ring(s: &Spire, i: usize) -> SpireRing {
    let t = i as f64 / (SPIRE_RINGS - 1) as f64;
    let b = SPIRE_BEND * s.len * t * t;
    SpireRing {
        x: s.x + cos(s.bend_a) * b,
        y: s.y - s.len * t,
        z: s.z + sin(s.bend_a) * b,
        r: s.r * (1.0 - (1.0 - SPIRE_TIP) * libm::pow(t, 1.1)),
    }
}

/// A spire's ring laid: its centre, its corners, its stepped-out corners and each corner's strata v.
type LaidRing = (SpireRing, Vec<V3>, Vec<V3>, Vec<f64>);

/// laySpires: each a ring sweep with its jitter and cake steps, its tip broken jagged and closed to a point.
fn lay_spires(kit: &mut MeshKit, plan: &Plan, recs: Dress) {
    let n = SPIRE_SIDES;
    for (j, s) in plan.spires.iter().enumerate() {
        let u = round((TAU * s.r * 2.0) / (SLAB + DEPTH)).max(1.0);
        let us = |k: usize| (k as f64 / n as f64) * u;
        let rings: Vec<LaidRing> = (0..SPIRE_RINGS)
            .map(|i| {
                let c = spire_ring(s, i);
                let tip = i == SPIRE_RINGS - 1;
                let ring: Vec<V3> = (0..n)
                    .map(|k| {
                        let a = (k as f64 / n as f64) * TAU + j as f64;
                        let h = s.jit[i * n + k];
                        let rr = c.r * (1.0 + 0.18 * (2.0 * h - 1.0));
                        // The broken tip, jagged.
                        let dy = if tip { c.r * 1.2 * (h - 0.5) } else { 0.0 };
                        [c.x + cos(a) * rr, c.y + dy, c.z + sin(a) * rr]
                    })
                    .collect();
                let step = if i > 0 && !tip { 1.0 + 0.14 * (0.6 + 0.8 * s.steps[i]) } else { 1.0 };
                let outer = ring.iter().map(|p| [c.x + (p[0] - c.x) * step, p[1], c.z + (p[2] - c.z) * step]).collect();
                let v = ring.iter().map(|p| if tip { HAZE.max(v_of(p[1])) } else { v_of(p[1]) }).collect();
                (c, ring, outer, v)
            })
            .collect();
        for i in 0..rings.len() - 1 {
            let ((ac, ar, _, av), (bc, br, bo, bv)) = (&rings[i], &rings[i + 1]);
            let mid = [(ac.x + bc.x) / 2.0, (ac.y + bc.y) / 2.0, (ac.z + bc.z) / 2.0];
            let ledge = i + 1 < rings.len() - 1;
            for k in 0..n {
                let k1 = (k + 1) % n;
                let (u0, u1) = (us(k), us(k + 1));
                let uv = [[u0, av[k]], [u1, av[k1]], [u1, bv[k1]], [u0, bv[k]]];
                kit.quad(recs.rock, ar[k], ar[k1], bo[k1], bo[k], Out::From(mid), uv);
                if ledge {
                    let uv = [[u0, bv[k]], [u1, bv[k1]], [u1, bv[k1]], [u0, bv[k]]];
                    kit.quad(recs.rock, bo[k], bo[k1], br[k1], br[k], Out::Dir([0.0, -1.0, 0.0]), uv);
                }
            }
        }
        let (lc, lr, _, lv) = &rings[rings.len() - 1];
        let point = [lc.x + lc.r * 0.3, lc.y - lc.r * 1.6, lc.z];
        let above = [lc.x, lc.y + 1.0, lc.z];
        for k in 0..n {
            let k1 = (k + 1) % n;
            let uv = [[us(k), lv[k]], [us(k + 1), lv[k1]], [((k as f64 + 0.5) / n as f64) * u, 1.0]];
            kit.tri(recs.rock, lr[k], lr[k1], point, Out::From(above), uv);
        }
    }
}

/// layWreck: the galleries' broken floors, the colonnade hanging upside down (capital, shaft, broken stump) and the
/// girders jutting and drooping from the rock.
fn lay_wreck(kit: &mut MeshKit, plan: &Plan, recs: Dress) {
    for g in &plan.galleries {
        kit.prism(recs.floor, &g.poly, g.y - GALLERY_THICK, g.y, true, true, 0.5);
    }
    for c in &plan.columns {
        let l = c.len;
        let profile = [
            [0.0, -l - 0.5],
            [COLUMN_R * 0.7, -l],
            [COLUMN_R, -l + 0.25],
            [COLUMN_R, -0.7],
            [COLUMN_CAP, -0.35],
            [COLUMN_CAP, 0.0],
        ];
        kit.lathe(recs.stone, &profile, COLUMN_SIDES, [c.x, -SLAB, c.z], 0.0, PI * 2.0, 0.5);
    }
    let (w, h) = (GIRDER_W / 2.0, GIRDER_H / 2.0);
    for &(a, b) in &plan.girders {
        kit.extrude(recs.metal, &[[-w, -h], [w, -h], [w, h], [-w, h]], a, b, true, 0.5);
    }
}

/// buildEgUndersideModel: the underside in band `band`'s archive, each part in `recs`' record.
pub fn model(band: i32, recs: Dress) -> crate::mesh::ModelMesh {
    let mut kit = MeshKit::new();
    let plan = plan();
    lay_rock(&mut kit, &plan, recs);
    lay_spires(&mut kit, &plan, recs);
    lay_wreck(&mut kit, &plan, recs);
    kit.pack(band_archive(band))
}
