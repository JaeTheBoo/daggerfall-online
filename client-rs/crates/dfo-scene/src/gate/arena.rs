//! `src/world/gate/gateArena.js`, its drawing: the Burning Court past the gate. Each of the night's floors is a disc of
//! flags on a stone skirt and a root falling into the lava, the rune ring the boss keeps inside, spires leaning out round
//! the rim and braziers on stone posts, all clear of the floor's walkways; the bridge the fighters come in by; the
//! walkway slabs that rise out of the lava, and where each stands as it rises; the braziers' lights; the floor's
//! triangles; the exit's door and its box.
//!
//! The court's law (its courts, walkways and the night's plan: net/gate/gateBrain.js) is the rules thread's: it comes in
//! as `CourtLaw` and `CourtPlan`. The dungeon records the court is loaded through (gateArenaLocation, gateArenaBlock)
//! and the frame's light list (withCourtLights) are not drawing and are not here.

use super::model::{spike, Faces, GATE_ARCHIVE, GATE_STONE_RECORD};
use super::trig::{cos, sin};
use crate::makers::js::{atan2, PI};
use crate::makers::meshkit::Model;
use crate::ships::bench::V3;
use serde::Deserialize;

pub const COURT_ARCHIVE: u32 = 38111;
pub const COURT_FLOOR_RECORD: u32 = 0;
pub const COURT_RUNE_RECORD: u32 = 1;
pub const COURT_LAVA_RECORD: u32 = 2;

pub const EXIT_HALF_W: f64 = 2.2;
pub const EXIT_H: f64 = 4.6;
pub const FLOOR_SIDES: usize = 48;
pub const FLOOR_SKIRT: f64 = 3.0;
pub const FLOOR_TILE_M: f64 = 6.0;
pub const RUNE_HALF_W: f64 = 0.45;
pub const SPIRES: usize = 10;
pub const BRAZIERS: usize = 6;
pub const LAVA_Y: f64 = -36.0;
pub const ROOT_SIDES: usize = 12;
pub const ROOT_FOOT_R: f64 = 5.0;
pub const BRAZIER_COLOR: [f64; 3] = [1.0, 0.45, 0.16];
pub const BRAZIER_RANGE: f64 = 14.0;
pub const SPIRE_BASE_W: f64 = 1.6;
pub const COURT_DOOR_DEPTH: f64 = 0.3;
pub const SLAB_LEN_M: f64 = 2.3;
pub const SLAB_THICK_M: f64 = 1.2;
pub const SLAB_ROOT_M: f64 = 7.0;
pub const SLAB_RISE_MS: f64 = 1500.0;
const SPIRE_CLEAR: f64 = 0.3;
const BRAZIER_CLEAR: f64 = 0.16;
const BRIDGE_CLEAR: f64 = 0.35;
/// The gate's basalt in the court's builder, told apart from the court's own records.
const STONE: u32 = GATE_STONE_RECORD + 1000;

/// A walkway between two floors (gateBrain.js walkwayOf): its ends at the floors' rims, its direction and length.
#[derive(Clone, Debug, Deserialize)]
pub struct Walk {
    pub k: usize,
    pub a: usize,
    pub b: usize,
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub ux: f64,
    pub uz: f64,
    pub len: f64,
}

/// The court's law (gateBrain.js): its centre in the dungeon, a floor's radius, the boss's reach, how many floors are
/// his, each floor's centre, every walkway, a walkway's half-width and its forming times.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourtLaw {
    pub centre: [f64; 3],
    pub r: f64,
    pub reach: f64,
    pub his: usize,
    pub courts: Vec<[f64; 2]>,
    pub walks: Vec<Walk>,
    pub walk_half_w: f64,
    pub walk_lead_ms: f64,
    pub walk_form_ms: f64,
}

