//! The port's lighthouse, a beacon tower (`src/world/lighthouseModel.js`): a walled compound of cobbles, a tapering
//! stone tower on its plinth with string courses, a door and slit windows, a corbelled gallery behind a battlemented
//! parapet, an open stone lantern of round arches under a slate cone, the beacon's brazier in it, and the keeper's
//! cottage. The flames are a mesh of their own (`build_lighthouse_fire`); the gallery's guard is collider alone.

use super::kit::{assemble, box6, box_, drum, floor, hexa, uv_of, Built, Faces, Hexa, YARD_SINK, YARD_TILE_M};
use super::rec as r;
use super::{LIGHTHOUSE_FOOT, PORT_ARCHIVE};
use crate::makers::js::{cos, hypot, sin, PI};
use crate::makers::meshkit::{Uv, V3};

/// The tower's sides (a face square to each axis).
pub const TOWER_SIDES: u32 = 16;

/// lighthouseModel.js LIGHTHOUSE, metres in the lighthouse's frame.
pub mod dims {
    use super::LIGHTHOUSE_FOOT as F;
    pub const WALL_X0: f64 = -F[0] + 0.3;
    pub const WALL_X1: f64 = F[0] - 0.3;
    pub const WALL_Z0: f64 = -F[1] + 0.3;
    pub const WALL_Z1: f64 = F[1] - 0.3;
    pub const WALL_H: f64 = 1.0;
    pub const WALL_T: f64 = 0.4;
    pub const WALL_GATE: f64 = 1.1;

    pub const TX: f64 = 0.0;
    pub const TZ: f64 = -1.7;
    pub const PLINTH_R: f64 = 3.35;
    pub const PLINTH_H: f64 = 1.0;
    pub const R0: f64 = 2.85;
    pub const R1: f64 = 2.1;
    pub const TOP: f64 = 17.6;
    pub const COURSES: [f64; 2] = [6.4, 12.4];
    pub const COURSE_H: f64 = 0.3;
    pub const COURSE_OUT: f64 = 0.1;

    pub const G_R: f64 = 3.3;
    pub const G_T: f64 = 0.3;
    pub const PARAPET_R: f64 = 3.0;
    pub const PARAPET_H: f64 = 1.0;
    pub const MERLON_H: f64 = 0.5;
    pub const CORBELS: u32 = 3;
    pub const CORBEL_H: f64 = 0.28;
    pub const CORBEL_W: f64 = 0.34;
    pub const GUARD_H: f64 = 2.2;

    pub const L_R: f64 = 1.72;
    pub const L_T: f64 = 0.3;
    pub const L_SIDES: u32 = 8;
    pub const SILL_H: f64 = 0.75;
    pub const ARCH_H: f64 = 2.05;
    pub const ARCH_W: f64 = 0.92;
    pub const SPRING: f64 = 1.3;
    pub const CORNICE: f64 = 0.2;
    pub const ROOF_H: f64 = 2.6;
    pub const EAVES: f64 = 0.26;

    pub const PEDESTAL_R: f64 = 0.3;
    pub const PEDESTAL_H: f64 = 0.95;
    pub const B_R0: f64 = 0.22;
    pub const B_R1: f64 = 0.52;
    pub const B_H: f64 = 0.45;
    pub const LIP: f64 = 0.035;
    pub const COALS: f64 = 0.07;
    pub const FLAME_H: f64 = 1.15;
    pub const FLAME_W: f64 = 0.86;

    pub const C_X0: f64 = 2.6;
    pub const C_X1: f64 = 6.0;
    pub const C_Z0: f64 = 0.7;
    pub const C_Z1: f64 = 5.6;
    pub const C_WALL_H: f64 = 2.6;
    pub const C_RIDGE: f64 = 4.0;

    pub const DOOR_W: f64 = 1.1;
    pub const DOOR_H: f64 = 2.15;
}
use dims::*;

