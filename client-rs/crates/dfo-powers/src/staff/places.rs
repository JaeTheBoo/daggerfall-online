//! The Staff Panel's place picker, the game's half (src/net/staffPlaces.js): a region's named places and where the staff
//! member stands, read off the maps the game loaded. Past the Bay a province's places are the world registry's.

use dfo_assets::maps::{is_province_region, longitude_latitude_to_map_pixel, BAY_REGION_COUNT};
use dfo_society::root_collation::root_compare;
use serde::Serialize;

use crate::js::{is_integer, is_safe_integer, js_slice};

/// `STAFF_PLACES_MAX`: the most places one answer carries.
pub const STAFF_PLACES_MAX: usize = 2000;
/// src/net/wire.js `CHAT_REGION_COUNT`: the politic map's regions, the Bay's and the provinces'.
pub const CHAT_REGION_COUNT: f64 = 71.0;

/// `regionOf(r)`: a region index the politic map has, or `None`.
pub fn region_of(r: f64) -> Option<i32> {
    (is_integer(r) && (0.0..CHAT_REGION_COUNT).contains(&r)).then_some(r as i32)
}

/// src/formats/mapsFile.js `LOCATION_TYPES`, by value.
const LOCATION_TYPES: [(f64, &str); 16] = [
    (0.0, "TownCity"),
    (1.0, "TownHamlet"),
    (2.0, "TownVillage"),
    (3.0, "HomeFarms"),
    (4.0, "DungeonLabyrinth"),
    (5.0, "ReligionTemple"),
    (6.0, "Tavern"),
    (7.0, "DungeonKeep"),
    (8.0, "HomeWealthy"),
    (9.0, "ReligionCult"),
    (10.0, "DungeonRuin"),
    (11.0, "HomePoor"),
    (12.0, "Graveyard"),
    (13.0, "Coven"),
    (14.0, "HomeYourShips"),
    (65535.0, "None"),
];

/// `placeKind(t)`: a location type's word, as the panel groups it.
pub fn place_kind(t: f64) -> &'static str {
    let k = LOCATION_TYPES.iter().find(|(v, _)| *v == t).map_or("None", |(_, k)| k);
    match k {
        _ if k.starts_with("Town") => "town",
        _ if k.starts_with("Dungeon") => "dungeon",
        _ if k.starts_with("Home") => "home",
        _ if k.starts_with("Religion") || k == "Coven" => "temple",
        "Tavern" => "tavern",
        "Graveyard" => "graveyard",
        _ => "other",
    }
}

/// One row of a region's MAPS.BSA table, as the picker reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct MapRow {
    pub name: String,
    pub longitude: i32,
    pub latitude: i32,
    pub location_type: f64,
}

/// One place of the world registry past the Bay (src/world/worldWide/worldPlaces.js), as the picker reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldPlace {
    pub name: String,
    pub place_type: f64,
    /// The place's own location index (negative past the Bay), if it has one.
    pub location: Option<f64>,
    pub px: f64,
    pub py: f64,
}

/// The game's maps, as the picker asks them. A page with no maps answers `None` where the JS finds no method.
pub trait StaffMaps {
    /// A region's table rows (`getRegion(r).mapTable` with `mapNames`), or `None` with no maps.
    fn region_rows(&self, region: i32) -> Option<Vec<MapRow>>;
    /// `baseLocationCount(r)`: the rows MAPS.BSA itself holds, if the maps say.
    fn base_location_count(&self, region: i32) -> Option<usize>;
    /// `getRegionName(r)`.
    fn region_name(&self, region: i32) -> Option<String>;
    /// `getRegionIndexAt(x, y)`, or `None` with no maps.
    fn region_index_at(&self, x: i32, y: i32) -> Option<f64>;
    /// The world registry's places of a theatre (`inTheatre`).
    fn places_in_theatre(&self, theatre: i32) -> Vec<WorldPlace>;
}

/// One place in an answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlaceRow {
    pub loc: f64,
    pub name: String,
    pub kind: &'static str,
    pub px: f64,
    pub py: f64,
}

/// `{ dfoStaff: 'places', region, name, list }`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlacesAnswer {
    pub region: Option<i32>,
    pub name: Option<String>,
    pub list: Vec<PlaceRow>,
}

