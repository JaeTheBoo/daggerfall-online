//! The coast and the ground's soft edges (`src/world/terrain/groundEdge.js`): a marching-squares transition tile drawn
//! as its two kinds' base pictures, the second kind's share the bilinear of its corners moved by a wander and drawn
//! across a soft rim, and Deep Waters' cut along a wandering line inside the clipped tiles. The tables and the field the
//! ground shader is built from; the shader samples them.

use crate::roadedge::road_edge_noise;
use crate::tiles::{convert_tile, lookup_table};
use crate::water::SHORE_FAMILIES;

/// The ground's kinds, a corner's tile data, each its base record.
pub const KIND_WATER: u8 = 0;
pub const KIND_DIRT: u8 = 1;
pub const KIND_GRASS: u8 = 2;
pub const KIND_STONE: u8 = 3;

/// The rim's half width, in share units.
pub const GROUND_EDGE_SOFT: f64 = 0.08;
/// The wander's octaves: (lattice cells a pixel's side, amplitude).
pub const GROUND_EDGE_WANDER: [(u32, f64); 3] = [(32, 0.16), (128, 0.08), (512, 0.04)];
pub const GROUND_EDGE_SALT: u32 = 0x6e1;
/// How far from the line (in share) a point can be anything but one kind.
pub const GROUND_EDGE_REACH: f64 = GROUND_EDGE_SOFT + (0.16 + 0.08 + 0.04);

/// A family by column: its four records, the kind at the unset corners, the kind at the set ones, its lookup ring.
struct Family {
    records: [u8; 4],
    a: u8,
    b: u8,
    ring: u8,
}

const FAMILIES: [Family; 5] = [
    Family { records: SHORE_FAMILIES[0], a: KIND_WATER, b: KIND_DIRT, ring: 0 },
    Family { records: [10, 11, 12, 51], a: KIND_GRASS, b: KIND_DIRT, ring: 1 },
    Family { records: [15, 16, 17, 53], a: KIND_GRASS, b: KIND_STONE, ring: 2 },
    Family { records: SHORE_FAMILIES[1], a: KIND_WATER, b: KIND_GRASS, ring: 0 },
    Family { records: SHORE_FAMILIES[2], a: KIND_WATER, b: KIND_STONE, ring: 0 },
];

/// An entry: 0 for no transition, else 1 | a << 1 | b << 3 | mask << 5.
const fn entry(a: u8, b: u8, mask: u8) -> u16 {
    1 | (a as u16) << 1 | (b as u16) << 3 | (mask as u16) << 5
}

/// buildGroundKindTable: the transitions' corners by converted byte (record << 2 | turn).
pub fn build_ground_kind_table() -> [u16; 256] {
    let mut table = [0u16; 256];
    let lookup = lookup_table();
    for fam in &FAMILIES[..3] {
        for shape in 1u8..15 {
            let raw = lookup[(shape | fam.ring << 4) as usize];
            let k = fam.records.iter().position(|&r| r == raw & 0x3f).unwrap_or_else(|| {
                panic!("ring {}'s shape {shape} wrote record {}, no transition of its family", fam.ring, raw & 0x3f)
            });
            let at = convert_tile(raw) as usize;
            let e = entry(fam.a, fam.b, shape);
            assert!(table[at] == 0 || table[at] == e, "byte {at} written by two shapes");
            table[at] = e;
            // the river painter's twins: the same column, the same turn, the water's land another kind
            if fam.ring == 0 {
                for twin in &FAMILIES[3..] {
                    table[((twin.records[k] as usize) << 2) | (at & 3)] = entry(twin.a, twin.b, shape);
                }
            }
        }
    }
    for fam in &FAMILIES {
        let saddle = (fam.records[3] as usize) << 2;
        for t in [2, 3] {
            if table[saddle | t] == 0 {
                table[saddle | t] = table[saddle | (t - 2)];
            }
        }
    }
    table
}

/// GROUND_KIND_TABLE: the 256 converted bytes' entries, built once.
pub fn ground_kind_table() -> &'static [u16; 256] {
    static T: std::sync::OnceLock<[u16; 256]> = std::sync::OnceLock::new();
    T.get_or_init(build_ground_kind_table)
}

/// A byte's transition: (the kind at the unset corners, the kind at the set ones, the corner mask), or None.
pub fn ground_kinds_of(byte: u8) -> Option<(u8, u8, u8)> {
    let e = ground_kind_table()[byte as usize];
    (e != 0).then_some((((e >> 1) & 3) as u8, ((e >> 3) & 3) as u8, ((e >> 5) & 15) as u8))
}

