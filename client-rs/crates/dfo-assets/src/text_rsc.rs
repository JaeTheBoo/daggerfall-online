//! TEXT.RSC, ported from `src/formats/textRsc.js` (DFU's TextFile.cs) with the carried Internal_RSC rows of
//! `src/formats/rscTable.js`.
//!
//! A u16 header length, `headerLength / 6 - 1` record headers {id u16, offset u32}, and each record's bytes from its
//! offset up to and including the 0xFE EndOfRecord. Text bytes are 0x20..0x7F; NewLine 0x00, JustifyLeft 0xFC and
//! JustifyCenter 0xFD break a row; 0xFF separates variants; FontPrefix 0xF9 and PositionPrefix 0xFB carry one
//! operand byte.
//!
//! Departures: data only. The random variant draws (GetRandomTokens, GetRandomText) and their DFRandom stream are
//! game rules and are not here; [`TextRsc::variant_tokens`] and [`TextRsc::lines_by_id`] take the variant index.
//! A translation's locale rows (textManager.js) are not read: the English text is the file's and the carried rows'.

use crate::cstr::latin1;
use crate::le::{u16_at, u32_at};
use crate::Result;
use serde::Serialize;
use std::collections::HashMap;

pub mod rsc {
    pub const NEW_LINE: u8 = 0x00;
    pub const END_OF_PAGE: u8 = 0xf6;
    pub const INPUT_CURSOR_POSITIONER: u8 = 0xf8;
    pub const FONT_PREFIX: u8 = 0xf9;
    pub const POSITION_PREFIX: u8 = 0xfb;
    pub const JUSTIFY_LEFT: u8 = 0xfc;
    pub const JUSTIFY_CENTER: u8 = 0xfd;
    pub const END_OF_RECORD: u8 = 0xfe;
    pub const SUBRECORD_SEPARATOR: u8 = 0xff;
    pub const FIRST_CHARACTER: u8 = 0x20;
    pub const LAST_CHARACTER: u8 = 0x7f;
}

/// TextFile.Formatting.Text.
pub const TOKEN_TEXT: i32 = -1;

/// DFU's Internal_RSC rows the game reads before TEXT.RSC, where the shipped table differs from classic: each a
/// record's variants as plain text (`\n` for a break byte).
pub const INTERNAL_RSC: &[(u32, &[&str])] = &[(
    7333,
    &[
        "%di of here",
        "%di of where we're standing",
        "that way, just keep going %di",
        "that way, %di",
        "a way %di of here",
        "not too far to the %di, if you don't mind walking",
        "%di of here, unless I'm mistaken",
        "%di of here, I think",
        "%di, with a bit of a walk",
    ],
)];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Token {
    pub formatting: i32,
    pub text: String,
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub text: String,
    pub center: bool,
}

fn is_char(b: u8) -> bool {
    (rsc::FIRST_CHARACTER..=rsc::LAST_CHARACTER).contains(&b)
}

fn is_break(b: u8) -> bool {
    matches!(b, rsc::NEW_LINE | rsc::JUSTIFY_LEFT | rsc::JUSTIFY_CENTER)
}

/// `readTokens` (TextFile.ReadTokens): tokens from `position` until `end_token`. `None` for an empty buffer.
/// Departure: a FontPrefix with no operand byte left gets x 0 (the JS leaves x undefined).
pub fn read_tokens(buffer: &[u8], mut position: usize, end_token: u8) -> Option<Vec<Token>> {
    if buffer.is_empty() {
        return None;
    }
    let mut tokens = Vec::new();
    while position < buffer.len() {
        let next = buffer[position];
        if next == end_token {
            break;
        }
        if is_char(next) {
            let start = position;
            while position < buffer.len() && is_char(buffer[position]) {
                position += 1;
            }
            tokens.push(Token { formatting: TOKEN_TEXT, text: latin1(&buffer[start..position]), x: 0, y: 0 });
        } else {
            position += 1;
            let mut x = 0;
            if next == rsc::FONT_PREFIX || next == rsc::POSITION_PREFIX {
                if let Some(&b) = buffer.get(position) {
                    x = b as i32;
                }
                if next == rsc::FONT_PREFIX || position < buffer.len() {
                    position += 1;
                }
            }
            tokens.push(Token { formatting: next as i32, text: String::new(), x, y: 0 });
        }
    }
    Some(tokens)
}

