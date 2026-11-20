//! sdHallArt.js: what the hall's stones, lecterns and lights wear (the realm's records 5 to 20), painted in code.

use super::pixel_kit::Rgb;

pub const SD_HALL_ATLAS_RECORD: u32 = 5;
pub const SD_HALL_BAND_RECORD: u32 = 6;
pub const SD_HALL_GOLD_DIM_RECORD: u32 = 7;
pub const SD_HALL_EMBER_DIM_RECORD: u32 = 8;
/// .. 15: the gem at a count of 0 to 6.
pub const SD_HALL_GEM_RECORD: u32 = 9;
pub const SD_HALL_BRIDGE_RECORD: u32 = 16;
pub const SD_HALL_FLASH_RECORD: u32 = 17;

/// SD_HALL_GLOW_RECORD.
pub struct GlowRecords {
    pub brass: u32,
    pub mantella: u32,
    pub fray: u32,
}
pub const SD_HALL_GLOW_RECORD: GlowRecords = GlowRecords { brass: 18, mantella: 19, fray: 20 };

/// SD_GLOW_COLORS (sRGB).
pub struct GlowColors {
    pub brass: Rgb,
    pub mantella: Rgb,
    pub fray: Rgb,
}
pub const SD_GLOW_COLORS: GlowColors =
    GlowColors { brass: [255, 214, 130], mantella: [150, 255, 200], fray: [255, 96, 40] };
pub const SD_FLASH_COLOR: Rgb = [214, 255, 228];

/// An atlas cell: [x, y, w, h], texels, y up.
pub type Cell = [f64; 4];

/// SD_HALL_ATLAS.
pub struct HallAtlas {
    pub size: f64,
    pub stone: Cell,
    pub plinth: Cell,
    pub emblem: [Cell; 6],
    pub banner: [Cell; 6],
    pub ledger: [Cell; 6],
    pub dial: Cell,
    pub handle: Cell,
    pub bronze: Cell,
}

const fn emblem(k: usize) -> Cell {
    [64.0 + 64.0 * (k % 3) as f64, 64.0 * (k / 3) as f64, 64.0, 64.0]
}

pub const SD_HALL_ATLAS: HallAtlas = HallAtlas {
    size: 256.0,
    stone: [0.0, 0.0, 64.0, 128.0],
    plinth: [0.0, 128.0, 64.0, 16.0],
    emblem: [emblem(0), emblem(1), emblem(2), emblem(3), emblem(4), emblem(5)],
    banner: [
        [0.0, 144.0, 32.0, 80.0],
        [32.0, 144.0, 32.0, 80.0],
        [64.0, 144.0, 32.0, 80.0],
        [96.0, 144.0, 32.0, 80.0],
        [128.0, 144.0, 32.0, 80.0],
        [160.0, 144.0, 32.0, 80.0],
    ],
    ledger: [
        [0.0, 226.0, 40.0, 28.0],
        [40.0, 226.0, 40.0, 28.0],
        [80.0, 226.0, 40.0, 28.0],
        [120.0, 226.0, 40.0, 28.0],
        [160.0, 226.0, 40.0, 28.0],
        [200.0, 226.0, 40.0, 28.0],
    ],
    dial: [192.0, 128.0, 64.0, 64.0],
    handle: [192.0, 192.0, 16.0, 32.0],
    bronze: [208.0, 192.0, 16.0, 16.0],
};

/// atlasUv: where (s, t) of a cell falls in the atlas, texel centres first to last.
pub fn atlas_uv(cell: Cell, s: f64, t: f64) -> [f64; 2] {
    [
        (cell[0] + 0.5 + s * (cell[2] - 1.0)) / SD_HALL_ATLAS.size,
        (cell[1] + 0.5 + t * (cell[3] - 1.0)) / SD_HALL_ATLAS.size,
    ]
}

/// SD_BANNER_RAMPS: the kingdoms' cloth.
pub const SD_BANNER_RAMPS: [[Rgb; 5]; 6] = [
    [[34, 12, 12], [56, 20, 18], [82, 30, 26], [110, 44, 36], [138, 62, 50]],
    [[40, 26, 14], [64, 42, 22], [92, 62, 32], [120, 84, 46], [148, 108, 64]],
    [[14, 30, 28], [22, 46, 42], [34, 64, 58], [48, 84, 76], [66, 106, 96]],
    [[24, 24, 22], [40, 38, 34], [58, 55, 50], [80, 76, 68], [104, 98, 88]],
    [[26, 14, 24], [42, 24, 40], [60, 36, 56], [80, 50, 74], [104, 68, 96]],
    [[14, 10, 10], [24, 18, 16], [36, 26, 22], [50, 36, 30], [66, 48, 40]],
];
/// SD_GEM_RAMP: the soul-gem's crystal.
pub const SD_GEM_RAMP: [Rgb; 5] = [[16, 34, 26], [30, 70, 50], [60, 130, 92], [100, 200, 140], [150, 255, 200]];

/// gemGlow: the gem's own light at a count of `n` (0..6).
pub fn gem_glow(n: f64) -> f64 {
    (3.0 + 2.0 * n.clamp(0.0, 6.0)) / 15.0
}

pub const SD_RELIEF_EDGE_GLOW: f64 = 0.04;
