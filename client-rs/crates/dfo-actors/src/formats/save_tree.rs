//! `src/formats/save/saveTreeFile.js`: SAVETREE.DAT, the classic save's object tree (DFU SaveTree.cs): a header,
//! the building records, then records each linked to its parent by id (orphans under the root). Duplicate record
//! ids are counted and dropped. Every read past the file's end is an error, where the JS's DataView throws.
//!
//! Departure: character (0x03) and spell (0x09) records keep their bytes unparsed; their readers are
//! `src/formats/characterRecord.js` and `src/formats/spellsStd.js`, outside this module.

use super::save_vars::{read_cstring_scan, Le};
use serde::Serialize;
use std::collections::HashMap;

pub const SAVETREE_FILENAME: &str = "SAVETREE.DAT";
pub const SAVE_TREE_HEADER_LENGTH: usize = 19;
pub const SAVE_TREE_VERSION: i32 = 0x126;
pub const RECORD_ROOT_LENGTH: usize = 71;
pub const LIGHT_DATA_LENGTH_MULTIPLIER: usize = 39;
/// `BUILDING_DATA_SIZE` (src/formats/blocksFile.js).
pub const BUILDING_DATA_SIZE: usize = 26;

/// Record types the reader parses (`RECORD_TYPES`).
pub const RECORD_ITEM: u8 = 0x02;
pub const RECORD_CHARACTER: u8 = 0x03;
pub const RECORD_LIGHT: u8 = 0x07;
pub const RECORD_SPELL: u8 = 0x09;
pub const RECORD_GUILD_MEMBERSHIP: u8 = 0x0a;
pub const RECORD_DISEASE_OR_POISON: u8 = 0x0b;
pub const RECORD_TRAPPED_SOUL: u8 = 0x14;
pub const RECORD_OLD_GUILD: u8 = 0x1d;
pub const RECORD_CONTAINER: u8 = 0x34;

/// The version error, in the JS's words.
pub const BAD_VERSION: &str = "SaveTree file has an invalid version number, must be 0x126.";
/// Any read past the end.
pub const OUT_OF_RANGE: &str = "Offset is outside the bounds of the DataView";

fn need(bytes: &[u8], end: usize) -> Result<(), String> {
    if end > bytes.len() {
        Err(OUT_OF_RANGE.into())
    } else {
        Ok(())
    }
}

/// `readPosition`: i32 world X, Y, Z.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldPosition {
    pub world_x: i32,
    pub world_y: i32,
    pub world_z: i32,
}

fn position(v: &Le, o: usize) -> WorldPosition {
    WorldPosition { world_x: v.i32(o), world_y: v.i32(o + 4), world_z: v.i32(o + 8) }
}

/// `readSaveTreeHeader`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveTreeHeader {
    pub raw_data: Vec<u8>,
    pub version: i32,
    /// The header's triple; a CharacterPositionRecord later in the file places the player on load.
    pub position: WorldPosition,
    pub map_id: u16,
    pub environment: u8,
}

/// `readBuildingData` (src/formats/blocksFile.js): one 26-byte BuildingData record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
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

/// `readBuildingRecords`' record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingRecords {
    pub stream_position: usize,
    pub record_length: i32,
    pub number_of_buildings: usize,
    pub record_data: Vec<BuildingData>,
}

/// `readRecordRoot`: the 71-byte header every record carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordRoot {
    pub pitch: i16,
    pub yaw: i16,
    pub roll: i16,
    pub position: WorldPosition,
    pub sprite_index: u16,
    pub picture2: u16,
    pub record_id: u32,
    pub quest_id: u8,
    pub parent_record_id: u32,
    pub time: u32,
    pub item_object: u32,
    pub quest_object_id: u32,
    pub next_object: u32,
    pub child_object: u32,
    pub sublist_head: u32,
    pub parent_record_type: i32,
}

/// One of an item's ten magic slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ItemMagic {
    #[serde(rename = "type")]
    pub kind: i16,
    pub param: i16,
}