/// The tower's radius at height y.
pub fn tower_r(y: f64) -> f64 {
    R0 + ((R1 - R0) * (0f64.max(TOP.min(y) - PLINTH_H))) / (TOP - PLINTH_H)
}
pub const GALLERY_Y: f64 = TOP + 0.0;
pub const LANTERN_H: f64 = SILL_H + ARCH_H + CORNICE + ROOF_H;
pub const STEP_CLEAR: f64 = 0.5;
/// The door's step before the tower, [x0, y0, z0, x1, y1, z1].
pub const STEP_BOX: [f64; 6] = [TX - 0.9, 0.0, TZ + PLINTH_R - 0.05, TX + 0.9, PLINTH_H * 0.5, TZ + PLINTH_R + 0.55];
/// The lamp's middle, the keeper, the door's foot, the gallery's sea side and the hatch.
pub const LAMP: V3 = [TX, GALLERY_Y + SILL_H + ARCH_H * 0.55, TZ];
pub const KEEPER: V3 = [TX - 1.6, 0.0, TZ + R0 + 1.25];
pub const FOOT: V3 = [TX, 0.0, TZ + PLINTH_R + 0.55 + STEP_CLEAR];
pub const GALLERY: V3 = [TX, GALLERY_Y, TZ - (L_R + PARAPET_R) / 2.0];
pub const HATCH: V3 = [TX, GALLERY_Y, TZ + (L_R + PARAPET_R) / 2.0];
pub const ARCH_STEPS: usize = 8;
pub const ARCH_CROWN: f64 = SILL_H + SPRING + ARCH_W / 2.0;
pub const OIL_CASKS: [[f64; 2]; 2] = [[TX + 1.45, TZ + PLINTH_R + 0.3], [TX + 1.55, TZ + PLINTH_R + 0.97]];
pub const WATER_BUTT: [f64; 3] = [C_X0 - 0.4, C_Z0 + 0.75, 0.4];

const UP: V3 = [0.0, 1.0, 0.0];
const DOWN: V3 = [0.0, -1.0, 0.0];

/// A section of a prism about (cx, cz), its corners half a step round, r0 at y0 to r1 at y1; `cap` its top, `under`
/// its foot.
#[allow(clippy::too_many_arguments)]
fn section(
    f: &mut Faces,
    rec: u32,
    cx: f64,
    cz: f64,
    sides: u32,
    r0: f64,
    r1: f64,
    y0: f64,
    y1: f64,
    cap: Option<u32>,
    under: Option<u32>,
) {
    let step = (PI * 2.0) / sides as f64;
    let phase = step / 2.0;
    let p = |r: f64, k: u32, y: f64| [cx + cos(phase + k as f64 * step) * r, y, cz + sin(phase + k as f64 * step) * r];
    let around = ((r0 + r1) * PI) / sides as f64 / YARD_TILE_M;
    for k in 0..sides {
        let mid = phase + (k as f64 + 0.5) * step;
        let out = [cos(mid), 0.0, sin(mid)];
        let u0 = (k as f64 * around) % 8.0;
        let u1 = u0 + around;
        let (vt, vb) = (y1 / YARD_TILE_M, y0 / YARD_TILE_M);
        f.quad(
            rec,
            p(r0, k, y0),
            p(r0, k + 1, y0),
            p(r1, k + 1, y1),
            p(r1, k, y1),
            [u0, vt],
            [u1, vt],
            [u1, vb],
            [u0, vb],
            out,
        );
    }
    if let Some(cap) = cap {
        for k in 0..sides {
            let (m, q, rr) = ([cx, y1, cz], p(r1, k + 1, y1), p(r1, k, y1));
            f.tri(cap, m, q, rr, uv_of(m, UP), uv_of(q, UP), uv_of(rr, UP));
        }
    }
    if let Some(under) = under {
        for k in 0..sides {
            let (m, q, rr) = ([cx, y0, cz], p(r0, k, y0), p(r0, k + 1, y0));
            f.tri(under, m, q, rr, uv_of(m, DOWN), uv_of(q, DOWN), uv_of(rr, DOWN));
        }
    }
}

/// Corner k of a ring of `sides` about the tower's axis at radius r and height y.
fn corner(sides: u32, r: f64, k: u32, y: f64) -> V3 {
    let a = PI / sides as f64 + (k as f64 * PI * 2.0) / sides as f64;
    [TX + cos(a) * r, y, TZ + sin(a) * r]
}

/// A triangle wound to face `out`.
#[allow(clippy::too_many_arguments)]
fn tri_out(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv, out: V3) {
    let e = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let g = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [e[1] * g[2] - e[2] * g[1], e[2] * g[0] - e[0] * g[2], e[0] * g[1] - e[1] * g[0]];
    if n[0] * out[0] + n[1] * out[1] + n[2] * out[2] < 0.0 {
        f.tri(rec, a, c, b, ua, uc, ub);
    } else {
        f.tri(rec, a, b, c, ua, ub, uc);
    }
}

