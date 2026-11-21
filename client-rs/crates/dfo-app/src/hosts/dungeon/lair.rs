//! A revenant lair's door (src/scenes/lairHost.js `createLairDoor`): whether a place's dungeon can be entered (its
//! blocks place DFU's dungeon-entrance door), kept per model and per pixel, the nearest enterable dungeon within a
//! rumor's reach (`nearest`), and the dungeons a board names round a pixel (`dungeons`). The laws are dfo-tail's and
//! dfo-trades'; the map's reading (a pixel's dungeon, region and laid blocks) is the caller's.

use std::cell::RefCell;
use std::collections::HashMap;

use dfo_assets::arch3d::Arch3dFile;
use dfo_scene::travel_dungeon::{mesh_has_dungeon_entrance, SubMeshDoor};
use dfo_tail::revenant::lair::{blocks_place_entrance, nearest_lair_door};
use dfo_trades::bounty::board::bounty_dungeons;
use serde_json::{json, Value};

/// What the door reads of the map: a pixel's dungeon name, its region, and its laid blocks (`layoutLocation`'s,
/// None where the place has no exterior), and whether a model carries the entrance door (None: unread).
pub struct LairMap<'a> {
    pub dungeon_at: &'a dyn Fn(i64, i64) -> Option<String>,
    pub region_at: &'a dyn Fn(i64, i64) -> i64,
    pub blocks_at: &'a dyn Fn(i64, i64, bool) -> Option<Value>,
    pub entrance_of: &'a dyn Fn(u32) -> Option<bool>,
}

/// The door's memory: each model's answer, each pixel's (by the Enhanced row).
#[derive(Default)]
pub struct LairDoor {
    by_model: RefCell<HashMap<u32, Option<bool>>>,
    by_pixel: RefCell<HashMap<(bool, i64, i64), bool>>,
}

/// `meshHasDungeonEntrance` over a model of ARCH3D.BSA, None where it cannot be read.
pub fn entrance_in(arch: &mut Arch3dFile, id: u32) -> Option<bool> {
    let i = arch.record_index(id)?;
    let mesh = arch.mesh(i).ok()?;
    let subs: Vec<SubMeshDoor> = (mesh.sub_meshes.iter())
        .map(|s| SubMeshDoor { archive: s.texture_archive, record: s.texture_record, has_plane: !s.planes.is_empty() })
        .collect();
    Some(mesh_has_dungeon_entrance(&subs))
}

impl LairDoor {
    /// `enterable(px, py)`: false only where the place's blocks are read whole and none places the entrance.
    pub fn enterable(&self, map: &LairMap, px: i64, py: i64, enhanced: bool) -> bool {
        if let Some(v) = self.by_pixel.borrow().get(&(enhanced, px, py)) {
            return *v;
        }
        let entrance = |id: Option<&Value>| {
            let id = id.and_then(Value::as_u64)? as u32;
            *self.by_model.borrow_mut().entry(id).or_insert_with(|| (map.entrance_of)(id))
        };
        let v = (map.blocks_at)(px, py, enhanced)
            .is_none_or(|b| blocks_place_entrance(Some(&b), &entrance, enhanced) != Some(false));
        self.by_pixel.borrow_mut().insert((enhanced, px, py), v);
        v
    }

    /// `nearest(px, py)`: the closest enterable dungeon as a lair (`{ px, py, name, region }`), else None.
    pub fn nearest(&self, map: &LairMap, px: i64, py: i64, enhanced: bool) -> Option<Value> {
        nearest_lair_door(
            px as f64,
            py as f64,
            &|x, y| (map.dungeon_at)(x as i64, y as i64),
            &|x, y| self.enterable(map, x as i64, y as i64, enhanced),
            &|x, y| json!((map.region_at)(x as i64, y as i64)),
        )
    }

    /// `dungeons`: the board's dungeons round (px, py) that can be entered, each with its region.
    pub fn dungeons(&self, map: &LairMap, px: i64, py: i64, enhanced: bool) -> Vec<Value> {
        (bounty_dungeons(px, py, |x, y| (map.dungeon_at)(x, y), None).into_iter())
            .filter(|d| self.enterable(map, d.px, d.py, enhanced))
            .map(|d| json!({ "px": d.px, "py": d.py, "name": d.name, "graveyard": d.graveyard, "region": (map.region_at)(d.px, d.py) }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn a_place_without_the_door_is_passed_over_and_each_answer_is_kept() {
        let reads = Cell::new(0);
        let dungeon_at = |x: i64, y: i64| ((x, y) == (102, 100) || (x, y) == (99, 99)).then(|| "Crypt".to_string());
        let region_at = |_: i64, _: i64| 17;
        // the nearer one's blocks place no entrance; the farther one's does
        let blocks_at = |x: i64, _: i64, _: bool| {
            let id = if x == 99 { 1 } else { 2 };
            Some(json!([{ "layout": { "models": [{ "modelIdNum": id }] } }]))
        };
        let entrance_of = |id: u32| {
            reads.set(reads.get() + 1);
            Some(id == 2)
        };
        let map = LairMap {
            dungeon_at: &dungeon_at,
            region_at: &region_at,
            blocks_at: &blocks_at,
            entrance_of: &entrance_of,
        };
        let door = LairDoor::default();
        let lair = door.nearest(&map, 100, 100, false).expect("the far crypt has a door");
        assert_eq!((lair["px"].as_f64(), lair["region"].as_i64()), (Some(102.0), Some(17)));
        let n = reads.get();
        assert!(!door.enterable(&map, 99, 99, false));
        assert_eq!(reads.get(), n, "kept, not read again");
    }

    #[test]
    fn a_place_past_the_bay_is_looked_at_by_its_world_pixel() {
        // TAMRIEL-WIDE: a pixel past the Bay's 1000 x 500 is the world's too
        let dungeon_at = |x: i64, y: i64| ((x, y) == (1841, -619)).then(|| "Barrow".to_string());
        let (region_at, blocks_at, entrance_of) = (|_: i64, _: i64| 63, |_: i64, _: i64, _: bool| None, |_: u32| None);
        let map = LairMap {
            dungeon_at: &dungeon_at,
            region_at: &region_at,
            blocks_at: &blocks_at,
            entrance_of: &entrance_of,
        };
        let lair = LairDoor::default().nearest(&map, 1840, -620, false).expect("past the Bay");
        assert_eq!(lair["name"], "Barrow");
    }
}