/// A night's plan (gateBrain.js nightPlan): its key, the floor fighters arrive on, its floors and its walkways.
#[derive(Clone, Debug, Deserialize)]
pub struct CourtPlan {
    pub key: String,
    pub root: usize,
    pub floors: Vec<usize>,
    pub walks: Vec<usize>,
}

impl CourtLaw {
    fn court(&self, k: usize) -> [f64; 2] {
        *self.courts.get(k).unwrap_or(&self.courts[0])
    }
    /// courtToDungeon.
    pub fn to_dungeon(&self, x: f64, y: f64, z: f64) -> V3 {
        [self.centre[0] + x, self.centre[1] + y, self.centre[2] + z]
    }
    fn rim_out(&self) -> f64 {
        self.r + 2.2
    }
}

/// arrivalOf: where fighters stand on arrival on the plan's root floor, and the way in behind them (court frame).
pub fn arrival_of(law: &CourtLaw, plan: &CourtPlan) -> ([f64; 2], [f64; 2]) {
    let [x, z] = law.court(plan.root);
    ([x, z + (law.r - 4.0)], [x, z + (law.r - 0.6)])
}

/// courtOpenings: the bearings out of floor `k` the plan's walkways leave by, and the bridge in (last) on the first
/// and the root floor.
pub fn court_openings(law: &CourtLaw, k: usize, plan: &CourtPlan) -> Vec<f64> {
    let mut out = Vec::new();
    for &i in &plan.walks {
        let w = &law.walks[i];
        if w.a == k {
            out.push(atan2(w.uz, w.ux));
        }
        if w.b == k {
            out.push(atan2(-w.uz, -w.ux));
        }
    }
    if k == 0 || k == plan.root {
        out.push(PI / 2.0);
    }
    out
}
fn angle_off(a: f64, b: f64) -> f64 {
    atan2(sin(a - b), cos(a - b)).abs()
}
fn clear_of(law: &CourtLaw, k: usize, a: f64, w: f64, plan: &CourtPlan) -> bool {
    let all = court_openings(law, k, plan);
    let bridge = k == 0 || k == plan.root;
    all.iter().enumerate().all(|(i, &o)| angle_off(a, o) > if bridge && i == all.len() - 1 { BRIDGE_CLEAR } else { w })
}

/// A spire's axis about a floor: its index round the rim, its foot and its point (court frame).
#[derive(Clone, Debug, PartialEq)]
pub struct SpireAxis {
    pub i: usize,
    pub b: V3,
    pub t: V3,
}

/// courtSpireAxes: floor `k`'s spires, those clear of its openings.
pub fn court_spire_axes(law: &CourtLaw, k: usize, plan: &CourtPlan) -> Vec<SpireAxis> {
    let [ox, oz] = law.court(k);
    let mut out = Vec::new();
    for i in 0..SPIRES {
        let a = ((i as f64 + 0.5) / SPIRES as f64) * PI * 2.0;
        if !clear_of(law, k, a, SPIRE_CLEAR, plan) {
            continue;
        }
        let r = law.rim_out() + 1.5 + (i % 3) as f64 * 0.8;
        let b = [ox + cos(a) * r, -14.0, oz + sin(a) * r];
        let t = [ox + cos(a) * (r + 3.5), 11.0 + (i % 4) as f64 * 2.5, oz + sin(a) * (r + 3.5)];
        out.push(SpireAxis { i, b, t });
    }
    out
}

/// courtBraziers: floor `k`'s braziers clear of its openings, each its id and its foot (court frame).
pub fn court_braziers(law: &CourtLaw, k: usize, plan: &CourtPlan) -> Vec<(usize, V3)> {
    let [ox, oz] = law.court(k);
    let mut out = Vec::new();
    for i in 0..BRAZIERS {
        let a = (i as f64 / BRAZIERS as f64) * PI * 2.0 - PI / 2.0;
        if !clear_of(law, k, a, BRAZIER_CLEAR, plan) {
            continue;
        }
        out.push((k * BRAZIERS + i, [ox + cos(a) * (law.r + 1.2), 0.0, oz + sin(a) * (law.r + 1.2)]));
    }
    out
}
/// allCourtBraziers: every floor's of the plan.
pub fn all_court_braziers(law: &CourtLaw, plan: &CourtPlan) -> Vec<(usize, V3)> {
    plan.floors.iter().flat_map(|&k| court_braziers(law, k, plan)).collect()
}

