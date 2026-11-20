//! A range as the land rising (`src/world/peaks/massif.js`): the massif's own relief over the macro ground - spurs down
//! the fall line in the two oriented frames nearest it, a crest field with summits and saddles on the plateaus,
//! scaled in by the land's height. The JS does not wire it into the kernel yet; neither does this.
//!
//! The oriented frames and `orient` are `src/world/tamriel/tamrielLandforms.js`'s, the pieces the massif reads.

use crate::sampler::perlin_noise;

/// The dials: heights in kernel units (1.25 m), lengths in samples (6.4 m).
pub mod dials {
    pub const FOOT: f64 = 240.0;
    pub const CREST: f64 = 1500.0;
    pub const HIGH: f64 = 300.0;
    pub const ACROSS: f64 = 380.0;
    pub const STRETCH: f64 = 2.2;
    pub const SHARP: f64 = 0.05;
    pub const CREST_SCALE: f64 = 1100.0;
    pub const SADDLE_SCALE: f64 = 900.0;
    pub const SADDLE: f64 = 0.35;
    pub const FLANK: f64 = 0.06;
}
use dials::*;

/// The spurs' and the crest's means over the land and their gains.
pub const MASSIF_NORM_SPURS: [f64; 2] = [0.979, 1.6];
pub const MASSIF_NORM_CREST: [f64; 2] = [0.401, 2.68];

const ORIENT: usize = 6;
fn r3() -> f64 {
    3f64.sqrt() / 2.0
}
/// Each oriented frame's cosine and sine of its angle, and of twice it.
fn frame_c(k: usize) -> f64 {
    [1.0, r3(), 0.5, 0.0, -0.5, -r3()][k]
}
fn frame_s(k: usize) -> f64 {
    [0.0, 0.5, r3(), 1.0, r3(), 0.5][k]
}
fn frame_c2(k: usize) -> f64 {
    [1.0, 0.5, -0.5, -1.0, -0.5, 0.5][k]
}
fn frame_s2(k: usize) -> f64 {
    [0.0, r3(), r3(), 0.0, -r3(), -r3()][k]
}
/// Each frame's own offset into the noise.
pub const FRAME_OFF: [[f64; 2]; 6] = [[17.1, 3.9], [41.3, 77.2], [5.6, 29.4], [63.8, 12.7], [88.4, 54.1], [26.9, 95.3]];
/// The weaker frame's share of a pair under which it is not read.
const FRAME_QUIET: f64 = 0.12;

fn smooth01(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}
/// perlin's signed noise, the massif's default.
pub fn signed(x: f64, y: f64) -> f64 {
    2.0 * perlin_noise(x, y) - 1.0
}
fn soft_abs(x: f64, k: f64) -> f64 {
    (x * x + k * k).sqrt() - k
}

/// The two frames nearest a direction (its doubled angle's cosine and sine) and their weights: [k0, w0, k1, w1].
pub fn orient(c2: f64, s2: f64) -> (usize, f64, usize, f64) {
    let (mut best, mut bd) = (0, -2.0);
    for k in 0..ORIENT {
        let d = c2 * frame_c2(k) + s2 * frame_s2(k);
        if d > bd {
            bd = d;
            best = k;
        }
    }
    let (prev, next) = ((best + ORIENT - 1) % ORIENT, (best + 1) % ORIENT);
    let dp = c2 * frame_c2(prev) + s2 * frame_s2(prev);
    let dn = c2 * frame_c2(next) + s2 * frame_s2(next);
    let (other, od) = if dp > dn { (prev, dp) } else { (next, dn) };
    let a = smooth01((bd - 0.5) / 0.5);
    let b = smooth01((od - 0.5) / 0.5);
    let s = if a + b > 0.0 { a + b } else { 1.0 };
    let wb = b / s;
    let q = if wb > FRAME_QUIET { ((wb - FRAME_QUIET) / (0.5 - FRAME_QUIET)) * 0.5 } else { 0.0 };
    (best, 1.0 - q, other, q)
}

/// The massif's relief at a land `e` kernel units over the knee: the foothills' smoothstep.
pub fn massif_amp(e: f64) -> f64 {
    HIGH * smooth01((e - FOOT) / (CREST - FOOT))
}

fn spurs_in(k: usize, wx: f64, wy: f64, noise: &dyn Fn(f64, f64) -> f64) -> f64 {
    let (c, s, [ox, oy]) = (frame_c(k), frame_s(k), FRAME_OFF[k]);
    let u = (wx * c + wy * s) / STRETCH;
    let v = wy * c - wx * s;
    let a1 = 1.0 - soft_abs(noise(u / ACROSS + ox + 101.3, v / ACROSS + oy + 7.9), SHARP);
    let a = a1 * a1;
    let b1 = 1.0 - soft_abs(noise(u / (ACROSS * 0.42) + oy + 3.1, v / (ACROSS * 0.42) + ox + 55.7), 0.09);
    let b = b1 * b1;
    a + 0.5 * a * b
}

fn crest_field(wx: f64, wy: f64, noise: &dyn Fn(f64, f64) -> f64) -> f64 {
    let a1 = 1.0 - soft_abs(noise(wx / CREST_SCALE + 13.7, wy / CREST_SCALE + 71.1), 0.03);
    let a = a1 * a1 * a1;
    let m = 0.5 + 0.5 * noise(wx / SADDLE_SCALE + 47.3, wy / SADDLE_SCALE + 2.9);
    a * (SADDLE + (1.0 - SADDLE) * m)
}

/// The massif's shape at world sample (wx, wy), about -1..1: the spurs in the frames nearest the fall line (`c2`, `s2`
/// its doubled angle's cosine and sine), blended with the crest by the macro's `grade`.
pub fn massif_shape(wx: f64, wy: f64, c2: f64, s2: f64, grade: f64, noise: &dyn Fn(f64, f64) -> f64) -> f64 {
    let flank = smooth01((grade - FLANK * 0.5) / FLANK);
    let mut out = 0.0;
    if flank > 0.0 {
        let (k0, w0, k1, w1) = orient(c2, s2);
        let mut sp = w0 * spurs_in(k0, wx, wy, noise);
        if w1 > 0.0 {
            sp += w1 * spurs_in(k1, wx, wy, noise);
        }
        out += flank * (sp - MASSIF_NORM_SPURS[0]) * MASSIF_NORM_SPURS[1];
    }
    if flank < 1.0 {
        out += (1.0 - flank) * (crest_field(wx, wy, noise) - MASSIF_NORM_CREST[0]) * MASSIF_NORM_CREST[1];
    }
    out
}

/// The massif's relief at world sample (wx, wy), kernel units: its shape times its amplitude at the land's height.
#[allow(clippy::too_many_arguments)]
pub fn massif_at(wx: f64, wy: f64, c2: f64, s2: f64, grade: f64, e: f64, noise: &dyn Fn(f64, f64) -> f64) -> f64 {
    let amp = massif_amp(e);
    if amp > 0.0 {
        amp * massif_shape(wx, wy, c2, s2, grade, noise)
    } else {
        0.0
    }
}
