//! What a town's yards are made of: `src/world/merchantYards/merchantYardModels.js`. Each yard in its own frame (y up
//! from its ground, its gate's side along +z, x across), worn in the yards' own pictures (`super::art`). Every face is
//! wound outward and the collider is the same triangles, less the hung signboards (`sight`). The Stable, the Wagon
//! Yard and the Joinery; the horses, wagons and keepers that stand in them are the host's (`yard_points`).

use super::art::rec;
use super::kit::{
    self, assemble, box_, drum, fence_run, floor, hexa, lean_to, norm, post, signboard, sub, topped, wheel, Faces,
    Fence, LeanTo, YardModel, PLAIN, SINK, TILE_M, UNDER, V3,
};
use crate::makers::js::{cos, sin, PI};

/// YARD_FOOT (src/world/merchantYards/merchantYardSites.js): a yard's half extents, x across and z deep, metres.
pub const FOOT_STABLE: [f64; 2] = [7.0, 5.75];
pub const FOOT_TRANSPORT: [f64; 2] = [9.0, 6.75];
pub const FOOT_CARPENTER: [f64; 2] = [7.0, 6.0];

/// A yard's fence: its span, its height and its rails' heights.
pub struct FenceSpec {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub h: f64,
    pub rails: [f64; 2],
}
/// A gate arch: half its way in, its posts' height and its beam's.
pub struct Gate {
    pub half: f64,
    pub post_h: f64,
    pub beam_y: f64,
}
/// A lean-to's depth and heights.
pub struct Shed {
    pub z0: f64,
    pub z1: f64,
    pub back_h: f64,
    pub front_h: f64,
}

/// STABLE_YARD.
pub const STABLE_FENCE: FenceSpec = FenceSpec { x0: -6.5, x1: 6.5, z0: -5.75, z1: 4.25, h: 1.35, rails: [0.55, 1.1] };
pub const STABLE_GATE: Gate = Gate { half: 1.6, post_h: 3.5, beam_y: 3.3 };
pub const STABLE_SHED: Shed = Shed { z0: -5.75, z1: -2.55, back_h: 3.2, front_h: 2.55 };
/// The three horses: [x, z, forward x, forward z].
pub const STABLE_HORSES: [[f64; 4]; 3] = [[-3.8, 1.0, 0.8, 0.6], [0.2, -1.0, -0.2, -1.0], [3.4, 0.6, -0.6, 0.8]];
pub const STABLE_KEEPER: [f64; 2] = [2.2, 3.5];

/// WAGON_YARD.
pub const WAGON_FENCE: FenceSpec = FenceSpec { x0: -8.5, x1: 8.5, z0: -6.75, z1: 5.25, h: 1.1, rails: [0.5, 0.95] };
pub const WAGON_OPENING: f64 = 6.2;
pub const WAGON_SHED: Shed = Shed { z0: -6.75, z1: -4.35, back_h: 3.0, front_h: 2.5 };
/// The signpost: its place, height, arm height and the arm's far end x.
pub const WAGON_POST: [f64; 5] = [-7.6, 6.15, 3.6, 3.3, -5.4];
/// Each wagon on show: its kind and the middle of its ground [x, z].
pub const WAGON_WAGONS: [(&str, f64, f64); 3] = [("cart", -5.6, 0.4), ("openWagon", 0.0, 0.4), ("caravan", 5.6, 0.4)];
pub const WAGON_KEEPER: [f64; 2] = [-5.2, 5.7];

/// CARPENTER_YARD (its fence has no z0: the shop's back is the yard's back).
pub const CARPENTER_FENCE: FenceSpec =
    FenceSpec { x0: -6.5, x1: 6.5, z0: f64::NAN, z1: 4.5, h: 1.1, rails: [0.5, 0.95] };
