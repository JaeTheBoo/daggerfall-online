//! MAPS.BSA reader, ported from `src/formats/mapsFile.js` and `src/formats/mapsTables.js` (DFU's MapsFile.cs,
//! DFRegion and DFLocation), with CLIMATE.PAK and POLITIC.PAK (`pak.rs`) for a location's climate and politic.
//!
//! Each MAPS region is four records: MAPPITEM, MAPDITEM, MAPTABLE, MAPNAMES. Kept from the JS: map names are 32-byte
//! strides whose terminator scan may run into the next slot (clamped at the record end) and is cut to 32 chars; map
//! table bitfields use u32 wraparound; the RMB name's second letter uses `(byte)(2 * blockCharacter) >> 6`; Orsinium
//! (dungeon location 50015) moves block 13 to Z -2. A location reads as MAPS.BSA holds it (`readClassicLocation`):
//! no world-data door. The provinces past the Bay's 62 regions are named here but have no records.

use crate::{
    blocks::{read_building_data, BuildingData, BUILDING_DATA_SIZE},
    bsa::{BsaFile, NAME_RECORD},
    cstr::latin1,
    le::{i32_at, i8_at, record_clamped, slice_clamped, u16_at, u32_at, u8_at},
    pak::PakFile,
    FormatError, Result,
};
use serde::Serialize;

/// The world map's size in map pixels.
pub const MAX_MAP_PIXEL_X: i32 = 1000;
pub const MAX_MAP_PIXEL_Y: i32 = 500;
/// The Iliac Bay's own regions (MAPS.BSA's, 0..61).
pub const BAY_REGION_COUNT: usize = 62;
pub const WORLD_MAP_TERRAIN_DIM: i32 = 32768;
pub const WORLD_MAP_TILE_DIM: i32 = 128;
pub const WORLD_MAP_RMB_DIM: i32 = 4096;
pub const DEFAULT_CLIMATE: i32 = 231;

/// The provinces past the Bay, each a region after the Bay's 62.
pub const PROVINCE_REGION_NAMES: [&str; 9] = [
    "High Rock",
    "Hammerfell",
    "Skyrim",
    "Morrowind",
    "Sumurset Isle",
    "Valenwood",
    "Elsweyr",
    "Black Marsh",
    "Cyrodiil",
];

/// All region names (index = region): the Bay's 62 (FALL.EXE), then the provinces'.
pub const REGION_NAMES: [&str; 71] = [
    "Alik'r Desert",
    "Dragontail Mountains",
    "Glenpoint Foothills",
    "Daggerfall Bluffs",
    "Yeorth Burrowland",
    "Dwynnen",
    "Ravennian Forest",
    "Devilrock",
    "Malekna Forest",
    "Isle of Balfiera",
    "Bantha",
    "Dak'fron",
    "Islands in the Western Iliac Bay",
    "Tamarilyn Point",
    "Lainlyn Cliffs",
    "Bjoulsae River",
    "Wrothgarian Mountains",
    "Daggerfall",
    "Glenpoint",
    "Betony",
    "Sentinel",
    "Anticlere",
    "Lainlyn",
    "Wayrest",
    "Gen Tem High Rock village",
    "Gen Rai Hammerfell village",
    "Orsinium Area",
    "Skeffington Wood",
    "Hammerfell bay coast",
    "Hammerfell sea coast",
    "High Rock bay coast",
    "High Rock sea coast",
    "Northmoor",
    "Menevia",
    "Alcaire",
    "Koegria",
    "Bhoriane",
    "Kambria",
    "Phrygias",
    "Urvaius",
    "Ykalon",
    "Daenia",
    "Shalgora",
    "Abibon-Gora",
    "Kairou",
    "Pothago",
    "Myrkwasa",
    "Ayasofya",
    "Tigonus",
    "Kozanset",
    "Satakalaam",
    "Totambu",
    "Mournoth",
    "Ephesus",
    "Santaki",
    "Antiphyllos",
    "Bergama",
    "Gavaudon",
    "Tulune",
    "Glenumbra Moors",
    "Ilessan Hills",
    "Cybiades",
    "High Rock",
    "Hammerfell",
    "Skyrim",
    "Morrowind",
    "Sumurset Isle",
    "Valenwood",
    "Elsweyr",
    "Black Marsh",
    "Cyrodiil",
];

