//! The snow that never melts (`src/world/peaks/snowcap.js`): the perennial snowline, a height in metres above the sea
//! at every place, set by the land's climate and, past the Bay, by its zone; the cap's cover over it, a steep face shed
//! to rock, the pack's snowline merged with the cap's, Red Mountain's ash kept bare, and the far views' whitening.
//!
//! **Departure:** the zones past the Bay (src/world/tamriel/tamrielBiomes.js tamrielBiomeAt) and Red Mountain's lift
//! (src/world/tamriel/redMountain.js) stand on the continent's trace, which this crate takes as a bake; a host hands them
//! in through [`CapLand`]. The land layer's rows are [`crate::land`]'s, which [`CapLand::row_climate`] reads unless a
//! host answers it itself.

use crate::continent::{bay_edge_distance, SEAM_PX};
use crate::sampler::STREAMING_TERRAIN_SCALE;

/// A line no ground reaches (metres above the sea).
pub const CAP_NONE: f64 = 9000.0;

/// CLIMATE.PAK's climate values (src/formats/mapsTables.js CLIMATES).
pub mod climates {
    pub const OCEAN: i32 = 223;
    pub const DESERT: i32 = 224;
    pub const DESERT2: i32 = 225;
    pub const MOUNTAIN: i32 = 226;
    pub const RAINFOREST: i32 = 227;
    pub const SWAMP: i32 = 228;
    pub const SUBTROPICAL: i32 = 229;
    pub const MOUNTAIN_WOODS: i32 = 230;
    pub const WOODLANDS: i32 = 231;
    pub const HAUNTED_WOODLANDS: i32 = 232;
}
use climates::*;

/// Past the Bay, each zone's perennial line (src/world/tamriel/tamrielBiomes.js BIOMES' keys).
pub const ZONE_LINES: [(&str, f64); 44] = [
    ("skyrimFrozenCoast", 900.0),
    ("skyrimTundra", 1300.0),
    ("skyrimPinewood", 1700.0),
    ("skyrimReach", 1650.0),
    ("skyrimPeaks", 1250.0),
    ("highRockWrothgar", 1300.0),
    ("highRockBangkorai", 1850.0),
    ("highRockRivenspire", 1500.0),
    ("highRockNorthpoint", 1600.0),
    ("hammerfellAlikr", CAP_NONE),
    ("hammerfellCraglorn", 3200.0),
    ("hammerfellCoast", CAP_NONE),
    ("hammerfellDragontail", 2250.0),
    ("summersetVineCoast", CAP_NONE),
    ("summersetAuridon", CAP_NONE),
    ("summersetEtonNir", 1850.0),
    ("valenwoodGrahtwood", CAP_NONE),
    ("valenwoodMalabal", CAP_NONE),
    ("valenwoodGreenshade", CAP_NONE),
    ("valenwoodReapersMarch", CAP_NONE),
    ("elsweyrAnequina", CAP_NONE),
    ("elsweyrPlains", CAP_NONE),
    ("elsweyrPellitine", CAP_NONE),
    ("elsweyrTenmar", CAP_NONE),
    ("blackMarshHist", CAP_NONE),
    ("blackMarshFens", CAP_NONE),
    ("blackMarshMurkmire", CAP_NONE),
    ("blackMarshGloomire", CAP_NONE),
    ("morrowindAshlands", 2500.0),
    ("morrowindGrazelands", 2200.0),
    ("morrowindRedMountain", CAP_NONE),
    ("morrowindAscadian", 2200.0),
    ("morrowindBitterCoast", CAP_NONE),
    ("morrowindStonefalls", 2400.0),
    ("morrowindDeshaan", 2100.0),
    ("morrowindTelvanni", 1750.0),
    ("morrowindVelothiFoot", 1700.0),
    ("morrowindVelothi", 1500.0),
    ("cyrodiilNibenayValley", 2300.0),
    ("cyrodiilNibenay", 2500.0),
    ("cyrodiilBlackwood", CAP_NONE),
    ("cyrodiilColovia", 1900.0),
    ("cyrodiilGoldCoast", 2400.0),
    ("cyrodiilJerall", 1500.0),
];

