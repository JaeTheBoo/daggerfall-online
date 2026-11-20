//! The rooms behind a house's glass (`src/world/windowRoomArt.js`): the eight room styles' colours and patterns, the
//! pieces and cloths, and a window's whole-number seed with the laws read off it (lit at night, curtained, the
//! curtains' edges, a rug). The numbers the real-windows shader is built from; the shader paints the room.

/// Texels per metre on every face of a room.
pub const ROOM_TEXELS_PER_M: u32 = 12;

/// A room style: its name, its eight colours (wall, wall2, wainscot, floor, floor2, ceiling, beam, furniture) and how
/// it lays its faces: [wall pattern (0 plaster, 1 stripes, 2 stone, 3 boards), floor pattern (0 planks, 1 flags,
/// 2 tiles), wainscot, beams].
pub struct RoomStyle {
    pub name: &'static str,
    pub colors: [[u8; 3]; 8],
    pub pattern: [u8; 4],
}

pub const ROOM_STYLES: [RoomStyle; 8] = [
    RoomStyle {
        name: "plaster and oak",
        colors: [
            [182, 160, 124],
            [168, 146, 112],
            [96, 64, 40],
            [118, 82, 50],
            [104, 72, 44],
            [150, 128, 98],
            [78, 52, 32],
            [70, 46, 28],
        ],
        pattern: [0, 0, 1, 1],
    },
    RoomStyle {
        name: "whitewash and flags",
        colors: [
            [196, 190, 172],
            [184, 178, 160],
            [120, 112, 98],
            [112, 108, 100],
            [92, 88, 82],
            [176, 170, 154],
            [96, 72, 48],
            [84, 58, 36],
        ],
        pattern: [0, 1, 0, 1],
    },
    RoomStyle {
        name: "merchant's green",
        colors: [
            [92, 112, 78],
            [104, 124, 88],
            [70, 52, 36],
            [126, 92, 58],
            [110, 80, 50],
            [160, 142, 110],
            [84, 60, 40],
            [64, 40, 26],
        ],
        pattern: [1, 0, 1, 0],
    },
    RoomStyle {
        name: "red ochre",
        colors: [
            [150, 78, 54],
            [138, 70, 48],
            [84, 52, 34],
            [104, 70, 44],
            [90, 60, 38],
            [140, 112, 84],
            [70, 46, 30],
            [58, 36, 22],
        ],
        pattern: [0, 2, 1, 1],
    },
    RoomStyle {
        name: "blue paper",
        colors: [
            [80, 96, 132],
            [104, 120, 158],
            [64, 48, 34],
            [132, 98, 64],
            [116, 84, 54],
            [172, 160, 136],
            [88, 64, 44],
            [72, 48, 30],
        ],
        pattern: [1, 0, 1, 0],
    },
    RoomStyle {
        name: "stone hall",
        colors: [
            [128, 124, 116],
            [112, 108, 100],
            [90, 84, 76],
            [96, 92, 86],
            [80, 76, 70],
            [110, 98, 84],
            [70, 50, 34],
            [80, 56, 34],
        ],
        pattern: [2, 1, 0, 1],
    },
    RoomStyle {
        name: "bare timber",
        colors: [
            [138, 104, 70],
            [124, 92, 60],
            [100, 72, 46],
            [110, 78, 48],
            [96, 68, 42],
            [120, 90, 60],
            [74, 52, 32],
            [66, 44, 26],
        ],
        pattern: [3, 0, 0, 1],
    },
    RoomStyle {
        name: "yellow lime",
        colors: [
            [200, 176, 112],
            [186, 162, 100],
            [108, 78, 50],
            [140, 120, 96],
            [70, 60, 50],
            [184, 170, 140],
            [92, 66, 42],
            [76, 52, 32],
        ],
        pattern: [0, 2, 1, 0],
    },
];