pub const CARPENTER_GATE: Gate = Gate { half: 1.8, post_h: 3.5, beam_y: 3.3 };
pub const CARPENTER_SHOP: Shed = Shed { z0: -6.0, z1: -2.6, back_h: 3.3, front_h: 2.7 };
/// The workbench's top [x0, y0, z0, x1, y1, z1].
pub const CARPENTER_BENCH: [f64; 6] = [-1.7, 0.88, -5.6, 1.7, 0.98, -4.85];
pub const CARPENTER_KEEPER: [f64; 2] = [-2.6, 3.1];

/// The paddock or yard's two sides from the shed's front, its front either side of a way in `half` wide.
fn sides_and_front(f: &mut Faces, fs: &FenceSpec, shed_z1: f64, half: f64, step: f64) {
    let fence = Fence { step, ..Fence::new(fs.h, &fs.rails) };
    let open = Fence { ends: false, ..fence };
    fence_run(f, fs.x0, shed_z1, fs.x0, fs.z1, fence);
    fence_run(f, fs.x1, shed_z1, fs.x1, fs.z1, fence);
    fence_run(f, fs.x0, fs.z1, -half, fs.z1, open);
    fence_run(f, half, fs.z1, fs.x1, fs.z1, open);
}

/// A gate arch: its two posts, the beam over the way in, the signboard hung from the beam.
fn gate_arch(f: &mut Faces, g: &Gate, z1: f64, sign: u32) {
    for x in [-g.half, g.half] {
        post(f, x, z1, g.post_h, 0.24, rec::WOOD);
    }
    box_(f, rec::WOOD, -g.half - 0.35, g.beam_y, z1 - 0.12, g.half + 0.35, g.beam_y + 0.22, z1 + 0.12, &UNDER);
    signboard(f, sign, 0.0, g.beam_y - 0.2 - kit::SIGN_BOARD_H / 2.0, z1, g.beam_y);
}

fn shed<'a>(fs: &FenceSpec, s: &Shed, posts: &'a [f64], stalls: &'a [f64]) -> LeanTo<'a> {
    LeanTo {
        x0: fs.x0,
        x1: fs.x1,
        z0: s.z0,
        z1: s.z1,
        back_h: s.back_h,
        front_h: s.front_h,
        posts,
        stalls,
        stall_h: 1.4,
        stall_to: None,
    }
}

/// buildStableModel: the Stable in its own frame.
pub fn build_stable_model() -> YardModel {
    let mut f = Faces::new();
    let (fs, g, s) = (&STABLE_FENCE, &STABLE_GATE, &STABLE_SHED);
    floor(&mut f, rec::DIRT, fs.x0 + 0.05, s.z0 + 0.15, fs.x1 - 0.05, fs.z1 - 0.05);
    lean_to(&mut f, &shed(fs, s, &[fs.x0 + 0.1, -2.15, 2.15, fs.x1 - 0.1], &[-2.15, 2.15]));
    sides_and_front(&mut f, fs, s.z1, g.half, 2.2);
    gate_arch(&mut f, g, fs.z1, rec::SIGN_STABLE);
    for (x, y) in [(-5.2, 0.0), (-4.05, 0.0), (-4.62, 0.5)] {
        box_(&mut f, rec::HAY, x - 0.5, y, s.z0 + 0.35, x + 0.5, y + 0.5, s.z0 + 0.95, &PLAIN);
    }
    box_(&mut f, rec::PLANK, -1.6, 0.6, s.z0 + 0.15, 1.6, 1.0, s.z0 + 0.7, &topped(rec::HAY, true));
    drum(&mut f, rec::HAY, 4.3, -4.3, 7, 1.0, 0.25, 0.0, 0.85, rec::HAY);
    let (tx0, tx1, tz0, tz1, th, w) = (5.25, 6.05, -1.2, 1.4, 0.6, 0.06);
    box_(&mut f, rec::PLANK, tx0, 0.0, tz0, tx1, 0.12, tz1, &PLAIN);
    box_(&mut f, rec::PLANK, tx0, 0.0, tz0, tx0 + w, th, tz1, &PLAIN);
    box_(&mut f, rec::PLANK, tx1 - w, 0.0, tz0, tx1, th, tz1, &PLAIN);
    box_(&mut f, rec::PLANK, tx0, 0.0, tz0, tx1, th, tz0 + w, &PLAIN);
    box_(&mut f, rec::PLANK, tx0, 0.0, tz1 - w, tx1, th, tz1, &PLAIN);
    f.quad(
        rec::WATER,
        [tx0 + w, 0.48, tz0 + w],
        [tx1 - w, 0.48, tz0 + w],
        [tx1 - w, 0.48, tz1 - w],
        [tx0 + w, 0.48, tz1 - w],
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 2.0],
        [0.0, 2.0],
        [0.0, 1.0, 0.0],
    );
    let hz = FOOT_STABLE[1] - 0.55;
    fence_run(&mut f, 3.0, hz, 5.6, hz, Fence { s: 0.14, ..Fence::new(1.1, &[1.0]) });
    assemble(&f, kit::YARD_ARCHIVE)
}

