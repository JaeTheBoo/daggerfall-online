//! Red Mountain (src/world/tamriel/redMountain.js): the volcano at Vvardenfell's heart as a law of world position. Its
//! frame (the centre and the three foyada's lines), the cone with its crater, gullies and ravines that the land stands
//! it on, the smooth cone the far views and the snow line read, and the lava's beds that nothing stands in.
//!
//! The JS keeps the frame in module state, made again when the land or the fit moves; here the caller holds a
//! [`RedMountainFrame`] ([`RedMountainFrame::stand`] off the land and fit in use) and the levels the lava lies at
//! ([`RedMountainFrame::ground`]). Pure and one float in every engine: products, square roots and perlinNoise only.

use std::collections::HashSet;
use std::sync::OnceLock;

use dfo_js::round;
use dfo_rulesg::biomes::{hearts_anchor, BiomeLand, RED_MOUNTAIN};
use dfo_terrain::sampler::{perlin_noise, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE};
use dfo_terrain::tamriel_land::BAY_H;

/// Metres a world sample (a map pixel's 128) and a kernel unit.
pub const SAMPLE_M: f64 = TERRAIN_SIZE / 128.0;
const UNIT_M: f64 = STREAMING_TERRAIN_SCALE;
/// The map's rows: a Bay row's world samples count north from the map's south edge.
const MAP_ROWS: f64 = BAY_H;

/// RED_MOUNTAIN_DIALS: the crater's rim and floor radii and its depth under the rim (metres).
pub const RIM: f64 = 2600.0;
pub const FLOOR: f64 = 1300.0;
pub const DEPTH: f64 = 700.0;
/// The lift at the rim over the land, and the crown's wander (a share of it; the noise circle's radius).
pub const LIFT: f64 = 4500.0;
pub const LOBES_AMP: f64 = 0.05;
pub const LOBES_RADIUS: f64 = 1.6;

/// One tier of the flank: its share of the lift, its reach past the rim and its power.
#[derive(Clone, Copy, Debug)]
pub struct Tier {
    pub share: f64,
    pub reach: f64,
    pub power: u32,
}
/// The flank's three tiers, summed: the summit cone, the body and the shield.
pub const TIERS: [Tier; 3] = [
    Tier { share: 0.54, reach: 10000.0, power: 2 },
    Tier { share: 0.2, reach: 35000.0, power: 2 },
    Tier { share: 0.26, reach: 95000.0, power: 2 },
];
/// The land's own shapes come back from the rim over this reach.
pub const KEEP: f64 = 16000.0;
/// The gullies: depth on the steepest flank, the polar noise's grain and their reach past the rim.
pub const GULLY_DEPTH: f64 = 45.0;
pub const GULLY_GRAIN: f64 = 4.0;
pub const GULLY_REACH: f64 = 24000.0;

/// A foyada's dial: its breach's turn (east toward north), its length and wander, and its noise seed.
#[derive(Clone, Copy, Debug)]
pub struct FoyadaDial {
    pub name: &'static str,
    pub az: f64,
    pub length: f64,
    pub wander: f64,
    pub seed: f64,
}
pub const FOYADA: [FoyadaDial; 3] = [
    FoyadaDial { name: "south-west", az: 0.62, length: 11000.0, wander: 600.0, seed: 3.7 },
    FoyadaDial { name: "north-east", az: 0.13, length: 9000.0, wander: 500.0, seed: 11.3 },
    FoyadaDial { name: "north-west", az: 0.36, length: 7000.0, wander: 450.0, seed: 23.9 },
];
/// The trough: its depth under the cone, half-widths at the rim and the foot, the lines' step, the lava's run.
pub const TROUGH_DEPTH: f64 = 60.0;
pub const TROUGH_HALF_TOP: f64 = 220.0;
pub const TROUGH_HALF_FOOT: f64 = 260.0;
pub const TROUGH_STEP: f64 = 200.0;
pub const TROUGH_LAVA: f64 = 0.7;