/// A ring of stone about the axis: faces k0..k1 of `sides` from rIn to rOut, y0 to y1, its top and its ends.
#[allow(clippy::too_many_arguments)]
fn ring(
    f: &mut Faces,
    rec: u32,
    sides: u32,
    k0: u32,
    k1: u32,
    r_in: f64,
    r_out: f64,
    y0: f64,
    y1: f64,
    top: bool,
    ends: bool,
) {
    let step = (PI * 2.0) / sides as f64;
    let chord = 2.0 * sin(step / 2.0);
    let (vb, vt) = (-y0 / YARD_TILE_M, -y1 / YARD_TILE_M);
    for k in k0..k1 {
        let mid = (k + 1) as f64 * step;
        let out = [cos(mid), 0.0, sin(mid)];
        for (rr, n) in [(r_out, out), (r_in, [-out[0], 0.0, -out[2]])] {
            let u0 = (k as f64 * chord * rr) / YARD_TILE_M;
            let u1 = u0 + (chord * rr) / YARD_TILE_M;
            f.quad(
                rec,
                corner(sides, rr, k, y0),
                corner(sides, rr, k + 1, y0),
                corner(sides, rr, k + 1, y1),
                corner(sides, rr, k, y1),
                [u0, vb],
                [u1, vb],
                [u1, vt],
                [u0, vt],
                n,
            );
        }
        if top {
            ring_top(f, rec, sides, k, r_in, r_out, y1);
        }
    }
    if ends {
        for (k, s) in [(k0, -1.0), (k1, 1.0)] {
            let ang = step / 2.0 + k as f64 * step;
            let n = [-sin(ang) * s, 0.0, cos(ang) * s];
            let (a, b) = (corner(sides, r_in, k, y0), corner(sides, r_out, k, y0));
            let (c, d) = (corner(sides, r_out, k, y1), corner(sides, r_in, k, y1));
            f.quad(rec, a, b, c, d, uv_of(a, n), uv_of(b, n), uv_of(c, n), uv_of(d, n), n);
        }
    }
}

fn ring_top(f: &mut Faces, rec: u32, sides: u32, k: u32, r_in: f64, r_out: f64, y: f64) {
    let (a, b) = (corner(sides, r_in, k, y), corner(sides, r_in, k + 1, y));
    let (c, d) = (corner(sides, r_out, k + 1, y), corner(sides, r_out, k, y));
    f.quad(rec, a, b, c, d, uv_of(a, UP), uv_of(b, UP), uv_of(c, UP), uv_of(d, UP), UP);
}

/// The tower's flat face square to +z or -z at height y, `out` proud of it.
fn face_z(z_side: f64, y: f64, out: f64) -> f64 {
    TZ + z_side * (tower_r(y) * cos(PI / TOWER_SIDES as f64) + out)
}

/// A flat panel on the tower's face square to +z or -z, leaning with the taper.
#[allow(clippy::too_many_arguments)]
fn on_face(f: &mut Faces, rec: u32, z_side: f64, x0: f64, x1: f64, y0: f64, y1: f64, out: f64) {
    let (za, zb) = (face_z(z_side, y0, out), face_z(z_side, y1, out));
    let uv = ([0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]);
    if z_side > 0.0 {
        f.quad(
            rec,
            [TX + x1, y0, za],
            [TX + x0, y0, za],
            [TX + x0, y1, zb],
            [TX + x1, y1, zb],
            uv.0,
            uv.1,
            uv.2,
            uv.3,
            [0.0, 0.0, 1.0],
        );
    } else {
        f.quad(
            rec,
            [TX + x0, y0, za],
            [TX + x1, y0, za],
            [TX + x1, y1, zb],
            [TX + x0, y1, zb],
            uv.0,
            uv.1,
            uv.2,
            uv.3,
            [0.0, 0.0, -1.0],
        );
    }
}

fn tower(f: &mut Faces) {
    section(f, r::STONE, TX, TZ, TOWER_SIDES, PLINTH_R, PLINTH_R, -YARD_SINK, PLINTH_H, Some(r::STONE), None);
    section(
        f,
        r::STONE,
        TX,
        TZ,
        TOWER_SIDES,
        tower_r(PLINTH_H),
        tower_r(TOP),
        PLINTH_H,
        TOP - G_T,
        Some(r::STONE),
        None,
    );
    for y in COURSES {
        string_course(f, y);
    }
    on_face(f, r::DOOR, 1.0, -DOOR_W / 2.0, DOOR_W / 2.0, PLINTH_H, PLINTH_H + DOOR_H, 0.04);
    let lz = face_z(1.0, PLINTH_H + DOOR_H, 0.0);
    let (x0, x1) = (TX - DOOR_W / 2.0 - 0.2, TX + DOOR_W / 2.0 + 0.2);
    box_(f, r::STONE, x0, PLINTH_H + DOOR_H, lz - 0.1, x1, PLINTH_H + DOOR_H + 0.25, lz + 0.25, Hexa::default());
    box6(f, r::STONE, STEP_BOX, Hexa::top(r::STONE));
    for wy in [4.2, 9.4, 14.8] {
        on_face(f, r::WINDOW, 1.0, -0.22, 0.22, wy, wy + 1.0, 0.03);
    }
    for wy in [3.4, 8.6, 15.2] {
        on_face(f, r::WINDOW, -1.0, -0.22, 0.22, wy, wy + 1.0, 0.03);
    }
}

