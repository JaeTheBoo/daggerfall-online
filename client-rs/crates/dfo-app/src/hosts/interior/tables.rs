//! A tavern's card tables (src/scenes/interiorContext.js placeCardTable, worldModes.js cardSeatsOf): the chips table,
//! then the gold one, each stood where dfo-scene's walk from the room's enter marker finds floor for it, drawn and
//! collided as one of the room's models, and seated round its own box.

use dfo_actors::player::doors::Door;
use dfo_arena::card::holdem::holdem_gold_table;
use dfo_motor::collider::Collider;
use dfo_render::{MeshData, MeshDraw, TexKey};
use dfo_scene::card_table::{placed_table_spot, Avoid, RoomProbe, TAVERN_CARD_TABLES};
use dfo_scene::cards::table_prop::{
    card_table_prop_model, paint_felt, paint_wood, CARD_TABLE_BOX, CARD_TABLE_TEX, FELT_RECORD, FELT_RGB,
    GOLD_FELT_RECORD, GOLD_FELT_RGB, WOOD_RECORD,
};
use dfo_scene::cards::tables::{card_table_seats, seat_floor_ok, Aabb, Seat, Table};

use super::doors::Room;
use crate::places::Loaded;
use crate::world::TextureData;

/// The card table's texture archive ("cardtable" in the JS), past the TEXTURE files and the client's own made ones.
const CARD_TABLE_ARCHIVE: u16 = 9105;
/// DFU's BuildingTypes.Tavern.
pub const TAVERN: f64 = 15.0;
/// cardTables.js SEAT_FLOOR_PROBE: how far under a seat's eye its floor is looked for.
const SEAT_FLOOR_PROBE: f64 = 2.0;

/// One of the room's card tables: its box (the press's), whether it plays for gold, and its seats.
#[derive(Clone, Debug)]
pub struct RoomTable {
    pub press: Door,
    pub gold: bool,
    pub seats: Vec<Seat>,
    /// The building's key and its town's map id (worldModes.js cardTableKey, regularSeeds); zero where unknown.
    pub keyed: (i64, u32),
    /// The table's frame (cardTables.js tableFrame): where the cloth's places are laid.
    pub frame: dfo_scene::cards::tables::Frame,
}

struct Probe<'a>(&'a Collider);

impl RoomProbe for Probe<'_> {
    fn floor(&self, x: f64, y: f64, z: f64) -> Option<f64> {
        let d = self.0.raycast([x, y, z], [0.0, -1.0, 0.0], 3.0, false);
        d.is_finite().then_some(y - d)
    }
    fn open(&self, x: f64, y: f64, z: f64, r: f64) -> bool {
        !self.0.sphere_overlaps([x, y, z], r)
    }
}

fn world_aabb(m: &[f64; 16], b: &Aabb) -> Aabb {
    let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for x in [b.min[0], b.max[0]] {
        for y in [b.min[1], b.max[1]] {
            for z in [b.min[2], b.max[2]] {
                let p = [0, 1, 2].map(|r| m[r] * x + m[4 + r] * y + m[8 + r] * z + m[12 + r]);
                for i in 0..3 {
                    (min[i], max[i]) = (min[i].min(p[i]), max[i].max(p[i]));
                }
            }
        }
    }
    Aabb { min, max }
}

