//! A building's interior laid out as the JS lays it out: `src/world/interior/interiorLayout.js` `layoutInterior` (DFU's
//! DaggerfallInterior: the RMB subrecord's interior models, flats, editor markers, action doors and spawn points; the
//! static doors, and the exit the port makes from the enter marker where no model has a door) and
//! `src/world/interior/interiorLights.js` `collectInteriorLights` (a light on each archive-210 flat).
//!
//! Display data only: the doors say where they stand and which interior or outside they lead to; opening one is the
//! server's. Left out: a mod's model aliases (`aliasTurnOf`, no classic model has one) and a port block's hung flats.

use dfo_assets::blocks::{RmbBlock, ROTATION_DIVISOR};

use crate::doors::{static_doors, StaticDoor};
use crate::mat::trs;
use crate::mesh::{DoorType, ModelDoor};
use crate::rdb::{Flat, Light, Placed};
use crate::GLOBAL_SCALE;

const PROP_MODEL_TYPE: u8 = 3;
const FLOOR_MODEL_TYPE: u8 = 5;
const DOOR_MODEL_BASE_ID: u32 = 9000;
const DOOR_MODEL_COUNT: u32 = 5;
const EDITOR_FLATS_ARCHIVE: u16 = 199;
/// The editor markers' records an interior reads (INTERIOR_MARKER).
pub const MARKER_REST: u16 = 4;
pub const MARKER_ENTER: u16 = 8;
const LIGHTS_ARCHIVE: u16 = 210;

/// What the layout needs of a model: its lowest vertex's y (lowestY over dfMeshToModel's positions) and its doors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InteriorModel {
    pub lowest_y: f32,
    pub doors: Vec<ModelDoor>,
}

/// A placed interior model and its ObjectType (3 props, 5 floors).
#[derive(Clone, Debug, PartialEq)]
pub struct InteriorPlaced {
    pub placed: Placed,
    pub object_type: u8,
}

/// An action door: its model (9000 + index % 5), its closed matrix and its open turn (native units).
#[derive(Clone, Debug, PartialEq)]
pub struct InteriorDoor {
    pub placed: Placed,
    pub open_rotation: i16,
}

/// An editor marker: its record (4 rest, 8 enter, 19 treasure, 21/22 ladder) and point.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub record: u16,
    pub pos: [f64; 3],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InteriorLayout {
    pub placements: Vec<InteriorPlaced>,
    pub action_doors: Vec<InteriorDoor>,
    /// Drawn flats; each stands on its point (the batch's base is the point itself).
    pub flats: Vec<Flat>,
    pub markers: Vec<Marker>,
    /// The doors out: every model door face, or one the port makes at the enter (else rest) marker.
    pub doors: Vec<StaticDoor>,
    pub spawn_points: Vec<[f64; 3]>,
}

/// src/player/enterExit.js ENTER_DOOR_OFFSET (capsule radius + 0.4) and MARKER_UP_OFFSET (capsule height * 0.6), metres.
const ENTER_DOOR_OFFSET: f64 = 0.75;
const MARKER_UP_OFFSET: f64 = 1.08;

impl InteriorLayout {
    /// The first enter marker, else the first rest marker (DaggerfallInterior.cs:242-246).
    pub fn enter_marker(&self) -> Option<[f64; 3]> {
        let find = |r| self.markers.iter().find(|m| m.record == r).map(|m| m.pos);
        find(MARKER_ENTER).or_else(|| find(MARKER_REST))
    }

