//! `src/world/tamrielPlaces.js` `makeTamrielPlaces`: the places past the Bay on a trace. TAMRIEL1's cities
//! (`src/world/tamriel/tamrielGeography.js` `CITIES`) each stand on their point, or on their province's land nearest it
//! within SNAP_REACH, else are lost. Each province then makes PLACE_COUNTS towns and villages on its land outside the
//! Bay's rectangle, each the farthest of PLACE_TRIES hash draws from every place before it, named off the province's bank.
//!
//! The names are `src/world/tamrielCountry.js` `countryName` for the two kinds made here (a hamlet's and a village's
//! frame, both `%t`: a stem of the bank) on the game's own banks (`src/characters/nameHelper.js`, through dfo-tail's
//! NAME_BANKS and `first_name`); its other kinds' frames are not this item's. The province's bank is dfo-rulesg's
//! `province_name_bank` (`src/world/tamrielPeople.js`). The JS reads the Bay's rectangle off the live fit by default; here
//! the caller hands it in ([`BayRect::of`]). Standing a place on a Bay pixel (`src/world/arenaPlaces.js`) is the
//! host's, past this model.

use std::collections::HashSet;

use dfo_items::dfrandom::DfRandom;
use dfo_js::hash32;
use dfo_motor::jsmath::hypot2;
use dfo_rulesg::tamriel_people::{province_name_bank, BANK_NORD};
use dfo_tail::revenant::data::NAME_BANKS;
use dfo_tail::revenant::record::first_name;
use dfo_terrain::tamriel_land::{Fit, Trace, BAY_H, BAY_W, PICTURE_H, PICTURE_W, PROVINCE_OF_ID};

/// A province's slots in the places' lane.
pub const PLACES_PER_PROVINCE: u32 = 48;
/// The provinces in the lane's order (PROVINCE_OF_ID's 1 to 9).
pub const PLACE_PROVINCES: [&str; 9] = [
    PROVINCE_OF_ID[1],
    PROVINCE_OF_ID[2],
    PROVINCE_OF_ID[3],
    PROVINCE_OF_ID[4],
    PROVINCE_OF_ID[5],
    PROVINCE_OF_ID[6],
    PROVINCE_OF_ID[7],
    PROVINCE_OF_ID[8],
    PROVINCE_OF_ID[9],
];
/// The made towns a province.
pub const PLACE_COUNT_TOWN: u32 = 8;
/// The made villages a province.
pub const PLACE_COUNT_VILLAGE: u32 = 16;
/// The first slot of a province's towns, and of its villages.
pub const TOWN_SLOT: u32 = 16;
pub const VILLAGE_SLOT: u32 = TOWN_SLOT + PLACE_COUNT_TOWN;
/// The draws a made place's point takes.
pub const PLACE_TRIES: u32 = 24;
/// How far, picture pixels, a city off its province's land is moved onto it.
pub const SNAP_REACH: f64 = 24.0;
/// A snapped city stands this far inside the pixel it was moved onto.
pub const SNAP_INSET: f64 = 0.1;
/// How far inside the Bay's rectangle's edge no made place stands.
pub const BAY_MARGIN: f64 = 1.0;
const SALT: u32 = 0x7a12;

/// A city of TAMRIEL1: its name, its province's key, its point on the picture, a capital, set on the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct City {
    pub name: &'static str,
    pub province: &'static str,
    pub at: [f64; 2],
    pub capital: bool,
    pub port: bool,
}

const fn city(name: &'static str, province: &'static str, at: [f64; 2], capital: bool, port: bool) -> City {
    City { name, province, at, capital, port }
}

