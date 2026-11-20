//! The port's shipyard (`src/world/shipyardModel.js`): a fenced yard of sawdust behind a sea wall, a hull building on
//! the stocks (keel, stem, frames, lower strakes, shores, ground ways and a scaffold), the shipmaster's office, the crew
//! hall with its long table and CREW board, the timber yard with its steam box, the sheerlegs and the capstan.

use super::kit::{
    assemble, box6, box_, drum, fence_run, floor, hexa, post, signboard, uv_of, Built, Faces, Fence, Hexa, SIGN_H,
    SIGN_T, SIGN_W, YARD_SINK, YARD_TILE_M,
};
use super::rec as r;
use super::{PORT_ARCHIVE, SHIPYARD_FOOT};
use crate::makers::js::{cos, round, sin, PI};
use crate::makers::meshkit::{Uv, V3};

/// shipyardModel.js SHIPYARD, metres in the yard's frame.
pub mod dims {
    use super::SHIPYARD_FOOT as F;
    pub const FENCE_X0: f64 = -F[0] + 0.2;
    pub const FENCE_X1: f64 = F[0] - 0.2;
    pub const FENCE_Z0: f64 = -F[1] + 0.2;
    pub const FENCE_Z1: f64 = F[1] - 0.2;
    pub const FENCE_H: f64 = 1.3;
    pub const FENCE_RAILS: [f64; 2] = [0.5, 1.05];
    pub const GATE_X0: f64 = -1.0;
    pub const GATE_X1: f64 = 3.4;
    pub const GATE_POST_H: f64 = 4.3;
    pub const GATE_BEAM_Y: f64 = 3.95;

    pub const HULL_X: f64 = -5.2;
    pub const Z_STERN: f64 = -6.9;
    pub const Z_BOW: f64 = 4.7;
    pub const HALF: f64 = 2.05;
    pub const KEEL: f64 = 0.95;
    pub const KEEL_H: f64 = 0.32;
    pub const SHEER: f64 = 3.55;
    pub const MID: f64 = -1.3;

    pub const O_X0: f64 = 3.7;
    pub const O_X1: f64 = 10.5;
    pub const O_Z0: f64 = 1.7;
    pub const O_Z1: f64 = 7.3;
    pub const O_WALL_H: f64 = 2.9;
    pub const O_RIDGE: f64 = 4.5;
    pub const PORCH_X: f64 = 2.5;

    pub const A_X0: f64 = 3.5;
    pub const A_X1: f64 = 10.5;
    pub const A_Z0: f64 = -7.4;
    pub const A_Z1: f64 = 0.3;
    pub const A_BACK_H: f64 = 3.3;
    pub const A_FRONT_H: f64 = 2.7;

    pub const SEA_GAP0: f64 = -8.0;
    pub const SEA_GAP1: f64 = -2.4;
    pub const SEA_H: f64 = 0.9;
    /// The steam box and its firebox, [x0, y0, z0, x1, y1, z1].
    pub const STEAM_BOX: [f64; 6] = [-F[0] + 2.85, 0.9, -1.4, -F[0] + 3.85, 1.5, 2.2];
    pub const FIREBOX: [f64; 6] = [-F[0] + 2.9, 0.0, 2.3, -F[0] + 3.8, 0.8, 3.1];
    pub const SCAFFOLD_OUT: f64 = 1.05;
    pub const SCAFFOLD_POSTS: [f64; 4] = [-6.0, -3.0, 0.0, 3.0];
    pub const CAPSTAN: [f64; 4] = [-0.4, -6.25, 1.1, 0.8];
    pub const LANTERN: [f64; 3] = [3.25, 1.9, 5.33];
    pub const KEEPER: [f64; 2] = [3.05, 4.4];
    pub const CREWMASTER: [f64; 2] = [9.2, -3.6];
    pub const RECRUITS: [[f64; 2]; 3] = [[5.3, -1.4], [4.5, -4.6], [5.7, -6.4]];
    pub const WORKERS: [[f64; 3]; 2] = [[-2.2, 1.6, 2.25], [-8.3, 3.55, 0.0]];
}
use dims::*;

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
use super::kit::{cross, norm as unit, sub};