/// buildTransportModel: the Wagon Yard in its own frame.
pub fn build_transport_model() -> YardModel {
    let mut f = Faces::new();
    let (fs, s) = (&WAGON_FENCE, &WAGON_SHED);
    let [px, pz, ph, arm_y, arm_to] = WAGON_POST;
    floor(&mut f, rec::GRAVEL, fs.x0 + 0.05, s.z0 + 0.15, fs.x1 - 0.05, fs.z1 - 0.05);
    lean_to(&mut f, &shed(fs, s, &[fs.x0 + 0.1, -2.8, 2.8, fs.x1 - 0.1], &[]));
    sides_and_front(&mut f, fs, s.z1, WAGON_OPENING, 2.4);
    for x in [-WAGON_OPENING, WAGON_OPENING] {
        post(&mut f, x, fs.z1, 1.6, 0.22, rec::WOOD);
    }
    box_(&mut f, rec::PLANK, -7.7, 0.0, s.z0 + 0.3, -5.5, 0.85, s.z0 + 1.05, &topped(rec::WOOD, false));
    wheel(&mut f, [-3.9, 0.62, s.z0 + 0.42], 0.6, 0.18, 10, 0.05);
    wheel(&mut f, [-2.2, 0.62, s.z0 + 0.42], 0.6, 0.22, 12, 0.05);
    for k in 0..4 {
        let (y, dz) = (k as f64 * 0.1, (k % 2) as f64 * 0.05);
        box_(&mut f, rec::WOOD, 1.8, y, s.z0 + 0.3 + dz, 5.0, y + 0.09, s.z0 + 0.95 + dz, &PLAIN);
    }
    drum(&mut f, rec::PLANK, 6.9, s.z0 + 0.7, 10, 0.36, 0.36, 0.0, 0.95, rec::WOOD);
    post(&mut f, px, pz, ph, 0.22, rec::WOOD);
    box_(&mut f, rec::WOOD, px, arm_y, pz - 0.08, arm_to, arm_y + 0.16, pz + 0.08, &UNDER);
    box_(&mut f, rec::WOOD, px + 0.1, arm_y - 0.5, pz - 0.05, px + 0.2, arm_y, pz + 0.05, &PLAIN);
    let sx = (px + arm_to) / 2.0 + 0.1;
    signboard(&mut f, rec::SIGN_TRANSPORT, sx, arm_y - 0.25 - kit::SIGN_BOARD_H / 2.0, pz, arm_y);
    assemble(&f, kit::YARD_ARCHIVE)
}

