//! `src/formats/save/saveVarsFile.js`: SAVEVARS.DAT, the classic save's global state (DFU SaveVars.cs). Every value
//! sits at a named offset; 62 region records and the faction records (counted from the file's length) ride the tail.
//! The climate weathers are read from the duplicate block, which classic reads last.

use serde::Serialize;

pub const SAVEVARS_FILENAME: &str = "SAVEVARS.DAT";

const BIOGRAPHY_MODIFIERS_OFFSET: usize = 0x30;
const EMPEROR_SON_NAME_OFFSET: usize = 0x7c;
const TRAVEL_FLAGS_OFFSET: usize = 0xf5;
const MACE_OF_MOLAG_BAL_VARS_OFFSET: usize = 0x33f;
const GLOBAL_VARS_COUNT: usize = 64;
const LAST_SPELL_COST_OFFSET: usize = 0x38f;
const IS_DAY_OFFSET: usize = 0x391;
const CRIME_COMMITTED_OFFSET: usize = 0x3a3;
const IN_DUNGEON_WATER_OFFSET: usize = 0x3a6;
const BREATH_REMAINING_OFFSET: usize = 0x3ab;
const WEAPON_DRAWN_OFFSET: usize = 0x3bf;
const GAME_TIME_OFFSET: usize = 0x3c9;
const USING_LEFT_HAND_WEAPON_OFFSET: usize = 0x3d9;
const CHEAT_FLAGS_OFFSET: usize = 0x173b;
const SHIP_OWNERSHIP_OFFSET: usize = 0x1750;
const LAST_SKILL_CHECK_TIME_OFFSET: usize = 0x179a;
const CLIMATE_WEATHERS_DUPLICATE_OFFSET: usize = 0x17a2;
const REGION_DATA_OFFSET: usize = 0x3da;
const REGION_DATA_LENGTH: usize = 80;
const REGION_COUNT: usize = 62;
const FACTION_DATA_OFFSET: usize = 0x17d0;
const FACTION_DATA_LENGTH: usize = 92;

/// The shortest file the reader takes: its last fixed read ends here (the JS's DataView throws before).
pub const SAVEVARS_MIN_BYTES: usize = LAST_SKILL_CHECK_TIME_OFFSET + 4;

/// `EMPEROR_SON_NAMES`: chosen per game; fills `%imp`.
pub const EMPEROR_SON_NAMES: [&str; 6] = ["Pelagius", "Cephorus", "Uriel", "Cassynder", "Voragiel", "Trabbatus"];

/// `SHIP_TYPES` (src/systems/banking.js): none, small, large.
pub const SHIP_NONE: i32 = -1;
pub const SHIP_SMALL: i32 = 0;
pub const SHIP_LARGE: i32 = 1;

/// One region's record (PlayerEntity.RegionDataRecord).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegionData {
    pub values: Vec<u8>,
    pub flags: Vec<bool>,
    pub flags2: Vec<bool>,
    pub precipitation_override: u8,
    pub severe_punishment_flags: u8,
    pub legal_rep: i16,
    pub id_of_persecuted_temple: u16,
    pub price_adjustment: u16,
}

/// One faction's record (src/formats/factionFile.js's shape and the three list pointers only the save carries).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveFaction {
    #[serde(rename = "type")]
    pub kind: u8,
    pub region: i8,
    pub ruler: i8,
    pub name: String,
    pub rep: i16,
    pub power: i16,
    pub id: i16,
    pub vam: i16,
    pub flags: i16,
    pub ruler_name_seed: u32,
    pub ruler_power_bonus: i32,
    pub flat1: i16,
    pub flat2: i16,
    pub face: i8,
    pub race: i8,
    pub sgroup: i8,
    pub ggroup: i8,
    pub ally1: i32,
    pub ally2: i32,
    pub ally3: i32,
    pub enemy1: i32,
    pub enemy2: i32,
    pub enemy3: i32,
    pub ptr_to_next_faction_at_same_hierarchy_level: i32,
    pub ptr_to_first_child_faction: i32,
    pub ptr_to_parent_faction: i32,
}

