//! The window hosts' rows online ([`crate::hosts::windows::feed::WindowRows`]): the town under the player's pixel as
//! MAPS.BSA names it (townPanelHost.js `panelTownOf`'s `loc`), read once from ARENA2 into a pixel index.

use std::collections::HashMap;

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_travel::world::world_pixel_key;

use crate::hosts::windows::feed::{TownHere, WindowRows};

/// MAPS.BSA's places by world pixel key.
#[derive(Default)]
pub struct Towns {
    at: HashMap<i64, TownHere>,
}

impl Towns {
    /// Every MAPS location on its pixel (the first one listed on a pixel keeps it); empty without ARENA2.
    pub fn read() -> Towns {
        let Some(bytes) = dfo_assets::arena2_path().and_then(|a| crate::places::maps_bytes(&a).ok()) else {
            return Towns::default();
        };
        let [m, c, p] = &bytes;
        let Ok(maps) = MapsFile::new(m, c, p) else { return Towns::default() };
        let mut at = HashMap::new();
        for r in 0..maps.region_count() {
            let Ok(reg) = maps.region(r) else { continue };
            for (e, name) in reg.map_table.iter().zip(&reg.map_names) {
                let (px, py) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                at.entry(world_pixel_key(i64::from(px), i64::from(py))).or_insert_with(|| TownHere {
                    map_id: f64::from(e.map_id as u32),
                    location_type: i64::from(e.location_type),
                    name: name.clone(),
                    px,
                    py,
                    capital: None,
                });
            }
        }
        Towns { at }
    }

    /// The place on pixel `(px, py)`.
    // shortcut: the index is MAPS.BSA's (the Bay's own rows); a place past the Bay (a capital's slice, a made town)
    // names none, so its panel stays hidden. Register the past-Bay rows (dfo-travel WorldPlaces) when they stand online.
    pub fn at(&self, px: i32, py: i32) -> Option<&TownHere> {
        self.at.get(&world_pixel_key(i64::from(px), i64::from(py)))
    }

    /// online.js roomKeyFor's exterior: a place's street meets in its town room (`town:m<mapId>`), the wild in its
    /// world cell. An unsigned map id of 0 keys no town.
    // shortcut: the room is read where the body arrives; walking over a town's edge keeps the room it stood in, as
    // the exterior's location does not change here. Upgrade with the streamed exterior's location.
    pub fn exterior_room(&self, px: i32, py: i32) -> String {
        match self.at(px, py).map(|t| t.map_id as u32).filter(|id| *id > 0) {
            Some(id) => format!("town:m{id}"),
            None => dfo_travel::world::world_room(f64::from(px), f64::from(py)),
        }
    }

    #[cfg(test)]
    pub fn of(rows: Vec<TownHere>) -> Towns {
        Towns { at: rows.into_iter().map(|t| (world_pixel_key(i64::from(t.px), i64::from(t.py)), t)).collect() }
    }
}

/// What the online world tells the window hosts this frame.
#[derive(Default)]
pub struct OnlineRows {
    pub town: Option<TownHere>,
    pub stands: bool,
}

impl WindowRows for OnlineRows {
    fn town_here(&self) -> Option<TownHere> {
        self.town.clone()
    }
    fn online(&self) -> bool {
        true
    }
    fn character_stands(&self) -> bool {
        self.stands
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_town_is_found_on_its_pixel_and_none_past_the_bay() {
        let t = TownHere { map_id: 9.0, location_type: 0, name: "Wayrest".into(), px: 850, py: 200, capital: None };
        let towns = Towns::of(vec![t]);
        assert_eq!(towns.at(850, 200).map(|t| t.name.as_str()), Some("Wayrest"));
        assert!(towns.at(851, 200).is_none());
        assert!(towns.at(-1500, -400).is_none(), "past the Bay: no MAPS row");
    }
}
