//! Static doors as display data: `src/world/staticDoors.js` `getStaticDoors` (DFU's DaggerfallStaticDoors), each
//! door face of a placed model with the block and record it belongs to, so a client knows where a door is and where
//! it leads (a building door: that block's record's interior; a dungeon exit: outside). Using one is the server's.

use crate::mat::Mat4;
use crate::mesh::{DoorType, ModelDoor};

/// One door face in its model's frame, and the frame (`matrix`) it stands in.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticDoor {
    pub matrix: Mat4,
    pub door_type: DoorType,
    /// The BLOCKS.BSA index of the block it stands in.
    pub block_index: usize,
    /// The RMB subrecord whose interior a building door opens (0 in a dungeon).
    pub record_index: usize,
    pub door_index: u32,
    /// Model-local centre: halfway between the face's first and third points.
    pub centre: [f64; 3],
    pub normal: [f64; 3],
    pub size: [f64; 3],
}

/// getStaticDoors: every door of a model placed at `matrix`.
pub fn static_doors(doors: &[ModelDoor], block_index: usize, record_index: usize, matrix: &Mat4) -> Vec<StaticDoor> {
    doors
        .iter()
        .map(|d| {
            let (v0, v2) = (d.vert0, d.vert2);
            let [w, h, dz] = [0, 1, 2].map(|i| (v2[i] - v0[i]).abs());
            let thickness = w.max(dz);
            StaticDoor {
                matrix: *matrix,
                door_type: d.door_type,
                block_index,
                record_index,
                door_index: d.index,
                centre: [0, 1, 2].map(|i| (v0[i] + v2[i]) / 2.0),
                normal: d.normal,
                size: [thickness, h.max(thickness), h.min(thickness)],
            }
        })
        .collect()
}

/// src/world/mat4.js `transformPoint`: `m * (p, 1)`, in f64.
pub fn transform_point(m: &Mat4, p: [f64; 3]) -> [f64; 3] {
    let m = m.map(|v| v as f64);
    [0, 1, 2].map(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r])
}
