//! Where the doors of the place shown lead, and which one the eye's ray presses: a town's building and dungeon-entrance
//! doors (src/scenes/exterior.js `buildingDoors` over dfo-scene's `building_doors`), a room's doors and enter markers
//! (src/scenes/interiorContext.js's `doors` and `enterMarkers`), a dungeon's exit doors (rdbLayout.js `exitDoors`), and
//! the press itself (src/player/activate.js `rayAabb` over enterExit.js `doorWorldAabb`).
//!
//! A town's doors are kept in its grid's frame (block (0, 0)'s corner at the origin); the client's scene may stand the
//! town elsewhere (on its ground), and the caller adds that shift. A room is in its own frame: the frame of the
//! building model whose door was entered (worldModes.js parents the room at `hit.door.matrix`), so the street door's
//! centre in the room's frame is the door's own model-local centre.

use std::collections::HashMap;
use std::path::Path;

use dfo_actors::player::doors::{door_world_aabb, Door};
use dfo_assets::arch3d::Arch3dFile;
use dfo_assets::blocks::BlocksFile;
use dfo_intent::Place;
use dfo_scene::build::{read_arena2, Arena2Kit, RMB_SIDE};
use dfo_scene::doors::StaticDoor;
use dfo_scene::dungeon::{layout_dungeon, online_size, plan_dungeon, DungeonSite};
use dfo_scene::interior::{layout_interior, lowest_y, InteriorModel, MARKER_ENTER, MARKER_REST};
use dfo_scene::mesh::{model_doors, DoorType, ModelDoor};

/// src/player/activate.js `DOOR_ACTIVATION_DISTANCE` (128 classic units): the farthest a static door is used from.
pub const DOOR_REACH: f64 = dfo_actors::player::enemy::DOOR_ACTIVATION_DISTANCE;
/// src/systems/talk/talk.js `RAY_DISTANCE` (3072 classic units): the farthest the ray meets a door at all.
pub const RAY_DISTANCE: f64 = 3072.0 * dfo_scene::GLOBAL_SCALE;
/// TextManager `youAreTooFarAway` (activate.js TOO_FAR_AWAY_TEXT).
pub const TOO_FAR_TEXT: &str = "You are too far away...";

/// One door of the place shown, in the place's frame, and where it leads.
#[derive(Clone, Debug, PartialEq)]
pub struct WayDoor {
    pub door: Door,
    pub kind: DoorType,
    /// The BLOCKS.BSA name of the town block it stands in ("" in a room or a dungeon).
    pub block: String,
    /// The block's subrecord whose room it opens.
    pub record: u32,
    /// The block's cell in its town's grid (x, row), and the town's MAPS map id (0 in a room or a dungeon).
    pub cell: [i32; 2],
    pub map_id: u32,
    /// The building is a tavern (BuildingTypes.Tavern, 15): a Wyrd Sister stands at its door in the festival.
    pub tavern: bool, // pkg-panels-open
    /// The building's record (its BuildingData: type, faction, quality), on a town's building door.
    pub building: Option<super::context::Building>,
}

/// A static door at `matrix` moved by `by`, as enterExit.js reads one.
pub fn door_of(s: &StaticDoor, by: [f64; 3]) -> Door {
    let mut matrix = s.matrix.map(f64::from);
    (0..3).for_each(|i| matrix[12 + i] += by[i]);
    Door { matrix, centre: s.centre, normal: s.normal, size: s.size }
}

/// ARCH3D's door faces of each model, read once a model.
struct Doors<'a> {
    arch: Arch3dFile<'a>,
    cache: HashMap<u32, Vec<ModelDoor>>,
}

impl Doors<'_> {
    /// The build's `doors` (dfo-scene build.rs Builder::doors): none where ARCH3D has no such model.
    fn of(&mut self, id: u32) -> Vec<ModelDoor> {
        let arch = &mut self.arch;
        let read = || arch.record_index(id).and_then(|i| arch.mesh(i).ok()).map_or_else(Vec::new, |m| model_doors(&m));
        self.cache.entry(id).or_insert_with(read).clone()
    }
}

