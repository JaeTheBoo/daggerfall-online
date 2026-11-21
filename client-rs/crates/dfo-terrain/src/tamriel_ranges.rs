//! Port of src/world/tamriel/tamrielRanges.js: the named ranges past the Bay stood as mountains inside the shaper
//! (RELIEF-PEAKS): a ridged field whose swing grows with the land's height, held softly under the ceiling, stilled by
//! the carved rivers' courses and the lakes' shores.
//!
//! The JS asks the live trace whether a relief stands and the live fit where the waters lie; here the caller makes a
//! [`Ranges`] with both. Red Mountain is the volcano's own (src/world/tamriel/redMountain.js), not here.

// `!(x > k)` and the open range tests keep the JS's NaN answers.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::HashMap;

use crate::continent::large_of_byte;
use crate::sampler::{
    perlin_noise, BASE_HEIGHT_SCALE, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, NOISE_MAP_SCALE, SCALED_OCEAN_ELEVATION,
    STREAMING_TERRAIN_SCALE,
};
use crate::tamriel_land::Fit;
use crate::tamriel_waters::{continent_lift, relief_lift, CARVED_RIVERS, LAKES};

/// RANGE_DIALS: heights in metres over the sea, the field's lengths in kernel samples, the waters' in Bay pixels.
pub const FOOT: f64 = 1000.0;
pub const FULL: f64 = 2300.0;
pub const HIGH: f64 = 1250.0;
pub const WAVES: [f64; 4] = [1800.0, 820.0, 380.0, 175.0];
pub const GAINS: [f64; 4] = [1.0, 0.55, 0.3, 0.16];
pub const WARP: f64 = 420.0;
pub const WARP_WAVE: f64 = 3100.0;
pub const CREST: f64 = 2500.0;
pub const CEILING_BYTE: u8 = 180;
pub const KNEE: f64 = 260.0;
pub const WATER: [f64; 2] = [2.0, 7.0];
/// The ridged field's mean over the land.
pub const RANGE_MEAN: f64 = 0.61;

const WATER_CELL: f64 = 16.0;
const SPAN: f64 = (HEIGHTMAP_DIMENSION - 1) as f64;
// BAY-OWN: the sample frame's y runs from the Bay's own map height
const MAP_HEIGHT: f64 = 500.0;

fn smooth01(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}

fn signed(x: f64, y: f64) -> f64 {
    2.0 * perlin_noise(x, y) - 1.0
}

fn metres_of(u: f64) -> f64 {
    (u - SCALED_OCEAN_ELEVATION) * STREAMING_TERRAIN_SCALE
}

fn units_of(m: f64) -> f64 {
    m / STREAMING_TERRAIN_SCALE + SCALED_OCEAN_ELEVATION
}

/// src/world/landforms.js nodeGround: a byte's ground at its node, kernel units, with `fade` of its lift and `beyond`
/// of the continent's.
pub fn node_ground(byte: f64, fade: f64, beyond: f64, lift: bool) -> f64 {
    let low = byte * BASE_HEIGHT_SCALE;
    let held = (low + large_of_byte(byte) * NOISE_MAP_SCALE).clamp(SCALED_OCEAN_ELEVATION, MAX_TERRAIN_HEIGHT);
    if lift {
        held + (relief_lift(low) + beyond * continent_lift(low)) * fade
    } else {
        held
    }
}

/// rangeCeiling: byte CEILING_BYTE's ground at its node with the whole lift.
pub fn range_ceiling() -> f64 {
    node_ground(CEILING_BYTE as f64, 1.0, 1.0, true)
}

/// ridges: the ridged field at a world sample (x east, y north), about 0..1, 1 on a crest.
pub fn ridges(gx: f64, gy: f64) -> f64 {
    let wx = gx + WARP * signed(gx / WARP_WAVE + 3.17, gy / WARP_WAVE + 7.71);
    let wy = gy + WARP * signed(gx / WARP_WAVE + 11.3, gy / WARP_WAVE + 1.93);
    let (mut sum, mut norm, mut weight) = (0.0, 0.0, 1.0);
    for o in 0..WAVES.len() {
        let w = WAVES[o];
        let k = (o + 1) as f64;
        let n = signed(wx / w + 17.1 * k, wy / w + 5.3 * k);
        let a = 1.0 - n.abs();
        let r = a * a;
        sum += GAINS[o] * weight * r;
        norm += GAINS[o];
        weight = if r * 1.6 > 1.0 { 1.0 } else { r * 1.6 };
    }
    sum / norm
}

/// rangeSwing: the ranges' swing on a land of `h` kernel units.
pub fn range_swing(h: f64) -> f64 {
    (HIGH / STREAMING_TERRAIN_SCALE) * smooth01((metres_of(h) - FOOT) / (FULL - FOOT))
}

/// rangeCentre: where the field stands on a land of `h`, 0..1 of it.
pub fn range_centre(h: f64) -> f64 {
    RANGE_MEAN + (1.0 - RANGE_MEAN) * smooth01((metres_of(h) - CREST) / (metres_of(range_ceiling()) - CREST))
}

/// rangeUp: the most the ridges stand over the land anywhere.
pub fn range_up() -> f64 {
    let top = range_ceiling();
    let mut up = 0f64;
    let mut h = SCALED_OCEAN_ELEVATION;
    while h <= top + 4.0 {
        up = up.max(range_swing(h) * (1.0 - range_centre(h)));
        h += 4.0;
    }
    up
}

#[derive(Clone, Copy)]
enum Item {
    Seg([f64; 4]),
    Lake([f64; 3]),
}

