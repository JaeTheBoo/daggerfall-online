//! Argonian scales and Khajiit fur over the neutral body, ported from src/characters/pieces/bodyScales.js: a raised
//! pyramid scale or a fur tuft on (a subsample of) the body's own faces, each in its face's animation group, plus the
//! Argonian's chest plates down the front. Built over the finished (compressed) body.

use dfo_mw::jsmath::hypot3;

use super::palettes::palettes;
use super::pieces::{push_quad, shade_piece, Face, Group, Rgb};

type V = [f64; 3];

fn unit(v: V) -> V {
    let l = hypot3(v[0], v[1], v[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn scale_bump(out: &mut Vec<Face>, p: V, n: V, size: f64, lift: f64, g: Group) {
    let up = if n[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let t1 = unit(cross(n, up));
    let t2 = cross(n, t1);
    let base = [p[0] + n[0] * lift, p[1] + n[1] * lift, p[2] + n[2] * lift];
    let apex = [base[0] + n[0] * size * 0.9, base[1] + n[1] * size * 0.9, base[2] + n[2] * size * 0.9];
    let s = size;
    let a = [base[0] + t2[0] * s, base[1] + t2[1] * s, base[2] + t2[2] * s];
    let b = [base[0] + t1[0] * s, base[1] + t1[1] * s, base[2] + t1[2] * s];
    let c = [base[0] - t2[0] * s, base[1] - t2[1] * s, base[2] - t2[2] * s];
    let d = [base[0] - t1[0] * s, base[1] - t1[1] * s, base[2] - t1[2] * s];
    for (x, y) in [(a, b), (b, c), (c, d), (d, a)] {
        push_quad(out, x, y, apex, apex, g);
    }
}

/// src/characters/pieces/bodyScales.js buildBodyScales: raised scales over every second front-facing body face below the neck, and the
/// chest plates.
pub fn build_body_scales(body: &[Face], skin: &[Rgb]) -> Vec<Face> {
    let mut faces = Vec::new();
    let mut idx = 0usize;
    for f in body {
        let n = f.n;
        if f.g == Group::Head || n[2] < -0.35 {
            continue;
        }
        let c = f.centre();
        if c[1] > 1.62 {
            continue;
        }
        idx += 1;
        if !(idx - 1).is_multiple_of(2) {
            continue;
        }
        let big = f.g == Group::Body && c[1] < 1.35 && c[1] > 0.85;
        scale_bump(&mut faces, c, n, if big { 0.024 } else { 0.017 }, 0.006, f.g);
    }
    let mut y = 1.52;
    while y > 0.86 {
        let mut best: Option<V> = None;
        let mut bz = -1e9;
        for f in body {
            if f.g != Group::Body {
                continue;
            }
            let m = f.centre();
            if (m[1] - y).abs() > 0.03 || m[0].abs() > 0.05 || f.n[2] < 0.4 {
                continue;
            }
            if m[2] > bz {
                bz = m[2];
                best = Some(m);
            }
        }
        if let Some(best) = best {
            let (w, z, py) = (0.052, best[2] + 0.006, best[1]);
            let (tl, tr) = ([-w, py + 0.026, z], [w, py + 0.026, z]);
            let (ml, mr) = ([-w * 0.9, py, z + 0.01], [w * 0.9, py, z + 0.01]);
            let bot = [0.0, py - 0.034, z];
            push_quad(&mut faces, tl, tr, mr, ml, Group::Body);
            push_quad(&mut faces, ml, mr, bot, bot, Group::Body);
        }
        y -= 0.058;
    }
    shade_piece(&mut faces, skin, 0.08, 0.18);
    faces
}

fn fur_tuft(out: &mut Vec<Face>, p: V, n: V, len: f64, g: Group) {
    let up = if n[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let t1 = unit(cross(n, up));
    let base = [p[0] + n[0] * 0.003, p[1] + n[1] * 0.003, p[2] + n[2] * 0.003];
    let w = len * 0.22;
    let a = [base[0] + t1[0] * w, base[1] + t1[1] * w, base[2] + t1[2] * w];
    let b = [base[0] - t1[0] * w, base[1] - t1[1] * w, base[2] - t1[2] * w];
    let tip =
        [base[0] + n[0] * len * 0.5, base[1] + n[1] * len * 0.5 - len * 0.85, base[2] + n[2] * len * 0.5 - len * 0.15];
    // The tuft's normal is (a - base) x (tip - base), not pushQuad's (b - a) x (d - a).
    let nn = unit(cross(
        [a[0] - base[0], a[1] - base[1], a[2] - base[2]],
        [tip[0] - base[0], tip[1] - base[1], tip[2] - base[2]],
    ));
    out.push(Face::new([a[0], a[1], a[2], b[0], b[1], b[2], tip[0], tip[1], tip[2], tip[0], tip[1], tip[2]], nn, g));
}

/// src/characters/pieces/bodyScales.js buildBodyFur: a tuft on each front-facing body face below the neck, the belly ramp on the ventral
/// side. `region` all, coat or belly. `coat` and `belly` default to the first Khajiit fur.
pub fn build_body_fur(body: &[Face], coat: Option<&[Rgb]>, belly: Option<&[Rgb]>, region: &str) -> Vec<Face> {
    let first = &palettes().khajiit[0];
    let (coat, belly) = (coat.unwrap_or(&first.coat), belly.unwrap_or(&first.belly));
    let (mut coat_f, mut belly_f) = (Vec::new(), Vec::new());
    for f in body {
        let n = f.n;
        if f.g == Group::Head || n[2] < -0.45 {
            continue;
        }
        let c = f.centre();
        if c[1] > 1.62 {
            continue;
        }
        let len = if f.g == Group::Body { 0.03 } else { 0.024 };
        let ventral = n[1] < -0.05 || (n[2] > 0.3 && c[1] < 1.3) || (c[0].abs() < 0.1 && c[1] < 1.15);
        if (region == "coat" && ventral) || (region == "belly" && !ventral) {
            continue;
        }
        fur_tuft(if ventral { &mut belly_f } else { &mut coat_f }, c, n, len, f.g);
    }
    shade_piece(&mut coat_f, coat, 0.08, 0.18);
    shade_piece(&mut belly_f, belly, 0.08, 0.18);
    coat_f.extend(belly_f);
    coat_f
}
