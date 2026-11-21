//! pkg-worldhosts: the map places' host (src/scenes/mapPlacesHost.js): the stores dfo-ruleso `map_places` reads -
//! the Bay's MAPS.BSA rows by pixel (the last on a pixel, as the location index keeps it) and past the Bay the stood
//! Arena places and the countryside's (the places bake) - and its answers, `tvPlaceSummary` and `carriageTown`.
//!
//! The day's zone halls (`hall`) are zoneHallsHost.js's picks over the open zone's sources
//! (online/wild_book.rs), stood by [`MapPlaces::tick_halls`]. The travel map window (screenart.rs
//! TravelWorld::place_at) asks its summary with the character's discovered set; the held map's marks ask
//! `carriageTown` (heldMap.js carriageAt).
//!
//! Past the Bay a capital's slices are its plan's (each named as its capital, a street known once found).
//! Past the Veil an isle's port or ruin is its own place (etherPlaces.js etherPlaceIsle), known once charted or found.
//! shortcut: an isle's place is answered as its clone (no index row is built for it).
//! The charted isles are the save's captain ledger (`modData.Captain.ether.charted`), fed by the client
//! ([`feed_charted`]) and copied in as the travel map opens.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_ruleso::map_places::{tv_place_summary, BayRow, CarriageTowns, Loc, MapPlacesHost, PlaceSummary, ProvinceRow};
use dfo_scene::places::{arena_place_id, country_ordinal, country_place_id, PlacesBake};

/// A Bay pixel's MAPS.BSA row: its region and location, its map row.
#[derive(Clone, Debug)]
struct BayPlace {
    region: usize,
    location: usize,
    row: BayRow,
    name: String,
    location_type: u32,
}

/// The stores, read once.
#[derive(Default)]
pub struct MapPlaces {
    maps: Option<[Vec<u8>; 3]>,
    bay: HashMap<(i64, i64), BayPlace>,
    past: HashMap<(i64, i64), ProvinceRow>,
    by_id: HashMap<u32, (f64, f64)>,
    /// The discovered keys (systems/discovery.js discoveryKeyOf).
    pub discovered: HashSet<u64>,
    carriages: CarriageTowns,
    arena2: Option<PathBuf>,
    /// The day's zone halls (zoneHallsHost.js activeOf), the day they were picked, and the sources they stand from.
    halls: Vec<dfo_arena::wild::halls::WildHall>,
    hall_day: Option<f64>,
    wild: Option<Arc<crate::online::wild_book::WildSources>>,
    /// Each Bay place's exterior block names, read from MAPS.BSA once on the first carriage ask.
    blocks: std::sync::OnceLock<HashMap<(i64, i64), Vec<String>>>,
    // pkg-winrows-ether
    /// The captain's charted isles (`"cx,cy"` keys, captainLedger.js isCharted).
    pub charted: HashSet<String>,
}

fn arena_kind(kind: &str) -> f64 {
    dfo_ruleso::arena_places::arena_kind_type(kind).unwrap_or(2.0)
}

impl MapPlaces {
    /// The Bay's rows off `arena2`'s MAPS.BSA and the places past it off the bake; either missing leaves its half empty.
    pub fn load(arena2: &Path) -> MapPlaces {
        let mut m = MapPlaces { arena2: Some(arena2.to_path_buf()), ..MapPlaces::default() };
        if let Ok(bytes) = crate::places::maps_bytes(arena2) {
            if let Ok(maps) = MapsFile::new(&bytes[0], &bytes[1], &bytes[2]) {
                for r in 0..maps.region_count() {
                    let Ok(reg) = maps.region(r) else { continue };
                    for (l, e) in reg.map_table.iter().enumerate() {
                        let (x, y) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                        let row = BayRow {
                            id: f64::from(y) * 1000.0 + f64::from(x),
                            map_id: f64::from(e.map_id),
                            region_index: r as f64,
                            map_index: l as f64,
                            discovered: e.discovered,
                        };
                        m.by_id.insert(e.map_id as u32, (f64::from(x), f64::from(y)));
                        let (name, location_type) =
                            (reg.map_names.get(l).cloned().unwrap_or_default(), e.location_type);
                        m.bay.insert(
                            (x as i64, y as i64),
                            BayPlace { region: r, location: l, row, name, location_type },
                        );
                    }
                }
            }
            m.maps = Some(bytes);
        }
        if let Ok(bake) = PlacesBake::load_default() {
            m.stand_past(&bake);
        }
        m
    }