fn string_course(f: &mut Faces, y: f64) {
    let (y1, o) = (y + COURSE_H, COURSE_OUT);
    section(f, r::STONE, TX, TZ, TOWER_SIDES, tower_r(y) + o, tower_r(y1) + o, y, y1, None, None);
    for k in 0..TOWER_SIDES {
        ring_top(f, r::STONE, TOWER_SIDES, k, tower_r(y1) - 0.05, tower_r(y1) + o, y1);
        let (a, b) = (corner(TOWER_SIDES, tower_r(y) - 0.05, k, y), corner(TOWER_SIDES, tower_r(y) - 0.05, k + 1, y));
        let (c, d) = (corner(TOWER_SIDES, tower_r(y) + o, k + 1, y), corner(TOWER_SIDES, tower_r(y) + o, k, y));
        f.quad(r::STONE, a, b, c, d, uv_of(a, DOWN), uv_of(b, DOWN), uv_of(c, DOWN), uv_of(d, DOWN), DOWN);
    }
}

fn gallery(f: &mut Faces) {
    let (y0, y1) = (TOP - G_T, GALLERY_Y);
    section(f, r::STONE, TX, TZ, TOWER_SIDES, G_R, G_R, y0, y1, Some(r::STONE), Some(r::STONE));
    let step = (PI * 2.0) / TOWER_SIDES as f64;
    let apo = cos(step / 2.0);
    let w = CORBEL_W / 2.0;
    for k in 0..TOWER_SIDES {
        let a = (k + 1) as f64 * step;
        let (c, s) = (cos(a), sin(a));
        let p = |rr: f64, t: f64, y: f64| [TX + c * rr - s * t, y, TZ + s * rr + c * t];
        let wall = tower_r(y0) * apo;
        let reach = G_R * apo - 0.06 - wall;
        for j in 0..CORBELS {
            let yt = y0 - j as f64 * CORBEL_H;
            let yb = yt - CORBEL_H;
            let r0 = tower_r(yb) * apo - 0.12;
            let r1 = wall + (reach * (CORBELS - j) as f64) / CORBELS as f64;
            let corners = [
                p(r0, -w, yb),
                p(r1, -w, yb),
                p(r1, w, yb),
                p(r0, w, yb),
                p(r0, -w, yt),
                p(r1, -w, yt),
                p(r1, w, yt),
                p(r0, w, yt),
            ];
            hexa(f, r::STONE, &corners, Hexa::UNDER);
        }
    }
    let yp = y1 + PARAPET_H;
    ring(f, r::STONE, TOWER_SIDES, 0, TOWER_SIDES, PARAPET_R, G_R, y1, yp, false, false);
    for k in 0..TOWER_SIDES {
        if k % 2 == 0 {
            ring(f, r::STONE, TOWER_SIDES, k, k + 1, PARAPET_R, G_R, yp, yp + MERLON_H, true, true);
        } else {
            ring_top(f, r::STONE, TOWER_SIDES, k, PARAPET_R, G_R, yp);
        }
    }
    let [hx, _, hz] = HATCH;
    box_(f, r::WOOD, hx - 0.45, y1, hz - 0.4, hx + 0.45, y1 + 0.06, hz + 0.4, Hexa::default());
    let y = y1 + 0.07;
    f.quad(
        r::DOOR,
        [hx - 0.38, y, hz + 0.33],
        [hx + 0.38, y, hz + 0.33],
        [hx + 0.38, y, hz - 0.33],
        [hx - 0.38, y, hz - 0.33],
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        UP,
    );
    box_(f, r::IRON, hx - 0.04, y1 + 0.07, hz + 0.05, hx + 0.04, y1 + 0.125, hz + 0.22, Hexa::default());
}

/// The lantern's arches: [s across the face, y over the gallery's floor, the angle] each, left to right.
fn arch_curve() -> Vec<[f64; 3]> {
    (0..=ARCH_STEPS)
        .map(|i| {
            let a = PI - (i as f64 * PI) / ARCH_STEPS as f64;
            [(ARCH_W / 2.0) * cos(a), SILL_H + SPRING + (ARCH_W / 2.0) * sin(a), a]
        })
        .collect()
}

