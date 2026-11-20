//! The carvings: `src/world/ships/figureheadModels.js`. Low-poly figureheads built with the yards' face kit, each in
//! its own frame (its root on the stem's face, +z out of her bow, +y up) inside CARVING_BOX, its faces by ROLE
//! (`super::figurehead_art::role`). The ids' order is the rules' (src/systems/naval/figurehead.js FIGUREHEADS).

use super::figurehead_art::{self as art, role};
use crate::makers::js::{cos, hypot, sin, PI};
use crate::merchant::kit::{assemble, cross, dot, hexa, norm, sub, Faces, YardModel, UNDER, V3};

/// CARVING_BOX: every carving stands inside this box of its frame [x0, y0, z0, x1, y1, z1].
pub const CARVING_BOX: [f64; 6] = [-0.5, -0.36, -0.16, 0.5, 1.02, 1.08];
/// CARVING_BUILDS' ids, in the JS's order.
pub const CARVING_IDS: [&str; 8] = ["dragon", "serpent", "lion", "eagle", "wolf", "maiden", "horse", "dreugh"];

const B: u32 = role::BODY;
const T: u32 = role::TRIM;
const O: u32 = role::BASE;
const E: u32 = role::EYE;
const I: u32 = role::BONE;

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn mirror(p: V3) -> V3 {
    [-p[0], p[1], p[2]]
}
fn xs(s: f64, p: V3) -> V3 {
    if s > 0.0 {
        p
    } else {
        mirror(p)
    }
}
/// A path point with one radius (the JS's four-number point: its second radius is its first).
fn q(p: V3, r: f64) -> [f64; 5] {
    [p[0], p[1], p[2], r, f64::NAN]
}

/// A triangle wound so its face looks along `out`.
fn tri(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, out: V3) {
    let n = cross(sub(b, a), sub(c, a));
    if dot(n, out) >= 0.0 {
        f.tri(rec, a, b, c, [0.0, 0.0], [1.0, 0.0], [0.5, 1.0]);
    } else {
        f.tri(rec, a, c, b, [0.0, 0.0], [0.5, 1.0], [1.0, 0.0]);
    }
}

enum Ring {
    Tip(V3),
    Pts(Vec<V3>),
}

/// tube: a tube along `path` ([x, y, z, r across, r along]; NaN along: the same as across), `sides` faces round,
/// its ends capped; a radius of 0 is a point.
fn tube(f: &mut Faces, rec: u32, path: &[[f64; 5]], sides: usize) {
    let pts: Vec<V3> = path.iter().map(|q| [q[0], q[1], q[2]]).collect();
    let last = pts.len() - 1;
    let rings: Vec<Ring> = pts
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let t = norm(sub(pts[(i + 1).min(last)], pts[i.saturating_sub(1)]));
            let v = norm(cross(t, if t[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
            let u = norm(cross(v, t));
            let ru = path[i][3];
            let rv = if path[i][4].is_nan() { ru } else { path[i][4] };
            if !(ru > 0.0 || rv > 0.0) {
                return Ring::Tip(p);
            }
            Ring::Pts(
                (0..sides)
                    .map(|k| {
                        let a = (k as f64 / sides as f64) * PI * 2.0;
                        add(p, add(mul(u, cos(a) * ru), mul(v, sin(a) * rv)))
                    })
                    .collect(),
            )
        })
        .collect();
    let mut len = 0.0;
    for i in 0..last {
        let mid = mul(add(pts[i], pts[i + 1]), 0.5);
        let v0 = len;
        len += hypot(&sub(pts[i + 1], pts[i])) * 3.0;
        let v1 = len;
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let (u0, u1) = (k as f64 / sides as f64, (k + 1) as f64 / sides as f64);
            match (&rings[i], &rings[i + 1]) {
                (Ring::Tip(_), Ring::Tip(_)) => {}
                (Ring::Tip(tip), Ring::Pts(r)) | (Ring::Pts(r), Ring::Tip(tip)) => {
                    let (a, b) = (r[k], r[k1]);
                    tri(f, rec, a, b, *tip, sub(mul(add(add(a, b), *tip), 1.0 / 3.0), mid));
                }
                (Ring::Pts(ra), Ring::Pts(rc)) => {
                    let (a, b, c, d) = (ra[k], ra[k1], rc[k1], rc[k]);
                    let out = norm(sub(mul(add(add(a, b), add(c, d)), 0.25), mid));
                    f.quad(rec, a, b, c, d, [u0, v0], [u1, v0], [u1, v1], [u0, v1], out);
                }
            }
        }
    }
    for (i, j) in [(0, 1), (last, last.wrapping_sub(1))] {
        let Ring::Pts(r) = &rings[i] else { continue };
        let out = norm(sub(pts[i], pts[j]));
        for k in 0..sides {
            tri(f, rec, pts[i], r[k], r[(k + 1) % sides], out);
        }
    }
}

