//! The world's map pixels, all of Tamriel (src/world/worldWide/worldGrid.js, src/net/wire.js `worldPixelOk` and
//! `worldRoom`), and the places the travel map finds on them (src/world/worldWide/worldPlaces.js).
//!
//! TAMRIEL-WIDE: a pixel is keyed by `world_pixel_key` and bounded by `world_pixel_ok`, on either side of the Bay's
//! corner. The Bay's own 1000 x 500 map is only `in_bay`.
//!
//! What a pixel past the Bay belongs to (its theatre, a province) is read off the continent's picture, which the
//! drawing thread loads; the places registry is handed that lookup as a function.

use crate::js::JsMath;
use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js;

/// A map pixel's coordinate lies strictly inside this, either way.
pub const WORLD_PIXEL_SPAN: i64 = 8192;
const SIDE: i64 = 2 * WORLD_PIXEL_SPAN;
/// How many keys the grid has.
pub const WORLD_PIXEL_KEYS: i64 = SIDE * SIDE;
/// The Bay's own map (WOODS.WLD).
pub const BAY_W: f64 = 1000.0;
pub const BAY_H: f64 = 500.0;

/// Is (px, py) a pixel of the world: whole numbers inside the span?
pub fn in_world_grid(px: f64, py: f64) -> bool {
    world_pixel_ok(px) && world_pixel_ok(py)
}
/// A map pixel's coordinate: a whole number inside the span.
pub fn world_pixel_ok(v: f64) -> bool {
    js::is_integer(v) && v.abs() < WORLD_PIXEL_SPAN as f64
}
/// The pixel's key: unique on the whole grid.
pub fn world_pixel_key(px: i64, py: i64) -> i64 {
    (py + WORLD_PIXEL_SPAN) * SIDE + (px + WORLD_PIXEL_SPAN)
}
/// The pixel a key names.
pub fn world_pixel_of_key(key: i64) -> (i64, i64) {
    (key % SIDE - WORLD_PIXEL_SPAN, key.div_euclid(SIDE) - WORLD_PIXEL_SPAN)
}
/// Is a point on the Bay's own map? BAY-OWN: the Bay's data is only there.
pub fn in_bay(x: f64, y: f64) -> bool {
    x >= 0.0 && y >= 0.0 && x < BAY_W && y < BAY_H
}
/// The streaming world's cell, in map pixels.
pub const WORLD_CELL: f64 = 16.0;
/// The relay room a pixel's players meet in.
pub fn world_room(px: f64, py: f64) -> String {
    format!("world:{},{}", js::num_str((px / WORLD_CELL).floor()), js::num_str((py / WORLD_CELL).floor()))
}

/// The Bay's theatre; 1..9 are the provinces past it.
pub const BAY_THEATRE: i64 = 0;
pub const THEATRE_COUNT: i64 = 10;
/// The Bay's regions (0..61); the provinces' regions follow (62..70).
pub const BAY_AREA_COUNT: i64 = 62;
const PROVINCE_REGION_COUNT: i64 = 9;
/// A district: a square of map pixels past the Bay that one area covers in one theatre.
pub const DISTRICT_PX: i64 = 96;
pub const DISTRICTS_ACROSS: i64 = (2 * WORLD_PIXEL_SPAN + DISTRICT_PX - 1) / DISTRICT_PX;
const THEATRE_SLOTS: i64 = 16;
/// How many areas there are: the Bay's regions, then a slot a theatre in every district.
pub const AREA_COUNT: i64 = BAY_AREA_COUNT + THEATRE_SLOTS * DISTRICTS_ACROSS * DISTRICTS_ACROSS;

