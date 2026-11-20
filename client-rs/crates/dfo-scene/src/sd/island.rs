//! src/world/superDungeon/sdIslandModel.js: what each island of the Hour hangs on and what hangs from it: the roots (a skirt of rock, jagged
//! spires cut through with strata, gear rims half sunk in them), the chains that swing on each tick, and the far
//! islands turning about the course.

use super::steps_law::{sd_course, Course};
use super::works::{lay_gear, GearOpts, GearShape, SD_HANG_NOW_FAR, SD_HANG_NOW_SWING, SD_WORKS_TOOTH};
use super::{
    realm_to_dungeon as dd, Faces, Uv, SD_ARENA, SD_ISLAND_SIDES, SD_LIP, SD_ORRERY, SD_REALM_BRASS_RECORD,
    SD_REALM_FLOOR_RECORD, SD_REALM_ORIGIN, SD_REALM_ROOT_RECORD, SD_ROOT_DEPTH, SD_THRESHOLD, V3,
};
use crate::makers::js::{cos, sin};
use crate::makers::js::{round, PI};
use crate::makers::paint::rng;
use crate::mesh::{js_hypot, ModelMesh};

/// The chains' record (the realm's archive, src/world/superDungeon/sdHangArt.js).
pub const SD_CHAIN_RECORD: u32 = 81;
/// SD_HANG: the skirt's top, its fall, its foot's share of the island's radius.
pub const SD_HANG_TOP: f64 = -SD_LIP;
pub const SD_HANG_SKIRT: f64 = 2.2;
pub const SD_HANG_FOOT: f64 = 0.84;

/// SD_SPIRE.
pub struct Spire {
    pub sides: usize,
    pub rings: usize,
    pub jitter: f64,
    pub bend: f64,
    pub tip: f64,
    pub haze: f64,
    pub step: f64,
}
pub const SD_SPIRE: Spire = Spire { sides: 7, rings: 6, jitter: 0.18, bend: 0.06, tip: 0.18, haze: 0.84, step: 0.14 };

/// SD_CHAIN.
pub struct Chain {
    pub links: usize,
    pub width: f64,
    pub bar: f64,
    pub swing: f64,
}
pub const SD_CHAIN: Chain = Chain { links: 12, width: 0.58, bar: 0.13, swing: 0.035 };

/// spireDepth: a main spire's length under an island of radius `r`.
pub fn spire_depth(r: f64) -> f64 {
    SD_ROOT_DEPTH * (0.4 + r / 12.0).min(1.5)
}

/// chainLink: a chain's link length under an island of radius `r`.
pub fn chain_link(r: f64) -> f64 {
    0.5 + 0.04 * r
}

/// An island that hangs: its stage, disc, floor's height, seed and counts of spires, chains and gear rims.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HangIsland {
    pub stage: &'static str,
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub r: f64,
    pub seed: u32,
    pub spires: usize,
    pub chains: usize,
    pub gears: usize,
}

/// sdHangIslandsOf: the Threshold, the Orrery, the course's checkpoints and the arena.
pub fn sd_hang_islands_of(course: &Course) -> Vec<HangIsland> {
    let isl =
        |stage, x, z, y, r, seed, spires, chains, gears| HangIsland { stage, x, z, y, r, seed, spires, chains, gears };
    let mut out = vec![
        isl("threshold", SD_THRESHOLD.x, SD_THRESHOLD.z, 0.0, SD_THRESHOLD.r, 0x5d1101, 5, 2, 2),
        isl("orrery", SD_ORRERY.x, SD_ORRERY.z, 0.0, SD_ORRERY.r, 0x5d1102, 5, 2, 3),
    ];
    for (k, c) in course.checkpoints.iter().enumerate() {
        out.push(isl("steps", c.x, c.z, c.y, c.r, 0x5d1103 + k as u32, 3, 1, 1));
    }
    out.push(isl("arena", SD_ARENA.x, SD_ARENA.z, 0.0, SD_ARENA.r, 0x5d1107, 5, 2, 3));
    out
}