/// blob: an ellipsoid along `dir` from its middle `c`: radii rx across x, ry across, rz along.
#[allow(clippy::too_many_arguments)]
fn blob_n(f: &mut Faces, rec: u32, c: V3, rx: f64, ry: f64, rz: f64, dir: V3, sides: usize, stacks: usize) {
    let d = norm(dir);
    let path: Vec<[f64; 5]> = (0..=stacks)
        .map(|k| {
            let a = -PI / 2.0 + (k as f64 / stacks as f64) * PI;
            let s = cos(a);
            let p = add(c, mul(d, sin(a) * rz));
            let (r0, r1) = if s > 1e-6 { (rx * s, ry * s) } else { (0.0, 0.0) };
            [p[0], p[1], p[2], r0, r1]
        })
        .collect();
    tube(f, rec, &path, sides);
}
#[allow(clippy::too_many_arguments)]
fn blob(f: &mut Faces, rec: u32, c: V3, rx: f64, ry: f64, rz: f64, dir: V3, sides: usize) {
    blob_n(f, rec, c, rx, ry, rz, dir, sides, 4);
}
const FWD: V3 = [0.0, 0.0, 1.0];

/// spike: a cone from `base` (radius r) to `tip`.
fn spike(f: &mut Faces, rec: u32, base: V3, tip: V3, r: f64, sides: usize) {
    tube(f, rec, &[q(base, r), q(tip, 0.0)], sides);
}

/// fin: a thin plate on triangle abc, `t` thick.
fn fin_t(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, t: f64) {
    let n = norm(cross(sub(b, a), sub(c, a)));
    let h = mul(n, t / 2.0);
    let (a0, b0, c0, a1, b1, c1) = (sub(a, h), sub(b, h), sub(c, h), add(a, h), add(b, h), add(c, h));
    tri(f, rec, a1, b1, c1, n);
    tri(f, rec, a0, b0, c0, mul(n, -1.0));
    let mid = mul(add(add(a, b), c), 1.0 / 3.0);
    for (p, qq, p1, q1) in [(a0, b0, a1, b1), (b0, c0, b1, c1), (c0, a0, c1, a1)] {
        let out = norm(sub(mul(add(p, qq), 0.5), mid));
        f.quad(rec, p, qq, q1, p1, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], out);
    }
}
fn fin(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3) {
    fin_t(f, rec, a, b, c, 0.012);
}

/// Both sides' of a part: `make(s)` with s 1 then -1 (x mirrored).
fn pair(f: &mut Faces, mut make: impl FnMut(&mut Faces, f64)) {
    make(f, 1.0);
    make(f, -1.0);
}

