//! `src/world/shipRefit.js`: the two ships a player can own, furnished by the port. Daggerfall builds both as empty
//! shells - a cog (SHIPAA00.RMB) and a galleon (SHIPAA01.RMB). The refit furnishes every room they already have
//! (a captain's cabin, berths, a mess, a chart room and an arms locker, stores, a cargo hold, lamps) and their open deck,
//! every piece one of Daggerfall's own models or flats laid out in metres in the interior's frame. The building record is
//! the player's own (BLOCKS.BSA) with these pieces appended.
//!
//! The pieces themselves are in `ship_refit_data.rs`, generated from the JS's table.

use crate::makers::js::round;
use dfo_assets::blocks::{RmbBlock, RmbBlock3dObjectRecord, RmbBlockFlatObjectRecord, ROTATION_DIVISOR};

pub use crate::ship_refit_data::{LARGE, REFIT_FLAT_PX, REFIT_MODEL_FOOT, SMALL};

/// MeshReader.GlobalScale: one classic unit in metres.
const U: f64 = 0.025;
/// RmbBlock3dObjectRecord.ObjectType for a room's furniture.
const PROP: u8 = 3;
/// The candles are drawn at half size: their height in metres.
const CANDLE_M: [(&str, f64); 1] = [("210_3", 0.2375)];

/// A model standing on its storey's floor: `face` where its own +Z turns to (degrees, 0 +z, 90 +x), `lift` the height
/// of what it stands on.
pub struct RefitModel {
    pub id: u32,
    pub x: f64,
    pub z: f64,
    pub face: f64,
    pub lift: f64,
}

/// A flat standing `on` that height over the floor, or hanging from the ceiling at `hang`.
pub struct RefitFlat {
    pub archive: u16,
    pub record: u16,
    pub x: f64,
    pub z: f64,
    pub on: f64,
    pub hang: Option<f64>,
}

/// A storey: its floor's height and its pieces.
pub struct RefitStorey {
    pub name: &'static str,
    pub floor: f64,
    pub models: &'static [RefitModel],
    pub flats: &'static [RefitFlat],
}

/// The open deck: its floor, where a boarding player stands, and its models.
pub struct RefitDeck {
    pub floor: f64,
    pub start: [f64; 2],
    pub models: &'static [RefitModel],
}

/// A ship: its block, its index in BLOCKS.BSA and the building record, its storeys and its open deck.
pub struct RefitShip {
    pub key: &'static str,
    pub block: &'static str,
    pub index: usize,
    pub record: usize,
    pub storeys: &'static [RefitStorey],
    pub deck: RefitDeck,
}

/// Both ships, as SHIP_REFIT's keys.
pub fn ships() -> [&'static RefitShip; 2] {
    [&SMALL, &LARGE]
}

/// A face in degrees as a record's y rotation (never -0).
fn y_rotation(face: f64) -> i16 {
    -(round(face * ROTATION_DIVISOR) as i16)
}

/// A flat's standing height in metres (the candles at half size).
pub fn flat_height(archive: u16, record: u16) -> Option<f64> {
    let k = format!("{archive}_{record}");
    if let Some(&(_, m)) = CANDLE_M.iter().find(|c| c.0 == k) {
        return Some(m);
    }
    REFIT_FLAT_PX.iter().find(|p| p.0 == k).map(|&(_, px)| px * U)
}

fn model_record(id: u32, x: f64, y: f64, z: f64, face: f64) -> RmbBlock3dObjectRecord {
    RmbBlock3dObjectRecord {
        object_id1: 0,
        object_id2: 0,
        model_id: id.to_string(),
        model_id_num: id as i32,
        object_type: PROP,
        unknown1: 0,
        unknown2: 0,
        unknown3: 0,
        x_pos1: 0,
        y_pos1: 0,
        z_pos1: 0,
        x_pos: round(x / U) as i32,
        y_pos: round(y / U) as i32,
        z_pos: round(z / U) as i32,
        null_value2: 0,
        x_rotation: 0,
        y_rotation: y_rotation(face),
        z_rotation: 0,
        unknown4: 0,
        unknown5: 0,
    }
}

/// refitRecords: a storey's pieces as its interior's model and flat records. None if a flat has no known size.
pub fn refit_records(s: &RefitStorey) -> Option<(Vec<RmbBlock3dObjectRecord>, Vec<RmbBlockFlatObjectRecord>)> {
    let models = s.models.iter().map(|p| model_record(p.id, p.x, s.floor + p.lift, p.z, p.face)).collect();
    let flats = s
        .flats
        .iter()
        .map(|p| {
            let h = flat_height(p.archive, p.record)?;
            let y = match p.hang {
                Some(ceil) => ceil - h / 2.0,
                None => s.floor + p.on + h / 2.0,
            };
            Some(RmbBlockFlatObjectRecord {
                position: 0,
                x_pos: round(p.x / U) as i32,
                y_pos: round(-y / U) as i32,
                z_pos: round(p.z / U) as i32,
                texture_bitfield: (p.archive << 7) | p.record,
                texture_archive: p.archive,
                texture_record: p.record,
                faction_id: 0,
                flags: 0,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((models, flats))
}

/// refitDeckRecords: the open deck's pieces as exterior model records, each origin lifted by its foot onto the deck.
/// None if a model's foot is unknown.
pub fn refit_deck_records(d: &RefitDeck) -> Option<Vec<RmbBlock3dObjectRecord>> {
    d.models
        .iter()
        .map(|p| {
            let foot = REFIT_MODEL_FOOT.iter().find(|f| f.0 == p.id)?.1;
            Some(model_record(p.id, p.x, -(d.floor + p.lift + foot), p.z, p.face))
        })
        .collect()
}

/// shipRefitJson on the block itself: the ship's building record (its sub-record) with the refit's pieces appended to
/// its interior and its deck. None (the ship stands as Daggerfall built it) when the block is not the ship's.
pub fn refit_ship_block(name: &str, block: &RmbBlock, ship: &RefitShip) -> Option<RmbBlock> {
    if name != ship.block {
        return None;
    }
    let mut out = block.clone();
    let sub = out.sub_records.get_mut(ship.record)?;
    for s in ship.storeys {
        let (models, flats) = refit_records(s)?;
        sub.interior.block3d_object_records.extend(models);
        sub.interior.block_flat_object_records.extend(flats);
    }
    sub.exterior.block3d_object_records.extend(refit_deck_records(&ship.deck)?);
    // the classic header counts are bytes (saturated here); the layout lays the lists and asks the count only if any
    sub.interior.header.num3d_object_records = sub.interior.block3d_object_records.len().min(255) as u8;
    sub.interior.header.num_flat_object_records = sub.interior.block_flat_object_records.len().min(255) as u8;
    sub.exterior.header.num3d_object_records = sub.exterior.block3d_object_records.len().min(255) as u8;
    Some(out)
}