/// A beam from `a` to `b`, `w` across and `h` deep, both ends capped.
pub fn beam(f: &mut Faces, rec: u32, a: V3, b: V3, w: f64, h: f64) {
    let u = unit(sub(b, a));
    let rf = if u[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let s = scale(unit(cross(u, rf)), w / 2.0);
    let t = scale(unit(cross(s, u)), h / 2.0);
    let c = |p: V3, i: f64, j: f64| add(add(p, scale(s, i)), scale(t, j));
    let corners = [
        c(a, -1., -1.),
        c(a, 1., -1.),
        c(a, 1., 1.),
        c(a, -1., 1.),
        c(b, -1., -1.),
        c(b, 1., -1.),
        c(b, 1., 1.),
        c(b, -1., 1.),
    ];
    hexa(f, rec, &corners, Hexa::UNDER);
}

/// A log along z from z0 to z1 at (x, y), radius `r`, its bark `rec` and its cut ends `end`.
#[allow(clippy::too_many_arguments)]
pub fn log_z(f: &mut Faces, rec: u32, x: f64, y: f64, z0: f64, z1: f64, rr: f64, sides: u32, end: u32) {
    for k in 0..sides {
        let a = (k as f64 / sides as f64) * PI * 2.0;
        let b = ((k + 1) as f64 / sides as f64) * PI * 2.0;
        let p = |ang: f64, z: f64| [x + cos(ang) * rr, y + sin(ang) * rr, z];
        let out = [cos((a + b) / 2.0), sin((a + b) / 2.0), 0.0];
        let u = (rr * PI * 2.0) / sides as f64 / YARD_TILE_M;
        let v = (z1 - z0) / YARD_TILE_M;
        f.quad(rec, p(a, z0), p(b, z0), p(b, z1), p(a, z1), [0.0, 0.0], [u, 0.0], [u, v], [0.0, v], out);
        let (ua, ub) = ([0.5 + cos(a) * 0.4, 0.5 + sin(a) * 0.4], [0.5 + cos(b) * 0.4, 0.5 + sin(b) * 0.4]);
        f.tri(end, [x, y, z1], p(a, z1), p(b, z1), [0.5, 0.5], ua, ub);
        f.tri(end, [x, y, z0], p(b, z0), p(a, z0), [0.5, 0.5], ub, ua);
    }
}

#[allow(clippy::too_many_arguments)]
fn two_sided(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv, n: V3) {
    f.quad(rec, a, b, c, d, ua, ub, uc, ud, n);
    f.quad(rec, a, b, c, d, ua, ub, uc, ud, scale(n, -1.0));
}

/// Her half-breadth at station z.
pub fn hull_half(z: f64) -> f64 {
    let t = (z - MID) / ((Z_BOW - Z_STERN) / 2.0);
    HALF * 0.12f64.max(1.0 - t * t * t * t * (if t > 0.0 { 0.95 } else { 0.7 }))
}
/// Her sheer at station z.
pub fn hull_sheer(z: f64) -> f64 {
    let t = (z - MID) / ((Z_BOW - Z_STERN) / 2.0);
    SHEER + 0.45 * t * t + if t > 0.0 { 0.2 * t } else { 0.0 }
}
/// A point of her section at station z, `t` up the frame, on side `s`.
pub fn hull_point(z: f64, t: f64, s: f64) -> V3 {
    let bottom = KEEL + KEEL_H;
    let (top, b) = (hull_sheer(z), hull_half(z));
    let q = 1.0 - t.min(0.82) / 0.82;
    let out = (0f64.max(1.0 - q * q)).sqrt() - if t > 0.82 { (0.08 * (t - 0.82)) / 0.18 } else { 0.0 };
    [HULL_X + s * b * out, bottom + (top - bottom) * t, z]
}
/// Her frames' stations, stern to bow.
pub fn hull_stations() -> [f64; 14] {
    std::array::from_fn(|i| round((Z_STERN + 0.55 + i as f64 * 0.83) * 100.0) / 100.0)
}
pub const PLANKED_TO: f64 = 0.55;
const T_STEPS: [f64; 8] = [0.0, 0.12, 0.25, 0.4, 0.55, 0.7, 0.85, 1.0];

fn hull_on_stocks(f: &mut Faces) {
    let mut z = Z_STERN + 0.3;
    while z <= Z_BOW - 0.2 {
        box_(f, r::WOOD, HULL_X - 0.32, 0.0, z - 0.25, HULL_X + 0.32, KEEL, z + 0.25, Hexa::top(r::TAR));
        z += 1.45;
    }
    box_(f, r::TAR, HULL_X - 0.15, KEEL, Z_STERN, HULL_X + 0.15, KEEL + KEEL_H, Z_BOW, Hexa::UNDER);
    let stem: Vec<V3> = (0..=5)
        .map(|k| {
            let a = (k as f64 / 5.0) * (PI / 2.0);
            [
                HULL_X,
                KEEL + KEEL_H * 0.5 + sin(a) * (hull_sheer(Z_BOW) + 0.6 - KEEL),
                Z_BOW - 0.2 + (1.0 - cos(a)) * 0.95,
            ]
        })
        .collect();
    for k in 0..stem.len() - 1 {
        beam(f, r::WOOD, stem[k], stem[k + 1], 0.22, 0.26);
    }
    beam(
        f,
        r::WOOD,
        [HULL_X, KEEL + 0.1, Z_STERN + 0.1],
        [HULL_X, hull_sheer(Z_STERN) + 0.5, Z_STERN - 0.55],
        0.22,
        0.26,
    );
    let st = hull_stations();
    for &z in &st {
        for s in [-1.0, 1.0] {
            for k in 0..T_STEPS.len() - 1 {
                beam(f, r::WOOD, hull_point(z, T_STEPS[k], s), hull_point(z, T_STEPS[k + 1], s), 0.14, 0.12);
            }
        }
    }
    let mut stations = vec![Z_STERN + 0.1];
    stations.extend(st);
    stations.push(Z_BOW - 0.15);
    for s in [-1.0, 1.0] {
        for i in 0..stations.len() - 1 {
            let (z0, z1) = (stations[i], stations[i + 1]);
            let mut k = 0;
            while T_STEPS[k + 1] <= PLANKED_TO + 1e-9 {
                let (t0, t1) = (T_STEPS[k], T_STEPS[k + 1]);
                let (a, b, c, d) =
                    (hull_point(z0, t0, s), hull_point(z1, t0, s), hull_point(z1, t1, s), hull_point(z0, t1, s));
                let n = unit(cross(sub(b, a), sub(d, a)));
                let outward = if n[0] * s >= 0.0 { n } else { scale(n, -1.0) };
                let (v0, v1) = (t0 * 4.0, t1 * 4.0);
                let (u0, u1) = (z0 / YARD_TILE_M, z1 / YARD_TILE_M);
                two_sided(f, r::HULL, a, b, c, d, [u0, v0], [u1, v0], [u1, v1], [u0, v1], outward);
                k += 1;
            }
            beam(f, r::WOOD, hull_point(z0, 1.0, s), hull_point(z1, 1.0, s), 0.12, 0.16);
        }
    }
    let sb = STEAM_BOX;
    for (i, &z) in st.iter().enumerate() {
        if i % 2 == 1 {
            continue;
        }
        for s in [-1.0, 1.0] {
            let skip = if s < 0.0 {
                z > sb[2] - 0.2 && z < sb[5] + 0.2
            } else {
                SCAFFOLD_POSTS.iter().any(|p| (p - z).abs() < 0.2)
            };
            if skip {
                continue;
            }
            let at = hull_point(z, 0.45, s);
            beam(f, r::WOOD, [at[0] + s * 1.5, -YARD_SINK, z], at, 0.14, 0.14);
        }
    }
    for dx in [-1.15, 1.15] {
        box_(
            f,
            r::TAR,
            HULL_X + dx - 0.18,
            -YARD_SINK,
            Z_STERN - 1.0,
            HULL_X + dx + 0.18,
            0.22,
            Z_BOW + 0.8,
            Hexa::UNDER,
        );
    }
    let sx = HULL_X + HALF + SCAFFOLD_OUT;
    let walk_y = WORKERS[0][2] - 0.05;
    for z in SCAFFOLD_POSTS {
        post(f, sx + 0.35, z, walk_y + 1.0, 0.13, r::WOOD);
    }
    for z in SCAFFOLD_POSTS {
        post(f, sx - 0.35, z, walk_y - 0.06, 0.13, r::WOOD);
    }
    box_(f, r::PLANK, sx - 0.45, walk_y - 0.06, -6.4, sx + 0.45, walk_y, 3.4, Hexa::UNDER);
    box_(f, r::WOOD, sx + 0.3, walk_y + 0.95, -6.2, sx + 0.4, walk_y + 1.05, 3.2, Hexa::UNDER);
    for x in [sx - 0.2, sx + 0.2] {
        beam(f, r::WOOD, [x, 0.0, 4.4], [x, walk_y + 0.6, 3.5], 0.06, 0.06);
    }
    for k in 1..=6 {
        let t = k as f64 / 7.0;
        let (y, z) = (t * (walk_y + 0.6), 4.4 - t * 0.9);
        box_(f, r::WOOD, sx - 0.22, y - 0.025, z - 0.03, sx + 0.22, y + 0.025, z + 0.03, Hexa::default());
    }
}

fn office(f: &mut Faces) {
    let w = 0.16;
    let d = Hexa::default();
    box_(f, r::PLANK, O_X0, -YARD_SINK, O_Z0, O_X1, O_WALL_H, O_Z0 + w, d);
    box_(f, r::PLANK, O_X0, -YARD_SINK, O_Z1 - w, O_X1, O_WALL_H, O_Z1, d);
    box_(f, r::PLANK, O_X1 - w, -YARD_SINK, O_Z0, O_X1, O_WALL_H, O_Z1, d);
    box_(f, r::PLANK, O_X0, -YARD_SINK, O_Z0, O_X0 + w, O_WALL_H, O_Z1, d);
    let zm = (O_Z0 + O_Z1) / 2.0;
    let (o, t) = (0.35, 0.12);
    let slope = (O_RIDGE - O_WALL_H) / (zm - O_Z0);
    for (a, b) in [(O_X0, O_X0 + w), (O_X1 - w, O_X1)] {
        let c = [
            [a, O_WALL_H, O_Z0],
            [b, O_WALL_H, O_Z0],
            [b, O_WALL_H, O_Z1],
            [a, O_WALL_H, O_Z1],
            [a, O_RIDGE - t, zm - 0.01],
            [b, O_RIDGE - t, zm - 0.01],
            [b, O_RIDGE - t, zm + 0.01],
            [a, O_RIDGE - t, zm + 0.01],
        ];
        hexa(f, r::PLANK, &c, d);
    }
    for s in [-1.0, 1.0] {
        let zr = zm;
        let ze = if s < 0.0 { O_Z0 - o } else { O_Z1 + o };
        let ye = O_WALL_H - o * slope;
        let roof_uv =
            |p: V3, n: V3| if n[1] > 0.3 { [p[0] / YARD_TILE_M, (p[2] - zr).abs() / YARD_TILE_M] } else { uv_of(p, n) };
        let xl = O_X0 - o - 1.2;
        let c = [
            [xl, O_RIDGE - t, zr],
            [O_X1 + o, O_RIDGE - t, zr],
            [O_X1 + o, ye - t, ze],
            [xl, ye - t, ze],
            [xl, O_RIDGE, zr],
            [O_X1 + o, O_RIDGE, zr],
            [O_X1 + o, ye, ze],
            [xl, ye, ze],
        ];
        hexa(f, r::PLANK, &c, Hexa { top: Some(r::SHINGLE), under: true, uv: Some(&roof_uv) });
    }
    for z in [O_Z0 + 0.4, O_Z1 - 0.4] {
        post(f, PORCH_X, z, O_WALL_H - 0.05, 0.16, r::WOOD);
    }
    box_(f, r::WOOD, PORCH_X - 0.1, O_WALL_H - 0.2, O_Z0 + 0.2, PORCH_X + 0.1, O_WALL_H, O_Z1 - 0.2, Hexa::UNDER);
    let (door, win) = ([3.9, 4.95], [2.3, 3.3]);
    let x = O_X0 - 0.02;
    let uv = ([0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]);
    let west = [-1.0, 0.0, 0.0];
    f.quad(
        r::DOOR,
        [x, 0.0, door[1]],
        [x, 0.0, door[0]],
        [x, 2.1, door[0]],
        [x, 2.1, door[1]],
        uv.0,
        uv.1,
        uv.2,
        uv.3,
        west,
    );
    f.quad(
        r::WINDOW,
        [x, 1.1, win[1]],
        [x, 1.1, win[0]],
        [x, 2.0, win[0]],
        [x, 2.0, win[1]],
        uv.0,
        uv.1,
        uv.2,
        uv.3,
        west,
    );
    for z in [win[0] - 0.28, win[1] + 0.02] {
        box_(f, r::TAR, O_X0 - 0.06, 1.05, z, O_X0 - 0.02, 2.05, z + 0.26, d);
    }
    let zf = O_Z1 + 0.02;
    for (x0, x1) in [(4.6, 5.6), (8.2, 9.2)] {
        let (a, b, c, e) = ([1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]);
        f.quad(r::WINDOW, [x0, 1.1, zf], [x1, 1.1, zf], [x1, 2.0, zf], [x0, 2.0, zf], a, b, c, e, [0.0, 0.0, 1.0]);
    }
    let [lx, _, lz] = LANTERN;
    box_(f, r::IRON, lx, 2.2, lz - 0.03, O_X0, 2.26, lz + 0.03, d);
    box_(f, r::IRON, lx - 0.12, 2.03, lz - 0.13, lx + 0.12, 2.08, lz + 0.13, Hexa::UNDER);
    box_(f, r::IRON, lx - 0.12, 1.72, lz - 0.13, lx + 0.12, 1.77, lz + 0.13, Hexa::UNDER);
    box_(f, r::GLASS, lx - 0.08, 1.77, lz - 0.09, lx + 0.08, 2.03, lz + 0.09, d);
    for [dx, dz] in [[-0.11, -0.12], [0.09, -0.12], [-0.11, 0.1], [0.09, 0.1]] {
        box_(f, r::IRON, lx + dx - 0.012, 1.77, lz + dz - 0.012, lx + dx + 0.012, 2.03, lz + dz + 0.012, d);
    }
    post(f, 2.0, 6.6, 2.4, 0.14, r::WOOD);
    box_(f, r::WOOD, 1.95, 2.25, 6.6, 2.45, 2.33, 6.7, d);
    drum(f, r::BRASS, 2.32, 6.65, 8, 0.2, 0.12, 1.85, 2.25, r::BRASS);
    box_(f, r::PLANK, O_X0 - 0.85, 0.42, 5.7, O_X0 - 0.45, 0.5, 6.9, Hexa::UNDER);
    for z in [5.8, 6.8] {
        box_(f, r::WOOD, O_X0 - 0.8, 0.0, z - 0.04, O_X0 - 0.5, 0.42, z + 0.04, d);
    }
    drum(f, r::PLANK, 9.6, O_Z0 - 0.55, 10, 0.34, 0.34, 0.0, 0.9, r::WOOD);
    drum(f, r::TAR, 8.8, O_Z0 - 0.6, 10, 0.34, 0.34, 0.0, 0.9, r::TAR);
}

/// The crew hall's CREW board's box (a press on it reads it).
pub fn crew_sign_box() -> [f64; 6] {
    let x = A_X0 - 0.15;
    let y = A_FRONT_H - 0.25 - SIGN_H / 2.0;
    let z = (A_Z0 + A_Z1) / 2.0;
    [x - 0.15, y - SIGN_H / 2.0 - 0.1, z - SIGN_W / 2.0 - 0.1, x + 0.15, y + SIGN_H / 2.0 + 0.1, z + SIGN_W / 2.0 + 0.1]
}

fn crew_sign(f: &mut Faces) {
    f.hang(true);
    let x = A_X0 - 0.15;
    let y_mid = A_FRONT_H - 0.25 - SIGN_H / 2.0;
    let z_mid = (A_Z0 + A_Z1) / 2.0;
    let (x0, x1) = (x - SIGN_T / 2.0, x + SIGN_T / 2.0);
    let (y0, y1) = (y_mid - SIGN_H / 2.0, y_mid + SIGN_H / 2.0);
    let (z0, z1) = (z_mid - SIGN_W / 2.0, z_mid + SIGN_W / 2.0);
    let (a, b, c, d) = ([0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]);
    f.quad(r::SIGN_CREW, [x0, y1, z1], [x0, y1, z0], [x0, y0, z0], [x0, y0, z1], a, b, c, d, [-1.0, 0.0, 0.0]);
    f.quad(r::SIGN_CREW, [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [x1, y0, z0], a, b, c, d, [1.0, 0.0, 0.0]);
    let (e, g) = ([0.0, 0.0], [0.1, 1.0]);
    f.quad(r::WOOD, [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], e, g, g, e, [0.0, 1.0, 0.0]);
    f.quad(r::WOOD, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], e, g, g, e, [0.0, -1.0, 0.0]);
    f.quad(r::WOOD, [x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], e, g, g, e, [0.0, 0.0, -1.0]);
    f.quad(r::WOOD, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], e, g, g, e, [0.0, 0.0, 1.0]);
    for rz in [z0 + 0.12, z1 - 0.12] {
        box_(f, r::IRON, x - 0.015, y1, rz - 0.015, x + 0.015, A_FRONT_H, rz + 0.015, Hexa::default());
    }
    f.hang(false);
}

