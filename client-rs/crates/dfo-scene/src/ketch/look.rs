//! `src/world/ketch/ketchLook.js`: the ketch's shared look numbers. The four lights' meanings and the beat (KT_MEANING),
//! the display luma each rung of the value ladder is held to (KT_LADDER), and the palette ramps her pictures are painted
//! and indexed in (KT_PAL): each ramp's ART_PAL.COL indices and the colours painted where the palette is not loaded.

/// A palette ramp: its ART_PAL.COL indices, dark to light, and the colour painted for each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp {
    pub idx: &'static [u8],
    pub fallback: &'static [[f64; 3]],
}

/// KT_MEANING: the lights' colours.
pub mod meaning {
    pub const LAMP: [f64; 3] = [1.0, 0.8, 0.5];
    pub const LAMP_BELOW: [f64; 3] = [1.0, 0.7, 0.4];
    pub const AETHER: [f64; 3] = [0.5, 0.85, 1.0];
    pub const AETHER_TRUE: [f64; 3] = [0.55, 0.9, 1.0];
    pub const EMBER: [f64; 3] = [1.0, 0.4, 0.15];
    pub const RED: [f64; 3] = [1.0, 0.32, 0.26];
    pub const BEAT: [f64; 3] = [1.0, 0.92, 0.62];
}

/// KT_LADDER: the display luma each rung is held to (Y' over the encoded frame).
pub mod ladder {
    pub const DEEP_DAY_MAX: f64 = 0.4;
    pub const DEEP_NIGHT_MAX: f64 = 0.06;
    pub const DECK_NOON_FLOOR_MEAN: f64 = 0.22;
    pub const DECK_NOON_FLOOR_P95: f64 = 0.3;
    pub const DECK_MAX: f64 = 0.5;
    pub const DECK_DUSK_P50: f64 = 0.1;
    pub const DECK_NIGHT_MEAN: f64 = 0.06;
    pub const BELOW_P50: f64 = 0.08;
    pub const BELOW_POOL: f64 = 0.3;
    pub const BELOW_TELEGRAPH_FLOOR: f64 = 0.25;
    pub const CABIN_P50: [f64; 2] = [0.15, 0.35];
    pub const AMBIENT: [f64; 2] = [0.3, 0.45];
    pub const SIGNAL: [f64; 2] = [0.5, 0.8];
    pub const CRITICAL_MIN: f64 = 0.7;
    pub const CRITICAL_PEAK: f64 = 0.85;
}