/// SD_HANG_ISLANDS: the Hour's.
pub fn sd_hang_islands() -> Vec<HangIsland> {
    sd_hang_islands_of(&sd_course())
}

pub const SD_HANG_STAGES: [&str; 4] = ["threshold", "orrery", "steps", "arena"];

/// A spire of the plan: its top's centre and radius, length, bend's bearing and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanSpire {
    pub x: f64,
    pub z: f64,
    pub big_r: f64,
    pub len: f64,
    pub bend_a: f64,
    pub bend: f64,
}

/// A gear rim of the plan: its spire, depth along it, bearing round it, radius and teeth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanGear {
    pub spire: usize,
    pub t: f64,
    pub a: f64,
    pub r: f64,
    pub teeth: u32,
}

/// hangPlan's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct HangPlan {
    pub foot: f64,
    pub rb: f64,
    pub l0: f64,
    pub spires: Vec<PlanSpire>,
    pub anchors: Vec<V3>,
    pub gears: Vec<PlanGear>,
    pub seed: u32,
}

/// hangPlan: an island's underside planned (seeded); `lite` one spire a root.
pub fn hang_plan(isl: &HangIsland, lite: bool) -> HangPlan {
    let r = isl.r;
    let mut rnd = rng(isl.seed);
    let foot = isl.y + SD_HANG_TOP - SD_HANG_SKIRT;
    let rb = r * SD_HANG_FOOT;
    let l0 = spire_depth(r);
    let turn = rnd() * PI * 2.0;
    let outer = isl.spires.saturating_sub(1);
    let mut spires = vec![PlanSpire {
        x: isl.x + cos(turn) * 0.08 * rb,
        z: isl.z + sin(turn) * 0.08 * rb,
        big_r: 0.5 * rb,
        len: l0,
        bend_a: turn,
        bend: SD_SPIRE.bend * l0,
    }];
    if !lite {
        for j in 0..outer {
            let a = turn + (j as f64 / outer as f64) * PI * 2.0 + (rnd() - 0.5) * 0.3;
            let d = 0.55 * rb;
            let big_r = (0.24 + 0.08 * rnd()) * rb;
            let len = l0 * (0.35 + 0.35 * rnd());
            spires.push(PlanSpire {
                x: isl.x + cos(a) * d,
                z: isl.z + sin(a) * d,
                big_r,
                len,
                bend_a: a,
                bend: SD_SPIRE.bend * l0 * 0.6,
            });
        }
    }
    let ca = turn + PI / (outer.max(2) as f64);
    let anchors: Vec<V3> = (0..isl.chains)
        .map(|k| {
            let a = ca + k as f64 * PI;
            [isl.x + cos(a) * 0.75 * rb, foot + 0.2, isl.z + sin(a) * 0.75 * rb]
        })
        .collect();
    let mut gears = Vec::new();
    for k in 0..isl.gears {
        let si = if spires.len() > 1 && r > 4.0 { 1 + (k % (spires.len() - 1)) } else { 0 };
        let s = spires[si];
        let rg = if r > 4.0 { 1.0 + rnd() } else { 0.6 + 0.3 * rnd() };
        let t = 0.22 + 0.3 * rnd();
        let a = s.bend_a + PI * (0.35 + 0.3 * rnd()) * if k % 2 == 1 { 1.0 } else { -1.0 };
        gears.push(PlanGear { spire: si, t, a, r: rg, teeth: round(rg * 9.0).max(10.0) as u32 });
    }
    HangPlan { foot, rb, l0, spires, anchors, gears, seed: isl.seed }
}

/// spireRing: ring `i`'s centre (the realm's frame) and radius before the jitter.
fn spire_ring(s: &PlanSpire, foot: f64, i: usize) -> (f64, f64, f64, f64) {
    let t = i as f64 / (SD_SPIRE.rings - 1) as f64;
    let b = s.bend * t * t;
    (
        s.x + cos(s.bend_a) * b,
        foot + 0.05 - s.len * t,
        s.z + sin(s.bend_a) * b,
        s.big_r * (1.0 - (1.0 - SD_SPIRE.tip) * libm::pow(t, 1.1)),
    )
}