/// The district a pixel stands in.
pub fn district_of(px: i64, py: i64) -> (i64, i64) {
    ((px + WORLD_PIXEL_SPAN).div_euclid(DISTRICT_PX), (py + WORLD_PIXEL_SPAN).div_euclid(DISTRICT_PX))
}
/// The area of theatre `t` in a district, or -1.
pub fn area_of_district(t: i64, cx: i64, cy: i64) -> i64 {
    if t <= BAY_THEATRE || t >= THEATRE_COUNT {
        return -1;
    }
    if cx < 0 || cy < 0 || cx >= DISTRICTS_ACROSS || cy >= DISTRICTS_ACROSS {
        return -1;
    }
    BAY_AREA_COUNT + (t - 1) + THEATRE_SLOTS * (cy * DISTRICTS_ACROSS + cx)
}
/// The theatre an area lies in, or -1.
pub fn theatre_of_area(a: f64) -> i64 {
    if !js::is_integer(a) || a < 0.0 || a >= AREA_COUNT as f64 {
        -1
    } else if a < BAY_AREA_COUNT as f64 {
        BAY_THEATRE
    } else {
        (a as i64 - BAY_AREA_COUNT) % THEATRE_SLOTS + 1
    }
}
/// The district an area past the Bay covers.
pub fn district_of_area(a: f64) -> Option<(i64, i64)> {
    if theatre_of_area(a) <= BAY_THEATRE {
        return None;
    }
    let d = (a as i64 - BAY_AREA_COUNT) / THEATRE_SLOTS;
    Some((d % DISTRICTS_ACROSS, d / DISTRICTS_ACROSS))
}
/// Is an area one of the Bay's regions?
pub fn is_bay_area(a: f64) -> bool {
    js::is_integer(a) && a >= 0.0 && a < BAY_AREA_COUNT as f64
}
/// A province's region (62..70), or -1.
pub fn region_of_theatre(t: i64) -> i64 {
    if (1..=PROVINCE_REGION_COUNT).contains(&t) {
        BAY_AREA_COUNT - 1 + t
    } else {
        -1
    }
}
/// The area a pixel lies in: on the Bay, `region_at`'s region; past it, its theatre's slot in its district.
pub fn area_at(px: i64, py: i64, region_at: impl Fn(i64, i64) -> i64, theatre_at: &dyn Fn(i64, i64) -> i64) -> i64 {
    if in_bay(px as f64, py as f64) {
        return region_at(px, py);
    }
    let (cx, cy) = district_of(px, py);
    area_of_district(theatre_at(px, py), cx, cy)
}

/// A place on the map, as the travel map lists and finds it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub key: i64,
    pub map_id: u32,
    pub name: String,
    pub px: i64,
    pub py: i64,
    #[serde(rename = "type")]
    pub kind: i32,
    /// The Bay's region, or past the Bay its province's; -1 for none.
    pub region: i64,
    pub area: i64,
    pub theatre: i64,
    pub w: f64,
    pub h: f64,
    pub blocks: f64,
    pub port: bool,
    pub dungeon_type: Value,
    pub has_dungeon: bool,
    /// Which list registered it.
    pub source: String,
    pub location: Option<i64>,
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// A place from a row a source lists (its `px`, `py`, `mapId`, `name`, `type`, `region` on the Bay, `area`, `w`, `h`,
/// `port`, `dungeonType`, `hasDungeon`, `location`), or `None` for a row off the grid or with no id. `theatre_at` reads
/// a pixel past the Bay's theatre when the row names no area.
pub fn place_of_row(row: &Value, source: &str, theatre_at: &dyn Fn(i64, i64) -> i64) -> Option<Place> {
    let (px, py) = (num(row.get("px"))?, num(row.get("py"))?);
    let map_id = num(row.get("mapId")).filter(|m| m.is_finite())?;
    if !in_world_grid(px, py) {
        return None;
    }
    let (px, py) = (px as i64, py as i64);
    let bay = in_bay(px as f64, py as f64);
    let int = |k: &str| num(row.get(k)).filter(|v| js::is_integer(*v));
    let bay_region = if bay { int("region").map_or(-1, |r| r as i64) } else { -1 };
    let area = match int("area") {
        Some(a) => a as i64,
        None => area_at(px, py, |_, _| bay_region, theatre_at),
    };
    let theatre = if bay {
        BAY_THEATRE
    } else if area >= 0 {
        theatre_of_area(area as f64)
    } else {
        theatre_at(px, py)
    };
    let region = if bay { bay_region } else { region_of_theatre(theatre) };
    let size = |k: &str| match row.get(k) {
        None | Some(Value::Null) => 1.0,
        Some(v) => v.as_f64().map_or(f64::NAN, |x| x.js_max(1.0)),
    };
    let (w, h) = (size("w"), size("h"));
    let name = match row.get("name") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(v) => v.to_string(),
    };
    Some(Place {
        key: world_pixel_key(px, py),
        map_id: js::to_uint32(map_id),
        name,
        px,
        py,
        kind: js::to_int32(num(row.get("type")).unwrap_or(0.0)),
        region,
        area,
        theatre,
        w,
        h,
        blocks: w * h,
        port: truthy(row.get("port")),
        dungeon_type: match row.get("dungeonType") {
            None | Some(Value::Null) => Value::from(0),
            Some(v) => v.clone(),
        },
        has_dungeon: truthy(row.get("hasDungeon")),
        source: source.to_string(),
        location: num(row.get("location")).filter(|v| js::is_safe_integer(*v)).map(|v| v as i64),
    })
}

