//! Where a night's gate stands: the scans of suitable ground (the Bay's, `src/systems/gate/gateSite.js`, and a theatre
//! past it, `src/systems/gate/theatreGateSite.js`) and the site a gate's number rolls on them. The world's data comes
//! in through the caller (a map's tables and climate, the spawned dungeons' roll, the Ghostfence and the lava), so
//! these rules read no file.
//!
//! The Bay's scan keys its pixels `y * 1000 + x`: that is the Bay's own data (MapsFile's pixel id, a MapId's low 20
//! bits), as the JS has it. A theatre's scan keys them with `world_pixel_key`.

use std::collections::BTreeMap;

use super::law::{gate_spot_local, omen_ring, pick_gate_pixel, pick_gate_region, OmenRing};

const W: usize = 1000;
const H: usize = 500;

/// src/formats/mapsFile.js LOCATION_TYPES TownCity, TownHamlet, TownVillage: the towns a gate may be reached from.
pub const GATE_TOWN_TYPES: [f64; 3] = [0.0, 1.0, 2.0];
/// How far from its town a gate may stand, map pixels (Chebyshev).
pub const GATE_TOWN_MIN_PX: i64 = 2;
pub const GATE_TOWN_MAX_PX: i64 = 4;
/// A region needs at least this many suitable pixels to hold a gate.
pub const GATE_REGION_MIN_PIXELS: usize = 24;
/// src/formats/mapsTables.js BAY_REGION_COUNT.
pub const BAY_REGION_COUNT: f64 = 62.0;
/// src/systems/wild/wildZone.js WILD_REGION: Cyrodiil's region, the open zone, where no world event stands.
pub const WILD_REGION: f64 = 70.0;
/// src/formats/mapsTables.js CLIMATES.Ocean.
pub const CLIMATE_OCEAN: f64 = 223.0;
/// src/world/terrain/terrainSampler.js BASE_HEIGHT_SCALE.
pub const BASE_HEIGHT_SCALE: f64 = 8.0;
/// src/world/terrain/terrainSampler.js SCALED_OCEAN_ELEVATION: `Math.fround(3.4 * 8)`.
pub const SCALED_OCEAN_ELEVATION: f64 = 27.200_000_762_939_453;

/// `politicClaimed`: is a politic value one of the Bay's provinces (or DFU's Wrothgarian 128 + 105)?
pub fn politic_claimed(pol: f64) -> bool {
    (128.0..128.0 + BAY_REGION_COUNT).contains(&pol) || pol == 128.0 + 105.0
}
/// `gateSeaPixel`: an Ocean climate, or a height byte at or under the ocean's elevation.
pub fn gate_sea_pixel(climate: f64, byte: f64) -> bool {
    climate == CLIMATE_OCEAN || byte * BASE_HEIGHT_SCALE <= SCALED_OCEAN_ELEVATION
}

/// One town a gate may be named by.
#[derive(Debug, Clone, PartialEq)]
pub struct GateTown {
    pub name: String,
    pub px: f64,
    pub py: f64,
    /// The Bay scan's region; on a theatre's site the province's region (a Bay area's own past the Bay).
    pub region: f64,
    /// A theatre scan's area (the Bay's scan: none).
    pub area: Option<f64>,
}

/// One row of a region's location table: its MapId and its location type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapRow {
    pub map_id: f64,
    pub location_type: f64,
}

/// The Bay's map as the scan reads it (src/formats/mapsFile.js and the WOODS heights).
pub trait BayMaps {
    fn region_count(&self) -> usize;
    /// A region's location table and names, `None` for a region with none.
    fn region(&self, r: usize) -> Option<(Vec<MapRow>, Vec<String>)>;
    /// The region's base location count, where the map says one (a location past it is a spawned one).
    fn base_location_count(&self, _r: usize) -> Option<usize> {
        None
    }
    fn climate_index(&self, x: usize, y: usize) -> f64;
    fn politic_index(&self, x: usize, y: usize) -> f64;
    fn region_index_at(&self, x: usize, y: usize) -> f64;
    /// The pixel's height byte; `None` when the scan has no heights (it reads the climate alone).
    fn height_at(&self, _x: usize, _y: usize) -> Option<f64> {
        None
    }
    /// src/world/spawnedDungeons.js `spawnsDungeon(salt, x, y)`.
    fn spawns_dungeon(&self, x: usize, y: usize) -> bool;
}

