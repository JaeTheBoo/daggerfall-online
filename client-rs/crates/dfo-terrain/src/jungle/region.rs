//! Where the jungle stands (`src/world/jungle/jungleRegion.js`): the signed distance field of its edge over the map,
//! asked a pixel at a time and kept, a pixel's 3x3 of it, and how deep a pixel-local point stands (its border wandering
//! on the ecotone's value noise). Past the Bay a field reads the continent's pixels through `beyond`.
//!
//! **Departure:** jungleFieldOf's cache of one field a world is the caller's to keep (a [`JungleField`] it holds).

use std::collections::HashMap;

use super::bantha::bantha_area_has;
use crate::surface::hypot;

/// How far (pixels) from the edge the field is exact.
pub const JUNGLE_FIELD_REACH: i32 = 6;
/// The pixels past the map a field keeps before it drops them whole.
pub const JUNGLE_BEYOND_MAX: usize = 1 << 20;
const PIXEL_M: f64 = 819.2;
const TILE_M: f64 = 6.4;
/// The border's wander: two octaves (a lattice cell in tiles, an amplitude in m) and their salt.
pub const JUNGLE_WANDER_OCTAVES: [(f64, f64); 2] = [(64.0, 150.0), (8.0, 40.0)];
pub const JUNGLE_WANDER_SALT: i32 = 467;
/// The layout's share across the line (m of depth): [out, in].
pub const JUNGLE_EDGE: [f64; 2] = [60.0, 480.0];
/// The jungle's air's band (m of depth): [out, in].
pub const JUNGLE_AIR_EDGE: [f64; 2] = [2000.0, 4000.0];
/// The most the wander moves the line (m).
pub const JUNGLE_WANDER_MAX: f64 = 190.0;

pub(crate) fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    let t = 1f64.min(0f64.max((v - a) / (b - a)));
    t * t * (3.0 - 2.0 * t)
}

/// ECMAScript ToInt32, what `Math.imul` makes of a number.
pub(crate) fn to_int32(v: f64) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    v.trunc().rem_euclid(4294967296.0) as u32 as i32
}

/// ecotone.js ecoHash: the lattice hash, the top 24 bits as [0, 1).
pub(crate) fn eco_hash(ix: f64, iz: f64, salt: i32) -> f64 {
    let mut h = (to_int32(ix) as u32).wrapping_mul(0x8da6b343)
        ^ (to_int32(iz) as u32).wrapping_mul(0xd8163841)
        ^ (salt as u32).wrapping_mul(0xcb1ab31f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846ca68b);
    h ^= h >> 16;
    (h >> 8) as f64 / 16777216.0
}

/// ecotone.js ecoOrigin: the pixel's first world tile on each axis (ECOTONE.row0 512).
pub(crate) fn eco_origin(px: i32, py: i32) -> [f64; 2] {
    [px as f64 * 128.0, (512 - py) as f64 * 128.0]
}

