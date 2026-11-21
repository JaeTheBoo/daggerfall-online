//! The monuments' words and where they stand (src/world/lefayMonument.js): Julian LeFay's at Gothway Garden's north
//! entrance and Patrick Stewart's on the Imperial City's tower plaza - the plaque, the hover and the read lines
//! (`LEFAY_TEXT`, `STEWART_TEXT`, `LEFAY_ROWS`; the English the text core falls back to), the town each stands in, the
//! spot on a town's walk grid (`discCells`, `lefaySpot`, `northEntrance`, `lefaySpotOf`'s carve and search,
//! `stewartSpot`, `monumentSpotOf`) and the ground it closes to the walkers (`carveLefay`).
//!
//! `lefay_spot_of` takes the walk grid built: src/world/city/cityNavigation.js `setBlockData` over the town's blocks on
//! the enhanced water table (the town host's grid). The stone, the pictures and the flowers' rest are dfo-scene's
//! (`lefay`) and dfo-hosts' (`land::monument`).

use dfo_js::num_str;
use dfo_motor::jsmath::{ceil, cos, floor, hypot2, sin};
use std::f64::consts::PI;

/// The town and its region (MAPS' region index of "Daggerfall").
pub const LEFAY_TOWN: &str = "Gothway Garden";
pub const LEFAY_REGION: i64 = 17;
/// `isLefayTown(loc)`.
pub fn is_lefay_town(region_index: i64, name: &str) -> bool {
    region_index == LEFAY_REGION && name == LEFAY_TOWN
}

/// A monument's words.
#[derive(Clone, Debug, PartialEq)]
pub struct MonumentText {
    pub title: &'static str,
    /// The hover's lines under its title.
    pub subs: &'static [&'static str],
    /// The plaque's engraving, line by line.
    pub plaque: [&'static str; 4],
    /// The inscription read aloud.
    pub read: [&'static str; 3],
    pub laid: &'static str,
    pub steal: &'static str,
}

const TRAVELERS: &str = "Travelers lay flowers at his stone.";
const STEAL: &str = "You leave the flowers where they lie.";

/// LEFAY_TEXT.
pub const LEFAY_TEXT: MonumentText = MonumentText {
    title: "Monument to Julian LeFay",
    subs: &["1965 - 2025", "Father of The Elder Scrolls"],
    plaque: ["JULIAN LEFAY", "1965 - 2025", "FATHER OF", "THE ELDER SCROLLS"],
    read: [
        "Julian LeFay, 1965 - 2025.",
        "Father of The Elder Scrolls, and one of the makers of Daggerfall.",
        TRAVELERS,
    ],
    laid: "You lay flowers for Julian LeFay.",
    steal: STEAL,
};
/// LEFAY_TEXT.years and .epithet.
pub const LEFAY_YEARS: &str = "1965 - 2025";
pub const LEFAY_EPITHET: &str = "Father of The Elder Scrolls";

/// STEWART_TEXT.
pub const STEWART_TEXT: MonumentText = MonumentText {
    title: "Monument to Patrick Stewart",
    subs: &["The voice of Emperor Uriel Septim VII"],
    plaque: ["PATRICK", "STEWART", "THE VOICE OF", "URIEL SEPTIM VII"],
    read: [
        "Patrick Stewart.",
        "He gave his voice to Emperor Uriel Septim VII in The Elder Scrolls IV: Oblivion.",
        TRAVELERS,
    ],
    laid: "You lay flowers for Patrick Stewart.",
    steal: STEAL,
};

/// `count(n)`: the plaque's line for a character that has laid some (English plural: one for 1 and -1).
pub fn count_line(n: f64) -> String {
    let unit = if n.abs() == 1.0 { "flower" } else { "flowers" };
    format!("You have laid {} {unit} here", num_str(n))
}

/// LEFAY_ROWS: the plaque's rows (id, label).
pub const LEFAY_ROWS: [(&str, &str); 2] = [("flowers", "Throw flowers"), ("read", "Read the inscription")];
/// The keys each answers to.
pub const LEFAY_KEY: &str = "monument:lefay";
pub const STEWART_KEY: &str = "monument:stewart";

/// The walk grid's cell (m), half of it, and a road cell's weight (src/world/city/cityNavigation.js).
pub const NAV_CELL: f64 = 1.6;
pub const HALF_CELL: f64 = NAV_CELL / 2.0;
pub const ROAD_WEIGHT: f64 = 15.0;
/// The spot's dials (MONUMENT_*, ENTRANCE_BAND_M).
pub const MONUMENT_CLEAR_M: f64 = 5.8;
pub const MONUMENT_SEARCH_CELLS: f64 = 48.0;
pub const MONUMENT_ROAD_COST: f64 = 0.3;
pub const MONUMENT_CARVE_M: f64 = 3.6;
pub const MONUMENT_WAY_M: f64 = 3.2;
pub const MONUMENT_WAY_IN_M: f64 = 16.0;
pub const ENTRANCE_BAND_M: f64 = 8.0;

/// A town's walk grid as CityNavigation keeps it: a byte a cell, its weight in the high nibble, row `gy` north-up.
#[derive(Clone, Debug, PartialEq)]
pub struct Nav {
    pub width: i64,
    pub height: i64,
    pub grid: Vec<u8>,
}

impl Nav {
    pub fn in_bounds(&self, gx: i64, gy: i64) -> bool {
        gx >= 0 && gy >= 0 && gx < self.width && gy < self.height
    }
    /// `weightAt`: 0 off the grid.
    pub fn weight_at(&self, gx: i64, gy: i64) -> f64 {
        if self.in_bounds(gx, gy) {
            f64::from(self.grid[(gy * self.width + gx) as usize] >> 4)
        } else {
            0.0
        }
    }
}

/// `discCells(m)`: the cell offsets within `m` metres of a cell's centre, nearest first (a stable sort, as V8's).
pub fn disc_cells(m: f64) -> Vec<[i64; 2]> {
    let r = floor(m / NAV_CELL) as i64;
    let mut out = Vec::new();
    for dy in -r..=r {
        for dx in -r..=r {
            if hypot2(dx as f64, dy as f64) * NAV_CELL <= m {
                out.push([dx, dy]);
            }
        }
    }
    out.sort_by(|a, b| hypot2(a[0] as f64, a[1] as f64).partial_cmp(&hypot2(b[0] as f64, b[1] as f64)).unwrap());
    out
}

/// A monument's place on a walk grid: its cell and the cell's centre in the location's frame (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub gx: i64,
    pub gy: i64,
    pub x: f64,
    pub z: f64,
}