fn crew_hall(f: &mut Faces) {
    let w = 0.15;
    let d = Hexa::default();
    let slope = |x: f64| A_FRONT_H + ((A_BACK_H - A_FRONT_H) * (x - A_X0)) / (A_X1 - A_X0);
    box_(f, r::PLANK, A_X1 - w, -YARD_SINK, A_Z0, A_X1, A_BACK_H, A_Z1, d);
    let c = [
        [A_X0, -YARD_SINK, A_Z0],
        [A_X1 - w, -YARD_SINK, A_Z0],
        [A_X1 - w, -YARD_SINK, A_Z0 + w],
        [A_X0, -YARD_SINK, A_Z0 + w],
        [A_X0, slope(A_X0), A_Z0],
        [A_X1 - w, slope(A_X1 - w), A_Z0],
        [A_X1 - w, slope(A_X1 - w), A_Z0 + w],
        [A_X0, slope(A_X0), A_Z0 + w],
    ];
    hexa(f, r::PLANK, &c, d);
    for z in [A_Z0 + 0.1, (A_Z0 + A_Z1) / 2.0 - 1.3, A_Z1 - 0.1] {
        post(f, A_X0 + 0.1, z, slope(A_X0 + 0.1), 0.18, r::WOOD);
    }
    box_(f, r::WOOD, A_X0, A_FRONT_H - 0.22, A_Z0 + w, A_X0 + 0.2, A_FRONT_H, A_Z1, Hexa::UNDER);
    let (o, t) = (0.35, 0.12);
    let (xb, xf) = (A_X1 + 0.25, A_X0 - o);
    let (yb, yf) = (slope(xb) + 0.12, slope(xf) + 0.12);
    let roof_uv = |p: V3, n: V3| if n[1] > 0.7 { [p[2] / YARD_TILE_M, (xb - p[0]) / YARD_TILE_M] } else { uv_of(p, n) };
    let c = [
        [xb, yb - t, A_Z0 - 0.3],
        [xf, yf - t, A_Z0 - 0.3],
        [xf, yf - t, A_Z1 + 0.3],
        [xb, yb - t, A_Z1 + 0.3],
        [xb, yb, A_Z0 - 0.3],
        [xf, yf, A_Z0 - 0.3],
        [xf, yf, A_Z1 + 0.3],
        [xb, yb, A_Z1 + 0.3],
    ];
    hexa(f, r::PLANK, &c, Hexa { top: Some(r::SHINGLE), under: true, uv: Some(&roof_uv) });
    let (tx0, tx1, tz0, tz1) = (7.25, 8.15, -6.3, -0.9);
    box_(f, r::PLANK, tx0, 0.74, tz0, tx1, 0.82, tz1, Hexa::top_under(r::WOOD));
    for [x, z] in [[tx0 + 0.1, tz0 + 0.1], [tx1 - 0.1, tz0 + 0.1], [tx0 + 0.1, tz1 - 0.1], [tx1 - 0.1, tz1 - 0.1]] {
        box_(f, r::WOOD, x - 0.05, 0.0, z - 0.05, x + 0.05, 0.74, z + 0.05, d);
    }
    for bx in [tx0 - 0.55, tx1 + 0.35] {
        box_(f, r::PLANK, bx, 0.42, tz0 + 0.2, bx + 0.32, 0.48, tz1 - 0.2, Hexa::UNDER);
        for z in [tz0 + 0.4, tz1 - 0.4] {
            box_(f, r::WOOD, bx + 0.12, 0.0, z - 0.04, bx + 0.2, 0.42, z + 0.04, d);
        }
    }
    box_(f, r::CANVAS, tx0 + 0.2, 0.82, -4.1, tx0 + 0.65, 0.86, -3.5, d);
    box_(f, r::IRON, tx1 - 0.3, 0.82, -2.0, tx1 - 0.1, 1.08, -1.8, Hexa::top(r::IRON));
    box_(f, r::GLASS, tx1 - 0.27, 0.86, -1.97, tx1 - 0.13, 1.04, -1.83, d);
    let nx = A_X1 - w - 0.04;
    box_(f, r::WOOD, nx - 0.04, 1.15, -6.1, nx, 2.75, -1.2, d);
    let x = nx - 0.05;
    let (a, b, c, e) = ([1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]);
    f.quad(
        r::NOTICES,
        [x, 1.25, -1.3],
        [x, 1.25, -6.0],
        [x, 2.65, -6.0],
        [x, 2.65, -1.3],
        a,
        b,
        c,
        e,
        [-1.0, 0.0, 0.0],
    );
    crew_sign(f);
    box_(f, r::TAR, 4.0, 0.0, -2.6, 4.9, 0.55, -2.0, Hexa::top(r::WOOD));
    drum(f, r::ROPE, 4.3, -5.6, 10, 0.42, 0.42, 0.0, 0.22, r::ROPE);
    drum(f, r::PLANK, 6.2, -6.9, 10, 0.3, 0.3, 0.0, 0.75, r::WOOD);
}