fn lantern(f: &mut Faces) {
    let n = L_SIDES;
    let step = (PI * 2.0) / n as f64;
    let half = step / 2.0;
    let ao = L_R * cos(half);
    let ai = ao - L_T;
    let ho = L_R * sin(half);
    let hi = ai * libm::tan(half);
    let y0 = GALLERY_Y;
    let ys = y0 + SILL_H;
    let yk = ys + SPRING;
    let yt = ys + ARCH_H;
    let w2 = ARCH_W / 2.0;
    let arch: Vec<[f64; 3]> = arch_curve().into_iter().map(|[s, y, a]| [s, y0 + y, a]).collect();
    let tm = YARD_TILE_M;
    let v = |y: f64| -y / tm;
    for k in 0..n {
        let phi = (k + 1) as f64 * step;
        let (nx, nz) = (cos(phi), sin(phi));
        let (tx, tz) = (-nz, nx);
        let p = |s: f64, d: f64, y: f64| [TX + nx * d + tx * s, y, TZ + nz * d + tz * s];
        let u = |s: f64| (s + k as f64 * 2.0 * ho) / tm;
        for (d, h, nn) in [(ao, ho, [nx, 0.0, nz]), (ai, hi, [-nx, 0.0, -nz])] {
            f.quad(
                r::STONE,
                p(-h, d, y0),
                p(-w2, d, y0),
                p(-w2, d, yt),
                p(-h, d, yt),
                [u(-h), v(y0)],
                [u(-w2), v(y0)],
                [u(-w2), v(yt)],
                [u(-h), v(yt)],
                nn,
            );
            f.quad(
                r::STONE,
                p(w2, d, y0),
                p(h, d, y0),
                p(h, d, yt),
                p(w2, d, yt),
                [u(w2), v(y0)],
                [u(h), v(y0)],
                [u(h), v(yt)],
                [u(w2), v(yt)],
                nn,
            );
            f.quad(
                r::STONE,
                p(-w2, d, y0),
                p(w2, d, y0),
                p(w2, d, ys),
                p(-w2, d, ys),
                [u(-w2), v(y0)],
                [u(w2), v(y0)],
                [u(w2), v(ys)],
                [u(-w2), v(ys)],
                nn,
            );
            for i in 0..ARCH_STEPS {
                let ([sa, ya, _], [sb, yb, _]) = (arch[i], arch[i + 1]);
                f.quad(
                    r::STONE,
                    p(sa, d, ya),
                    p(sb, d, yb),
                    p(sb, d, yt),
                    p(sa, d, yt),
                    [u(sa), v(ya)],
                    [u(sb), v(yb)],
                    [u(sb), v(yt)],
                    [u(sa), v(yt)],
                    nn,
                );
            }
        }
        let dd = |d: f64| d / tm;
        f.quad(
            r::STONE,
            p(-w2, ao, ys),
            p(-w2, ai, ys),
            p(-w2, ai, yk),
            p(-w2, ao, yk),
            [dd(ao), v(ys)],
            [dd(ai), v(ys)],
            [dd(ai), v(yk)],
            [dd(ao), v(yk)],
            [tx, 0.0, tz],
        );
        f.quad(
            r::STONE,
            p(w2, ao, ys),
            p(w2, ai, ys),
            p(w2, ai, yk),
            p(w2, ao, yk),
            [dd(ao), v(ys)],
            [dd(ai), v(ys)],
            [dd(ai), v(yk)],
            [dd(ao), v(yk)],
            [-tx, 0.0, -tz],
        );
        f.quad(
            r::STONE,
            p(-w2, ai, ys),
            p(w2, ai, ys),
            p(w2, ao, ys),
            p(-w2, ao, ys),
            [u(-w2), dd(ai)],
            [u(w2), dd(ai)],
            [u(w2), dd(ao)],
            [u(-w2), dd(ao)],
            UP,
        );
        for i in 0..ARCH_STEPS {
            let ([sa, ya, aa], [sb, yb, ab]) = (arch[i], arch[i + 1]);
            let am = (aa + ab) / 2.0;
            let (cm, sm) = (cos(am), sin(am));
            let ua = (i as f64 * PI * w2) / ARCH_STEPS as f64 / tm;
            let ub = ((i + 1) as f64 * PI * w2) / ARCH_STEPS as f64 / tm;
            f.quad(
                r::STONE,
                p(sa, ao, ya),
                p(sb, ao, yb),
                p(sb, ai, yb),
                p(sa, ai, ya),
                [ua, dd(ao)],
                [ub, dd(ao)],
                [ub, dd(ai)],
                [ua, dd(ai)],
                [-cm * tx, -sm, -cm * tz],
            );
        }
    }
    section(f, r::STONE, TX, TZ, n, L_R + 0.1, L_R + 0.1, yt, yt + CORNICE, None, Some(r::STONE));
    roof(f, yt + CORNICE);
}