/// The most places a pixel source's answers are kept for.
pub const PIXEL_PLACES_KEPT: usize = 65536;

/// A source that answers a pixel's place (a row as `place_of_row` reads it), past the Bay's listed places.
pub type PixelSource = Box<dyn Fn(i64, i64) -> Option<Value>>;
/// A pixel source's way back from a map id to its pixel.
pub type IdPixel = Box<dyn Fn(u32) -> Option<(i64, i64)>>;

#[derive(Default)]
struct Index {
    by_key: HashMap<i64, usize>,
    by_map_id: HashMap<u32, usize>,
    list: Vec<Place>,
    by_area: BTreeMap<i64, Vec<usize>>,
    by_theatre: BTreeMap<i64, Vec<usize>>,
    shadowed: usize,
}

/// Every place the travel map knows, from the sources that list them. The first source registered wins a pixel or an
/// id that two claim (the rest are "shadowed").
pub struct WorldPlaces {
    lists: Vec<(String, Vec<Place>)>,
    pixels: Vec<(String, PixelSource, Option<IdPixel>)>,
    theatre_at: Box<dyn Fn(i64, i64) -> i64>,
    idx: Option<Index>,
    pixel_kept: HashMap<i64, Option<Place>>,
    pixel_by_id: HashMap<u32, Place>,
}