    /// src/player/enterExit.js `interiorLanding` (its form without a floor probe), from the door entered at `from`: the enter or
    /// rest marker nearest it, then the room's door nearest that, stepped 0.75 m out along its normal; with no door,
    /// the marker raised 1.08 m. Answers the point and the way it faces (the door's normal), or `None`.
    pub fn landing(&self, from: [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
        let d2 = |a: &[f64; 3], b: &[f64; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>();
        let marker =
            self.markers.iter().filter(|m| m.record == MARKER_ENTER || m.record == MARKER_REST).map(|m| m.pos).fold(
                None,
                |best: Option<[f64; 3]>, p| match best {
                    Some(b) if d2(&b, &from) <= d2(&p, &from) => Some(b),
                    _ => Some(p),
                },
            );
        let check = marker.unwrap_or(from);
        let door = self.doors.iter().map(|d| (door_point(d), door_normal(d))).fold(
            None,
            |best: Option<([f64; 3], [f64; 3])>, d| match best {
                Some(b) if d2(&b.0, &check) <= d2(&d.0, &check) => Some(b),
                _ => Some(d),
            },
        );
        match (door, marker) {
            (Some((p, n)), _) => Some(([0, 1, 2].map(|i| p[i] + n[i] * ENTER_DOOR_OFFSET), n)),
            (None, Some(m)) => Some(([m[0], m[1] + MARKER_UP_OFFSET, m[2]], [0.0, 0.0, 1.0])),
            _ => None,
        }
    }
}

/// doorWorldNormal: a door's normal turned by its frame, unit length.
pub fn door_normal(d: &StaticDoor) -> [f64; 3] {
    let m = d.matrix.map(|v| v as f64);
    let n = d.normal;
    let v = [0, 1, 2].map(|r| m[r] * n[0] + m[4 + r] * n[1] + m[8 + r] * n[2]);
    let l = match crate::mesh::js_hypot(&v) {
        0.0 => 1.0,
        l => l,
    };
    v.map(|c| c / l)
}

/// isBadInteriorModel: DFU's list of model 31000 records that overlap their room, by block and record.
fn is_bad_interior_model(block_index: usize, record_index: usize, id: i32, pos: [i32; 3]) -> bool {
    const BAD: [(usize, &[usize]); 27] = [
        (51, &[1]),
        (84, &[8, 9, 10, 11]),
        (88, &[2, 3, 4]),
        (96, &[2, 5, 6]),
        (106, &[1]),
        (154, &[0, 1, 2]),
        (155, &[0, 1, 2, 3]),
        (156, &[0, 1]),
        (158, &[6, 7]),
        (159, &[0]),
        (169, &[5, 8]),
        (388, &[2, 3, 4, 5]),
        (502, &[2]),
        (513, &[1, 2, 12]),
        (514, &[0, 5, 6]),
        (516, &[0]),
        (534, &[10]),
        (537, &[5]),
        (538, &[12]),
        (574, &[10, 12]),
        (575, &[12, 13]),
        (597, &[7, 8]),
        (601, &[6, 7]),
        (680, &[7, 8]),
        (697, &[0, 1, 2, 3]),
        (1195, &[1]),
        (1278, &[1, 2, 3, 4]),
    ];
    id == 31000
        && pos == [192, -192, 64]
        && BAD.iter().any(|(b, records)| *b == block_index && records.contains(&record_index))
}

/// Does the subrecord have an interior to enter (hasInteriorModels)?
pub fn has_interior(rmb: &RmbBlock, record_index: usize) -> bool {
    rmb.sub_records.get(record_index).is_some_and(|s| s.interior.header.num3d_object_records != 0)
}

/// layoutInterior. `model_of` answers a model, `None` where ARCH3D has none (the placement is skipped, as in the JS).
pub fn layout_interior(
    rmb: &RmbBlock,
    block_index: usize,
    record_index: usize,
    mut model_of: impl FnMut(u32) -> Option<InteriorModel>,
) -> Result<InteriorLayout, String> {
    if !has_interior(rmb, record_index) {
        return Err(format!("No interior 3D models found for record index {record_index}"));
    }
    let data = &rmb.sub_records[record_index].interior;
    let mut out = InteriorLayout::default();
    for obj in &data.block3d_object_records {
        if is_bad_interior_model(block_index, record_index, obj.model_id_num, [obj.x_pos, obj.y_pos, obj.z_pos]) {
            continue;
        }
        let id = obj.model_id_num as u32;
        let Some(model) = model_of(id) else { continue };
        let lift = -(model.lowest_y as f64);
        let y = match obj.object_type {
            PROP_MODEL_TYPE => obj.y_pos as f64 * GLOBAL_SCALE + lift,
            FLOOR_MODEL_TYPE => -(obj.y_pos as f64) * GLOBAL_SCALE + lift,
            _ => -(obj.y_pos as f64) * GLOBAL_SCALE,
        };
        let matrix = trs(
            [obj.x_pos as f64 * GLOBAL_SCALE, y, obj.z_pos as f64 * GLOBAL_SCALE],
            -(obj.x_rotation as f64) / ROTATION_DIVISOR,
            -(obj.y_rotation as f64) / ROTATION_DIVISOR,
            -(obj.z_rotation as f64) / ROTATION_DIVISOR,
            [1.0; 3],
        );
        out.doors.extend(static_doors(&model.doors, block_index, record_index, &matrix));
        out.placements.push(InteriorPlaced { placed: Placed { model_id: id, matrix }, object_type: obj.object_type });
    }
    for f in &data.block_flat_object_records {
        let pos = [f.x_pos as f64 * GLOBAL_SCALE, -(f.y_pos as f64) * GLOBAL_SCALE, f.z_pos as f64 * GLOBAL_SCALE];
        if f.texture_archive == EDITOR_FLATS_ARCHIVE {
            out.markers.push(Marker { record: f.texture_record, pos });
        } else {
            out.flats.push(Flat { archive: f.texture_archive, record: f.texture_record, pos });
        }
    }
    for d in &data.block_door_records {
        let matrix = trs(
            [d.x_pos as f64 * GLOBAL_SCALE, -(d.y_pos as f64) * GLOBAL_SCALE, d.z_pos as f64 * GLOBAL_SCALE],
            0.0,
            -(d.y_rotation as f64) / ROTATION_DIVISOR,
            0.0,
            [1.0; 3],
        );
        out.action_doors.push(InteriorDoor {
            placed: Placed { model_id: DOOR_MODEL_BASE_ID + d.door_model_index as u32 % DOOR_MODEL_COUNT, matrix },
            open_rotation: d.open_rotation,
        });
    }
    out.spawn_points = data
        .block_section3_records
        .iter()
        .map(|s| [s.x_pos as f64 * GLOBAL_SCALE, -(s.y_pos as f64) * GLOBAL_SCALE, s.z_pos as f64 * GLOBAL_SCALE])
        .collect();
    if out.doors.is_empty() {
        // exitDoorAt: a building door the port stands at the enter marker, 1.2 x 2.4 x 1.2 m, facing +z.
        if let Some(centre) = out.enter_marker() {
            out.doors.push(StaticDoor {
                matrix: trs([0.0; 3], 0.0, 0.0, 0.0, [1.0; 3]),
                door_type: DoorType::Building,
                block_index,
                record_index,
                door_index: 0,
                centre,
                normal: [0.0, 0.0, 1.0],
                size: [1.2, 2.4, 1.2],
            });
        }
    }
    Ok(out)
}

/// A light flat's height over its centre (src/world/interior/interiorLights.js RECORD_OFFSETS).
fn light_offset(record: u16, h: f64) -> f64 {
    match record {
        14 | 15 => h / 2.0,
        21 => h / 2.4,
        0 => -0.1,
        2 | 3 => 0.1,
        5 => 0.15,
        6 | 20 => 0.6,
        9 => 0.4,
        11 => -0.4,
        13 => -0.35,
        17 => 0.2,
        22 => -0.5,
        24 => -1.85,
        25 => -1.0,
        27 => -0.02,
        _ => 0.0,
    }
}

/// interiorLightProperties: a light record's range, intensity and colour (DFU's prefab light, 15 m, 1, white, for the
/// rest).
pub fn interior_light_properties(record: u16) -> (f64, f64, [f64; 3]) {
    let white = [1.0; 3];
    match record {
        0 => (20.0, 1.1, [0.95, 0.91, 0.63]),
        2 => (15.0 / 3.0, 0.6, [1.0, 0.99, 0.82]),
        3 | 4 => (15.0 / 3.0, 1.0, white),
        5 => (7.5, 0.33, [1.0, 0.89, 0.61]),
        6 => (15.0, 0.75, [1.0, 0.93, 0.62]),
        8 => (15.0, 1.0, [0.68, 1.0, 0.94]),
        9 => (15.0, 0.65, [1.0, 0.92, 0.6]),
        11 => (5.0, 0.5, white),
        13 => (15.0 * 1.2, 1.1, [0.93, 0.84, 0.49]),
        17 => (15.0, 0.8, [1.0, 0.97, 0.87]),
        20 => (12.0, 0.75, [1.0, 0.92, 0.72]),
        21 => (15.0 / 3.0, 0.5, [1.0, 0.95, 0.67]),
        22 => (15.0, 1.5, [1.0, 0.95, 0.78]),
        24..=27 => (15.0, 1.4, [1.0, 0.98, 0.64]),
        _ => (15.0, 1.0, white),
    }
}

/// collectInteriorLights: a point light on each light flat, at its sprite's middle plus the record's offset.
/// `size_of` answers a TEXTURE.210 record's drawn size (scaledBillboardSize, metres).
pub fn interior_lights(flats: &[Flat], mut size_of: impl FnMut(u16) -> Option<[f64; 2]>) -> Vec<Light> {
    flats
        .iter()
        .filter(|f| f.archive == LIGHTS_ARCHIVE)
        .filter_map(|f| {
            let [_, h] = size_of(f.record)?;
            let (range, intensity, color) = interior_light_properties(f.record);
            Some(Light {
                pos: [f.pos[0], f.pos[1] + h / 2.0 + light_offset(f.record, h), f.pos[2]],
                range,
                color: color.map(|c| (c * intensity) as f32),
            })
        })
        .collect()
}

/// The interior's ambient with lamps and without (src/world/interior/interiorLights.js INTERIOR_AMBIENT, roomAmbient's day arm).
pub const INTERIOR_AMBIENT: f32 = 0.18;
pub const INTERIOR_AMBIENT_ONLY: f32 = 0.8;

/// Lowest y of a model's positions (lowestY).
pub fn lowest_y(positions: &[f32]) -> f32 {
    positions.iter().skip(1).step_by(3).fold(f32::INFINITY, |m, &y| m.min(y))
}

/// A door's centre in its block's (or room's) frame.
pub fn door_point(d: &StaticDoor) -> [f64; 3] {
    crate::doors::transform_point(&d.matrix, d.centre)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_steps_out_of_the_nearest_door() {
        let door = |x: f64| StaticDoor {
            matrix: trs([x, 0.0, 0.0], 0.0, 90.0, 0.0, [1.0; 3]),
            door_type: DoorType::Building,
            block_index: 0,
            record_index: 0,
            door_index: 0,
            centre: [0.0, 1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            size: [1.0; 3],
        };
        let mut l = InteriorLayout {
            markers: vec![Marker { record: MARKER_ENTER, pos: [9.0, 0.0, 0.0] }],
            doors: vec![door(0.0), door(10.0)],
            ..InteriorLayout::default()
        };
        let (p, n) = l.landing([0.0; 3]).unwrap();
        // The marker picks the door at x 10; its +z normal turned 90 degrees faces +x.
        assert!((n[0] - 1.0).abs() < 1e-6 && (p[0] - 10.75).abs() < 1e-6 && (p[1] - 1.0).abs() < 1e-6);
        l.doors.clear();
        assert_eq!(l.landing([0.0; 3]).unwrap().0, [9.0, 1.08, 0.0]);
    }
}