fn roof(f: &mut Faces, ye: f64) {
    let n = L_SIDES;
    let (re, rc) = (L_R + EAVES, L_R + 0.1);
    let top = [TX, ye + ROOF_H, TZ];
    let half = PI / n as f64;
    let side = (2.0 * re * sin(half)) / YARD_TILE_M;
    let slant = hypot(&[ROOF_H, re * cos(half)]) / YARD_TILE_M;
    for k in 0..n {
        let mid = (k + 1) as f64 * 2.0 * half;
        let (a, b) = (corner(n, re, k, ye), corner(n, re, k + 1, ye));
        let out = [cos(mid) * ROOF_H, re * cos(half), sin(mid) * ROOF_H];
        tri_out(f, r::SLATE, a, b, top, [0.0, 0.0], [side, 0.0], [side / 2.0, -slant], out);
        let (c, d) = (corner(n, rc, k, ye), corner(n, rc, k + 1, ye));
        f.quad(r::STONE, c, d, b, a, uv_of(c, DOWN), uv_of(d, DOWN), uv_of(b, DOWN), uv_of(a, DOWN), DOWN);
    }
    let yp = top[1];
    drum(f, r::IRON, TX, TZ, 6, 0.035, 0.03, yp - 0.15, yp + 0.95, r::IRON);
    drum(f, r::IRON, TX, TZ, 8, 0.075, 0.075, yp + 0.4, yp + 0.5, r::IRON);
    box_(f, r::IRON, TX + 0.04, yp + 0.62, TZ - 0.012, TX + 0.46, yp + 0.86, TZ + 0.012, Hexa::UNDER);
}

fn brazier(f: &mut Faces) {
    let y0 = GALLERY_Y;
    let yb = y0 + PEDESTAL_H;
    let yr = yb + B_H;
    let yc = yr - COALS;
    let n = 8u32;
    let step = (PI * 2.0) / n as f64;
    drum(f, r::STONE, TX, TZ, n, PEDESTAL_R + 0.06, PEDESTAL_R, y0, yb, r::STONE);
    let r_at = |y: f64| B_R0 + ((B_R1 - B_R0) * (y - yb)) / B_H;
    let p = |rr: f64, k: u32, y: f64| [TX + cos(k as f64 * step) * rr, y, TZ + sin(k as f64 * step) * rr];
    for k in 0..n {
        let m = (k as f64 + 0.5) * step;
        let out = [cos(m), 0.0, sin(m)];
        let inn = [-out[0], 0.0, -out[2]];
        let u = (2.0 * PI * B_R1) / n as f64 / YARD_TILE_M;
        let hv = B_H / YARD_TILE_M;
        f.quad(
            r::IRON,
            p(B_R0, k, yb),
            p(B_R0, k + 1, yb),
            p(B_R1, k + 1, yr),
            p(B_R1, k, yr),
            [0.0, hv],
            [u, hv],
            [u, 0.0],
            [0.0, 0.0],
            out,
        );
        let (ri, ro) = (r_at(yc) - LIP, B_R1 - LIP);
        let cv = COALS / YARD_TILE_M;
        f.quad(
            r::IRON,
            p(ri, k, yc),
            p(ri, k + 1, yc),
            p(ro, k + 1, yr),
            p(ro, k, yr),
            [0.0, cv],
            [u, cv],
            [u, 0.0],
            [0.0, 0.0],
            inn,
        );
        let (a, b, c, d) = (p(ro, k, yr), p(ro, k + 1, yr), p(B_R1, k + 1, yr), p(B_R1, k, yr));
        f.quad(r::IRON, a, b, c, d, uv_of(a, UP), uv_of(b, UP), uv_of(c, UP), uv_of(d, UP), UP);
        let (k0, k1) = (k as f64 * step, (k + 1) as f64 * step);
        f.tri(
            r::EMBERS,
            [TX, yc, TZ],
            p(ri, k + 1, yc),
            p(ri, k, yc),
            [0.5, 0.5],
            [0.5 + cos(k1) * 0.5, 0.5 + sin(k1) * 0.5],
            [0.5 + cos(k0) * 0.5, 0.5 + sin(k0) * 0.5],
        );
    }
}

fn beacon_fire(f: &mut Faces) {
    let yc = GALLERY_Y + PEDESTAL_H + B_H - COALS;
    let w = FLAME_W / 2.0;
    for i in 0..3 {
        let a = PI / 12.0 + (i as f64 * PI) / 3.0;
        let (c, s) = (cos(a), sin(a));
        let n = [-s, 0.0, c];
        let p = |u: f64, y: f64| [TX + c * u, y, TZ + s * u];
        let q = [p(-w, yc), p(w, yc), p(w, yc + FLAME_H), p(-w, yc + FLAME_H)];
        let uv = ([0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]);
        f.quad(r::FLAME, q[0], q[1], q[2], q[3], uv.0, uv.1, uv.2, uv.3, n);
        f.quad(r::FLAME, q[1], q[0], q[3], q[2], uv.0, uv.1, uv.2, uv.3, [-n[0], 0.0, -n[2]]);
    }
}