/// SAVEVARS.DAT as read (SaveVars).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveVars {
    pub biography_resist_disease_mod: i32,
    pub biography_resist_magic_mod: i32,
    pub biography_avoid_hit_mod: i32,
    pub biography_resist_poison_mod: i32,
    pub biography_fatigue_mod: i32,
    /// `None` where the byte is past the table (the JS's `undefined`).
    pub emperor_son_name: Option<&'static str>,
    pub cautious_travel: bool,
    pub inns_travel: bool,
    pub foot_or_horse_travel: bool,
    pub mace_of_molag_bal_spell_point_bonus: i32,
    pub mace_of_molag_bal_strength_bonus: i32,
    pub mace_of_molag_bal_spell_point_bonus_time_limit: u32,
    pub mace_of_molag_bal_strength_bonus_time_limit: u32,
    pub global_vars: Vec<u8>,
    pub last_spell_cost: i16,
    pub is_day: bool,
    pub crime_committed: u8,
    pub in_dungeon_water: bool,
    pub breath_remaining: i32,
    /// Up to six bytes: a file that ends inside the block gives fewer.
    pub climate_weathers: Vec<u8>,
    pub weapon_drawn: bool,
    pub game_time: u32,
    pub using_left_hand_weapon: bool,
    pub player_owned_ship: i32,
    pub all_map_locations_revealed_mode: bool,
    pub god_mode: bool,
    pub last_skill_check_time: u32,
    pub region_data: Vec<RegionData>,
    pub factions: Vec<SaveFaction>,
}

/// Little-endian reads over a file the caller has checked is long enough.
pub(crate) struct Le<'a>(pub &'a [u8]);

impl Le<'_> {
    pub fn u8(&self, o: usize) -> u8 {
        self.0[o]
    }
    pub fn i8(&self, o: usize) -> i8 {
        self.0[o] as i8
    }
    pub fn u16(&self, o: usize) -> u16 {
        u16::from_le_bytes([self.0[o], self.0[o + 1]])
    }
    pub fn i16(&self, o: usize) -> i16 {
        self.u16(o) as i16
    }
    pub fn u32(&self, o: usize) -> u32 {
        u32::from_le_bytes([self.0[o], self.0[o + 1], self.0[o + 2], self.0[o + 3]])
    }
    pub fn i32(&self, o: usize) -> i32 {
        self.u32(o) as i32
    }
}

/// `readCStringFixed`: `length` bytes as latin1, trailing NULs trimmed (an embedded NUL stays).
pub fn read_cstring_fixed(bytes: &[u8], start: usize, length: usize) -> String {
    // past the end reads as NUL, as the JS's undefined byte does, and the trim takes it
    let s: String = (0..length)
        .map(|k| char::from(start.checked_add(k).and_then(|i| bytes.get(i)).copied().unwrap_or(0)))
        .collect();
    s.trim_end_matches('\0').to_string()
}

/// `readCStringScan`: latin1 from `start` to the first NUL or the end.
pub fn read_cstring_scan(bytes: &[u8], start: usize) -> String {
    bytes.get(start..).unwrap_or(&[]).iter().take_while(|&&b| b != 0).map(|&b| char::from(b)).collect()
}

