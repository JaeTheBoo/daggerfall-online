//! BLOCKS.BSA reader, ported from `src/formats/blocksFile.js` (DFU's BlocksFile.cs and DFBlock.cs): RMB town blocks,
//! RDB dungeon blocks and RDI blocks.
//!
//! This reads a block as the archive holds it, as the JS `readClassicBlock` does: the world-data door (mod
//! replacements) and the puddle drying `getBlock` lays on (`src/world/puddleDry.js`) are not part of it. Kept from the
//! JS: RMB subrecords step by the FLD header's block data sizes, not by the bytes read; the RDB unknown list sizes
//! from its first node's index; the RDB object roots must start at the header's offset; a flat's faction/mobile id
//! re-reads magnitude and sound index as one u16; DFU's dungeon repairs (FixRdbData) are applied. A byte read past a
//! record's end fails the block (the JS reads it as undefined); no BLOCKS.BSA record does that. Fields serialize
//! under the JS names.

use crate::{
    bsa::{BsaFile, NAME_RECORD},
    le::{i16_at, i32_at, record_clamped, slice_clamped, u16_at, u32_at, u8_at},
    FormatError, Result,
};
use serde::Serialize;

/// Block types (BLOCK_TYPES).
pub const BLOCK_UNKNOWN: u8 = 0;
pub const BLOCK_RMB: u8 = 1;
pub const BLOCK_RDB: u8 = 2;
pub const BLOCK_RDI: u8 = 3;

/// RDB block types (RDB_TYPES); `RDB_START` comes only from map data.
pub const RDB_UNKNOWN: u8 = 0;
pub const RDB_BORDER: u8 = 1;
pub const RDB_NORMAL: u8 = 2;
pub const RDB_WET: u8 = 3;
pub const RDB_QUEST: u8 = 4;
pub const RDB_MAUSOLEUM: u8 = 5;
pub const RDB_START: u8 = 6;

/// RDB object resource types (RDB_RESOURCE_TYPES).
pub const RDB_RESOURCE_MODEL: u8 = 0x01;
pub const RDB_RESOURCE_LIGHT: u8 = 0x02;
pub const RDB_RESOURCE_FLAT: u8 = 0x03;

/// Divisor that turns a block record's rotation into degrees.
pub const ROTATION_DIVISOR: f64 = 5.68888888888889;
/// Side of an RMB block, a ground tile and an RDB block, in native units.
pub const RMB_DIMENSION: i32 = 4096;
pub const TILE_DIMENSION: i32 = 256;
pub const RDB_DIMENSION: i32 = 2048;
/// Scale divisor for billboards.
pub const SCALE_DIVISOR: i32 = 256;

/// One BuildingData record (26 bytes): the RMB FLD header, the MAPS exterior and SAVETREE all store this shape.
pub const BUILDING_DATA_SIZE: usize = 26;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingData {
    pub name_seed: u16,
    pub service_time_limit: u32,
    pub unknown: u16,
    pub unknown2: u16,
    pub unknown3: u32,
    pub unknown4: u32,
    pub faction_id: u16,
    pub sector: i16,
    pub location_id: u16,
    pub building_type: u8,
    pub quality: u8,
}

/// readBuildingData: the BuildingData at `pos`.
pub fn read_building_data(b: &[u8], pos: usize) -> Result<BuildingData> {
    Ok(BuildingData {
        name_seed: u16_at(b, pos)?,
        service_time_limit: u32_at(b, pos + 2)?,
        unknown: u16_at(b, pos + 6)?,
        unknown2: u16_at(b, pos + 8)?,
        unknown3: u32_at(b, pos + 10)?,
        unknown4: u32_at(b, pos + 14)?,
        faction_id: u16_at(b, pos + 18)?,
        sector: i16_at(b, pos + 20)?,
        location_id: u16_at(b, pos + 22)?,
        building_type: u8_at(b, pos + 24)?,
        quality: u8_at(b, pos + 25)?,
    })
}

/// A decoded block (DFBlock). Exactly one of the three bodies is set, by `block_type`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DfBlock {
    /// The record's offset in BLOCKS.BSA.
    pub position: usize,
    pub index: usize,
    pub name: String,
    #[serde(rename = "type")]
    pub block_type: u8,
    pub rmb_block: Option<RmbBlock>,
    pub rdb_block: Option<RdbBlock>,
    pub rdi_block: Option<RdiBlock>,
}