/// The bracket every carving stands on: an oak corbel, a gilt scroll at its foot.
fn bracket(f: &mut Faces) {
    hexa(
        f,
        O,
        [
            [-0.04, -0.34, -0.08],
            [0.04, -0.34, -0.08],
            [0.04, -0.34, 0.03],
            [-0.04, -0.34, 0.03],
            [-0.11, 0.06, -0.08],
            [0.11, 0.06, -0.08],
            [0.11, 0.06, 0.2],
            [-0.11, 0.06, 0.2],
        ],
        &UNDER,
    );
    let scroll: Vec<[f64; 5]> = (0..=6)
        .map(|k| {
            let a = PI * 0.2 + (k as f64 / 6.0) * PI * 1.5;
            q([0.0, -0.26 + sin(a) * 0.06, 0.06 + cos(a) * 0.06], 0.03)
        })
        .collect();
    tube(f, T, &scroll, 5);
}
fn eyes(f: &mut Faces, p: V3, r: f64) {
    pair(f, |f, s| blob_n(f, E, xs(s, p), r, r, r, FWD, 4, 2));
}

fn dragon(f: &mut Faces) {
    bracket(f);
    blob(f, B, [0.0, 0.1, 0.12], 0.15, 0.14, 0.17, [0.0, 0.6, 0.8], 6);
    let neck = [
        [0.0, 0.04, 0.06, 0.13, 0.12],
        [0.0, 0.24, 0.18, 0.12, 0.11],
        [0.0, 0.44, 0.33, 0.105, 0.1],
        [0.0, 0.6, 0.5, 0.09, 0.09],
        [0.0, 0.69, 0.64, 0.085, 0.085],
    ];
    tube(f, B, &neck, 7);
    blob(f, B, [0.0, 0.71, 0.71], 0.09, 0.08, 0.12, [0.0, 0.05, 1.0], 6);
    tube(f, B, &[[0.0, 0.71, 0.78, 0.065, 0.05], [0.0, 0.69, 0.9, 0.05, 0.04], [0.0, 0.68, 0.99, 0.034, 0.03]], 6);
    tube(f, B, &[[0.0, 0.63, 0.75, 0.05, 0.03], [0.0, 0.6, 0.87, 0.04, 0.024], [0.0, 0.585, 0.95, 0.028, 0.016]], 5);
    for z in [0.84, 0.9, 0.95] {
        pair(f, |f, s| spike(f, I, xs(s, [0.028, 0.67, z]), xs(s, [0.026, 0.63, z]), 0.01, 3));
    }
    eyes(f, [0.07, 0.74, 0.76], 0.018);
    pair(f, |f, s| spike(f, I, xs(s, [0.05, 0.76, 0.67]), xs(s, [0.09, 0.88, 0.5]), 0.026, 4));
    for i in 0..neck.len() - 1 {
        let (p, qq) = (neck[i], neck[i + 1]);
        let (p3, q3) = ([p[0], p[1], p[2]], [qq[0], qq[1], qq[2]]);
        let up = norm(cross(norm(sub(q3, p3)), [1.0, 0.0, 0.0]));
        let base = add(p3, mul(up, p[4] * 0.85));
        let d = norm(sub(q3, p3));
        fin(f, T, base, add(base, mul(d, 0.12)), add(add(base, mul(up, 0.1)), mul(d, -0.02)));
    }
    pair(f, |f, s| {
        fin(f, B, xs(s, [0.1, 0.16, 0.18]), xs(s, [0.32, 0.5, 0.14]), xs(s, [0.12, 0.42, 0.36]));
        fin(f, T, xs(s, [0.32, 0.5, 0.14]), xs(s, [0.36, 0.62, 0.24]), xs(s, [0.12, 0.42, 0.36]));
    });
}