/// `CITIES`, in TAMRIEL1's order.
pub const CITIES: &[City] = &[
    city("Northpoint", "HighRock", [62.0, 30.0], false, true),
    city("Farrun", "HighRock", [84.0, 28.0], false, false),
    city("Jehanna", "HighRock", [104.0, 28.0], false, true),
    city("Shornhelm", "HighRock", [96.0, 40.0], false, false),
    city("Evermore", "HighRock", [104.0, 58.0], false, false),
    city("Hegathe", "Hammerfell", [50.0, 100.0], true, true),
    city("Elinhir", "Hammerfell", [124.0, 86.0], false, false),
    city("Dragonstar", "Hammerfell", [112.0, 70.0], false, false),
    city("Skaven", "Hammerfell", [92.0, 92.0], false, false),
    city("Taneth", "Hammerfell", [80.0, 113.0], false, true),
    city("Gilane", "Hammerfell", [66.0, 110.0], false, true),
    city("Rihad", "Hammerfell", [90.0, 116.0], false, true),
    city("Solitude", "Skyrim", [136.0, 26.0], true, true),
    city("Windhelm", "Skyrim", [186.0, 26.0], false, true),
    city("Whiterun", "Skyrim", [160.0, 44.0], false, false),
    city("Riften", "Skyrim", [190.0, 62.0], false, false),
    city("Winterhold", "Skyrim", [178.0, 22.0], false, true),
    city("Markarth", "Skyrim", [124.0, 48.0], false, false),
    city("Falkreath", "Skyrim", [156.0, 66.0], false, false),
    city("Dawnstar", "Skyrim", [156.0, 22.0], false, true),
    city("Morthal", "Skyrim", [142.0, 36.0], false, false),
    city("Mournhold", "Morrowind", [250.0, 92.0], true, false),
    city("Blacklight", "Morrowind", [216.0, 30.0], false, false),
    city("Necrom", "Morrowind", [296.0, 60.0], false, true),
    city("Ebonheart", "Morrowind", [248.0, 62.0], false, true),
    city("Tear", "Morrowind", [280.0, 100.0], false, false),
    city("Ald'ruhn", "Morrowind", [246.0, 40.0], false, false),
    city("Vivec", "Morrowind", [252.0, 49.0], false, true),
    city("Imperial City", "Imperial", [171.0, 99.0], true, false),
    city("Anvil", "Imperial", [138.0, 112.0], false, true),
    city("Kvatch", "Imperial", [148.0, 108.0], false, false),
    city("Skingrad", "Imperial", [156.0, 102.0], false, false),
    city("Chorrol", "Imperial", [158.0, 88.0], false, false),
    city("Bruma", "Imperial", [170.0, 78.0], false, false),
    city("Cheydinhal", "Imperial", [200.0, 90.0], false, false),
    city("Bravil", "Imperial", [194.0, 118.0], false, false),
    city("Leyawiin", "Imperial", [200.0, 136.0], false, true),
    city("Helstrom", "BlackMarsh", [254.0, 128.0], true, false),
    city("Stormhold", "BlackMarsh", [232.0, 114.0], false, false),
    city("Gideon", "BlackMarsh", [214.0, 134.0], false, false),
    city("Blackrose", "BlackMarsh", [244.0, 150.0], false, false),
    city("Lilmoth", "BlackMarsh", [254.0, 158.0], false, true),
    city("Soulrest", "BlackMarsh", [232.0, 170.0], false, true),
    city("Archon", "BlackMarsh", [278.0, 124.0], false, true),
    city("Thorn", "BlackMarsh", [280.0, 108.0], false, false),
    city("Torval", "Elsweyr", [156.0, 168.0], true, true),
    city("Senchal", "Elsweyr", [178.0, 168.0], false, true),
    city("Riverhold", "Elsweyr", [158.0, 134.0], false, false),
    city("Dune", "Elsweyr", [154.0, 150.0], false, false),
    city("Rimmen", "Elsweyr", [184.0, 134.0], false, false),
    city("Orcrest", "Elsweyr", [170.0, 140.0], false, false),
    city("Corinthe", "Elsweyr", [166.0, 152.0], false, false),
    city("Falinesti", "Valenwood", [118.0, 150.0], true, false),
    city("Elden Root", "Valenwood", [132.0, 160.0], false, false),
    city("Silvenar", "Valenwood", [140.0, 136.0], false, false),
    city("Haven", "Valenwood", [124.0, 176.0], false, true),
    city("Woodhearth", "Valenwood", [90.0, 160.0], false, true),
    city("Southpoint", "Valenwood", [112.0, 176.0], false, true),
    city("Arenthia", "Valenwood", [136.0, 132.0], false, false),
    city("Alinor", "Sumurset", [38.0, 154.0], true, true),
    city("Cloudrest", "Sumurset", [56.0, 138.0], false, false),
    city("Dusk", "Sumurset", [52.0, 162.0], false, true),
    city("Lillandril", "Sumurset", [36.0, 134.0], false, true),
    city("Shimmerene", "Sumurset", [46.0, 128.0], false, true),
    city("Sunhold", "Sumurset", [50.0, 166.0], false, true),
    city("Firsthold", "Sumurset", [68.0, 120.0], false, true),
    city("Skywatch", "Sumurset", [70.0, 128.0], false, true),
];

/// The Bay's rectangle on the picture grid (`bayPictureRect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BayRect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl BayRect {
    /// `bayPictureRect()` at a fit.
    pub fn of(fit: &Fit) -> BayRect {
        let (x0, y0) = fit.bay_to_picture(0.0, 0.0);
        let (x1, y1) = fit.bay_to_picture(BAY_W, BAY_H);
        BayRect { x0, y0, x1, y1 }
    }
}