/// The island's seeded hash in [0, 1) for corner k of ring i of spire j.
fn hash(seed: u32, j: i32, i: i32, k: i32) -> f64 {
    let mut h = seed
        ^ ((j + 1) as u32).wrapping_mul(0x9e3779b1)
        ^ ((i + 1) as u32).wrapping_mul(0x85ebca6b)
        ^ ((k + 1) as u32).wrapping_mul(0xc2b2ae35);
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846ca68b);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}

#[allow(clippy::too_many_arguments)]
fn away(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv, from: V3) {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let m = [(a[0] + c[0]) / 2.0 - from[0], (a[1] + c[1]) / 2.0 - from[1], (a[2] + c[2]) / 2.0 - from[2]];
    if n[0] * m[0] + n[1] * m[1] + n[2] * m[2] >= 0.0 {
        f.quad(rec, a, b, c, d, ua, ub, uc, ud);
    } else {
        f.quad(rec, d, c, b, a, ud, uc, ub, ua);
    }
}

#[allow(clippy::too_many_arguments)]
fn away_tri(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv, from: V3) {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let m = [
        (a[0] + b[0] + c[0]) / 3.0 - from[0],
        (a[1] + b[1] + c[1]) / 3.0 - from[1],
        (a[2] + b[2] + c[2]) / 3.0 - from[2],
    ];
    if n[0] * m[0] + n[1] * m[1] + n[2] * m[2] >= 0.0 {
        f.tri(rec, a, b, c, ua, ub, uc);
    } else {
        f.tri(rec, a, c, b, ua, uc, ub);
    }
}

fn dv(p: V3) -> V3 {
    dd(p[0], p[1], p[2])
}

/// A gear rim's shape: the Works' tooth cut thin.
const GEAR_RIM: GearShape = GearShape { h: 0.28, rim: 0.2, hub_proud: 0.6, ..SD_WORKS_TOOTH };