/// A brazier's light (dungeon frame).
#[derive(Clone, Debug, PartialEq)]
pub struct CourtLight {
    pub pos: V3,
    pub range: f64,
    pub color: [f64; 3],
}
/// courtLights: each brazier's light, 2.2 m over its foot.
pub fn court_lights(law: &CourtLaw, plan: &CourtPlan) -> Vec<CourtLight> {
    all_court_braziers(law, plan)
        .into_iter()
        .map(|(_, p)| CourtLight { pos: law.to_dungeon(p[0], 2.2, p[2]), range: BRAZIER_RANGE, color: BRAZIER_COLOR })
        .collect()
}

fn stand_court_piece(f: &mut Faces, law: &CourtLaw, k: usize, plan: &CourtPlan) {
    let [ox, oz] = law.courts[k];
    let c3 = |x: f64, y: f64, z: f64| law.to_dungeon(ox + x, y, oz + z);
    let uv_floor = |p: V3| [(p[0] - law.centre[0]) / FLOOR_TILE_M, (p[2] - law.centre[2]) / FLOOR_TILE_M];
    let tau = PI * 2.0;
    for i in 0..FLOOR_SIDES {
        let (a0, a1) = ((i as f64 / FLOOR_SIDES as f64) * tau, ((i + 1) as f64 / FLOOR_SIDES as f64) * tau);
        let c = c3(0.0, 0.0, 0.0);
        let p0 = c3(cos(a0) * law.r, 0.0, sin(a0) * law.r);
        let p1 = c3(cos(a1) * law.r, 0.0, sin(a1) * law.r);
        f.tri(COURT_FLOOR_RECORD, c, p1, p0, uv_floor(c), uv_floor(p1), uv_floor(p0));
        let (b0, b1) = ([p0[0], -FLOOR_SKIRT, p0[2]], [p1[0], -FLOOR_SKIRT, p1[2]]);
        f.quad(STONE, b0, p0, p1, b1, [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]);
    }
    for i in 0..ROOT_SIDES {
        let (a0, a1) = ((i as f64 / ROOT_SIDES as f64) * tau, ((i + 1) as f64 / ROOT_SIDES as f64) * tau);
        let t0 = c3(cos(a0) * law.r, -FLOOR_SKIRT, sin(a0) * law.r);
        let t1 = c3(cos(a1) * law.r, -FLOOR_SKIRT, sin(a1) * law.r);
        let b0 = c3(cos(a0 + 0.2) * ROOT_FOOT_R, LAVA_Y - 2.0, sin(a0 + 0.2) * ROOT_FOOT_R);
        let b1 = c3(cos(a1 + 0.2) * ROOT_FOOT_R, LAVA_Y - 2.0, sin(a1 + 0.2) * ROOT_FOOT_R);
        f.quad(STONE, b0, t0, t1, b1, [0.0, 0.0], [0.0, 8.0], [2.0, 8.0], [2.0, 0.0]);
        f.tri(STONE, t0, c3(0.0, -FLOOR_SKIRT, 0.0), t1, [0.0, 0.0], [1.0, 1.0], [2.0, 0.0]);
    }
    let ring_sides = if k < law.his { 96 } else { 0 };
    let (rr0, rr1, y) = (law.reach - RUNE_HALF_W, law.reach + RUNE_HALF_W, 0.02);
    for i in 0..ring_sides {
        let (a0, a1) = ((i as f64 / ring_sides as f64) * tau, ((i + 1) as f64 / ring_sides as f64) * tau);
        let (u0, u1) = ((i as f64 / ring_sides as f64) * 24.0, ((i + 1) as f64 / ring_sides as f64) * 24.0);
        let i0 = c3(cos(a0) * rr0, y, sin(a0) * rr0);
        let i1 = c3(cos(a1) * rr0, y, sin(a1) * rr0);
        let o0 = c3(cos(a0) * rr1, y, sin(a0) * rr1);
        let o1 = c3(cos(a1) * rr1, y, sin(a1) * rr1);
        f.quad(COURT_RUNE_RECORD, i0, i1, o1, o0, [u0, 0.0], [u1, 0.0], [u1, 1.0], [u0, 1.0]);
    }
    for sp in court_spire_axes(law, k, plan) {
        spike(f, law.to_dungeon(sp.b[0], sp.b[1], sp.b[2]), SPIRE_BASE_W, law.to_dungeon(sp.t[0], sp.t[1], sp.t[2]));
    }
    for (_, p) in court_braziers(law, k, plan) {
        let top = law.to_dungeon(p[0], 1.1, p[2]);
        let foot = law.to_dungeon(p[0], -10.0, p[2]);
        let (r, sides) = (0.55, 6);
        for j in 0..sides {
            let (a0, a1) = ((j as f64 / sides as f64) * tau, ((j + 1) as f64 / sides as f64) * tau);
            let t0 = [top[0] + cos(a0) * r, top[1], top[2] + sin(a0) * r];
            let t1 = [top[0] + cos(a1) * r, top[1], top[2] + sin(a1) * r];
            let f0 = [foot[0] + cos(a0) * r, foot[1], foot[2] + sin(a0) * r];
            let f1 = [foot[0] + cos(a1) * r, foot[1], foot[2] + sin(a1) * r];
            f.quad(STONE, f0, t0, t1, f1, [0.0, 0.0], [0.0, 3.0], [0.3, 3.0], [0.3, 0.0]);
            f.tri(
                COURT_LAVA_RECORD,
                top,
                t1,
                t0,
                [0.5, 0.5],
                [0.5 + cos(a1) * 0.1, 0.5 + sin(a1) * 0.1],
                [0.5 + cos(a0) * 0.1, 0.5 + sin(a0) * 0.1],
            );
        }
    }
}

