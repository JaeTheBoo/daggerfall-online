//! A road's edge blends into its ground (`src/world/road/roadEdge.js`): the paved record's share at a point of a
//! pixel's tilemap, its rim wandered by three octaves of value noise, and the tiles a ground texel draws from there
//! with their weights. Pure: the ground pass reads it texel by texel.

use crate::location::GROUND_RECORD_LIMIT;
use crate::water::water_mask_table;
use std::sync::OnceLock;

/// Daggerfall's road tiles: the paving and its two kerbs.
pub const ROAD_RECORDS: [u8; 3] = [46, 47, 55];
pub const ROAD_PAVING: u8 = ROAD_RECORDS[0];
/// The rim's half width (tiles across a straight edge).
pub const ROAD_EDGE_SOFT: f64 = 0.07;
/// The wander's octaves: [lattice cells a pixel's side, amplitude].
pub const ROAD_EDGE_WANDER: [(u32, f64); 3] = [(32, 0.12), (128, 0.06), (512, 0.05)];
/// The wander's hash salt (each later octave's one more).
pub const ROAD_EDGE_SALT: u32 = 0x0d5;
/// How far the blend reaches past a tile's edge.
pub const ROAD_EDGE_REACH: f64 = ROAD_EDGE_SOFT + (0.12 + 0.06 + 0.05);
const DIM: i32 = 128;

/// The records a water corner of the drawn table touches, as two 32-bit words: no edge blends onto them.
pub fn road_edge_wet() -> [u32; 2] {
    static WET: OnceLock<[u32; 2]> = OnceLock::new();
    *WET.get_or_init(|| {
        let table = water_mask_table(true);
        let mut w = [0u32; 2];
        for r in 0..64usize {
            if (0..4).any(|t| table[(r << 2) | t] != 0) {
                w[r >> 5] |= 1 << (r & 31);
            }
        }
        w
    })
}

/// Is a tilemap byte the paving?
pub fn is_road_byte(d: u8) -> bool {
    d >> 2 == ROAD_PAVING
}

/// Does a tilemap byte take the road's edge (a ground record no water corner touches)?
pub fn takes_road_edge(d: u8) -> bool {
    let r = (d >> 2) as usize;
    r < GROUND_RECORD_LIMIT as usize && (road_edge_wet()[r >> 5] >> (r & 31)) & 1 == 0
}

/// A lattice corner's value in [0, 1).
pub fn road_edge_hash(ix: i32, iy: i32, salt: u32) -> f64 {
    let mut h =
        (ix as u32).wrapping_mul(0x8da6b343) ^ (iy as u32).wrapping_mul(0xd8163841) ^ salt.wrapping_mul(0xcb1ab31f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846ca68b);
    h ^= h >> 16;
    (h >> 8) as f64 / 16777216.0
}