/// A foyada's segments a box (nearFoyada's skip).
const CHUNK: usize = 8;
/// The farthest the flank reaches past the rim (the tiers' largest reach).
pub const FLANK_REACH: f64 = 95000.0;
/// The volcano's reach from its centre, metres.
pub const RED_MOUNTAIN_REACH: f64 = RIM + FLANK_REACH;
/// The crater floor's level over the land at the centre, kernel units.
pub const CRATER_FLOOR_LIFT: f64 = (LIFT - DEPTH) / UNIT_M;
/// The most the volcano stands over the land anywhere, kernel units.
pub const RED_MOUNTAIN_TOP: f64 = (LIFT * (1.0 + LOBES_AMP) + 1.2 * GULLY_DEPTH) / UNIT_M;

fn smooth01(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}

/// (1 - t)^(h / 2) for t in 0..1, h a whole number of halves.
fn falloff(t: f64, halves: u32) -> f64 {
    if !(t < 1.0) {
        return 0.0;
    }
    let u = if t <= 0.0 { 1.0 } else { 1.0 - t };
    let mut p = if halves & 1 == 1 { u.sqrt() } else { 1.0 };
    for _ in 0..halves >> 1 {
        p *= u;
    }
    p
}

/// dirOf: a turn's fraction as a direction (x east, y north), its cosine and sine by the JS's series.
pub fn dir_of(turn: f64) -> [f64; 2] {
    let cos_pi = |v: f64| {
        let mut x = v - 2.0 * round(v / 2.0);
        let mut sign = 1.0;
        if x < 0.0 {
            x = -x;
        }
        if x > 0.5 {
            x = 1.0 - x;
            sign = -1.0;
        }
        let y = std::f64::consts::PI * x;
        let y2 = y * y;
        let mut p = 1.0;
        let mut k = 20.0;
        while k >= 2.0 {
            p = 1.0 - (y2 * p) / (k * (k - 1.0));
            k -= 2.0;
        }
        sign * p
    };
    [cos_pi(2.0 * turn), cos_pi(2.0 * turn - 0.5)]
}

/// coneProfile: the lift at the rim and on the flanks, metres, `d` metres past the rim.
pub fn cone_profile(d: f64) -> f64 {
    let mut f = 0.0;
    for t in &TIERS {
        f += t.share * falloff(d / t.reach, t.power * 2);
    }
    LIFT * f
}

/// coneGrade: the flank's fall at `d` metres past the rim, rise over run.
pub fn cone_grade(d: f64) -> f64 {
    let mut g = 0.0;
    for t in &TIERS {
        g += (t.share * f64::from(t.power) * falloff(d / t.reach, t.power * 2 - 2)) / t.reach;
    }
    LIFT * g
}

/// redMountainCrown: the share of the lift the cone stands at on the direction (ux, uy) from the centre.
pub fn red_mountain_crown(ux: f64, uy: f64) -> f64 {
    1.0 + LOBES_AMP * (2.0 * perlin_noise(ux * LOBES_RADIUS + 17.31, uy * LOBES_RADIUS + 5.77) - 1.0)
}

fn cone_at(r: f64, ux: f64, uy: f64) -> f64 {
    cone_profile(if r > RIM { r - RIM } else { 0.0 }) * red_mountain_crown(ux, uy)
}

fn trough_deep(along: f64, len: f64) -> f64 {
    (DEPTH + (TROUGH_DEPTH - DEPTH) * smooth01(along / 1500.0)) * (1.0 - smooth01((along - (len - 1000.0)) / 1000.0))
}

/// A foyada's line: x, y pairs in world samples, `s` its length to each point (metres), its box and its runs' boxes
/// (x0, x1, y0, y1 each, padded by nearFoyada's reach).
#[derive(Clone, Debug, PartialEq)]
pub struct Foyada {
    pub name: &'static str,
    pub pts: Vec<f64>,
    pub s: Vec<f64>,
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    pub chunks: Vec<f64>,
}