/// The Bay's suitable pixels by region (each ascending), the towns and each pixel's nearest town (-1 none).
#[derive(Debug, Clone, PartialEq)]
pub struct GateScan {
    pub by_region: BTreeMap<i64, Vec<f64>>,
    pub towns: Vec<GateTown>,
    pub town_at: Vec<i32>,
}

/// `gateScanner`: the Bay's scan in slices.
pub struct GateScanner {
    near: Option<Vec<u8>>,
    town_at: Vec<i32>,
    towns: Vec<GateTown>,
    lists: BTreeMap<i64, Vec<f64>>,
    done: Option<GateScan>,
    y: usize,
}

impl Default for GateScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl GateScanner {
    pub fn new() -> Self {
        GateScanner { near: None, town_at: Vec::new(), towns: Vec::new(), lists: BTreeMap::new(), done: None, y: 1 }
    }
    fn masks(&mut self, maps: &dyn BayMaps) {
        let mut near = vec![0u8; W * H];
        let mut town_at = vec![-1i32; W * H];
        let mut town_dist = vec![255u8; W * H];
        for r in 0..maps.region_count() {
            let Some((table, names)) = maps.region(r) else { continue };
            let base = maps.base_location_count(r).map_or(table.len(), |b| table.len().min(b));
            for (i, row) in table.iter().take(base).enumerate() {
                let id = (crate::js::to_uint32(row.map_id) & 0xfffff) as usize;
                // BAY-OWN: MAPS.BSA's map id keys the Bay's own pixels as y * 1000 + x.
                let (px, py) = (id % 1000, id / 1000);
                if px >= W || py >= H {
                    continue;
                }
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let (x, y) = (px as i64 + dx, py as i64 + dy);
                        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
                            near[y as usize * W + x as usize] = 1;
                        }
                    }
                }
                if !GATE_TOWN_TYPES.contains(&row.location_type) {
                    continue;
                }
                let t = self.towns.len() as i32;
                self.towns.push(GateTown {
                    name: names.get(i).cloned().unwrap_or_default(),
                    px: px as f64,
                    py: py as f64,
                    region: r as f64,
                    area: None,
                });
                for dy in -GATE_TOWN_MAX_PX..=GATE_TOWN_MAX_PX {
                    for dx in -GATE_TOWN_MAX_PX..=GATE_TOWN_MAX_PX {
                        let d = dx.abs().max(dy.abs());
                        if d < GATE_TOWN_MIN_PX {
                            continue;
                        }
                        let (x, y) = (px as i64 + dx, py as i64 + dy);
                        if x < 0 || y < 0 || x as usize >= W || y as usize >= H {
                            continue;
                        }
                        let p = y as usize * W + x as usize;
                        if (d as u8) < town_dist[p] {
                            town_dist[p] = d as u8;
                            town_at[p] = t;
                        }
                    }
                }
            }
        }
        self.near = Some(near);
        self.town_at = town_at;
    }
    fn row(&mut self, maps: &dyn BayMaps) {
        let y = self.y;
        let Some(near) = self.near.as_ref() else { return };
        for x in 1..W - 1 {
            let p = y * W + x;
            if near[p] != 0 || self.town_at[p] < 0 {
                continue;
            }
            if gate_sea_pixel(maps.climate_index(x, y), maps.height_at(x, y).unwrap_or(255.0)) {
                continue;
            }
            if maps.spawns_dungeon(x, y) {
                continue;
            }
            if !politic_claimed(maps.politic_index(x, y)) {
                continue;
            }
            let r = maps.region_index_at(x, y) as i64;
            self.lists.entry(r).or_default().push(p as f64);
        }
    }
    /// One slice: the masks the first time, then rows while `more()` says there is time. The scan once whole.
    pub fn step(&mut self, maps: &dyn BayMaps, more: &mut dyn FnMut() -> bool) -> Option<&GateScan> {
        if self.done.is_none() {
            if self.near.is_none() {
                self.masks(maps);
            }
            loop {
                self.row(maps);
                self.y += 1;
                if !(self.y < H - 1 && more()) {
                    break;
                }
            }
            if self.y < H - 1 {
                return None;
            }
            self.done = Some(GateScan {
                by_region: std::mem::take(&mut self.lists),
                towns: std::mem::take(&mut self.towns),
                town_at: std::mem::take(&mut self.town_at),
            });
        }
        self.done.as_ref()
    }
    /// How far through the rows, 0..1.
    pub fn progress(&self) -> f64 {
        if self.done.is_some() {
            1.0
        } else {
            (self.y as f64 - 1.0) / (H as f64 - 2.0)
        }
    }
}

