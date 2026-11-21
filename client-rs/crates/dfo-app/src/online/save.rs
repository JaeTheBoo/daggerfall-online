//! The picked character's place, read off its realm save (src/systems/save/save.js snapshotPlayer's `position`: the
//! map pixel the player stood on, `{ mapPixel: { x, y }, pos, yaw }`), and the relay room that place meets in.
//!
//! A save taken inside a dungeon (`locationKey` `dungeon:<id>`, its `dungeon` naming the pixel and the map id) lands
//! as src/scenes/world.js's online load lands it (ONLINE-UNDERGROUND-LOAD1): back inside only on the start cell's
//! dungeon; past the Bay or in the Ether at the dungeon's own door; elsewhere at the nearest temple, town or graveyard
//! of its region (deathRespawn.js undergroundWakeSpot), the wake's line said.

use dfo_assets::maps::MapsFile;
use dfo_sysa::death_respawn::{underground_wake_spot, underground_wake_text, MapRow};
use dfo_sysb::sw::start_dungeon::{is_start_cell, longitude_latitude_to_map_pixel, DEFAULT_START_CELL};
use serde_json::Value;

/// src/world/oceanHoles.js OCEAN_HOLES_VENDOR: the drowned dungeon's record in the save's `modData`.
const OCEAN_HOLES_VENDOR: &str = "ocean-holes";

/// Where a save stands the player.
#[derive(Debug, Clone, PartialEq)]
pub struct SavePlace {
    /// The world pixel (anywhere in Tamriel).
    pub px: i32,
    pub py: i32,
    /// The facing the save kept, radians.
    pub yaw: Option<f64>,
    /// Inside a dungeon: its location kind (MAPS.BSA's `locationType`) and its map id. None on the open world.
    pub inside: Option<(u8, u32)>,
    /// The line said where an underground save woke above ground.
    pub woke: Option<&'static str>,
}

/// An underground save as read: the dungeon's pixel, its map id, and the pit a drowned dungeon was entered by.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Underground {
    pixel: (i32, i32),
    map_id: Option<u32>,
    pit: Option<(i32, i32)>,
}

fn whole(v: &Value) -> Option<i32> {
    v.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 1e6).map(|f| f as i32)
}

fn underground(save: &Value) -> Option<Underground> {
    if !save["locationKey"].as_str().is_some_and(|k| k.starts_with("dungeon:")) {
        return None;
    }
    let at = &save["dungeon"]["pixel"];
    let oh = &save["modData"][OCEAN_HOLES_VENDOR];
    let pit = (oh["Active"].as_bool() == Some(true)).then(|| Some((whole(&oh["PitMapX"])?, whole(&oh["PitMapY"])?)));
    Some(Underground {
        pixel: (whole(&at["x"])?, whole(&at["y"])?),
        // the map id is MAPS.BSA's 32-bit integer read unsigned (net/online.js roomKeyFor)
        map_id: save["dungeon"]["mapId"].as_f64().filter(|f| f.fract() == 0.0).map(|f| f as i64 as u32),
        pit: pit.flatten(),
    })
}

/// Region `r`'s map table as the wake's search reads it.
fn region_rows(maps: &MapsFile, r: i32) -> Vec<Option<MapRow>> {
    let Ok(reg) = maps.region(r as usize) else { return Vec::new() };
    (reg.map_table.iter())
        .map(|e| {
            Some(MapRow {
                location_type: Some(f64::from(e.location_type)),
                dungeon_type: Some(f64::from(e.dungeon_type)),
                longitude: f64::from(e.longitude),
                latitude: f64::from(e.latitude),
            })
        })
        .collect()
}

/// BAY-OWN: the Bay's map row of the dungeon on `pixel` (the save's map id first): its kind and map id.
fn bay_dungeon(maps: &MapsFile, pixel: (i32, i32), map_id: Option<u32>) -> Option<(u8, u32)> {
    let r = maps.region_index_at(pixel.0, pixel.1);
    let reg = maps.region(r as usize).ok()?;
    let here = |e: &&dfo_assets::maps::MapTableEntry| {
        let (x, y) = longitude_latitude_to_map_pixel(f64::from(e.longitude), f64::from(e.latitude));
        (x, y) == (f64::from(pixel.0), f64::from(pixel.1))
    };
    let rows: Vec<_> = reg.map_table.iter().filter(here).collect();
    let row = rows.iter().find(|e| Some(e.map_id as u32) == map_id).or(rows.last())?;
    Some((row.location_type as u8, row.map_id as u32))
}

impl SavePlace {
    /// The save's place, or None for a save that names no pixel (a save that will not open, or a gzip-packed one).
    /// `maps` is MAPS.BSA, for an underground save's landing; without it such a save wakes at the dungeon's door.
    // shortcut: an underground save from before `dungeon` carried its pixel is found by its id across every location
    // in the JS (dungeonPixelFor); here it names no place. Add the scan when such saves are met.
    pub fn of(save: &Value, maps: Option<&MapsFile>) -> Option<SavePlace> {
        let yaw = save["position"]["yaw"].as_f64();
        if let Some(u) = underground(save) {
            return Some(Self::wake(u, yaw, maps));
        }
        let at = &save["position"]["mapPixel"];
        Some(SavePlace { px: whole(&at["x"])?, py: whole(&at["y"])?, yaw, inside: None, woke: None })
    }

