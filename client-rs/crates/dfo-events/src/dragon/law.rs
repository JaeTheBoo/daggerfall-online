//! The world-boss dragon's law (`src/net/dragon/dragonLaw.js`): a watch's omen and its rolls, when its dragon lands
//! and leaves, its look, its cell and site, who may be told it, and a site's key. The relay's own judging of cells
//! and fights is the relay's.

use crate::js::{is_integer, is_safe_integer, num_str, round};

pub const DRAGON_WATCH_MS: f64 = 3_600_000.0;
pub const DRAGON_WATCH_ONE_IN: u32 = 3;
pub const DRAGON_LAND_SPAN_MS: f64 = 20.0 * 60_000.0;
pub const DRAGON_STAY_MS: f64 = 40.0 * 60_000.0;
pub const DRAGON_CLIMB_MS: f64 = 15_000.0;
pub const DRAGON_REMAINS_MS: f64 = 10.0 * 60_000.0;
pub const DRAGON_SHINY_ONE_IN: u32 = 20;
/// A cell's side, pixels: the relay's own cells (`wire.js WORLD_CELL`).
pub const DRAGON_CELL_PX: f64 = 16.0;
/// The cells a seed picks from: the continent's frame.
pub const DRAGON_CELLS_CX0: f64 = -54.0;
pub const DRAGON_CELLS_CY0: f64 = -61.0;
pub const DRAGON_CELLS_COLS: u32 = 376;
pub const DRAGON_CELLS_ROWS: u32 = 235;
pub const DRAGON_TELL_PX: f64 = 6.0;
pub const DRAGON_PLACES: f64 = (DRAGON_CELLS_COLS * DRAGON_CELLS_ROWS) as f64;
pub const DRAGON_NATIVE_PER_M: f64 = 40.0;
pub const DRAGON_SITES_MAX: f64 = 3.0;
pub const DRAGON_BRAIN_V: f64 = 3.0;
pub const DRAGON_BRAIN_MIN: f64 = 3.0;
/// Native units a map pixel (`wire.js PIXEL_UNITS`).
const PIXEL_UNITS: f64 = 32768.0;

/// An omen: a watch's number and the relay's seed for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Omen {
    pub w: f64,
    pub s: f64,
}

/// `gateLaw.js gateHash`: each number's `>>> 0` folded in.
pub fn gate_hash(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &n in ns {
        h ^= crate::js::to_uint32(n);
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}

/// `dragonOmenOk`: a watch's number and a whole 32-bit seed.
pub fn dragon_omen_ok(o: Option<Omen>) -> bool {
    o.is_some_and(|o| {
        is_safe_integer(o.w) && o.w >= 0.0 && is_safe_integer(o.s) && o.s >= 0.0 && o.s <= 4_294_967_295.0
    })
}
/// `dragonRoll(o, k)`: roll `k` of an omen.
pub fn dragon_roll(o: Omen, k: f64) -> u32 {
    gate_hash(&[o.s, o.w, k])
}
/// `dragonWatchAt`.
pub fn dragon_watch_at(now_ms: f64) -> f64 {
    (now_ms / DRAGON_WATCH_MS).floor()
}
/// `isDragonOmen`: does this omen bring a dragon down?
pub fn is_dragon_omen(o: Option<Omen>) -> bool {
    dragon_omen_ok(o) && o.is_some_and(|o| dragon_roll(o, 0.0).is_multiple_of(DRAGON_WATCH_ONE_IN))
}
/// `dragonShinyOf`: is its dragon the Aetherbright?
pub fn dragon_shiny_of(o: Omen) -> bool {
    dragon_roll(o, 1.0).is_multiple_of(DRAGON_SHINY_ONE_IN)
}
/// `dragonLookOf`: 0 the brass, 1 the Aetherbright.
pub fn dragon_look_of(o: Omen) -> f64 {
    if dragon_shiny_of(o) {
        1.0
    } else {
        0.0
    }
}
/// `dragonLandOf`: how far into its watch it lands, ms - a whole second its seed rolls.
pub fn dragon_land_of(o: Omen) -> f64 {
    f64::from(dragon_roll(o, 6.0) % (DRAGON_LAND_SPAN_MS / 1000.0) as u32) * 1000.0
}
/// An omen's instants, relay-clock ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragonTimes {
    pub w: f64,
    pub land_at: f64,
    pub leave_at: f64,
}
/// `dragonTimes`.
pub fn dragon_times(o: Omen) -> DragonTimes {
    let land_at = o.w * DRAGON_WATCH_MS + dragon_land_of(o);
    DragonTimes { w: o.w, land_at, leave_at: land_at + DRAGON_STAY_MS }
}
/// `dragonQuietAt`: the latest any dragon of watch `w` lands.
pub fn dragon_quiet_at(w: f64) -> f64 {
    w * DRAGON_WATCH_MS + DRAGON_LAND_SPAN_MS
}
/// `dragonAskEnd`: the last instant a screen may want watch `w`'s word.
pub fn dragon_ask_end(w: f64) -> f64 {
    dragon_quiet_at(w) + DRAGON_STAY_MS + DRAGON_CLIMB_MS + DRAGON_REMAINS_MS
}
/// `dragonWatchesAbout`: this watch and the last.
pub fn dragon_watches_about(now_ms: f64) -> Vec<f64> {
    let w = dragon_watch_at(now_ms);
    if w > 0.0 {
        vec![w, w - 1.0]
    } else {
        vec![w]
    }
}