fn court_tex(rec: u32) -> [u32; 2] {
    if rec == STONE {
        [GATE_ARCHIVE, GATE_STONE_RECORD]
    } else {
        [COURT_ARCHIVE, rec]
    }
}

/// buildCourtModel: the night's floors and the bridge in, one model (dungeon frame).
pub fn build_court_model(law: &CourtLaw, plan: &CourtPlan) -> Model {
    let mut f = Faces::new();
    for &k in &plan.floors {
        stand_court_piece(&mut f, law, k, plan);
    }
    let (w, z0, z1, t) = (3.0, law.r - 0.5, law.r + 9.0, 1.2);
    let q = |x: f64, y: f64, z: f64| law.to_dungeon(x, y, z);
    let uv = |p: V3| [(p[0] - law.centre[0]) / FLOOR_TILE_M, (p[2] - law.centre[2]) / FLOOR_TILE_M];
    let (tl, tr, fr, fl) = (q(-w, 0.0, z0), q(w, 0.0, z0), q(w, 0.0, z1 - 1.5), q(-w, 0.0, z1));
    f.quad(COURT_FLOOR_RECORD, tl, fl, fr, tr, uv(tl), uv(fl), uv(fr), uv(tr));
    let d = |p: V3| [p[0], p[1] - t, p[2]];
    let side = [[0.0, 0.0], [0.0, 0.3], [1.0, 0.3], [1.0, 0.0]];
    for (a, b) in [(tl, tr), (tr, fr), (fr, fl), (fl, tl)] {
        f.quad(STONE, d(a), a, b, d(b), side[0], side[1], side[2], side[3]);
    }
    f.pack(court_tex).0
}