/// `parseItemRecordData`: the 107-byte native item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRecordData {
    pub name: String,
    pub group: u16,
    pub index: u16,
    pub value: u32,
    pub unknown: u16,
    pub flags: u16,
    pub current_condition: u16,
    pub max_condition: u16,
    pub unknown2: u8,
    pub type_dependent_data: u8,
    pub image1: u16,
    pub image2: u16,
    pub material: u16,
    pub color: u8,
    pub weight: u32,
    pub enchantment_points: u16,
    pub message: u16,
    pub variants: u8,
    pub draw_order_or_effect: u8,
    pub magic: Vec<ItemMagic>,
}

/// `parseGuildMembershipRecordData`: 13 bytes (GuildMembership and OldGuild).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuildMembershipData {
    pub rank: u8,
    pub noted_by_guild: u8,
    pub guild_type: u8,
    pub faction_id: u16,
    pub time_of_last_rank_change: u32,
    pub unused: u8,
    pub blessing_magnitude: u8,
    pub unused2: u16,
}

/// `parseDiseaseOrPoisonRecordData`: the id, then 23 u16 in DFU's order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DiseaseOrPoisonData {
    pub id: u8,
    /// damagesSTR, INT, WIL, AGI, END, PER, SPD, LUC, HEA, FAT, SPL; minDamage, maxDamage, daysOfSymptomsLeft,
    /// incubationOver; totaldamageSTR, INT, WIL, AGI, END, PER, SPD, LUC.
    pub fields: Vec<u16>,
}

/// The field names of `DiseaseOrPoisonData::fields`, in order.
pub const DISEASE_FIELDS: [&str; 23] = [
    "damagesSTR",
    "damagesINT",
    "damagesWIL",
    "damagesAGI",
    "damagesEND",
    "damagesPER",
    "damagesSPD",
    "damagesLUC",
    "damagesHEA",
    "damagesFAT",
    "damagesSPL",
    "minDamage",
    "maxDamage",
    "daysOfSymptomsLeft",
    "incubationOver",
    "totaldamageSTR",
    "totaldamageINT",
    "totaldamageWIL",
    "totaldamageAGI",
    "totaldamageEND",
    "totaldamagePER",
    "totaldamageSPD",
    "totaldamageLUC",
];

/// A record's typed parse, by its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Parsed {
    Item(ItemRecordData),
    GuildMembership(GuildMembershipData),
    DiseaseOrPoison(DiseaseOrPoisonData),
    /// TrappedSoul and Container: their bytes, unread.
    Unknown(Vec<u8>),
}

/// One record. `parent` and `children` index `SaveTree::records`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveTreeRecord {
    pub stream_position: usize,
    pub stream_length: usize,
    pub record_type: u8,
    pub record_root: RecordRoot,
    /// The bytes after the root (empty for a failed record).
    pub record_data: Vec<u8>,
    pub parsed: Option<Parsed>,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    /// Shorter than its root: kept with an all-zero root, keyed by record id 0.
    pub failed_record: bool,
}

fn u16_at(v: &Le, o: usize) -> u16 {
    v.u16(o)
}

/// `parseItemRecordData`.
pub fn parse_item(d: &[u8]) -> Result<ItemRecordData, String> {
    need(d, 107)?;
    let v = Le(d);
    Ok(ItemRecordData {
        name: read_cstring_scan(d, 0),
        group: v.u16(32),
        index: v.u16(34),
        value: v.u32(36),
        unknown: v.u16(40),
        flags: v.u16(42),
        current_condition: v.u16(44),
        max_condition: v.u16(46),
        unknown2: d[48],
        type_dependent_data: d[49],
        image1: v.u16(50),
        image2: v.u16(52),
        material: v.u16(54),
        color: d[56],
        weight: v.u32(57),
        enchantment_points: v.u16(61),
        message: v.u16(63),
        variants: d[65],
        draw_order_or_effect: d[66],
        magic: (0..10).map(|i| ItemMagic { kind: v.i16(67 + i * 4), param: v.i16(69 + i * 4) }).collect(),
    })
}

/// `parseGuildMembershipRecordData`.
pub fn parse_guild_membership(d: &[u8]) -> Result<GuildMembershipData, String> {
    need(d, 13)?;
    let v = Le(d);
    Ok(GuildMembershipData {
        rank: d[0],
        noted_by_guild: d[1],
        guild_type: d[2],
        faction_id: v.u16(3),
        time_of_last_rank_change: v.u32(5),
        unused: d[9],
        blessing_magnitude: d[10],
        unused2: v.u16(11),
    })
}

