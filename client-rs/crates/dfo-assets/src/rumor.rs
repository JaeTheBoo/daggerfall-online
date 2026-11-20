//! RUMOR.DAT, ported from `src/formats/rumorFile.js` (DFU's RumorFile.cs): back-to-back records, little-endian:
//! u16 faction1, u16 faction2, u32 type, u8 regionID, u8 flags, u8 questID, a 9-byte quest name (all nine consumed,
//! only trailing NULs trimmed), u16 unknown, u32 npcID, u32 textLength, u32 timeLimit, then the text bytes (TEXT.RSC
//! token encoding).

use crate::cstr::read_cstring_fixed;
use crate::le::{u16_at, u32_at, u8_at};
use crate::{FormatError, Result};
use serde::Serialize;

const HEADER: usize = 34;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rumor {
    pub faction1: u16,
    pub faction2: u16,
    #[serde(rename = "type")]
    pub kind: u32,
    #[serde(rename = "regionID")]
    pub region_id: u8,
    pub flags: u8,
    #[serde(rename = "questID")]
    pub quest_id: u8,
    pub quest_name: String,
    pub unknown: u16,
    #[serde(rename = "npcID")]
    pub npc_id: u32,
    pub text_length: u32,
    pub time_limit: u32,
    /// Cut short where the file ends, as the JS `slice` does.
    pub rumor_text: Vec<u8>,
}

/// Every record to the end of the file. Err when a record's fixed part runs past the end (the JS throws).
pub fn read_rumors(b: &[u8]) -> Result<Vec<Rumor>> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < b.len() {
        if pos + HEADER > b.len() {
            return Err(FormatError(format!("RumorFile: record at {pos} is cut short")));
        }
        let text_length = u32_at(b, pos + 26)?;
        let start = pos + HEADER;
        out.push(Rumor {
            faction1: u16_at(b, pos)?,
            faction2: u16_at(b, pos + 2)?,
            kind: u32_at(b, pos + 4)?,
            region_id: u8_at(b, pos + 8)?,
            flags: u8_at(b, pos + 9)?,
            quest_id: u8_at(b, pos + 10)?,
            quest_name: read_cstring_fixed(b, pos + 11, 9),
            unknown: u16_at(b, pos + 20)?,
            npc_id: u32_at(b, pos + 22)?,
            text_length,
            time_limit: u32_at(b, pos + 30)?,
            rumor_text: b[start..start.saturating_add(text_length as usize).min(b.len())].to_vec(),
        });
        pos = start + text_length as usize;
    }
    Ok(out)
}