/// courtFloorTris: the night's floors and walkways as the collider's floor triangles (dungeon frame).
pub fn court_floor_tris(law: &CourtLaw, plan: &CourtPlan) -> Vec<f32> {
    let mut out: Vec<f64> = Vec::new();
    let c2 = |x: f64, z: f64| law.to_dungeon(x, 0.0, z);
    for &fk in &plan.floors {
        let [ox, oz] = law.courts[fk];
        for k in 0..FLOOR_SIDES {
            let a0 = (k as f64 / FLOOR_SIDES as f64) * PI * 2.0;
            let a1 = ((k + 1) as f64 / FLOOR_SIDES as f64) * PI * 2.0;
            out.extend(c2(ox, oz));
            out.extend(c2(ox + cos(a1) * law.r, oz + sin(a1) * law.r));
            out.extend(c2(ox + cos(a0) * law.r, oz + sin(a0) * law.r));
        }
    }
    for &i in &plan.walks {
        let w = &law.walks[i];
        let (nx, nz, h) = (w.uz, -w.ux, law.walk_half_w);
        let a0 = c2(w.ax + nx * h, w.az + nz * h);
        let a1 = c2(w.ax - nx * h, w.az - nz * h);
        let b0 = c2(w.bx + nx * h, w.bz + nz * h);
        let b1 = c2(w.bx - nx * h, w.bz - nz * h);
        for p in [a0, b0, b1, a0, b1, a1] {
            out.extend(p);
        }
    }
    out.into_iter().map(|v| v as f32).collect()
}

/// A door the court is left by (portalDoor's): its matrix, its centre and its normal.
#[derive(Clone, Debug, PartialEq)]
pub struct CourtDoor {
    pub matrix: [f64; 16],
    pub centre: V3,
    pub size: V3,
    pub normal: V3,
}
/// portalDoor: the way home's door where its fire stands (court frame `at`).
pub fn portal_door(law: &CourtLaw, at: [f64; 2]) -> CourtDoor {
    let [x, y, z] = law.to_dungeon(at[0], 0.0, at[1]);
    CourtDoor {
        matrix: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0],
        centre: [0.0, EXIT_H / 2.0, 0.0],
        size: [EXIT_HALF_W * 2.0, EXIT_H, 1.0],
        normal: [0.0, 0.0, 1.0],
    }
}
/// courtDoorAabb: the box a door of the court is pressed in, `(min, max)`.
pub fn court_door_aabb(door: &CourtDoor) -> (V3, V3) {
    let m = &door.matrix;
    let c = [m[12] + door.centre[0], m[13] + door.centre[1], m[14] + door.centre[2]];
    let face_z = door.normal[2].abs() >= door.normal[0].abs();
    let (hx, hz) = if face_z { (EXIT_HALF_W, COURT_DOOR_DEPTH) } else { (COURT_DOOR_DEPTH, EXIT_HALF_W) };
    let hy = EXIT_H / 2.0;
    ([c[0] - hx, c[1] - hy, c[2] - hz], [c[0] + hx, c[1] + hy, c[2] + hz])
}

