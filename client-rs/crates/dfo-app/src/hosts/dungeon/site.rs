//! What the dungeon's hosts read of the dungeon they stand in: its MAPS row (as the JS location object), its laid
//! blocks, each block's layout markers (src/world/rdbLayout.js `markers`: an editor marker or a fixed treasure, which
//! dfo-scene's RdbLayout does not keep), its doors' points, and the professions' name for it
//! (src/scenes/dungeonIdentity.js, dfo-scenerules `dungeon_identity`).

use std::path::Path;

use dfo_assets::blocks::{BlocksFile, RDB_RESOURCE_FLAT};
use dfo_intent::Place;
use dfo_scene::build::read_arena2;
use dfo_scene::dungeon::{layout_dungeon, online_size, plan_dungeon, DungeonLayout, DungeonSite};
use dfo_scene::dungeon_dress::Marker;
use dfo_scene::mesh::DoorType;
use dfo_scene::GLOBAL_SCALE;
use serde_json::Value;

type V3 = [f64; 3];

/// src/world/rdbLayout.js: the editor markers' archive, and the fixed treasures'.
const EDITOR_FLATS_ARCHIVE: u16 = 199;
const FIXED_TREASURE_FLATS_ARCHIVE: u16 = 216;

/// A dungeon as its hosts read it: a Bay dungeon, or a lair past the Bay.
pub struct DungeonData {
    /// The MAPS row in the JS location's shape (camelCase fields); a lair's is made up from its site.
    pub loc: Value,
    pub laid: DungeonLayout,
    /// Each laid block's layout markers, block-local, in object order.
    pub markers: Vec<Vec<Marker>>,
    /// The site's MapTableData.MapId (a lair's is its place id): what a door's lock is keyed by.
    pub map_id: u32,
}

/// The dungeon of a place laid out again as places.rs builds it, with its markers: the Bay's row on its pixel, else
/// the lair of its kind past the Bay (places.rs load_off_row, src/scenes/tamrielPlacesHost.js lairAt).
// shortcut: BLOCKS.BSA and MAPS.BSA are read a second time on entry; keep the layout on dfo-scene's Built when the
// hosts need more of it. A spawned dungeon is not laid (places.rs lays none either).
pub fn dungeon_of(arena2: &Path, place: &Place) -> Option<DungeonData> {
    let (site, loc) = match crate::places::bay_row(arena2, place).ok()? {
        Some(loc) => (DungeonSite::of_location(&loc)?, serde_json::to_value(&loc).ok()?),
        None => lair_of(arena2, place)?,
    };
    laid_site(arena2, &site, loc)
}

/// A site laid out at the online size with its markers, `loc` standing for its location.
pub fn laid_site(arena2: &Path, site: &DungeonSite, loc: Value) -> Option<DungeonData> {
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA").ok()?;
    let blocks = BlocksFile::new(&blocks_bytes).ok()?;
    let plan = plan_dungeon(site, online_size(site, false), false);
    let laid = layout_dungeon(&blocks, site, &plan.blocks, |_| Vec::new()).ok()?;
    let markers = laid.blocks.iter().map(|b| markers_of(&blocks, b.block_index)).collect();
    Some(DungeonData { loc, laid, markers, map_id: site.map_id })
}

/// A lair past the Bay: its site, and a location standing for it (its map id, type and climate).
fn lair_of(arena2: &Path, place: &Place) -> Option<(DungeonSite, Value)> {
    let Place::Dungeon { px, py, kind, .. } = *place else { return None };
    if dfo_terrain::in_bay(px, py) {
        return None;
    }
    let climate = crate::exterior::Ground::open(arena2, (px, py)).ok()?.climate().ok()?;
    let site = dfo_scene::build::lair_site(arena2, px, py, kind as u32, climate).ok()?;
    let loc = serde_json::json!({
        "hasDungeon": true,
        "mapTableData": { "mapId": site.map_id, "dungeonType": site.dungeon_type },
        "climate": { "worldClimate": climate },
    });
    Some((site, loc))
}

/// rdbLayout.js's `markers`: each editor marker (archive None) and fixed treasure flat, scaled as the layout's.
fn markers_of(blocks: &BlocksFile, index: usize) -> Vec<Marker> {
    let Ok(df) = blocks.block(index) else { return Vec::new() };
    let Some(rdb) = df.rdb_block.as_ref() else { return Vec::new() };
    let objects = rdb.object_root_list.iter().filter_map(|g| g.rdb_objects.as_ref()).flatten();
    (objects.filter(|o| o.object_type == RDB_RESOURCE_FLAT))
        .filter_map(|o| {
            let fr = &o.resources.flat_resource;
            let archive = match fr.texture_archive {
                EDITOR_FLATS_ARCHIVE => None,
                FIXED_TREASURE_FLATS_ARCHIVE => Some(FIXED_TREASURE_FLATS_ARCHIVE as u32),
                _ => return None,
            };
            let (x, y, z) =
                (o.x_pos as f64 * GLOBAL_SCALE, -(o.y_pos as f64) * GLOBAL_SCALE, o.z_pos as f64 * GLOBAL_SCALE);
            Some(Marker { archive, record: fr.texture_record as u32, x, y, z })
        })
        .collect()
}

/// fireLayoutInputs' doors (dungeonFires.js): each action door at its origin and each dungeon-exit door at its face's
/// centre, in the dungeon's frame.
pub fn door_points(laid: &DungeonLayout) -> Vec<V3> {
    let mut out = Vec::new();
    for b in &laid.blocks {
        let moved = |p: V3| [p[0] + b.origin[0], p[1], p[2] + b.origin[1]];
        for d in &b.layout.action_doors {
            out.push(moved([d.matrix[12] as f64, d.matrix[13] as f64, d.matrix[14] as f64]));
        }
        for d in b.layout.exit_doors.iter().filter(|d| d.door_type == DoorType::DungeonExit) {
            let (m, c) = (&d.matrix, d.centre);
            let e = |i: usize| m[i] as f64;
            out.push(moved([
                e(0) * c[0] + e(4) * c[1] + e(8) * c[2] + e(12),
                e(1) * c[0] + e(5) * c[1] + e(9) * c[2] + e(13),
                e(2) * c[0] + e(6) * c[1] + e(10) * c[2] + e(14),
            ]));
        }
    }
    out
}

/// `dungeonIdentity(loc)`: the professions' key, climate and region of the dungeon. An Ocean Hole's pit past the Bay
/// reads its ground's; the viewer keeps no ground there, so it reads the row's own.
pub fn identity_of(loc: &Value) -> Option<Value> {
    dfo_scenerules::scenes::top::dungeon_identity::dungeon_identity(loc, &mut |_, _| None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn identity_keys_a_bay_dungeon_by_its_twenty_bits() {
        let loc = json!({ "mapTableData": { "mapId": 0x1234_5678u32 }, "climate": { "worldClimate": 227 }, "regionIndex": 17 });
        let id = identity_of(&loc).unwrap();
        assert_eq!(id["id"], json!(0x45678));
        assert_eq!((id["climate"].clone(), id["region"].clone()), (json!(227), json!(17)));
    }
}