fn spot(gx: i64, gy: i64) -> Spot {
    Spot { gx, gy, x: gx as f64 * NAV_CELL + HALF_CELL, z: gy as f64 * NAV_CELL + HALF_CELL }
}

/// `lefaySpot(nav, from)`: the cell nearest the grid's middle (or `from`'s centre) with open ground all round, a road
/// under it costing a little; None when none within the search is open enough.
pub fn lefay_spot(nav: &Nav, from: Option<(i64, i64)>) -> Option<Spot> {
    if nav.width <= 0 || nav.height <= 0 {
        return None;
    }
    let clear = disc_cells(MONUMENT_CLEAR_M);
    let (mx, my) = match from {
        Some((gx, gy)) => (gx as f64 + 0.5, gy as f64 + 0.5),
        None => (nav.width as f64 / 2.0, nav.height as f64 / 2.0),
    };
    let (mut best, mut best_score) = (None, f64::INFINITY);
    let y0 = 0f64.max(floor(my - MONUMENT_SEARCH_CELLS)) as i64;
    let y1 = ((nav.height - 1) as f64).min(ceil(my + MONUMENT_SEARCH_CELLS)) as i64;
    let x0 = 0f64.max(floor(mx - MONUMENT_SEARCH_CELLS)) as i64;
    let x1 = ((nav.width - 1) as f64).min(ceil(mx + MONUMENT_SEARCH_CELLS)) as i64;
    for gy in y0..=y1 {
        for gx in x0..=x1 {
            let d = hypot2(gx as f64 + 0.5 - mx, gy as f64 + 0.5 - my);
            if d > MONUMENT_SEARCH_CELLS || d >= best_score {
                continue;
            }
            let mut roads = 0.0;
            let open = clear.iter().all(|&[dx, dy]| {
                let w = nav.weight_at(gx + dx, gy + dy);
                if w == ROAD_WEIGHT {
                    roads += 1.0;
                }
                w > 0.0
            });
            if !open {
                continue;
            }
            let score = d + roads * MONUMENT_ROAD_COST;
            if score < best_score {
                best_score = score;
                best = Some((gx, gy));
            }
        }
    }
    best.map(|(gx, gy)| spot(gx, gy))
}

/// `northEntrance(nav)`: the way in across the north border (the grid's last rows) nearest its middle - a road run,
/// else an open run three cells wide at least - as its middle on the border ([x, z], facing in: -z). None for none.
pub fn north_entrance(nav: &Nav) -> Option<[f64; 2]> {
    let (w, h) = (nav.width, nav.height);
    let band = 2f64.max(dfo_js::round(ENTRANCE_BAND_M / NAV_CELL)) as i64;
    let runs = |want: &dyn Fn(f64) -> bool, least: i64| {
        let mut out = Vec::new();
        let mut start = -1;
        for gx in 0..=w {
            let ok = gx < w && (0..band).any(|k| want(nav.weight_at(gx, h - 1 - k)));
            if ok && start < 0 {
                start = gx;
            }
            if !ok && start >= 0 {
                if gx - start >= least {
                    out.push([start, gx - 1]);
                }
                start = -1;
            }
        }
        out
    };
    let mut found = runs(&|wt| wt >= ROAD_WEIGHT, 2);
    if found.is_empty() {
        found = runs(&|wt| wt > 0.0, 3);
    }
    let mid = (w - 1) as f64 / 2.0;
    let off = |p: &[i64; 2]| ((p[0] + p[1]) as f64 / 2.0 - mid).abs();
    // V8's sort is stable: the first of the nearest
    found.sort_by(|p, q| off(p).partial_cmp(&off(q)).unwrap());
    let [a, b] = *found.first()?;
    Some([((a + b + 1) as f64 / 2.0) * NAV_CELL, h as f64 * NAV_CELL])
}

