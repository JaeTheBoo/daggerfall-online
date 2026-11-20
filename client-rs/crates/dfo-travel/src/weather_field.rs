//! The weather field (src/systems/weather/weatherField.js): the day's zone words as cells over the land, drifting on
//! the day's wind, seeded by the day so every player under the shared clock sees the same field. Positions are field
//! metres (a map pixel is [`TERRAIN_SIZE`] on a side, x east, z north).

use crate::air::{MAX_MAP_PIXEL_Y, TERRAIN_SIZE};
use crate::travel::climate;
use crate::v8math::{cos, hypot, imul, sin};
use crate::weather::SeededRng;

/// The world's map as the weather reads it: a pixel's climate (None: nothing answers there), and past the Bay the
/// continent's zone over a pixel, its climate and its ash share (src/world/tamriel/tamrielBiomes.js tamrielBiomeAt: the drawing thread's
/// province picture, so the host hands it in).
pub trait Land {
    fn climate_at(&self, px: i64, py: i64) -> Option<i64>;
    fn zone_at(&self, _px: i64, _py: i64) -> Option<(i64, f64)> {
        None
    }
}

/// Native world units to field metres.
pub const NATIVE_TO_METRES: f64 = TERRAIN_SIZE / 32768.0;
pub fn field_from_native(x: f64, z: f64) -> (f64, f64) {
    (x * NATIVE_TO_METRES, z * NATIVE_TO_METRES)
}
pub fn native_from_field(mx: f64, mz: f64) -> (f64, f64) {
    (mx / NATIVE_TO_METRES, mz / NATIVE_TO_METRES)
}
/// The map pixel under a field position (MapsFile's y runs south).
pub fn pixel_of_field(mx: f64, mz: f64) -> (f64, f64) {
    ((mx / TERRAIN_SIZE).floor(), MAX_MAP_PIXEL_Y - 1.0 - (mz / TERRAIN_SIZE).floor())
}
pub(crate) fn px_i(p: (f64, f64)) -> (i64, i64) {
    (p.0 as i64, p.1 as i64)
}
pub fn field_of_pixel_local(px: f64, py: f64, x: f64, z: f64) -> (f64, f64) {
    (px * TERRAIN_SIZE + x, (MAX_MAP_PIXEL_Y - 1.0 - py) * TERRAIN_SIZE + z)
}
pub fn pixel_local_of_field(px: f64, py: f64, mx: f64, mz: f64) -> (f64, f64) {
    (mx - px * TERRAIN_SIZE, mz - (MAX_MAP_PIXEL_Y - 1.0 - py) * TERRAIN_SIZE)
}

/// A cell word: its lattice spacing, its radius range, its coin, the base sky between its cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellWord {
    pub word: &'static str,
    pub spacing: f64,
    pub radius: (f64, f64),
    pub p: f64,
    pub base: &'static str,
    salt: f64,
    rank: u8,
}
/// CELL_WORDS, in the JS's key order.
pub const CELL_WORDS: [CellWord; 5] = [
    CellWord {
        word: "rain",
        spacing: 24000.0,
        radius: (9000.0, 16000.0),
        p: 0.62,
        base: "overcast",
        salt: 1.0,
        rank: 1,
    },
    CellWord {
        word: "thunder",
        spacing: 22000.0,
        radius: (3500.0, 7500.0),
        p: 0.55,
        base: "cloudy",
        salt: 2.0,
        rank: 0,
    },
    CellWord {
        word: "snow",
        spacing: 26000.0,
        radius: (10000.0, 18000.0),
        p: 0.62,
        base: "overcast",
        salt: 3.0,
        rank: 2,
    },
    CellWord {
        word: "sandstorm",
        spacing: 30000.0,
        radius: (8000.0, 14000.0),
        p: 0.5,
        base: "cloudy",
        salt: 4.0,
        rank: 3,
    },
    CellWord {
        word: "ashfall",
        spacing: 30000.0,
        radius: (8000.0, 15000.0),
        p: 0.9,
        base: "overcast",
        salt: 5.0,
        rank: 4,
    },
];
fn cell_word(word: &str) -> Option<&'static CellWord> {
    CELL_WORDS.iter().find(|w| w.word == word)
}
pub const SAND_FROM: [&str; 2] = ["cloudy", "thunder"];
pub const ASH_FROM: [&str; 4] = ["sunny", "cloudy", "overcast", "fog"];
pub const ASH_FIELD_GAIN: f64 = 2.8;
pub const CELL_JITTER: f64 = 0.35;
pub const DRIFT_M_PER_MIN: f64 = 15.0;
pub const FIELD_RANGE_M: f64 = 40000.0;
const FIELD_SEED: i32 = 0x4649_454c;

/// The desert tables' climates, where a sandstorm may seat.
pub fn sand_country(c: Option<i64>) -> bool {
    c == Some(climate::DESERT) || c == Some(climate::DESERT2)
}
/// The ash at a pixel: its zone's where the map wears the zone's climate there; none on the Bay.
pub fn ash_at_pixel(land: &dyn Land, px: i64, py: i64) -> f64 {
    if crate::world::in_bay(px as f64, py as f64) {
        return 0.0;
    }
    match land.zone_at(px, py) {
        Some((c, ash)) if ash > 0.0 && land.climate_at(px, py) == Some(c) => ash,
        _ => 0.0,
    }
}
/// Does a cell of `word` stand on a seat of `climate` under the zone word `zone_word`?
pub fn cell_seats(word: &str, climate: Option<i64>, zone_word: &str, ash: f64, u: f64) -> bool {
    match word {
        "sandstorm" => sand_country(climate) && SAND_FROM.contains(&zone_word),
        "ashfall" => ash > 0.0 && ASH_FROM.contains(&zone_word) && u < ash * ASH_FIELD_GAIN,
        _ => zone_word == word,
    }
}