/// A town's doors in its grid's frame, and its grid's width and height (blocks): the Bay's MAPS.BSA row, else past
/// the Bay the far place's grid and id (`crate::places::far_town_grid`). Only a building door whose subrecord has a
/// room, and a dungeon entrance, are kept.
// shortcut: a block the port makes itself (dfo-scene own.rs) gives no doors, since it has no BLOCKS.BSA room
// load_interior can lay; read its rooms once dfo-scene lays an own block's interior.
pub fn town_doors(arena2: &Path, place: &Place) -> Result<(Vec<WayDoor>, [usize; 2]), String> {
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let (grid, map_id) = match crate::places::bay_row(arena2, place)? {
        Some(loc) => (dfo_scene::build::bay_town_grid(&loc), loc.map_table_data.map_id as u32),
        None => {
            let (px, py) = place.pixel().ok_or("no town stands there")?;
            crate::places::far_town_grid(arena2, &blocks, px, py).ok_or("no town stands there")?
        }
    };
    let own = dfo_scene::own::own_for(&grid.block_names);
    let arch_bytes = read_arena2(arena2, "ARCH3D.BSA")?;
    let mut doors = Doors { arch: Arch3dFile::new(&arch_bytes).map_err(|e| e.0)?, cache: HashMap::new() };
    let mut out = Vec::new();
    for y in 0..grid.height {
        for x in 0..grid.width {
            let Some(raw) = grid.block_names.get(y * grid.width + x) else { continue };
            if own.blocks.contains_key(raw) {
                continue;
            }
            let name = blocks.check_name(raw);
            let Some(index) = (!name.is_empty()).then(|| blocks.block_index(&name)).flatten() else { continue };
            let Ok(block) = blocks.block(index) else { continue };
            let Some(rmb) = &block.rmb_block else { continue };
            // lay_grid_with's origin: block (x, y) at x and z of x and y block sides
            let at = [x as f64 * RMB_SIDE, 0.0, y as f64 * RMB_SIDE];
            let fh = &rmb.fld_header;
            let mut sizes: HashMap<u32, [f32; 3]> = HashMap::new();
            for sub in &rmb.sub_records {
                let Some(id) = sub.exterior.block3d_object_records.first().map(|m| m.model_id_num as u32) else {
                    continue;
                };
                let arch = &mut doors.arch;
                if let Some(m) = arch.record_index(id).and_then(|i| arch.mesh(i).ok()) {
                    sizes.insert(id, m.size);
                }
            }
            // houseFootprintM2: the building's model (its subrecord's first exterior model), its box's width by depth
            let ground_of = |record: u32| {
                let sub = rmb.sub_records.get(record as usize);
                let id = sub.and_then(|s| s.exterior.block3d_object_records.first()).map(|m| m.model_id_num as u32);
                let size = id.and_then(|id| sizes.get(&id).copied()).unwrap_or([0.0; 3]);
                let size = serde_json::json!({ "x": size[0], "y": size[1], "z": size[2] });
                dfo_realm::online::homes::home_footprint_m2(&size, dfo_scene::GLOBAL_SCALE)
            };
            let building_of = |record: u32| {
                let n = fh.building_data_list.len().min(fh.num_block_data_records as usize);
                fh.building_data_list[..n].get(record as usize).map(|b| super::context::Building {
                    building_type: f64::from(b.building_type),
                    faction_id: f64::from(b.faction_id),
                    quality: f64::from(b.quality),
                    ground: ground_of(record),
                    town_blocks: (grid.width * grid.height) as f64,
                })
            };
            let way = |door, kind, record: u32| WayDoor {
                door,
                kind,
                block: name.clone(),
                record,
                cell: [x as i32, y as i32],
                map_id,
                // pkg-panels-open: witchesDecor.js witchesDressing stands a Wyrd Sister at each tavern's door
                tavern: rmb.fld_header.building_data_list.get(record as usize).is_some_and(|b| b.building_type == 15),
                building: (kind == DoorType::Building).then(|| building_of(record)).flatten(),
            };
            for s in dfo_scene::rmb::building_doors(rmb, index, |id| doors.of(id)) {
                let room = s.door_type == DoorType::Building && dfo_scene::interior::has_interior(rmb, s.record_index);
                if room || s.door_type == DoorType::DungeonEntrance {
                    let record = s.record_index as u32;
                    out.push(way(door_of(&s, at), s.door_type, record));
                }
            }
            // exterior.js reads the doors of every placed model: a dungeon's entrance is often a block's own (misc)
            // model, laid after the subrecords' (layout_rmb_block's order)
            let subs: usize = rmb.sub_records.iter().map(|s| s.exterior.block3d_object_records.len()).sum();
            for p in dfo_scene::rmb::layout_rmb_block(rmb, 0).models.iter().skip(subs) {
                for s in dfo_scene::doors::static_doors(&doors.of(p.model_id), index, 0, &p.matrix) {
                    if s.door_type == DoorType::DungeonEntrance {
                        out.push(way(door_of(&s, at), s.door_type, 0));
                    }
                }
            }
        }
    }
    Ok((out, [grid.width, grid.height]))
}