/// ecotone.js ecoNoise: value noise on a lattice of `cell` tiles at a pixel-local point (tiles).
pub(crate) fn eco_noise(origin: [f64; 2], tx: f64, tz: f64, cell: f64, salt: i32) -> f64 {
    let (qx, qz) = (tx / cell, tz / cell);
    let (fx0, fz0) = (qx.floor(), qz.floor());
    let (ix, iz) = (origin[0] / cell + fx0, origin[1] / cell + fz0);
    let (fx, fz) = (qx - fx0, qz - fz0);
    let (ux, uz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let a = eco_hash(ix, iz, salt);
    let b = eco_hash(ix + 1.0, iz, salt);
    let c = eco_hash(ix, iz + 1.0, salt);
    let d = eco_hash(ix + 1.0, iz + 1.0, salt);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uz
}

type PixelTest = Box<dyn Fn(i32, i32) -> bool>;

/// The field over a `width` x `height` map, asked, never swept: each pixel's side and distance read the first time
/// they are asked, and kept.
pub struct JungleField {
    pub width: i32,
    pub height: i32,
    pub reach: i32,
    inside_at: PixelTest,
    beyond: Option<PixelTest>,
    beyond_max: usize,
    side: Vec<u8>,
    dist: Vec<f32>,
    far_side: HashMap<i64, u8>,
    far_dist: HashMap<i64, f32>,
}

impl JungleField {
    /// The owner's area on the Bay's map, nothing past it.
    pub fn bantha(width: i32, height: i32) -> Self {
        Self::new(width, height, Box::new(bantha_area_has), None, JUNGLE_FIELD_REACH, JUNGLE_BEYOND_MAX)
    }

    pub fn new(
        width: i32,
        height: i32,
        inside_at: PixelTest,
        beyond: Option<PixelTest>,
        reach: i32,
        beyond_max: usize,
    ) -> Self {
        let n = (width * height) as usize;
        JungleField {
            width,
            height,
            reach,
            inside_at,
            beyond,
            beyond_max,
            side: vec![2; n],
            dist: vec![f32::NAN; n],
            far_side: HashMap::new(),
            far_dist: HashMap::new(),
        }
    }

    fn on_map(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }
    fn far_key(x: i32, y: i32) -> i64 {
        (x as i64 + 8192) * 32768 + (y as i64 + 8192)
    }

    /// A pixel read as the jungle's (1) or not (0).
    pub fn inside(&mut self, x: i32, y: i32) -> u8 {
        if !self.on_map(x, y) {
            let Some(beyond) = &self.beyond else { return 0 };
            let k = Self::far_key(x, y);
            if let Some(&v) = self.far_side.get(&k) {
                return v;
            }
            if self.far_side.len() >= self.beyond_max {
                self.far_side.clear();
            }
            let v = beyond(x, y) as u8;
            self.far_side.insert(k, v);
            return v;
        }
        let i = (y * self.width + x) as usize;
        if self.side[i] == 2 {
            self.side[i] = (self.inside_at)(x, y) as u8;
        }
        self.side[i]
    }

    fn nearer_other(&mut self, me: u8, x: i32, y: i32, dx: i32, dy: i32, best: f64) -> f64 {
        if self.inside(x + dx, y + dy) == me {
            return best;
        }
        best.min(hypot(&[(dx.abs() as f64 - 0.5).max(0.0), (dy.abs() as f64 - 0.5).max(0.0)]))
    }

    /// A pixel's signed distance from the jungle's edge (pixels), positive inside.
    pub fn at(&mut self, x: i32, y: i32) -> f64 {
        let far = self.reach as f64 + 0.5;
        let off = !self.on_map(x, y);
        if off && self.beyond.is_none() {
            return -far;
        }
        let known = if off {
            self.far_dist.get(&Self::far_key(x, y)).copied()
        } else {
            Some(self.dist[(y * self.width + x) as usize])
        };
        if let Some(k) = known.filter(|k| !k.is_nan()) {
            return k as f64;
        }
        let me = self.inside(x, y);
        let mut best = far;
        let mut r = 1;
        while r <= self.reach && (r as f64 - 0.5) < best {
            for k in -r..=r {
                best = self.nearer_other(me, x, y, k, -r, best);
                best = self.nearer_other(me, x, y, k, r, best);
            }
            for k in -r + 1..=r - 1 {
                best = self.nearer_other(me, x, y, -r, k, best);
                best = self.nearer_other(me, x, y, r, k, best);
            }
            r += 1;
        }
        // the first read is the float32 every later read is
        let v = (if me != 0 { best } else { -best }) as f32;
        if off {
            if self.far_dist.len() >= self.beyond_max {
                self.far_dist.clear();
            }
            self.far_dist.insert(Self::far_key(x, y), v);
        } else {
            self.dist[(y * self.width + x) as usize] = v;
        }
        v as f64
    }
}

/// A pixel's 3x3 of distances, indexed (dz + 1) * 3 + (dx + 1), dx east and dz north (map row py - dz); None when the
/// jungle is nowhere near.
pub fn jungle_nine(field: &mut JungleField, px: i32, py: i32) -> Option<[f64; 9]> {
    let far = -(field.reach as f64 + 0.5);
    let mut out = [0f64; 9];
    let mut any = false;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let v = field.at(px + dx, py - dz);
            out[((dz + 1) * 3 + dx + 1) as usize] = v;
            if v > far {
                any = true;
            }
        }
    }
    any.then_some(out)
}

/// The signed distance (m) at a pixel-local point (x east, z north), the 3x3 read bilinearly between pixel centres.
pub fn jungle_signed_at(nine: &[f64; 9], x: f64, z: f64) -> f64 {
    let (u, v) = (x / PIXEL_M, z / PIXEL_M);
    let i: i32 = if u < 0.5 { -1 } else { 0 };
    let j: i32 = if v < 0.5 { -1 } else { 0 };
    let (fx, fz) = (u - 0.5 - i as f64, v - 0.5 - j as f64);
    let at = |dj: i32, di: i32| nine[((j + dj) * 3 + i + di) as usize];
    let (a, b, c, e) = (at(1, 1), at(1, 2), at(2, 1), at(2, 2));
    ((a * (1.0 - fx) + b * fx) * (1.0 - fz) + (c * (1.0 - fx) + e * fx) * fz) * PIXEL_M
}

/// How deep in the jungle a pixel-local point stands (m, negative outside): the signed distance moved by the wander.
pub fn jungle_depth_at(px: i32, py: i32, nine: &[f64; 9], x: f64, z: f64) -> f64 {
    let origin = eco_origin(px, py);
    let (tx, tz) = (x / TILE_M, z / TILE_M);
    let mut w = 0.0;
    for (k, (cell, amp)) in JUNGLE_WANDER_OCTAVES.iter().enumerate() {
        w += amp * (2.0 * eco_noise(origin, tx, tz, *cell, JUNGLE_WANDER_SALT + k as i32) - 1.0);
    }
    jungle_signed_at(nine, x, z) + w
}

/// The layout's share at a depth (m).
pub fn jungle_share(depth: f64) -> f64 {
    smoothstep(-JUNGLE_EDGE[0], JUNGLE_EDGE[1], depth)
}

/// The jungle's air's share at a depth (m).
pub fn jungle_air_share(depth: f64) -> f64 {
    smoothstep(-JUNGLE_AIR_EDGE[0], JUNGLE_AIR_EDGE[1], depth)
}

/// A point's own draw against the layout's share: a hash of its world place at an eighth of a metre.
pub fn jungle_floor_draw(wx: f64, wz: f64) -> f64 {
    let round = |v: f64| {
        let f = v.floor();
        if v - f >= 0.5 {
            f + 1.0
        } else {
            f
        }
    };
    let mut h = (to_int32(round(wx * 8.0)) as u32).wrapping_mul(0x27d4eb2d)
        ^ (to_int32(round(wz * 8.0)) as u32).wrapping_mul(0x165667b1)
        ^ 0x464c5252;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a2d39);
    h ^= h >> 15;
    (h >> 8) as f64 / 16777216.0
}