/// Value noise at tile point (x, y) on a lattice of `n` cells a pixel's side, wrapping at the pixel's edge.
pub fn road_edge_noise(x: f64, y: f64, n: u32, salt: u32) -> f64 {
    let (qx, qy) = ((x * n as f64) / DIM as f64, (y * n as f64) / DIM as f64);
    let (fx0, fy0) = (qx.floor(), qy.floor());
    let (fx, fy) = (qx - fx0, qy - fy0);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let n = n as i64;
    let m = |i: f64| ((i as i64 % n + n) % n) as i32;
    let a = road_edge_hash(m(fx0), m(fy0), salt);
    let b = road_edge_hash(m(fx0 + 1.0), m(fy0), salt);
    let c = road_edge_hash(m(fx0), m(fy0 + 1.0), salt);
    let d = road_edge_hash(m(fx0 + 1.0), m(fy0 + 1.0), salt);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

/// The rim's wander at (x, y): the octaves summed, each in [-amp, amp].
pub fn road_edge_wander(x: f64, y: f64) -> f64 {
    let mut w = 0.0;
    for (k, &(cells, amp)) in ROAD_EDGE_WANDER.iter().enumerate() {
        w += amp * (2.0 * road_edge_noise(x, y, cells, ROAD_EDGE_SALT + k as u32) - 1.0);
    }
    w
}

fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A neighbour's weight at distance `d` (tiles) from the edge it shares: none past half a tile.
pub fn near_weight(d: f64) -> f64 {
    let w = (0.5 - d).max(0.0);
    (w * w) / (d * d).max(1e-6)
}

/// The paving's share at (x, y) and the tiles the texel draws from: [tile x, tile y, weight].
#[derive(Clone, Debug, PartialEq)]
pub struct RoadEdge {
    pub rho: f64,
    pub draw: Vec<(i32, i32, f64)>,
}

/// roadEdgeAt: the edge at tile point (x, y) of a pixel whose bytes `byte_at` answers.
pub fn road_edge_at(byte_at: impl Fn(i32, i32) -> u8, x: f64, y: f64) -> RoadEdge {
    let cx = (DIM - 1).min((x.floor() as i32).max(0));
    let cy = (DIM - 1).min((y.floor() as i32).max(0));
    let (fx, fy) = (x - cx as f64, y - cy as f64);
    let own = byte_at(cx, cy);
    let ra = is_road_byte(own);
    let whole = RoadEdge { rho: if ra { 1.0 } else { 0.0 }, draw: vec![(cx, cy, 1.0)] };
    if !takes_road_edge(own) {
        return whole;
    }
    let sx = if fx < 0.5 { -1 } else { 1 };
    let sy = if fy < 0.5 { -1 } else { 1 };
    let (bx, by, dcx, dcy, ddx, ddy) = (cx + sx, cy, cx, cy + sy, cx + sx, cy + sy);
    let (db, dc, dd) = (byte_at(bx, by), byte_at(dcx, dcy), byte_at(ddx, ddy));
    let (rb, rc, rd) = (is_road_byte(db), is_road_byte(dc), is_road_byte(dd));
    if ra == rb && ra == rc && ra == rd {
        return whole;
    }
    let (kx, ky) = ((x + 0.5).floor() as i32, (y + 0.5).floor() as i32);
    let (s0, s1) = (x - (kx as f64 - 0.5), y - (ky as f64 - 0.5));
    let wx = |c: i32| if c == kx { s0 } else { 1.0 - s0 };
    let wy = |c: i32| if c == ky { s1 } else { 1.0 - s1 };
    let on = |r: bool, a: i32, b: i32| if r { wx(a) * wy(b) } else { 0.0 };
    let lin = on(ra, cx, cy) + on(rb, bx, by) + on(rc, dcx, dcy) + on(rd, ddx, ddy);
    let rho = smoothstep(0.5 - ROAD_EDGE_SOFT, 0.5 + ROAD_EDGE_SOFT, lin + road_edge_wander(x, y));
    let mine = if ra { rho } else { 1.0 - rho };
    if mine >= 1.0 {
        return RoadEdge { rho, draw: whole.draw };
    }
    let (u, v) = (fx.min(1.0 - fx), fy.min(1.0 - fy));
    let gb = if rb != ra && takes_road_edge(db) { near_weight(u) } else { 0.0 };
    let gc = if rc != ra && takes_road_edge(dc) { near_weight(v) } else { 0.0 };
    let gd = if rd != ra && takes_road_edge(dd) { near_weight((u * u + v * v).sqrt()) } else { 0.0 };
    let gs = gb + gc + gd;
    if gs <= 0.0 {
        return RoadEdge { rho, draw: whole.draw };
    }
    let mut draw = vec![(cx, cy, mine)];
    for (g, tx, ty) in [(gb, bx, by), (gc, dcx, dcy), (gd, ddx, ddy)] {
        if g > 0.0 {
            draw.push((tx, ty, ((1.0 - mine) * g) / gs));
        }
    }
    RoadEdge { rho, draw }
}

/// A point mirrored back into tile (cx, cy): its local [0, 1] coordinates, folded at the tile's edges.
pub fn mirrored_local(cx: f64, cy: f64, x: f64, y: f64) -> [f64; 2] {
    let m = |l: f64| {
        if l < 0.0 {
            -l
        } else if l > 1.0 {
            2.0 - l
        } else {
            l
        }
    };
    [m(x - cx), m(y - cy)]
}
