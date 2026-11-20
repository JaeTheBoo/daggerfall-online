//! The windmill's room (`src/world/windmillInterior.js`, baked by `scripts/bakeWindmillInterior.mjs` from
//! `vendor/windmills-kamer/interior.json`): the subrecord the Windmills of Daggerfall mod adds to each of the seven farm
//! blocks, in BLOCKS.BSA's parsed shape, and the subrecord `attachWindmillRecord` appends (an empty exterior, this
//! interior). Read from the vendored source here, as the bake reads it; fields the bake leaves out are 0.

use dfo_assets::blocks::{
    RmbBlock3dObjectRecord, RmbBlockData, RmbBlockDoorRecord, RmbBlockFlatObjectRecord, RmbBlockHeader,
    RmbBlockSection3Record, RmbSubRecord,
};
use serde_json::Value;

const SOURCE: &str = include_str!("../../../../vendor/windmills-kamer/interior.json");

fn int(o: &Value, k: &str) -> i64 {
    o[k].as_i64().unwrap_or(0)
}
fn list<'a>(src: &'a Value, k: &str) -> impl Iterator<Item = &'a Value> {
    src[k].as_array().into_iter().flatten()
}
/// A flat or a person: the bitfield packs the archive over the record's low seven bits.
fn flat(o: &Value) -> RmbBlockFlatObjectRecord {
    let (archive, record) = (int(o, "TextureArchive"), int(o, "TextureRecord"));
    RmbBlockFlatObjectRecord {
        position: 0,
        x_pos: int(o, "XPos") as i32,
        y_pos: int(o, "YPos") as i32,
        z_pos: int(o, "ZPos") as i32,
        texture_bitfield: ((archive << 7) | (record & 0x7f)) as u16,
        texture_archive: archive as u16,
        texture_record: record as u16,
        faction_id: int(o, "FactionID") as i16,
        flags: int(o, "Flags") as u8,
    }
}

fn header(models: usize, flats: usize, s3: usize, people: usize, doors: usize) -> RmbBlockHeader {
    RmbBlockHeader {
        position: 0,
        num3d_object_records: models as u8,
        num_flat_object_records: flats as u8,
        num_section3_records: s3 as u8,
        num_people_records: people as u8,
        num_door_records: doors as u8,
        unknown1: 0,
        unknown2: 0,
        unknown3: 0,
        unknown4: 0,
        unknown5: 0,
        unknown6: 0,
    }
}

/// WINDMILL_INTERIOR: the mill's room. Its header counts are the arrays' lengths, not the source header's.
pub fn windmill_interior() -> RmbBlockData {
    let json: Value = serde_json::from_str(SOURCE).expect("the vendored windmill interior is JSON");
    let src = &json["interior"];
    let models: Vec<_> = list(src, "Block3dObjectRecords")
        .map(|o| {
            let id = int(o, "ModelIdNum");
            RmbBlock3dObjectRecord {
                object_id1: (id / 100) as i16,
                object_id2: (id % 100) as u8,
                model_id: id.to_string(),
                model_id_num: id as i32,
                object_type: int(o, "ObjectType") as u8,
                unknown1: 0,
                unknown2: 0,
                unknown3: 0,
                x_pos1: 0,
                y_pos1: 0,
                z_pos1: 0,
                x_pos: int(o, "XPos") as i32,
                y_pos: int(o, "YPos") as i32,
                z_pos: int(o, "ZPos") as i32,
                null_value2: 0,
                x_rotation: int(o, "XRotation") as i32,
                y_rotation: int(o, "YRotation") as i16,
                z_rotation: int(o, "ZRotation") as i32,
                unknown4: 0,
                unknown5: 0,
            }
        })
        .collect();
    let flats: Vec<_> = list(src, "BlockFlatObjectRecords").map(flat).collect();
    let s3: Vec<_> = list(src, "BlockSection3Records")
        .map(|o| RmbBlockSection3Record {
            x_pos: int(o, "XPos") as i32,
            y_pos: int(o, "YPos") as i32,
            z_pos: int(o, "ZPos") as i32,
            unknown1: int(o, "Unknown1") as u8,
            unknown2: int(o, "Unknown2") as u8,
            unknown3: int(o, "Unknown3") as i16,
        })
        .collect();
    let people: Vec<_> = list(src, "BlockPeopleRecords").map(flat).collect();
    let doors: Vec<_> = list(src, "BlockDoorRecords")
        .map(|o| RmbBlockDoorRecord {
            position: 0,
            x_pos: int(o, "XPos") as i32,
            y_pos: int(o, "YPos") as i32,
            z_pos: int(o, "ZPos") as i32,
            y_rotation: int(o, "YRotation") as i16,
            open_rotation: int(o, "OpenRotation") as i16,
            door_model_index: int(o, "DoorModelIndex") as u8,
            unknown: 0,
            null_value1: 0,
        })
        .collect();
    RmbBlockData {
        header: header(models.len(), flats.len(), s3.len(), people.len(), doors.len()),
        block3d_object_records: models,
        block_flat_object_records: flats,
        block_section3_records: s3,
        block_people_records: people,
        block_door_records: doors,
    }
}

/// The subrecord attachWindmillRecord appends to a farm block: an empty exterior (the mill stands by its own
/// placement, so a second copy here would stand it twice) and the mill's room.
pub fn windmill_sub_record() -> RmbSubRecord {
    let exterior = RmbBlockData {
        header: header(0, 0, 0, 0, 0),
        block3d_object_records: Vec::new(),
        block_flat_object_records: Vec::new(),
        block_section3_records: Vec::new(),
        block_people_records: Vec::new(),
        block_door_records: Vec::new(),
    };
    RmbSubRecord { x_pos: 0, z_pos: 0, y_rotation: 0, exterior, interior: windmill_interior() }
}