/// The levels the lava lies at (RedMountainGround): the crater floor's, and each foyada's floor at each point of its
/// line, kernel units.
#[derive(Clone, Debug, PartialEq)]
pub struct RedMountainGround {
    pub floor: f64,
    pub chan: Vec<Vec<f64>>,
}

/// THE FRAME (RedMountainFrame): the centre in world samples (cx, cy) and Bay pixels (bx, by, continuous), the reach in
/// samples, and each foyada's line.
#[derive(Debug)]
pub struct RedMountainFrame {
    pub cx: f64,
    pub cy: f64,
    pub bx: f64,
    pub by: f64,
    pub reach: f64,
    pub foyada: Vec<Foyada>,
    lava_px: OnceLock<HashSet<(i64, i64)>>,
}

impl RedMountainFrame {
    /// redMountainFrame: the frame on the land and fit in use (heartsAnchor's Red Mountain in Morrowind, through the
    /// fit onto the Bay's grid); None where the table has no Red Mountain.
    pub fn stand(land: &dyn BiomeLand) -> Option<Self> {
        let [ax, ay] = hearts_anchor(land, "Morrowind", RED_MOUNTAIN)?;
        let fit = land.fit();
        Some(Self::at_bay(ax * fit.ppu - fit.ox, ay * fit.ppu - fit.oy))
    }

