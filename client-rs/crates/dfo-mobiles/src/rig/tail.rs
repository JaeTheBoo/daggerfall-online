//! The beast races' tails on the neutral rig, ported from src/characters/pieces/tail.js: a tube along an arched
//! spine (the Khajiit's carried high and curled, the Argonian's heavy and trailing), with the Argonian's dorsal fins,
//! belly scutes and side scales or the Khajiit's fur tufts. Built in compressed body space, tagged body.

use dfo_mw::jsmath::{hypot3, v8math};

use super::pieces::{push_quad, shade_piece, Face, Group, Rgb};

use std::f64::consts::PI;

type V = [f64; 3];

const KHAJIIT: [[f64; 3]; 15] = [
    [0.93, 0.01, 0.04],
    [0.968, -0.068, 0.038],
    [1.004, -0.14, 0.037],
    [1.024, -0.22, 0.036],
    [1.01, -0.302, 0.035],
    [0.958, -0.376, 0.034],
    [0.882, -0.436, 0.033],
    [0.796, -0.478, 0.031],
    [0.706, -0.498, 0.03],
    [0.62, -0.494, 0.029],
    [0.544, -0.468, 0.03],
    [0.486, -0.428, 0.033],
    [0.452, -0.38, 0.034],
    [0.436, -0.332, 0.024],
    [0.43, -0.292, 0.008],
];
const ARGONIAN: [[f64; 3]; 13] = [
    [0.93, 0.01, 0.104],
    [0.958, -0.078, 0.1],
    [0.968, -0.166, 0.093],
    [0.94, -0.252, 0.084],
    [0.878, -0.336, 0.074],
    [0.792, -0.416, 0.064],
    [0.7, -0.492, 0.055],
    [0.624, -0.568, 0.046],
    [0.572, -0.648, 0.037],
    [0.538, -0.73, 0.028],
    [0.516, -0.812, 0.019],
    [0.502, -0.892, 0.011],
    [0.496, -0.96, 0.004],
];