/// A room as its landing reads it: its doors and its enter (or rest) markers, in the room's frame.
pub struct Room {
    pub doors: Vec<Door>,
    pub markers: Vec<[f64; 3]>,
    /// The treasure markers (interiorContext.js treasureMarkers: INTERIOR_MARKER.TREASURE, 19).
    pub treasure: Vec<[f64; 3]>,
    /// The room's people (collectInteriorPeople: each record's point, the y axis flipped).
    pub people: Vec<RoomPerson>,
    /// The room's action doors, each a box about its model's bounds (the closed matrix).
    pub action_doors: Vec<ActionDoor>,
    /// The room's shelf-set models (interiorContext.js `shelves`: isShopShelfModel), each a box about its bounds.
    pub shelves: Vec<Door>,
    /// The record's first enter marker, else its rest marker (where a tavern's card table walk starts), and every
    /// marker's and flat's point (what the table keeps off).
    pub enter: Option<[f64; 3]>,
    pub marker_points: Vec<[f64; 3]>,
    pub flats: Vec<[f64; 3]>,
}

/// One of a room's people as its record lays it.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomPerson {
    pub pos: [f64; 3],
    pub archive: u16,
    pub record: u16,
    pub faction_id: f64,
    /// The record's position (the arena's gate people are found by it).
    pub position: u32,
    /// The record's own coordinates and flags (staticNpcData's hash and gender).
    pub raw: [i32; 3],
    pub flags: u8,
    /// A person a quest stood (standQuestFlatIn), not the room's own record.
    pub quest_person: bool,
}

/// One of a room's action doors (interiorLayout.js actionDoors): its closed box and its open turn (native units).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActionDoor {
    pub door: Door,
    pub open_rotation: i16,
}

/// The model's bounds as a door box in its own frame: centre and size.
fn bounds(positions: &[f32]) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in positions.chunks_exact(3) {
        (0..3).for_each(|i| {
            lo[i] = lo[i].min(f64::from(p[i]));
            hi[i] = hi[i].max(f64::from(p[i]));
        });
    }
    if lo[0] > hi[0] {
        return ([0.0; 3], [0.0; 3]);
    }
    ([0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0), [0, 1, 2].map(|i| hi[i] - lo[i]))
}

/// interiorLayout.js INTERIOR_MARKER.TREASURE.
const MARKER_TREASURE: u16 = 19;

const GLOBAL: f64 = dfo_scene::GLOBAL_SCALE;