/// A walkway's slab: its walkway, its place in it of `n`, its middle (court frame), its yaw and its length.
#[derive(Clone, Debug, PartialEq)]
pub struct Slab {
    pub walk: usize,
    pub j: usize,
    pub n: usize,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub len: f64,
}
/// walkSlabs: every walkway of the plan cut into slabs about SLAB_LEN_M long.
pub fn walk_slabs(law: &CourtLaw, plan: &CourtPlan) -> Vec<Slab> {
    let mut out = Vec::new();
    for &i in &plan.walks {
        let w = &law.walks[i];
        let n = f64::max(1.0, (w.len / SLAB_LEN_M).ceil()) as usize;
        let len = w.len / n as f64;
        for j in 0..n {
            let t = (j as f64 + 0.5) * len;
            out.push(Slab { walk: w.k, j, n, x: w.ax + w.ux * t, z: w.az + w.uz * t, yaw: atan2(w.ux, w.uz), len });
        }
    }
    out
}
/// slabRise: how far a slab has risen (0..1) at `now`, its walkway's crossing word `xa[walk]` (non-finite or missing:
/// none).
pub fn slab_rise(law: &CourtLaw, slab: &Slab, xa: &[f64], now: f64) -> f64 {
    let at = xa.get(slab.walk).copied().unwrap_or(f64::NAN);
    if !at.is_finite() {
        return 0.0;
    }
    let done = at + law.walk_lead_ms + (slab.j as f64 / slab.n as f64) * law.walk_form_ms;
    let from = f64::max(at, done - SLAB_RISE_MS);
    if done <= from {
        if now >= done {
            1.0
        } else {
            0.0
        }
    } else {
        ((now - from) / (done - from)).clamp(0.0, 1.0)
    }
}
/// slabMatrix: a slab's matrix as it rises out of the lava, overshoots, rocks and settles (column-major, 32-bit).
pub fn slab_matrix(law: &CourtLaw, slab: &Slab, xa: &[f64], now: f64) -> [f32; 16] {
    let p = slab_rise(law, slab, xa, now);
    let sm = |x: f64| x * x * (3.0 - 2.0 * x);
    let e = if p >= 1.0 {
        1.0
    } else if p < 0.8 {
        1.04 * sm(p / 0.8)
    } else {
        1.04 - 0.04 * sm((p - 0.8) / 0.2)
    };
    let y = if p <= 0.0 { LAVA_Y - SLAB_ROOT_M - 4.0 } else { LAVA_Y + (0.0 - LAVA_Y) * e };
    let tilt = if p >= 1.0 { 0.0 } else { 0.18 * (1.0 - p) * sin(slab.j as f64 * 1.7 + 0.5) };
    let (cy, sy, ct, st) = (cos(slab.yaw), sin(slab.yaw), cos(tilt), sin(tilt));
    let k = slab.len / SLAB_LEN_M;
    let [px, _, pz] = law.to_dungeon(slab.x, 0.0, slab.z);
    [cy * ct, st, -sy * ct, 0.0, -cy * st, ct, sy * st, 0.0, sy * k, 0.0, cy * k, 0.0, px, y, pz, 1.0].map(|v| v as f32)
}
/// buildWalkSlabModel: one slab, SLAB_LEN_M long along its local z, its root a point under it.
pub fn build_walk_slab_model(law: &CourtLaw) -> Model {
    let mut f = Faces::new();
    let (hw, hl, t) = (law.walk_half_w, SLAB_LEN_M / 2.0 - 0.04, SLAB_THICK_M);
    let (tl, tr, br, bl) = ([-hw, 0.0, -hl], [hw, 0.0, -hl], [hw, 0.0, hl], [-hw, 0.0, hl]);
    let uv = |p: V3| [p[0] / FLOOR_TILE_M, p[2] / FLOOR_TILE_M];
    f.quad(COURT_FLOOR_RECORD, tl, bl, br, tr, uv(tl), uv(bl), uv(br), uv(tr));
    let d = |p: V3| [p[0], p[1] - t, p[2]];
    for (a, b, u) in [(tl, tr, 1.0), (tr, br, 0.4), (br, bl, 1.0), (bl, tl, 0.4)] {
        f.quad(STONE, d(a), a, b, d(b), [0.0, 0.0], [0.0, 0.3], [u, 0.3], [u, 0.0]);
    }
    let tip = [0.4, -t - SLAB_ROOT_M, 0.1];
    let ring = [d(tl), d(tr), d(br), d(bl)];
    for i in 0..4 {
        f.tri(STONE, ring[(i + 1) % 4], ring[i], tip, [1.0, 0.0], [0.0, 0.0], [0.5, 3.0]);
    }
    f.pack(court_tex).0
}
