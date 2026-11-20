//! A painting's identity off DFRandom (`src/systems/item/itemInfo.js` initPaintingInfo, paintingMacros, and
//! `src/formats/textRsc.js` dfRandPick): the item's message seeds the classic generator, the first draw picks a PAINT.DAT
//! record, and every later draw - the record's four parts, the TEXT.RSC variants, the artist - comes off the same
//! stream in the JS's order. The records and the variant counts are ARENA2's, so a `PaintSource` hands them over; this
//! module answers indices, and the text they name is the reader's to print.

use serde_json::Value;

use crate::dfrandom::DfRandom;
use crate::item::Item;
use crate::js;
use crate::namefilter::NameData;

/// `PAINTING_RECORD_COUNT`: the first draw is taken modulo this.
pub const PAINTING_RECORD_COUNT: u32 = 180;
/// `PAINTING_TEXT_BASE`: the TEXT.RSC ids the four parts count from.
pub const PAINTING_TEXT_BASE: [i64; 4] = [6100, 6200, 6300, 6400];
/// `INFO_TEXT.painting`: the info box's TEXT.RSC record.
pub const PAINTING_INFO_TEXT: i64 = 250;

/// The ARENA2 reads a painting needs.
pub trait PaintSource {
    /// PAINT.DAT's record `index` (four ten-byte slots), or `None` where the file is not loaded.
    fn record(&self, index: u32) -> Option<[u8; 40]>;
    /// How many variants TEXT.RSC record `id` holds (0 for no record).
    fn variant_count(&self, id: i64) -> usize;
}

/// `dfRandPick` over a record's variants: `rand() % count`, with no draw where the record has none. Which variant an
/// empty one steps back to is the reader's (TextProvider.cs:231).
pub fn variant_pick(rng: &mut DfRandom, src: &dyn PaintSource, id: Option<i64>) -> Option<usize> {
    let n = src.variant_count(id?);
    if n == 0 {
        return None;
    }
    usize::try_from(rng.rand()).ok().map(|r| r % n)
}

/// A painting's frozen identity (`item.paintingInfo`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaintingInfo {
    /// The CIF file ("APAINT.CIF" to "WPAINT.CIF") and its record.
    pub filename: String,
    pub file_idx: u32,
    /// The TEXT.RSC ids of the subject, adjective and two prefixes; `None` where the JS's is `NaN` (a slot that ends
    /// before its first choice).
    pub sub: Option<i64>,
    pub adj: Option<i64>,
    pub pp1: Option<i64>,
    pub pp2: Option<i64>,
    /// The info box's variant of record 250.
    pub rows: Option<usize>,
}

/// `paintingRecordPart(record, start, end)`: a slot's one choice without a draw, else a draw over the walked run.
fn record_part(rng: &mut DfRandom, record: &[u8; 40], start: usize, end: usize) -> Option<i64> {
    let mut i = start;
    while i <= end && record[i] != 0xff {
        i += 1;
    }
    if i - start == 1 {
        return Some(i64::from(record[i - 1]));
    }
    let k = rng.range_inclusive(start as i64, i as i64 - 1)?;
    usize::try_from(k)
        .ok()
        .and_then(|k| record.get(k))
        .map(|b| i64::from(*b))
}

/// `initPaintingInfo(item, ...)`: a Paintings item's identity and the generator as the walk leaves it (the macros draw
/// on from there). `None` for any other item or where the record cannot be read. The JS keeps the identity on the item;
/// the caller keeps this one and asks again only for an item that has none: a kept identity is never redrawn.
pub fn painting_info(item: &Item, src: &dyn PaintSource) -> Option<(PaintingInfo, DfRandom)> {
    if !item.in_group("Paintings") {
        return None;
    }
    let seed = match item.get("message") {
        None | Some(Value::Null) => 0,
        m => js::to_uint32(js::to_number(m)),
    };
    let mut rng = DfRandom::new(seed);
    let index = (rng.rand() as u32) % PAINTING_RECORD_COUNT;
    let mut record = src.record(index)?;
    // classic's record 70 ends its fourth slot at once; DFU writes summer, spring, afternoon and Highrock over it
    if index == 70 && record[30] == 0xff {
        record[30..34].copy_from_slice(&[3, 6, 8, 10]);
    }
    let mut part = |slot: usize| {
        record_part(&mut rng, &record, slot * 10, slot * 10 + 9)
            .map(|p| p + PAINTING_TEXT_BASE[slot])
    };
    let (sub, adj, pp1, pp2) = (part(0), part(1), part(2), part(3));
    let rows = variant_pick(&mut rng, src, Some(PAINTING_INFO_TEXT));
    let letter = char::from(b'A' + (index >> 3) as u8);
    Some((
        PaintingInfo {
            filename: format!("{letter}PAINT.CIF"),
            file_idx: index & 7,
            sub,
            adj,
            pp1,
            pp2,
            rows,
        },
        rng,
    ))
}