/// logZ: a log along z from z0 to z1, its axis at (x, yc), radius r: bark round it, end grain at its two ends.
fn log_z(f: &mut Faces, x: f64, yc: f64, z0: f64, z1: f64, r: f64, sides: u32) {
    let p = |a: f64, z: f64| [x + cos(a) * r, yc + sin(a) * r, z];
    let n = sides as f64;
    let round = (2.0 * PI * r) / n / TILE_M;
    for k in 0..sides {
        let kf = k as f64;
        let a = (kf / n) * PI * 2.0;
        let b = ((kf + 1.0) / n) * PI * 2.0;
        let m = (a + b) / 2.0;
        f.quad(
            rec::BARK,
            p(a, z0),
            p(b, z0),
            p(b, z1),
            p(a, z1),
            [z0 / TILE_M, kf * round],
            [z0 / TILE_M, (kf + 1.0) * round],
            [z1 / TILE_M, (kf + 1.0) * round],
            [z1 / TILE_M, kf * round],
            [cos(m), sin(m), 0.0],
        );
        let ua = [0.5 + cos(a) * 0.48, 0.5 - sin(a) * 0.48];
        let ub = [0.5 + cos(b) * 0.48, 0.5 - sin(b) * 0.48];
        f.tri(rec::ENDGRAIN, [x, yc, z1], p(a, z1), p(b, z1), [0.5, 0.5], ua, ub);
        f.tri(rec::ENDGRAIN, [x, yc, z0], p(b, z0), p(a, z0), [0.5, 0.5], ub, ua);
    }
}

/// beam: a square section `half` each side, from p to q, its foot laid.
fn beam(f: &mut Faces, rec: u32, p: V3, q: V3, half: f64) {
    let d = norm(sub(q, p));
    let r = if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let u = norm(kit::cross(d, r));
    let v = kit::cross(d, u);
    let at = |o: V3, su: f64, sv: f64| {
        [
            o[0] + (u[0] * su + v[0] * sv) * half,
            o[1] + (u[1] * su + v[1] * sv) * half,
            o[2] + (u[2] * su + v[2] * sv) * half,
        ]
    };
    let c = [at(p, -1.0, -1.0), at(p, 1.0, -1.0), at(p, 1.0, 1.0), at(p, -1.0, 1.0)];
    let e = [at(q, -1.0, -1.0), at(q, 1.0, -1.0), at(q, 1.0, 1.0), at(q, -1.0, 1.0)];
    hexa(f, rec, [c[0], c[1], c[2], c[3], e[0], e[1], e[2], e[3]], &UNDER);
}

/// furniture's options: top thickness, leg side, a chair's back over the seat (0: none), which way it faces, its rail.
#[derive(Clone, Copy)]
struct Furn {
    t: f64,
    leg: f64,
    back: f64,
    back_z: f64,
    rail: bool,
}
const FURN: Furn = Furn { t: 0.05, leg: 0.05, back: 0.0, back_z: -1.0, rail: true };

/// furniture: a table, a chair or a bench, its top `w` by `d` at `y` on four legs; a chair's back legs carried up.
#[allow(clippy::too_many_arguments)]
fn furniture(f: &mut Faces, x: f64, z: f64, w: f64, d: f64, y: f64, o: Furn) {
    let (x0, x1, z0, z1) = (x - w / 2.0, x + w / 2.0, z - d / 2.0, z + d / 2.0);
    let leg = o.leg;
    box_(f, rec::PLANK, x0, y - o.t, z0, x1, y, z1, &topped(rec::WOOD, true));
    for (lx, lz) in [(x0 + leg, z0 + leg), (x1 - leg, z0 + leg), (x1 - leg, z1 - leg), (x0 + leg, z1 - leg)] {
        let dz = lz - z;
        let sign = if dz > 0.0 {
            1.0
        } else if dz < 0.0 {
            -1.0
        } else {
            0.0
        };
        let tall = o.back > 0.0 && sign == o.back_z;
        let top = if tall { y + o.back } else { y - o.t };
        box_(f, rec::WOOD, lx - leg / 2.0, 0.0, lz - leg / 2.0, lx + leg / 2.0, top, lz + leg / 2.0, &PLAIN);
    }
    if o.back > 0.0 && o.rail {
        let bz = if o.back_z < 0.0 { z0 + leg } else { z1 - leg };
        let (yb, l2) = (y + o.back, leg / 2.0);
        box_(f, rec::WOOD, x0 + l2, yb - 0.08, bz - l2, x1 - l2, yb - 0.02, bz + l2, &PLAIN);
    }
}

