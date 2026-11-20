//! A Volley's fall: where each shaft starts, lands and when it goes (`src/combat/technique/volleyFall.js`). The game
//! server flies the same shafts, so one rule makes both.

use super::roster::Technique;
use super::world::{ray_hit, World};
use dfo_motor::jsmath;

/// `n` points spread evenly over a disc of `radius` about `centre` (a sunflower's spiral), turned by `turn` (0..1).
pub fn volley_points(centre: [f64; 3], radius: f64, n: usize, turn: f64) -> Vec<[f64; 3]> {
    let golden = std::f64::consts::PI * (3.0 - jsmath::sqrt(5.0));
    (0..n)
        .map(|i| {
            let ring = radius * jsmath::sqrt((i as f64 + 0.5) / n as f64);
            let angle = i as f64 * golden + turn * std::f64::consts::PI * 2.0;
            [centre[0] + jsmath::cos(angle) * ring, centre[1], centre[2] + jsmath::sin(angle) * ring]
        })
        .collect()
}

/// When the shaft at `place` of `n` goes, in seconds after the loose (volleyShaftAt).
pub fn volley_shaft_at(delay: f64, spread: f64, place: usize, n: usize) -> f64 {
    delay + if n > 1 { (spread * place as f64) / (n - 1) as f64 } else { 0.0 }
}

/// One falling shaft: its seconds after the loose, where it starts, its unit way and where it lands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shaft {
    pub at: f64,
    pub from: [f64; 3],
    pub dir: [f64; 3],
    pub to: [f64; 3],
}

/// The fall: the height the shafts start from and each shaft.
#[derive(Debug, Clone, PartialEq)]
pub struct Fall {
    pub height: f64,
    pub shafts: Vec<Shaft>,
}

/// A rain technique's `n` shafts on `centre`, turned by `turn`, for an archer at `feet` (volleyShafts). They fall from
/// the technique's height in the open and from under the ceiling indoors, each pulled short of a beam over its point.
pub fn volley_shafts<W: World + ?Sized>(
    tech: &Technique,
    centre: [f64; 3],
    feet: [f64; 3],
    n: usize,
    turn: f64,
    w: &W,
) -> Fall {
    let tech_height = tech.height.unwrap_or(f64::NAN);
    let mut height = tech_height;
    let up = w.raycast([centre[0], centre[1] + 0.3, centre[2]], [0.0, 1.0, 0.0], tech_height);
    if up.is_finite() {
        height = dfo_sheet::js::max(1.6, up + 0.3 - 0.4);
    }
    let flat = jsmath::hypot2(feet[0] - centre[0], feet[2] - centre[2]);
    let to_me = if flat > 1e-6 { [(feet[0] - centre[0]) / flat, (feet[2] - centre[2]) / flat] } else { [0.0, 0.0] };
    let norm = |v: [f64; 3]| {
        let l = jsmath::hypot3(v[0], v[1], v[2]);
        if l == 0.0 || l.is_nan() {
            1.0
        } else {
            l
        }
    };
    let shafts = volley_points(centre, tech.radius.unwrap_or(f64::NAN), n, turn)
        .into_iter()
        .enumerate()
        .map(|(i, point)| {
            let mut from =
                [point[0] + to_me[0] * height * 0.25, centre[1] + height, point[2] + to_me[1] * height * 0.25];
            let base = [point[0], point[1] + 0.3, point[2]];
            let back = [from[0] - base[0], from[1] - base[1], from[2] - base[2]];
            let back_len = norm(back);
            let backward = [back[0] / back_len, back[1] / back_len, back[2] / back_len];
            let blocked = ray_hit(base, backward, back_len, w);
            if blocked.is_finite() {
                let s = dfo_sheet::js::max(0.6, blocked - 0.4);
                from = [base[0] + backward[0] * s, base[1] + backward[1] * s, base[2] + backward[2] * s];
            }
            let drop = [point[0] - from[0], point[1] - from[1], point[2] - from[2]];
            let drop_len = norm(drop);
            Shaft {
                at: volley_shaft_at(tech.delay.unwrap_or(f64::NAN), tech.spread.unwrap_or(f64::NAN), i, n),
                from,
                dir: [drop[0] / drop_len, drop[1] / drop_len, drop[2] / drop_len],
                to: point,
            }
        })
        .collect();
    Fall { height, shafts }
}