/// `provinceLand`: one province's land on a trace, as a predicate over picture points (the pixel under the point).
pub fn province_land<'a>(trace: &'a Trace, key: &str) -> impl Fn(f64, f64) -> bool + 'a {
    let mask: Vec<bool> = (0..trace.w * trace.h)
        .map(|i| trace.land[i] != 0 && PROVINCE_OF_ID.get(trace.province[i] as usize) == Some(&key))
        .collect();
    let (w, h) = (trace.w as f64, trace.h as f64);
    move |x: f64, y: f64| {
        let (px, py) = (x.floor(), y.floor());
        px >= 0.0 && py >= 0.0 && px < w && py < h && mask[py as usize * trace.w + px as usize]
    }
}

/// A snapped point and how far it moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    pub x: f64,
    pub y: f64,
    pub d: f64,
}

/// JS `Math.max(a, b)` / `Math.min(a, b)`: NaN wins.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// `snapToProvince`: a point off its province's land onto the nearest of it within `reach` (SNAP_INSET inside the
/// pixel), or None.
pub fn snap_to_province(x: f64, y: f64, own: &impl Fn(f64, f64) -> bool, reach: f64) -> Option<Snap> {
    if own(x, y) {
        return Some(Snap { x, y, d: 0.0 });
    }
    let mut best = None;
    let mut bd = reach + 1e-9;
    let x0 = js_max(0.0, (x - reach).floor());
    let x1 = js_min(PICTURE_W as f64 - 1.0, (x + reach).floor());
    let y0 = js_max(0.0, (y - reach).floor());
    let y1 = js_min(PICTURE_H as f64 - 1.0, (y + reach).floor());
    let mut py = y0;
    while py <= y1 {
        let mut px = x0;
        while px <= x1 {
            let qx = js_min(js_max(x, px + SNAP_INSET), px + 1.0 - SNAP_INSET);
            let qy = js_min(js_max(y, py + SNAP_INSET), py + 1.0 - SNAP_INSET);
            let d = hypot2(qx - x, qy - y);
            if !(d >= bd || !own(qx, qy)) {
                bd = d;
                best = Some(Snap { x: qx, y: qy, d });
            }
            px += 1.0;
        }
        py += 1.0;
    }
    best
}

/// `provinceCells`: the picture pixels a made place may stand on - the province's land, the pixel's square outside the
/// Bay's rectangle and BAY_MARGIN more - in row order.
pub fn province_cells(own: &impl Fn(f64, f64) -> bool, bay: &BayRect) -> Vec<[u32; 2]> {
    let mut cells = Vec::new();
    for y in 0..PICTURE_H as u32 {
        for x in 0..PICTURE_W as u32 {
            let (fx, fy) = (f64::from(x), f64::from(y));
            if !own(fx + 0.5, fy + 0.5) {
                continue;
            }
            let in_bay = fx + 1.0 > bay.x0 - BAY_MARGIN
                && fx < bay.x1 + BAY_MARGIN
                && fy + 1.0 > bay.y0 - BAY_MARGIN
                && fy < bay.y1 + BAY_MARGIN;
            if !in_bay {
                cells.push([x, y]);
            }
        }
    }
    cells
}

/// `madePoint`: of PLACE_TRIES draws off the province's hash (a cell, then a point a quarter in from its edges), the
/// one farthest from every point in `taken`, the first on a tie; None with no cell.
pub fn made_point(cells: &[[u32; 2]], taken: &[[f64; 2]], p: u32, slot: u32) -> Option<[f64; 2]> {
    if cells.is_empty() {
        return None;
    }
    let mut best = None;
    let mut bd = -1.0;
    for t in 0..PLACE_TRIES {
        let ns = [f64::from(p), f64::from(slot), f64::from(t)];
        let [cx, cy] = cells[(hash32(&[f64::from(SALT), ns[0], ns[1], ns[2]]) as usize) % cells.len()];
        let h = hash32(&[f64::from(SALT ^ 0x55), ns[0], ns[1], ns[2]]);
        let x = f64::from(cx) + 0.25 + 0.5 * (f64::from(h & 0xffff) / 65536.0);
        let y = f64::from(cy) + 0.25 + 0.5 * (f64::from(h >> 16) / 65536.0);
        let d = taken.iter().fold(f64::INFINITY, |d, q| js_min(d, hypot2(q[0] - x, q[1] - y)));
        if d > bd {
            bd = d;
            best = Some([x, y]);
        }
    }
    best
}

fn draw(rng: &mut DfRandom, parts: &[&str]) -> String {
    parts[rng.rand() as usize % parts.len()].to_string()
}

/// NameHelper's `surname(type)` on the game's banks: two parts, a Nord's first two and "sen"; a Redguard's none.
fn surname(rng: &mut DfRandom, bank: u8) -> String {
    let set = |i: usize| NAME_BANKS[bank as usize][i];
    match bank {
        0 | 3..=7 => draw(rng, set(4)) + &draw(rng, set(5)),
        BANK_NORD => draw(rng, set(0)) + &draw(rng, set(1)) + "sen",
        _ => String::new(),
    }
}