/// The room of `block`'s subrecord `record`, laid as dfo-scene's load_interior lays it.
pub fn room_of(arena2: &Path, block: &str, record: u32) -> Result<Room, String> {
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let upper = block.to_ascii_uppercase();
    let index = blocks.block_index(&upper).ok_or_else(|| format!("no block {upper}"))?;
    let df = blocks.block(index).map_err(|e| e.0)?;
    let rmb = df.rmb_block.as_ref().ok_or_else(|| format!("{upper} is no RMB block"))?;
    let arch_bytes = read_arena2(arena2, "ARCH3D.BSA")?;
    let mut doors = Doors { arch: Arch3dFile::new(&arch_bytes).map_err(|e| e.0)?, cache: HashMap::new() };
    let mut kit = Arena2Kit::new(arena2)?;
    let model_of = |id| kit.model(id).map(|m| InteriorModel { lowest_y: lowest_y(&m.positions), doors: doors.of(id) });
    let laid = layout_interior(rmb, index, record as usize, model_of)?;
    let action_doors = laid
        .action_doors
        .iter()
        // a door whose model this data set lacks is skipped, as load_interior lays no mesh for it
        .filter_map(|d| {
            let (centre, size) = bounds(&kit.model(d.placed.model_id)?.positions);
            let door = Door { matrix: d.placed.matrix.map(f64::from), centre, normal: [0.0, 0.0, 1.0], size };
            Some(ActionDoor { door, open_rotation: d.open_rotation })
        })
        .collect();
    // interiorContext.js: a placement whose model is a shop shelf's (shopStock.js isShopShelfModel) is a shelf
    let shelves = laid
        .placements
        .iter()
        .filter(|p| dfo_tail::decor::catalogue::is_shop_shelf_model(Some(&serde_json::json!(p.placed.model_id))))
        .filter_map(|p| {
            let (centre, size) = bounds(&kit.model(p.placed.model_id)?.positions);
            Some(Door { matrix: p.placed.matrix.map(f64::from), centre, normal: [0.0, 0.0, 1.0], size })
        })
        .collect();
    let s = GLOBAL;
    let people = rmb.sub_records[record as usize]
        .interior
        .block_people_records
        .iter()
        .map(|o| RoomPerson {
            pos: [f64::from(o.x_pos) * s, -f64::from(o.y_pos) * s, f64::from(o.z_pos) * s],
            archive: o.texture_archive,
            record: o.texture_record,
            faction_id: f64::from(o.faction_id),
            position: o.position as u32,
            raw: [o.x_pos, o.y_pos, o.z_pos],
            flags: o.flags,
            quest_person: false,
        })
        .collect();
    let markers = laid.markers.iter().filter(|m| m.record == MARKER_ENTER || m.record == MARKER_REST).map(|m| m.pos);
    let treasure = laid.markers.iter().filter(|m| m.record == MARKER_TREASURE).map(|m| m.pos).collect();
    Ok(Room {
        doors: laid.doors.iter().map(|d| door_of(d, [0.0; 3])).collect(),
        markers: markers.collect(),
        treasure,
        people,
        action_doors,
        shelves,
        enter: laid.enter_marker(),
        marker_points: laid.markers.iter().map(|m| m.pos).collect(),
        flats: laid.flats.iter().map(|f| f.pos).collect(),
    })
}

/// A Bay dungeon's exit doors in its frame, laid as places.rs lays it (the online world's size).
pub fn dungeon_exits(arena2: &Path, place: &Place) -> Result<Vec<Door>, String> {
    let loc = crate::places::bay_row(arena2, place)?.ok_or("no Bay dungeon stands there")?;
    let site = DungeonSite::of_location(&loc).ok_or("that place has no dungeon")?;
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&blocks_bytes).map_err(|e| e.0)?;
    let arch_bytes = read_arena2(arena2, "ARCH3D.BSA")?;
    let mut doors = Doors { arch: Arch3dFile::new(&arch_bytes).map_err(|e| e.0)?, cache: HashMap::new() };
    let plan = plan_dungeon(&site, online_size(&site, false), false);
    let laid = layout_dungeon(&blocks, &site, &plan.blocks, |id| doors.of(id))?;
    let exits = laid.blocks.iter().flat_map(|b| {
        let at = [b.origin[0], 0.0, b.origin[1]];
        b.layout.exit_doors.iter().filter(|d| d.door_type == DoorType::DungeonExit).map(move |d| door_of(d, at))
    });
    Ok(exits.collect())
}