/// `scanGatePixels`: the whole scan at once.
pub fn scan_gate_pixels(maps: &dyn BayMaps) -> GateScan {
    let mut s = GateScanner::new();
    s.step(maps, &mut || true).cloned().unwrap_or(GateScan {
        by_region: BTreeMap::new(),
        towns: Vec::new(),
        town_at: Vec::new(),
    })
}

/// `gateRegions`: the regions a gate may open in, ascending.
pub fn gate_regions(scan: &GateScan) -> Vec<f64> {
    scan.by_region
        .iter()
        .filter(|(r, l)| **r as f64 != WILD_REGION && l.len() >= GATE_REGION_MIN_PIXELS)
        .map(|(r, _)| *r as f64)
        .collect()
}

/// A gate's site: where it stands, its ring, and the words that name it.
#[derive(Debug, Clone, PartialEq)]
pub struct GateSite {
    pub day: f64,
    pub region: f64,
    /// A theatre scan's area (the Bay's scan: none).
    pub area: Option<f64>,
    pub theatre: Option<f64>,
    pub region_name: String,
    pub px: f64,
    pub py: f64,
    pub town: Option<GateTown>,
    pub spot: [f64; 2],
    pub ring: OmenRing,
    pub near: String,
    pub place: String,
}

/// `findGateSite`: a day's site on the Bay's scan, or `None`. `region_names` src/formats/mapsTables.js REGION_NAMES.
pub fn find_gate_site(day: f64, scan: &GateScan, region_names: &[&str]) -> Option<GateSite> {
    let region = pick_gate_region(day, &gate_regions(scan))?;
    let id = pick_gate_pixel(day, scan.by_region.get(&(region as i64))?)?;
    // BAY-OWN: the Bay's scan keys its pixels as y * W + x.
    let (px, py) = (id % W as f64, (id / W as f64).floor());
    let town =
        scan.town_at.get(id as usize).and_then(|&t| usize::try_from(t).ok()).and_then(|t| scan.towns.get(t)).cloned();
    let spot = gate_spot_local(day);
    let name_of = |r: f64| region_names.get(r as usize).map_or(String::new(), |s| (*s).to_string());
    let region_name = name_of(region);
    let near = town.as_ref().filter(|t| !t.name.is_empty()).map_or_else(|| region_name.clone(), |t| t.name.clone());
    let town_region = town.as_ref().map_or(String::new(), |t| name_of(t.region));
    let place = match &town {
        Some(t) if !t.name.is_empty() && !town_region.is_empty() => format!("{}, {}", t.name, town_region),
        _ => near.clone(),
    };
    Some(GateSite {
        day,
        region,
        area: None,
        theatre: None,
        region_name,
        px,
        py,
        town,
        spot,
        ring: omen_ring(day, px, py, Some(spot)),
        near,
        place,
    })
}

/// src/world/worldWide/worldGrid.js WORLD_PIXEL_SPAN: a pixel the world holds lies within this of the Bay's corner.
pub const WORLD_PIXEL_SPAN: i64 = 8192;
const SIDE: i64 = 2 * WORLD_PIXEL_SPAN;
/// src/world/worldWide/worldGrid.js `inWorldGrid`.
pub fn in_world_grid(px: i64, py: i64) -> bool {
    px.abs() < WORLD_PIXEL_SPAN && py.abs() < WORLD_PIXEL_SPAN
}
/// src/world/worldWide/worldGrid.js `worldPixelKey`.
pub fn world_pixel_key(px: i64, py: i64) -> i64 {
    (py + WORLD_PIXEL_SPAN) * SIDE + (px + WORLD_PIXEL_SPAN)
}
/// src/world/worldWide/worldGrid.js `worldPixelOfKey`.
pub fn world_pixel_of_key(key: i64) -> (i64, i64) {
    (key.rem_euclid(SIDE) - WORLD_PIXEL_SPAN, key.div_euclid(SIDE) - WORLD_PIXEL_SPAN)
}
const BAY_AREA_COUNT: i64 = 62;
const THEATRE_SLOTS: i64 = 16;
const DISTRICTS_ACROSS: i64 = (2 * WORLD_PIXEL_SPAN + 95) / 96;
const AREA_COUNT: i64 = BAY_AREA_COUNT + THEATRE_SLOTS * DISTRICTS_ACROSS * DISTRICTS_ACROSS;
/// src/world/worldWide/worldGrid.js `theatreOfArea`.
pub fn theatre_of_area(a: i64) -> i64 {
    if !(0..AREA_COUNT).contains(&a) {
        -1
    } else if a < BAY_AREA_COUNT {
        0
    } else {
        (a - BAY_AREA_COUNT) % THEATRE_SLOTS + 1
    }
}
/// src/world/worldWide/worldGrid.js `isBayArea`.
pub fn is_bay_area(a: i64) -> bool {
    (0..BAY_AREA_COUNT).contains(&a)
}
/// src/formats/mapsTables.js `regionOfTheatre`: a province's region (61 + t), -1 for none.
pub fn region_of_theatre(t: i64) -> i64 {
    if (1..=9).contains(&t) {
        BAY_AREA_COUNT - 1 + t
    } else {
        -1
    }
}