/// Region races (FALL.EXE for the Bay: 0 Breton, 1 Redguard; then each province's people).
pub const REGION_RACES: [u8; 71] = [
    1, 1, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0, 1, 2, 3, 4, 5, 6, 7, 0,
];

/// Region temple faction ids (FALL.EXE; the provinces name none).
pub const REGION_TEMPLES: [u16; 71] = [
    106, 82, 0, 0, 0, 98, 0, 0, 0, 92, 0, 106, 0, 0, 0, 84, 36, 36, 84, 88, 82, 88, 98, 92, 0, 0, 82, 0, 0, 0, 0, 0,
    88, 94, 36, 94, 106, 84, 106, 106, 88, 98, 82, 98, 84, 94, 36, 88, 94, 36, 98, 84, 106, 88, 106, 88, 92, 84, 98,
    88, 82, 94, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// RMB block name prefixes by block index.
pub const RMB_BLOCK_PREFIXES: [&str; 45] = [
    "TVRN", "GENR", "RESI", "WEAP", "ARMR", "ALCH", "BANK", "BOOK", "CLOT", "FURN", "GEMS", "LIBR", "PAWN", "TEMP",
    "TEMP", "PALA", "FARM", "DUNG", "CAST", "MANR", "SHRI", "RUIN", "SHCK", "GRVE", "FILL", "KRAV", "KDRA", "KOWL",
    "KMOO", "KCAN", "KFLA", "KHOR", "KROS", "KWHE", "KSCA", "KHAW", "MAGE", "THIE", "DARK", "FIGH", "CUST", "WALL",
    "MARK", "SHIP", "WITC",
];
const LETTER2: [char; 4] = ['A', 'L', 'M', 'S'];
const RDB_BLOCK_LETTERS: [&str; 6] = ["N", "W", "L", "S", "B", "M"];

/// CLIMATE.PAK world climates (CLIMATES).
pub mod climates {
    pub const OCEAN: i32 = 223;
    pub const DESERT: i32 = 224;
    pub const DESERT2: i32 = 225;
    pub const MOUNTAIN: i32 = 226;
    pub const RAINFOREST: i32 = 227;
    pub const SWAMP: i32 = 228;
    pub const SUBTROPICAL: i32 = 229;
    pub const MOUNTAIN_WOODS: i32 = 230;
    pub const WOODLANDS: i32 = 231;
    pub const HAUNTED_WOODLANDS: i32 = 232;
}

/// Is region `r` a province's past the Bay?
pub fn is_province_region(r: i32) -> bool {
    r >= BAY_REGION_COUNT as i32 && r < REGION_NAMES.len() as i32
}

/// Longitude/latitude to map pixel.
pub fn longitude_latitude_to_map_pixel(longitude: i32, latitude: i32) -> (i32, i32) {
    (longitude / 128, 499 - latitude / 128)
}

/// A world climate's settings (GetWorldClimateSettings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClimateSettings {
    pub world_climate: i32,
    pub climate_type: i32,
    pub ground_archive: i32,
    pub nature_archive: i32,
    pub sky_base: i32,
    pub people: i32,
    pub nature_set: i32,
}