/// `encodeRscRecord`: variants in TEXT.RSC's byte shape. `\n` is NewLine; a char outside 0x20..0x7F is `?`.
pub fn encode_rsc_record(variants: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, v) in variants.iter().enumerate() {
        if i > 0 {
            out.push(rsc::SUBRECORD_SEPARATOR);
        }
        for c in v.chars() {
            out.push(match c {
                '\n' => rsc::NEW_LINE,
                c if (0x20..=0x7f).contains(&(c as u32)) => c as u8,
                _ => b'?',
            });
        }
    }
    out.push(rsc::END_OF_RECORD);
    out
}

/// `parseRscMarkup`: a string-table value's variants as plain text. Newlines are stripped, `[/record]` closes a
/// variant, `[/end]` the record, `[/left]` `[/center]` `[/newline]` are breaks, and the other markups carry no text.
pub fn parse_rsc_markup(value: &str) -> Vec<String> {
    let s: String = value.replace("\r\n", "").replace('\n', "");
    let mut variants = Vec::new();
    let mut cur = String::new();
    let mut last = 0;
    let mut i = 0;
    while let Some(at) = s[i..].find("[/").map(|k| k + i) {
        let tag = s[at + 2..].find(']').map(|k| &s[at + 2..at + 2 + k]);
        let known = tag.filter(|t| {
            matches!(*t, "record" | "end" | "left" | "center" | "newline" | "input")
                || ["pos", "font", "color", "scale", "image"].iter().any(|p| t.starts_with(p))
        });
        let Some(tag) = known else {
            i = at + 1;
            continue;
        };
        cur.push_str(&s[last..at]);
        last = at + 2 + tag.len() + 1;
        i = last;
        match tag {
            "record" => variants.push(std::mem::take(&mut cur)),
            "end" => {
                variants.push(cur);
                return variants;
            }
            "left" | "center" | "newline" => cur.push('\n'),
            _ => {}
        }
    }
    cur.push_str(&s[last..]);
    variants.push(cur);
    variants
}

/// A record's variant byte ranges, operand bytes skipped so a 0xFF operand is not a separator. At least one.
fn variant_ranges(raw: &[u8]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < raw.len() {
        let b = raw[i];
        if b == rsc::END_OF_RECORD {
            break;
        }
        if b == rsc::SUBRECORD_SEPARATOR {
            ranges.push((start, i));
            start = i + 1;
        } else if b == rsc::FONT_PREFIX || b == rsc::POSITION_PREFIX {
            i += 1;
        }
        i += 1;
    }
    ranges.push((start, i.min(raw.len()).max(start)));
    ranges
}

#[derive(Debug, Clone)]
pub struct TextRsc<'a> {
    bytes: &'a [u8],
    /// Header ids in first-seen order; a repeated id keeps its place and takes the later offset.
    ids: Vec<u16>,
    by_id: HashMap<u16, u32>,
    table: HashMap<u32, Vec<u8>>,
}

impl<'a> TextRsc<'a> {
    /// `load`. `with_table` reads the carried Internal_RSC rows before the file (the game's default); false reads
    /// the file alone. Err when the header runs past the end.
    pub fn load(bytes: &'a [u8], with_table: bool) -> Result<Self> {
        let header_length = u16_at(bytes, 0)? as usize;
        let count = (header_length / 6).saturating_sub(1);
        let mut ids = Vec::new();
        let mut by_id = HashMap::new();
        for i in 0..count {
            let o = 2 + 6 * i;
            let id = u16_at(bytes, o)?;
            if by_id.insert(id, u32_at(bytes, o + 2)?).is_none() {
                ids.push(id);
            }
        }
        let table = if with_table {
            INTERNAL_RSC.iter().map(|(id, v)| (*id, encode_rsc_record(v))).collect()
        } else {
            HashMap::new()
        };
        Ok(Self { bytes, ids, by_id, table })
    }

    pub fn record_count(&self) -> usize {
        self.by_id.len()
    }

    /// The file's record ids in header order.
    pub fn ids(&self) -> &[u16] {
        &self.ids
    }