// --- RMB ---

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbBlock {
    pub fld_header: RmbFldHeader,
    /// One per building / block data record: its exterior and interior.
    pub sub_records: Vec<RmbSubRecord>,
    pub misc3d_object_records: Vec<RmbBlock3dObjectRecord>,
    pub misc_flat_object_records: Vec<RmbBlockFlatObjectRecord>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbFldHeader {
    pub num_block_data_records: u8,
    pub num_misc3d_object_records: u8,
    pub num_misc_flat_object_records: u8,
    pub block_positions: Vec<RmbBlockPosition>,
    pub building_data_list: Vec<BuildingData>,
    pub section2_unknown_data: Vec<u32>,
    pub block_data_sizes: Vec<i32>,
    pub ground_data: RmbGroundData,
    /// The 64x64 automap, one palette index a cell.
    pub auto_map_data: Vec<u8>,
    pub name: String,
    pub other_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbBlockPosition {
    pub unknown1: u32,
    pub unknown2: u32,
    pub x_pos: i32,
    pub z_pos: i32,
    pub y_rotation: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbGroundData {
    pub header: Vec<u8>,
    /// 16x16, indexed `[x][y]`.
    pub ground_tiles: Vec<Vec<RmbGroundTile>>,
    /// 16x16, indexed `[x][y]`.
    pub ground_scenery: Vec<Vec<RmbGroundScenery>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbGroundTile {
    pub tile_bitfield: u8,
    pub texture_record: u8,
    pub is_rotated: bool,
    pub is_flipped: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbGroundScenery {
    pub tile_bitfield: u8,
    pub unknown1: u8,
    /// -1 for none.
    pub texture_record: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbSubRecord {
    pub x_pos: i32,
    pub z_pos: i32,
    pub y_rotation: i32,
    pub exterior: RmbBlockData,
    pub interior: RmbBlockData,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbBlockData {
    pub header: RmbBlockHeader,
    pub block3d_object_records: Vec<RmbBlock3dObjectRecord>,
    pub block_flat_object_records: Vec<RmbBlockFlatObjectRecord>,
    pub block_section3_records: Vec<RmbBlockSection3Record>,
    /// A people record is a flat record's 17 bytes.
    pub block_people_records: Vec<RmbBlockFlatObjectRecord>,
    pub block_door_records: Vec<RmbBlockDoorRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbBlockHeader {
    pub position: usize,
    pub num3d_object_records: u8,
    pub num_flat_object_records: u8,
    pub num_section3_records: u8,
    pub num_people_records: u8,
    pub num_door_records: u8,
    pub unknown1: i16,
    pub unknown2: i16,
    pub unknown3: i16,
    pub unknown4: i16,
    pub unknown5: i16,
    pub unknown6: i16,
}

/// A placed ARCH3D model in a town block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbBlock3dObjectRecord {
    pub object_id1: i16,
    pub object_id2: u8,
    /// `object_id1 * 100 + object_id2`, the ARCH3D model id, as a string and a number.
    pub model_id: String,
    pub model_id_num: i32,
    pub object_type: u8,
    pub unknown1: u32,
    pub unknown2: u32,
    pub unknown3: u32,
    pub x_pos1: i32,
    pub y_pos1: i32,
    pub z_pos1: i32,
    pub x_pos: i32,
    pub y_pos: i32,
    pub z_pos: i32,
    pub null_value2: u32,
    pub x_rotation: i32,
    pub y_rotation: i16,
    pub z_rotation: i32,
    pub unknown4: u16,
    pub unknown5: u32,
}

/// A billboard (or a person) in a town block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbBlockFlatObjectRecord {
    pub position: usize,
    pub x_pos: i32,
    pub y_pos: i32,
    pub z_pos: i32,
    pub texture_bitfield: u16,
    pub texture_archive: u16,
    pub texture_record: u16,
    #[serde(rename = "factionID")]
    pub faction_id: i16,
    pub flags: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbBlockSection3Record {
    pub x_pos: i32,
    pub y_pos: i32,
    pub z_pos: i32,
    pub unknown1: u8,
    pub unknown2: u8,
    pub unknown3: i16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RmbBlockDoorRecord {
    pub position: usize,
    pub x_pos: i32,
    pub y_pos: i32,
    pub z_pos: i32,
    pub y_rotation: i16,
    pub open_rotation: i16,
    pub door_model_index: u8,
    pub unknown: u8,
    pub null_value1: u8,
}

// --- RDB ---

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbBlock {
    pub position: usize,
    pub header: RdbBlockHeader,
    /// 750 model slots; an object's `model_index` picks one. An unused slot has `model_id_num` 0.
    pub model_reference_list: Vec<RdbModelReference>,
    pub model_data_list: Vec<RdbModelData>,
    pub object_header: RdbObjectHeader,
    /// Sized by the first node's index; slots past the nodes read stay `None`.
    pub unknown_object_list: Vec<Option<RdbUnknownObject>>,
    /// `width * height` roots, each a list of objects (or `None`).
    pub object_root_list: Vec<RdbObjectRoot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbBlockHeader {
    pub unknown1: u32,
    pub width: u32,
    pub height: u32,
    pub object_root_offset: u32,
    pub unknown2: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbModelReference {
    pub model_id: String,
    pub model_id_num: u32,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbModelData {
    pub unknown1: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbObjectHeader {
    pub unknown_offset: u32,
    pub unknown1: u32,
    pub unknown2: u32,
    pub unknown3: u32,
    pub length: u32,
    pub unknown4: Vec<u8>,
    pub dagr: String,
    pub unknown5: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbUnknownObject {
    pub position: usize,
    pub next: i32,
    pub index: i16,
    pub unknown_offset: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbObjectRoot {
    pub root_offset: i32,
    pub rdb_objects: Option<Vec<RdbObject>>,
}

/// A dungeon object; `object_type` says which of its resources is meaningful.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbObject {
    pub position: usize,
    pub next: i32,
    pub previous: i32,
    pub index: usize,
    pub x_pos: i32,
    pub y_pos: i32,
    pub z_pos: i32,
    #[serde(rename = "type")]
    pub object_type: u8,
    pub resource_offset: u32,
    pub resources: RdbResources,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbResources {
    pub model_resource: RdbModelResource,
    pub flat_resource: RdbFlatResource,
    pub light_resource: RdbLightResource,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbModelResource {
    pub x_rotation: i32,
    pub y_rotation: i32,
    pub z_rotation: i32,
    /// Index into the block's `model_reference_list`.
    pub model_index: u16,
    pub trigger_flag_starting_lock: u32,
    pub sound_index: u8,
    pub action_offset: i32,
    pub action_resource: RdbActionResource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbActionResource {
    pub position: usize,
    pub axis: u8,
    pub duration: u16,
    pub magnitude: u16,
    pub next_object_offset: i32,
    pub flags: u8,
    /// -1 when no action links here.
    pub previous_object_offset: i64,
    /// -1 when the action targets no object.
    pub next_object_index: i64,
}

impl Default for RdbActionResource {
    fn default() -> Self {
        Self {
            position: 0,
            axis: 0,
            duration: 0,
            magnitude: 0,
            next_object_offset: 0,
            flags: 0,
            previous_object_offset: -1,
            next_object_index: -1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbFlatResource {
    pub position: usize,
    pub texture_bitfield: u16,
    pub texture_archive: u16,
    pub texture_record: u16,
    pub flags: u16,
    pub magnitude: u8,
    pub sound_index: u8,
    pub faction_or_mobile_id: u16,
    pub next_object_offset: i32,
    pub action: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RdbLightResource {
    pub unknown1: u32,
    pub unknown2: u32,
    pub radius: u16,
}

/// An RDI block: 512 bytes of unknown data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RdiBlock {
    pub data: Vec<u8>,
}

/// BLOCKS.BSA over borrowed bytes.
pub struct BlocksFile<'a> {
    bytes: &'a [u8],
    bsa: BsaFile<'a>,
}

impl<'a> BlocksFile<'a> {
    pub const FILENAME: &'static str = "BLOCKS.BSA";

    pub fn new(bytes: &'a [u8]) -> Result<Self> {
        let bsa = BsaFile::new(bytes)?;
        if bsa.directory_type() != NAME_RECORD {
            return Err(FormatError("BLOCKS.BSA must have a NameRecord directory.".into()));
        }
        Ok(Self { bytes, bsa })
    }

    pub fn count(&self) -> usize {
        self.bsa.count()
    }

    pub fn block_name(&self, block: usize) -> Option<&str> {
        self.bsa.entries().get(block).map(|e| e.name.as_str())
    }

    /// The block's type from its name's extension.
    pub fn block_type(&self, block: usize) -> u8 {
        block_type_of(self.block_name(block).unwrap_or_default())
    }

    /// The RDB type from the name's first letter (never `RDB_START`, which only map data knows).
    pub fn rdb_type(name: &str) -> u8 {
        match name.as_bytes().first() {
            Some(b'B') => RDB_BORDER,
            Some(b'W') => RDB_WET,
            Some(b'S') => RDB_QUEST,
            Some(b'M') => RDB_MAUSOLEUM,
            Some(b'N') => RDB_NORMAL,
            _ => RDB_UNKNOWN,
        }
    }

    /// Index of the block with this name.
    pub fn block_index(&self, name: &str) -> Option<usize> {
        self.bsa.entries().iter().position(|e| e.name == name)
    }

    /// CheckName: the name if it resolves, else the alternate RMB name ("" for none).
    pub fn check_name(&self, name: &str) -> String {
        match self.block_index(name) {
            Some(_) => name.to_string(),
            None => self.search_alternate_rmb_name(name),
        }
    }

    /// Some RMB names in MAPS.BSA do not resolve: the last block whose name shares the first 4 and last 6 characters.
    pub fn search_alternate_rmb_name(&self, name: &str) -> String {
        let chars: Vec<char> = name.chars().collect();
        let prefix: String = chars[..chars.len().min(4)].iter().collect();
        // name.slice(name.length - 6): a negative start counts back from the end again, clamped at 0
        let n = chars.len() as i64;
        let start = if n - 6 >= 0 { n - 6 } else { (n + (n - 6)).max(0) };
        let suffix: String = chars[start as usize..].iter().collect();
        let mut found = String::new();
        for e in self.bsa.entries() {
            if e.name.starts_with(&prefix) && e.name.ends_with(&suffix) {
                found = e.name.clone();
            }
        }
        found
    }

    /// The block with this name, using the alternate-name search when it does not resolve.
    pub fn block_by_name(&self, name: &str) -> Result<DfBlock> {
        let index = self.block_index(name).or_else(|| self.block_index(&self.search_alternate_rmb_name(name)));
        self.block(index.ok_or_else(|| FormatError(format!("No block named {name}.")))?)
    }

    /// Decodes a block as BLOCKS.BSA holds it (the JS `readClassicBlock`), with DFU's dungeon repairs.
    pub fn block(&self, block: usize) -> Result<DfBlock> {
        let e = self.bsa.entries().get(block).ok_or_else(|| FormatError(format!("No block {block}.")))?;
        let b = record_clamped(self.bytes, e);
        let block_type = block_type_of(&e.name);
        let mut out = DfBlock {
            position: e.position,
            index: block,
            name: e.name.clone(),
            block_type,
            rmb_block: None,
            rdb_block: None,
            rdi_block: None,
        };
        match block_type {
            BLOCK_RMB => out.rmb_block = Some(read_rmb(b)?),
            BLOCK_RDB => {
                let mut rdb = read_rdb(b)?;
                fix_rdb_data(block, &mut rdb)?;
                out.rdb_block = Some(rdb);
            }
            BLOCK_RDI => out.rdi_block = Some(RdiBlock { data: slice_clamped(b, 0, 512) }),
            _ => return Err(FormatError(format!("{} is not an RMB, RDB or RDI block.", e.name))),
        }
        Ok(out)
    }
}

fn block_type_of(name: &str) -> u8 {
    if name.ends_with(".RMB") {
        BLOCK_RMB
    } else if name.ends_with(".RDB") {
        BLOCK_RDB
    } else if name.ends_with(".RDI") {
        BLOCK_RDI
    } else {
        BLOCK_UNKNOWN
    }
}

/// GetBlockAutoMap: the RMB's 64x64 automap; `remove_ground_flats` clears the 0xfb ground-flat cells.
pub fn block_auto_map(block: &DfBlock, remove_ground_flats: bool) -> Option<Vec<u8>> {
    let mut data = block.rmb_block.as_ref()?.fld_header.auto_map_data.clone();
    if remove_ground_flats {
        data.iter_mut().filter(|c| **c == 0xfb).for_each(|c| *c = 0);
    }
    Some(data)
}

/// FileProxy.ReadCString with a fixed length: UTF-8 over the whole field, only trailing NULs trimmed.
fn read_cstring(b: &[u8], offset: usize, len: usize) -> String {
    let s = offset.min(b.len());
    let field = &b[s..(offset + len).clamp(s, b.len())];
    let s = String::from_utf8_lossy(field);
    // TextDecoder drops a leading BOM
    s.strip_prefix('\u{feff}').unwrap_or(&s).trim_end_matches('\0').to_string()
}

// --- RMB readers ---

fn read_rmb(b: &[u8]) -> Result<RmbBlock> {
    let mut pos = 0usize;
    let fld = read_rmb_fld_header(b, &mut pos)?;
    let mut sub_records = Vec::with_capacity(fld.num_block_data_records as usize);
    let mut position = pos;
    for i in 0..fld.num_block_data_records as usize {
        let bp = fld
            .block_positions
            .get(i)
            .ok_or_else(|| FormatError("More block data records than block positions.".into()))?;
        let (x_pos, z_pos, y_rotation) = (bp.x_pos, bp.z_pos, bp.y_rotation);
        let exterior = read_rmb_block_data(b, &mut pos)?;
        let interior = read_rmb_block_data(b, &mut pos)?;
        sub_records.push(RmbSubRecord { x_pos, z_pos, y_rotation, exterior, interior });
        // step by the header's size, not by the bytes read (it skips padding)
        position = step(position, fld.block_data_sizes[i])?;
        pos = position;
    }
    let misc3d_object_records = read_rmb_model_records(b, &mut pos, fld.num_misc3d_object_records as usize)?;
    let misc_flat_object_records =
        read_rmb_flat_object_records(b, &mut pos, fld.num_misc_flat_object_records as usize)?;
    Ok(RmbBlock { fld_header: fld, sub_records, misc3d_object_records, misc_flat_object_records })
}

fn step(position: usize, by: i32) -> Result<usize> {
    usize::try_from(position as i64 + by as i64)
        .map_err(|_| FormatError("A block data size steps before the record.".into()))
}

fn read_rmb_fld_header(b: &[u8], pos: &mut usize) -> Result<RmbFldHeader> {
    let counts = [u8_at(b, 0)?, u8_at(b, 1)?, u8_at(b, 2)?];
    *pos = 3;
    let mut block_positions = Vec::with_capacity(32);
    for _ in 0..32 {
        let p = *pos;
        block_positions.push(RmbBlockPosition {
            unknown1: u32_at(b, p)?,
            unknown2: u32_at(b, p + 4)?,
            x_pos: i32_at(b, p + 8)?,
            z_pos: i32_at(b, p + 12)?,
            y_rotation: i32_at(b, p + 16)?,
        });
        *pos += 20;
    }
    let mut building_data_list = Vec::with_capacity(32);
    for _ in 0..32 {
        building_data_list.push(read_building_data(b, *pos)?);
        *pos += BUILDING_DATA_SIZE;
    }
    let section2_unknown_data = (0..32).map(|i| u32_at(b, *pos + i * 4)).collect::<Result<Vec<_>>>()?;
    *pos += 128;
    let block_data_sizes = (0..32).map(|i| i32_at(b, *pos + i * 4)).collect::<Result<Vec<_>>>()?;
    *pos += 128;
    let header = slice_clamped(b, *pos, *pos + 8);
    *pos += 8;
    let mut ground_tiles = vec![Vec::new(); 16];
    for _y in 0..16 {
        for col in ground_tiles.iter_mut() {
            let bits = u8_at(b, *pos)?;
            *pos += 1;
            col.push(RmbGroundTile {
                tile_bitfield: bits,
                texture_record: bits & 0x3f,
                is_rotated: bits & 0x40 != 0,
                is_flipped: bits & 0x80 != 0,
            });
        }
    }
    let mut ground_scenery = vec![Vec::new(); 16];
    for _y in 0..16 {
        for col in ground_scenery.iter_mut() {
            let bits = u8_at(b, *pos)?;
            *pos += 1;
            col.push(if bits < 255 {
                RmbGroundScenery { tile_bitfield: bits, unknown1: bits & 0x03, texture_record: (bits / 4) as i32 - 1 }
            } else {
                RmbGroundScenery { tile_bitfield: bits, unknown1: 0, texture_record: -1 }
            });
        }
    }
    let auto_map_data = slice_clamped(b, *pos, *pos + 64 * 64);
    *pos += 64 * 64;
    let name = read_cstring(b, *pos, 13);
    *pos += 13;
    let mut other_names = Vec::with_capacity(32);
    for _ in 0..32 {
        other_names.push(read_cstring(b, *pos, 13));
        *pos += 13;
    }
    Ok(RmbFldHeader {
        num_block_data_records: counts[0],
        num_misc3d_object_records: counts[1],
        num_misc_flat_object_records: counts[2],
        block_positions,
        building_data_list,
        section2_unknown_data,
        block_data_sizes,
        ground_data: RmbGroundData { header, ground_tiles, ground_scenery },
        auto_map_data,
        name,
        other_names,
    })
}

fn read_rmb_block_data(b: &[u8], pos: &mut usize) -> Result<RmbBlockData> {
    let p = *pos;
    let header = RmbBlockHeader {
        position: p,
        num3d_object_records: u8_at(b, p)?,
        num_flat_object_records: u8_at(b, p + 1)?,
        num_section3_records: u8_at(b, p + 2)?,
        num_people_records: u8_at(b, p + 3)?,
        num_door_records: u8_at(b, p + 4)?,
        unknown1: i16_at(b, p + 5)?,
        unknown2: i16_at(b, p + 7)?,
        unknown3: i16_at(b, p + 9)?,
        unknown4: i16_at(b, p + 11)?,
        unknown5: i16_at(b, p + 13)?,
        unknown6: i16_at(b, p + 15)?,
    };
    *pos += 17;
    let block3d_object_records = read_rmb_model_records(b, pos, header.num3d_object_records as usize)?;
    let block_flat_object_records = read_rmb_flat_object_records(b, pos, header.num_flat_object_records as usize)?;
    let mut block_section3_records = Vec::with_capacity(header.num_section3_records as usize);
    for _ in 0..header.num_section3_records {
        let p = *pos;
        block_section3_records.push(RmbBlockSection3Record {
            x_pos: i32_at(b, p)?,
            y_pos: i32_at(b, p + 4)?,
            z_pos: i32_at(b, p + 8)?,
            unknown1: u8_at(b, p + 12)?,
            unknown2: u8_at(b, p + 13)?,
            unknown3: i16_at(b, p + 14)?,
        });
        *pos += 16;
    }
    let block_people_records = read_rmb_flat_object_records(b, pos, header.num_people_records as usize)?;
    let mut block_door_records = Vec::with_capacity(header.num_door_records as usize);
    for _ in 0..header.num_door_records {
        let p = *pos;
        block_door_records.push(RmbBlockDoorRecord {
            position: p,
            x_pos: i32_at(b, p)?,
            y_pos: i32_at(b, p + 4)?,
            z_pos: i32_at(b, p + 8)?,
            y_rotation: i16_at(b, p + 12)?,
            open_rotation: i16_at(b, p + 14)?,
            door_model_index: u8_at(b, p + 16)?,
            unknown: u8_at(b, p + 17)?,
            null_value1: u8_at(b, p + 18)?,
        });
        *pos += 19;
    }
    Ok(RmbBlockData {
        header,
        block3d_object_records,
        block_flat_object_records,
        block_section3_records,
        block_people_records,
        block_door_records,
    })
}

fn read_rmb_model_records(b: &[u8], pos: &mut usize, count: usize) -> Result<Vec<RmbBlock3dObjectRecord>> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let p = *pos;
        let object_id1 = i16_at(b, p)?;
        let object_id2 = u8_at(b, p + 2)?;
        let model_id_num = object_id1 as i32 * 100 + object_id2 as i32;
        out.push(RmbBlock3dObjectRecord {
            object_id1,
            object_id2,
            model_id: model_id_num.to_string(),
            model_id_num,
            object_type: u8_at(b, p + 3)?,
            unknown1: u32_at(b, p + 4)?,
            unknown2: u32_at(b, p + 8)?,
            unknown3: u32_at(b, p + 12)?,
            x_pos1: i32_at(b, p + 24)?,
            y_pos1: i32_at(b, p + 28)?,
            z_pos1: i32_at(b, p + 32)?,
            x_pos: i32_at(b, p + 36)?,
            y_pos: i32_at(b, p + 40)?,
            z_pos: i32_at(b, p + 44)?,
            null_value2: u32_at(b, p + 48)?,
            x_rotation: 0,
            y_rotation: i16_at(b, p + 52)?,
            z_rotation: 0,
            unknown4: u16_at(b, p + 54)?,
            unknown5: u32_at(b, p + 60)?,
        });
        *pos += 66;
    }
    Ok(out)
}

fn read_rmb_flat_object_records(b: &[u8], pos: &mut usize, count: usize) -> Result<Vec<RmbBlockFlatObjectRecord>> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let p = *pos;
        let texture_bitfield = u16_at(b, p + 12)?;
        out.push(RmbBlockFlatObjectRecord {
            position: p,
            x_pos: i32_at(b, p)?,
            y_pos: i32_at(b, p + 4)?,
            z_pos: i32_at(b, p + 8)?,
            texture_bitfield,
            texture_archive: texture_bitfield >> 7,
            texture_record: texture_bitfield & 0x7f,
            faction_id: i16_at(b, p + 14)?,
            flags: u8_at(b, p + 16)?,
        });
        *pos += 17;
    }
    Ok(out)
}

// --- RDB readers ---

fn read_rdb(b: &[u8]) -> Result<RdbBlock> {
    let header = RdbBlockHeader {
        unknown1: u32_at(b, 0)?,
        width: u32_at(b, 4)?,
        height: u32_at(b, 8)?,
        object_root_offset: u32_at(b, 12)?,
        unknown2: u32_at(b, 16)?,
    };
    let mut pos = 20;
    let mut model_reference_list = Vec::with_capacity(750);
    for _ in 0..750 {
        let model_id = read_cstring(b, pos, 5);
        // UInt32.TryParse, narrowed to plain digits (the whole of BLOCKS.BSA agrees), as the JS does
        let model_id_num = if !model_id.is_empty() && model_id.bytes().all(|c| c.is_ascii_digit()) {
            model_id.parse().unwrap_or(0)
        } else {
            0
        };
        model_reference_list.push(RdbModelReference {
            model_id,
            model_id_num,
            description: read_cstring(b, pos + 5, 3),
        });
        pos += 8;
    }
    let model_data_list =
        (0..750).map(|i| Ok(RdbModelData { unknown1: u32_at(b, pos + i * 4)? })).collect::<Result<Vec<_>>>()?;
    pos += 3000;
    let object_header = RdbObjectHeader {
        unknown_offset: u32_at(b, pos)?,
        unknown1: u32_at(b, pos + 4)?,
        unknown2: u32_at(b, pos + 8)?,
        unknown3: u32_at(b, pos + 12)?,
        length: u32_at(b, pos + 16)?,
        unknown4: slice_clamped(b, pos + 20, pos + 52),
        dagr: read_cstring(b, pos + 52, 4),
        unknown5: slice_clamped(b, pos + 56, pos + 512),
    };
    pos += 512;

    // The unknown linked list. Its index counts backwards, so the first node's index is the list's length.
    let mut unknown_object_list: Option<Vec<Option<RdbUnknownObject>>> = None;
    let mut count = 0;
    let mut node = object_header.unknown_offset as usize;
    loop {
        let obj = RdbUnknownObject {
            position: node,
            next: i32_at(b, node)?,
            index: i16_at(b, node + 4)?,
            unknown_offset: i32_at(b, node + 6)? as u32,
        };
        if unknown_object_list.is_none() {
            let len = usize::try_from(obj.index).map_err(|_| FormatError("Invalid array length".into()))?;
            unknown_object_list = Some(vec![None; len]);
        }
        let list = unknown_object_list.as_mut().unwrap();
        if obj.next < 0 {
            break;
        }
        if count >= list.len() {
            return Err(FormatError("UnknownObjectList overflow".into()));
        }
        node = obj.next as usize;
        list[count] = Some(obj);
        count += 1;
    }

    if pos != header.object_root_offset as usize {
        return Err(FormatError("Start of ObjectRoot section does not match header offset.".into()));
    }
    let roots = (header.width as u64 * header.height as u64) as usize;
    let mut object_root_list = Vec::with_capacity(roots.min(b.len()));
    for i in 0..roots {
        object_root_list.push(RdbObjectRoot { root_offset: i32_at(b, pos + i * 4)?, rdb_objects: None });
    }
    for root in &mut object_root_list {
        if root.root_offset >= 0 {
            root.rdb_objects = Some(read_rdb_objects(b, root.root_offset as usize)?);
        }
    }
    Ok(RdbBlock {
        position: 0,
        header,
        model_reference_list,
        model_data_list,
        object_header,
        unknown_object_list: unknown_object_list.unwrap_or_default(),
        object_root_list,
    })
}

fn read_rdb_objects(b: &[u8], root: usize) -> Result<Vec<RdbObject>> {
    let mut objects = Vec::new();
    let mut pos = root;
    loop {
        let next = i32_at(b, pos)?;
        objects.push(RdbObject {
            position: pos,
            next,
            previous: i32_at(b, pos + 4)?,
            index: objects.len(),
            x_pos: i32_at(b, pos + 8)?,
            y_pos: i32_at(b, pos + 12)?,
            z_pos: i32_at(b, pos + 16)?,
            object_type: u8_at(b, pos + 20)?,
            resource_offset: u32_at(b, pos + 21)?,
            resources: RdbResources::default(),
        });
        if next < 0 {
            break;
        }
        // a list that loops back hangs the JS; no real list has more objects than the record has 25-byte slots
        if objects.len() > b.len() / 25 {
            return Err(FormatError("RDB object list loops.".into()));
        }
        pos = next as usize;
    }
    for i in 0..objects.len() {
        let at = objects[i].resource_offset as usize;
        match objects[i].object_type {
            RDB_RESOURCE_MODEL => read_rdb_model_resource(b, &mut objects, i)?,
            RDB_RESOURCE_FLAT => {
                let (bits, magnitude, sound_index) = (u16_at(b, at)?, u8_at(b, at + 4)?, u8_at(b, at + 5)?);
                objects[i].resources.flat_resource = RdbFlatResource {
                    position: at,
                    texture_bitfield: bits,
                    texture_archive: bits >> 7,
                    texture_record: bits & 0x7f,
                    flags: u16_at(b, at + 2)?,
                    magnitude,
                    sound_index,
                    faction_or_mobile_id: magnitude as u16 | (sound_index as u16) << 8,
                    next_object_offset: i32_at(b, at + 6)?,
                    action: u8_at(b, at + 10)?,
                };
            }
            RDB_RESOURCE_LIGHT => {
                objects[i].resources.light_resource = RdbLightResource {
                    unknown1: u32_at(b, at)?,
                    unknown2: u32_at(b, at + 4)?,
                    radius: u16_at(b, at + 8)?,
                };
            }
            _ => return Err(FormatError("Unknown RDB resource type encountered.".into())),
        }
    }
    Ok(objects)
}

fn read_rdb_model_resource(b: &[u8], objects: &mut [RdbObject], i: usize) -> Result<()> {
    let at = objects[i].resource_offset as usize;
    let m = &mut objects[i].resources.model_resource;
    m.x_rotation = i32_at(b, at)?;
    m.y_rotation = i32_at(b, at + 4)?;
    m.z_rotation = i32_at(b, at + 8)?;
    m.model_index = u16_at(b, at + 12)?;
    m.trigger_flag_starting_lock = u32_at(b, at + 14)?;
    m.sound_index = u8_at(b, at + 18)?;
    m.action_offset = i32_at(b, at + 19)?;
    if m.action_offset <= 0 {
        return Ok(());
    }
    // The action record; its target is found by position and linked both ways. Only these fields are written, so a
    // previous_object_offset an earlier object's action set here survives.
    let p = m.action_offset as usize;
    let a = &mut m.action_resource;
    a.position = p;
    a.axis = u8_at(b, p)?;
    a.duration = u16_at(b, p + 1)?;
    a.magnitude = u16_at(b, p + 3)?;
    a.next_object_offset = i32_at(b, p + 5)?;
    a.flags = u8_at(b, p + 9)?;
    if a.next_object_offset < 0 {
        return Ok(());
    }
    let target = a.next_object_offset as i64;
    if let Some(t) = objects.iter().position(|o| o.position as i64 == target) {
        objects[i].resources.model_resource.action_resource.next_object_index = t as i64;
        objects[t].resources.model_resource.action_resource.previous_object_offset = objects[i].position as i64;
    }
    Ok(())
}

/// An object added by a repair: a model at (x, y, z) with these model index and Y rotation.
fn added_model(index: usize, x: i32, y: i32, z: i32, model_index: u16, y_rotation: i32) -> RdbObject {
    let mut resources = RdbResources::default();
    resources.model_resource.model_index = model_index;
    resources.model_resource.y_rotation = y_rotation;
    RdbObject {
        position: 0,
        next: 0,
        previous: 0,
        index,
        x_pos: x,
        y_pos: y,
        z_pos: z,
        object_type: RDB_RESOURCE_MODEL,
        resource_offset: 0,
        resources,
    }
}

/// FixRdbData: DFU's repairs to dungeon blocks whose data cuts off other blocks. A repair that names an object the
/// block lacks fails the block, as the JS throws.
fn fix_rdb_data(block: usize, rdb: &mut RdbBlock) -> Result<()> {
    fn obj(rdb: &mut RdbBlock, root: usize, i: usize) -> Result<&mut RdbObject> {
        rdb.object_root_list
            .get_mut(root)
            .and_then(|r| r.rdb_objects.as_mut())
            .and_then(|o| o.get_mut(i))
            .ok_or_else(|| FormatError(format!("FixRdbData: no object {i} in root {root}.")))
    }
    fn list(rdb: &mut RdbBlock, root: usize) -> Result<&mut Vec<RdbObject>> {
        rdb.object_root_list
            .get_mut(root)
            .and_then(|r| r.rdb_objects.as_mut())
            .ok_or_else(|| FormatError(format!("FixRdbData: no objects in root {root}.")))
    }
    match block {
        // N0000071.RDB: connect the western dead-end with a long corridor.
        994 => {
            let o = obj(rdb, 4, 18)?;
            o.resources.model_resource.model_index = 10;
            o.x_pos = 640;
            obj(rdb, 5, 8)?.resources.model_resource.model_index = 11;
        }
        // N0000022.RDB / N0000023.RDB: remove a bad door.
        945 | 946 => {
            rdb.object_root_list.get_mut(2).ok_or_else(|| FormatError("FixRdbData: no root 2.".into()))?.rdb_objects =
                None;
        }
        // N0000035.RDB: door height.
        958 => obj(rdb, 0, 36)?.y_pos = -300,
        // N0000052.RDB: lever placement.
        975 => obj(rdb, 0, 24)?.x_pos = 543,
        // W0000009.RDB: move the exit to a corner with a door, and wall that door off.
        1025 => {
            let mut wall_model_index = 0;
            if let Some(i) = rdb.model_reference_list.iter().position(|m| m.model_id_num == 0) {
                rdb.model_reference_list[i] =
                    RdbModelReference { model_id: "72100".into(), model_id_num: 72100, description: "DOR".into() };
                wall_model_index = i as u16;
            }
            let corner = obj(rdb, 5, 39)?;
            corner.x_pos = corner.x_pos.wrapping_add(64);
            corner.z_pos = corner.z_pos.wrapping_sub(64);
            let (x, y, z) = (corner.x_pos, corner.y_pos, corner.z_pos);
            corner.resources.model_resource.model_index = 35;
            corner.resources.model_resource.y_rotation = -512;
            let exit = obj(rdb, 8, 0)?;
            exit.x_pos = x;
            exit.z_pos = z.wrapping_add(126);
            let start = obj(rdb, 4, 5)?;
            start.x_pos = x;
            start.z_pos = z;
            let objects = list(rdb, 8)?;
            objects.push(added_model(objects.len(), x, y, z.wrapping_add(128), wall_model_index, -512));
        }
        // W0000018.RDB: two upper corners become T junctions joined by a corridor; fix a door.
        1034 => {
            let m = &mut obj(rdb, 4, 38)?.resources.model_resource;
            m.model_index = 10;
            m.y_rotation = -512;
            let m = &mut obj(rdb, 5, 40)?.resources.model_resource;
            m.model_index = 10;
            m.y_rotation = -2560;
            let objects = list(rdb, 6)?;
            objects.push(added_model(objects.len(), 1152, -1792, 1920, 11, -512));
            obj(rdb, 2, 0)?.resources.model_resource.model_index = 23;
        }
        // W0000020.RDB: open the lower western dead-end, a T junction and a stair to join them.
        1036 => {
            obj(rdb, 4, 15)?.resources.model_resource.model_index = 5;
            let m = &mut obj(rdb, 5, 34)?.resources.model_resource;
            m.model_index = 7;
            m.y_rotation = -512;
            let objects = list(rdb, 5)?;
            objects.push(added_model(objects.len(), 1152, -384, 1408, 4, 512));
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cstring_keeps_embedded_nul_and_names_type() {
        assert_eq!(read_cstring(b"AB\0C\0\0", 0, 6), "AB\0C");
        assert_eq!(read_cstring(b"AB", 0, 13), "AB");
        assert_eq!(block_type_of("X.RDI"), BLOCK_RDI);
        assert_eq!(BlocksFile::rdb_type("W0000020.RDB"), RDB_WET);
    }
}
