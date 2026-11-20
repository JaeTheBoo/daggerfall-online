//! src/world/card/cardTableProp.js: the card table a tavern without one is given - a wooden top on four legs with a felt cloth, and a
//! stool at every seat the table's box seats - and its two painted textures.

use crate::mesh::{ModelMesh, SubMeshDraw};

use super::tables::{seat_spots, Aabb};

/// The JS names its texture archive "cardtable" and its records by name; here the records are numbered.
pub const CARD_TABLE_ARCHIVE: &str = "cardtable";
pub const WOOD_RECORD: u32 = 0;
pub const FELT_RECORD: u32 = 1;
pub const GOLD_FELT_RECORD: u32 = 2;
/// The JS's record names, by number.
pub const RECORD_NAMES: [&str; 3] = ["wood", "felt", "feltgold"];

pub const CARD_TABLE_W: f64 = 1.5;
pub const CARD_TABLE_D: f64 = 1.0;
pub const CARD_TABLE_TOP: f64 = 0.8;
pub const CARD_TABLE_SLAB: f64 = 0.06;
pub const CARD_TABLE_RAIL: f64 = 0.04;
pub const CARD_TABLE_FELT_LIFT: f64 = 0.002;
pub const CARD_TABLE_LEG: f64 = 0.07;
pub const CARD_TABLE_LEG_IN: f64 = 0.1;
pub const STOOL_W: f64 = 0.34;
pub const STOOL_TOP: f64 = 0.48;
pub const STOOL_SEAT: f64 = 0.04;
pub const STOOL_LEG: f64 = 0.04;
pub const STOOL_LEG_IN: f64 = 0.03;
pub const WOOD_TILE_M: f64 = 0.5;
pub const CARD_TABLE_TEX: usize = 64;
pub const FELT_RGB: [u8; 3] = [31, 90, 55];
pub const WOOD_RGB: [u8; 3] = [107, 66, 38];
pub const GOLD_FELT_RGB: [u8; 3] = [118, 26, 34];

pub const CARD_TABLE_BOX: Aabb = Aabb {
    min: [-CARD_TABLE_W / 2.0, 0.0, -CARD_TABLE_D / 2.0],
    max: [CARD_TABLE_W / 2.0, CARD_TABLE_TOP + CARD_TABLE_FELT_LIFT, CARD_TABLE_D / 2.0],
};

#[derive(Default)]
struct Build {
    positions: Vec<f64>,
    normals: Vec<f64>,
    uvs: Vec<f64>,
    wood: Vec<u32>,
    felt: Vec<u32>,
}

impl Build {
    fn quad(&mut self, felt: bool, corners: [[f64; 3]; 4], n: [f64; 3], uv: impl Fn([f64; 3], usize) -> [f64; 2]) {
        let base = (self.positions.len() / 3) as u32;
        for (i, c) in corners.into_iter().enumerate() {
            self.positions.extend(c);
            self.normals.extend(n);
            self.uvs.extend(uv(c, i));
        }
        let out = if felt { &mut self.felt } else { &mut self.wood };
        out.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    }

    /// A wooden box; `upright` tiles its sides with the grain running up.
    #[allow(clippy::too_many_arguments)]
    fn wood_box(&mut self, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, top: bool, upright: bool) {
        let face = |b: &mut Self, corners: [[f64; 3]; 4], n: [f64; 3]| {
            let (u, v) = if n[1] != 0.0 {
                (0, 2)
            } else if upright {
                (1, if n[0] != 0.0 { 2 } else { 0 })
            } else {
                (if n[0] != 0.0 { 2 } else { 0 }, 1)
            };
            b.quad(false, corners, n, |c, _| [c[u] / WOOD_TILE_M, c[v] / WOOD_TILE_M]);
        };
        if top {
            face(self, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, 1.0, 0.0]);
        }
        face(self, [[x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0]], [0.0, -1.0, 0.0]);
        face(self, [[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]], [1.0, 0.0, 0.0]);
        face(self, [[x0, y0, z1], [x0, y0, z0], [x0, y1, z0], [x0, y1, z1]], [-1.0, 0.0, 0.0]);
        face(self, [[x0, y0, z1], [x0, y1, z1], [x1, y1, z1], [x1, y0, z1]], [0.0, 0.0, 1.0]);
        face(self, [[x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [x0, y0, z0]], [0.0, 0.0, -1.0]);
    }