/// The ranges at one fit: whether a relief stands, and the carved waters on a grid of WATER_CELL pixels.
pub struct Ranges {
    stands: bool,
    up: f64,
    ceiling: f64,
    grid: HashMap<(i64, i64), Vec<Item>>,
}

impl Ranges {
    /// `fit` the live fit (None: no waters), `stands` tamrielRelief.js reliefStands.
    pub fn new(fit: Option<Fit>, stands: bool) -> Ranges {
        let reach = WATER[1];
        let mut grid: HashMap<(i64, i64), Vec<Item>> = HashMap::new();
        let mut add = |x0: f64, y0: f64, x1: f64, y1: f64, item: Item| {
            let gy0 = ((y0.min(y1) - reach) / WATER_CELL).floor() as i64;
            let gy1 = ((y0.max(y1) + reach) / WATER_CELL).floor() as i64;
            let gx0 = ((x0.min(x1) - reach) / WATER_CELL).floor() as i64;
            let gx1 = ((x0.max(x1) + reach) / WATER_CELL).floor() as i64;
            for gy in gy0..=gy1 {
                for gx in gx0..=gx1 {
                    grid.entry((gx, gy)).or_default().push(item);
                }
            }
        };
        if let Some(fit) = fit {
            for r in CARVED_RIVERS {
                let pts: Vec<(f64, f64)> = r.pts.iter().map(|&(px, py)| fit.picture_to_bay(px, py)).collect();
                for w in pts.windows(2) {
                    add(w[0].0, w[0].1, w[1].0, w[1].1, Item::Seg([w[0].0, w[0].1, w[1].0, w[1].1]));
                }
            }
            for l in LAKES {
                let (cx, cy) = fit.picture_to_bay(l.at.0, l.at.1);
                let rad = l.r.0.max(l.r.1) * fit.ppu;
                add(cx - rad, cy - rad, cx + rad, cy + rad, Item::Lake([cx, cy, rad]));
            }
        }
        Ranges { stands, up: range_up(), ceiling: range_ceiling(), grid }
    }

    /// rangeBound: the highest the ranges stand a land whose highest is `top`.
    pub fn range_bound(&self, top: f64) -> f64 {
        if !self.stands {
            return top;
        }
        top.max(self.ceiling.min(top + self.up))
    }

    /// waterDistance: Bay pixels from (x, y) to the nearest carved river's course or lake's shore, WATER's reach past it.
    pub fn water_distance(&self, x: f64, y: f64) -> f64 {
        let reach = WATER[1];
        let Some(list) = self.grid.get(&((x / WATER_CELL).floor() as i64, (y / WATER_CELL).floor() as i64)) else {
            return reach;
        };
        let mut best = reach;
        for it in list {
            let d = match *it {
                Item::Seg([ax, ay, bx, by]) => {
                    let (vx, vy) = (bx - ax, by - ay);
                    let l2 = vx * vx + vy * vy;
                    let t = if l2 > 0.0 { (((x - ax) * vx + (y - ay) * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                    let (qx, qy) = (x - ax - vx * t, y - ay - vy * t);
                    (qx * qx + qy * qy).sqrt()
                }
                Item::Lake([cx, cy, rad]) => {
                    let (qx, qy) = (x - cx, y - cy);
                    0f64.max((qx * qx + qy * qy).sqrt() - rad)
                }
            };
            if d < best {
                best = d;
            }
        }
        best
    }

    /// tamrielRangeAt: how far the ranges move a land of `h` at world sample (gx east, gy north), kernel units.
    pub fn range_at(&self, gx: f64, gy: f64, h: f64) -> f64 {
        if self.stands {
            self.range_on(gx, gy, h, true)
        } else {
            0.0
        }
    }

    /// rangeShaper: whether pixel (px, py) can meet the waters' valleys, asked once; None where no relief stands. The
    /// answer goes to [`Ranges::range_on`].
    pub fn shaper_near_water(&self, px: i32, py: i32) -> Option<bool> {
        if !self.stands {
            return None;
        }
        let reach = WATER[1] + 2.0;
        let (px, py) = (px as f64, py as f64);
        for gy in ((py - reach) / WATER_CELL).floor() as i64..=((py + 1.0 + reach) / WATER_CELL).floor() as i64 {
            for gx in ((px - reach) / WATER_CELL).floor() as i64..=((px + 1.0 + reach) / WATER_CELL).floor() as i64 {
                if self.grid.contains_key(&(gx, gy)) {
                    return Some(true);
                }
            }
        }
        Some(false)
    }

    /// rangeOn: the ranges' move at a sample, `near_water` whether the waters' valleys are asked.
    pub fn range_on(&self, gx: f64, gy: f64, h: f64, near_water: bool) -> f64 {
        let (bx, by) = (gx / SPAN, MAP_HEIGHT + 1.0 - gy / SPAN);
        let mut swing = range_swing(h);
        if swing > 0.0 && near_water {
            swing *= smooth01((self.water_distance(bx, by) - WATER[0]) / (WATER[1] - WATER[0]));
        }
        if !(swing > 0.0) {
            return 0.0;
        }
        let mut out = h + swing * (ridges(gx, gy) - range_centre(h));
        // a rise held softly under the ceiling, from `knee` under it
        let ceiling = self.ceiling;
        let from = h.max(ceiling - KNEE / STREAMING_TERRAIN_SCALE);
        if out > from && ceiling > from {
            let q = (out - from) / (ceiling - from);
            out = from + (ceiling - from) * (q / (1.0 + q));
        }
        let floor = h.min(units_of(FOOT));
        (if out < floor { floor } else { out }) - h
    }
}