/// packGroundKinds: two entries a word, as the shader's GE_KINDS (entry i is word i >> 1, its half i & 1).
pub fn pack_ground_kinds(table: &[u16; 256]) -> [u32; 128] {
    let mut words = [0u32; 128];
    for (i, &e) in table.iter().enumerate() {
        words[i >> 1] |= (e as u32) << ((i & 1) * 16);
    }
    words
}

/// The bilinear of a corner mask at (fx, fy) inside a tile: set corners 1, unset 0.
pub fn corner_share(mask: u8, fx: f64, fy: f64) -> f64 {
    let c = |b: u8| ((mask >> b) & 1) as f64;
    let (c00, c10, c01, c11) = (c(0), c(1), c(2), c(3));
    let (top, bottom) = (c00 + (c10 - c00) * fx, c01 + (c11 - c01) * fx);
    top + (bottom - top) * fy
}

/// The wander at a pixel-local point (tiles): the road edge's lattice, on its own salt.
pub fn ground_edge_wander(x: f64, y: f64) -> f64 {
    let mut w = 0.0;
    for (k, &(cells, amp)) in GROUND_EDGE_WANDER.iter().enumerate() {
        w += amp * (2.0 * road_edge_noise(x, y, cells, GROUND_EDGE_SALT + k as u32) - 1.0);
    }
    w
}

fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A corner share moved by the wander at (x, y) and drawn across the rim: 0 to 1.
pub fn edge_share(share: f64, x: f64, y: f64) -> f64 {
    smoothstep(0.5 - GROUND_EDGE_SOFT, 0.5 + GROUND_EDGE_SOFT, share + ground_edge_wander(x, y))
}

/// groundEdgeAt: the blend of a tile's byte at a pixel-local point, (a, b, share), or None for its own picture.
pub fn ground_edge_at(byte: u8, x: f64, y: f64) -> Option<(u8, u8, f64)> {
    let (a, b, mask) = ground_kinds_of(byte)?;
    Some((a, b, edge_share(corner_share(mask, x - x.floor(), y - y.floor()), x, y)))
}

/// Deep Waters' cut: the line the clipped cells' share passes, and the wander's widest move of it.
pub const COAST_CUT_LINE: f64 = 0.875;
pub const COAST_CUT_REACH: f64 = 0.12;
/// The ground's wander carried as +-reach.
pub const COAST_CUT_WANDER: f64 = COAST_CUT_REACH / (GROUND_EDGE_REACH - GROUND_EDGE_SOFT);

/// coastCutAt: (cut, from) at a pixel-local point, `from` the kept cell a kept point of a clipped cell draws.
/// `cut_at(cx, cy)` says whether a cell is clipped (the caller clamps to its tilemap).
pub fn coast_cut_at(cut_at: impl Fn(i32, i32) -> bool, x: f64, y: f64) -> (bool, Option<[i32; 2]>) {
    const D: f64 = 128.0;
    let (cx, cy) = (x.floor().clamp(0.0, D - 1.0) as i32, y.floor().clamp(0.0, D - 1.0) as i32);
    if !cut_at(cx, cy) {
        return (false, None);
    }
    let (fx, fy) = (x - cx as f64, y - cy as f64);
    let (sx, sy) = (if fx < 0.5 { -1 } else { 1 }, if fy < 0.5 { -1 } else { 1 });
    let (cb, cc, cd) = ([cx + sx, cy], [cx, cy + sy], [cx + sx, cy + sy]);
    let (kb, kc, kd) = (cut_at(cb[0], cb[1]), cut_at(cc[0], cc[1]), cut_at(cd[0], cd[1]));
    if kb && kc && kd {
        return (true, None);
    }
    let (kx, ky) = ((x + 0.5).floor(), (y + 0.5).floor());
    let (s0, s1) = (x - (kx - 0.5), y - (ky - 0.5));
    let wx = |c: i32| if c as f64 == kx { s0 } else { 1.0 - s0 };
    let wy = |c: i32| if c as f64 == ky { s1 } else { 1.0 - s1 };
    let w = |k: bool, c: [i32; 2]| if k { wx(c[0]) * wy(c[1]) } else { 0.0 };
    let lin = wx(cx) * wy(cy) + w(kb, cb) + w(kc, cc) + w(kd, cd);
    if lin + COAST_CUT_WANDER * ground_edge_wander(x, y) > COAST_CUT_LINE {
        return (true, None);
    }
    // kept: the nearest kept cell across this corner - its x or y neighbour (the nearer edge first), else the diagonal
    let (u, v) = (fx.min(1.0 - fx), fy.min(1.0 - fy));
    let order = if u <= v { [(kb, cb), (kc, cc)] } else { [(kc, cc), (kb, cb)] };
    let from = order.iter().find(|(k, _)| !k).map_or(cd, |&(_, c)| c);
    (false, Some(from))
}
