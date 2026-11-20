//! `src/systems/answerPipeline.js`: the talk window's record numbers and the plain rules its answers read (DFU's
//! TalkManager). The `AnswerPipeline` class itself is not ported: it reads the talk session, TEXT.RSC and the quest
//! topics, which belong to the talk port (see the report).

use crate::js::to_int32;

/// `QUESTION_TYPE` (src/systems/topicTree.js).
pub mod question_type {
    pub const NO_QUESTION: f64 = 0.0;
    pub const NEWS: f64 = 1.0;
    pub const WHERE_AM_I: f64 = 2.0;
    pub const ORGANIZATION_INFO: f64 = 3.0;
    pub const WORK: f64 = 4.0;
    pub const LOCAL_BUILDING: f64 = 5.0;
    pub const REGIONAL: f64 = 6.0;
    pub const PERSON: f64 = 7.0;
    pub const THING: f64 = 8.0;
    pub const QUEST_LOCATION: f64 = 9.0;
    pub const QUEST_PERSON: f64 = 10.0;
    pub const QUEST_ITEM: f64 = 11.0;
}

/// `QUESTION_RECORDS`: each question's first record; the tone's index is added.
pub const NEWS_RECORD: i64 = 7231;
pub const TELL_ME_ABOUT_RECORD: i64 = 7212;
pub const WHERE_IS_RECORD: i64 = 7225;
/// `WORK_RECORDS`.
pub const WORK_NO_WORK: i64 = 8078;
pub const WORK_TIER: [i64; 3] = [8075, 8076, 8077];
pub const WORK_STRING_RECORD: i64 = 7211;
pub const PC_GREETING_RECORD: i64 = 7215;
pub const PC_FOLLOWUP_RECORD: i64 = 7218;
pub const PC_STRANGER_RECORD: i64 = 7221;
pub const ORGANIZATION_INFO_BASE: f64 = 860.0;
pub const REGIONAL_FOUND_RECORD: i64 = 10;
pub const REGIONAL_NOT_FOUND_RECORD: i64 = 11;

/// `organizationInfoRecord`: an organization's record, past the gap at 868.
pub fn organization_info_record(index: f64) -> f64 {
    ORGANIZATION_INFO_BASE + if index > 7.0 { index + 1.0 } else { index }
}

/// `REGIONAL_LOOKUP_INDEXES`: each regional building's index into the location key.
pub const REGIONAL_LOOKUP_INDEXES: [i64; 30] = [
    0x0d, 0x0d, 0x0d, 0x0d, 0x0d, 0x0d, 0x0d, 0x0d, 0x19, 0x1a, 0x1b, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24,
    0x27, 0x00, 0x0b, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x0a, 0x0c,
];

/// `getClassicQuestionIndex`: the classic question column a question type reads.
pub fn get_classic_question_index(question_type: f64) -> i64 {
    use question_type::*;
    match question_type {
        x if x == LOCAL_BUILDING || x == REGIONAL => 0,
        x if x == PERSON => 1,
        x if x == WORK => 3,
        x if x == QUEST_LOCATION || x == ORGANIZATION_INFO => 4,
        x if x == QUEST_PERSON => 5,
        x if x == QUEST_ITEM => 6,
        _ => 2,
    }
}

fn bit_at(flags: i32, shift_left: i32) -> i32 {
    ((flags << shift_left) & 0xff) >> 7
}

/// `checkLocationKeyForRegionalBuilding`: whether a location's key says it has the building at `index` (1 or 0);
/// a temple by its god's faction.
pub fn check_location_key_for_regional_building(key: f64, index: f64, faction: f64) -> i32 {
    let key = to_int32(key);
    let temple = key & 0xff;
    let store = (key >> 8) & 0xff;
    let guild = (key >> 16) & 0xff;
    if index > 39.0 || index.fract() != 0.0 || index < 0.0 {
        return 0;
    }
    match index as i64 {
        0 => store & 1,
        3 => bit_at(store, 6),
        4 => bit_at(store, 5),
        5 => bit_at(store, 4),
        6 => bit_at(store, 3),
        7 => bit_at(store, 2),
        8 => bit_at(store, 1),
        0xa => store >> 7,
        0xb => guild & 1,
        0xc => bit_at(guild, 1),
        0xd => match faction {
            21.0 => bit_at(temple, 6),
            22.0 => temple >> 7,
            24.0 => bit_at(temple, 2),
            26.0 => temple & 1,
            27.0 => bit_at(temple, 4),
            29.0 => bit_at(temple, 5),
            33.0 => bit_at(temple, 1),
            35.0 => bit_at(temple, 3),
            _ => 0,
        },
        0x19..=0x1b | 0x1d..=0x23 => bit_at(guild, 6),
        0x24 => bit_at(guild, 5),
        0x27 => bit_at(guild, 2),
        _ => 0,
    }
}

/// `SPECIAL_DUNGEON_TEXT_ID`: the three cities whose castle shares the region's name, and their dungeon's text.
pub const SPECIAL_DUNGEON_TEXT_ID: [(&str, i64); 3] = [("Daggerfall", 475), ("Wayrest", 476), ("Sentinel", 477)];

/// `specialDungeonName`: a dungeon's name as said, a city castle's from its text, with any trailing dots dropped.
pub fn special_dungeon_name(
    region: Option<&str>,
    location: Option<&str>,
    text_line: impl Fn(i64) -> Option<String>,
) -> String {
    let mut name = location.unwrap_or("").to_string();
    if region == location {
        if let Some((_, id)) = SPECIAL_DUNGEON_TEXT_ID.iter().find(|(r, _)| Some(*r) == region) {
            if let Some(t) = text_line(*id) {
                name = t;
            }
        }
    }
    name.trim_end_matches('.').to_string()
}
