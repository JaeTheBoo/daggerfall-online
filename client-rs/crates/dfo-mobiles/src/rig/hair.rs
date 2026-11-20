//! Hair and the race head features on the neutral rig, ported from src/characters/pieces/hair.js: the hair cap and
//! its styles (strands, mohawk fin), the elf's pointed ears, the Khajiit muzzle, ears, brow, ruff and whiskers, and
//! the Argonian head's scale plates, snout, horns, crest, brow plates and frill. Tagged head, so it moves with it.

use dfo_mw::jsmath::{hypot3, v8math};

use super::pieces::{compress, loft_piece, push_quad, row, shade_piece, Face, Group, LoftOpts, Rgb, Row};

use std::f64::consts::PI;

/// src/characters/pieces/hair.js HAIR_RAMPS.
pub const HAIR_BROWN: [Rgb; 4] = [[22.0, 15.0, 10.0], [40.0, 28.0, 18.0], [60.0, 44.0, 28.0], [84.0, 62.0, 42.0]];
pub const HAIR_BLACK: [Rgb; 4] = [[12.0, 10.0, 12.0], [24.0, 20.0, 24.0], [38.0, 33.0, 40.0], [54.0, 48.0, 56.0]];
pub const HAIR_BLONDE: [Rgb; 4] = [[70.0, 54.0, 28.0], [104.0, 82.0, 44.0], [140.0, 114.0, 66.0], [178.0, 150.0, 96.0]];

/// A hair ramp by its JS name.
pub fn hair_ramp(name: &str) -> Option<&'static [Rgb]> {
    Some(match name {
        "brown" => &HAIR_BROWN,
        "black" => &HAIR_BLACK,
        "blonde" => &HAIR_BLONDE,
        _ => return None,
    })
}

type V = [f64; 3];

fn quad(out: &mut Vec<Face>, a: V, b: V, c: V, d: V) {
    push_quad(out, a, b, c, d, Group::Head);
}

fn unit(v: V) -> V {
    let l = hypot3(v[0], v[1], v[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}

/// A spine's tangents: each point's from its neighbours.
fn tangents(spine: &[[f64; 4]]) -> Vec<V> {
    (0..spine.len())
        .map(|i| {
            let a = spine[i.saturating_sub(1)];
            let b = spine[(i + 1).min(spine.len() - 1)];
            unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]])
        })
        .collect()
}

fn hair_cap(faces: &mut Vec<Face>, drop_to: f64, back: f64) {
    const P: f64 = 0.8;
    let crown = [
        row(2.055, 0.058, 0.064).p(P).cz(-0.012),
        row(2.0, 0.114, 0.128).p(P).cz(-0.018),
        row(1.945, 0.146, 0.158).p(P).cz(-0.018),
        row(1.91, 0.148, 0.16).p(P).cz(-0.014),
    ];
    loft_piece(faces, &crown, LoftOpts { seg: 26, cap_bottom: false, ..LoftOpts::new(Group::Head) });
    let mut rows: Vec<Row> =
        vec![row(1.91, 0.148, 0.16).p(P).cz(-0.014), row(1.82, 0.146 + back, 0.156 + back).p(P).cz(-0.02)];
    let steps = dfo_mw::jsmath::js_round((1.82 - drop_to) / 0.09).max(1.0) as usize;
    for k in 1..=steps {
        let t = k as f64 / steps as f64;
        let y = 1.82 - t * (1.82 - drop_to);
        rows.push(
            row(y, (0.146 + back) * (1.0 - 0.28 * t), (0.156 + back) * (1.0 - 0.2 * t)).p(P).cz(-0.02 - t * 0.02),
        );
    }
    const GAP: f64 = 1.0;
    let arc = [PI / 2.0 + GAP, PI / 2.0 - GAP + PI * 2.0];
    loft_piece(faces, &rows, LoftOpts { seg: 22, arc: Some(arc), ..LoftOpts::new(Group::Head) });
}