/// A climate's line: the Bay's own ground, and a zone the table does not name.
pub fn climate_line(climate: i32) -> Option<f64> {
    match climate {
        MOUNTAIN => Some(1350.0),
        MOUNTAIN_WOODS => Some(1600.0),
        WOODLANDS | HAUNTED_WOODLANDS => Some(2100.0),
        DESERT | DESERT2 | RAINFOREST | SUBTROPICAL | SWAMP | OCEAN => Some(CAP_NONE),
        _ => None,
    }
}

/// The Bay's lines rise southward: `RISE` metres more from row `NORTH` to row `SOUTH`.
pub const BAY_NORTH: f64 = 100.0;
pub const BAY_SOUTH: f64 = 420.0;
pub const BAY_RISE: f64 = 500.0;
/// How far the line comes down on the coldest day.
pub const WINTER: f64 = 450.0;
/// The cover's rise about the line.
pub const BAND_BELOW: f64 = 140.0;
pub const BAND_ABOVE: f64 = 180.0;
/// A steep face sheds the cap (src/render/snowCapGlsl.js CAP_FACE): normal y from `held` down to `bare`, from `from` metres
/// under the line to `full` under it.
pub const FACE_BARE: f64 = 0.62;
pub const FACE_HELD: f64 = 0.8;
pub const FACE_FROM: f64 = 500.0;
pub const FACE_FULL: f64 = 150.0;
/// The far views' snow (0-255).
pub const SNOW_RGB: [f64; 3] = [236.0, 240.0, 247.0];
/// The coldest day of the sky's year.
const COLDEST_DAY: f64 = 20.0;

/// What the line reads of the land past the Bay.
pub trait CapLand {
    /// The land layer's row's climate at a pixel, if a row names one: the game's rows by default.
    fn row_climate(&self, px: i32, py: i32) -> Option<i32> {
        crate::land::land_layer().climate_at(px, py)
    }
    /// The pixel's zone: its key and its climate.
    fn zone(&self, px: i32, py: i32) -> Option<(&str, i32)>;
    /// Red Mountain's lift at a pixel (kernel units).
    fn red_mountain_lift(&self, px: i32, py: i32) -> f64;
}

fn smooth01(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}
fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    smooth01((v - a) / (b - a))
}

/// The line at one map pixel (metres above the sea, CAP_NONE none). `climate_at` the host's CLIMATE.PAK value.
pub fn cap_line_of_pixel(px: i32, py: i32, climate_at: &dyn Fn(i32, i32) -> i32, land: &dyn CapLand) -> f64 {
    let woods = climate_line(WOODLANDS).unwrap();
    if bay_edge_distance(px, py) > SEAM_PX {
        let row = land.row_climate(px, py);
        let z = if row.is_none() { land.zone(px, py) } else { None };
        let v = z.and_then(|(key, _)| ZONE_LINES.iter().find(|(k, _)| *k == key).map(|&(_, l)| l));
        let line = v.unwrap_or_else(|| {
            let c = match z {
                Some((_, c)) => c,
                None => row.unwrap_or_else(|| climate_at(px, py)),
            };
            climate_line(c).unwrap_or(woods)
        });
        // the volcano's fire: its ash never holds snow, so the line rides up its cone
        return if line >= CAP_NONE { line } else { line + land.red_mountain_lift(px, py) * STREAMING_TERRAIN_SCALE };
    }
    let base = climate_line(climate_at(px, py)).unwrap_or(woods);
    if base >= CAP_NONE {
        return CAP_NONE;
    }
    base + BAY_RISE * smoothstep(BAY_NORTH, BAY_SOUTH, py as f64)
}