/// A place a theatre's scan may name a gate by.
#[derive(Debug, Clone, PartialEq)]
pub struct TheatrePlace {
    pub name: String,
    pub px: i64,
    pub py: i64,
    pub area: i64,
    pub kind: f64,
}

/// A theatre's world as its scan reads it.
pub trait TheatreWorld {
    /// Is a place registered at (x, y)?
    fn place_at(&self, x: i64, y: i64) -> bool;
    fn in_theatre(&self, x: i64, y: i64) -> bool;
    /// The area a pixel stands in (`None`, or a negative, for none).
    fn area_at(&self, x: i64, y: i64) -> Option<i64>;
    fn wet(&self, x: i64, y: i64) -> bool;
    /// The Ghostfence's line, Red Mountain's lava, or a spawned dungeon's pixel.
    fn blocked(&self, x: i64, y: i64) -> bool;
}

/// A theatre's suitable pixels by area (world keys, ascending), its towns and each pixel's nearest town.
#[derive(Debug, Clone, PartialEq)]
pub struct TheatreGateScan {
    pub theatre: i64,
    pub by_area: BTreeMap<i64, Vec<f64>>,
    pub towns: Vec<GateTown>,
    pub town_of: BTreeMap<i64, usize>,
}

/// How many ring pixels between two asks of `more`.
pub const THEATRE_SCAN_STEP: usize = 4;

/// `theatreGateScanner`: a theatre's scan in slices.
pub struct TheatreGateScanner {
    theatre: i64,
    list: Vec<GateTown>,
    best: BTreeMap<i64, (i64, usize)>,
    lists: BTreeMap<i64, Vec<f64>>,
    town_of: BTreeMap<i64, usize>,
    keys: Option<Vec<i64>>,
    placed: BTreeMap<i64, bool>,
    done: Option<TheatreGateScan>,
    i: usize,
}