/// `closeRound`: every cell whose centre is within `m` of (x, z) closed.
fn close_round(nav: &mut Nav, x: f64, z: f64, m: f64) {
    let r = ceil(m / NAV_CELL) as i64 + 1;
    let (cx, cy) = (floor(x / NAV_CELL) as i64, floor(z / NAV_CELL) as i64);
    for gy in cy - r..=cy + r {
        for gx in cx - r..=cx + r {
            if nav.in_bounds(gx, gy)
                && hypot2(gx as f64 * NAV_CELL + HALF_CELL - x, gy as f64 * NAV_CELL + HALF_CELL - z) <= m
            {
                nav.grid[(gy * nav.width + gx) as usize] = 0;
            }
        }
    }
}

/// `lefaySpotOf(loc)` over the town's walk grid: the way in from the north kept clear and the open ground nearest it;
/// with no way in, nearest the grid's middle. The grid is a copy: the walkers' own is carved by `carve_lefay`.
pub fn lefay_spot_of(nav: &Nav) -> Option<Spot> {
    let Some([wx, wz]) = north_entrance(nav) else { return lefay_spot(nav, None) };
    let mut nav = nav.clone();
    let mut t = 0.0;
    while t <= MONUMENT_WAY_IN_M + 1e-9 {
        close_round(&mut nav, wx, wz - t, MONUMENT_WAY_M);
        t += HALF_CELL;
    }
    let at = (floor(wx / NAV_CELL) as i64, floor((wz - HALF_CELL) / NAV_CELL) as i64);
    lefay_spot(&nav, Some(at))
}

/// world/imperialCity.js `polar(bearing, r)`: x east, z south of the tower's middle.
pub fn polar(b: f64, r: f64) -> [f64; 2] {
    let a = b * PI / 180.0;
    [r * sin(a), -r * cos(a)]
}
/// The Imperial City: slices a side, blocks a side, a block's side (m), the rotunda's radius.
pub const IMPERIAL_SPAN: i64 = 25;
pub const IMPERIAL_CELLS: i64 = 8 * IMPERIAL_SPAN;
pub const BLOCK_M: f64 = 819.2 / 8.0;
pub const PLINTH_R: f64 = 160.0;
/// The centre slice, the tower's.
pub const STEWART_SLICE: i64 = (IMPERIAL_SPAN * IMPERIAL_SPAN - 1) / 2;
/// STEWART_AT: 25 m out from the rotunda's wall at bearing 80.
pub fn stewart_at() -> [f64; 2] {
    polar(80.0, PLINTH_R + 25.0)
}
/// `isStewartSlice(loc)`: the Imperial City's centre slice.
pub fn is_stewart_slice(capital_key: Option<&str>, slice: f64) -> bool {
    capital_key == Some("imperial-city") && slice == STEWART_SLICE as f64
}
/// `stewartSpot()`: STEWART_AT in the centre slice's frame, on a cell's centre.
pub fn stewart_spot() -> Spot {
    let mid = ((IMPERIAL_CELLS / 2) as f64 - ((IMPERIAL_SPAN - 1) / 2) as f64 * 8.0) * BLOCK_M;
    let at = stewart_at();
    spot(floor((mid + at[0]) / NAV_CELL) as i64, floor((mid - at[1]) / NAV_CELL) as i64)
}

/// Which monument stands in a location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Monument {
    Lefay,
    Stewart,
}

/// `monumentSpotOf(dfLocation, loc)`: the Stewart slice's spot, else Gothway Garden's on its grid (`nav`, None while
/// it is not laid out), else none.
pub fn monument_spot_of(stewart_slice: bool, lefay_town: bool, nav: Option<&Nav>) -> Option<(Monument, Spot)> {
    if stewart_slice {
        return Some((Monument::Stewart, stewart_spot()));
    }
    if !lefay_town {
        return None;
    }
    lefay_spot_of(nav?).map(|s| (Monument::Lefay, s))
}

/// `carveLefay(nav, spot)`: every cell within MONUMENT_CARVE_M of the spot closed; how many it closed.
pub fn carve_lefay(nav: &mut Nav, at: &Spot) -> u32 {
    let mut n = 0;
    for [dx, dy] in disc_cells(MONUMENT_CARVE_M) {
        let (gx, gy) = (at.gx + dx, at.gy + dy);
        if !nav.in_bounds(gx, gy) {
            continue;
        }
        let i = (gy * nav.width + gx) as usize;
        if nav.grid[i] != 0 {
            nav.grid[i] = 0;
            n += 1;
        }
    }
    n
}