fn timber_yard(f: &mut Faces) {
    let x0 = FENCE_X0;
    let d = Hexa::default();
    for z in [-4.4, 1.0] {
        box_(f, r::TAR, x0 + 0.3, 0.0, z - 0.15, x0 + 2.3, 0.18, z + 0.15, d);
    }
    let logs = [
        [x0 + 0.65, 0.42],
        [x0 + 1.2, 0.42],
        [x0 + 1.75, 0.42],
        [x0 + 0.92, 0.88],
        [x0 + 1.48, 0.88],
        [x0 + 1.2, 1.34],
    ];
    for [x, y] in logs {
        log_z(f, r::WOOD, x, y, -5.2, 1.6, 0.26, 8, r::PLANK);
    }
    for k in 0..5 {
        let (y, dz) = (k as f64 * 0.12, (k % 2) as f64 * 0.05);
        box_(f, r::PLANK, x0 + 0.4, y, 2.6 + dz, x0 + 2.0, y + 0.07, 6.2 + dz, Hexa::top(r::PLANK));
    }
    let (s, b) = (STEAM_BOX, FIREBOX);
    for z in [-0.8, 1.6] {
        box_(f, r::WOOD, s[0] + 0.05, 0.0, z - 0.05, s[0] + 0.15, s[1], z + 0.05, d);
        box_(f, r::WOOD, s[3] - 0.15, 0.0, z - 0.05, s[3] - 0.05, s[1], z + 0.05, d);
    }
    box6(f, r::PLANK, s, Hexa::top_under(r::PLANK));
    box6(f, r::STONE, b, Hexa::top(r::STONE));
    drum(f, r::IRON, (b[0] + b[3]) / 2.0, (b[2] + b[5]) / 2.0, 8, 0.14, 0.12, b[4], 2.7, r::IRON);
    for [x, z] in [[x0 + 0.6, -6.4], [x0 + 1.3, -6.6], [x0 + 0.85, -5.8]] {
        drum(f, r::TAR, x, z, 10, 0.34, 0.34, 0.0, 0.92, r::TAR);
    }
    box_(f, r::STONE, x0 + 2.5, 0.0, -6.9, x0 + 3.4, 0.35, -6.0, Hexa::top(r::STONE));
    drum(f, r::IRON, x0 + 2.95, -6.45, 10, 0.32, 0.38, 0.35, 0.85, r::TAR);
    drum(f, r::ROPE, x0 + 4.2, -7.0, 10, 0.5, 0.5, 0.0, 0.24, r::ROPE);
    drum(f, r::ROPE, x0 + 4.2, -7.0, 10, 0.36, 0.36, 0.24, 0.42, r::ROPE);
    let (ax, az) = (x0 + 0.25, 4.0);
    beam(f, r::IRON, [ax + 0.2, 0.15, az], [ax, 2.2, az], 0.12, 0.12);
    beam(f, r::IRON, [ax - 0.05, 1.95, az - 0.75], [ax - 0.05, 1.95, az + 0.75], 0.1, 0.1);
    for s in [-1.0, 1.0] {
        beam(f, r::IRON, [ax + 0.2, 0.15, az], [ax + 0.25, 0.75, az + s * 0.75], 0.11, 0.11);
    }
}