/// buildCarpenterModel: the Joinery in its own frame.
pub fn build_carpenter_model() -> YardModel {
    let mut f = Faces::new();
    let (fs, g, s) = (&CARPENTER_FENCE, &CARPENTER_GATE, &CARPENTER_SHOP);
    let f_ = &mut f;
    floor(f_, rec::SHAVINGS, fs.x0 + 0.05, s.z0 + 0.15, fs.x1 - 0.05, fs.z1 - 0.05);
    lean_to(f_, &shed(fs, s, &[fs.x0 + 0.1, -2.4, 2.4, fs.x1 - 0.1], &[]));
    sides_and_front(f_, fs, s.z1, g.half, 2.2);
    gate_arch(f_, g, fs.z1, rec::SIGN_CARPENTER);
    let [bx0, by0, bz0, bx1, by1, bz1] = CARPENTER_BENCH;
    let (w, p, i) = (rec::WOOD, rec::PLANK, rec::IRON);
    box_(f_, p, bx0, by0, bz0, bx1, by1, bz1, &topped(w, true));
    for (lx, lz) in [(bx0 + 0.1, bz0 + 0.1), (bx1 - 0.1, bz0 + 0.1), (bx1 - 0.1, bz1 - 0.1), (bx0 + 0.1, bz1 - 0.1)] {
        box_(f_, w, lx - 0.06, 0.0, lz - 0.06, lx + 0.06, by0, lz + 0.06, &PLAIN);
    }
    box_(f_, p, bx0 + 0.16, 0.22, bz0 + 0.04, bx1 - 0.16, 0.27, bz1 - 0.04, &UNDER);
    box_(f_, w, bx0 + 0.08, 0.66, bz1, bx0 + 0.38, by1 + 0.04, bz1 + 0.14, &UNDER);
    box_(f_, i, bx0 + 0.2, 0.74, bz1 + 0.14, bx0 + 0.26, 0.8, bz1 + 0.34, &UNDER);
    box_(f_, w, 0.3, by1, -5.32, 0.64, by1 + 0.08, -5.22, &PLAIN);
    box_(f_, i, 0.44, by1 + 0.08, -5.3, 0.48, by1 + 0.12, -5.24, &PLAIN);
    box_(f_, w, -0.86, by1, -5.42, -0.66, by1 + 0.12, -5.28, &PLAIN);
    box_(f_, w, -0.78, by1 + 0.03, -5.28, -0.74, by1 + 0.07, -4.98, &PLAIN);
    box_(f_, p, 0.9, by1, -5.1, 1.4, by1 + 0.03, -4.95, &PLAIN);
    box_(f_, p, 1.0, by1 + 0.03, -5.3, 1.35, by1 + 0.06, -5.18, &PLAIN);
    // The tool board on the back wall: a saw, a hammer, a square and three chisels.
    let wz = s.z0 + 0.15;
    let tz = wz + 0.05;
    box_(f_, p, -1.6, 1.35, wz, 1.6, 2.15, tz, &PLAIN);
    box_(f_, i, -1.3, 1.62, tz, -0.5, 1.84, tz + 0.02, &PLAIN);
    box_(f_, w, -1.48, 1.56, tz, -1.28, 1.9, tz + 0.04, &PLAIN);
    box_(f_, w, -0.2, 1.5, tz, -0.15, 1.92, tz + 0.04, &PLAIN);
    box_(f_, i, -0.3, 1.92, tz, -0.05, 2.0, tz + 0.05, &PLAIN);
    box_(f_, i, 0.3, 1.55, tz, 0.8, 1.6, tz + 0.02, &PLAIN);
    box_(f_, i, 0.3, 1.6, tz, 0.35, 1.95, tz + 0.02, &PLAIN);
    for cx in [1.0, 1.17, 1.34] {
        box_(f_, w, cx - 0.03, 1.75, tz, cx + 0.03, 1.95, tz + 0.04, &PLAIN);
        box_(f_, i, cx - 0.015, 1.55, tz, cx + 0.015, 1.75, tz + 0.02, &PLAIN);
    }
    // The timber rack in the left bay.
    for x in [-6.1, -3.0] {
        post(f_, x, -5.5, 2.2, 0.12, rec::WOOD);
    }
    for (k, y) in [0.6, 1.2, 1.8].into_iter().enumerate() {
        let k = k as f64;
        box_(f_, p, -6.14, y - 0.04, wz, -2.96, y, -5.2, &topped(w, true));
        box_(f_, w, -5.9 + k * 0.1, y, wz + 0.05, -3.3, y + 0.06, -5.32, &UNDER);
        box_(f_, w, -5.8, y + 0.06, wz + 0.08, -3.5 - k * 0.15, y + 0.12, -5.4, &UNDER);
    }
    // The right bay: a chair half made, a chest, a barrel of dowels.
    furniture(f_, 4.2, -4.0, 0.44, 0.44, 0.46, Furn { back: 0.46, back_z: -1.0, rail: false, ..FURN });
    box_(f_, p, 2.9, 0.0, -5.75, 3.8, 0.55, -5.2, &topped(w, false));
    box_(f_, i, 3.3, 0.38, -5.2, 3.4, 0.5, -5.18, &PLAIN);
    drum(f_, p, 5.6, -5.25, 10, 0.32, 0.32, 0.0, 0.8, w);
    for (dx, dz) in [(-0.1, -0.05), (0.05, 0.08), (0.12, -0.1), (-0.05, 0.12)] {
        let (x, z) = (5.6 + dx, -5.25 + dz);
        box_(f_, w, x - 0.02, 0.8, z - 0.02, x + 0.02, 1.12, z + 0.02, &PLAIN);
    }
    // The log pile: three on the ground, two in the grooves over them.
    let (r, lz0, lz1): (f64, f64, f64) = (0.28, -1.8, 0.6);
    let up = ((2.0 * r) * (2.0 * r) - (r + 0.02) * (r + 0.02)).sqrt();
    for x in [-5.6, -5.0, -4.4] {
        log_z(f_, x, r, lz0, lz1, r, 9);
    }
    for x in [-5.3, -4.7] {
        log_z(f_, x, r + up, lz0 + 0.15, lz1 - 0.1, r, 9);
    }
    // Two sawhorses and a plank across them.
    for z in [-0.5, 0.9] {
        box_(f_, w, -2.9, 0.68, z - 0.05, -1.5, 0.78, z + 0.05, &UNDER);
        for x in [-2.75, -1.65] {
            for sg in [-1.0, 1.0] {
                beam(f_, w, [x, 0.05 - SINK, z + sg * 0.32], [x, 0.7, z + sg * 0.03], 0.035);
            }
        }
    }
    box_(f_, p, -2.36, 0.78, -1.0, -2.04, 0.83, 1.5, &topped(w, true));
    // The chopping block and the axe in it.
    drum(f_, rec::BARK, 0.9, 0.0, 9, 0.32, 0.3, 0.0, 0.55, rec::ENDGRAIN);
    box_(f_, i, 0.82, 0.47, -0.02, 1.02, 0.6, 0.02, &UNDER);
    beam(f_, w, [0.98, 0.56, 0.0], [1.32, 1.08, 0.0], 0.025);
    // The plank stack drying on two bearers, sticks between its layers.
    for x in [2.9, 5.5] {
        box_(f_, w, x - 0.08, 0.0, -1.85, x + 0.08, 0.15, -0.15, &PLAIN);
    }
    for k in 0..5 {
        let y = 0.15 + k as f64 * 0.11;
        for j in 0..4 {
            let j = j as f64;
            box_(f_, p, 2.6, y, -1.8 + j * 0.4, 5.8, y + 0.06, -1.5 + j * 0.4, &topped(w, true));
        }
        if k < 4 {
            for x in [2.8, 4.2, 5.6] {
                box_(f_, w, x - 0.025, y + 0.06, -1.82, x + 0.025, y + 0.11, -0.18, &PLAIN);
            }
        }
    }
    // The work on show by the gate: a table, a chair at each end, a bench.
    furniture(f_, 4.1, 2.65, 1.4, 0.9, 0.76, Furn { t: 0.05, leg: 0.06, ..FURN });
    furniture(f_, 2.95, 2.65, 0.42, 0.42, 0.45, Furn { back: 0.5, back_z: -1.0, ..FURN });
    furniture(f_, 5.25, 2.65, 0.42, 0.42, 0.45, Furn { back: 0.5, back_z: 1.0, ..FURN });
    furniture(f_, -4.5, 3.2, 1.6, 0.34, 0.46, Furn { leg: 0.06, ..FURN });
    assemble(&f, kit::YARD_ARCHIVE)
}