/// A rounded strand (ponytail, topknot) along x, y, z, r points, framed off the +x side.
fn strand(faces: &mut Vec<Face>, spine: &[[f64; 4]]) {
    let t = tangents(spine);
    let side = [1.0, 0.0, 0.0];
    let rings: Vec<Vec<V>> = spine
        .iter()
        .zip(&t)
        .map(|(pp, t)| {
            let d = unit([
                t[1] * side[2] - t[2] * side[1],
                t[2] * side[0] - t[0] * side[2],
                t[0] * side[1] - t[1] * side[0],
            ]);
            (0..8)
                .map(|k| {
                    let a = (k as f64 / 8.0) * 2.0 * PI;
                    let (c, sn) = (v8math::cos(a) * pp[3], v8math::sin(a) * pp[3]);
                    [pp[0] + c * side[0] + sn * d[0], pp[1] + c * side[1] + sn * d[1], pp[2] + c * side[2] + sn * d[2]]
                })
                .collect()
        })
        .collect();
    for i in 0..rings.len() - 1 {
        for k in 0..8 {
            let j = (k + 1) % 8;
            quad(faces, rings[i][k], rings[i][j], rings[i + 1][j], rings[i + 1][k]);
        }
    }
}

/// A curved tube up-framed (horns), N sides.
fn tube(out: &mut Vec<Face>, spine: &[[f64; 4]], n: usize) {
    let t = tangents(spine);
    let rings: Vec<Vec<V>> = spine
        .iter()
        .zip(&t)
        .map(|(pp, &[tx, ty, tz])| {
            let (mut ux, mut uy, mut uz) = (0.0, 1.0, 0.0);
            let d = ux * tx + uy * ty + uz * tz;
            ux -= d * tx;
            uy -= d * ty;
            uz -= d * tz;
            let [ux, uy, uz] = unit([ux, uy, uz]);
            let (bx, by, bz) = (ty * uz - tz * uy, tz * ux - tx * uz, tx * uy - ty * ux);
            (0..n)
                .map(|k| {
                    let ang = (k as f64 / n as f64) * 2.0 * PI;
                    let (c, sn) = (v8math::cos(ang) * pp[3], v8math::sin(ang) * pp[3]);
                    [pp[0] + c * ux + sn * bx, pp[1] + c * uy + sn * by, pp[2] + c * uz + sn * bz]
                })
                .collect()
        })
        .collect();
    for i in 0..rings.len() - 1 {
        for k in 0..n {
            let j = (k + 1) % n;
            quad(out, rings[i][k], rings[i][j], rings[i + 1][j], rings[i + 1][k]);
        }
    }
}

/// An x-y ellipse ring at depth z (the muzzle and snout rings).
fn xy_ring(n: usize, y: f64, z: f64, rx: f64, ry: f64) -> Vec<V> {
    (0..n)
        .map(|k| {
            let a = (k as f64 / n as f64) * 2.0 * PI;
            [v8math::cos(a) * rx, y + v8math::sin(a) * ry, z]
        })
        .collect()
}

fn ring_strip(out: &mut Vec<Face>, rows: &[Vec<V>], n: usize) {
    for i in 0..rows.len() - 1 {
        for k in 0..n {
            let j = (k + 1) % n;
            quad(out, rows[i][k], rows[i][j], rows[i + 1][j], rows[i + 1][k]);
        }
    }
}

fn elf_ears(f: &mut Vec<Face>) {
    for sx in [-1.0, 1.0] {
        let spine = [
            [0.086, 1.836, 0.006, 0.028],
            [0.116, 1.874, -0.01, 0.034],
            [0.15, 1.912, -0.03, 0.036],
            [0.17, 1.95, -0.058, 0.03],
            [0.178, 1.984, -0.088, 0.018],
            [0.176, 2.008, -0.112, 0.006],
        ];
        let s: Vec<[V; 4]> = spine
            .iter()
            .map(|&[o, y, z, w]| {
                let (x, c_in) = (sx * o, sx * (o - 0.028));
                [[x, y, z + w], [c_in, y, z + w * 0.45], [c_in, y, z - w * 0.45], [x, y, z - w]]
            })
            .collect();
        for k in 0..s.len() - 1 {
            for j in 0..3 {
                quad(f, s[k][j], s[k][j + 1], s[k + 1][j + 1], s[k + 1][j]);
            }
        }
        for k in 0..s.len() - 1 {
            quad(f, s[k][0], s[k][3], s[k + 1][3], s[k + 1][0]);
        }
        let b = s[0];
        quad(f, [sx * 0.07, 1.858, 0.03], b[0], b[3], [sx * 0.07, 1.82, -0.03]);
    }
}