fn sheerlegs(f: &mut Faces) {
    let top = [HULL_X - 2.9, 7.4, -7.75];
    beam(f, r::WOOD, [HULL_X - 4.4, -YARD_SINK, -6.4], top, 0.22, 0.22);
    beam(f, r::WOOD, [HULL_X - 1.4, -YARD_SINK, -6.4], top, 0.22, 0.22);
    beam(f, r::ROPE, top, [HULL_X - 3.4, -YARD_SINK, 0.4], 0.04, 0.04);
    post(f, HULL_X - 3.4, 0.4, 0.5, 0.14, r::WOOD);
    let d = Hexa::default();
    box_(f, r::WOOD, top[0] - 0.14, top[1] - 0.5, top[2] - 0.12, top[0] + 0.14, top[1] - 0.2, top[2] + 0.12, d);
    beam(f, r::ROPE, [top[0], top[1] - 0.5, top[2]], [top[0], 3.1, top[2]], 0.035, 0.035);
    box_(f, r::WOOD, top[0] - 0.12, 2.75, top[2] - 0.1, top[0] + 0.12, 3.1, top[2] + 0.1, d);
    beam(f, r::IRON, [top[0], 2.75, top[2]], [top[0], 2.45, top[2] + 0.12], 0.05, 0.05);
    let [cx, cz, bar, by] = CAPSTAN;
    drum(f, r::WOOD, cx, cz, 10, 0.42, 0.34, 0.0, 0.95, r::WOOD);
    for k in 0..4 {
        let a = (k as f64 / 4.0) * PI;
        beam(
            f,
            r::WOOD,
            [cx - cos(a) * bar, by, cz - sin(a) * bar],
            [cx + cos(a) * bar, by, cz + sin(a) * bar],
            0.07,
            0.07,
        );
    }
}