fn region_name(maps: Option<&dyn StaffMaps>, region: i32) -> Option<String> {
    let n = js_slice(&maps?.region_name(region).unwrap_or_default(), 64);
    (!n.is_empty()).then_some(n)
}

fn sort_places(list: &mut [PlaceRow]) {
    list.sort_by(|a, b| (b.kind == "town").cmp(&(a.kind == "town")).then_with(|| root_compare(&a.name, &b.name)));
}

/// `staffPlaces(maps, r, places)`: a region's named places - towns first, then the rest, each by name.
pub fn staff_places(maps: Option<&dyn StaffMaps>, r: f64) -> PlacesAnswer {
    let region = region_of(r);
    if let Some(reg) = region.filter(|g| is_province_region(*g)) {
        return province_places(maps, reg);
    }
    let rows = region.and_then(|g| maps.and_then(|m| m.region_rows(g)));
    let (Some(region), Some(rows), Some(m)) = (region, rows, maps) else {
        return PlacesAnswer { region, name: None, list: vec![] };
    };
    let base = m.base_location_count(region).map_or(rows.len(), |b| b.min(rows.len()));
    let mut list = Vec::new();
    for (k, row) in rows.iter().take(base).enumerate() {
        if list.len() >= STAFF_PLACES_MAX {
            break;
        }
        if row.name.is_empty() {
            continue;
        }
        let (x, y) = longitude_latitude_to_map_pixel(row.longitude, row.latitude);
        list.push(PlaceRow {
            loc: k as f64,
            name: js_slice(&row.name, 48),
            kind: place_kind(row.location_type),
            px: f64::from(x),
            py: f64::from(y),
        });
    }
    sort_places(&mut list);
    PlacesAnswer { region: Some(region), name: region_name(Some(m), region), list }
}

/// `provincePlaces`: a province's places past the Bay, from the world registry. A town is offered by its own
/// location index; a place with none as an area at its pixel (`loc` -1).
fn province_places(maps: Option<&dyn StaffMaps>, region: i32) -> PlacesAnswer {
    let theatre = region - BAY_REGION_COUNT as i32 + 1;
    let rows = maps.map(|m| m.places_in_theatre(theatre)).unwrap_or_default();
    let mut list = Vec::new();
    for p in rows {
        if list.len() >= STAFF_PLACES_MAX {
            break;
        }
        let kind = place_kind(p.place_type);
        let loc = match p.location {
            Some(l) if kind == "town" && is_safe_integer(l) && l < -1.0 => l,
            _ => -1.0,
        };
        if !p.name.is_empty() {
            list.push(PlaceRow { loc, name: js_slice(&p.name, 48), kind, px: p.px, py: p.py });
        }
    }
    sort_places(&mut list);
    PlacesAnswer { region: Some(region), name: region_name(maps, region), list }
}

/// `{ dfoStaff: 'here', region, name, loc, place, kind, px, py }`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HereAnswer {
    pub region: Option<i32>,
    pub name: Option<String>,
    pub loc: f64,
    pub place: Option<String>,
    pub kind: Option<&'static str>,
    pub px: Option<i32>,
    pub py: Option<i32>,
}

/// `staffHere(maps, px)`: where the staff member stands - the map pixel's region and the place on it, or -1.
pub fn staff_here(maps: Option<&dyn StaffMaps>, pixel: Option<(i32, i32)>) -> HereAnswer {
    let none = HereAnswer { region: None, name: None, loc: -1.0, place: None, kind: None, px: None, py: None };
    let (Some(m), Some((x, y))) = (maps, pixel) else { return none };
    let Some(index) = m.region_index_at(x, y) else { return none };
    let Some(region) = region_of(index) else { return HereAnswer { px: Some(x), py: Some(y), ..none } };
    let list = staff_places(Some(m), f64::from(region)).list;
    let at = list.into_iter().find(|p| p.px == f64::from(x) && p.py == f64::from(y));
    HereAnswer {
        region: Some(region),
        name: region_name(Some(m), region),
        loc: at.as_ref().map_or(-1.0, |p| p.loc),
        kind: at.as_ref().map(|p| p.kind),
        place: at.map(|p| p.name),
        px: Some(x),
        py: Some(y),
    }
}