    fn wake(u: Underground, yaw: Option<f64>, maps: Option<&MapsFile>) -> SavePlace {
        let (x, y) = u.pixel;
        // shortcut: the start cell is the shipped one; read the settings' Startup.StartCellX/Y when the app keeps them.
        if is_start_cell(Some((f64::from(x), f64::from(y))), DEFAULT_START_CELL) {
            if let Some(inside) = maps.and_then(|m| bay_dungeon(m, u.pixel, u.map_id)) {
                return SavePlace { px: x, py: y, yaw, inside: Some(inside), woke: None };
            }
        }
        let from = u.pit.unwrap_or(u.pixel);
        let door = |p: (i32, i32)| SavePlace {
            px: p.0,
            py: p.1,
            yaw: None,
            inside: None,
            woke: Some(underground_wake_text("dungeon")),
        };
        let open = dfo_terrain::ether::in_ether(from.0, from.1) || !dfo_terrain::in_bay(from.0, from.1);
        match maps {
            Some(m) if !open => {
                let table = region_rows(m, m.region_index_at(from.0, from.1));
                let (kind, at) = underground_wake_spot(&table, [f64::from(from.0), f64::from(from.1)]);
                SavePlace {
                    px: at[0] as i32,
                    py: at[1] as i32,
                    yaw: None,
                    inside: None,
                    woke: Some(underground_wake_text(kind)),
                }
            }
            _ => door(from),
        }
    }

    /// The room the place meets in: a dungeon's own (`dungeon:m<mapId>`, net/online.js roomKeyFor; the start dungeon
    /// is built whole, so its name carries no size tag), else the pixel's cell room (src/net/wire.js worldRoom).
    pub fn room(&self) -> String {
        match self.inside {
            Some((_, id)) => format!("dungeon:m{id}"),
            None => dfo_travel::world::world_room(f64::from(self.px), f64::from(self.py)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_save_names_its_pixel_and_its_room_past_the_bay_too() {
        let s = json!({"position": {"mapPixel": {"x": 213, "y": 340}, "yaw": 1.5}});
        let p = SavePlace::of(&s, None).unwrap();
        assert_eq!((p.px, p.py, p.yaw, p.inside), (213, 340, Some(1.5), None));
        assert_eq!(p.room(), "world:13,21");
        let west = SavePlace::of(&json!({"position": {"mapPixel": {"x": -40, "y": 1200}}}), None).unwrap();
        assert_eq!(west.room(), "world:-3,75");
        assert!(SavePlace::of(&json!({"position": null}), None).is_none());
        assert!(SavePlace::of(&json!({"position": {"mapPixel": {"x": 1.5, "y": 2}}}), None).is_none());
    }

    fn dungeon_save(x: i32, y: i32, map_id: u32) -> Value {
        json!({"locationKey": "dungeon:77", "position": [1.0, 2.0, 3.0],
            "dungeon": {"pixel": {"x": x, "y": y}, "mapId": map_id}})
    }

    #[test]
    fn an_underground_save_without_the_maps_wakes_at_its_door_past_the_bay_too() {
        for (x, y) in [(200, 300), (1592, -424)] {
            let p = SavePlace::of(&dungeon_save(x, y, 5), None).unwrap();
            assert_eq!((p.px, p.py, p.inside), (x, y, None));
            assert_eq!(p.woke, Some(underground_wake_text("dungeon")));
        }
        let pit = json!({"locationKey": "dungeon:1", "dungeon": {"pixel": {"x": 9, "y": 9}},
            "modData": {"ocean-holes": {"Active": true, "PitMapX": 12, "PitMapY": 13}}});
        assert_eq!(SavePlace::of(&pit, None).map(|p| (p.px, p.py)), Some((12, 13)), "the drowned dungeon's pit");
    }

    /// With MAPS.BSA: the start dungeon is entered again, a Bay dungeon wakes at its region's nearest safe place, and
    /// one past the Bay at its own door.
    #[test]
    fn an_underground_save_lands_as_the_online_load_lands_it() {
        let Some(a) = dfo_assets::arena2_path() else { return eprintln!("skipped: no ARENA2 (set ARENA2_PATH)") };
        let [m, c, p] = crate::places::maps_bytes(&a).unwrap();
        let maps = MapsFile::new(&m, &c, &p).unwrap();
        let (sx, sy) = (DEFAULT_START_CELL.0 as i32, DEFAULT_START_CELL.1 as i32);
        let hold = dfo_sysb::sw::start_dungeon::PRIVATEERS_HOLD_MAP_ID;
        let start = SavePlace::of(&dungeon_save(sx, sy, hold), Some(&maps)).unwrap();
        assert_eq!((start.px, start.py, start.woke), (sx, sy, None));
        assert_eq!(start.inside.map(|i| i.1), Some(hold));
        assert_eq!(start.room(), format!("dungeon:m{hold}"));
        let woke = SavePlace::of(&dungeon_save(sx + 20, sy + 20, 1), Some(&maps)).unwrap();
        assert!(woke.inside.is_none() && woke.woke.is_some() && (woke.px, woke.py) != (sx + 20, sy + 20), "{woke:?}");
        let far = SavePlace::of(&dungeon_save(1592, -424, 1), Some(&maps)).unwrap();
        assert_eq!((far.px, far.py, far.woke), (1592, -424, Some(underground_wake_text("dungeon"))));
    }
}