/// `draw(parts)`: one part, `rand() % count`; nothing (and no draw) for an empty set.
fn draw(rng: &mut DfRandom, parts: &[String]) -> String {
    if parts.is_empty() {
        return String::new();
    }
    parts[rng.rand() as usize % parts.len()].clone()
}

/// NameHelper's bank types (`BANK_TYPES`).
pub mod bank {
    pub const BRETON: usize = 0;
    pub const REDGUARD: usize = 1;
    pub const NORD: usize = 2;
    pub const IMPERIAL: usize = 7;
}

/// `fullName(type, gender)` (`src/characters/nameHelper.js`, DFU's NameHelper.FullName) off the DFRandom stream, over
/// the game's own banks: the first name, then a surname where the bank has one. `nord_suffix` is the Nord surname's
/// ending in the player's language (`nordSurnameImmutableSuffix`, "sen"). A translation pack's NameGen.txt is not read.
pub fn full_name(rng: &mut DfRandom, kind: usize, female: bool, nord_suffix: &str) -> String {
    let banks = &NameData::get().name_gen;
    let Some(b) = banks.get(kind) else {
        return String::new();
    };
    let set = |i: usize| b.get(i).map_or(&[][..], Vec::as_slice);
    let first = match kind {
        bank::REDGUARD => {
            let d_set = if female { set(4) } else { set(3) };
            let mut out = draw(rng, set(0));
            out += &draw(rng, set(1));
            out += &draw(rng, set(2));
            if female || rng.rand() % 100 < 75 {
                out += &draw(rng, d_set);
            }
            out
        }
        0..=bank::IMPERIAL => {
            let (a, c) = if female {
                (set(2), set(3))
            } else {
                (set(0), set(1))
            };
            let mut out = draw(rng, a);
            out += &draw(rng, c);
            out
        }
        _ => String::new(),
    };
    let last = match kind {
        bank::NORD => {
            let mut out = draw(rng, set(0));
            out += &draw(rng, set(1));
            out + nord_suffix
        }
        bank::REDGUARD => String::new(),
        0..=bank::IMPERIAL => {
            let mut out = draw(rng, set(4));
            out += &draw(rng, set(5));
            out
        }
        _ => String::new(),
    };
    if last.is_empty() {
        first
    } else {
        format!("{first} {last}")
    }
}

/// The painting macros' draws: each part's variant, then the artist's sex (0 or 1), name bank (0 to 7) and name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaintingMacros {
    pub sub: Option<usize>,
    pub adj: Option<usize>,
    pub pp1: Option<usize>,
    pub pp2: Option<usize>,
    pub gender: i64,
    pub bank: i64,
    pub artist: String,
}

/// `paintingMacros(info, readVariant)`: classic burns a value before each read ("Classic uses every other value"),
/// and once more before the artist, whose name (`full_name`) draws on from the same stream.
pub fn painting_macros(
    rng: &mut DfRandom,
    info: &PaintingInfo,
    src: &dyn PaintSource,
    nord_suffix: &str,
) -> PaintingMacros {
    let mut part = |id: Option<i64>| {
        rng.rand();
        variant_pick(rng, src, id)
    };
    let (sub, adj, pp1, pp2) = (
        part(info.sub),
        part(info.adj),
        part(info.pp1),
        part(info.pp2),
    );
    rng.rand();
    let gender = rng.rand() & 1;
    let bank = rng.rand() & 7;
    let artist = full_name(rng, bank as usize, gender == 1, nord_suffix);
    PaintingMacros {
        sub,
        adj,
        pp1,
        pp2,
        gender,
        bank,
        artist,
    }
}