/// An omen's cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub cx: f64,
    pub cy: f64,
}
/// `dragonCellOf`.
pub fn dragon_cell_of(o: Omen) -> Cell {
    let n = dragon_roll(o, 7.0) % (DRAGON_CELLS_COLS * DRAGON_CELLS_ROWS);
    Cell {
        cx: DRAGON_CELLS_CX0 + f64::from(n % DRAGON_CELLS_COLS),
        cy: DRAGON_CELLS_CY0 + f64::from(n / DRAGON_CELLS_COLS),
    }
}
/// `wire.js mapPixelOfWire`: a native point's map pixel.
pub fn map_pixel_of_wire(x: f64, z: f64) -> (f64, f64) {
    ((x / PIXEL_UNITS).floor(), 499.0 - (z / PIXEL_UNITS).floor())
}
/// `dragonPlaceOf`: a site's place in the cells, or -1 outside them.
pub fn dragon_place_of(sx: f64, sz: f64) -> f64 {
    let (px, py) = map_pixel_of_wire(sx, sz);
    let cx = (px / DRAGON_CELL_PX).floor() - DRAGON_CELLS_CX0;
    let cy = (py / DRAGON_CELL_PX).floor() - DRAGON_CELLS_CY0;
    if cx >= 0.0 && cy >= 0.0 && cx < f64::from(DRAGON_CELLS_COLS) && cy < f64::from(DRAGON_CELLS_ROWS) {
        cy * f64::from(DRAGON_CELLS_COLS) + cx
    } else {
        -1.0
    }
}
/// `dragonToldAt`: may a player on map pixel (px, py) be told this omen - within DRAGON_TELL_PX of its cell?
pub fn dragon_told_at(o: Omen, px: f64, py: f64) -> bool {
    let c = dragon_cell_of(o);
    let (x0, y0) = (c.cx * DRAGON_CELL_PX - DRAGON_TELL_PX, c.cy * DRAGON_CELL_PX - DRAGON_TELL_PX);
    let span = DRAGON_CELL_PX + 2.0 * DRAGON_TELL_PX;
    is_integer(px) && is_integer(py) && px >= x0 && py >= y0 && px < x0 + span && py < y0 + span
}
/// `dragonSitePick`: which of its cell's grounds an omen's site is.
pub fn dragon_site_pick(o: Omen) -> u32 {
    dragon_roll(o, 5.0)
}
/// `pixelCentreNative`: a map pixel's centre, native (x east, z north).
pub fn pixel_centre_native(px: f64, py: f64) -> (f64, f64) {
    ((px + 0.5) * PIXEL_UNITS, (499.0 - py + 0.5) * PIXEL_UNITS)
}
/// `dragonSiteOk`: could an omen's dragon stand at this site - a pixel's centre in its cell?
pub fn dragon_site_ok(o: Omen, sx: f64, sz: f64) -> bool {
    let (px, py) = map_pixel_of_wire(sx, sz);
    let c = pixel_centre_native(px, py);
    let cell = dragon_cell_of(o);
    (px / DRAGON_CELL_PX).floor() == cell.cx && (py / DRAGON_CELL_PX).floor() == cell.cy && sx == c.0 && sz == c.1
}
/// `dragonSiteKey`: a site's native point to the whole unit.
pub fn dragon_site_key(sx: f64, sz: f64) -> String {
    format!("{},{}", num_str(round(sx)), num_str(round(sz)))
}