/// The shipyard in its own frame, under PORT_ARCHIVE.
pub fn build_shipyard_model() -> Built {
    let mut f = Faces::new();
    let f = &mut f;
    floor(f, r::SAWDUST, FENCE_X0 + 0.05, FENCE_Z0 + 0.05, FENCE_X1 - 0.05, FENCE_Z1 - 0.05);
    let fence = Fence { step: 2.4, ..Fence::new(FENCE_H, &FENCE_RAILS) };
    fence_run(f, FENCE_X0, FENCE_Z0 + 0.9, FENCE_X0, FENCE_Z1, &fence);
    fence_run(f, FENCE_X1, FENCE_Z0 + 0.9, FENCE_X1, FENCE_Z1, &fence);
    let open = Fence { ends: false, ..fence.clone() };
    fence_run(f, FENCE_X0, FENCE_Z1, GATE_X0, FENCE_Z1, &open);
    fence_run(f, GATE_X1, FENCE_Z1, FENCE_X1, FENCE_Z1, &open);
    for x in [GATE_X0, GATE_X1] {
        post(f, x, FENCE_Z1, GATE_POST_H, 0.26, r::WOOD);
    }
    box_(
        f,
        r::WOOD,
        GATE_X0 - 0.4,
        GATE_BEAM_Y,
        FENCE_Z1 - 0.13,
        GATE_X1 + 0.4,
        GATE_BEAM_Y + 0.24,
        FENCE_Z1 + 0.13,
        Hexa::UNDER,
    );
    signboard(f, r::SIGN_SHIPS, (GATE_X0 + GATE_X1) / 2.0, GATE_BEAM_Y - 0.2 - SIGN_H / 2.0, FENCE_Z1, GATE_BEAM_Y);
    box_(f, r::STONE, FENCE_X0, -YARD_SINK, FENCE_Z0 - 0.15, SEA_GAP0, SEA_H, FENCE_Z0 + 0.35, Hexa::top(r::TAR));
    box_(f, r::STONE, SEA_GAP1, -YARD_SINK, FENCE_Z0 - 0.15, FENCE_X1, SEA_H, FENCE_Z0 + 0.35, Hexa::top(r::TAR));
    hull_on_stocks(f);
    office(f);
    crew_hall(f);
    timber_yard(f);
    sheerlegs(f);
    assemble(f, PORT_ARCHIVE)
}