fn serpent(f: &mut Faces) {
    bracket(f);
    let coil = [
        [0.0, -0.02, 0.04, 0.1],
        [0.0, 0.1, 0.2, 0.1],
        [0.0, 0.12, 0.4, 0.095],
        [0.0, 0.22, 0.56, 0.09],
        [0.0, 0.42, 0.6, 0.085],
        [0.0, 0.6, 0.62, 0.08],
        [0.0, 0.72, 0.7, 0.075],
    ];
    let path: Vec<[f64; 5]> = coil.iter().map(|c| q([c[0], c[1], c[2]], c[3])).collect();
    tube(f, B, &path, 7);
    for i in 1..coil.len() - 1 {
        let (p, qq) = (coil[i], coil[i + 1]);
        let p3 = [p[0], p[1], p[2]];
        let d = norm(sub([qq[0], qq[1], qq[2]], p3));
        let up = norm(cross(d, [1.0, 0.0, 0.0]));
        let base = add(p3, mul(up, p[3] * 0.85));
        fin(f, T, base, add(base, mul(d, 0.14)), add(base, mul(up, 0.09)));
    }
    blob(f, B, [0.0, 0.76, 0.8], 0.07, 0.065, 0.11, [0.0, 0.1, 1.0], 6);
    tube(f, B, &[[0.0, 0.77, 0.86, 0.05, 0.04], [0.0, 0.75, 1.0, 0.025, 0.02]], 6);
    tube(f, B, &[[0.0, 0.7, 0.84, 0.04, 0.025], [0.0, 0.66, 0.97, 0.02, 0.014]], 5);
    pair(f, |f, s| spike(f, I, xs(s, [0.02, 0.75, 0.96]), xs(s, [0.02, 0.69, 0.97]), 0.012, 3));
    eyes(f, [0.055, 0.79, 0.84], 0.018);
    pair(f, |f, s| {
        fin(f, T, xs(s, [0.05, 0.8, 0.76]), xs(s, [0.16, 0.94, 0.64]), xs(s, [0.06, 0.7, 0.7]));
        fin(f, T, xs(s, [0.06, 0.7, 0.72]), xs(s, [0.18, 0.74, 0.6]), xs(s, [0.05, 0.64, 0.76]));
    });
    fin(f, T, [0.0, 0.82, 0.76], [0.0, 0.98, 0.62], [0.0, 0.8, 0.66]);
}

fn lion(f: &mut Faces) {
    bracket(f);
    tube(
        f,
        B,
        &[
            [0.0, 0.0, 0.06, 0.15, 0.16],
            [0.0, 0.2, 0.2, 0.15, 0.16],
            [0.0, 0.38, 0.34, 0.14, 0.15],
            [0.0, 0.5, 0.46, 0.12, 0.12],
        ],
        7,
    );
    blob(f, B, [0.0, 0.62, 0.57], 0.12, 0.12, 0.12, [0.0, 0.2, 1.0], 7);
    tube(f, B, &[[0.0, 0.59, 0.63, 0.07, 0.06], [0.0, 0.57, 0.75, 0.055, 0.045]], 6);
    blob_n(f, E, [0.0, 0.6, 0.77], 0.022, 0.016, 0.014, FWD, 4, 2);
    eyes(f, [0.06, 0.67, 0.66], 0.018);
    for k in 0..11 {
        let a = (k as f64 / 11.0) * PI * 2.0;
        let d = [cos(a), sin(a), 0.0];
        let c = [0.0, 0.62, 0.53];
        spike(f, T, add(c, mul(d, 0.09)), add(c, add(mul(d, 0.22), [0.0, 0.0, -0.08])), 0.05, 4);
    }
    let band: Vec<[f64; 5]> = (0..2).map(|k| q([0.0, 0.73 + k as f64 * 0.05, 0.55], 0.075)).collect();
    tube(f, T, &band, 8);
    for k in 0..5 {
        let a = (k as f64 / 5.0) * PI * 2.0;
        let base = [cos(a) * 0.065, 0.78, 0.55 + sin(a) * 0.065];
        spike(f, T, base, [cos(a) * 0.07, 0.86, 0.55 + sin(a) * 0.07], 0.022, 3);
    }
    tube(f, B, &[q([0.08, 0.36, 0.38], 0.05), q([0.1, 0.42, 0.58], 0.048), q([0.1, 0.48, 0.7], 0.045)], 5);
    blob(f, B, [0.1, 0.49, 0.74], 0.058, 0.05, 0.06, FWD, 6);
    tube(f, B, &[q([-0.08, 0.28, 0.34], 0.05), q([-0.1, 0.2, 0.5], 0.048), q([-0.1, 0.18, 0.6], 0.045)], 5);
    blob(f, B, [-0.1, 0.17, 0.64], 0.058, 0.05, 0.06, FWD, 6);
    for x in [0.07, 0.1, 0.13] {
        spike(f, I, [x, 0.5, 0.78], [x, 0.47, 0.82], 0.01, 3);
        spike(f, I, [-x, 0.17, 0.68], [-x, 0.13, 0.7], 0.01, 3);
    }
}