impl WorldPlaces {
    /// A registry reading a pixel's theatre past the Bay with `theatre_at`.
    pub fn new(theatre_at: impl Fn(i64, i64) -> i64 + 'static) -> Self {
        WorldPlaces {
            lists: Vec::new(),
            pixels: Vec::new(),
            theatre_at: Box::new(theatre_at),
            idx: None,
            pixel_kept: HashMap::new(),
            pixel_by_id: HashMap::new(),
        }
    }
    fn moved(&mut self) {
        self.idx = None;
        self.pixel_kept.clear();
        self.pixel_by_id.clear();
    }
    fn build(&mut self) -> &Index {
        if self.idx.is_none() {
            let mut idx = Index::default();
            for (_, rows) in &self.lists {
                for p in rows {
                    if idx.by_key.contains_key(&p.key) || idx.by_map_id.contains_key(&p.map_id) {
                        idx.shadowed += 1;
                        continue;
                    }
                    let i = idx.list.len();
                    idx.by_key.insert(p.key, i);
                    idx.by_map_id.insert(p.map_id, i);
                    idx.by_area.entry(p.area).or_default().push(i);
                    idx.by_theatre.entry(p.theatre).or_default().push(i);
                    idx.list.push(p.clone());
                }
            }
            self.idx = Some(idx);
        }
        self.idx.get_or_insert_with(Index::default)
    }
    /// Lists a source's rows (in place of what it listed before); answers how many were places.
    pub fn register(&mut self, source: &str, rows: &[Value]) -> usize {
        let made: Vec<Place> = rows.iter().filter_map(|r| place_of_row(r, source, &*self.theatre_at)).collect();
        let n = made.len();
        self.pixels.retain(|(s, _, _)| s != source);
        match self.lists.iter_mut().find(|(s, _)| s == source) {
            Some(slot) => slot.1 = made,
            None => self.lists.push((source.to_string(), made)),
        }
        self.moved();
        n
    }
    /// A source that answers pixel by pixel.
    pub fn register_pixels(&mut self, source: &str, read: PixelSource, id_pixel: Option<IdPixel>) {
        self.lists.retain(|(s, _)| s != source);
        match self.pixels.iter_mut().find(|(s, _, _)| s == source) {
            Some(slot) => {
                slot.1 = read;
                slot.2 = id_pixel;
            }
            None => self.pixels.push((source.to_string(), read, id_pixel)),
        }
        self.moved();
    }
    /// Forgets a source.
    pub fn drop_source(&mut self, source: &str) {
        let (a, b) = (self.lists.len(), self.pixels.len());
        self.lists.retain(|(s, _)| s != source);
        self.pixels.retain(|(s, _, _)| s != source);
        if a != self.lists.len() || b != self.pixels.len() {
            self.moved();
        }
    }
    /// Every listed place.
    pub fn all(&mut self) -> Vec<Place> {
        self.build().list.clone()
    }
    /// The place on a pixel, listed or answered.
    pub fn at(&mut self, px: i64, py: i64) -> Option<Place> {
        if !in_world_grid(px as f64, py as f64) {
            return None;
        }
        let key = world_pixel_key(px, py);
        let idx = self.build();
        if let Some(&i) = idx.by_key.get(&key) {
            return Some(idx.list[i].clone());
        }
        if self.pixels.is_empty() {
            return None;
        }
        if let Some(p) = self.pixel_kept.get(&key) {
            return p.clone();
        }
        let mut found = None;
        for (source, read, _) in &self.pixels {
            let Some(row) = read(px, py) else { continue };
            if num(row.get("px")) != Some(px as f64) || num(row.get("py")) != Some(py as f64) {
                continue;
            }
            let Some(made) = place_of_row(&row, source, &*self.theatre_at) else { continue };
            if self.idx.as_ref().is_some_and(|i| i.by_map_id.contains_key(&made.map_id)) {
                continue;
            }
            found = Some(made);
            break;
        }
        if self.pixel_kept.len() >= PIXEL_PLACES_KEPT {
            self.pixel_kept.clear();
        }
        self.pixel_kept.insert(key, found.clone());
        if let Some(p) = &found {
            self.pixel_by_id.insert(p.map_id, p.clone());
        }
        found
    }
    /// The place with a map id.
    pub fn by_map_id(&mut self, map_id: f64) -> Option<Place> {
        let id = js::to_uint32(map_id);
        let idx = self.build();
        if let Some(&i) = idx.by_map_id.get(&id) {
            return Some(idx.list[i].clone());
        }
        if let Some(p) = self.pixel_by_id.get(&id) {
            return Some(p.clone());
        }
        let found: Vec<(i64, i64)> =
            self.pixels.iter().filter_map(|(_, _, f)| f.as_ref().and_then(|f| f(id))).collect();
        found.into_iter().find_map(|(x, y)| self.at(x, y).filter(|p| p.map_id == id))
    }
    /// The places in an area: the listed ones, then (past the Bay) those its district's pixels answer.
    pub fn in_area(&mut self, area: i64) -> Vec<Place> {
        let idx = self.build();
        let mut got: Vec<Place> =
            idx.by_area.get(&area).map(|v| v.iter().map(|&i| idx.list[i].clone()).collect()).unwrap_or_default();
        if self.pixels.is_empty() {
            return got;
        }
        let Some((dx, dy)) = district_of_area(area as f64) else { return got };
        let listed: HashSet<i64> = self.build().by_key.keys().copied().collect();
        let (x0, y0) = (dx * DISTRICT_PX - WORLD_PIXEL_SPAN, dy * DISTRICT_PX - WORLD_PIXEL_SPAN);
        for y in y0..y0 + DISTRICT_PX {
            for x in x0..x0 + DISTRICT_PX {
                if listed.contains(&world_pixel_key(x, y)) {
                    continue;
                }
                if let Some(p) = self.at(x, y).filter(|p| p.area == area) {
                    got.push(p);
                }
            }
        }
        got
    }
    /// The areas with listed places, in order.
    pub fn areas(&mut self) -> Vec<i64> {
        self.build().by_area.keys().copied().filter(|&a| a >= 0).collect()
    }
    /// The listed places in a theatre.
    pub fn in_theatre(&mut self, t: i64) -> Vec<Place> {
        let idx = self.build();
        idx.by_theatre.get(&t).map(|v| v.iter().map(|&i| idx.list[i].clone()).collect()).unwrap_or_default()
    }
    /// The theatres with listed places, in order.
    pub fn theatres(&mut self) -> Vec<i64> {
        self.build().by_theatre.keys().copied().filter(|&t| t >= 0).collect()
    }
    /// The places within `r` pixels (a square), row by row.
    pub fn near(&mut self, px: i64, py: i64, r: i64) -> Vec<Place> {
        let mut got = Vec::new();
        for y in py - r..=py + r {
            for x in px - r..=px + r {
                if let Some(p) = self.at(x, y) {
                    got.push(p);
                }
            }
        }
        got
    }
    /// How many rows two sources both claimed.
    pub fn shadowed(&mut self) -> usize {
        self.build().shadowed
    }
}
