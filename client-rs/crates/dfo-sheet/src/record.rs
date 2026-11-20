//! The classic character record of a Daggerfall save (src/formats/characterRecord.js), as data. Its class block
//! at 0x230 is a CLASS*.CFG record, which the ARENA2 readers in `dfo-assets` decode; this keeps its bytes.

use serde::Serialize;

/// `EQUIPPED_ITEM_COUNT`: 27 equip slots of RecordID.
pub const EQUIPPED_ITEM_COUNT: usize = 27;
/// The skills a record carries.
pub const RECORD_SKILL_COUNT: usize = 35;
/// Where the class record starts.
pub const CAREER_OFFSET: usize = 0x230;
/// The class record's length (ClassFile.load reads this much).
pub const CAREER_LEN: usize = 74;

/// `CharacterRecordData` without `career` (see `career_bytes`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct CharacterRecordData {
    pub character_name: String,
    pub current_stats: Vec<i16>,
    pub base_stats: Vec<i16>,
    pub gender: u8,
    pub transportation_flags: u8,
    pub min_metal_to_hit: u8,
    pub race: u8,
    pub armor_values: Vec<i8>,
    pub skills_raised_this_level1: u32,
    pub skills_raised_this_level2: u32,
    pub starting_level_up_skill_sum: i32,
    pub base_health: i16,
    pub last_time_urge_to_hunt_innocent_satisfied: u32,
    pub time_after_which_shield_effect_will_end: u32,
    pub unknown_lycanthropy: i16,
    pub incubating_lycanthropy: i16,
    pub player_house: u32,
    pub player_ship: u32,
    pub current_health: i16,
    pub max_health: i16,
    pub face_index: u8,
    pub level: u8,
    pub reflexes: u8,
    pub physical_gold: u32,
    pub magic_effects1: u8,
    pub magic_effects2: u8,
    pub magic_effects3: u8,
    pub magic_effects4: u8,
    pub current_spell_points: i16,
    pub max_spell_points: i16,
    pub reputation_commoners: i16,
    pub reputation_merchants: i16,
    pub reputation_scholars: i16,
    pub reputation_nobility: i16,
    pub reputation_underworld: i16,
    pub current_fatigue: u16,
    pub skills: Vec<i16>,
    pub skill_uses: Vec<i16>,
    pub equipped_items: Vec<u32>,
    pub race2: u8,
    pub time_to_become_vampire_or_werebeast: u32,
    pub has_started_initial_vampire_quest: u8,
    pub last_time_vampire_need_to_kill_satiated: u32,
    pub last_time_player_ate_or_drank_at_tavern: u32,
    pub last_time_player_bought_training: u32,
    pub time_for_thieves_guild_letter: u32,
    pub time_for_dark_brotherhood_letter: u32,
    pub shield_effect_amount: u32,
    pub vampire_clan: u8,
    pub dark_brotherhood_requirement_tally: u8,
    pub thieves_guild_requirement_tally: u8,
    pub biography_reaction_mod: i8,
    pub resistance_to_fire: u8,
    pub resistance_to_frost: u8,
    pub resistance_to_disease_and_poison: u8,
    pub resistance_to_shock: u8,
    pub resistance_to_magicka: u8,
    /// The CLASS*.CFG record at 0x230, for `dfo-assets`' class reader.
    #[serde(skip)]
    pub career_bytes: Vec<u8>,
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn u8(&self, o: usize) -> u8 {
        self.0[o]
    }
    fn i8(&self, o: usize) -> i8 {
        self.0[o] as i8
    }
    fn u16(&self, o: usize) -> u16 {
        u16::from_le_bytes([self.0[o], self.0[o + 1]])
    }
    fn i16(&self, o: usize) -> i16 {
        self.u16(o) as i16
    }
    fn u32(&self, o: usize) -> u32 {
        u32::from_le_bytes([self.0[o], self.0[o + 1], self.0[o + 2], self.0[o + 3]])
    }
    fn i32(&self, o: usize) -> i32 {
        self.u32(o) as i32
    }
}