fn eagle(f: &mut Faces) {
    bracket(f);
    tube(
        f,
        B,
        &[
            q([0.0, 0.0, 0.06], 0.12),
            [0.0, 0.24, 0.22, 0.13, 0.14],
            q([0.0, 0.44, 0.36], 0.11),
            q([0.0, 0.58, 0.46], 0.07),
        ],
        7,
    );
    blob(f, B, [0.0, 0.66, 0.56], 0.075, 0.075, 0.09, [0.0, 0.1, 1.0], 6);
    tube(f, T, &[[0.0, 0.67, 0.62, 0.035, 0.03], [0.0, 0.65, 0.71, 0.026, 0.022], q([0.0, 0.6, 0.75], 0.0)], 5);
    eyes(f, [0.05, 0.69, 0.6], 0.015);
    pair(f, |f, s| {
        let sh = xs(s, [0.1, 0.42, 0.3]);
        let el = xs(s, [0.28, 0.64, 0.22]);
        let tip = xs(s, [0.4, 0.92, 0.16]);
        let (knee, hip) = (xs(s, [0.3, 0.42, 0.16]), xs(s, [0.16, 0.2, 0.24]));
        fin_t(f, B, sh, el, hip, 0.02);
        fin_t(f, B, el, tip, knee, 0.02);
        fin_t(f, B, el, knee, hip, 0.02);
        for k in 0..4 {
            let a = add(tip, mul(sub(knee, tip), k as f64 / 4.0));
            fin(f, T, a, add(a, xs(s, [0.07, -0.02, -0.03])), add(a, mul(sub(knee, tip), 0.2)));
        }
    });
    pair(f, |f, s| spike(f, T, xs(s, [0.05, 0.02, 0.1]), xs(s, [0.07, -0.12, 0.2]), 0.03, 4));
}

fn wolf(f: &mut Faces) {
    bracket(f);
    tube(
        f,
        B,
        &[
            [0.0, 0.0, 0.06, 0.13, 0.14],
            q([0.0, 0.22, 0.2], 0.12),
            q([0.0, 0.42, 0.36], 0.1),
            q([0.0, 0.56, 0.5], 0.085),
        ],
        7,
    );
    for k in 0..9 {
        let a = (k as f64 / 9.0) * PI * 2.0;
        let c = [0.0, 0.48, 0.44];
        spike(
            f,
            T,
            add(c, [cos(a) * 0.07, sin(a) * 0.07, 0.0]),
            add(c, [cos(a) * 0.17, sin(a) * 0.15, -0.1]),
            0.045,
            4,
        );
    }
    blob(f, B, [0.0, 0.62, 0.6], 0.085, 0.08, 0.1, FWD, 6);
    tube(f, B, &[[0.0, 0.63, 0.66, 0.05, 0.045], [0.0, 0.6, 0.86, 0.028, 0.026]], 6);
    tube(f, B, &[[0.0, 0.56, 0.66, 0.04, 0.02], [0.0, 0.52, 0.82, 0.022, 0.014]], 5);
    blob_n(f, E, [0.0, 0.61, 0.88], 0.018, 0.014, 0.012, FWD, 4, 2);
    pair(f, |f, s| {
        spike(f, I, xs(s, [0.018, 0.59, 0.8]), xs(s, [0.016, 0.55, 0.81]), 0.009, 3);
        spike(f, B, xs(s, [0.05, 0.68, 0.58]), xs(s, [0.07, 0.8, 0.53]), 0.03, 3);
    });
    eyes(f, [0.05, 0.66, 0.68], 0.015);
}