/// What stands against a room's back wall, by index (0 a bare wall).
pub const ROOM_PIECES: [&str; 7] = ["none", "bed", "table", "shelf", "hearth", "painting", "wardrobe"];
/// The cloth: curtains, rugs, blankets, a painting's canvas.
pub const ROOM_FABRICS: [[u8; 3]; 6] =
    [[140, 40, 36], [52, 82, 120], [168, 128, 52], [74, 104, 62], [118, 60, 110], [196, 170, 110]];
/// The hearth's glow at night, sRGB.
pub const ROOM_HEARTH_GLOW: [u8; 3] = [255, 120, 40];

/// A seed in [0, 1) to one of `n`, clamped as the shader's twin.
fn pick(seed: f64, n: usize) -> usize {
    ((seed * n as f64).floor().max(0.0) as usize).min(n - 1)
}
pub fn room_style_of(seed: f64) -> usize {
    pick(seed, ROOM_STYLES.len())
}
pub fn room_piece_of(seed: f64) -> usize {
    pick(seed, ROOM_PIECES.len())
}
pub fn room_fabric_of(seed: f64) -> usize {
    pick(seed, ROOM_FABRICS.len())
}

pub const ROOM_SEED_START: u32 = 0x2545f491;
/// What lifts a seed's inputs above zero: a normal's quarters, and a plane or a tile.
pub const ROOM_SEED_NQ: i32 = 8;
pub const ROOM_SEED_BIAS: i32 = 1 << 30;
pub const ROOM_CURTAIN_SALT: u32 = 0x68e31da4;
/// The lit share (0.62) over 24 bits and the curtained share (0.5) over 16, as whole thresholds.
pub const ROOM_LIT_K: u32 = 10401874;
pub const ROOM_CURTAIN_K: u32 = 32768;
pub const ROOM_CURTAIN_EDGE: [f64; 4] = [0.18, 0.14, 0.82, 0.14];

/// MurmurHash3's block mix.
pub fn seed_mix(h: u32, k: u32) -> u32 {
    let k = k.wrapping_mul(0xcc9e2d51).rotate_left(15).wrapping_mul(0x1b873593);
    (h ^ k).rotate_left(13).wrapping_mul(5).wrapping_add(0xe6546b64)
}

/// MurmurHash3's finish.
pub fn seed_final(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}

/// A window's seed: its wall's normal in quarters, its plane (native units off the model's origin) and its tile.
pub fn room_seed_bits(nqx: i32, nqy: i32, nqz: i32, plane: i32, tx: i32, ty: i32) -> u32 {
    let (nq, b) = (ROOM_SEED_NQ, ROOM_SEED_BIAS);
    let words = [nqx + nq, nqy + nq, nqz + nq, plane.wrapping_add(b), tx.wrapping_add(b), ty.wrapping_add(b)];
    seed_final(words.iter().fold(ROOM_SEED_START, |h, &v| seed_mix(h, v as u32)))
}

/// A night room's lamp burns when its seed's top 24 bits fall under the lit share.
pub fn room_lit_at(h: u32) -> bool {
    h >> 8 < ROOM_LIT_K
}
/// The curtains' own bits, off the seed.
pub fn curtain_bits_of(h: u32) -> u32 {
    seed_final(h ^ ROOM_CURTAIN_SALT)
}
pub fn room_curtained(c: u32) -> bool {
    (c & 0xffff) < ROOM_CURTAIN_K
}
/// The curtains' inner edges, shares of the tile's width: [left, right].
pub fn curtain_edges(c: u32) -> [f64; 2] {
    let e = ROOM_CURTAIN_EDGE;
    [e[0] + e[1] * (((c >> 16) & 0xff) as f64 / 255.0), e[2] - e[3] * ((c >> 24) as f64 / 255.0)]
}
/// A rug lies on the floor when the seed is odd.
pub fn room_rug_at(h: u32) -> bool {
    h & 1 == 1
}

/// The styles' colours flat, style-major: the shader's table.
pub fn room_color_table() -> Vec<[u8; 3]> {
    ROOM_STYLES.iter().flat_map(|s| s.colors).collect()
}
