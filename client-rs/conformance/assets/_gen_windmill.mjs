// Writes crates/dfo-scene/src/windmill.rs from src/world/windmillMesh.js (itself baked from the vendored windmills):
// `node conformance/assets/_gen_windmill.mjs > crates/dfo-scene/src/windmill.rs`, then `cargo fmt -p dfo-scene`.
// Not a conformance part (the leading _ keeps run-all from running it); conformance/assets/windmill.mjs checks the result.
import * as W from '../../../src/world/windmillMesh.js';

const f = (v) => (Number.isInteger(v) ? `${v}.0` : `${v}`);
const arr = (a, num = f) => `&[${Array.from(a, num).join(', ')}]`;
const v3 = (a) => `[${a.map(f).join(', ')}]`;
const mesh = (name, m) => `/// ${name}: ${m.positions.length / 3} vertices, ${m.indices.length / 3} triangles.
pub static ${name}: VendorMesh = VendorMesh {
    positions: ${arr(m.positions)},
    normals: ${arr(m.normals)},
    uvs: ${arr(m.uvs)},
    indices: ${arr(m.indices, String)},
    sub_meshes: &[${m.subMeshes.map((s) => `[${s.textureArchive}, ${s.textureRecord}, ${s.startIndex}, ${s.primitiveCount}]`).join(', ')}],
    flat_axis: ${m.flatAxis ? `Some('${m.flatAxis}')` : 'None'},
    bounds: (${v3(m.bounds.min)}, ${v3(m.bounds.max)}),
};
`;
const skins = [...W.CLIMATE_SKINS].map(([base, s]) => `    ClimateSkin { base: ${base}, name: "${s.name}", walls: [${s.walls}], roof: [${s.roof}], winter_walls: [${s.winterWalls}], winter_roof: [${s.winterRoof}] },`).join('\n');
const places = W.PLACEMENTS.map((p) => `    MillPlacement { block: "${p.block}", sub_x: ${p.subX}, sub_z: ${p.subZ}, sub_rot: ${p.subRot}, x: ${p.x}, y: ${p.y}, z: ${p.z}, rot_y: ${p.rotY}, building: MillBuilding { model_id: ${p.building.modelIdNum}, x: ${p.building.x}, y: ${p.building.y}, z: ${p.building.z}, rot_y: ${p.building.rotY} } },`).join('\n');
const kids = W.MACHINERY_CHILDREN.map((c) => `    MachineryChild { name: "${c.name}", mesh: &${c.mesh}, position: ${v3(c.position)}, rotation: [${c.rotation.map(f).join(', ')}], axis: '${c.axis}', deg_per_sec: ${f(c.degPerSec)}, loops_sound: ${c.loopsSound}, collider: ${c.collider} },`).join('\n');

console.log(`//! Kamer's "Windmills of Daggerfall" (vendored with the author's permission, vendor/windmills-kamer/): the rotor, the
//! mill's body, its machinery and the machinery's two moving parts, each as meshReader.js's shape with the
//! (archive, record) of the player's own pictures; the body's climate skins; the seven farm blocks that each gain a mill;
//! and the machinery's moving parts with their turns. Generated from src/world/windmillMesh.js by
//! conformance/assets/_gen_windmill.mjs: do not hand-edit.
//!
//! Coordinates are as exported, already the port's world units. The rotor's hub is the origin and it turns about the
//! axis it is flat in.

// the bake's numbers as the JS's Float32Arrays hold them (each f32 written out as its exact f64)
#![allow(clippy::excessive_precision, clippy::approx_constant)]

use crate::mesh::{ModelMesh, SubMeshDraw};

/// A vendored mesh: its arrays, its sub-meshes as [archive, record, start index, triangle count], the axis it is flat in
/// (the rotor's turning axis) and its bounds (min, max).
pub struct VendorMesh {
    pub positions: &'static [f32],
    pub normals: &'static [f32],
    pub uvs: &'static [f32],
    pub indices: &'static [u32],
    pub sub_meshes: &'static [[u32; 4]],
    pub flat_axis: Option<char>,
    pub bounds: ([f32; 3], [f32; 3]),
}

impl VendorMesh {
    /// The renderer's mesh.
    pub fn model_mesh(&self) -> ModelMesh {
        ModelMesh {
            positions: self.positions.to_vec(),
            normals: self.normals.to_vec(),
            uvs: self.uvs.to_vec(),
            indices: self.indices.to_vec(),
            draws: self
                .sub_meshes
                .iter()
                .map(|&[archive, record, start_index, n]| SubMeshDraw { archive, record, start_index, index_count: n * 3 })
                .collect(),
        }
    }
}

${mesh('ROTOR', W.ROTOR)}
${mesh('BODY', W.BODY)}
${mesh('MACHINERY', W.MACHINERY)}
${mesh('PLANK_GEAR', W.PLANK_GEAR)}
${mesh('ROLLER', W.ROLLER)}
/// The body's texture groups the climate skins: its walls and its roof.
pub const SKIN_WALLS: usize = ${W.SKIN_SLOTS.walls};
pub const SKIN_ROOF: usize = ${W.SKIN_SLOTS.roof};

/// The mill's skin for a climate base: its walls and roof as [archive, record], and in winter (the desert never winters).
pub struct ClimateSkin {
    pub base: u32,
    pub name: &'static str,
    pub walls: [u32; 2],
    pub roof: [u32; 2],
    pub winter_walls: [u32; 2],
    pub winter_roof: [u32; 2],
}
pub const CLIMATE_SKINS: &[ClimateSkin] = &[
${skins}
];

/// The classic model that carries a mill's door, beside the mill (raw record fields, Daggerfall's units).
pub struct MillBuilding {
    pub model_id: u32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub rot_y: i32,
}

/// A farm block's mill: its record fields in Daggerfall's units and the building it stands beside.
pub struct MillPlacement {
    pub block: &'static str,
    pub sub_x: i32,
    pub sub_z: i32,
    pub sub_rot: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub rot_y: i32,
    pub building: MillBuilding,
}
pub const PLACEMENTS: &[MillPlacement] = &[
${places}
];

/// The machinery's model id.
pub const MACHINERY_MODEL_ID: u32 = ${W.MACHINERY_MODEL_ID};

/// A moving part of the machinery: its mesh under Unity's position and quaternion (x, y, z, w) in the machinery's root
/// space, turned about its own axis at its rate; whether it loops the mill's sound and whether it is a collider.
pub struct MachineryChild {
    pub name: &'static str,
    pub mesh: &'static VendorMesh,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub axis: char,
    pub deg_per_sec: f32,
    pub loops_sound: bool,
    pub collider: bool,
}
pub static MACHINERY_CHILDREN: &[MachineryChild] = &[
${kids}
];`);
