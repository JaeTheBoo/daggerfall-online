//! BOOKS/BOK#####.TXT, ported from `src/formats/bookFile.js` (DFU's BookFile.cs).
//!
//! Title and author as 64-byte C strings, an 8-byte tag ("naughty" marks adult content), 88 unused bytes, a u32
//! price, three unknown u16s, a u16 page count and that many u32 page offsets. Each page is a TEXT.RSC token stream
//! ending at EndOfPage (0xF6). A BOK-named book's price is not the header's: it is DFRandom seeded with the file's
//! first four bytes, then `random_range_inclusive(300, 800)`, so every copy of a book prices the same.

use crate::cstr::read_cstring_bounded;
use crate::le::{u16_at, u32_at};
use crate::text_rsc::{read_tokens, rsc, Token};
use crate::{FormatError, Result};

const HEADER: usize = 64 + 64 + 8 + 88 + 4 + 6 + 2;

/// `messageToBookFilename`: the low byte of the message, as `BOK%05d.TXT`.
pub fn message_to_book_filename(message: i32) -> String {
    format!("BOK{:05}.TXT", message & 0xff)
}

/// The classic price: DFRandom's LCG seeded with `seed`, one draw, 300..=800.
fn classic_price(seed: u32) -> u32 {
    let next = seed.wrapping_mul(1103515245).wrapping_add(12345);
    ((next >> 16) & 0x7fff) % 501 + 300
}

#[derive(Debug, Clone)]
pub struct BookFile<'a> {
    pub title: String,
    pub author: String,
    pub is_naughty: bool,
    pub price: u32,
    pub page_count: u16,
    pub page_offsets: Vec<u32>,
    bytes: &'a [u8],
}

impl<'a> BookFile<'a> {
    /// `load(bytes, name)`. Err when the header or the page table is cut short.
    pub fn load(bytes: &'a [u8], name: &str) -> Result<Self> {
        if bytes.len() < HEADER {
            return Err(FormatError("BookFile: truncated reading the header".into()));
        }
        let page_count = u16_at(bytes, 234)?;
        let page_offsets = (0..page_count as usize)
            .map(|i| {
                u32_at(bytes, 236 + 4 * i)
                    .map_err(|_| FormatError(format!("BookFile: truncated reading page offset {i} of {page_count}")))
            })
            .collect::<Result<Vec<_>>>()?;
        let bok = name.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("BOK"));
        Ok(Self {
            title: read_cstring_bounded(bytes, 0, 64),
            author: read_cstring_bounded(bytes, 64, 64),
            is_naughty: read_cstring_bounded(bytes, 128, 8) == "naughty",
            price: if bok { classic_price(u32_at(bytes, 0)?) } else { u32_at(bytes, 224)? },
            page_count,
            page_offsets,
            bytes,
        })
    }

    /// A page's tokens up to EndOfPage. Err for a page index out of range.
    pub fn page_tokens(&self, page: usize) -> Result<Vec<Token>> {
        let at = *self.page_offsets.get(page).ok_or_else(|| FormatError("BookFile: Invalid page index.".into()))?;
        Ok(read_tokens(self.bytes, at as usize, rsc::END_OF_PAGE).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filename_and_price_law() {
        assert_eq!(message_to_book_filename(0x1ff), "BOK00255.TXT");
        // srand(1); rand() is 16838 in the classic LCG.
        assert_eq!(classic_price(1), 16838 % 501 + 300);
    }
}