/// A cell near the player: its drifted centre, radius, word and distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldCell {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub word: &'static str,
    pub d: f64,
}
/// The strongest word the point stands in, the nearest of it.
pub fn worn_cell_of(cells: &[FieldCell]) -> Option<FieldCell> {
    let rank = |w: &str| cell_word(w).map_or(u8::MAX, |c| c.rank);
    let mut inside: Option<FieldCell> = None;
    for c in cells {
        if c.d < c.r && inside.is_none_or(|i| rank(c.word) < rank(i.word)) {
            inside = Some(*c);
        }
    }
    inside
}

/// The day's drift: a heading seeded by the day, the distance so far.
pub fn drift_of_day(day: f64, minute_of_day: f64) -> (f64, f64) {
    let seed = crate::js::to_int32(day * 2_654_435_761.0) ^ FIELD_SEED;
    let mut r = SeededRng::new(seed as u32);
    let h = r.next_f64() * std::f64::consts::PI * 2.0;
    let d = DRIFT_M_PER_MIN * crate::v8math::max(0.0, minute_of_day);
    (cos(h) * d, sin(h) * d)
}

/// A lattice candidate: its undrifted centre, radius, and its own draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub u: f64,
}
/// The candidate at lattice index (gx, gz) for `word` on `day`, or none where the coin says no.
pub fn cell_candidate(word: &str, day: f64, gx: f64, gz: f64) -> Option<Candidate> {
    let w = cell_word(word)?;
    let seed = imul(day, 73_856_093.0)
        ^ imul(gx, 19_349_663.0)
        ^ imul(gz, 83_492_791.0)
        ^ imul(w.salt, 2_971_215_073.0)
        ^ FIELD_SEED;
    let mut r = SeededRng::new(seed as u32);
    if r.next_f64() >= w.p {
        return None;
    }
    let jx = (r.next_f64() - 0.5) * 2.0 * CELL_JITTER;
    let jz = (r.next_f64() - 0.5) * 2.0 * CELL_JITTER;
    let radius = w.radius.0 + r.next_f64() * (w.radius.1 - w.radius.0);
    Some(Candidate { x: (gx + 0.5 + jx) * w.spacing, z: (gz + 0.5 + jz) * w.spacing, r: radius, u: r.next_f64() })
}
/// The base sky a zone word leaves between its cells.
pub fn base_word_of(word: &str) -> &str {
    cell_word(word).map_or(word, |c| c.base)
}

/// The field at a place: the word worn, the zone's word, the cell the point is in and every cell in range.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldAt {
    pub word: String,
    pub zone_word: String,
    pub inside: Option<FieldCell>,
    pub cells: Vec<FieldCell>,
}
/// fieldAt: `word_of_climate` the day's zone word for a climate (the sim's array).
pub fn field_at(
    day: f64,
    minute_of_day: f64,
    at: (f64, f64),
    land: &dyn Land,
    word_of_climate: &dyn Fn(Option<i64>) -> String,
) -> FieldAt {
    let p0 = px_i(pixel_of_field(at.0, at.1));
    let zone_word = word_of_climate(land.climate_at(p0.0, p0.1));
    let drift = drift_of_day(day, minute_of_day);
    let (ux, uz) = (at.0 - drift.0, at.1 - drift.1);
    let mut cells = Vec::new();
    for w in &CELL_WORDS {
        let s = w.spacing;
        let n = (FIELD_RANGE_M / s).ceil() + 1.0;
        let (gx0, gz0) = ((ux / s).floor(), (uz / s).floor());
        let mut gx = gx0 - n;
        while gx <= gx0 + n {
            let mut gz = gz0 - n;
            while gz <= gz0 + n {
                if let Some(c) = cell_candidate(w.word, day, gx, gz) {
                    let (cx, cz) = (c.x + drift.0, c.z + drift.1);
                    let d = hypot(cx - at.0, cz - at.1);
                    if d - c.r <= FIELD_RANGE_M {
                        let p = px_i(pixel_of_field(c.x, c.z));
                        let seat = land.climate_at(p.0, p.1);
                        let ash = if w.word == "ashfall" { ash_at_pixel(land, p.0, p.1) } else { 0.0 };
                        if cell_seats(w.word, seat, &word_of_climate(seat), ash, c.u) {
                            cells.push(FieldCell { x: cx, z: cz, r: c.r, word: w.word, d });
                        }
                    }
                }
                gz += 1.0;
            }
            gx += 1.0;
        }
    }
    dfo_js::sort_by(&mut cells, |a, b| a.d - b.d);
    let inside = worn_cell_of(&cells);
    let word = inside.map_or_else(|| base_word_of(&zone_word).to_string(), |c| c.word.to_string());
    FieldAt { word, zone_word, inside, cells }
}