/// The line at a map pixel corner (the north-west corner of pixel (cx, cy)): the mean of the four pixels about it.
pub fn cap_line_at(cx: i32, cy: i32, climate_at: &dyn Fn(i32, i32) -> i32, land: &dyn CapLand) -> f64 {
    (cap_line_of_pixel(cx - 1, cy - 1, climate_at, land)
        + cap_line_of_pixel(cx, cy - 1, climate_at, land)
        + cap_line_of_pixel(cx - 1, cy, climate_at, land)
        + cap_line_of_pixel(cx, cy, climate_at, land))
        / 4.0
}

/// How deep in winter the sky's `day` (0..359) stands: 1 on the coldest day, 0 at midsummer.
pub fn winterness(day: f64) -> f64 {
    0.5 + 0.5 * libm::cos((2.0 * std::f64::consts::PI * (day - COLDEST_DAY)) / 360.0)
}
/// A line on the sky's `day`: lower by WINTER toward the coldest day, never a line out of reach brought down.
pub fn seasonal_line(line: f64, day: f64) -> f64 {
    if line >= CAP_NONE - WINTER {
        line
    } else {
        line - WINTER * winterness(day)
    }
}

/// The cap's cover at `h` metres above the sea under `line`.
pub fn cap_cover(h: f64, line: f64) -> f64 {
    smoothstep(line - BAND_BELOW, line + BAND_ABOVE, h)
}
/// The share of a steep face at `h` (its normal's y `ny`) the cap sheds to rock.
pub fn face_rock(h: f64, ny: f64, line: f64) -> f64 {
    (1.0 - smoothstep(FACE_BARE, FACE_HELD, ny)) * smoothstep(line - FACE_FROM, line - FACE_FULL, h)
}
/// The far views' snow on a vertex: its cap, less the face's rock.
pub fn cap_share(h: f64, ny: f64, line: f64) -> f64 {
    cap_cover(h, line) * (1.0 - face_rock(h, ny, line))
}

/// The cap as a snowline: the [h10, h50, h90] a place's cover crosses at.
pub fn cap_snowline(line: f64) -> [f64; 3] {
    let mid = line + (BAND_ABOVE - BAND_BELOW) / 2.0;
    let half = (BAND_ABOVE + BAND_BELOW) / 2.0;
    [mid - 0.6 * half, mid, mid + 0.6 * half]
}
/// The pack over the cap: each crossing the lower of the pack's and the cap's, in place.
pub fn merge_cap_line(pack: &mut [f64; 3], line: f64) {
    if line.is_nan() || line >= CAP_NONE {
        return;
    }
    let c = cap_snowline(line);
    for k in 0..3 {
        if c[k] < pack[k] {
            pack[k] = c[k];
        }
    }
}

/// The share of the four pixels about map corner (cx, cy) in Red Mountain's zone.
pub fn ash_share_at(cx: i32, cy: i32, land: &dyn CapLand) -> f64 {
    let n = [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)]
        .iter()
        .filter(|&&(x, y)| {
            bay_edge_distance(x, y) > SEAM_PX && land.zone(x, y).is_some_and(|(k, _)| k == "morrowindRedMountain")
        })
        .count();
    n as f64 / 4.0
}
/// A snowline lifted toward `bare` by `share`, in place.
pub fn bare_line(line: &mut [f64; 3], share: f64, bare: f64) {
    if share > 0.0 {
        for v in line.iter_mut() {
            *v += share * (bare - *v);
        }
    }
}

/// A far view's colour under its snow: `rgb` (0-255, at `o`) toward SNOW_RGB by `share`, in place.
pub fn whiten(colors: &mut [u8], o: usize, share: f64) {
    if share.is_nan() || share <= 0.0 {
        return;
    }
    for k in 0..3 {
        let c = colors[o + k] as f64;
        let v = c + (SNOW_RGB[k] - c) * share;
        // Math.round into a byte: a half up
        let f = v.floor();
        colors[o + k] = (if v - f >= 0.5 { f + 1.0 } else { f }) as i64 as u8;
    }
}