fn maiden(f: &mut Faces) {
    bracket(f);
    tube(
        f,
        B,
        &[
            [0.0, -0.06, 0.08, 0.17, 0.18],
            [0.0, 0.14, 0.2, 0.14, 0.15],
            [0.0, 0.3, 0.3, 0.1, 0.1],
            [0.0, 0.42, 0.38, 0.12, 0.11],
            [0.0, 0.54, 0.46, 0.1, 0.09],
        ],
        7,
    );
    tube(f, I, &[q([0.0, 0.54, 0.46], 0.04), q([0.0, 0.62, 0.52], 0.035)], 5);
    blob(f, I, [0.0, 0.7, 0.58], 0.07, 0.08, 0.07, [0.0, 0.3, 1.0], 6);
    eyes(f, [0.03, 0.72, 0.64], 0.01);
    tube(f, T, &[[0.0, 0.74, 0.52, 0.075, 0.06], [0.0, 0.6, 0.42, 0.08, 0.05], [0.0, 0.42, 0.32, 0.06, 0.03]], 6);
    tube(f, T, &[q([0.0, 0.77, 0.58], 0.07), q([0.0, 0.82, 0.58], 0.072)], 8);
    for k in 0..5 {
        let a = (k as f64 / 5.0) * PI * 2.0;
        let base = [cos(a) * 0.066, 0.82, 0.58 + sin(a) * 0.066];
        spike(f, T, base, [cos(a) * 0.07, 0.9, 0.58 + sin(a) * 0.07], 0.018, 3);
    }
    pair(f, |f, s| {
        let arm = [
            q(xs(s, [0.11, 0.5, 0.42]), 0.035),
            q(xs(s, [0.12, 0.38, 0.5]), 0.03),
            q(xs(s, [0.04, 0.44, 0.56]), 0.028),
        ];
        tube(f, I, &arm, 5);
    });
    blob(f, I, [0.0, 0.45, 0.57], 0.05, 0.035, 0.04, FWD, 6);
}

fn horse(f: &mut Faces) {
    bracket(f);
    let neck = [
        [0.0, 0.0, 0.06, 0.14, 0.15],
        [0.0, 0.22, 0.18, 0.12, 0.13],
        [0.0, 0.44, 0.3, 0.1, 0.11],
        [0.0, 0.62, 0.44, 0.085, 0.09],
        q([0.0, 0.72, 0.58], 0.075),
    ];
    tube(f, B, &neck, 7);
    tube(f, B, &[[0.0, 0.74, 0.6, 0.075, 0.07], [0.0, 0.66, 0.76, 0.06, 0.055], [0.0, 0.6, 0.86, 0.045, 0.045]], 6);
    blob(f, B, [0.0, 0.59, 0.87], 0.05, 0.045, 0.04, FWD, 6);
    pair(f, |f, s| {
        blob_n(f, E, xs(s, [0.03, 0.6, 0.9]), 0.012, 0.01, 0.008, FWD, 4, 2);
        spike(f, B, xs(s, [0.04, 0.8, 0.6]), xs(s, [0.05, 0.9, 0.56]), 0.022, 3);
    });
    eyes(f, [0.06, 0.72, 0.68], 0.014);
    for i in 0..neck.len() - 1 {
        let (p, qq) = (neck[i], neck[i + 1]);
        let p3 = [p[0], p[1], p[2]];
        let d = norm(sub([qq[0], qq[1], qq[2]], p3));
        let up = norm(cross(d, [1.0, 0.0, 0.0]));
        let r = if p[4].is_nan() { p[3] } else { p[4] };
        let base = add(p3, mul(up, r * 0.8));
        fin_t(f, T, base, add(base, mul(d, 0.16)), add(add(base, mul(up, 0.08)), mul(d, -0.04)), 0.03);
    }
    pair(f, |f, s| {
        tube(
            f,
            B,
            &[q(xs(s, [0.08, 0.3, 0.3]), 0.05), q(xs(s, [0.1, 0.38, 0.52]), 0.045), q(xs(s, [0.1, 0.24, 0.62]), 0.04)],
            5,
        );
        tube(f, E, &[q(xs(s, [0.1, 0.24, 0.62]), 0.042), q(xs(s, [0.1, 0.19, 0.64]), 0.045)], 5);
    });
}

