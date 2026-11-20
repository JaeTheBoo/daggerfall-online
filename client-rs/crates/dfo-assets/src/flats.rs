//! FLATS.CFG reader, ported from `src/formats/flatsFile.js` (DFU's FlatsFile.cs): a billboard's caption and its face
//! index into TFAC00I0.RCI.
//!
//! Blocks of six lines are separated by blank lines. As in the JS, the blank test runs on the raw line and the trim
//! after it, so a line of spaces is not a separator; and the first definition of an archive/record wins.

use crate::{FormatError, Result};
use std::collections::HashMap;

/// One billboard's FLATS.CFG block.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlatData {
    pub archive: i32,
    pub record: i32,
    pub caption: String,
    /// "1" male, "2" female; a leading "?" marks a flat classic censors in ChildGard mode.
    pub gender: String,
    pub unknown2: i32,
    pub unknown3: i32,
    pub face_index: i32,
}

/// GetFlatID: the dictionary key is `archive << 7 + record` (records run 0..127).
pub fn flat_id(archive: i32, record: i32) -> i32 {
    archive.wrapping_shl(7).wrapping_add(record)
}

/// ReverseFlatID: `(archive, record)`.
pub fn reverse_flat_id(id: i32) -> (i32, i32) {
    (id >> 7, id & 0x7f)
}

/// The flats in file order (first definition of each id), with a lookup by id.
#[derive(Debug, Clone, Default)]
pub struct FlatsFile {
    pub flats: Vec<FlatData>,
    by_id: HashMap<i32, usize>,
}

impl FlatsFile {
    /// Reads FLATS.CFG. A `name` that does not end in FLATS.CFG is DFU's silent no-op: an empty file, not an error.
    /// A malformed block is an error, as the JS throws.
    pub fn load(bytes: &[u8], name: &str) -> Result<Self> {
        let mut out = Self::default();
        if !name.to_uppercase().ends_with("FLATS.CFG") {
            return Ok(out);
        }
        // TextDecoder('utf-8'): invalid bytes become U+FFFD and a leading BOM is dropped.
        let text = String::from_utf8_lossy(bytes);
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let mut blocks: Vec<Vec<&str>> = Vec::new();
        let mut current: Vec<&str> = Vec::new();
        for raw in split_lines(text) {
            if raw.is_empty() {
                if !current.is_empty() {
                    blocks.push(std::mem::take(&mut current));
                }
                continue;
            }
            current.push(js_trim(raw));
        }
        if !current.is_empty() {
            blocks.push(current);
        }
        for block in blocks {
            let flat = parse_flat_block(&block)?;
            let id = flat_id(flat.archive, flat.record);
            if let std::collections::hash_map::Entry::Vacant(e) = out.by_id.entry(id) {
                e.insert(out.flats.len());
                out.flats.push(flat);
            }
        }
        Ok(out)
    }

    /// GetFlatData.
    pub fn flat(&self, archive: i32, record: i32) -> Option<&FlatData> {
        self.by_id.get(&flat_id(archive, record)).map(|&i| &self.flats[i])
    }

    /// The caption the quest macro =symbol_ expands to.
    pub fn caption(&self, archive: i32, record: i32) -> Option<&str> {
        self.flat(archive, record).map(|f| f.caption.as_str())
    }

    /// The TFAC00I0.RCI portrait index, or -1.
    pub fn face_index(&self, archive: i32, record: i32) -> i32 {
        self.flat(archive, record).map_or(-1, |f| f.face_index)
    }

    pub fn count(&self) -> usize {
        self.flats.len()
    }
}

/// `split(/\r\n|\n|\r/)`.
fn split_lines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    let (mut start, mut i) = (0, 0);
    while i < b.len() {
        if b[i] == b'\r' || b[i] == b'\n' {
            out.push(&text[start..i]);
            i += if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') { 2 } else { 1 };
            start = i;
        } else {
            i += 1;
        }
    }
    out.push(&text[start..]);
    out
}

/// `String.prototype.trim`: Unicode white space plus the BOM.
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

fn parse_flat_block(block: &[&str]) -> Result<FlatData> {
    let parts: Vec<&str> = block[0].split(' ').collect();
    if parts.len() != 2 {
        return Err(FormatError(format!("Invalid flat format for data {}", block[0])));
    }
    if block.len() < 6 {
        return Err(FormatError(format!("Invalid flat block for {}: {} lines, expected 6", block[0], block.len())));
    }
    Ok(FlatData {
        archive: parse_int_strict(parts[0])?,
        record: parse_int_strict(parts[1])?,
        caption: block[1].to_string(),
        gender: block[2].to_string(),
        unknown2: parse_int_strict(block[3])?,
        unknown3: parse_int_strict(block[4])?,
        face_index: parse_int_strict(block[5])?,
    })
}

/// int.Parse: anything but `[+-]digits` is an error, never a silent default.
fn parse_int_strict(value: &str) -> Result<i32> {
    let s = js_trim(value);
    let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return Err(FormatError(format!("FLATS.CFG: \"{value}\" is not an integer")));
    }
    s.parse().map_err(|_| FormatError(format!("FLATS.CFG: \"{value}\" is out of range")))
}

/// The flat's gender: `Some("male")`, `Some("female")` or `None`, reading through a leading "?".
pub fn flat_gender(gender: &str) -> Option<&'static str> {
    match gender.strip_prefix('?').unwrap_or(gender) {
        "2" => Some("female"),
        "1" => Some("male"),
        _ => None,
    }
}

/// Whether classic would censor the flat in ChildGard mode (a leading "?").
pub fn flat_censored(gender: &str) -> bool {
    gender.starts_with('?')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_block_wins_and_spaces_are_not_a_separator() {
        let cfg = b"1 2\nA\n1\n0\n0\n5\n\n1 2\nB\n2\n0\n0\n6\n\n3 4\n   \nC\n2\n0\n0\n";
        let f = FlatsFile::load(cfg, "flats.cfg").unwrap();
        assert_eq!(f.count(), 2);
        assert_eq!(f.caption(1, 2), Some("A"));
        // the line of spaces shifts every field below it: the caption is empty, the face index is "0"
        assert_eq!(f.flat(3, 4).unwrap().caption, "");
        assert_eq!(f.face_index(3, 4), 0);
        assert_eq!(f.face_index(9, 9), -1);
        assert!(FlatsFile::load(b"1 2 3\nA\n1\n0\n0\n5\n", "FLATS.CFG").is_err());
        assert!(FlatsFile::load(b"1 2\nA\n1\nx\n0\n5\n", "FLATS.CFG").is_err());
        assert_eq!(FlatsFile::load(b"junk", "OTHER.CFG").unwrap().count(), 0);
        assert_eq!(reverse_flat_id(flat_id(210, 5)), (210, 5));
        assert_eq!((flat_gender("?2"), flat_censored("?2")), (Some("female"), true));
    }
}