    /// The bake's places past the Bay as the build's rows (tamrielPlacesHost.js rowAt).
    fn stand_past(&mut self, bake: &PlacesBake) {
        // tamrielPlacesHost.js standAt's first: a capital's slices (tamrielCapitals.js capitalPlaceId, its centre
        // slice 0, a street its ordinal past it), each named as its capital, in its capital's province's region
        for (k, pin) in bake.capitals.iter().enumerate() {
            let Some(pin) = pin else { continue };
            let cap = &dfo_scene::places::CAPITALS[k];
            let centre = (cap.dims.my * cap.dims.w + cap.dims.mx) as usize;
            let (name, province) = crate::world::stream::living_names::capital_name(cap.key).unwrap_or((cap.key, ""));
            let t = dfo_society::town_tables::THEATRE_KEYS.iter().position(|q| *q == province).map_or(-1, |i| i as i64);
            for q in &pin.slices {
                let Some((kk, s, _, _)) = bake.capital_on(q[0], q[1]).filter(|c| c.0 == k) else { continue };
                let so = if s == centre { 0 } else { 1 + if s < centre { s } else { s - 1 } };
                let id = dfo_rulesg::past_bay_rows::capital_place_id(kk as f64, so as f64);
                let row = ProvinceRow {
                    name: name.to_string(),
                    map_id: f64::from(id),
                    region: dfo_travel::world::region_of_theatre(t) as f64,
                    location: dfo_rulesg::past_bay_rows::capital_location_index(kk as f64, so as f64),
                    kind: Some(0.0),
                };
                self.by_id.insert(id, (f64::from(q[0]), f64::from(q[1])));
                self.past.entry((i64::from(q[0]), i64::from(q[1]))).or_insert(row);
            }
        }
        for p in &bake.arena {
            let id = arena_place_id(p);
            let row = ProvinceRow {
                name: p.name.clone(),
                map_id: f64::from(id),
                region: f64::from(p.province_index),
                location: -1.0,
                kind: Some(arena_kind(&p.kind)),
            };
            self.by_id.insert(id, (f64::from(p.bx), f64::from(p.by)));
            self.past.entry((i64::from(p.bx), i64::from(p.by))).or_insert(row);
        }
        for (&(x, y), c) in &bake.country {
            let Some(n) = country_ordinal(x, y) else { continue };
            let id = country_place_id(n);
            let row = ProvinceRow {
                name: String::new(),
                map_id: f64::from(id),
                region: -1.0,
                location: -1.0,
                kind: Some(f64::from(c.kind)),
            };
            self.by_id.insert(id, (f64::from(x), f64::from(y)));
            self.past.entry((i64::from(x), i64::from(y))).or_insert(row);
        }
    }

    /// zoneHallsHost.js `activeOf` at wall clock `wall_ms`: the day's halls, picked again when the day turns
    /// (the sources are made on a worker thread; until then no hall answers).
    pub fn tick_halls(&mut self, wall_ms: f64) {
        if self.wild.is_none() {
            self.wild = self.arena2.as_deref().and_then(crate::online::wild_book::shared_sources);
        }
        let Some(src) = self.wild.clone() else { return };
        let day = (wall_ms / crate::online::wild_book::WDUN_DAY_MS).floor();
        if self.hall_day != Some(day) {
            self.hall_day = Some(day);
            self.halls = crate::online::wild_book::halls_of_day(&src, day);
        }
    }

    /// The map id of the Bay's place on a pixel, or the build's row past the Bay.
    pub fn map_id_at(&self, px: i64, py: i64) -> Option<f64> {
        self.bay.get(&(px, py)).map(|p| p.row.map_id).or_else(|| self.past.get(&(px, py)).map(|r| r.map_id))
    }