/// `parseDiseaseOrPoisonRecordData`.
pub fn parse_disease_or_poison(d: &[u8]) -> Result<DiseaseOrPoisonData, String> {
    need(d, 47)?;
    let v = Le(d);
    Ok(DiseaseOrPoisonData { id: d[0], fields: (0..23).map(|k| u16_at(&v, 1 + 2 * k)).collect() })
}

/// `readSaveTreeHeader`.
pub fn read_header(bytes: &[u8]) -> Result<SaveTreeHeader, String> {
    need(bytes, 4)?;
    let v = Le(bytes);
    let version = v.i32(0);
    if version != SAVE_TREE_VERSION {
        return Err(BAD_VERSION.into());
    }
    need(bytes, SAVE_TREE_HEADER_LENGTH)?;
    Ok(SaveTreeHeader {
        raw_data: bytes[..SAVE_TREE_HEADER_LENGTH].to_vec(),
        version,
        position: position(&v, 4),
        map_id: v.u16(16),
        environment: bytes[18],
    })
}

/// `readBuildingRecords`: the record and the offset after it.
pub fn read_building_records(bytes: &[u8], offset: usize) -> Result<(BuildingRecords, usize), String> {
    need(bytes, offset + 4)?;
    let v = Le(bytes);
    let record_length = v.i32(offset);
    let n = if record_length > 0 { record_length as usize / BUILDING_DATA_SIZE } else { 0 };
    let mut pos = offset + 4;
    need(bytes, pos + n * BUILDING_DATA_SIZE)?;
    let mut data = Vec::with_capacity(n);
    for _ in 0..n {
        data.push(BuildingData {
            name_seed: v.u16(pos),
            service_time_limit: v.u32(pos + 2),
            unknown: v.u16(pos + 6),
            unknown2: v.u16(pos + 8),
            unknown3: v.u32(pos + 10),
            unknown4: v.u32(pos + 14),
            faction_id: v.u16(pos + 18),
            sector: v.i16(pos + 20),
            location_id: v.u16(pos + 22),
            building_type: bytes[pos + 24],
            quality: bytes[pos + 25],
        });
        pos += BUILDING_DATA_SIZE;
    }
    Ok((BuildingRecords { stream_position: offset, record_length, number_of_buildings: n, record_data: data }, pos))
}

/// `readRecordRoot` over a record's bytes (at least `RECORD_ROOT_LENGTH`).
fn record_root(d: &[u8]) -> RecordRoot {
    let v = Le(d);
    RecordRoot {
        pitch: v.i16(1),
        yaw: v.i16(3),
        roll: v.i16(5),
        position: position(&v, 7),
        sprite_index: v.u16(27),
        picture2: v.u16(29),
        record_id: v.u32(31),
        quest_id: d[38],
        parent_record_id: v.u32(39),
        time: v.u32(43),
        item_object: v.u32(47),
        quest_object_id: v.u32(51),
        next_object: v.u32(55),
        child_object: v.u32(59),
        sublist_head: v.u32(63),
        parent_record_type: v.i32(67),
    }
}

/// `readSaveTreeRecord` for a `length` over 0: the record and the offset after it. A light's length is 39 times its
/// count, and its bytes clamp at the file's end.
pub fn read_record(bytes: &[u8], offset: usize, length: usize) -> Result<(SaveTreeRecord, usize), String> {
    let Some(&record_type) = bytes.get(offset) else {
        return Err(format!("SaveTree: record at {offset} past the end"));
    };
    let stream_length =
        if record_type == RECORD_LIGHT { length.saturating_mul(LIGHT_DATA_LENGTH_MULTIPLIER) } else { length };
    let stream = &bytes[offset..offset.saturating_add(stream_length).min(bytes.len())];
    let mut r = SaveTreeRecord {
        stream_position: offset,
        stream_length,
        record_type,
        record_root: RecordRoot::default(),
        record_data: Vec::new(),
        parsed: None,
        parent: None,
        children: Vec::new(),
        failed_record: false,
    };
    let next = offset + stream_length;
    if stream.len() < RECORD_ROOT_LENGTH {
        r.failed_record = true;
        return Ok((r, next));
    }
    r.record_root = record_root(stream);
    let data = &stream[RECORD_ROOT_LENGTH..];
    r.parsed = match record_type {
        RECORD_ITEM => Some(Parsed::Item(parse_item(data)?)),
        RECORD_GUILD_MEMBERSHIP | RECORD_OLD_GUILD => Some(Parsed::GuildMembership(parse_guild_membership(data)?)),
        RECORD_DISEASE_OR_POISON => Some(Parsed::DiseaseOrPoison(parse_disease_or_poison(data)?)),
        RECORD_TRAPPED_SOUL | RECORD_CONTAINER => Some(Parsed::Unknown(data.to_vec())),
        _ => None,
    };
    r.record_data = data.to_vec();
    Ok((r, next))
}