/// Where the SHIPS board hangs, grown a little (a press on it reads it).
pub fn ships_sign_box() -> [f64; 6] {
    let (z, x) = (FENCE_Z1, (GATE_X0 + GATE_X1) / 2.0);
    let y = GATE_BEAM_Y - 0.2 - SIGN_H / 2.0;
    [x - SIGN_W / 2.0 - 0.1, y - SIGN_H / 2.0 - 0.1, z - 0.15, x + SIGN_W / 2.0 + 0.1, y + SIGN_H / 2.0 + 0.1, z + 0.15]
}
/// The hull on the stocks' box (a press on her opens the ships for sale).
pub fn hull_box() -> [f64; 6] {
    [HULL_X - HALF - 0.2, KEEL, Z_STERN - 0.6, HULL_X + HALF + 0.2, hull_sheer(Z_BOW) + 0.6, Z_BOW + 1.0]
}
/// The crew hall's notice board's box.
pub fn notices_box() -> [f64; 6] {
    let x = A_X1 - 0.2;
    [x - 0.2, 1.15, -6.1, x + 0.1, 2.75, -1.2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hull_reads_as_the_js() {
        assert_eq!(hull_stations()[0], -6.35);
        assert!(hull_point(Z_BOW, 1.0, 1.0)[1] > SHEER);
    }
}