fn khajiit_head(f: &mut Vec<Face>) {
    const FZ: f64 = 0.176;
    let mrows = [
        xy_ring(10, 1.826, 0.096, 0.078, 0.044),
        xy_ring(10, 1.82, 0.114, 0.066, 0.038),
        xy_ring(10, 1.814, 0.126, 0.05, 0.03),
        xy_ring(10, 1.808, 0.134, 0.03, 0.021),
        xy_ring(10, 1.803, 0.138, 0.014, 0.011),
    ];
    ring_strip(f, &mrows, 10);
    let tip_c = [0.0, 1.806, 0.184];
    for k in 0..10 {
        let j = (k + 1) % 10;
        quad(f, tip_c, mrows[4][j], mrows[4][k], mrows[4][k]);
    }
    let (ny, nz, nw) = (1.826, 0.134, 0.016);
    let nb = [0.0, ny - 0.02, nz + 0.008];
    quad(f, [-nw, ny, nz], [nw, ny, nz], nb, nb);
    for sx in [-1.0, 1.0] {
        let fb = [sx * 0.042, 1.972, 0.034];
        let bb = [sx * 0.086, 1.958, -0.058];
        let midb = [sx * 0.06, 1.95, -0.012];
        let tip = [sx * 0.108, 2.088, -0.03];
        quad(f, fb, tip, midb, midb);
        quad(f, midb, tip, bb, bb);
        quad(f, bb, tip, fb, fb);
        quad(f, fb, midb, bb, bb);
    }
    {
        let (by, bz, bw) = (1.898, 0.126, 0.086);
        quad(f, [-bw, by, bz], [bw, by, bz], [bw * 0.86, by - 0.02, bz + 0.02], [-bw * 0.86, by - 0.02, bz + 0.02]);
        quad(
            f,
            [-bw * 0.86, by - 0.02, bz + 0.02],
            [bw * 0.86, by - 0.02, bz + 0.02],
            [bw * 0.7, by - 0.03, bz - 0.02],
            [-bw * 0.7, by - 0.03, bz - 0.02],
        );
    }
    for sx in [-1.0, 1.0] {
        for i in 0..3 {
            let i = i as f64;
            let (y0, rx, z0) = (1.77 - i * 0.028, sx * (0.086 - i * 0.004), 0.052 - i * 0.014);
            let tip = [sx * (0.128 + i * 0.006), y0 - 0.034, z0 - 0.03];
            let low = [rx, y0 - 0.018, z0 - 0.006];
            quad(f, [rx, y0 + 0.018, z0], tip, low, low);
        }
    }
    for sx in [-1.0, 1.0] {
        for i in 0..3 {
            let i = i as f64;
            let (y0, th) = (1.822 - i * 0.016, 0.0022);
            let root = [sx * 0.052, y0, FZ - 0.03];
            let tip = [sx * (0.15 + i * 0.024), y0 - 0.006 - i * 0.01, FZ - 0.07 - i * 0.026];
            quad(f, [root[0], root[1] + th, root[2]], tip, tip, [root[0], root[1] - th, root[2]]);
        }
    }
}

