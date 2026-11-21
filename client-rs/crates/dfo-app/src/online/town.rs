//! The town sheet's state online (src/ui/town/townSheet.js over src/systems/discovery.js): the town's buildings from
//! its RMB blocks (as world/stream/living.rs `town_built` reads them), the ones the character found from the save's
//! discovery book (`snapshotDiscovery`'s `buildings[townBookOf(loc)]`), and the player's feet.

use std::path::Path;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{Location, MapsFile};
use dfo_intent::Place;
use dfo_ui_world::town::nameplates::WORLD_PER_PX;
use dfo_ui_world::town::sheet::{Body, Building, Found, TownState};
use serde_json::Value;

/// dfo-quest bind.rs `is_residence`: building types 17 to 20 (House1..House4).
const HOUSES: std::ops::RangeInclusive<i32> = 17..=20;
/// discovery.js BAY_PIXEL_IDS: a Bay id's low 20 bits are under it.
const BAY_PIXEL_IDS: u32 = 1000 * 500;

#[derive(Clone)]
pub struct OnlineTown {
    pub title: String,
    pub buildings: Vec<Building>,
    pub found: Vec<Found>,
    /// The player's feet in the town's frame, metres (x, z), and the heading.
    pub me: Option<(f64, f64, f64)>,
}

impl TownState for OnlineTown {
    fn buildings(&self) -> Vec<Building> {
        self.buildings.clone()
    }
    fn discovered(&self) -> Vec<Found> {
        self.found.clone()
    }
    fn player(&self) -> Option<Body> {
        let (x, z, yaw) = self.me?;
        Some(Body { x: x / WORLD_PER_PX, y: z / WORLD_PER_PX, yaw, name: String::new() })
    }
    fn title(&self) -> String {
        self.title.clone()
    }
}

/// discovery.js `townBookId(regionIndex, name, mapId)`: `<region>:<name>`, past the Bay with `#<mapId>` after it.
pub fn town_book_id(region: usize, name: &str, map_id: i32) -> String {
    let id = map_id as u32;
    if id & 0xfffff < BAY_PIXEL_IDS {
        format!("{region}:{name}")
    } else {
        format!("{region}:{name}#{id}")
    }
}

/// The buildings of `loc`'s blocks: each one's key (talk.rs `make_building_key`), block, place in it (metres) and type.
pub fn buildings_of(loc: &Location, blocks: &BlocksFile) -> Vec<Building> {
    let e = &loc.exterior.exterior_data;
    let (w, h) = (e.width as usize, e.height as usize);
    let mut out = Vec::new();
    for by in 0..h {
        for bx in 0..w {
            let Some(rmb) = e.block_names.get(by * w + bx).and_then(|n| blocks.block_by_name(n).ok()) else {
                continue;
            };
            let Some(rmb) = rmb.rmb_block else { continue };
            for (i, b) in rmb.fld_header.building_data_list.iter().enumerate() {
                let Some(sub) = rmb.sub_records.get(i) else { continue };
                let t = i32::from(b.building_type);
                out.push(Building {
                    key: dfo_society::talk::make_building_key(bx as i32, by as i32, i as i32),
                    block_x: bx as i32,
                    block_y: by as i32,
                    position: [f64::from(sub.x_pos) * 0.025, 0.0, f64::from(sub.z_pos) * 0.025],
                    building_type: Some(t),
                    is_residence: HOUSES.contains(&t),
                    ..Building::default()
                });
            }
        }
    }
    out
}

/// The buildings the character found in the town whose book is `book` (`restoreDiscovery`'s records: the display
/// name, the custom one, the quest's override).
pub fn found_of(save: &Value, book: &str) -> Vec<Found> {
    let recs = save["discovery"]["buildings"][book].as_object();
    let rec = |(k, r): (&String, &Value)| {
        Some(Found {
            key: k.parse().ok()?,
            display_name: r["displayName"].as_str().unwrap_or_default().to_string(),
            custom_name: r["customUserDisplayName"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
            override_name: r["isOverrideName"].as_bool().unwrap_or(false),
        })
    };
    recs.into_iter().flatten().filter_map(rec).collect()
}

/// The town under the player online: None off a town's streets or with no ARENA2.
pub fn town_here(arena2: &Path, place: &Place, save: &Value) -> Option<OnlineTown> {
    let Place::Exterior { px, py, region, location } = place else { return None };
    let read = |n: &str| dfo_scene::build::read_arena2(arena2, n).ok();
    let loc = if dfo_terrain::in_bay(*px, *py) {
        // BAY-OWN: a Bay town's own MAPS.BSA row
        let (m, c, p) = (read("MAPS.BSA")?, read("CLIMATE.PAK")?, read("POLITIC.PAK")?);
        let maps = MapsFile::new(&m, &c, &p).ok()?;
        let r = maps.region_index(region)?;
        let reg = maps.region(r).ok()?;
        maps.location_in(&reg, r, reg.location_by_name(location)?).ok()?
    } else {
        // pkg-winrows-pastbay: past the Bay the place the world's registry holds there (TAMRIEL-WIDE)
        crate::places::past_location(arena2, crate::places::past_trace(arena2), *px, *py).ok()??.0
    };
    let b = read("BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&b).ok()?;
    let buildings = buildings_of(&loc, &blocks);
    if buildings.is_empty() {
        return None;
    }
    let book = town_book_id(loc.region_index, &loc.name, loc.map_table_data.map_id);
    Some(OnlineTown { title: loc.name.clone(), buildings, found: found_of(save, &book), me: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_book_names_the_found_buildings() {
        assert_eq!(town_book_id(17, "Daggerfall", 1234), "17:Daggerfall");
        assert_eq!(town_book_id(70, "Far", 600_000), "70:Far#600000");
        let s = json!({ "discovery": { "buildings": { "17:Daggerfall": {
            "65793": { "displayName": "The Odd Blades", "customUserDisplayName": "", "isOverrideName": false } } } } });
        let f = found_of(&s, "17:Daggerfall");
        assert_eq!((f[0].key, f[0].display_name.as_str(), f[0].custom_name.is_none()), (65793, "The Odd Blades", true));
        assert!(found_of(&s, "1:Other").is_empty());
    }

    // pkg-winrows-pastbay
    #[test]
    fn a_town_past_the_bay_has_its_sheet() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Ok(bake) = dfo_scene::places::PlacesBake::load_default() else { return };
        let p = bake.arena.iter().find(|p| p.kind == "city-state" && !dfo_terrain::in_bay(p.bx, p.by)).unwrap();
        let place = Place::Exterior { px: p.bx, py: p.by, region: String::new(), location: String::new() };
        let t = town_here(&a, &place, &Value::Null).expect("a sheet past the Bay");
        assert_eq!(t.title, p.name);
        assert!(!t.buildings.is_empty());
    }
}
