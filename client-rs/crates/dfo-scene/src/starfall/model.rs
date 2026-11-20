//! starModel.js: the fallen star's crater and stone, on the gate's own faces and under the star's own art. The land is
//! never cut: the floor drapes the land's heights, a rim of thrown earth rises round it, stones lie on the rim, and the
//! glass shards stand at the heart with the coven's thread wound about them and running up into the dark.
//! The star's own frame: x east, z north from its heart, y up from the ground there.

use super::art::{STAR_ARCHIVE, STAR_EARTH_RECORD, STAR_GLASS_RECORD, STAR_RIM_RECORD, STAR_THREAD_RECORD};
use crate::makers::js::{cos, hypot, sin, PI};
use crate::mesh::ModelMesh;
use crate::sd::{cross, sub, Faces, Uv, V3};

pub const STAR_CRATER_R: f64 = 7.0;
pub const STAR_RIM_OUT: f64 = 2.6;
pub const STAR_RIM_H: f64 = 1.1;
pub const STAR_FLOOR_LIFT: f64 = 0.05;
pub const STAR_FLOOR_RINGS: usize = 10;
pub const STAR_FLOOR_SEGS: usize = 40;
pub const STAR_FLOOR_REACH: f64 = 0.5;
pub const STAR_STONE_H: f64 = 2.5;
pub const STAR_STONE_SINK: f64 = 0.9;
pub const STAR_SHARDS: usize = 6;
pub const STAR_SHARD_R: f64 = 0.9;
pub const STAR_RIM_STONES: usize = 9;
pub const STAR_THREADS: usize = 3;
pub const STAR_THREAD_TURNS: f64 = 1.5;
pub const STAR_THREAD_H: f64 = 90.0;
pub const STAR_THREAD_W: f64 = 0.05;
/// The grass none grows on: the crater and its rim.
pub const STAR_BARE_R: f64 = STAR_CRATER_R + STAR_RIM_OUT;

/// starfallLaw.js STAR_SALT.
const STAR_SALT: u32 = 0x5741;

/// gateLaw.js gateHash over 32-bit words.
fn gate_hash(ns: &[u32]) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for &n in ns {
        h ^= n;
        h = h.wrapping_mul(0x01000193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b3c6d);
        h ^= h >> 12;
    }
    h
}

/// starfallLaw.js starRoll (`>>> 0` of a JS number: the night and star are whole numbers here).
pub fn star_roll(n: i64, k: i64, j: i64) -> u32 {
    gate_hash(&[STAR_SALT, n as u32, k as u32, j as u32])
}