    pub fn has_record(&self, id: u32) -> bool {
        self.table.contains_key(&id) || u16::try_from(id).is_ok_and(|i| self.by_id.contains_key(&i))
    }

    /// `bytesById`: a record's bytes including the 0xFE terminator (cut short where the file ends); a carried row first.
    pub fn bytes_by_id(&self, id: u32) -> Option<&[u8]> {
        if let Some(row) = self.table.get(&id) {
            return Some(row);
        }
        let offset = *self.by_id.get(&u16::try_from(id).ok()?)? as usize;
        let s = offset.min(self.bytes.len());
        let end = self.bytes[s..].iter().position(|&b| b == rsc::END_OF_RECORD).map_or(self.bytes.len(), |k| s + k + 1);
        Some(&self.bytes[s..end])
    }

    /// `plainText`: each variant as text, a break byte as `\n`, operands and other control bytes dropped.
    pub fn plain_text(&self, id: u32) -> Option<Vec<String>> {
        let raw = self.bytes_by_id(id)?;
        Some(
            variant_ranges(raw)
                .into_iter()
                .map(|(start, end)| {
                    let mut cur = String::new();
                    let mut i = start;
                    while i < end {
                        let b = raw[i];
                        if is_break(b) {
                            cur.push('\n');
                        } else if b == rsc::FONT_PREFIX || b == rsc::POSITION_PREFIX {
                            i += 1;
                        } else if is_char(b) {
                            cur.push(b as char);
                        }
                        i += 1;
                    }
                    cur
                })
                .collect(),
        )
    }

    /// How many variants a record has; 0 when there is no such record.
    pub fn variant_count(&self, id: u32) -> usize {
        self.bytes_by_id(id).map_or(0, |raw| variant_ranges(raw).len())
    }

    /// `tokensById`: the whole record's tokens, separators included, up to EndOfRecord.
    pub fn tokens_by_id(&self, id: u32) -> Vec<Token> {
        self.bytes_by_id(id).and_then(|raw| read_tokens(raw, 0, rsc::END_OF_RECORD)).unwrap_or_default()
    }

    /// One variant's tokens (`_variantTokens`, no step-back); empty for a missing record or variant.
    pub fn variant_tokens(&self, id: u32, index: usize) -> Vec<Token> {
        let Some(raw) = self.bytes_by_id(id) else { return Vec::new() };
        let Some(&(s, e)) = variant_ranges(raw).get(index) else { return Vec::new() };
        read_tokens(&raw[s..e], 0, rsc::END_OF_RECORD).unwrap_or_default()
    }

    /// `linesById`: one variant as rows; a row closed by JustifyCenter is centred. Trailing empty rows drop.
    pub fn lines_by_id(&self, id: u32, variant: usize) -> Vec<Row> {
        let Some(raw) = self.bytes_by_id(id) else { return Vec::new() };
        let Some(&(start, end)) = variant_ranges(raw).get(variant) else { return Vec::new() };
        let mut rows = Vec::new();
        let mut cur = String::new();
        let mut i = start;
        while i < end {
            let b = raw[i];
            if is_break(b) {
                rows.push(Row { text: std::mem::take(&mut cur), center: b == rsc::JUSTIFY_CENTER });
            } else if b == rsc::FONT_PREFIX || b == rsc::POSITION_PREFIX {
                i += 1;
            } else if is_char(b) {
                cur.push(b as char);
            }
            i += 1;
        }
        if !cur.is_empty() {
            rows.push(Row { text: cur, center: false });
        }
        while rows.last().is_some_and(|r| r.text.is_empty()) {
            rows.pop();
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markup_and_tokens() {
        assert_eq!(parse_rsc_markup("a[/record]b[/center]c[/end]x"), ["a", "b\nc"]);
        assert_eq!(parse_rsc_markup("[/bogus]y[/font=2]z"), ["[/bogus]yz"]);
        let t = read_tokens(&[b'h', b'i', rsc::FONT_PREFIX, 3, rsc::POSITION_PREFIX], 0, rsc::END_OF_RECORD).unwrap();
        assert_eq!(t.len(), 3);
        assert_eq!((t[1].formatting, t[1].x, t[2].x), (rsc::FONT_PREFIX as i32, 3, 0));
        assert_eq!(read_tokens(&[], 0, 0), None);
    }
}