/// GetWorldClimateSettings (valid CLIMATE.PAK values are 223..232; anything else is temperate woodland).
pub fn world_climate_settings(world_climate: i32) -> ClimateSettings {
    use climates::*;
    // (climate type, ground archive, nature archive, sky base, people)
    let (climate_type, ground_archive, nature_archive, sky_base, people) = match world_climate {
        OCEAN => (400, 402, 504, 24, 3),
        DESERT | DESERT2 => (0, 2, 503, 8, 2),
        MOUNTAIN => (100, 102, 510, 0, 0),
        RAINFOREST => (400, 402, 500, 24, 2),
        SWAMP => (400, 402, 502, 24, 3),
        SUBTROPICAL => (0, 2, 501, 24, 3),
        MOUNTAIN_WOODS => (300, 102, 506, 16, 3),
        HAUNTED_WOODLANDS => (300, 302, 508, 16, 3),
        _ => (300, 302, 504, 16, 3),
    };
    ClimateSettings {
        world_climate,
        climate_type,
        ground_archive,
        nature_archive,
        sky_base,
        people,
        nature_set: nature_archive,
    }
}

/// A region's names and map table (DFRegion).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Region {
    pub name: String,
    pub location_count: u32,
    pub map_names: Vec<String>,
    pub map_table: Vec<MapTableEntry>,
}