fn cottage(f: &mut Faces) {
    let w = 0.3;
    let d = Hexa::default();
    box_(f, r::WHITEWASH, C_X0, -YARD_SINK, C_Z0, C_X1, C_WALL_H, C_Z0 + w, d);
    box_(f, r::WHITEWASH, C_X0, -YARD_SINK, C_Z1 - w, C_X1, C_WALL_H, C_Z1, d);
    box_(f, r::WHITEWASH, C_X0, -YARD_SINK, C_Z0, C_X0 + w, C_WALL_H, C_Z1, d);
    box_(f, r::WHITEWASH, C_X1 - w, -YARD_SINK, C_Z0, C_X1, C_WALL_H, C_Z1, d);
    let xm = (C_X0 + C_X1) / 2.0;
    let t = 0.14;
    for (a, b) in [(C_Z0, C_Z0 + w), (C_Z1 - w, C_Z1)] {
        let c = [
            [C_X0, C_WALL_H, a],
            [C_X1, C_WALL_H, a],
            [C_X1, C_WALL_H, b],
            [C_X0, C_WALL_H, b],
            [xm - 0.01, C_RIDGE - t, a],
            [xm + 0.01, C_RIDGE - t, a],
            [xm + 0.01, C_RIDGE - t, b],
            [xm - 0.01, C_RIDGE - t, b],
        ];
        hexa(f, r::WHITEWASH, &c, d);
    }
    let o = 0.3;
    let slope = (C_RIDGE - C_WALL_H) / (xm - C_X0);
    let roof_uv =
        |p: V3, n: V3| if n[1] > 0.3 { [p[2] / YARD_TILE_M, (p[0] - xm).abs() / YARD_TILE_M] } else { uv_of(p, n) };
    for s in [-1.0, 1.0] {
        let xe = if s < 0.0 { C_X0 - o } else { C_X1 + o };
        let ye = C_WALL_H - o * slope;
        let c = [
            [xm, C_RIDGE - t, C_Z0 - o],
            [xm, C_RIDGE - t, C_Z1 + o],
            [xe, ye - t, C_Z1 + o],
            [xe, ye - t, C_Z0 - o],
            [xm, C_RIDGE, C_Z0 - o],
            [xm, C_RIDGE, C_Z1 + o],
            [xe, ye, C_Z1 + o],
            [xe, ye, C_Z0 - o],
        ];
        hexa(f, r::STONE, &c, Hexa { top: Some(r::SLATE), under: true, uv: Some(&roof_uv) });
    }
    box_(f, r::STONE, xm - 0.4, C_WALL_H, C_Z0 + 0.05, xm + 0.4, C_RIDGE + 0.9, C_Z0 + 0.7, Hexa::top(r::TAR));
    let door = [3.4, 4.4];
    let x = C_X0 - 0.02;
    let uv = ([0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]);
    let west = [-1.0, 0.0, 0.0];
    f.quad(
        r::DOOR,
        [x, 0.0, door[1]],
        [x, 0.0, door[0]],
        [x, 2.0, door[0]],
        [x, 2.0, door[1]],
        uv.0,
        uv.1,
        uv.2,
        uv.3,
        west,
    );
    f.quad(r::WINDOW, [x, 1.0, 2.2], [x, 1.0, 1.4], [x, 1.8, 1.4], [x, 1.8, 2.2], uv.0, uv.1, uv.2, uv.3, west);
    let z = C_Z1 + 0.02;
    f.quad(
        r::WINDOW,
        [3.9, 1.0, z],
        [4.7, 1.0, z],
        [4.7, 1.8, z],
        [3.9, 1.8, z],
        [1.0, 1.0],
        [0.0, 1.0],
        [0.0, 0.0],
        [1.0, 0.0],
        [0.0, 0.0, 1.0],
    );
    box_(f, r::PLANK, C_X0 - 0.75, 0.42, 4.6, C_X0 - 0.4, 0.5, 5.45, Hexa::UNDER);
    for z in [4.7, 5.35] {
        box_(f, r::WOOD, C_X0 - 0.68, 0.0, z - 0.04, C_X0 - 0.47, 0.42, z + 0.04, d);
    }
    drum(f, r::PLANK, WATER_BUTT[0], WATER_BUTT[1], 10, WATER_BUTT[2], WATER_BUTT[2], 0.0, 1.0, r::WATER);
}