    /// The frame about the centre at Bay pixel (bx, by).
    pub fn at_bay(bx: f64, by: f64) -> Self {
        let cx = bx * 128.0;
        let cy = (MAP_ROWS + 1.0 - by) * 128.0;
        let k = 1.0 / SAMPLE_M;
        let foyada = FOYADA
            .iter()
            .map(|f| {
                let [ux, uy] = dir_of(f.az);
                let n = (f.length / TROUGH_STEP).floor() as usize + 1;
                let mut pts = vec![0.0; 2 * n];
                let mut s = vec![0.0; n];
                let (mut x0, mut x1, mut y0, mut y1) =
                    (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                for i in 0..n {
                    let along = i as f64 * TROUGH_STEP;
                    let r = RIM + along;
                    let side = f.wander
                        * smooth01(along / 2000.0)
                        * (2.0 * perlin_noise(along / 2600.0 + f.seed, f.seed * 0.37 + 0.5) - 1.0);
                    let x = cx + (ux * r - uy * side) * k;
                    let y = cy + (uy * r + ux * side) * k;
                    pts[2 * i] = x;
                    pts[2 * i + 1] = y;
                    s[i] = along;
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                }
                let pad = 2.0 * TROUGH_HALF_FOOT * k + 1.0;
                let runs = (n - 1).div_ceil(CHUNK);
                let mut chunks = vec![0.0; 4 * runs];
                for c in 0..runs {
                    let (mut a0, mut a1, mut b0, mut b1) =
                        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                    for i in c * CHUNK..=(n - 1).min((c + 1) * CHUNK) {
                        let (x, y) = (pts[2 * i], pts[2 * i + 1]);
                        a0 = a0.min(x);
                        a1 = a1.max(x);
                        b0 = b0.min(y);
                        b1 = b1.max(y);
                    }
                    chunks[4 * c] = a0 - pad;
                    chunks[4 * c + 1] = a1 + pad;
                    chunks[4 * c + 2] = b0 - pad;
                    chunks[4 * c + 3] = b1 + pad;
                }
                Foyada { name: f.name, pts, s, x0: x0 - pad, x1: x1 + pad, y0: y0 - pad, y1: y1 + pad, chunks }
            })
            .collect();
        RedMountainFrame { cx, cy, bx, by, reach: RED_MOUNTAIN_REACH * k, foyada, lava_px: OnceLock::new() }
    }

    /// redMountainReaches: does the volcano reach the box of world samples [x0, x1] x [y0, y1]?
    pub fn reaches(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> bool {
        x1 > self.cx - self.reach && x0 < self.cx + self.reach && y1 > self.cy - self.reach && y0 < self.cy + self.reach
    }

    /// redMountainGround: the levels the lava lies at, read off `base_at(gx, gy)`, the land without the volcano.
    pub fn ground(&self, mut base_at: impl FnMut(f64, f64) -> f64) -> RedMountainGround {
        let floor = base_at(self.cx, self.cy) + CRATER_FLOOR_LIFT;
        let chan = self
            .foyada
            .iter()
            .map(|line| {
                let n = line.s.len();
                let len = line.s[n - 1];
                let mut lv = vec![0.0; n];
                for i in 0..n {
                    let (x, y) = (line.pts[2 * i], line.pts[2 * i + 1]);
                    let dx = (x - self.cx) * SAMPLE_M;
                    let dy = (y - self.cy) * SAMPLE_M;
                    let r = (dx * dx + dy * dy).sqrt();
                    let own = base_at(x, y) + (cone_at(r, dx / r, dy / r) - trough_deep(line.s[i], len)) / UNIT_M;
                    let above = if i > 0 { lv[i - 1] } else { floor };
                    lv[i] = if own < above { own } else { above };
                }
                lv
            })
            .collect();
        RedMountainGround { floor, chan }
    }

    /// nearFoyada: the nearest foyada within twice its half-width, as (the place across it, its floor's level).
    fn near_foyada(&self, ground: &RedMountainGround, gx: f64, gy: f64) -> Option<(f64, f64)> {
        let mut best = f64::INFINITY;
        let mut out = (0.0, 0.0);
        for (fi, line) in self.foyada.iter().enumerate() {
            if gx < line.x0 || gx > line.x1 || gy < line.y0 || gy > line.y1 {
                continue;
            }
            let (p, n) = (&line.pts, line.s.len());
            let len = line.s[n - 1];
            let (lv, ch) = (&ground.chan[fi], &line.chunks);
            let mut i = 0;
            while i + 1 < n {
                if i % CHUNK == 0 {
                    let c = 4 * (i / CHUNK);
                    if gx < ch[c] || gx > ch[c + 1] || gy < ch[c + 2] || gy > ch[c + 3] {
                        i += CHUNK;
                        continue;
                    }
                }
                let (ax, ay) = (p[2 * i], p[2 * i + 1]);
                let (ex, ey) = (p[2 * i + 2] - ax, p[2 * i + 3] - ay);
                let l2 = ex * ex + ey * ey;
                let t = if l2 > 0.0 { ((gx - ax) * ex + (gy - ay) * ey) / l2 } else { 0.0 };
                let t = t.clamp(0.0, 1.0);
                let dx = gx - ax - ex * t;
                let dy = gy - ay - ey * t;
                let half = TROUGH_HALF_TOP
                    + (TROUGH_HALF_FOOT - TROUGH_HALF_TOP) * ((line.s[i] + (line.s[i + 1] - line.s[i]) * t) / len);
                let q = ((dx * dx + dy * dy).sqrt() * SAMPLE_M) / half;
                if q < 2.0 && q < best {
                    best = q;
                    out = (q, lv[i] + (lv[i + 1] - lv[i]) * t);
                }
                i += 1;
            }
        }
        (best < 2.0).then_some(out)
    }

    /// redMountainLand: the land with the volcano stood on it at world sample (gx, gy), kernel units, from the land
    /// under its landforms (`base`), their own shapes (`hills`) and the lava's levels.
    pub fn land(&self, gx: f64, gy: f64, base: f64, hills: f64, ground: &RedMountainGround) -> f64 {
        let (dx, dy) = (gx - self.cx, gy - self.cy);
        if !(dx < self.reach && dx > -self.reach && dy < self.reach && dy > -self.reach) {
            return base + hills;
        }
        let r = (dx * dx + dy * dy).sqrt() * SAMPLE_M;
        if !(r < RED_MOUNTAIN_REACH) {
            return base + hills;
        }
        let ux = if r > 0.0 { (dx * SAMPLE_M) / r } else { 1.0 };
        let uy = if r > 0.0 { (dy * SAMPLE_M) / r } else { 0.0 };
        let d = r - RIM;
        let near = self.near_foyada(ground, gx, gy);
        let still = near.map_or(1.0, |(q, _)| 1.0 - smooth01(2.0 - q));
        let mut lift = cone_at(r, ux, uy);
        if d > 0.0 && d < GULLY_REACH {
            let q = GULLY_GRAIN * r.sqrt().sqrt();
            let v = 2.0 * perlin_noise(ux * q + 41.13, uy * q + 29.71) - 1.0;
            let grade = cone_grade(d);
            let reach = 1.0 - smooth01((d - 0.6 * GULLY_REACH) / (0.4 * GULLY_REACH));
            lift += GULLY_DEPTH
                * (2.0 * (if v < 0.0 { -v } else { v }) - 0.8)
                * (if grade < 0.5 { grade / 0.5 } else { 1.0 })
                * reach
                * smooth01(d / 400.0)
                * still;
        }
        let mut land = base + hills * smooth01(d / KEEP) * still + lift / UNIT_M;
        if let Some((q, lv)) = near {
            if lv < land {
                land += (lv - land) * (1.0 - smooth01((q - 0.5) / 0.5));
            }
        }
        if d >= 0.0 {
            return land;
        }
        let s = smooth01((RIM - r) / (RIM - FLOOR));
        land + (ground.floor - land) * s
    }

    /// redMountainTopNear: the most the volcano stands over the land in Bay pixel (px, py), kernel units.
    pub fn top_near(&self, px: f64, py: f64) -> f64 {
        let x0 = px * 128.0;
        let y0 = (MAP_ROWS - py) * 128.0;
        let dx = if self.cx < x0 {
            x0 - self.cx
        } else if self.cx > x0 + 128.0 {
            self.cx - x0 - 128.0
        } else {
            0.0
        };
        let dy = if self.cy < y0 {
            y0 - self.cy
        } else if self.cy > y0 + 128.0 {
            self.cy - y0 - 128.0
        } else {
            0.0
        };
        let d = (dx * dx + dy * dy).sqrt() * SAMPLE_M - RIM;
        if !(d < FLANK_REACH) {
            return 0.0;
        }
        (cone_profile(if d > 0.0 { d } else { 0.0 }) * (1.0 + LOBES_AMP) + 1.2 * GULLY_DEPTH) / UNIT_M
    }

    /// redMountainSmooth: the smooth cone at world sample (gx, gy), kernel units over the land, crater and crown but no
    /// gully or foyada.
    pub fn smooth(&self, gx: f64, gy: f64) -> f64 {
        let (dx, dy) = (gx - self.cx, gy - self.cy);
        if !(dx < self.reach && dx > -self.reach && dy < self.reach && dy > -self.reach) {
            return 0.0;
        }
        let r = (dx * dx + dy * dy).sqrt() * SAMPLE_M;
        let d = r - RIM;
        if !(d < FLANK_REACH) {
            return 0.0;
        }
        let lift = cone_profile(if d > 0.0 { d } else { 0.0 })
            * red_mountain_crown(
                if r > 0.0 { (dx * SAMPLE_M) / r } else { 1.0 },
                if r > 0.0 { (dy * SAMPLE_M) / r } else { 0.0 },
            );
        if d >= 0.0 {
            return lift / UNIT_M;
        }
        (lift - (lift - (LIFT - DEPTH)) * smooth01(-d / (RIM - FLOOR))) / UNIT_M
    }

    /// redMountainLiftAt: the smooth cone at Bay pixel (px, py)'s centre.
    pub fn lift_at(&self, px: f64, py: f64) -> f64 {
        self.smooth((px + 0.5) * 128.0, (MAP_ROWS - py) * 128.0 + 64.0)
    }

    /// redMountainNodeLift: the smooth cone at Bay point (x, y), a pixel corner.
    pub fn node_lift(&self, x: f64, y: f64) -> f64 {
        self.smooth(x * 128.0, (MAP_ROWS + 1.0 - y) * 128.0)
    }

    /// redMountainLavaBed: is world sample (gx, gy) on a bed the lava lies in (the crater's floor, or a foyada's flat
    /// floor down its lava's run)?
    pub fn lava_bed(&self, gx: f64, gy: f64) -> bool {
        let dx = (gx - self.cx) * SAMPLE_M;
        let dy = (gy - self.cy) * SAMPLE_M;
        if dx * dx + dy * dy < FLOOR * FLOOR {
            return true;
        }
        for line in &self.foyada {
            if gx < line.x0 || gx > line.x1 || gy < line.y0 || gy > line.y1 {
                continue;
            }
            let (p, n) = (&line.pts, line.s.len());
            let len = line.s[n - 1];
            let run = len * TROUGH_LAVA;
            let mut i = 0;
            while i + 1 < n && line.s[i] < run {
                let (ax, ay) = (p[2 * i], p[2 * i + 1]);
                let (ex, ey) = (p[2 * i + 2] - ax, p[2 * i + 3] - ay);
                let l2 = ex * ex + ey * ey;
                let t = if l2 > 0.0 { ((gx - ax) * ex + (gy - ay) * ey) / l2 } else { 0.0 };
                let t = t.clamp(0.0, 1.0);
                let along = line.s[i] + (line.s[i + 1] - line.s[i]) * t;
                i += 1;
                if along > run {
                    continue;
                }
                let half = 0.5 * (TROUGH_HALF_TOP + (TROUGH_HALF_FOOT - TROUGH_HALF_TOP) * (along / len));
                let qx = (gx - ax - ex * t) * SAMPLE_M;
                let qy = (gy - ay - ey * t) * SAMPLE_M;
                if qx * qx + qy * qy < half * half {
                    return true;
                }
            }
        }
        false
    }

    /// redMountainLavaIn: does a lava bed reach Bay pixel (px, py)? (Boxes about the crater's floor and each piece of a
    /// foyada's run, made once a frame.)
    pub fn lava_in(&self, px: i64, py: i64) -> bool {
        self.lava_px
            .get_or_init(|| {
                let mut out = HashSet::new();
                let k = 1.0 / SAMPLE_M;
                let mut mark = |x0: f64, y0: f64, x1: f64, y1: f64| {
                    let ya = (MAP_ROWS + 1.0 - y1 / 128.0).floor() as i64;
                    let yb = (MAP_ROWS + 1.0 - y0 / 128.0).floor() as i64;
                    for y in ya..=yb {
                        for x in (x0 / 128.0).floor() as i64..=(x1 / 128.0).floor() as i64 {
                            out.insert((x, y));
                        }
                    }
                };
                mark(self.cx - FLOOR * k, self.cy - FLOOR * k, self.cx + FLOOR * k, self.cy + FLOOR * k);
                let pad = 0.5 * TROUGH_HALF_FOOT * k;
                for line in &self.foyada {
                    let (p, n) = (&line.pts, line.s.len());
                    let run = line.s[n - 1] * TROUGH_LAVA;
                    let mut i = 0;
                    while i + 1 < n && line.s[i] < run {
                        mark(
                            p[2 * i].min(p[2 * i + 2]) - pad,
                            p[2 * i + 1].min(p[2 * i + 3]) - pad,
                            p[2 * i].max(p[2 * i + 2]) + pad,
                            p[2 * i + 1].max(p[2 * i + 3]) + pad,
                        );
                        i += 1;
                    }
                }
                out
            })
            .contains(&(px, py))
    }
}