fn argonian_head(f: &mut Vec<Face>) {
    const PROF: [[f64; 3]; 6] = [
        [1.82, 0.045, 0.046],
        [1.78, 0.082, 0.09],
        [1.72, 0.1, 0.115],
        [1.66, 0.108, 0.125],
        [1.62, 0.102, 0.125],
        [1.56, 0.082, 0.11],
    ];
    let interp = |cy: f64| {
        for w in PROF.windows(2) {
            let (a, b) = (w[0], w[1]);
            if cy <= a[0] && cy >= b[0] {
                let t = (cy - a[0]) / (b[0] - a[0]);
                return [a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
            }
        }
        if cy > PROF[0][0] {
            [PROF[0][1], PROF[0][2]]
        } else {
            [PROF[5][1], PROF[5][2]]
        }
    };
    let scale = |f: &mut Vec<Face>, x: f64, cy: f64, z: f64, nx: f64, nz: f64, r: f64| {
        let py = cy / 0.9;
        let (tx, tz) = (nz, -nx);
        let bp = |dt: f64, dv: f64| [x + tx * dt, py + dv, z + tz * dt];
        let apex = [x + nx * 0.016, py, z + nz * 0.016];
        let (a1, a2, a3, a4) = (bp(-r, -r), bp(r, -r), bp(r, r), bp(-r, r));
        quad(f, a1, a2, apex, apex);
        quad(f, a2, a3, apex, apex);
        quad(f, a3, a4, apex, apex);
        quad(f, a4, a1, apex, apex);
    };
    let mut rowi = 0u32;
    let mut cy = 1.59;
    while cy <= 1.795 {
        let [rx, fz] = interp(cy);
        let off = (rowi % 2) as f64 * 0.5;
        let mut step = -3.0 + off;
        while step <= 3.0 {
            let a: f64 = step * 0.4;
            if a.abs() <= 1.3 {
                let sxx = v8math::sin(a);
                let (x, z) = (rx * sxx * 0.97, fz * v8math::cos(a) * 0.98);
                let nl = dfo_mw::jsmath::hypot(&[sxx, v8math::cos(a)]);
                let nl = if nl == 0.0 { 1.0 } else { nl };
                scale(f, x, cy, z, sxx / nl, v8math::cos(a) / nl, 0.013);
            }
            step += 1.0;
        }
        cy += 0.032;
        rowi += 1;
    }
    let sn = [
        xy_ring(8, 1.816, 0.104, 0.066, 0.048),
        xy_ring(8, 1.808, 0.124, 0.054, 0.038),
        xy_ring(8, 1.8, 0.138, 0.042, 0.028),
        xy_ring(8, 1.794, 0.148, 0.028, 0.018),
        xy_ring(8, 1.79, 0.152, 0.014, 0.01),
    ];
    ring_strip(f, &sn, 8);
    let tc = [0.0, 1.79, 0.154];
    for k in 0..8 {
        let j = (k + 1) % 8;
        quad(f, tc, sn[4][j], sn[4][k], sn[4][k]);
    }
    for sxn in [-1.0, 1.0] {
        let nx2 = sxn * 0.016;
        quad(
            f,
            [nx2 - 0.006, 1.812, 0.146],
            [nx2 + 0.006, 1.812, 0.146],
            [nx2 + 0.004, 1.8, 0.15],
            [nx2 - 0.004, 1.8, 0.15],
        );
    }
    for sx in [-1.0, 1.0] {
        tube(
            f,
            &[
                [sx * 0.066, 1.892, 0.0, 0.036],
                [sx * 0.088, 1.922, -0.058, 0.029],
                [sx * 0.092, 1.93, -0.124, 0.021],
                [sx * 0.08, 1.918, -0.186, 0.012],
                [sx * 0.062, 1.894, -0.238, 0.005],
            ],
            6,
        );
    }
    for i in 0..7 {
        let t = i as f64 / 6.0;
        let (y, z, h, w) = (2.035 - t * 0.34, 0.0 - t * 0.14, 0.075 - t * 0.03, 0.02 - t * 0.008);
        let top = [0.0, y + h, z - 0.055];
        quad(f, [-w, y, z], [w, y, z], top, top);
        quad(f, [w, y, z], top, [-w, y, z], [-w, y, z]);
    }
    for i in 0..5 {
        let sx = ((i as f64 - 2.0) / 2.0) * 0.096;
        let (y, z, w, h) = (1.878, 0.126, 0.022, 0.018);
        quad(
            f,
            [sx - w, y - h * 0.5, z - 0.01],
            [sx + w, y - h * 0.5, z - 0.01],
            [sx + w * 0.5, y + h * 0.5, z + 0.02],
            [sx - w * 0.5, y + h * 0.5, z + 0.02],
        );
        quad(
            f,
            [sx - w * 0.5, y + h * 0.5, z + 0.02],
            [sx + w * 0.5, y + h * 0.5, z + 0.02],
            [sx, y + h, z - 0.005],
            [sx, y + h, z - 0.005],
        );
    }
    for i in 0..3 {
        let i = i as f64;
        let (y, z, w, h) = (1.858 - i * 0.026, 0.116 + i * 0.012, 0.012, 0.02);
        let tip = [0.0, y + h * 0.4, z + 0.03];
        quad(f, [-w, y, z], [w, y, z], tip, tip);
    }
    for sx in [-1.0, 1.0] {
        let inner = [[sx * 0.092, 1.836, -0.044], [sx * 0.086, 1.768, -0.082], [sx * 0.074, 1.704, -0.104]];
        let outer = [[sx * 0.118, 1.844, -0.108], [sx * 0.126, 1.768, -0.14], [sx * 0.114, 1.704, -0.166]];
        for i in 0..2 {
            quad(f, inner[i], outer[i], outer[i + 1], inner[i + 1]);
        }
    }
}

/// src/characters/pieces/hair.js buildHair: `race` is Human, Elf, Khajiit or Argonian; `skin` shades the race features (the hair ramp
/// when None); `style` is short, buzz, medium, long, ponytail, topknot, mohawk or bald (any other is short).
pub fn build_hair(ramp: &[Rgb], race: &str, skin: Option<&[Rgb]>, style: &str) -> Vec<Face> {
    let mut faces = Vec::new();
    let has_hair = race == "Human" || race == "Elf";
    if has_hair && style != "bald" {
        match style {
            "buzz" => hair_cap(&mut faces, 1.8, -0.02),
            "medium" => hair_cap(&mut faces, 1.64, 0.006),
            "long" => hair_cap(&mut faces, 1.47, 0.012),
            "ponytail" => {
                hair_cap(&mut faces, 1.76, 0.0);
                strand(
                    &mut faces,
                    &[
                        [0.0, 1.86, -0.15, 0.03],
                        [0.0, 1.8, -0.21, 0.032],
                        [0.0, 1.7, -0.25, 0.03],
                        [0.0, 1.58, -0.256, 0.026],
                        [0.0, 1.47, -0.236, 0.02],
                        [0.0, 1.39, -0.2, 0.01],
                    ],
                );
            }
            "topknot" => {
                hair_cap(&mut faces, 1.78, 0.0);
                strand(
                    &mut faces,
                    &[
                        [0.0, 2.055, -0.01, 0.03],
                        [0.0, 2.11, -0.01, 0.044],
                        [0.0, 2.15, -0.012, 0.036],
                        [0.0, 2.168, -0.014, 0.014],
                    ],
                );
            }
            "mohawk" => {
                let cr = [[1.905, 0.15], [1.995, 0.09], [2.055, 0.0], [2.045, -0.09], [1.965, -0.165]];
                for w in cr.windows(2) {
                    let ([y0, z0], [y1, z1]) = (w[0], w[1]);
                    let (h0, h1, w) = (0.075, 0.075, 0.02);
                    quad(&mut faces, [-w, y0, z0], [w, y0, z0], [w, y0 + h0, z0], [-w, y0 + h0, z0]);
                    quad(&mut faces, [-w, y0, z0], [-w, y0 + h0, z0], [-w, y1 + h1, z1], [-w, y1, z1]);
                    quad(&mut faces, [w, y0, z0], [w, y1, z1], [w, y1 + h1, z1], [w, y0 + h0, z0]);
                    quad(&mut faces, [-w, y0 + h0, z0], [w, y0 + h0, z0], [w, y1 + h1, z1], [-w, y1 + h1, z1]);
                }
            }
            _ => hair_cap(&mut faces, 1.74, 0.0),
        }
    }
    shade_piece(&mut faces, ramp, 0.1, 0.2);
    let mut flesh = Vec::new();
    match race {
        "Elf" => elf_ears(&mut flesh),
        "Khajiit" => khajiit_head(&mut flesh),
        "Argonian" => argonian_head(&mut flesh),
        _ => {}
    }
    if !flesh.is_empty() {
        shade_piece(&mut flesh, skin.unwrap_or(ramp), 0.1, 0.2);
        faces.extend(flesh);
    }
    compress(&mut faces);
    faces
}