/// The dungeon under a town's place: its Bay row's, else past the Bay a capital centre's castle (load_off_row's).
pub fn dungeon_place(arena2: &Path, street: &Place) -> Option<Place> {
    let Place::Exterior { px, py, region, location } = street else { return None };
    let kind = match crate::places::bay_row(arena2, street).ok()? {
        Some(loc) => {
            DungeonSite::of_location(&loc)?;
            loc.map_table_data.location_type as u8
        }
        None => 0,
    };
    let place = Place::Dungeon { px: *px, py: *py, kind, region: region.clone(), location: location.clone() };
    crate::places::dungeon_site(arena2, &place).map(|_| place)
}

/// smallerDungeons.js dungeonRoomSize: the size the dungeon is built at online, and `+n` for the curated block it
/// took (curatedSplice.js curatedLocation); the client lays no instance, so never whole by one.
fn room_size(site: &DungeonSite) -> String {
    let plan = plan_dungeon(site, online_size(site, false), false);
    let size = match plan.size {
        dfo_scene::dungeon::DungeonSize::Medium => "medium",
        dfo_scene::dungeon::DungeonSize::Small => "small",
        dfo_scene::dungeon::DungeonSize::Full => "full",
    };
    match plan.curated {
        Some(n) if n > 0 => format!("{size}+{n}"),
        _ => size.to_string(),
    }
}

/// wire.js dungeonRoomTag: `.m` or `.s` for the size word, then `.c<n>` for a curated number of one to three digits.
fn room_tag(size: &str) -> String {
    let (s, c) = size.split_once('+').unwrap_or((size, ""));
    let s = match s {
        "medium" => ".m",
        "small" => ".s",
        _ => "",
    };
    let c_ok = (1..=3).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_digit()) && !c.starts_with('0');
    if c_ok {
        format!("{s}.c{c}")
    } else {
        s.to_string()
    }
}

/// The relay room of a town's dungeon (net/online.js roomKeyFor's dungeon arm): `dungeon:m<mapId>` and the tag of
/// its room size (wire.js dungeonRoomTag: `.m` or `.s`, then `.c<n>` for a curated block).
pub fn dungeon_room(arena2: &Path, street: &Place) -> Option<String> {
    let place = dungeon_place(arena2, street)?;
    let (site, _, _) = crate::places::dungeon_site(arena2, &place)?;
    let tag = room_tag(&room_size(&site));
    (site.map_id > 0).then(|| format!("dungeon:m{}{tag}", site.map_id))
}

/// worldModes.js roomIdentity's dungeon arm: the dungeon's mapId, region and name, and its room size
/// (dungeonRoomSize). None where the place is no dungeon.
// shortcut: no `instance` (placeInstance): the client lays none; add it with that slot.
pub fn dungeon_identity(arena2: &Path, place: &Place) -> Option<serde_json::Value> {
    let (site, region, name) = crate::places::dungeon_site(arena2, place)?;
    Some(serde_json::json!({
        "kind": "dungeon",
        "mapId": site.map_id,
        "regionIndex": region,
        "name": name,
        "size": room_size(&site),
        "instance": null,
    }))
}