    /// The Bay places' exterior block names, one MAPS.BSA pass (the climate and politic paks parsed once).
    fn block_names(&self) -> &HashMap<(i64, i64), Vec<String>> {
        self.blocks.get_or_init(|| {
            let mut out = HashMap::new();
            let Some([m, c, o]) = self.maps.as_ref() else { return out };
            let Ok(maps) = MapsFile::new(m, c, o) else { return out };
            for (&at, p) in &self.bay {
                if let Ok(loc) = maps.location(p.region, p.location) {
                    out.insert(at, loc.exterior.exterior_data.block_names);
                }
            }
            out
        })
    }

    #[cfg(test)]
    fn carriage_town_ref(&self, map_id: f64) -> bool {
        CarriageTowns::default().carriage_town(&Full(self), &[], true, 0.0, map_id)
    }

    /// `tvPlaceSummary(px, py, named)`.
    pub fn summary(&self, px: f64, py: f64, named: bool) -> Option<PlaceSummary> {
        tv_place_summary(self, px, py, named)
    }

    /// `tvPlaceSummary` with the character's discovered set (`known`, discovery keys); None: every place revealed.
    pub fn summary_known(&self, px: f64, py: f64, named: bool, known: Option<&HashSet<u32>>) -> Option<PlaceSummary> {
        tv_place_summary(&Known { m: self, known }, px, py, named)
    }

    /// `carriageTown(mapId)` while Immersive Travel is `loaded`.
    pub fn carriage_town(&mut self, loaded: bool, map_id: f64) -> bool {
        let mut c = std::mem::take(&mut self.carriages);
        let on = c.carriage_town(&Full(self), &[], loaded, 0.0, map_id);
        self.carriages = c;
        on
    }
}

// pkg-winrows-ether2
static CHARTED: std::sync::Mutex<Option<HashSet<String>>> = std::sync::Mutex::new(None);

/// mapPlacesHost.js `captainLedger.isCharted`'s store: the save's charted keys (`modData.Captain.ether.charted`), as the
/// client last read them.
pub fn feed_charted(save: Option<&serde_json::Value>) {
    let keys = save.and_then(|s| s.pointer("/modData/Captain/ether/charted")).and_then(serde_json::Value::as_array);
    let keys: HashSet<String> = keys.into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
    if let Ok(mut c) = CHARTED.lock() {
        *c = Some(keys);
    }
}

/// The charted keys last fed (empty before a save is read).
pub fn charted_keys() -> HashSet<String> {
    CHARTED.lock().ok().and_then(|c| c.clone()).unwrap_or_default()
}

// pkg-winrows-ether
impl MapPlaces {
    /// mapPlacesHost.js tvPlaceSummary's ether arm: past the Veil (the sea standing, `etherSea`) the isle's own place
    /// on its pixel (tvEtherPlace), known as tvEtherKnown reads it: charted, or its map id discovered.
    fn ether_place(&self, px: f64, py: f64, discovered: &dyn Fn(f64) -> bool) -> Option<Option<PlaceSummary>> {
        use dfo_terrain::ether::{in_ether, isle_at, Kind, CELL_PX, X0, Y0};
        let (x, y) = (px as i32, py as i32);
        if !crate::online::harbour_rows::ether_sea_on() || !in_ether(x, y) {
            return None;
        }
        let isle = isle_at(x, y).filter(|i| i.px == x && i.py == y && matches!(i.kind, Kind::Port | Kind::Ruin));
        let Some(_) = isle else { return Some(None) };
        let (cx, cy) = ((x - X0).div_euclid(CELL_PX), (y - Y0).div_euclid(CELL_PX));
        let key = format!("{cx},{cy}");
        let map_id = f64::from(dfo_worldrules::place_ids::ether_place_id(cx as u32, cy as u32));
        if !self.charted.contains(&key) && !discovered(map_id) {
            return Some(None);
        }
        let name = crate::online::ether::isle_by_key(&key).map(|i| i.name).unwrap_or_default();
        Some(Some(PlaceSummary {
            px,
            py,
            name,
            map_id,
            region_index: f64::from(dfo_worldrules::place_ids::ETHER_REGION),
            location_index: dfo_worldrules::place_ids::ether_location_index(cx as u32, cy as u32) as f64,
            location_type: None,
            of: dfo_ruleso::map_places::SummaryOf::Ether,
        }))
    }
}

/// The stores with each Bay place's blocks read from MAPS.BSA (carriageTown reads them; the summaries need none).
struct Full<'a>(&'a MapPlaces);