fn unit(v: V) -> V {
    let l = hypot3(v[0], v[1], v[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}

/// src/characters/pieces/tail.js buildTail: `kind` khajiit or argonian (any other is the Argonian's spine without decorations).
pub fn build_tail(skin: &[Rgb], kind: &str) -> Vec<Face> {
    let mut faces = Vec::new();
    let quad = |f: &mut Vec<Face>, a: V, b: V, c: V, d: V| push_quad(f, a, b, c, d, Group::Body);
    let tri = |f: &mut Vec<Face>, a: V, b: V, c: V| push_quad(f, a, b, c, c, Group::Body);
    // x, y, z, r
    let spine: Vec<[f64; 4]> =
        if kind == "khajiit" { &KHAJIIT[..] } else { &ARGONIAN[..] }.iter().map(|&[y, z, r]| [0.0, y, z, r]).collect();
    let n_sp = spine.len();
    let t: Vec<V> = (0..n_sp)
        .map(|i| {
            let (a, b) = (spine[i.saturating_sub(1)], spine[(i + 1).min(n_sp - 1)]);
            unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]])
        })
        .collect();
    let s: V = [1.0, 0.0, 0.0];
    let dir: Vec<V> = t
        .iter()
        .map(|t| unit([s[1] * t[2] - s[2] * t[1], s[2] * t[0] - s[0] * t[2], s[0] * t[1] - s[1] * t[0]]))
        .collect();
    const N: usize = 10;
    let around = |i: usize, a: f64| {
        let (c, sn, d) = (v8math::cos(a), v8math::sin(a), dir[i]);
        [c * s[0] + sn * d[0], c * s[1] + sn * d[1], c * s[2] + sn * d[2]]
    };
    let rings: Vec<Vec<V>> = (0..n_sp)
        .map(|i| {
            let (p, d) = (spine[i], dir[i]);
            (0..N)
                .map(|k| {
                    let a = (k as f64 / N as f64) * 2.0 * PI;
                    let (c, sn) = (v8math::cos(a), v8math::sin(a));
                    let (rw, rh) = (p[3], p[3] * 1.06);
                    [
                        p[0] + rw * c * s[0] + rh * sn * d[0],
                        p[1] + rw * c * s[1] + rh * sn * d[1],
                        p[2] + rw * c * s[2] + rh * sn * d[2],
                    ]
                })
                .collect()
        })
        .collect();
    for i in 0..n_sp - 1 {
        for k in 0..N {
            let j = (k + 1) % N;
            quad(&mut faces, rings[i][k], rings[i + 1][k], rings[i + 1][j], rings[i][j]);
        }
    }
    let last = spine[n_sp - 1];
    let tip_c = [last[0], last[1], last[2]];
    for k in 0..N {
        let j = (k + 1) % N;
        tri(&mut faces, tip_c, rings[n_sp - 1][j], rings[n_sp - 1][k]);
    }
    let at = |p: [f64; 4], v: V, m: f64| [p[0] + v[0] * m, p[1] + v[1] * m, p[2] + v[2] * m];

    if kind == "argonian" {
        for i in 1..n_sp - 1 {
            let (p, d, ti) = (spine[i], dir[i], t[i]);
            let top = at(p, d, p[3]);
            let h = (p[3] * 1.5).max(0.006);
            let apex = [
                top[0] + d[0] * h - ti[0] * p[3] * 0.5,
                top[1] + d[1] * h - ti[1] * p[3] * 0.5,
                top[2] + d[2] * h - ti[2] * p[3] * 0.5,
            ];
            let w = (p[3] * 0.18).max(0.003);
            let (fl, fr) = ([top[0] + w, top[1], top[2]], [top[0] - w, top[1], top[2]]);
            let back = at(spine[i + 1], dir[i + 1], spine[i + 1][3]);
            tri(&mut faces, fl, apex, fr);
            tri(&mut faces, fr, apex, back);
            tri(&mut faces, back, apex, fl);
        }
        for i in 1..n_sp - 1 {
            let (p, d) = (spine[i], dir[i]);
            let by = -1.0;
            let cz = [p[0] + d[0] * by * p[3], p[1] + d[1] * by * p[3], p[2] + d[2] * by * p[3]];
            let (wsc, lift) = (p[3] * 0.9, p[3] * 0.1);
            let n = [d[0] * by, d[1] * by, d[2] * by];
            let l =
                [cz[0] + s[0] * wsc + n[0] * lift, cz[1] + s[1] * wsc + n[1] * lift, cz[2] + s[2] * wsc + n[2] * lift];
            let r =
                [cz[0] - s[0] * wsc + n[0] * lift, cz[1] - s[1] * wsc + n[1] * lift, cz[2] - s[2] * wsc + n[2] * lift];
            let (np, nd) = (spine[i + 1], dir[i + 1]);
            let czn = [np[0] + nd[0] * by * np[3], np[1] + nd[1] * by * np[3], np[2] + nd[2] * by * np[3]];
            let wn = np[3] * 0.9;
            let ln = [
                czn[0] + s[0] * wn + nd[0] * by * np[3] * 0.1,
                czn[1] + s[1] * wn + nd[1] * by * np[3] * 0.1,
                czn[2] + s[2] * wn + nd[2] * by * np[3] * 0.1,
            ];
            let rn = [
                czn[0] - s[0] * wn + nd[0] * by * np[3] * 0.1,
                czn[1] - s[1] * wn + nd[1] * by * np[3] * 0.1,
                czn[2] - s[2] * wn + nd[2] * by * np[3] * 0.1,
            ];
            quad(&mut faces, l, r, rn, ln);
        }
        for i in 1..n_sp - 1 {
            let (p, ti) = (spine[i], t[i]);
            if p[3] < 0.02 {
                continue;
            }
            let off = (i % 2) as f64 * 0.5;
            for kk in 0..N {
                let k = kk as f64 + off;
                let a = (k / N as f64) * 2.0 * PI;
                if v8math::sin(a).abs() > 0.7 {
                    continue;
                }
                let nv = around(i, a);
                let base = at(p, nv, p[3]);
                let bump = (p[3] * 0.16).max(0.004);
                let apex = [base[0] + nv[0] * bump, base[1] + nv[1] * bump, base[2] + nv[2] * bump];
                let a2 = ((k + 0.9) / N as f64) * 2.0 * PI;
                let side2 = at(p, around(i, a2), p[3]);
                let fwd = [base[0] + ti[0] * p[3] * 0.5, base[1] + ti[1] * p[3] * 0.5, base[2] + ti[2] * p[3] * 0.5];
                tri(&mut faces, base, side2, apex);
                tri(&mut faces, side2, fwd, apex);
                tri(&mut faces, fwd, base, apex);
            }
        }
    }
    if kind == "khajiit" {
        for i in 1..n_sp - 1 {
            let (p, ti) = (spine[i], t[i]);
            let bushy = if i + 5 > n_sp { 1.7 } else { 1.0 };
            const M: usize = 7;
            for m in 0..M {
                let a = (m as f64 / M as f64) * 2.0 * PI + (i % 2) as f64 * 0.4;
                let nv = around(i, a);
                let base = at(p, nv, p[3]);
                let len = p[3] * 0.85 * bushy;
                let tip = [
                    base[0] + nv[0] * len - ti[0] * len * 0.7,
                    base[1] + nv[1] * len - ti[1] * len * 0.7,
                    base[2] + nv[2] * len - ti[2] * len * 0.7,
                ];
                let b2 = at(p, around(i, a + 0.5), p[3]);
                tri(&mut faces, base, b2, tip);
            }
        }
    }
    shade_piece(&mut faces, skin, 0.08, 0.18);
    faces
}