/// buildYardModel: a yard's model by kind (anything not `transport` or `carpenter` the Stable).
pub fn build_yard_model(kind: &str) -> YardModel {
    match kind {
        "transport" => build_transport_model(),
        "carpenter" => build_carpenter_model(),
        _ => build_stable_model(),
    }
}

/// signBoxOf: where a yard's signboard hangs, [x0, y0, z0, x1, y1, z1], grown a little (a press on it reads it).
pub fn sign_box_of(kind: &str) -> [f64; 6] {
    let (w, h, grow) = (kit::SIGN_BOARD_W, kit::SIGN_BOARD_H, 0.1);
    let (x, y, z) = match kind {
        "carpenter" => (None, CARPENTER_GATE.beam_y - 0.2 - h / 2.0, CARPENTER_FENCE.z1),
        "transport" => {
            let [px, pz, _, arm_y, arm_to] = WAGON_POST;
            (Some((px + arm_to) / 2.0 + 0.1), arm_y - 0.25 - h / 2.0, pz)
        }
        _ => (None, STABLE_GATE.beam_y - 0.2 - h / 2.0, STABLE_FENCE.z1),
    };
    match x {
        Some(x) => [x - w / 2.0 - grow, y - h / 2.0 - grow, z - 0.15, x + w / 2.0 + grow, y + h / 2.0 + grow, z + 0.15],
        None => [-w / 2.0 - grow, y - h / 2.0 - grow, z - 0.15, w / 2.0 + grow, y + h / 2.0 + grow, z + 0.15],
    }
}