/// islandRoot: one island's skirt, its cap, its spires to their broken tips, and its gear rims.
pub fn island_root(f: &mut Faces, isl: &HangIsland, plan: &HangPlan) {
    let (foot, rb, l0) = (plan.foot, plan.rb, plan.l0);
    let n = SD_ISLAND_SIDES;
    let top = isl.y + SD_HANG_TOP;
    let depth = -SD_HANG_TOP + SD_HANG_SKIRT + l0;
    let v_of = |y: f64| ((isl.y - y) / depth).min(1.0);
    let u_rep = |circ: f64| round((circ * 2.0) / depth).max(1.0);
    let skirt_u = u_rep(2.0 * PI * isl.r);
    let ctr = dd(isl.x, foot - 0.02, isl.z);
    let inside = dd(isl.x, (top + foot) / 2.0, isl.z);
    let foot_at = |k: usize| -> V3 {
        let a = (k as f64 / n as f64) * PI * 2.0;
        let j = hash(plan.seed, 99, 0, (k % n) as i32);
        [cos(a) * rb * (0.96 + 0.08 * j), foot + 0.3 * (j - 0.5), sin(a) * rb * (0.96 + 0.08 * j)]
    };
    for k in 0..n {
        let (a0, a1) = ((k as f64 / n as f64) * PI * 2.0, ((k as f64 + 1.0) / n as f64) * PI * 2.0);
        let (f0, f1) = (foot_at(k), foot_at(k + 1));
        let t0 = dd(isl.x + cos(a0) * isl.r, top, isl.z + sin(a0) * isl.r);
        let t1 = dd(isl.x + cos(a1) * isl.r, top, isl.z + sin(a1) * isl.r);
        let b0 = dd(isl.x + f0[0], f0[1], isl.z + f0[2]);
        let b1 = dd(isl.x + f1[0], f1[1], isl.z + f1[2]);
        let (u0, u1) = ((k as f64 / n as f64) * skirt_u, ((k as f64 + 1.0) / n as f64) * skirt_u);
        away(
            f,
            SD_REALM_ROOT_RECORD,
            t0,
            t1,
            b1,
            b0,
            [u0, v_of(top)],
            [u1, v_of(top)],
            [u1, v_of(f1[1])],
            [u0, v_of(f0[1])],
            inside,
        );
        away_tri(
            f,
            SD_REALM_ROOT_RECORD,
            ctr,
            b0,
            b1,
            [0.5, v_of(foot - 0.02)],
            [0.5 + cos(a0) * 0.5, v_of(f0[1])],
            [0.5 + cos(a1) * 0.5, v_of(f1[1])],
            dd(isl.x, foot + 5.0, isl.z),
        );
    }
    let s_n = SD_SPIRE.sides;
    for (j, s) in plan.spires.iter().enumerate() {
        let big_u = u_rep(2.0 * PI * s.big_r);
        struct Ring {
            c: (f64, f64, f64, f64),
            ring: Vec<V3>,
            outer: Vec<V3>,
            v: Vec<f64>,
        }
        let mut rings: Vec<Ring> = Vec::new();
        for i in 0..SD_SPIRE.rings {
            let c = spire_ring(s, foot, i);
            let mut ring = Vec::with_capacity(s_n);
            for k in 0..s_n {
                let a = (k as f64 / s_n as f64) * PI * 2.0 + j as f64;
                let rr = c.3 * (1.0 + SD_SPIRE.jitter * (2.0 * hash(plan.seed, j as i32, i as i32, k as i32) - 1.0));
                let dy = if i == SD_SPIRE.rings - 1 {
                    c.3 * 1.2 * (hash(plan.seed, j as i32, 50 + i as i32, k as i32) - 0.5)
                } else {
                    0.0
                };
                ring.push([c.0 + cos(a) * rr, c.1 + dy, c.2 + sin(a) * rr]);
            }
            let step = if i > 0 && i < SD_SPIRE.rings - 1 {
                1.0 + SD_SPIRE.step * (0.6 + 0.8 * hash(plan.seed, j as i32, 80 + i as i32, 0))
            } else {
                1.0
            };
            let outer: Vec<V3> =
                ring.iter().map(|p| [c.0 + (p[0] - c.0) * step, p[1], c.2 + (p[2] - c.2) * step]).collect();
            let v = ring
                .iter()
                .map(|p| if i == SD_SPIRE.rings - 1 { SD_SPIRE.haze.max(v_of(p[1])) } else { v_of(p[1]) })
                .collect();
            rings.push(Ring { c, ring, outer, v });
        }
        for i in 0..rings.len() - 1 {
            let (a, b) = (&rings[i], &rings[i + 1]);
            let mid = dd(a.c.0 * 0.5 + b.c.0 * 0.5, (a.c.1 + b.c.1) / 2.0, a.c.2 * 0.5 + b.c.2 * 0.5);
            let ledge = i + 1 < rings.len() - 1;
            let ctr = dd(b.c.0, b.c.1 + 50.0, b.c.2);
            for k in 0..s_n {
                let k1 = (k + 1) % s_n;
                let (u0, u1) = ((k as f64 / s_n as f64) * big_u, ((k as f64 + 1.0) / s_n as f64) * big_u);
                away(
                    f,
                    SD_REALM_ROOT_RECORD,
                    dv(a.ring[k]),
                    dv(a.ring[k1]),
                    dv(b.outer[k1]),
                    dv(b.outer[k]),
                    [u0, a.v[k]],
                    [u1, a.v[k1]],
                    [u1, b.v[k1]],
                    [u0, b.v[k]],
                    mid,
                );
                if ledge {
                    away(
                        f,
                        SD_REALM_ROOT_RECORD,
                        dv(b.outer[k]),
                        dv(b.outer[k1]),
                        dv(b.ring[k1]),
                        dv(b.ring[k]),
                        [u0, b.v[k]],
                        [u1, b.v[k1]],
                        [u1, b.v[k1]],
                        [u0, b.v[k]],
                        ctr,
                    );
                }
            }
        }
        let last = rings.last().expect("a spire has rings");
        let tip = dd(last.c.0 + last.c.3 * 0.3, last.c.1 - last.c.3 * 1.6, last.c.2);
        let above = dd(last.c.0, last.c.1 + 1.0, last.c.2);
        for k in 0..s_n {
            away_tri(
                f,
                SD_REALM_ROOT_RECORD,
                dv(last.ring[k]),
                dv(last.ring[(k + 1) % s_n]),
                tip,
                [(k as f64 / s_n as f64) * big_u, last.v[k]],
                [((k as f64 + 1.0) / s_n as f64) * big_u, last.v[(k + 1) % s_n]],
                [((k as f64 + 0.5) / s_n as f64) * big_u, 1.0],
                above,
            );
        }
    }
    for g in &plan.gears {
        let s = &plan.spires[g.spire];
        let i = g.t * (SD_SPIRE.rings - 1) as f64;
        let lo = i.floor() as usize;
        let c0 = spire_ring(s, foot, lo);
        let c1 = spire_ring(s, foot, (SD_SPIRE.rings - 1).min(lo + 1));
        let w = i - lo as f64;
        let cx = c0.0 + (c1.0 - c0.0) * w;
        let cy = c0.1 + (c1.1 - c0.1) * w;
        let cz = c0.2 + (c1.2 - c0.2) * w;
        let big_r = c0.3 + (c1.3 - c0.3) * w;
        let (ox, oz) = (cx + cos(g.a) * big_r * 0.8, cz + sin(g.a) * big_r * 0.8);
        let e1 = [cos(g.a), 0.0, sin(g.a)];
        let e2 = [0.0, 1.0, 0.0];
        let ax = [-sin(g.a), 0.0, cos(g.a)];
        let at = |u: f64, v: f64, y: f64| {
            dd(
                ox + e1[0] * u + e2[0] * v + ax[0] * y,
                cy + e1[1] * u + e2[1] * v + ax[1] * y,
                oz + e1[2] * u + e2[2] * v + ax[2] * y,
            )
        };
        let mut o = GearOpts::new(g.r, g.teeth, &at);
        o.under = true;
        o.tip_v = [0.0, 0.1];
        o.shape = GEAR_RIM;
        lay_gear(f, SD_REALM_BRASS_RECORD, &o);
    }
}