/// SAVETREE.DAT as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveTree {
    pub header: SaveTreeHeader,
    pub building_records: BuildingRecords,
    /// Every record kept, in the order first read (the JS's dictionary order).
    pub records: Vec<SaveTreeRecord>,
    /// The root's children: the records whose parent id names no record.
    pub root_children: Vec<usize>,
    pub duplicate_keys_found: usize,
}

impl SaveTree {
    /// `SaveTree.load`.
    pub fn read(bytes: &[u8]) -> Result<SaveTree, String> {
        let header = read_header(bytes)?;
        let (building_records, mut pos) = read_building_records(bytes, SAVE_TREE_HEADER_LENGTH)?;
        let mut records: Vec<SaveTreeRecord> = Vec::new();
        let mut by_id: HashMap<u32, usize> = HashMap::new();
        let mut duplicate_keys_found = 0;
        while pos < bytes.len() {
            need(bytes, pos + 4)?;
            let length = Le(bytes).i32(pos);
            pos += 4;
            if length <= 0 {
                continue;
            }
            let length = length as usize;
            // a record ending exactly at the end is refused too, as classic does
            if pos + length >= bytes.len() {
                break;
            }
            let (record, next) = read_record(bytes, pos, length)?;
            pos = next;
            let key = record.record_root.record_id;
            if by_id.contains_key(&key) {
                duplicate_keys_found += 1;
                continue;
            }
            by_id.insert(key, records.len());
            records.push(record);
        }
        let mut root_children = Vec::new();
        for i in 0..records.len() {
            match by_id.get(&records[i].record_root.parent_record_id) {
                Some(&p) => {
                    records[i].parent = Some(p);
                    records[p].children.push(i);
                }
                None => root_children.push(i),
            }
        }
        Ok(SaveTree { header, building_records, records, root_children, duplicate_keys_found })
    }

    /// `findRecords`: every record of `kind` under `root` (`None`: the tree's root, itself no record), parent before
    /// children. Departure: a record whose parents loop (a corrupt save naming itself) is walked once; the JS
    /// recurses until its stack runs out. Nothing reachable from the tree's root loops.
    pub fn find_records(&self, kind: u8, root: Option<usize>) -> Vec<usize> {
        let mut out = Vec::new();
        let mut seen = vec![false; self.records.len()];
        let mut stack: Vec<usize> = match root {
            Some(r) => vec![r],
            None => self.root_children.iter().rev().copied().collect(),
        };
        while let Some(i) = stack.pop() {
            // an index past the list (a caller's bad root) finds nothing, as the JS's undefined record does
            match seen.get_mut(i) {
                Some(s) if !*s => *s = true,
                _ => continue,
            }
            let r = &self.records[i];
            if r.record_type == kind {
                out.push(i);
            }
            stack.extend(r.children.iter().rev());
        }
        out
    }

    /// `findRecord`: the first of `find_records`.
    pub fn find_record(&self, kind: u8, root: Option<usize>) -> Option<usize> {
        self.find_records(kind, root).first().copied()
    }

    /// `filterRecordsByParentType`.
    pub fn filter_by_parent_type(&self, source: &[usize], parent_type: u8) -> Vec<usize> {
        source
            .iter()
            .copied()
            .filter(|&i| {
                let parent = self.records.get(i).and_then(|r| r.parent);
                parent.and_then(|p| self.records.get(p)).is_some_and(|p| p.record_type == parent_type)
            })
            .collect()
    }

    /// `isWagonRecord`: a container whose root sprite index is 4.
    pub fn is_wagon(&self, i: usize) -> bool {
        self.records.get(i).is_some_and(|r| r.record_root.sprite_index == 4)
    }
}