/// benchBoxOf: the Joinery's workbench as the eye's box, its top down to the floor, a little over it.
pub fn bench_box_of() -> [f64; 6] {
    let b = CARPENTER_BENCH;
    [b[0] - 0.05, 0.0, b[2] - 0.05, b[3] + 0.05, b[4] + 0.15, b[5] + 0.4]
}

/// yardPoints: the keeper's place and what stands in the yard (the Stable's horses, the Wagon Yard's wagons, the
/// Joinery's workbench box).
#[derive(Clone, Debug, PartialEq)]
pub struct YardPoints {
    pub keeper: [f64; 2],
    pub horses: Vec<[f64; 4]>,
    pub wagons: Vec<(&'static str, f64, f64)>,
    pub bench: Option<[f64; 6]>,
}
pub fn yard_points(kind: &str) -> YardPoints {
    match kind {
        "transport" => YardPoints { keeper: WAGON_KEEPER, horses: vec![], wagons: WAGON_WAGONS.to_vec(), bench: None },
        "carpenter" => {
            YardPoints { keeper: CARPENTER_KEEPER, horses: vec![], wagons: vec![], bench: Some(bench_box_of()) }
        }
        _ => YardPoints { keeper: STABLE_KEEPER, horses: STABLE_HORSES.to_vec(), wagons: vec![], bench: None },
    }
}