    #[allow(clippy::too_many_arguments)]
    fn legs(&mut self, hx: f64, hz: f64, inset: f64, l: f64, under: f64, ox: f64, oz: f64) {
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let cx = ox + sx * (hx - inset - l / 2.0);
            let cz = oz + sz * (hz - inset - l / 2.0);
            self.wood_box(cx - l / 2.0, cx + l / 2.0, 0.0, under, cz - l / 2.0, cz + l / 2.0, false, true);
        }
    }
}

/// cardTablePropModel: the table and its stools, the wood first (WOOD_RECORD), then the felt (`felt`, FELT_RECORD
/// or GOLD_FELT_RECORD). The draws' archive is 0: the JS's "cardtable".
pub fn card_table_prop_model(felt: u32) -> ModelMesh {
    let mut b = Build::default();
    let (w, d, under) = (CARD_TABLE_W / 2.0, CARD_TABLE_D / 2.0, CARD_TABLE_TOP - CARD_TABLE_SLAB);
    b.wood_box(-w, w, under, CARD_TABLE_TOP, -d, d, true, false);
    b.legs(w, d, CARD_TABLE_LEG_IN, CARD_TABLE_LEG, under, 0.0, 0.0);
    let (sw, s_under) = (STOOL_W / 2.0, STOOL_TOP - STOOL_SEAT);
    for s in seat_spots(&CARD_TABLE_BOX) {
        b.wood_box(s.lx - sw, s.lx + sw, s_under, STOOL_TOP, s.lz - sw, s.lz + sw, true, false);
        b.legs(sw, sw, STOOL_LEG_IN, STOOL_LEG, s_under, s.lx, s.lz);
    }
    let (fw, fd, fy) = (w - CARD_TABLE_RAIL, d - CARD_TABLE_RAIL, CARD_TABLE_TOP + CARD_TABLE_FELT_LIFT);
    const FELT_UV: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    b.quad(true, [[-fw, fy, -fd], [fw, fy, -fd], [fw, fy, fd], [-fw, fy, fd]], [0.0, 1.0, 0.0], |_, i| FELT_UV[i]);
    let (nw, nf) = (b.wood.len() as u32, b.felt.len() as u32);
    let f32s = |v: Vec<f64>| v.into_iter().map(|x| x as f32).collect();
    ModelMesh {
        positions: f32s(b.positions),
        normals: f32s(b.normals),
        uvs: f32s(b.uvs),
        indices: b.wood.into_iter().chain(b.felt).collect(),
        draws: vec![
            SubMeshDraw { archive: 0, record: WOOD_RECORD, start_index: 0, index_count: nw },
            SubMeshDraw { archive: 0, record: felt, start_index: nw, index_count: nf },
        ],
    }
}

/// texelNoise: a texel's hash, 0..1.
pub fn texel_noise(x: i32, y: i32, seed: i32) -> f64 {
    let mut h = (x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ seed.wrapping_mul(2147483647)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f64 / 4294967295.0
}

fn painted(rgb: impl Fn(i32, i32) -> [f64; 3]) -> Vec<u8> {
    let n = CARD_TABLE_TEX;
    let mut colors = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let c = rgb(x as i32, y as i32);
            let o = (y * n + x) * 4;
            // Uint8ClampedArray: clamped, then the nearest (the values here are whole already).
            for k in 0..3 {
                colors[o + k] = c[k].clamp(0.0, 255.0).round_ties_even() as u8;
            }
            colors[o + 3] = 255;
        }
    }
    colors
}

/// paintFelt: the cloth (CARD_TABLE_TEX square, RGBA).
pub fn paint_felt(rgb: [u8; 3]) -> Vec<u8> {
    painted(|x, y| {
        let k = 0.9 + 0.2 * texel_noise(x, y, 1);
        rgb.map(|c| crate::makers::js::round(c as f64 * k))
    })
}

/// paintWood: the grain (CARD_TABLE_TEX square, RGBA).
pub fn paint_wood() -> Vec<u8> {
    painted(|x, y| {
        let k = 0.8 + 0.25 * texel_noise(0, y, 2) + 0.06 * texel_noise(x, y, 3);
        WOOD_RGB.map(|c| crate::makers::js::round(c as f64 * k))
    })
}
