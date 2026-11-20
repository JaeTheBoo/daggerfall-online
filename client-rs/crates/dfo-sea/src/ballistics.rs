//! Where a round shot goes, and what it meets (`src/systems/naval/navalBallistics.js`). A shot is a point under gravity
//! alone, so its flight is a closed form of its launch: the shooter and every receiver fly the same balls from a
//! volley's word. Bit for bit with the JS.

use dfo_motor::jsmath::{cos, hypot, sin, sqrt};

use crate::js::{atan, Mulberry32};

/// Unity's gravity, the world's metres.
pub const SHOT_GRAVITY: f64 = 9.81;
/// A degree in radians, as the JS computes it.
pub const DEG: f64 = std::f64::consts::PI / 180.0;

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// The launch velocity of a gun laid `elevation` above the horizontal along `dir`, the deck's `carry` added.
pub fn launch_velocity(dir: [f64; 3], elevation: f64, speed: f64, carry: Option<[f64; 3]>) -> [f64; 3] {
    let l = hypot(&[dir[0], dir[2]]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    let c = (cos(elevation) * speed) / l;
    let s = sin(elevation) * speed;
    let k = carry.unwrap_or([0.0; 3]);
    [dir[0] * c + k[0], s + k[1], dir[2] * c + k[2]]
}

/// Where a shot launched from `p0` at `v0` stands `t` seconds on.
pub fn shot_position(p0: [f64; 3], v0: [f64; 3], t: f64, g: f64) -> [f64; 3] {
    [p0[0] + v0[0] * t, p0[1] + v0[1] * t - 0.5 * g * t * t, p0[2] + v0[2] * t]
}

/// Its velocity then.
pub fn shot_velocity(v0: [f64; 3], t: f64, g: f64) -> [f64; 3] {
    [v0[0], v0[1] - g * t, v0[2]]
}

/// When a shot from `y0` rising at `vy` comes down through `h`, or `None`.
pub fn time_to_height(y0: f64, vy: f64, h: f64, g: f64) -> Option<f64> {
    let d = vy * vy + 2.0 * g * (y0 - h);
    if d < 0.0 {
        return None;
    }
    let t = (vy + sqrt(d)) / g;
    (t >= 0.0).then_some(t)
}

/// Where and when a launch comes down through the sea at `h`.
pub fn landing(p0: [f64; 3], v0: [f64; 3], h: f64, g: f64) -> Option<(f64, [f64; 3])> {
    time_to_height(p0[1], v0[1], h, g).map(|t| (t, shot_position(p0, v0, t, g)))
}

/// The distance a gun `dy` over the sea throws at `elevation` and `speed`.
pub fn range_at(elevation: f64, speed: f64, dy: f64, g: f64) -> f64 {
    match time_to_height(dy, sin(elevation) * speed, 0.0, g) {
        None => 0.0,
        Some(t) => cos(elevation) * speed * t,
    }
}

/// The low-arc elevation that lands a shot `range` out, clamped to the carriage's `[lo, hi]`.
pub fn elevation_for_range(range: f64, speed: f64, dy: f64, lo: f64, hi: f64, g: f64) -> f64 {
    if !(range > 0.0) {
        return lo;
    }
    let v2 = speed * speed;
    let disc = v2 * v2 - g * (g * range * range - 2.0 * dy * v2);
    if disc < 0.0 {
        return hi;
    }
    clamp(atan((v2 - sqrt(disc)) / (g * range)), lo, hi)
}

/// The farthest a gun throws within its carriage.
pub fn max_range(speed: f64, dy: f64, hi: f64, g: f64) -> f64 {
    range_at(dfo_motor::jsmath::min(hi, 45.0 * DEG), speed, dy, g)
}

/// `n` points along a launch's arc, evenly in time from the muzzle to the sea at `h`.
pub fn arc_points(p0: [f64; 3], v0: [f64; 3], h: f64, n: f64, g: f64) -> Vec<[f64; 3]> {
    let end = time_to_height(p0[1], v0[1], h, g).unwrap_or(1.0);
    let k = (crate::js::to_int32(n)).max(2) as usize;
    (0..k).map(|i| shot_position(p0, v0, end * (i as f64 / (k - 1) as f64), g)).collect()
}

/// `n` points along a barrel's fall from `p0` to `land`.
pub fn fall_arc(p0: [f64; 3], land: [f64; 3], n: f64) -> Vec<[f64; 3]> {
    let k = (crate::js::to_int32(n)).max(2) as usize;
    (0..k)
        .map(|i| {
            let s = i as f64 / (k - 1) as f64;
            [p0[0] + (land[0] - p0[0]) * s, p0[1] + (land[1] - p0[1]) * s * s, p0[2] + (land[2] - p0[2]) * s]
        })
        .collect()
}

/// An oriented box: centre, unit axes and half sizes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrientedBox {
    pub c: [f64; 3],
    pub ax: [f64; 3],
    pub ay: [f64; 3],
    pub az: [f64; 3],
    pub h: [f64; 3],
}