fn dreugh(f: &mut Faces) {
    bracket(f);
    for k in 0..4 {
        let kf = k as f64;
        let c = [0.0, 0.1 + kf * 0.13, 0.14 + kf * 0.1];
        let r = 0.22 - kf * 0.025;
        blob(f, if k % 2 == 1 { T } else { B }, c, r, r * 0.85, 0.14, [0.0, 0.62, 0.78], 8);
    }
    blob(f, B, [0.0, 0.62, 0.58], 0.13, 0.09, 0.12, [0.0, 0.4, 1.0], 7);
    pair(f, |f, s| {
        tube(f, B, &[q(xs(s, [0.05, 0.68, 0.62]), 0.02), q(xs(s, [0.08, 0.8, 0.66]), 0.016)], 4);
        blob_n(f, E, xs(s, [0.08, 0.82, 0.67]), 0.03, 0.03, 0.03, FWD, 4, 2);
        tube(
            f,
            B,
            &[q(xs(s, [0.16, 0.34, 0.34]), 0.07), q(xs(s, [0.27, 0.46, 0.54]), 0.06), q(xs(s, [0.24, 0.6, 0.7]), 0.06)],
            6,
        );
        blob(f, B, xs(s, [0.24, 0.66, 0.78]), 0.09, 0.07, 0.11, [0.0, 0.4, 1.0], 7);
        fin_t(f, T, xs(s, [0.26, 0.72, 0.84]), xs(s, [0.24, 0.84, 1.02]), xs(s, [0.19, 0.7, 0.9]), 0.04);
        fin_t(f, T, xs(s, [0.26, 0.62, 0.86]), xs(s, [0.24, 0.58, 1.0]), xs(s, [0.19, 0.64, 0.88]), 0.04);
        for k in [0.0, 1.0] {
            let tentacle = [
                q(xs(s, [0.06 + k * 0.07, 0.08, 0.2]), 0.05),
                q(xs(s, [0.1 + k * 0.08, -0.08, 0.32]), 0.04),
                q(xs(s, [0.08 + k * 0.08, -0.2, 0.26]), 0.03),
                q(xs(s, [0.05 + k * 0.08, -0.17, 0.16]), 0.015),
                q(xs(s, [0.04 + k * 0.08, -0.1, 0.18]), 0.0),
            ];
            tube(f, B, &tentacle, 5);
        }
    });
}

/// carvingModel: a carving's model in its own frame, its sub-meshes' records its faces' roles, or None.
pub fn carving_model(id: &str) -> Option<YardModel> {
    let build: fn(&mut Faces) = match id {
        "dragon" => dragon,
        "serpent" => serpent,
        "lion" => lion,
        "eagle" => eagle,
        "wolf" => wolf,
        "maiden" => maiden,
        "horse" => horse,
        "dreugh" => dreugh,
        _ => return None,
    };
    let mut f = Faces::new();
    build(&mut f);
    Some(assemble(&f, art::ARCHIVE))
}

/// paintedCarving: a carving under `paint` (0 as built), each sub-mesh's role worn as roleRecords says; the roles
/// are answered beside the model, a sub-mesh each.
pub fn painted_carving(id: &str, paint: i64, paint_max: u32) -> Option<(YardModel, Vec<u32>)> {
    let mut m = carving_model(id)?;
    let recs = art::role_records(paint as f64, paint_max);
    let roles: Vec<u32> = m.mesh.draws.iter().map(|d| d.record).collect();
    for d in &mut m.mesh.draws {
        d.record = recs[d.record as usize];
    }
    Some((m, roles))
}