/// placeCardTable: a tavern room's tables, added to `loaded`'s scene and textures; none where the room has no enter
/// marker or no floor out of the way.
pub fn stand_tables(room: &Room, loaded: &mut Loaded) -> Vec<RoomTable> {
    let Some(enter) = room.enter else { return Vec::new() };
    let mut collider = crate::hosts::dungeon::collider_of(&loaded.scene);
    let round = |at: [f64; 3], r: f64| Avoid::Round { at, r };
    let mut avoid: Vec<Avoid> =
        room.doors.iter().map(|d| round(dfo_actors::player::doors::door_world_position(d), 1.5)).collect();
    avoid.extend(
        room.action_doors.iter().map(|d| round([d.door.matrix[12], d.door.matrix[13], d.door.matrix[14]], 1.5)),
    );
    avoid.extend(room.people.iter().map(|p| round(p.pos, 0.6)));
    avoid.extend(room.flats.iter().chain(&room.marker_points).map(|p| round(*p, 0.5)));
    let bx = [CARD_TABLE_BOX.min, CARD_TABLE_BOX.max];
    let mut out: Vec<RoomTable> = Vec::new();
    while out.len() < TAVERN_CARD_TABLES {
        let gold = holdem_gold_table(out.len() as i64);
        let Some(spot) = placed_table_spot(bx, enter, &Probe(&collider), &avoid) else { break };
        let felt = if gold { GOLD_FELT_RECORD } else { FELT_RECORD };
        let key = |r: u32| TexKey::new(CARD_TABLE_ARCHIVE, r as u16, 0);
        let n = CARD_TABLE_TEX as u32;
        if out.is_empty() {
            loaded.textures.push(TextureData::plain(key(WOOD_RECORD), n, n, paint_wood()));
        }
        loaded.textures.push(TextureData::plain(
            key(felt),
            n,
            n,
            paint_felt(if gold { GOLD_FELT_RGB } else { FELT_RGB }),
        ));
        let m = card_table_prop_model(felt);
        let matrix = dfo_scene::mat::trs([spot.x, spot.y, spot.z], 0.0, spot.yaw_deg, 0.0, [1.0; 3]).map(f64::from);
        let draws = m
            .draws
            .iter()
            .map(|d| MeshDraw { first_index: d.start_index, index_count: d.index_count, texture: key(d.record) })
            .collect();
        let positions: Vec<f64> = m.positions.iter().map(|v| f64::from(*v)).collect();
        let indices: Vec<usize> = m.indices.iter().map(|i| *i as usize).collect();
        collider.add_mesh("interior", &positions, &indices, &matrix, None);
        loaded.scene.meshes.push(MeshData {
            positions: m.positions,
            normals: m.normals,
            uvs: m.uvs,
            indices: m.indices,
            draws,
            model: matrix.map(|v| v as f32),
        });
        let table = Table {
            aabb: world_aabb(&matrix, &CARD_TABLE_BOX),
            model_box: Some(CARD_TABLE_BOX),
            matrix: Some(matrix.map(|v| v as f32)),
        };
        let (min, max) = (CARD_TABLE_BOX.min, CARD_TABLE_BOX.max);
        let centre = [0, 1, 2].map(|i| (min[i] + max[i]) / 2.0);
        let size = [0, 1, 2].map(|i| max[i] - min[i]);
        let press = Door { matrix, centre, normal: [0.0, 0.0, 1.0], size };
        // cardSeatsOf's probe: nothing between the table's middle and the seat's eye, and a floor under it
        let seats = card_table_seats(&table, |from, to| {
            let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if len <= 0.0 || collider.raycast(from, d.map(|v| v / len), len, false) < len {
                return false;
            }
            seat_floor_ok(collider.raycast(to, [0.0, -1.0, 0.0], SEAT_FLOOR_PROBE, false))
        });
        avoid.push(Avoid::Boxed { at: [spot.cx, spot.y, spot.cz], rx: spot.hx, rz: spot.hz });
        let frame = dfo_scene::cards::tables::table_frame(&table);
        out.push(RoomTable { press, gold, seats, keyed: (0, 0), frame });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tavern_floor_stands_both_tables_with_seats() {
        let mut loaded = crate::world::demo();
        // a 20 m square floor at y 0, its texture the wood's (any key draws)
        let (h, key) = (10.0f32, TexKey::new(CARD_TABLE_ARCHIVE, 0, 0));
        loaded.scene = dfo_render::SceneData {
            meshes: vec![MeshData {
                positions: vec![-h, 0.0, -h, h, 0.0, -h, h, 0.0, h, -h, 0.0, h],
                normals: [0.0, 1.0, 0.0].repeat(4),
                uvs: vec![0.0; 8],
                indices: vec![0, 2, 1, 0, 3, 2],
                draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: key }],
                model: dfo_render::IDENTITY,
            }],
            billboards: Vec::new(),
        };
        let (meshes, textures) = (loaded.scene.meshes.len(), loaded.textures.len());
        let room = Room {
            doors: Vec::new(),
            markers: Vec::new(),
            treasure: Vec::new(),
            people: Vec::new(),
            action_doors: Vec::new(),
            shelves: Vec::new(),
            enter: Some([0.0, 0.1, 0.0]),
            marker_points: Vec::new(),
            flats: Vec::new(),
        };
        let t = stand_tables(&room, &mut loaded);
        assert_eq!(t.len(), TAVERN_CARD_TABLES);
        assert!(!t[0].gold && t[1].gold);
        assert!(t.iter().all(|t| t.seats.len() >= 2), "{:?}", t.iter().map(|t| t.seats.len()).collect::<Vec<_>>());
        assert_eq!(loaded.scene.meshes.len(), meshes + 2);
        assert_eq!(loaded.textures.len(), textures + 3, "the wood once, a felt each");
        assert!(stand_tables(&Room { enter: None, ..room }, &mut loaded).is_empty(), "no enter marker, no table");
    }
}