impl MapPlacesHost for Full<'_> {
    fn ether(&self, x: f64, y: f64) -> Option<Option<PlaceSummary>> {
        self.0.ether(x, y)
    }
    fn hall(&self, x: f64, y: f64) -> Option<(String, f64)> {
        self.0.hall(x, y)
    }
    fn location_at(&self, px: f64, py: f64) -> Option<Loc> {
        let mut l = self.0.location_at(px, py)?;
        let names = self.0.block_names().get(&(px as i64, py as i64))?;
        l.block_names = names.iter().cloned().map(Some).collect();
        Some(l)
    }
    fn province_row(&self, x: f64, y: f64) -> Option<ProvinceRow> {
        self.0.province_row(x, y)
    }
    fn bay_row(&self, x: f64, y: f64) -> Option<BayRow> {
        self.0.bay_row(x, y)
    }
    fn place_pixel(&self, id: f64) -> Option<(f64, f64)> {
        self.0.place_pixel(id)
    }
    fn discovered_key(&self, key: f64) -> bool {
        self.0.discovered_key(key)
    }
}

/// The stores with the character's discovered set in place of the host's own.
struct Known<'a> {
    m: &'a MapPlaces,
    known: Option<&'a HashSet<u32>>,
}

impl MapPlacesHost for Known<'_> {
    fn ether(&self, x: f64, y: f64) -> Option<Option<PlaceSummary>> {
        self.m.ether_place(x, y, &|id| dfo_ruleso::map_places::has_discovered(self, id))
    }
    fn hall(&self, x: f64, y: f64) -> Option<(String, f64)> {
        self.m.hall(x, y)
    }
    fn location_at(&self, x: f64, y: f64) -> Option<Loc> {
        self.m.location_at(x, y)
    }
    fn province_row(&self, x: f64, y: f64) -> Option<ProvinceRow> {
        self.m.province_row(x, y)
    }
    fn bay_row(&self, x: f64, y: f64) -> Option<BayRow> {
        self.m.bay_row(x, y)
    }
    fn place_pixel(&self, id: f64) -> Option<(f64, f64)> {
        self.m.place_pixel(id)
    }
    fn discovered_key(&self, key: f64) -> bool {
        self.known.is_some_and(|k| k.contains(&(key as u32)))
    }
    fn reveal_all(&self) -> bool {
        self.known.is_none()
    }
}

impl MapPlacesHost for MapPlaces {
    fn ether(&self, x: f64, y: f64) -> Option<Option<PlaceSummary>> {
        self.ether_place(x, y, &|id| dfo_ruleso::map_places::has_discovered(self, id))
    }
    /// mapPlacesHost.js tvPlaceSummary: `wildHallAt(wildActiveNow(), px, py) ? wildHallStand(px, py)`.
    fn hall(&self, px: f64, py: f64) -> Option<(String, f64)> {
        dfo_arena::wild::halls::wild_hall_at(&self.halls, px, py)?;
        crate::online::wild_book::hall_stand(self.wild.as_deref()?, px as i64, py as i64)
    }
    fn location_at(&self, px: f64, py: f64) -> Option<Loc> {
        let p = self.bay.get(&(px as i64, py as i64))?;
        Some(Loc {
            name: p.name.clone(),
            map_id: Some(p.row.map_id),
            region_index: p.region as f64,
            location_index: p.location as f64,
            location_type: Some(f64::from(p.location_type)),
            capital: None,
            block_names: Vec::new(),
        })
    }
    fn province_row(&self, px: f64, py: f64) -> Option<ProvinceRow> {
        self.past.get(&(px as i64, py as i64)).cloned()
    }
    fn bay_row(&self, px: f64, py: f64) -> Option<BayRow> {
        self.bay.get(&(px as i64, py as i64)).map(|p| p.row.clone())
    }
    fn place_pixel(&self, map_id: f64) -> Option<(f64, f64)> {
        self.by_id.get(&(map_id as i64 as u32)).copied()
    }
    fn discovered_key(&self, key: f64) -> bool {
        self.discovered.contains(&(key as u64))
    }
}

#[cfg(test)]
mod tests_ether2 {
    use super::*;