/// `countryName(type, bank, seed)` for a hamlet or a village (both frames `%t`): one draw of the frame, then the
/// bank's surname-like stem - a Nord's without its 'sen', a Redguard's a first name of a drawn gender.
pub fn town_name(bank: u8, seed: u32) -> String {
    let mut rng = DfRandom::new(seed);
    rng.rand(); // the frame's draw: the one frame '%t'
    let s = surname(&mut rng, bank);
    if s.is_empty() {
        let female = rng.rand() & 1 != 0;
        return first_name(&mut rng, bank as usize, female);
    }
    if bank == BANK_NORD && s.ends_with("sen") && s.encode_utf16().count() > 3 {
        return s[..s.len() - 3].to_string();
    }
    s
}

/// `madeName`: a made place's name off its province's bank, drawn again past a name `used` has; empty after eight
/// draws that all were. The JS takes the location type too; a hamlet's and a village's frames are the same, so the
/// name is.
pub fn made_name(bank: u8, p: u32, slot: u32, used: &HashSet<String>) -> String {
    for k in 0..8u32 {
        let name = town_name(bank, hash32(&[f64::from(SALT), f64::from(p), f64::from(slot), f64::from(100 + k)]));
        if !name.is_empty() && !used.contains(&name) {
            return name;
        }
    }
    String::new()
}

/// A place's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    CityState,
    Town,
    Village,
}

impl Kind {
    /// The JS's `kind` string.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::CityState => "city-state",
            Kind::Town => "town",
            Kind::Village => "village",
        }
    }
}

/// A place on the picture grid: `snapped` how far a city was moved (None on a lost city, which keeps its point).
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub province: &'static str,
    pub province_index: u32,
    pub id: u32,
    pub kind: Kind,
    pub name: String,
    pub port: bool,
    pub px: f64,
    pub py: f64,
    pub snapped: Option<f64>,
}

/// A province's entry: its index, key, and the cells its made places may stand on.
#[derive(Clone, Debug, PartialEq)]
pub struct ProvinceCells {
    pub index: u32,
    pub key: &'static str,
    pub cells: usize,
}

/// `makeTamrielPlaces`' answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TamrielPlaces {
    pub provinces: Vec<ProvinceCells>,
    pub places: Vec<Place>,
    pub lost: Vec<Place>,
}

/// `makeTamrielPlaces(trace, bay)`: every province's cities and made places on a trace, the cities no land took in
/// `lost`. No trace, none.
pub fn make_tamriel_places(trace: Option<&Trace>, bay: &BayRect) -> TamrielPlaces {
    let mut out = TamrielPlaces::default();
    let Some(trace) = trace else { return out };
    let mut used: HashSet<String> = CITIES.iter().map(|c| c.name.to_string()).collect();
    for (p, key) in (0u32..).zip(PLACE_PROVINCES) {
        let own = province_land(trace, key);
        let mut mine: Vec<Place> = Vec::new();
        for (id, c) in (0u32..).zip(CITIES.iter().filter(|c| c.province == key)) {
            let place = |px, py, snapped| Place {
                province: key,
                province_index: p,
                id,
                kind: Kind::CityState,
                name: c.name.to_string(),
                port: c.port,
                px,
                py,
                snapped,
            };
            match snap_to_province(c.at[0], c.at[1], &own, SNAP_REACH) {
                Some(at) => mine.push(place(at.x, at.y, Some(at.d))),
                None => out.lost.push(place(c.at[0], c.at[1], None)),
            }
        }
        let cells = province_cells(&own, bay);
        out.provinces.push(ProvinceCells { index: p, key, cells: cells.len() });
        let bank = province_name_bank(key);
        for (kind, count, first) in
            [(Kind::Town, PLACE_COUNT_TOWN, TOWN_SLOT), (Kind::Village, PLACE_COUNT_VILLAGE, VILLAGE_SLOT)]
        {
            for i in 0..count {
                let slot = first + i;
                let taken: Vec<[f64; 2]> = mine.iter().map(|q| [q.px, q.py]).collect();
                let Some([x, y]) = made_point(&cells, &taken, p, slot) else { break };
                let name = bank.map_or_else(String::new, |b| made_name(b, p, slot, &used));
                if name.is_empty() {
                    continue;
                }
                used.insert(name.clone());
                mine.push(Place {
                    province: key,
                    province_index: p,
                    id: slot,
                    kind,
                    name,
                    port: false,
                    px: x,
                    py: y,
                    snapped: Some(0.0),
                });
            }
        }
        out.places.append(&mut mine);
    }
    out
}