impl TheatreGateScanner {
    pub fn new(theatre: i64) -> Self {
        TheatreGateScanner {
            theatre,
            list: Vec::new(),
            best: BTreeMap::new(),
            lists: BTreeMap::new(),
            town_of: BTreeMap::new(),
            keys: None,
            placed: BTreeMap::new(),
            done: None,
            i: 0,
        }
    }
    fn rings(&mut self, towns: &[TheatrePlace], w: &dyn TheatreWorld) {
        for p in towns {
            if !GATE_TOWN_TYPES.contains(&p.kind) {
                continue;
            }
            let t = self.list.len();
            self.list.push(GateTown {
                name: p.name.clone(),
                px: p.px as f64,
                py: p.py as f64,
                region: p.area as f64,
                area: Some(p.area as f64),
            });
            for dy in -GATE_TOWN_MAX_PX..=GATE_TOWN_MAX_PX {
                for dx in -GATE_TOWN_MAX_PX..=GATE_TOWN_MAX_PX {
                    let d = dx.abs().max(dy.abs());
                    if d < GATE_TOWN_MIN_PX {
                        continue;
                    }
                    let (x, y) = (p.px + dx, p.py + dy);
                    if !in_world_grid(x, y) || !w.in_theatre(x, y) {
                        continue;
                    }
                    let k = world_pixel_key(x, y);
                    if self.best.get(&k).is_none_or(|b| d < b.0) {
                        self.best.insert(k, (d, t));
                    }
                }
            }
        }
        self.keys = Some(self.best.keys().copied().collect());
    }
    fn place_on(&mut self, w: &dyn TheatreWorld, x: i64, y: i64) -> bool {
        if !in_world_grid(x, y) {
            return w.place_at(x, y);
        }
        let k = world_pixel_key(x, y);
        *self.placed.entry(k).or_insert_with(|| w.place_at(x, y))
    }
    fn pixel(&mut self, w: &dyn TheatreWorld, k: i64) {
        let (x, y) = world_pixel_of_key(k);
        let mut near = false;
        'n: for dy in -1..=1 {
            for dx in -1..=1 {
                if self.place_on(w, x + dx, y + dy) {
                    near = true;
                    break 'n;
                }
            }
        }
        if near || w.wet(x, y) || w.blocked(x, y) {
            return;
        }
        let Some(a) = w.area_at(x, y).filter(|a| *a >= 0) else { return };
        self.lists.entry(a).or_default().push(k as f64);
        if let Some(b) = self.best.get(&k) {
            self.town_of.insert(k, b.1);
        }
    }
    /// One slice: the towns' rings once, then the ring pixels while `more()` says there is time (all of them with
    /// `None`). The scan once whole.
    pub fn step(
        &mut self,
        towns: &[TheatrePlace],
        w: &dyn TheatreWorld,
        mut more: Option<&mut dyn FnMut() -> bool>,
    ) -> Option<&TheatreGateScan> {
        if self.done.is_none() {
            if self.keys.is_none() {
                self.rings(towns, w);
            }
            let keys = self.keys.clone().unwrap_or_default();
            while self.i < keys.len() {
                let end = keys.len().min(self.i + THEATRE_SCAN_STEP);
                while self.i < end {
                    self.pixel(w, keys[self.i]);
                    self.i += 1;
                }
                if self.i < keys.len() {
                    if let Some(m) = more.as_mut() {
                        if !m() {
                            return None;
                        }
                    }
                }
            }
            self.done = Some(TheatreGateScan {
                theatre: self.theatre,
                by_area: std::mem::take(&mut self.lists),
                towns: std::mem::take(&mut self.list),
                town_of: std::mem::take(&mut self.town_of),
            });
        }
        self.done.as_ref()
    }
    /// How far through its ring pixels, 0..1.
    pub fn progress(&self) -> f64 {
        match (&self.done, &self.keys) {
            (Some(_), _) => 1.0,
            (None, Some(k)) => self.i as f64 / k.len().max(1) as f64,
            _ => 0.0,
        }
    }
}

/// `theatreGateAreas`: the areas a theatre's gate may open in, ascending - never one of the open zone's theatre.
pub fn theatre_gate_areas(scan: &TheatreGateScan) -> Vec<f64> {
    let wild_theatre = 9;
    scan.by_area
        .iter()
        .filter(|(a, l)| theatre_of_area(**a) != wild_theatre && l.len() >= GATE_REGION_MIN_PIXELS)
        .map(|(a, _)| *a as f64)
        .collect()
}

/// `findTheatreGateSite`: a theatre's gate's site by its number, or `None`. `area_name` src/world/worldWide/worldGrid.js `areaName`.
pub fn find_theatre_gate_site(n: f64, scan: &TheatreGateScan, area_name: &dyn Fn(i64) -> String) -> Option<GateSite> {
    let area = pick_gate_region(n, &theatre_gate_areas(scan))? as i64;
    let k = pick_gate_pixel(n, scan.by_area.get(&area)?)? as i64;
    let (px, py) = world_pixel_of_key(k);
    let town = scan.town_of.get(&k).and_then(|&t| scan.towns.get(t)).map(|t| {
        let a = t.region as i64;
        GateTown {
            name: t.name.clone(),
            px: t.px,
            py: t.py,
            region: if is_bay_area(a) { a as f64 } else { region_of_theatre(scan.theatre) as f64 },
            area: Some(a as f64),
        }
    });
    let town_area = scan.town_of.get(&k).and_then(|&t| scan.towns.get(t)).map(|t| t.region as i64);
    let spot = gate_spot_local(n);
    let region_name = area_name(area);
    let near = town.as_ref().filter(|t| !t.name.is_empty()).map_or_else(|| region_name.clone(), |t| t.name.clone());
    let town_area_name = town_area.map_or(String::new(), area_name);
    let place = match &town {
        Some(t) if !t.name.is_empty() && !town_area_name.is_empty() => format!("{}, {}", t.name, town_area_name),
        _ => near.clone(),
    };
    Some(GateSite {
        day: n,
        region: if is_bay_area(area) { area as f64 } else { region_of_theatre(scan.theatre) as f64 },
        area: Some(area as f64),
        theatre: Some(scan.theatre as f64),
        region_name,
        px: px as f64,
        py: py as f64,
        town,
        spot,
        ring: omen_ring(n, px as f64, py as f64, Some(spot)),
        near,
        place,
    })
}