/// activate.js `rayAabb`: the ray's distance to the box, 0 from inside it, or None when it misses.
pub fn ray_aabb(origin: [f64; 3], dir: [f64; 3], (min, max): ([f64; 3], [f64; 3])) -> Option<f64> {
    let (mut t_min, mut t_max) = (0.0f64, f64::INFINITY);
    for a in 0..3 {
        if dir[a].abs() < 1e-9 {
            if origin[a] < min[a] || origin[a] > max[a] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / dir[a];
        let (mut t0, mut t1) = ((min[a] - origin[a]) * inv, (max[a] - origin[a]) * inv);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        t_min = t_min.max(t0);
        t_max = t_max.min(t1);
        if t_min > t_max {
            return None;
        }
    }
    Some(t_min)
}

/// The door the ray from `eye` along `dir` meets first within RAY_DISTANCE (worldModes.js's static-door targets), and
/// its distance; the first listed wins a tie, as pickActivatableHit's strict `<` keeps it.
// shortcut: the ray is not stopped by a wall (pickActivatableHit's collider) nor met by a nearer foe first (a room's
// person is weighed by the caller); read the place's collider and the shown mobiles here when a press can name them.
pub fn pick(eye: [f64; 3], dir: [f64; 3], doors: &[Door]) -> Option<(usize, f64)> {
    let hits = doors.iter().enumerate().filter_map(|(i, d)| Some((i, ray_aabb(eye, dir, door_world_aabb(d))?)));
    hits.filter(|&(_, t)| t <= RAY_DISTANCE).fold(None, |best, (i, t)| match best {
        Some((_, b)) if b <= t => best,
        _ => Some((i, t)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door_at(x: f64) -> Door {
        let mut matrix = [0.0; 16];
        (0..4).for_each(|i| matrix[i * 5] = 1.0);
        matrix[12] = x;
        Door { matrix, centre: [0.0, 1.0, 0.0], normal: [0.0, 0.0, -1.0], size: [0.1, 2.0, 1.0] }
    }

    /// TAMRIEL-WIDE: a capital's slice and a countryside town past the Bay have doors, each carrying its far id.
    #[test]
    fn towns_past_the_bay_have_doors() {
        let Ok(a) = std::env::var("ARENA2_PATH").map(std::path::PathBuf::from) else { return };
        if !dfo_scene::places::default_path().exists() {
            eprintln!("skipped: no places bake (node conformance/run-all.mjs)");
            return;
        }
        for (px, py) in [(3293, 550), (1592, -424)] {
            assert!(!dfo_terrain::in_bay(px, py));
            let place = Place::Exterior { px, py, region: String::new(), location: String::new() };
            let (doors, grid) = town_doors(&a, &place).unwrap();
            assert!(grid[0] * grid[1] > 0, "({px}, {py}) has a grid");
            assert!(doors.iter().any(|d| d.kind == DoorType::Building), "({px}, {py}) has a building door");
            let blocks_bytes = read_arena2(&a, "BLOCKS.BSA").unwrap();
            let blocks = BlocksFile::new(&blocks_bytes).unwrap();
            let (_, id) = crate::places::far_town_grid(&a, &blocks, px, py).unwrap();
            assert!(doors.iter().all(|d| d.map_id == id), "({px}, {py}) doors carry the far id");
        }
    }

    #[test]
    fn a_rooms_tag_is_wire_js_dungeon_room_tags() {
        assert_eq!(room_tag("medium+2"), ".m.c2");
        assert_eq!(room_tag("full+14"), ".c14");
        assert_eq!(room_tag("small"), ".s");
        assert_eq!(room_tag("full+0"), "");
        assert_eq!(room_tag("medium+1000"), ".m");
    }

    /// TAMRIEL-WIDE: a lair past the Bay has its own identity, its map id its lair's and its size word the plan's.
    #[test]
    fn a_lair_past_the_bay_has_an_identity() {
        let Ok(a) = std::env::var("ARENA2_PATH").map(std::path::PathBuf::from) else { return };
        let c = dfo_scene::dungeon::lair_cell_of(1600, -400).unwrap();
        let (px, py) = dfo_scene::dungeon::lair_site(c);
        let lair = Place::Dungeon { px, py, kind: 7, region: "Skyrim".into(), location: "a lair".into() };
        let Some(id) = dungeon_identity(&a, &lair) else {
            eprintln!("skipped: no lair on that cell");
            return;
        };
        let (site, _, _) = crate::places::dungeon_site(&a, &lair).unwrap();
        assert_eq!(id["mapId"], site.map_id);
        assert!(site.game_made, "a lair may take a curated block");
        let plan = plan_dungeon(&site, online_size(&site, false), false);
        let want = plan.curated.map_or(String::new(), |n| format!("+{n}"));
        assert!(id["size"].as_str().unwrap().ends_with(&want), "{id}");
    }

    #[test]
    fn the_ray_meets_the_box_where_activate_js_does() {
        let b = ([-1.0, -1.0, 4.0], [1.0, 1.0, 6.0]);
        assert_eq!(ray_aabb([0.0; 3], [0.0, 0.0, 1.0], b), Some(4.0));
        assert_eq!(ray_aabb([0.0, 0.0, 5.0], [0.0, 0.0, 1.0], b), Some(0.0), "inside: 0");
        assert_eq!(ray_aabb([0.0; 3], [0.0, 0.0, -1.0], b), None, "behind");
        assert_eq!(ray_aabb([2.0, 0.0, 0.0], [0.0, 0.0, 1.0], b), None, "beside, along an axis");
    }

    #[test]
    fn the_nearest_door_on_the_ray_is_pressed() {
        let doors = [door_at(0.0), door_at(0.2)];
        let (i, t) = pick([0.0, 1.0, -3.0], [0.0, 0.0, 1.0], &doors).unwrap();
        assert_eq!(i, 0, "a tie keeps the first");
        assert!((t - (3.0 - 0.75)).abs() < 1e-9, "the box is padded square to the door's width: {t}");
        assert_eq!(pick([0.0, 1.0, -3.0], [0.0, 0.0, -1.0], &doors), None);
        assert_eq!(pick([0.0, 1.0, -100.0], [0.0, 0.0, 1.0], &doors), None, "past the ray's reach");
    }
}

/// The place's surfaces as world triangles, for the activation ray's wall test (activate.js: a collider raycast
/// rejects a target behind geometry).
#[derive(Clone, Debug, Default)]
pub struct Walls(pub Vec<[[f32; 3]; 3]>);

impl Walls {
    /// Every mesh's triangles, placed by its model matrix.
    pub fn of(meshes: &[dfo_render::MeshData]) -> Walls {
        let mut out = Vec::new();
        for m in meshes {
            let p = |i: u32| {
                let v = &m.positions[i as usize * 3..i as usize * 3 + 3];
                let t = &m.model;
                [0, 1, 2].map(|r| t[r] * v[0] + t[4 + r] * v[1] + t[8 + r] * v[2] + t[12 + r])
            };
            for tri in m.indices.chunks_exact(3) {
                out.push([p(tri[0]), p(tri[1]), p(tri[2])]);
            }
        }
        Walls(out)
    }

    /// The nearest surface along the ray within `max`, or infinity (Moller-Trumbore, both faces).
    pub fn raycast(&self, eye: [f64; 3], dir: [f64; 3], max: f64) -> f64 {
        let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let cross = |a: [f64; 3], b: [f64; 3]| {
            [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
        };
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let mut best = f64::INFINITY;
        for t in &self.0 {
            let [a, b, c] = t.map(|v| v.map(f64::from));
            let (e1, e2) = (sub(b, a), sub(c, a));
            let h = cross(dir, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-12 {
                continue;
            }
            let f = 1.0 / det;
            let s = sub(eye, a);
            let u = f * dot(s, h);
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = cross(s, e1);
            let v = f * dot(dir, q);
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let d = f * dot(e2, q);
            if d > 1e-6 && d < best && d <= max {
                best = d;
            }
        }
        best
    }
}