fn u(n: i64, k: i64, j: i64) -> f64 {
    star_roll(n, k, 900 + j) as f64 / 4294967296.0
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// A triangle wound so its face looks away from `centre`.
#[allow(clippy::too_many_arguments)]
fn outward(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, centre: V3, ua: Uv, ub: Uv, uc: Uv) {
    let mid = [
        (a[0] + b[0] + c[0]) / 3.0 - centre[0],
        (a[1] + b[1] + c[1]) / 3.0 - centre[1],
        (a[2] + b[2] + c[2]) / 3.0 - centre[2],
    ];
    if dot(cross(sub(b, a), sub(c, a)), mid) >= 0.0 {
        f.tri(rec, a, b, c, ua, ub, uc);
    } else {
        f.tri(rec, a, c, b, ua, uc, ub);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shard {
    pub base: [f64; 2],
    pub lean: [f64; 2],
    pub h: f64,
    pub w: f64,
    pub sides: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RimStone {
    pub x: f64,
    pub z: f64,
    pub s: f64,
}

/// starLayout: the shards (the heart's first), the rim's stones and each thread strand's starting bearing `a0`.
#[derive(Clone, Debug, PartialEq)]
pub struct StarLayout {
    pub shards: Vec<Shard>,
    pub stones: Vec<RimStone>,
    pub threads: Vec<f64>,
}

/// starModel.js starLayout: where the star's parts stand, from its own rolls.
pub fn star_layout(n: i64, k: i64) -> StarLayout {
    let mut shards = vec![Shard { base: [0.0, 0.0], lean: [0.0, 0.0], h: STAR_STONE_H, w: 0.55, sides: 6 }];
    for i in 1..STAR_SHARDS as i64 {
        let a = ((i - 1) as f64 / (STAR_SHARDS - 1) as f64) * 2.0 * PI + u(n, k, i) * 0.8;
        let r = STAR_SHARD_R * (0.7 + 0.5 * u(n, k, 10 + i));
        let lean = 0.35 + 0.45 * u(n, k, 20 + i);
        shards.push(Shard {
            base: [sin(a) * r, cos(a) * r],
            lean: [sin(a) * lean, cos(a) * lean],
            h: STAR_STONE_H * (0.35 + 0.35 * u(n, k, 30 + i)),
            w: 0.22 + 0.18 * u(n, k, 40 + i),
            sides: 5,
        });
    }
    let stones = (0..STAR_RIM_STONES as i64)
        .map(|i| {
            let a = (i as f64 / STAR_RIM_STONES as f64) * 2.0 * PI + u(n, k, 50 + i) * 0.5;
            let r = STAR_CRATER_R + (u(n, k, 60 + i) - 0.3) * STAR_RIM_OUT;
            RimStone { x: sin(a) * r, z: cos(a) * r, s: 0.3 + 0.45 * u(n, k, 70 + i) }
        })
        .collect();
    let threads =
        (0..STAR_THREADS as i64).map(|i| (i as f64 / STAR_THREADS as f64) * 2.0 * PI + u(n, k, 80 + i)).collect();
    StarLayout { shards, stones, threads }
}

/// starModel.js rimAt: the rim's height over the ground at `r` from the heart.
pub fn rim_at(r: f64) -> f64 {
    let foot = STAR_CRATER_R * 0.55;
    let out = STAR_CRATER_R + STAR_RIM_OUT;
    if r <= foot || r >= out {
        return 0.0;
    }
    if r <= STAR_CRATER_R {
        let t = (r - foot) / (STAR_CRATER_R - foot);
        return STAR_RIM_H * t * t * (3.0 - 2.0 * t);
    }
    let t = (out - r) / STAR_RIM_OUT;
    STAR_RIM_H * t * t
}

/// buildStarModel's parts (the JS's defaults: all, the plain glass).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StarParts {
    pub ground: bool,
    pub stone: bool,
    pub thread: bool,
    pub glass: u32,
}

impl Default for StarParts {
    fn default() -> Self {
        Self { ground: true, stone: true, thread: true, glass: STAR_GLASS_RECORD }
    }
}

/// starModel.js buildStarModel: the star's mesh in its own frame. `height_at(x, z)` is the ground over the heart's
/// (a non-finite answer reads as 0).
pub fn build_star_model(n: i64, k: i64, height_at: &dyn Fn(f64, f64) -> f64, parts: StarParts) -> ModelMesh {
    let h = |x: f64, z: f64| {
        let v = height_at(x, z);
        if v.is_finite() {
            v
        } else {
            0.0
        }
    };
    let mut f = Faces::new();
    let l = star_layout(n, k);
    if parts.ground {
        let kk = STAR_FLOOR_REACH;
        let d = kk * std::f64::consts::FRAC_1_SQRT_2;
        let out = STAR_CRATER_R + STAR_RIM_OUT;
        let ride = |x: f64, z: f64| {
            [
                h(x + kk, z),
                h(x - kk, z),
                h(x, z + kk),
                h(x, z - kk),
                h(x + d, z + d),
                h(x - d, z + d),
                h(x + d, z - d),
                h(x - d, z - d),
            ]
            .into_iter()
            .fold(h(x, z), f64::max)
        };
        let rings = STAR_FLOOR_RINGS + 6;
        let segs = STAR_FLOOR_SEGS;
        let radius = |ri: usize| {
            if ri <= STAR_FLOOR_RINGS {
                (ri as f64 / STAR_FLOOR_RINGS as f64) * STAR_CRATER_R
            } else {
                STAR_CRATER_R + ((ri - STAR_FLOOR_RINGS) as f64 / (rings - STAR_FLOOR_RINGS) as f64) * STAR_RIM_OUT
            }
        };
        let grid: Vec<Vec<(V3, Uv)>> = (0..=rings)
            .map(|ri| {
                let r = out.min(radius(ri));
                (0..=segs)
                    .map(|si| {
                        let a = (si as f64 / segs as f64) * 2.0 * PI;
                        let (x, z) = (sin(a) * r, cos(a) * r);
                        ([x, ride(x, z) + STAR_FLOOR_LIFT + rim_at(r), z], [x / 4.0, z / 4.0])
                    })
                    .collect()
            })
            .collect();
        for ri in 0..rings {
            let rec = if radius(ri + 1) <= STAR_CRATER_R * 0.8 { STAR_EARTH_RECORD } else { STAR_RIM_RECORD };
            for si in 0..segs {
                let (a, b, c, dd) = (grid[ri][si], grid[ri][si + 1], grid[ri + 1][si + 1], grid[ri + 1][si]);
                if ri == 0 {
                    f.tri(rec, a.0, dd.0, c.0, a.1, dd.1, c.1);
                } else {
                    f.quad(rec, a.0, dd.0, c.0, b.0, a.1, dd.1, c.1, b.1);
                }
            }
        }
        // Each stone sinks from the lowest earth under its base, so one on the rim's outer slope never hangs.
        let earth = |x: f64, z: f64| h(x, z) + rim_at(hypot(&[x, z]));
        for s in &l.stones {
            let base: Vec<[f64; 2]> = (0..5)
                .map(|j| {
                    let a = (j as f64 / 5.0) * 2.0 * PI + s.s;
                    [s.x + sin(a) * s.s, s.z + cos(a) * s.s]
                })
                .collect();
            let y0 = base.iter().map(|&[x, z]| earth(x, z)).fold(f64::INFINITY, f64::min) - s.s * 0.4;
            let top = [s.x, earth(s.x, s.z) + s.s * 0.7, s.z];
            let c = [s.x, (y0 + top[1]) / 2.0, s.z];
            let ring: Vec<V3> = base.iter().map(|&[x, z]| [x, y0, z]).collect();
            for j in 0..5 {
                outward(
                    &mut f,
                    STAR_RIM_RECORD,
                    ring[j],
                    ring[(j + 1) % 5],
                    top,
                    c,
                    [0.0, 0.0],
                    [1.0, 0.0],
                    [0.5, 1.0],
                );
            }
        }
    }
    if parts.stone {
        for s in &l.shards {
            let (bx, bz) = (s.base[0], s.base[1]);
            let gy = h(bx, bz);
            let (bottom, waist, tip_y) = (gy - STAR_STONE_SINK, gy + s.h * 0.62, gy + s.h);
            let at = |t: f64| [bx + s.lean[0] * t, bz + s.lean[1] * t];
            let ring = |y: f64, t: f64, w: f64, twist: f64| -> Vec<V3> {
                (0..s.sides)
                    .map(|j| {
                        let a = (j as f64 / s.sides as f64) * 2.0 * PI + twist;
                        let [cx, cz] = at(t);
                        [cx + sin(a) * w, y, cz + cos(a) * w]
                    })
                    .collect()
            };
            let lo = ring(bottom, 0.0, s.w, 0.0);
            let mid = ring(waist, 0.62, s.w * 0.78, 0.4);
            let [tx, tz] = at(1.0);
            let tip = [tx, tip_y, tz];
            let centre = [(bx + tx) / 2.0, (bottom + tip_y) / 2.0, (bz + tz) / 2.0];
            for j in 0..s.sides {
                let j1 = (j + 1) % s.sides;
                let (v0, v1) = (j as f64 / s.sides as f64, (j + 1) as f64 / s.sides as f64);
                let g = parts.glass;
                outward(&mut f, g, lo[j], lo[j1], mid[j1], centre, [v0, 0.0], [v1, 0.0], [v1, 0.62]);
                outward(&mut f, g, lo[j], mid[j1], mid[j], centre, [v0, 0.0], [v1, 0.62], [v0, 0.62]);
                outward(&mut f, g, mid[j], mid[j1], tip, centre, [v0, 0.62], [v1, 0.62], [(v0 + v1) / 2.0, 1.0]);
            }
        }
    }
    if parts.thread {
        let (w, gy, steps, r0) = (STAR_THREAD_W, h(0.0, 0.0), 24, 0.75);
        let cord = |p: V3| -> [V3; 3] {
            std::array::from_fn(|j| {
                let ang = (j as f64 / 3.0) * 2.0 * PI;
                [p[0] + sin(ang) * w, p[1], p[2] + cos(ang) * w]
            })
        };
        for &a0 in &l.threads {
            let mut pts: Vec<V3> = (0..=steps)
                .map(|i| {
                    let q = i as f64 / steps as f64;
                    let a = a0 + q * STAR_THREAD_TURNS * 2.0 * PI;
                    let r = r0 * (1.0 - 0.6 * q);
                    [sin(a) * r, gy + 0.2 + q * STAR_STONE_H * 0.95, cos(a) * r]
                })
                .collect();
            let last = pts[pts.len() - 1];
            pts.push([last[0] * 0.5, gy + STAR_STONE_H + 6.0, last[2] * 0.5]);
            pts.push([0.0, gy + STAR_THREAD_H, 0.0]);
            for p in pts.windows(2) {
                let (a, b) = (p[0], p[1]);
                let (ca, cb) = (cord(a), cord(b));
                let centre = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
                for j in 0..3 {
                    let j1 = (j + 1) % 3;
                    let rec = STAR_THREAD_RECORD;
                    outward(&mut f, rec, ca[j], ca[j1], cb[j1], centre, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]);
                    outward(&mut f, rec, ca[j], cb[j1], cb[j], centre, [0.0, 0.0], [1.0, 1.0], [0.0, 1.0]);
                }
            }
        }
    }
    f.pack_in(STAR_ARCHIVE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rim_rises_to_its_crest_and_falls_away() {
        assert_eq!(rim_at(0.0), 0.0);
        assert!((rim_at(STAR_CRATER_R) - STAR_RIM_H).abs() < 1e-12);
        assert_eq!(rim_at(STAR_BARE_R), 0.0);
    }
}