/// `SaveVars.load`. A file shorter than `SAVEVARS_MIN_BYTES` is an error, where the JS's DataView throws.
pub fn read_save_vars(bytes: &[u8]) -> Result<SaveVars, String> {
    if bytes.len() < SAVEVARS_MIN_BYTES {
        return Err(format!("SAVEVARS.DAT is {} bytes: under {SAVEVARS_MIN_BYTES}", bytes.len()));
    }
    let v = Le(bytes);
    let bio = |k: usize| v.i32(BIOGRAPHY_MODIFIERS_OFFSET + 4 * k);
    let travel = v.i16(TRAVEL_FLAGS_OFFSET);
    let mace = MACE_OF_MOLAG_BAL_VARS_OFFSET;
    let ship = match v.i32(SHIP_OWNERSHIP_OFFSET) {
        25_600_000 => SHIP_SMALL,
        51_200_000 => SHIP_LARGE,
        _ => SHIP_NONE,
    };
    let cheats = v.u8(CHEAT_FLAGS_OFFSET);
    let weathers_end = (CLIMATE_WEATHERS_DUPLICATE_OFFSET + 6).min(bytes.len());
    Ok(SaveVars {
        biography_resist_disease_mod: bio(0),
        biography_resist_magic_mod: bio(1),
        biography_avoid_hit_mod: bio(2),
        biography_resist_poison_mod: bio(3),
        biography_fatigue_mod: bio(4),
        emperor_son_name: EMPEROR_SON_NAMES.get(usize::from(v.u8(EMPEROR_SON_NAME_OFFSET))).copied(),
        cautious_travel: travel & 0x01 != 0,
        inns_travel: travel & 0x10 != 0,
        foot_or_horse_travel: travel & 0x04 != 0,
        mace_of_molag_bal_spell_point_bonus: v.i32(mace),
        mace_of_molag_bal_strength_bonus: v.i32(mace + 4),
        mace_of_molag_bal_spell_point_bonus_time_limit: v.u32(mace + 8),
        mace_of_molag_bal_strength_bonus_time_limit: v.u32(mace + 12),
        global_vars: bytes[mace + 16..mace + 16 + GLOBAL_VARS_COUNT].to_vec(),
        last_spell_cost: v.i16(LAST_SPELL_COST_OFFSET),
        is_day: v.u8(IS_DAY_OFFSET) == 1,
        crime_committed: v.u8(CRIME_COMMITTED_OFFSET),
        in_dungeon_water: v.u8(IN_DUNGEON_WATER_OFFSET) == 1,
        breath_remaining: v.i32(BREATH_REMAINING_OFFSET),
        climate_weathers: bytes.get(CLIMATE_WEATHERS_DUPLICATE_OFFSET..weathers_end).unwrap_or(&[]).to_vec(),
        weapon_drawn: v.u8(WEAPON_DRAWN_OFFSET) & 0x40 != 0,
        game_time: v.u32(GAME_TIME_OFFSET),
        using_left_hand_weapon: v.u8(USING_LEFT_HAND_WEAPON_OFFSET) == 1,
        player_owned_ship: ship,
        all_map_locations_revealed_mode: cheats & 0x08 != 0,
        god_mode: cheats & 0x40 != 0,
        last_skill_check_time: v.u32(LAST_SKILL_CHECK_TIME_OFFSET),
        region_data: (0..REGION_COUNT).map(|i| region(&v, REGION_DATA_OFFSET + i * REGION_DATA_LENGTH)).collect(),
        factions: (0..bytes.len().saturating_sub(FACTION_DATA_OFFSET) / FACTION_DATA_LENGTH)
            .map(|i| faction(&v, FACTION_DATA_OFFSET + i * FACTION_DATA_LENGTH))
            .collect(),
    })
}

fn region(v: &Le, o: usize) -> RegionData {
    let b = v.0;
    RegionData {
        values: b[o..o + 29].to_vec(),
        flags: b[o + 29..o + 58].iter().map(|&x| x != 0).collect(),
        flags2: b[o + 58..o + 72].iter().map(|&x| x != 0).collect(),
        precipitation_override: b[o + 72],
        severe_punishment_flags: b[o + 73],
        legal_rep: v.i16(o + 74),
        id_of_persecuted_temple: v.u16(o + 76),
        price_adjustment: v.u16(o + 78),
    }
}

fn faction(v: &Le, o: usize) -> SaveFaction {
    SaveFaction {
        kind: v.u8(o),
        region: v.i8(o + 1),
        ruler: v.i8(o + 2),
        name: read_cstring_fixed(v.0, o + 3, 26),
        rep: v.i16(o + 29),
        power: v.i16(o + 31),
        id: v.i16(o + 33),
        vam: v.i16(o + 35),
        flags: v.i16(o + 37),
        ruler_name_seed: v.u32(o + 39),
        ruler_power_bonus: v.i32(o + 43),
        flat1: v.i16(o + 47),
        flat2: v.i16(o + 49),
        face: v.i8(o + 51),
        // o + 52: the second face index, always -1, skipped
        race: v.i8(o + 53),
        sgroup: v.i8(o + 54),
        ggroup: v.i8(o + 55),
        ally1: v.i32(o + 56),
        ally2: v.i32(o + 60),
        ally3: v.i32(o + 64),
        enemy1: v.i32(o + 68),
        enemy2: v.i32(o + 72),
        enemy3: v.i32(o + 76),
        ptr_to_next_faction_at_same_hierarchy_level: v.i32(o + 80),
        ptr_to_first_child_faction: v.i32(o + 84),
        ptr_to_parent_faction: v.i32(o + 88),
    }
}