    #[test]
    fn a_charted_isle_is_known_on_the_map() {
        // mapPlacesHost.js tvEtherKnown: charted, or its map id discovered
        let i = crate::online::ether::isle_by_key("800,249").expect("Veilhaven");
        let mut m = MapPlaces::default();
        let none = m.summary_known(i.px, i.py, false, Some(&HashSet::new()));
        assert!(none.is_none(), "uncharted and undiscovered");
        feed_charted(Some(&serde_json::json!({ "modData": { "Captain": { "ether": { "charted": ["800,249"] } } } })));
        m.charted = charted_keys();
        let s = m.summary_known(i.px, i.py, false, Some(&HashSet::new())).expect("charted");
        assert_eq!(s.name, "Veilhaven");
        assert!(m.summary_known(300.0, 300.0, false, Some(&HashSet::new())).is_none());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veilhaven_answers_once_charted() {
        let mut m = MapPlaces::default();
        // with no discovered set every place shows (reveal_all), so read through an empty known set
        let none = HashSet::new();
        assert_eq!(m.summary_known(8068.0, -5185.0, false, Some(&none)), None, "not charted");
        m.charted.insert("800,249".into());
        let s = m.summary_known(8068.0, -5185.0, false, Some(&none)).expect("charted");
        assert_eq!((s.name.as_str(), s.region_index), ("Veilhaven", 19.0));
        assert!(m.summary_known(8000.0, -5185.0, false, Some(&none)).is_none(), "open sea");
    }

    #[test]
    fn past_bay_place_by_kind_and_named() {
        let mut m = MapPlaces::default();
        let row = ProvinceRow { name: "Stros".into(), map_id: 9.0e8, region: 4.0, location: -1.0, kind: Some(0.0) };
        m.past.insert((1210, -40), row);
        let s = m.summary(1210.0, -40.0, true).expect("named");
        assert_eq!(s.name, "Stros");
        assert!(m.summary(5.0, 5.0, false).is_none());
        assert!(!m.carriage_town(false, 9.0e8));
    }

    #[test]
    fn no_hall_before_the_sources_stand() {
        let mut m = MapPlaces::default();
        m.tick_halls(1.0e12);
        m.halls.push(dfo_arena::wild::halls::WildHall {
            x: 1500.0,
            y: 900.0,
            ring: 0,
            key: "1500,900".into(),
            cx: 0,
            cy: 0,
        });
        assert!(m.summary(1500.0, 900.0, false).is_none());
    }

    #[test]
    fn halls_past_the_bay_and_carriage_towns_with_arena2() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let mut m = MapPlaces::load(&a);
        let src = crate::online::wild_book::make_sources(&a);
        if src.mask.is_none() {
            return;
        }
        m.wild = Some(Arc::new(src));
        m.tick_halls(1.0e12);
        let h = m.halls.first().cloned().expect("a hall of the day");
        assert!(!dfo_terrain::in_bay(h.x as i32, h.y as i32), "Cyrodiil's halls lie past the Bay");
        let s = m.summary(h.x, h.y, false).expect("a hall is its own summary");
        assert!(s.name.starts_with("Elite "), "{}", s.name);
        assert_eq!(s.map_id, crate::online::wild_book::spawned_hall_map_id(h.x as i64, h.y as i64));
        assert!(!m.carriage_town(true, s.map_id), "a hall's id is no town's");
        let towns = m.bay.values().filter(|p| m.carriage_town_ref(p.row.map_id)).count();
        assert!(towns > 0, "some Bay town stands a carriage gate");
    }

    // pkg-winrows-pastbay
    #[test]
    fn a_capitals_slices_are_its_plan() {
        let Ok(bake) = PlacesBake::load_default() else { return };
        let mut m = MapPlaces::default();
        m.stand_past(&bake);
        let (k, pin) = bake.capitals.iter().enumerate().find_map(|(k, p)| Some((k, p.as_ref()?))).unwrap();
        // the centre is known by its kind and named as its capital
        let s = m.summary(f64::from(pin.px), f64::from(pin.py), false).expect("the capital's centre");
        let key = dfo_scene::places::CAPITALS[k].key;
        let name = crate::world::stream::living_names::capital_name(key).map_or(key, |(n, _)| n);
        assert_eq!(s.name, name);
        assert_eq!(s.map_id, f64::from(dfo_rulesg::past_bay_rows::capital_place_id(k as f64, 0.0)));
        // a street is a capital place too, unknown until found
        let q = pin.slices.iter().find(|q| (q[0], q[1]) != (pin.px, pin.py)).unwrap();
        assert!(m.summary(f64::from(q[0]), f64::from(q[1]), false).is_none());
        assert_eq!(m.summary(f64::from(q[0]), f64::from(q[1]), true).map(|s| s.name), Some(name.to_string()));
    }
}