/// KT_PAL: the ramps.
pub mod pal {
    use super::Ramp;
    pub const DWARVEN: Ramp = Ramp {
        idx: &[159, 158, 156, 154, 152, 150, 148],
        fallback: &[
            [62.0, 44.0, 24.0],
            [70.0, 52.0, 32.0],
            [92.0, 60.0, 24.0],
            [114.0, 96.0, 6.0],
            [138.0, 114.0, 0.0],
            [168.0, 153.0, 0.0],
            [198.0, 186.0, 0.0],
        ],
    };
    pub const RUBBED: Ramp = Ramp { idx: &[18], fallback: &[[196.0, 146.0, 64.0]] };
    pub const GLINT: Ramp = Ramp { idx: &[145], fallback: &[[240.0, 240.0, 48.0]] };
    pub const BURNISHED: Ramp = Ramp {
        idx: &[150, 148, 146, 145],
        fallback: &[[168.0, 153.0, 0.0], [198.0, 186.0, 0.0], [228.0, 222.0, 0.0], [240.0, 240.0, 48.0]],
    };
    pub const RUST: Ramp = Ramp {
        idx: &[191, 190, 189, 187],
        fallback: &[[32.0, 22.0, 14.0], [48.0, 30.0, 12.0], [51.0, 38.0, 18.0], [88.0, 58.0, 22.0]],
    };
    pub const COPPER: Ramp = Ramp {
        idx: &[189, 187, 185, 181, 183, 176],
        fallback: &[
            [51.0, 38.0, 18.0],
            [88.0, 58.0, 22.0],
            [112.0, 84.0, 48.0],
            [138.0, 64.0, 34.0],
            [140.0, 98.0, 40.0],
            [180.0, 108.0, 84.0],
        ],
    };
    pub const VERDIGRIS: Ramp = Ramp {
        idx: &[143, 141, 139, 137, 135, 133],
        fallback: &[
            [52.0, 48.0, 44.0],
            [60.0, 60.0, 66.0],
            [48.0, 72.0, 96.0],
            [48.0, 102.0, 102.0],
            [60.0, 126.0, 126.0],
            [78.0, 144.0, 144.0],
        ],
    };
    pub const STEEL: Ramp = Ramp {
        idx: &[223, 220, 95, 93, 91, 89, 87, 85],
        fallback: &[
            [12.0, 12.0, 14.0],
            [30.0, 27.0, 25.0],
            [40.0, 42.0, 46.0],
            [66.0, 60.0, 54.0],
            [64.0, 68.0, 74.0],
            [86.0, 86.0, 92.0],
            [106.0, 112.0, 120.0],
            [120.0, 120.0, 138.0],
        ],
    };
    pub const STONE: Ramp = Ramp {
        idx: &[79, 77, 75, 73, 71, 69, 67],
        fallback: &[
            [46.0, 42.0, 38.0],
            [72.0, 54.0, 34.0],
            [96.0, 74.0, 46.0],
            [122.0, 98.0, 62.0],
            [150.0, 126.0, 84.0],
            [174.0, 126.0, 78.0],
            [198.0, 156.0, 108.0],
        ],
    };
    pub const AETHER: Ramp = Ramp {
        idx: &[108, 105, 102, 100, 98, 96, 80],
        fallback: &[
            [54.0, 72.0, 90.0],
            [40.0, 96.0, 150.0],
            [66.0, 114.0, 180.0],
            [92.0, 140.0, 210.0],
            [126.0, 162.0, 228.0],
            [170.0, 226.0, 250.0],
            [214.0, 218.0, 226.0],
        ],
    };
    pub const EMBER: Ramp = Ramp {
        idx: &[251, 247, 243, 240, 237, 234, 231],
        fallback: &[
            [86.0, 38.0, 20.0],
            [110.0, 26.0, 12.0],
            [176.0, 58.0, 20.0],
            [192.0, 84.0, 30.0],
            [210.0, 120.0, 60.0],
            [234.0, 156.0, 48.0],
            [255.0, 188.0, 96.0],
        ],
    };
    pub const LAMP: Ramp = Ramp {
        idx: &[15, 13, 10, 5, 2, 1],
        fallback: &[
            [228.0, 184.0, 100.0],
            [246.0, 192.0, 78.0],
            [255.0, 198.0, 84.0],
            [255.0, 204.0, 90.0],
            [246.0, 206.0, 120.0],
            [255.0, 228.0, 132.0],
        ],
    };
    pub const GILT: Ramp = Ramp {
        idx: &[21, 18, 13, 9, 4, 1],
        fallback: &[
            [186.0, 150.0, 78.0],
            [196.0, 146.0, 64.0],
            [246.0, 192.0, 78.0],
            [255.0, 198.0, 102.0],
            [246.0, 204.0, 114.0],
            [255.0, 228.0, 132.0],
        ],
    };
    pub const CLOUD: Ramp = Ramp {
        idx: &[118, 116, 114, 112],
        fallback: &[[138.0, 126.0, 112.0], [160.0, 166.0, 176.0], [182.0, 178.0, 170.0], [214.0, 220.0, 228.0]],
    };
    pub const CLOUD_BLUE: Ramp =
        Ramp { idx: &[83, 81, 80], fallback: &[[150.0, 158.0, 172.0], [186.0, 192.0, 204.0], [214.0, 218.0, 226.0]] };
    pub const FIELD: Ramp = Ramp {
        idx: &[207, 206, 205, 204, 203, 202, 201, 200, 199, 198, 197, 196],
        fallback: &[
            [40.0, 40.0, 46.0],
            [36.0, 56.0, 46.0],
            [50.0, 45.0, 41.0],
            [48.0, 66.0, 30.0],
            [70.0, 88.0, 40.0],
            [54.0, 90.0, 36.0],
            [66.0, 96.0, 36.0],
            [96.0, 106.0, 52.0],
            [84.0, 120.0, 48.0],
            [90.0, 126.0, 54.0],
            [102.0, 138.0, 60.0],
            [108.0, 144.0, 66.0],
        ],
    };
    pub const MEADOW: Ramp = Ramp {
        idx: &[172, 171, 170, 169, 168, 167, 166, 165, 164],
        fallback: &[
            [42.0, 60.0, 42.0],
            [48.0, 66.0, 36.0],
            [54.0, 78.0, 48.0],
            [58.0, 88.0, 70.0],
            [66.0, 102.0, 66.0],
            [78.0, 108.0, 78.0],
            [88.0, 124.0, 98.0],
            [96.0, 132.0, 96.0],
            [108.0, 144.0, 108.0],
        ],
    };
    pub const SOIL: Ramp = Ramp {
        idx: &[79, 77, 75, 73, 71],
        fallback: &[
            [46.0, 42.0, 38.0],
            [72.0, 54.0, 34.0],
            [96.0, 74.0, 46.0],
            [122.0, 98.0, 62.0],
            [150.0, 126.0, 84.0],
        ],
    };
    pub const WATER: Ramp = Ramp {
        idx: &[108, 107, 106, 105, 104],
        fallback: &[
            [54.0, 72.0, 90.0],
            [54.0, 78.0, 102.0],
            [48.0, 84.0, 120.0],
            [40.0, 96.0, 150.0],
            [54.0, 96.0, 156.0],
        ],
    };
}