impl Region {
    /// The first location with this name (the JS mapNameLookup).
    pub fn location_by_name(&self, name: &str) -> Option<usize> {
        self.map_names.iter().position(|n| n == name)
    }
    /// The first location with this map id (the JS mapIdLookup).
    pub fn location_by_map_id(&self, map_id: i32) -> Option<usize> {
        self.map_table.iter().position(|e| e.map_id == map_id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapTableEntry {
    pub map_id: i32,
    pub longitude: u32,
    pub location_type: u32,
    pub discovered: bool,
    pub latitude: u32,
    pub dungeon_type: u8,
    pub key: u32,
    pub location_id: u32,
}

/// A location (DFLocation): its exterior town layout and its dungeon, if any.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    pub loaded: bool,
    pub region_name: String,
    pub name: String,
    pub region_index: usize,
    pub location_index: usize,
    pub has_dungeon: bool,
    pub politic: i32,
    pub climate: ClimateSettings,
    pub map_table_data: MapTableEntry,
    pub exterior: Exterior,
    pub dungeon: Dungeon,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationRecordElement {
    pub door_count: u32,
    pub doors: Vec<LocationDoor>,
    pub header: LocationRecordHeader,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationDoor {
    pub building_data_index: u16,
    pub null_value: u8,
    pub mask: u8,
    pub unknown1: u8,
    pub unknown2: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationRecordHeader {
    pub always_one1: u32,
    pub x: i32,
    pub y: i32,
    pub is_exterior: u16,
    pub unknown1: u32,
    pub unknown2: u32,
    pub always_one2: u16,
    pub location_id: u16,
    pub is_interior: u16,
    pub exterior_location_id: u32,
    pub location_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exterior {
    pub record_element: LocationRecordElement,
    pub building_count: u16,
    pub unknown1: Vec<u8>,
    pub buildings: Vec<BuildingData>,
    pub exterior_data: ExteriorData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExteriorData {
    pub another_name: String,
    pub map_id: i32,
    pub location_id: u32,
    /// The town's size in RMB blocks.
    pub width: u8,
    pub height: u8,
    pub unknown2: Vec<u8>,
    #[serde(rename = "letter1ForRMBName")]
    pub letter1_for_rmb_name: u8,
    pub port_town_and_unknown: u8,
    pub unknown3: u8,
    pub block_index: Vec<u8>,
    pub block_number: Vec<u8>,
    pub block_character: Vec<u8>,
    pub unknown4: Vec<u8>,
    pub unknown5: Vec<u32>,
    pub unknown6: u32,
    /// `width * height` RMB names, row-major (`y * width + x`).
    pub block_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dungeon {
    pub record_element: Option<LocationRecordElement>,
    pub header: Option<DungeonHeader>,
    pub blocks: Option<Vec<DungeonBlock>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DungeonHeader {
    pub unknown1: u32,
    pub unknown2: u32,
    pub block_count: u16,
    pub unknown3: Vec<u8>,
}

/// A dungeon's RDB block at (x, z) in block units.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DungeonBlock {
    pub x: i8,
    pub z: i8,
    pub block_number_start_index_bitfield: u16,
    pub block_number: u16,
    pub is_starting_block: bool,
    pub block_index: u16,
    pub block_name: String,
}

/// MAPS.BSA with CLIMATE.PAK and POLITIC.PAK.
pub struct MapsFile<'a> {
    bytes: &'a [u8],
    bsa: BsaFile<'a>,
    pub climate_pak: PakFile,
    pub politic_pak: PakFile,
}

impl<'a> MapsFile<'a> {
    pub const FILENAME: &'static str = "MAPS.BSA";

    pub fn new(maps: &'a [u8], climate: &[u8], politic: &[u8]) -> Result<Self> {
        let climate_pak = PakFile::new(climate)?;
        let politic_pak = PakFile::new(politic)?;
        let bsa = BsaFile::new(maps)?;
        if bsa.directory_type() != NAME_RECORD {
            return Err(FormatError("MAPS.BSA must have a NameRecord directory.".into()));
        }
        Ok(Self { bytes: maps, bsa, climate_pak, politic_pak })
    }

    /// Regions in MAPS.BSA (four records each).
    pub fn region_count(&self) -> usize {
        self.bsa.count() / 4
    }

    /// A region's name ("" out of range); a province's too, though it has no records.
    pub fn region_name(&self, region: i32) -> &'static str {
        if is_province_region(region) || (region >= 0 && (region as usize) < self.region_count()) {
            REGION_NAMES.get(region as usize).copied().unwrap_or("")
        } else {
            ""
        }
    }

    /// A region's index by name (a province's too).
    pub fn region_index(&self, name: &str) -> Option<usize> {
        (0..self.region_count().min(REGION_NAMES.len()))
            .chain(BAY_REGION_COUNT..REGION_NAMES.len())
            .find(|&i| REGION_NAMES[i] == name)
    }

    fn records(&self, region: usize) -> Result<[&'a [u8]; 4]> {
        // past REGION_NAMES the JS names a region undefined; such an archive is refused here instead
        if region >= self.region_count() || region >= REGION_NAMES.len() {
            return Err(FormatError(format!("MAPS.BSA has no region {region}.")));
        }
        let e = self.bsa.entries();
        let r: [&'a [u8]; 4] = std::array::from_fn(|k| record_clamped(self.bytes, &e[region * 4 + k]));
        if r.iter().any(|b| b.is_empty()) {
            return Err(FormatError(format!("Region {region} has an empty record.")));
        }
        Ok(r)
    }

    /// A region's names and map table; an error for a region with no locations (an empty record), as the JS null.
    pub fn region(&self, region: usize) -> Result<Region> {
        let [_, _, table, names] = self.records(region)?;
        let location_count = u32_at(names, 0)?;
        // the JS fails on the first map table row past the record: refuse before sizing anything by the count
        if location_count as u64 * 17 > table.len() as u64 {
            return Err(FormatError(format!("MAPTABLE holds fewer than {location_count} locations.")));
        }
        let mut pos = 4;
        let map_names = (0..location_count)
            // a name with no terminator runs into the next slot; the cap keeps it to its own 32
            .map(|_| read_cstring_skip(names, &mut pos, 32).chars().take(32).collect())
            .collect();
        let mut map_table = Vec::with_capacity(location_count as usize);
        let mut p = 0;
        for _ in 0..location_count {
            let bits = u32_at(table, p + 4)?;
            map_table.push(MapTableEntry {
                map_id: i32_at(table, p)?,
                longitude: (bits & 0x1ffffff) >> 8,
                location_type: bits.wrapping_mul(4) >> 27,
                discovered: (bits >> 24) & 0x40 != 0,
                latitude: (i32_at(table, p + 8)? as u32 & 0xffffff) >> 8,
                dungeon_type: u8_at(table, p + 12)?,
                key: u32_at(table, p + 13)?,
                location_id: 0,
            });
            p += 17;
        }
        Ok(Region { name: REGION_NAMES[region].to_string(), location_count, map_names, map_table })
    }

    /// A location as MAPS.BSA holds it (the JS `readClassicLocation`).
    pub fn location(&self, region: usize, location: usize) -> Result<Location> {
        self.location_in(&self.region(region)?, region, location)
    }

    /// `location` with the region already read (`reg` must be `self.region(region)`), for a walk over many locations.
    pub fn location_in(&self, reg: &Region, region: usize, location: usize) -> Result<Location> {
        let [pitem, ditem, _, names] = self.records(region)?;
        let name = reg
            .map_names
            .get(location)
            .cloned()
            .ok_or_else(|| FormatError(format!("Region {region} has no location {location}.")))?;
        let location_count = u32_at(names, 0)? as usize;

        // MAPPITEM: offset table entry + end of offset table.
        let mut pos = u32_at(pitem, location * 4)? as usize + location_count * 4;
        let record_element = read_record_element(pitem, &mut pos)?;
        let building_count = u16_at(pitem, pos)?;
        let unknown1 = slice_clamped(pitem, pos + 2, pos + 7);
        pos += 7;
        let buildings = (0..building_count as usize)
            .map(|b| read_building_data(pitem, pos + b * BUILDING_DATA_SIZE))
            .collect::<Result<Vec<_>>>()?;
        pos += building_count as usize * BUILDING_DATA_SIZE;
        let another_name = read_cstring_skip(pitem, &mut pos, 32);
        let at = pos;
        let lists = at + 17;
        let mut ext = ExteriorData {
            another_name,
            map_id: i32_at(pitem, at)?,
            location_id: u32_at(pitem, at + 4)?,
            width: u8_at(pitem, at + 8)?,
            height: u8_at(pitem, at + 9)?,
            unknown2: slice_clamped(pitem, at + 10, at + 14),
            letter1_for_rmb_name: u8_at(pitem, at + 14)?,
            port_town_and_unknown: u8_at(pitem, at + 15)?,
            unknown3: u8_at(pitem, at + 16)?,
            block_index: slice_clamped(pitem, lists, lists + 64),
            block_number: slice_clamped(pitem, lists + 64, lists + 128),
            block_character: slice_clamped(pitem, lists + 128, lists + 192),
            unknown4: slice_clamped(pitem, at + 209, at + 243),
            unknown5: (0..22).map(|i| u32_at(pitem, at + 252 + i * 4)).collect::<Result<Vec<_>>>()?,
            unknown6: u32_at(pitem, at + 17 + 192 + 43 + 88 + 40)?,
            block_names: Vec::new(),
        };
        let total = ext.width as usize * ext.height as usize;
        ext.block_names = (0..total)
            .map(|i| {
                if i < 64 {
                    resolve_rmb_block_name(
                        ext.letter1_for_rmb_name,
                        ext.block_index[i] as usize,
                        ext.block_number[i],
                        ext.block_character[i],
                    )
                } else {
                    "undefinedAAundefined.RMB".to_string() // past the 64-slot lists the JS resolves undefined parts
                }
            })
            .collect();
        let exterior = Exterior { record_element, building_count, unknown1, buildings, exterior_data: ext };
        let dungeon = read_dungeon(ditem, exterior.record_element.header.location_id)?;

        let map_table_data = reg.map_table[location];
        let (px, py) = longitude_latitude_to_map_pixel(map_table_data.longitude as i32, map_table_data.latitude as i32);
        Ok(Location {
            loaded: true,
            region_name: REGION_NAMES[region].to_string(),
            name,
            region_index: region,
            location_index: location,
            has_dungeon: dungeon.blocks.is_some(),
            politic: self.politic_pak.value(px, py),
            climate: world_climate_settings(self.climate_pak.value(px, py)),
            map_table_data,
            exterior,
            dungeon,
        })
    }

    /// ReadLocationIdFast: the location's id straight from MAPPITEM.
    pub fn read_location_id_fast(&self, region: usize, location: usize) -> Result<u16> {
        let [pitem, _, _, names] = self.records(region)?;
        let mut pos = u32_at(pitem, location * 4)? as usize + u32_at(names, 0)? as usize * 4;
        pos += 4 + u32_at(pitem, pos)? as usize * 6 + 33;
        u16_at(pitem, pos)
    }

    /// The climate index at a map pixel (CLIMATE.PAK, +1 X to line up with the heightmap).
    pub fn climate_index(&self, x: i32, y: i32) -> i32 {
        self.climate_pak.value(x + 1, y)
    }

    /// The politic index at a map pixel (POLITIC.PAK, +1 X).
    pub fn politic_index(&self, x: i32, y: i32) -> i32 {
        self.politic_pak.value(x + 1, y)
    }

    /// PlayerGPS.CurrentRegionIndex: the region a map pixel lies in, from its politic index.
    pub fn region_index_at(&self, x: i32, y: i32) -> i32 {
        let politic = self.politic_index(x, y);
        // the High Rock sea coast is the one politic value below the +128 band; 105 is a known bad value
        let mut r = if politic == 64 { 31 } else { politic - 128 };
        if r == 105 {
            r = 16;
        }
        if r < 0 || r >= REGION_NAMES.len() as i32 {
            r = 0;
        }
        r
    }
}

/// An RMB block name from its raw parts; the `(byte)(2 * blockCharacter) >> 6` truncation is kept.
pub fn resolve_rmb_block_name(
    letter1_for_rmb_name: u8,
    block_index: usize,
    block_number: u8,
    block_character: u8,
) -> String {
    let prefix = RMB_BLOCK_PREFIXES.get(block_index).copied().unwrap_or("undefined");
    let letter1 = if block_character & 0x10 != 0 { letter1_for_rmb_name as char } else { 'A' };
    let letter2 = LETTER2[(block_character.wrapping_mul(2) >> 6) as usize];
    let numbers = if block_index == 13 || block_index == 14 {
        format!("{}{}", ((block_character & 0xf) + 65) as char, block_number)
    } else {
        format!("{block_number:02}")
    };
    format!("{prefix}{letter1}{letter2}{numbers}.RMB")
}

/// ReadCStringSkip: latin1 up to a NUL (clamped at the record end), then advance exactly `stride` bytes.
fn read_cstring_skip(b: &[u8], pos: &mut usize, stride: usize) -> String {
    let start = (*pos).min(b.len());
    let end = b[start..].iter().position(|&c| c == 0).map_or(b.len(), |i| start + i);
    *pos += stride;
    latin1(&b[start..end])
}

/// The LocationRecordElement MAPPITEM and MAPDITEM share.
fn read_record_element(b: &[u8], pos: &mut usize) -> Result<LocationRecordElement> {
    let door_count = u32_at(b, *pos)?;
    *pos += 4;
    let p = *pos;
    *pos = (door_count as usize)
        .checked_mul(6)
        .and_then(|n| pos.checked_add(n))
        .ok_or_else(|| FormatError("Door count overflows.".into()))?;
    let q = *pos;
    let header = LocationRecordHeader {
        always_one1: u32_at(b, q)?,
        x: i32_at(b, q + 7)?,
        y: i32_at(b, q + 15)?,
        is_exterior: u16_at(b, q + 19)?,
        unknown1: u32_at(b, q + 23)?,
        unknown2: u32_at(b, q + 27)?,
        always_one2: u16_at(b, q + 31)?,
        location_id: u16_at(b, q + 33)?,
        is_interior: u16_at(b, q + 39)?,
        exterior_location_id: u32_at(b, q + 41)?,
        location_name: String::new(),
    };
    *pos += 45 + 26;
    let mut header = header;
    header.location_name = read_cstring_skip(b, pos, 32);
    *pos += 9;
    let doors = (0..door_count as usize)
        .map(|d| {
            let at = p + d * 6;
            Ok(LocationDoor {
                building_data_index: u16_at(b, at)?,
                null_value: u8_at(b, at + 2)?,
                mask: u8_at(b, at + 3)?,
                unknown1: u8_at(b, at + 4)?,
                unknown2: u8_at(b, at + 5)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(LocationRecordElement { door_count, doors, header })
}

/// MAPDITEM: the dungeon whose exterior location id matches, if any.
fn read_dungeon(b: &[u8], location_id: u16) -> Result<Dungeon> {
    let none = Dungeon { record_element: None, header: None, blocks: None };
    let count = u32_at(b, 0)? as usize;
    let mut offset = None;
    for i in 0..count {
        let at = 4 + i * 8;
        let o = u32_at(b, at)? as usize;
        if u16_at(b, at + 6)? == location_id {
            offset = Some(o);
            break;
        }
    }
    let Some(offset) = offset else { return Ok(none) };
    let mut pos = 4 + count * 8 + offset;
    let record_element = read_record_element(b, &mut pos)?;
    let header = DungeonHeader {
        unknown1: u32_at(b, pos + 2)?,
        unknown2: u32_at(b, pos + 6)?,
        block_count: u16_at(b, pos + 10)?,
        unknown3: slice_clamped(b, pos + 12, pos + 17),
    };
    pos += 17;
    let mut blocks = Vec::with_capacity(header.block_count as usize);
    for _ in 0..header.block_count {
        let bits = u16_at(b, pos + 2)?;
        let (block_number, block_index) = (bits & 0x3ff, bits >> 11);
        let letter = RDB_BLOCK_LETTERS.get(block_index as usize).copied().unwrap_or("undefined");
        blocks.push(DungeonBlock {
            x: i8_at(b, pos)?,
            z: i8_at(b, pos + 1)?,
            block_number_start_index_bitfield: bits,
            block_number,
            is_starting_block: bits & 0x400 != 0,
            block_index,
            block_name: format!("{letter}{block_number:07}.RDB"),
        });
        pos += 4;
    }
    // Orsinium: move a border block that overlaps another (reverse engineered from classic).
    if record_element.header.location_id == 50015 {
        blocks.get_mut(13).ok_or_else(|| FormatError("Orsinium has no block 13.".into()))?.z = -2;
    }
    Ok(Dungeon { record_element: Some(record_element), header: Some(header), blocks: Some(blocks) })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rmb_names_keep_the_byte_truncation() {
        // blockCharacter 0x90: letter1 from the location, (2 * 0x90) & 0xff = 0x20 >> 6 = 0 -> 'A'
        assert_eq!(resolve_rmb_block_name(b'B', 0, 7, 0x90), "TVRNBA07.RMB");
        assert_eq!(resolve_rmb_block_name(b'B', 13, 7, 0x42), "TEMPAMC7.RMB");
        assert_eq!(resolve_rmb_block_name(b'B', 60, 7, 0), "undefinedAA07.RMB");
        assert_eq!(world_climate_settings(226).ground_archive, 102);
        assert_eq!(world_climate_settings(1).nature_set, 504);
        assert_eq!(longitude_latitude_to_map_pixel(128 * 10 + 5, 0), (10, 499));
    }

    #[test]
    fn a_huge_location_count_is_refused_not_allocated() {
        // one region: MAPPITEM, MAPDITEM, MAPTABLE (one row), MAPNAMES claiming 0xffffffff locations
        let records: [&[u8]; 4] = [&[0; 8], &[0; 4], &[0; 17], &[0xff, 0xff, 0xff, 0xff]];
        let mut b = vec![4, 0, 0x00, 0x01];
        for r in records {
            b.extend_from_slice(r);
        }
        for (i, r) in records.iter().enumerate() {
            let mut name = [0u8; 14];
            name[0] = b'A' + i as u8;
            b.extend_from_slice(&name);
            b.extend_from_slice(&(r.len() as i32).to_le_bytes());
        }
        let mut pak: Vec<u8> = (0..500).flat_map(|_| 2000u32.to_le_bytes()).collect();
        pak.extend_from_slice(&[0xe9, 0x03, 0]);
        let f = MapsFile::new(&b, &pak, &pak).unwrap();
        assert!(f.region(0).is_err());
        assert_eq!(f.region_name(0), REGION_NAMES[0]);
    }
}
