//! pkg-worldhosts: the map places' host (src/scenes/mapPlacesHost.js): the stores dfo-ruleso `map_places` reads -
//! the Bay's MAPS.BSA rows by pixel (the last on a pixel, as the location index keeps it) and past the Bay the stood
//! Arena places and the countryside's (the places bake) - and its answers, `tvPlaceSummary` and `carriageTown`.
//!
//! shortcut: no zone halls of the day (`hall`), no isles past the Veil (`ether`), no discovery book offline (a Bay
//! place is known by its row's own flag) and no capital plans (a capital's slices read as plain blocks).
//! The travel map window (screenart.rs TravelWorld::place_at) asks its summary; nothing asks `carriageTown` yet
//! (no Immersive Travel carriages in dfo-app).

use std::collections::{HashMap, HashSet};
use std::path::Path;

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
}

fn arena_kind(kind: &str) -> f64 {
    dfo_ruleso::arena_places::arena_kind_type(kind).unwrap_or(2.0)
}

impl MapPlaces {
    /// The Bay's rows off `arena2`'s MAPS.BSA and the places past it off the bake; either missing leaves its half empty.
    pub fn load(arena2: &Path) -> MapPlaces {
        let mut m = MapPlaces::default();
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
        let p = self.0.bay.get(&(px as i64, py as i64))?;
        let [m, c, o] = self.0.maps.as_ref()?;
        let loc = MapsFile::new(m, c, o).ok()?.location(p.region, p.location).ok()?;
        l.block_names = loc.exterior.exterior_data.block_names.into_iter().map(Some).collect();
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
        self.m.ether(x, y)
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
    fn ether(&self, _: f64, _: f64) -> Option<Option<PlaceSummary>> {
        None
    }
    fn hall(&self, _: f64, _: f64) -> Option<(String, f64)> {
        None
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
mod tests {
    use super::*;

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
}