fn compound(f: &mut Faces) {
    floor(f, r::COBBLE, WALL_X0 + WALL_T, WALL_Z0 + WALL_T, WALL_X1 - WALL_T, WALL_Z1 - WALL_T);
    let cap = Hexa::top(r::STONE);
    box_(f, r::STONE, WALL_X0, -YARD_SINK, WALL_Z0, WALL_X1, WALL_H, WALL_Z0 + WALL_T, cap);
    box_(f, r::STONE, WALL_X0, -YARD_SINK, WALL_Z0, WALL_X0 + WALL_T, WALL_H, WALL_Z1, cap);
    box_(f, r::STONE, WALL_X1 - WALL_T, -YARD_SINK, WALL_Z0, WALL_X1, WALL_H, WALL_Z1, cap);
    box_(f, r::STONE, WALL_X0, -YARD_SINK, WALL_Z1 - WALL_T, -WALL_GATE, WALL_H, WALL_Z1, cap);
    box_(f, r::STONE, WALL_GATE, -YARD_SINK, WALL_Z1 - WALL_T, WALL_X1, WALL_H, WALL_Z1, cap);
    for x in [-WALL_GATE, WALL_GATE] {
        box_(f, r::STONE, x - 0.25, -YARD_SINK, WALL_Z1 - WALL_T - 0.05, x + 0.25, WALL_H + 0.45, WALL_Z1 + 0.05, cap);
    }
    for [x, z] in OIL_CASKS {
        drum(f, r::PLANK, x, z, 10, 0.32, 0.32, 0.0, 0.82, r::WOOD);
    }
}

/// The lighthouse in its own frame, under PORT_ARCHIVE - all but the beacon's flames.
pub fn build_lighthouse_model() -> Built {
    let mut f = Faces::new();
    compound(&mut f);
    tower(&mut f);
    gallery(&mut f);
    lantern(&mut f);
    brazier(&mut f);
    cottage(&mut f);
    assemble(&f, PORT_ARCHIVE)
}

/// The beacon's flames, a mesh of their own (drawn casting no shadow, only in the lanterns' hours; never solid).
pub fn build_lighthouse_fire() -> Built {
    let mut f = Faces::new();
    beacon_fire(&mut f);
    assemble(&f, PORT_ARCHIVE)
}

/// The guard round the gallery, collider alone: a band inside the parapet and a lid over the walk, faces both ways.
pub fn guard_band() -> (Vec<f32>, Vec<u32>) {
    let (mut positions, mut indices) = (Vec::new(), Vec::new());
    let step = (PI * 2.0) / TOWER_SIDES as f64;
    let (y0, y1) = (GALLERY_Y, GALLERY_Y + GUARD_H);
    let (r_in, r_lid) = (PARAPET_R - 0.08, L_R - 0.05);
    let p = |k: u32, rr: f64, y: f64| {
        let a = k as f64 * step + step / 2.0;
        [TX + cos(a) * rr, y, TZ + sin(a) * rr]
    };
    let mut quad = |q: [V3; 4]| {
        let v = (positions.len() / 3) as u32;
        for c in q {
            positions.extend(c.map(|x| x as f32));
        }
        indices.extend([v, v + 1, v + 2, v, v + 2, v + 3, v, v + 2, v + 1, v, v + 3, v + 2]);
    };
    for k in 0..TOWER_SIDES {
        quad([p(k, r_in, y0), p(k + 1, r_in, y0), p(k + 1, r_in, y1), p(k, r_in, y1)]);
        quad([p(k, r_lid, y1), p(k + 1, r_lid, y1), p(k + 1, r_in, y1), p(k, r_in, y1)]);
    }
    (positions, indices)
}

/// The tower's door's box (a press on it asks to climb).
pub fn door_box() -> [f64; 6] {
    let z = TZ + tower_r(PLINTH_H);
    [TX - DOOR_W / 2.0 - 0.1, PLINTH_H - 0.1, z - 0.2, TX + DOOR_W / 2.0 + 0.1, PLINTH_H + DOOR_H + 0.1, z + 0.35]
}
pub fn hatch_box() -> [f64; 6] {
    let [hx, hy, hz] = HATCH;
    [hx - 0.5, hy - 0.1, hz - 0.45, hx + 0.5, hy + 0.35, hz + 0.45]
}
/// The lantern's box.
pub fn lantern_box() -> [f64; 6] {
    [TX - L_R, GALLERY_Y, TZ - L_R, TX + L_R, GALLERY_Y + SILL_H + ARCH_H, TZ + L_R]
}
