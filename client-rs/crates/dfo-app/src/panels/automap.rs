//! The dungeon's automap sheet (dfo-ui-world's `AutomapSheet`, src/ui/automap/automapSheet.js) fed from the loaded level: one
//! dfo-society `FloorRow` per placed mesh (its own positions, indices and model matrix, as the JS hands the reveal
//! index's meshes), and a `SheetWorld` the app refreshes each frame with the player's feet and heading.

use dfo_society::automap_floors::FloorRow;
use dfo_ui_world::automapsheet::{SheetRow, SheetWorld};

/// The sheet's rows and its world, as the app hands them to the held dungeon map.
#[derive(Debug, Clone, Default)]
pub struct AutomapFeed {
    pub rows: Vec<SheetRow>,
    pub world: SheetWorld,
}

/// One row a mesh: its key (the mesh's place in the level), its geometry and its world box.
// shortcut: the offline viewer keeps no reveal record, so every row stands revealed; the world's record replaces it
// when the net thread sends one.
pub fn feed_of(scene: &dfo_render::scene::SceneData) -> AutomapFeed {
    let mut world = SheetWorld::default();
    let rows: Vec<SheetRow> = scene
        .meshes
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.indices.is_empty())
        .map(|(i, m)| {
            let key = format!("m{i}");
            world.record.revealed.insert(key.clone());
            let matrix = m.model.map(f64::from);
            SheetRow {
                key,
                geom: FloorRow {
                    positions: Some(m.positions.iter().map(|&v| v as f64).collect()),
                    indices: Some(m.indices.clone()),
                    normals: None,
                    matrix: Some(matrix),
                },
                aabb: world_box(&m.positions, &matrix),
            }
        })
        .collect();
    AutomapFeed { rows, world }
}

/// The world box of `positions` placed by column-major `m`.
fn world_box(positions: &[f32], m: &[f64; 16]) -> Option<([f64; 3], [f64; 3])> {
    let mut b: Option<([f64; 3], [f64; 3])> = None;
    for p in positions.chunks_exact(3) {
        let w: [f64; 3] =
            std::array::from_fn(|r| m[r] * p[0] as f64 + m[4 + r] * p[1] as f64 + m[8 + r] * p[2] as f64 + m[12 + r]);
        let (lo, hi) = b.get_or_insert((w, w));
        for r in 0..3 {
            lo[r] = lo[r].min(w[r]);
            hi[r] = hi[r].max(w[r]);
        }
    }
    b
}

/// `EYE_HEIGHT` (src/player/motor.js): the eye stands this far over the feet.
const EYE_HEIGHT: f64 = 1.7;

/// The player's feet (the eye less its height) and heading, for this frame's sheet.
pub fn player_of(pose: &dfo_intent::Pose) -> ([f64; 3], f64) {
    let [x, y, z] = pose.eye.map(f64::from);
    ([x, y - EYE_HEIGHT, z], pose.yaw as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mesh_is_a_revealed_row_with_its_world_box() {
        let mut model = dfo_render::scene::IDENTITY;
        model[12] = 10.0;
        let mesh = dfo_render::scene::MeshData {
            positions: vec![0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 3.0],
            normals: vec![],
            uvs: vec![],
            indices: vec![0, 1, 2],
            draws: vec![],
            model,
        };
        let f = feed_of(&dfo_render::scene::SceneData { meshes: vec![mesh], billboards: vec![] });
        assert_eq!(f.rows.len(), 1);
        assert!(f.world.record.revealed.contains("m0"));
        assert_eq!(f.rows[0].aabb, Some(([10.0, 0.0, 0.0], [12.0, 0.0, 3.0])));
    }
}