// pkg-winrows-travelpages
impl MapPlaces {
    /// tamrielInk.js `tamrielFindRows`: the find box's rows past the Bay, each `(region, name, pixel)` - Arena's places
    /// and each capital once by its name, on its slice nearest the centre; sorted by region, then name.
    /// shortcut: a capital's slices all carry its name here, so its streets and harbour are not rows of their own;
    /// list them when the slices are named. The countryside's found places (tamrielFoundRows) carry no region here.
    pub fn far_rows(&self) -> Vec<(i32, String, (i32, i32))> {
        let mut best: HashMap<(i32, String), (f64, (i32, i32))> = HashMap::new();
        for (&(x, y), r) in &self.past {
            if r.name.is_empty() || r.region < 0.0 {
                continue;
            }
            let at = (x as i32, y as i32);
            let e = best.entry((r.region as i32, r.name.clone())).or_insert((r.location, at));
            // the lowest location index is the slice nearest the centre; ties keep the lower pixel
            if (r.location, at) < (e.0, e.1) {
                *e = (r.location, at);
            }
        }
        let mut out: Vec<_> = best.into_iter().map(|((g, n), (_, at))| (g, n, at)).collect();
        out.sort();
        out
    }

    /// The charted isles' ports and ruins past the Veil as rows `(name, pixel)`, known as tvEtherKnown reads them.
    pub fn veil_rows(&self, known: Option<&HashSet<u32>>) -> Vec<(String, (i32, i32))> {
        let mut out: Vec<_> = self
            .charted
            .iter()
            .filter_map(|k| crate::online::ether::isle_by_key(k))
            .filter_map(|i| {
                let s = self.summary_known(i.px, i.py, false, known)?;
                Some((s.name, (i.px as i32, i.py as i32)))
            })
            .collect();
        out.sort();
        out
    }
}

#[cfg(test)]
mod tests_travelpages {
    use super::*;

    #[test]
    fn far_rows_keep_one_row_a_name() {
        let mut m = MapPlaces::default();
        let row = |name: &str, location| ProvinceRow { name: name.into(), map_id: 1.0, region: 65.0, location, kind: Some(0.0) };
        m.past.insert((2400, -700), row("Mournhold", 3.0));
        m.past.insert((2401, -700), row("Mournhold", 0.0));
        m.past.insert((2200, -600), row("Ebonheart", -1.0));
        m.past.insert((2100, -500), ProvinceRow { region: -1.0, ..row("Country", -1.0) });
        let rows = m.far_rows();
        assert_eq!(
            rows,
            vec![(65, "Ebonheart".into(), (2200, -600)), (65, "Mournhold".into(), (2401, -700))],
            "the centre slice stands for its capital; a row with no region is left out"
        );
    }

    #[test]
    fn the_bakes_rows_reach_every_province() {
        let Ok(bake) = PlacesBake::load_default() else { return };
        let mut m = MapPlaces::default();
        m.stand_past(&bake);
        let rows = m.far_rows();
        assert!(rows.iter().all(|r| !dfo_terrain::in_bay(r.2 .0, r.2 .1)), "every row lies past the Bay");
        let regions: HashSet<i32> = rows.iter().map(|r| r.0).collect();
        assert!(regions.len() >= 8, "{regions:?}");
        assert!(regions.iter().all(|r| (62..=70).contains(r)), "{regions:?}");
    }

    #[test]
    fn a_charted_isles_port_is_a_veil_row() {
        let mut m = MapPlaces::default();
        assert!(m.veil_rows(Some(&HashSet::new())).is_empty());
        m.charted.insert("800,249".into());
        assert_eq!(m.veil_rows(Some(&HashSet::new())), vec![("Veilhaven".into(), (8068, -5185))]);
    }
}
// pkg-winrows-travelpages end