/// A local box (`center`, half `extent`) through a column-major world matrix.
pub fn oriented_box(m: &[f64; 16], center: [f64; 3], extent: [f64; 3]) -> OrientedBox {
    let col = |i: usize| [m[i * 4], m[i * 4 + 1], m[i * 4 + 2]];
    let (cx, cy, cz) = (col(0), col(1), col(2));
    let len = |v: [f64; 3]| {
        let l = hypot(&v);
        if l == 0.0 || l.is_nan() {
            1.0
        } else {
            l
        }
    };
    let (lx, ly, lz) = (len(cx), len(cy), len(cz));
    let c = [
        m[0] * center[0] + m[4] * center[1] + m[8] * center[2] + m[12],
        m[1] * center[0] + m[5] * center[1] + m[9] * center[2] + m[13],
        m[2] * center[0] + m[6] * center[1] + m[10] * center[2] + m[14],
    ];
    OrientedBox {
        c,
        ax: [cx[0] / lx, cx[1] / lx, cx[2] / lx],
        ay: [cy[0] / ly, cy[1] / ly, cy[2] / ly],
        az: [cz[0] / lz, cz[1] / lz, cz[2] / lz],
        h: [(extent[0] * lx).abs(), (extent[1] * ly).abs(), (extent[2] * lz).abs()],
    }
}

/// A world point in a box's own frame.
pub fn to_box_local(b: &OrientedBox, p: [f64; 3]) -> [f64; 3] {
    let d = [p[0] - b.c[0], p[1] - b.c[1], p[2] - b.c[2]];
    let dot = |a: [f64; 3]| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
    [dot(b.ax), dot(b.ay), dot(b.az)]
}

/// A segment's first entry into a box grown by `radius`: `(t, point, local)`, or `None`.
pub fn segment_box_entry(a: [f64; 3], b: [f64; 3], bx: &OrientedBox, radius: f64) -> Option<(f64, [f64; 3], [f64; 3])> {
    let la = to_box_local(bx, a);
    let lb = to_box_local(bx, b);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for i in 0..3 {
        let h = bx.h[i] + radius;
        let d = lb[i] - la[i];
        if d.abs() < 1e-9 {
            if la[i] < -h || la[i] > h {
                return None;
            }
            continue;
        }
        let mut u = (-h - la[i]) / d;
        let mut w = (h - la[i]) / d;
        if u > w {
            std::mem::swap(&mut u, &mut w);
        }
        if u > t0 {
            t0 = u;
        }
        if w < t1 {
            t1 = w;
        }
        if t0 > t1 {
            return None;
        }
    }
    let point = [a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0, a[2] + (b[2] - a[2]) * t0];
    let local = [la[0] + (lb[0] - la[0]) * t0, la[1] + (lb[1] - la[1]) * t0, la[2] + (lb[2] - la[2]) * t0];
    Some((t0, point, local))
}

/// A segment's crossing down through `h`: its fraction, or `None`.
pub fn segment_crosses_down(a: [f64; 3], b: [f64; 3], h: f64) -> Option<f64> {
    if !(a[1] >= h && b[1] < h) {
        return None;
    }
    Some((a[1] - h) / (a[1] - b[1]))
}

/// The volley's own draw: every client scatters one volley the same way from its seed.
pub fn volley_random(seed: f64) -> Mulberry32 {
    Mulberry32::new(crate::js::to_uint32(seed))
}

/// A lay bent by the gun's spread (two draws a turn, two a pitch, in that order).
pub fn scatter(
    dir: [f64; 3],
    elevation: f64,
    yaw_spread_deg: f64,
    pitch_spread_deg: f64,
    rand: &mut Mulberry32,
) -> ([f64; 3], f64) {
    let mut tri = || rand.next_f64() + rand.next_f64() - 1.0;
    let yaw = tri() * yaw_spread_deg * DEG;
    let (c, s) = (cos(yaw), sin(yaw));
    let d = [dir[0] * c + dir[2] * s, 0.0, -dir[0] * s + dir[2] * c];
    (d, elevation + tri() * pitch_spread_deg * DEG)
}

/// The unit horizontal of a vector, or `None` for a vertical one.
pub fn flat_unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let l = hypot(&[v[0], v[2]]);
    (l > 1e-9).then(|| [v[0] / l, 0.0, v[2] / l])
}

/// Where a ray meets the sea at `h` going down: `(distance, point)`, or `None`.
pub fn ray_sea_hit(o: [f64; 3], d: [f64; 3], h: f64) -> Option<(f64, [f64; 3])> {
    if !(d[1] < -1e-6) {
        return None;
    }
    let s = (h - o[1]) / d[1];
    if !(s >= 0.0) {
        return None;
    }
    Some((s, [o[0] + d[0] * s, o[1] + d[1] * s, o[2] + d[2] * s]))
}