/// `readCStringFixed(bytes, start, length)`: Latin-1, trailing NULs dropped. Bytes past the end read as none.
pub fn read_cstring_fixed(bytes: &[u8], start: usize, length: usize) -> String {
    let end = start.saturating_add(length).min(bytes.len());
    let s: String = bytes
        .get(start..end)
        .unwrap_or_default()
        .iter()
        .map(|&b| b as char)
        .collect();
    s.trim_end_matches('\0').to_string()
}

/// `parseCharacterRecordData(recordData)`: the record after its root. `None` for a record too short (where the
/// JS throws).
pub fn parse_character_record(data: &[u8]) -> Option<CharacterRecordData> {
    if data.len() < CAREER_OFFSET + CAREER_LEN {
        return None;
    }
    let r = Reader(data);
    let stats = |o: usize| (0..8).map(|i| r.i16(o + i * 2)).collect::<Vec<_>>();
    Some(CharacterRecordData {
        character_name: read_cstring_fixed(data, 0, 32),
        current_stats: stats(0x20),
        base_stats: stats(0x30),
        gender: r.u8(0x40) & 1,
        transportation_flags: r.u8(0x41),
        min_metal_to_hit: r.u8(0x42),
        race: r.u8(0x43),
        armor_values: (0..7).map(|i| r.i8(0x44 + i)).collect(),
        skills_raised_this_level1: r.u32(0x50),
        skills_raised_this_level2: r.u32(0x54),
        starting_level_up_skill_sum: r.i32(0x58),
        base_health: r.i16(0x5c),
        last_time_urge_to_hunt_innocent_satisfied: r.u32(0x60),
        time_after_which_shield_effect_will_end: r.u32(0x64),
        unknown_lycanthropy: r.i16(0x68),
        incubating_lycanthropy: r.i16(0x6c),
        player_house: r.u32(0x74),
        player_ship: r.u32(0x78),
        current_health: r.i16(0x7c),
        max_health: r.i16(0x7e),
        face_index: r.u8(0x80),
        level: r.u8(0x81),
        reflexes: r.u8(0x83),
        physical_gold: r.u32(0x85),
        magic_effects1: r.u8(0x89),
        magic_effects2: r.u8(0x8a),
        magic_effects3: r.u8(0x8b),
        magic_effects4: r.u8(0x8c),
        current_spell_points: r.i16(0x8d),
        max_spell_points: r.i16(0x8f),
        reputation_commoners: r.i16(0x91),
        reputation_merchants: r.i16(0x93),
        reputation_scholars: r.i16(0x95),
        reputation_nobility: r.i16(0x97),
        reputation_underworld: r.i16(0x99),
        current_fatigue: r.u16(0x9b),
        skills: (0..RECORD_SKILL_COUNT)
            .map(|i| r.i16(0x9d + i * 6))
            .collect(),
        skill_uses: (0..RECORD_SKILL_COUNT)
            .map(|i| r.i16(0x9d + i * 6 + 2))
            .collect(),
        equipped_items: (0..EQUIPPED_ITEM_COUNT)
            .map(|i| r.u32(0x16f + i * 4))
            .collect(),
        race2: r.u8(0x1f2),
        time_to_become_vampire_or_werebeast: r.u32(0x1f3),
        has_started_initial_vampire_quest: r.u8(0x1f8),
        last_time_vampire_need_to_kill_satiated: r.u32(0x1fd),
        last_time_player_ate_or_drank_at_tavern: r.u32(0x205),
        last_time_player_bought_training: r.u32(0x209),
        time_for_thieves_guild_letter: r.u32(0x211),
        time_for_dark_brotherhood_letter: r.u32(0x215),
        shield_effect_amount: r.u32(0x219),
        vampire_clan: r.u8(0x21d),
        dark_brotherhood_requirement_tally: r.u8(0x21f),
        thieves_guild_requirement_tally: r.u8(0x222),
        biography_reaction_mod: r.i8(0x224),
        resistance_to_fire: r.u8(0x225),
        resistance_to_frost: r.u8(0x226),
        resistance_to_disease_and_poison: r.u8(0x227),
        resistance_to_shock: r.u8(0x228),
        resistance_to_magicka: r.u8(0x229),
        career_bytes: data[CAREER_OFFSET..CAREER_OFFSET + CAREER_LEN].to_vec(),
    })
}