/// buildHangModel: every island of `stage` laid by islandRoot, one mesh.
pub fn build_hang_model(stage: &str, lite: bool, islands: &[HangIsland]) -> ModelMesh {
    let mut f = Faces::new();
    for isl in islands.iter().filter(|i| i.stage == stage) {
        island_root(&mut f, isl, &hang_plan(isl, lite));
    }
    f.pack()
}

/// The chains' swing axle: a point (the dungeon's frame) and a unit direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axle {
    pub p: V3,
    pub d: V3,
}

/// buildChainModel: an island's chains at rest, and the axle they swing about.
pub fn build_chain_model(isl: &HangIsland, lite: bool) -> (ModelMesh, Axle) {
    let plan = hang_plan(isl, lite);
    let mut f = Faces::new();
    let lk = chain_link(isl.r);
    let wk = lk * SD_CHAIN.width;
    let th = lk * SD_CHAIN.bar;
    let pitch = lk - 2.0 * th;
    for an in &plan.anchors {
        for n in 0..SD_CHAIN.links {
            let cy = an[1] - th - n as f64 * pitch - lk / 2.0;
            let turned = n % 2 == 1;
            let e = if turned { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
            let nrm = if turned { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
            let p = |s: f64, y: f64, d: f64| dd(an[0] + e[0] * s + nrm[0] * d, cy + y, an[2] + e[2] * s + nrm[2] * d);
            let (ho, hi, vo, vi, hd) = (wk / 2.0, wk / 2.0 - th, lk / 2.0, lk / 2.0 - th, th / 2.0);
            let mid = p(0.0, 0.0, 0.0);
            let outer = [[-ho, -vo], [ho, -vo], [ho, vo], [-ho, vo]];
            let inner = [[-hi, -vi], [hi, -vi], [hi, vi], [-hi, vi]];
            for k in 0..4 {
                let k1 = (k + 1) % 4;
                let (o0, o1, i0, i1) = (outer[k], outer[k1], inner[k], inner[k1]);
                for d in [-hd, hd] {
                    away(
                        &mut f,
                        SD_CHAIN_RECORD,
                        p(o0[0], o0[1], d),
                        p(o1[0], o1[1], d),
                        p(i1[0], i1[1], d),
                        p(i0[0], i0[1], d),
                        [0.0, 0.0],
                        [1.0, 0.0],
                        [1.0, 0.25],
                        [0.0, 0.25],
                        p(0.0, 0.0, -d * 50.0),
                    );
                }
                away(
                    &mut f,
                    SD_CHAIN_RECORD,
                    p(o0[0], o0[1], -hd),
                    p(o1[0], o1[1], -hd),
                    p(o1[0], o1[1], hd),
                    p(o0[0], o0[1], hd),
                    [0.0, 0.5],
                    [1.0, 0.5],
                    [1.0, 0.75],
                    [0.0, 0.75],
                    mid,
                );
                away(
                    &mut f,
                    SD_CHAIN_RECORD,
                    p(i0[0], i0[1], -hd),
                    p(i1[0], i1[1], -hd),
                    p(i1[0], i1[1], hd),
                    p(i0[0], i0[1], hd),
                    [0.0, 0.75],
                    [1.0, 0.75],
                    [1.0, 1.0],
                    [0.0, 1.0],
                    p(o0[0] * 4.0 + o1[0] * 4.0, o0[1] * 4.0 + o1[1] * 4.0, 0.0),
                );
            }
        }
    }
    let a = plan.anchors[0];
    let (dx, dz) = match plan.anchors.get(1) {
        Some(b) => (b[0] - a[0], b[2] - a[2]),
        None => (-(a[2] - isl.z), a[0] - isl.x),
    };
    let l = js_hypot(&[dx, dz]);
    let l = if l == 0.0 { 1.0 } else { l };
    (f.pack(), Axle { p: dd(a[0], a[1], a[2]), d: [dx / l, 0.0, dz / l] })
}

/// chainSwing: the chains' swing after `ticks` of the escapement.
pub fn chain_swing(ticks: f64) -> f64 {
    let s = ticks.floor();
    let e = ticks - s;
    SD_CHAIN.swing * if s % 2.0 == 0.0 { 1.0 } else { -1.0 } * cos(PI * e)
}

/// chainMatrix: a turn about the chain's axle by the moment's swing (column-major, written to 32-bit as the JS's
/// Float32Array, whose rounded cells the translation reads back).
pub fn chain_matrix(axle: &Axle, now: &[f64]) -> [f32; 16] {
    let angle = now[SD_HANG_NOW_SWING];
    let (p, d) = (axle.p, axle.d);
    let (c, s) = (cos(angle), sin(angle));
    let t = 1.0 - c;
    let (x, y, z) = (d[0], d[1], d[2]);
    let mut o = [0f32; 16];
    let r = [
        t * x * x + c,
        t * x * y + s * z,
        t * x * z - s * y,
        0.0,
        t * x * y - s * z,
        t * y * y + c,
        t * y * z + s * x,
        0.0,
        t * x * z + s * y,
        t * y * z - s * x,
        t * z * z + c,
        0.0,
    ];
    for (k, v) in r.iter().enumerate() {
        o[k] = *v as f32;
    }
    let g: [f64; 12] = std::array::from_fn(|k| o[k] as f64);
    o[12] = (p[0] - (g[0] * p[0] + g[4] * p[1] + g[8] * p[2])) as f32;
    o[13] = (p[1] - (g[1] * p[0] + g[5] * p[1] + g[9] * p[2])) as f32;
    o[14] = (p[2] - (g[2] * p[0] + g[6] * p[1] + g[10] * p[2])) as f32;
    o[15] = 1.0;
    o
}

/// SD_FAR_CENTRE: the far islands' ring's centre (the realm's frame).
pub const SD_FAR_CENTRE: V3 = [0.0, 0.0, 130.0];

/// SD_FAR_ISLANDS: (bearing, distance out, top's height, radius, spire's length).
pub const SD_FAR_ISLANDS: [[f64; 5]; 12] = [
    [0.15, 306.0, -64.0, 9.0, 22.0],
    [0.62, 296.0, -90.0, 6.0, 15.0],
    [1.1, 322.0, -58.0, 11.0, 26.0],
    [1.58, 292.0, -104.0, 7.0, 17.0],
    [2.05, 316.0, -73.0, 10.0, 24.0],
    [2.5, 300.0, -54.0, 5.0, 12.0],
    [2.98, 324.0, -84.0, 8.0, 20.0],
    [3.45, 294.0, -66.0, 9.0, 23.0],
    [3.95, 312.0, -98.0, 6.0, 14.0],
    [4.42, 304.0, -60.0, 10.0, 25.0],
    [4.9, 320.0, -78.0, 7.0, 18.0],
    [5.5, 297.0, -70.0, 8.0, 19.0],
];

/// buildFarIslandsModel: the twelve far islands, each an 8-gon top on one spire.
pub fn build_far_islands_model() -> ModelMesh {
    let mut f = Faces::new();
    const N: usize = 8;
    for (j, &[ia, idist, iy, ir, ilen]) in SD_FAR_ISLANDS.iter().enumerate() {
        let cx = SD_FAR_CENTRE[0] + cos(ia) * idist;
        let cz = SD_FAR_CENTRE[2] + sin(ia) * idist;
        let seed = 0x5d11f0 + j as u32;
        let at = |rad: f64, k: usize, y: f64| {
            let a = (k as f64 / N as f64) * PI * 2.0 + j as f64;
            dd(cx + cos(a) * rad, y, cz + sin(a) * rad)
        };
        let ctr = dd(cx, iy, cz);
        let under = dd(cx, iy - 1e3, cz);
        let waist_y = iy - ilen * 0.45;
        let tip = dd(cx + ir * 0.2, iy - ilen, cz);
        for k in 0..N {
            let j0 = 0.85 + 0.3 * hash(seed, 0, 0, k as i32);
            let j1 = 0.85 + 0.3 * hash(seed, 0, 0, ((k + 1) % N) as i32);
            away_tri(
                &mut f,
                SD_REALM_FLOOR_RECORD,
                ctr,
                at(ir, k, iy),
                at(ir, k + 1, iy),
                [0.0, 0.0],
                [ir / 4.0, 0.0],
                [0.0, ir / 4.0],
                under,
            );
            let w0 = at(ir * 0.55 * j0, k, waist_y + 2.0 * (j0 - 1.0));
            let w1 = at(ir * 0.55 * j1, k + 1, waist_y + 2.0 * (j1 - 1.0));
            let mid = dd(cx, iy - ilen * 0.3, cz);
            let kf = k as f64;
            away(
                &mut f,
                SD_REALM_ROOT_RECORD,
                at(ir, k, iy),
                at(ir, k + 1, iy),
                w1,
                w0,
                [kf / 4.0, 0.05],
                [(kf + 1.0) / 4.0, 0.05],
                [(kf + 1.0) / 4.0, 0.5],
                [kf / 4.0, 0.5],
                mid,
            );
            away_tri(
                &mut f,
                SD_REALM_ROOT_RECORD,
                w0,
                w1,
                tip,
                [kf / 4.0, 0.5],
                [(kf + 1.0) / 4.0, 0.5],
                [(kf + 0.5) / 4.0, 1.0],
                mid,
            );
        }
    }
    f.pack()
}

/// farIslandsMatrix: the far set turned by the moment's turn about the upright through the ring's centre.
pub fn far_islands_matrix(now: &[f64]) -> [f32; 16] {
    let angle = now[SD_HANG_NOW_FAR];
    let (c, s) = (cos(angle), sin(angle));
    let px = SD_REALM_ORIGIN[0] + SD_FAR_CENTRE[0];
    let pz = SD_REALM_ORIGIN[2] + SD_FAR_CENTRE[2];
    [c, 0.0, s, 0.0, 0.0, 1.0, 0.0, 0.0, -s, 0.0, c, 0.0, px - (c * px - s * pz), 0.0, pz - (s * px + c * pz), 1.0]
        .map(|v| v as f32)
}
