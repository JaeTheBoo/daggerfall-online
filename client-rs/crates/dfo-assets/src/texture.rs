//! TEXTURE.### archives, ported from `src/formats/textureFile.js` (DFU's TextureFile.cs). Each archive holds records;
//! a record holds one or more frames of one size. TEXTURE.000 and .001 are solid 32x32 colour swatches.
//!
//! Departures from the JS: frames decode on each [`TextureFile::bitmap`] call instead of into a cache. Where the JS
//! would loop forever (a transparent-run frame whose data ends before its rows are full) this fails instead.
//! As in the JS, the caller hands in the palette (always ART_PAL.COL, [`TextureFile::palette_name`]).

use crate::baseimage::{
    alloc, byte, i16_at, i32_at, put, set_at, subarray, u16_at, u32_at, DfBitmap, IMAGE_RLE, RECORD_RLE,
};
use crate::cstr::read_cstring_scan;
use crate::palette::DfPalette;
use crate::{FormatError, Result};

const SOLID_SIZE: i32 = 32;
const ROW_ENCODING_RLE: u16 = 0x8000;

/// These three archives have no image data.
pub const UNSUPPORTED_FILENAMES: [&str; 3] = ["TEXTURE.215", "TEXTURE.217", "TEXTURE.436"];
/// TEXTURE.511 is the last archive Daggerfall ships.
pub const LAST_CLASSIC_TEXTURE_ARCHIVE: u32 = 511;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolidType {
    None = 0,
    /// TEXTURE.000: colour index = record.
    SolidColoursA = 1,
    /// TEXTURE.001: colour index = 128 + record.
    SolidColoursB = 2,
}

/// One record's header (offsets from the record's own position).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureRecord {
    pub position: i64,
    pub offset_x: i16,
    pub offset_y: i16,
    pub width: i32,
    pub height: i32,
    pub compression: i16,
    pub record_size: u32,
    pub data_offset: u32,
    pub is_normal: bool,
    pub frame_count: u16,
    pub unknown1: i16,
    pub scale_x: i16,
    pub scale_y: i16,
}

pub struct TextureFile<'a> {
    bytes: &'a [u8],
    file_name: String,
    solid_type: SolidType,
    record_count: i16,
    description: String,
    records: Vec<TextureRecord>,
    /// The archive number from the file name, if it has one (`archive`, for the billboard scale).
    pub archive: Option<u32>,
    pub palette: DfPalette,
}

/// TEXTURE.### from an archive number.
pub fn tex_name(archive: u32) -> String {
    format!("TEXTURE.{archive:03}")
}

/// Ghost (273), Wraith (278) and Lysandus (473) use the spectral remap.
pub fn is_spectral_archive(archive: u32) -> bool {
    matches!(archive, 273 | 278 | 473)
}

/// TextureReader.IsEmissive (src/world/emissiveTextures.js): the records that light themselves. Their emission map is
/// their own albedo (the auto-emissive arm), except the spectral archives (their own map, see
/// `baseimage::get_spectral_emission_colors32`) and the Mantellan Crux fire walls (356, GetFireWallColors32).
pub fn is_emissive(archive: u32, record: u32) -> bool {
    let all = |n: u32| record < n;
    match archive {
        87 => record == 0,
        101 => matches!(record, 2 | 3 | 5 | 6 | 7 | 8 | 9 | 11 | 12),
        190 => matches!(record, 3..=5),
        200 => matches!(record, 7..=10),
        202 | 405 => record == 2,
        208 => record == 2,
        210 => all(30) && !matches!(record, 7 | 10 | 12),
        253 => matches!(record, 10 | 17 | 18 | 19 | 22 | 41 | 48 | 49 | 50 | 51 | 52 | 75 | 77),
        273 | 278 | 473 => all(15),
        280 | 281 | 290 => all(20),
        356 => matches!(record, 0 | 2 | 3),
        375..=379 => all(2),
        380 | 434 => record == 3,
        400 => matches!(record, 2 | 3),
        _ => false,
    }
}

/// JavaScript's `String.prototype.trim` over latin1 text (U+0085 is not whitespace there, unlike in Rust).
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c| matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}'))
}

impl<'a> TextureFile<'a> {
    /// Loads an archive. `file_name` (e.g. "TEXTURE.017") drives the solid types and the unsupported files, as DFU's
    /// path checks do. Fails where the JS `load` answers false.
    pub fn load(bytes: &'a [u8], file_name: &str, palette: Option<DfPalette>) -> Result<Self> {
        let rest =
            file_name.get(8..).filter(|_| file_name.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("TEXTURE.")));
        let Some(rest) = rest else {
            return Err(FormatError(format!("{file_name} is not a TEXTURE file.")));
        };
        if UNSUPPORTED_FILENAMES.contains(&file_name) {
            return Err(FormatError(format!("{file_name} has no image data.")));
        }
        let solid_type = match file_name {
            "TEXTURE.000" => SolidType::SolidColoursA,
            "TEXTURE.001" => SolidType::SolidColoursB,
            _ => SolidType::None,
        };
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let mut t = Self {
            bytes,
            file_name: file_name.to_string(),
            solid_type,
            record_count: 0,
            description: String::new(),
            records: Vec::new(),
            archive: rest[..digits].parse().ok(),
            palette: palette.unwrap_or_default(),
        };
        t.record_count = i16_at(bytes, 0)?;
        t.description = js_trim(&read_cstring_scan(bytes, 2)).to_string();
        // Record headers start at 26, 20 bytes each; only the record position is used.
        let mut positions = Vec::new();
        for r in 0..t.record_count.max(0) as i64 {
            let pos = 26 + r * 20;
            i16_at(bytes, pos)?;
            positions.push(i32_at(bytes, pos + 2)? as i64);
            i16_at(bytes, pos + 6)?;
            i32_at(bytes, pos + 8)?;
        }
        for pos in positions {
            let mut rec = TextureRecord {
                position: pos,
                offset_x: i16_at(bytes, pos)?,
                offset_y: i16_at(bytes, pos + 2)?,
                width: i16_at(bytes, pos + 4)? as i32,
                height: i16_at(bytes, pos + 6)? as i32,
                compression: i16_at(bytes, pos + 8)?,
                record_size: u32_at(bytes, pos + 10)?,
                data_offset: u32_at(bytes, pos + 14)?,
                is_normal: i16_at(bytes, pos + 18)? != 0,
                frame_count: u16_at(bytes, pos + 20)?,
                unknown1: i16_at(bytes, pos + 22)?,
                scale_x: i16_at(bytes, pos + 24)?,
                scale_y: i16_at(bytes, pos + 26)?,
            };
            if solid_type != SolidType::None {
                rec.width = SOLID_SIZE;
                rec.height = SOLID_SIZE;
            }
            t.records.push(rec);
        }
        Ok(t)
    }

    pub fn file_name(&self) -> &str {
        &self.file_name
    }
    pub fn description(&self) -> &str {
        &self.description
    }
    /// Always ART_PAL.COL for texture archives.
    pub fn palette_name(&self) -> &'static str {
        "ART_PAL.COL"
    }
    /// The header's count, which may be negative in a broken file (then there are no records).
    pub fn record_count(&self) -> i32 {
        self.record_count as i32
    }
    pub fn solid_type(&self) -> SolidType {
        self.solid_type
    }
    pub fn records(&self) -> &[TextureRecord] {
        &self.records
    }

    fn record(&self, record: i32) -> Option<&TextureRecord> {
        usize::try_from(record).ok().and_then(|r| self.records.get(r))
    }

    /// Frames in a record, or -1 for a bad record.
    pub fn frame_count(&self, record: i32) -> i32 {
        match self.record(record) {
            None => -1,
            Some(_) if self.solid_type != SolidType::None => 1,
            Some(r) => r.frame_count as i32,
        }
    }

    /// `(width, height)` of a record; (0, 0) for a bad one.
    pub fn size(&self, record: i32) -> (i32, i32) {
        self.record(record).map_or((0, 0), |r| (r.width, r.height))
    }

    /// The record's scale in 1/256ths of its pixel size, as `(width, height)`.
    pub fn scale(&self, record: i32) -> (i16, i16) {
        self.record(record).map_or((0, 0), |r| (r.scale_x, r.scale_y))
    }

    /// The record's offset as `(x, y)`.
    pub fn offset(&self, record: i32) -> (i16, i16) {
        self.record(record).map_or((0, 0), |r| (r.offset_x, r.offset_y))
    }

    /// One frame's indexed pixels. `Ok(None)` where the JS answers an empty bitmap; `Err` where it throws.
    pub fn bitmap(&self, record: i32, frame: i32) -> Result<Option<DfBitmap>> {
        if frame < 0 || frame >= self.frame_count(record) {
            return Ok(None);
        }
        let rec = &self.records[record as usize];
        if self.solid_type != SolidType::None {
            let index = if self.solid_type == SolidType::SolidColoursA { record } else { 128 + record } as u8;
            return Ok(Some(DfBitmap { width: SOLID_SIZE, height: SOLID_SIZE, data: vec![index; 32 * 32] }));
        }
        let data = match rec.compression as u16 {
            RECORD_RLE | IMAGE_RLE => self.read_rle(rec, frame as i64)?,
            _ => match self.read_image(rec, frame as i64)? {
                Some(d) => d,
                None => return Ok(None),
            },
        };
        Ok(Some(DfBitmap { width: rec.width, height: rec.height, data }))
    }

    /// An uncompressed record: one frame on a 256-byte row stride, or the multi-frame transparent-run codec.
    fn read_image(&self, rec: &TextureRecord, frame: i64) -> Result<Option<Vec<u8>>> {
        let b = self.bytes;
        let (w, h) = (rec.width as i64, rec.height as i64);
        let mut data = alloc(w * h)?;
        let position = rec.position + rec.data_offset as i64;
        if rec.frame_count == 1 {
            for y in 0..h {
                let src = position + y * 256;
                set_at(&mut data, subarray(b, src, src + w), y * w)?;
            }
        } else if rec.frame_count > 1 {
            let mut src = position + i32_at(b, position + frame * 4)? as i64;
            let cx = i16_at(b, src)? as i64;
            let cy = i16_at(b, src + 2)? as i64;
            src += 4;
            let mut dst = 0i64;
            for _ in 0..cy {
                let mut x = 0i64;
                while x < cx {
                    let x0 = x;
                    // transparent bytes, then image bytes; an undefined count is NaN in the JS and writes nothing
                    if let Some(n) = byte(b, src) {
                        for _ in 0..n {
                            put(&mut data, dst, 0);
                            dst += 1;
                        }
                        x += n as i64;
                    }
                    src += 1;
                    if let Some(n) = byte(b, src) {
                        src += 1;
                        for _ in 0..n {
                            put(&mut data, dst, byte(b, src).unwrap_or(0));
                            dst += 1;
                            src += 1;
                        }
                        x += n as i64;
                    } else {
                        src += 1;
                    }
                    if x == x0 && src >= b.len() as i64 {
                        return Err(FormatError(format!("{}: frame data ends before its rows do.", self.file_name)));
                    }
                }
            }
        } else {
            return Ok(None);
        }
        Ok(Some(data))
    }

    /// A RecordRle/ImageRle record: per-row headers, each row RLE-coded or copied.
    fn read_rle(&self, rec: &TextureRecord, frame: i64) -> Result<Vec<u8>> {
        let b = self.bytes;
        let (w, h) = (rec.width as i64, rec.height as i64);
        let mut data = alloc(w * h)?;
        let mut position = rec.position + rec.data_offset as i64 + h * frame * 4;
        let mut rows = Vec::new();
        for _ in 0..h {
            rows.push((i16_at(b, position)?, u16_at(b, position + 2)?));
            position += 4;
        }
        let mut dst = 0i64;
        for (row_offset, encoding) in rows {
            let mut src = rec.position + row_offset as i64;
            if encoding == ROW_ENCODING_RLE {
                let row_width = u16_at(b, src)? as i64;
                src += 2;
                let mut row_pos = 0i64;
                loop {
                    let probe = i16_at(b, src)? as i64;
                    src += 2;
                    if probe < 0 {
                        let pixel = byte(b, src).unwrap_or(0);
                        src += 1;
                        for _ in 0..-probe {
                            put(&mut data, dst, pixel);
                            dst += 1;
                        }
                        row_pos += -probe;
                    } else if probe > 0 {
                        set_at(&mut data, subarray(b, src, src + probe), dst)?;
                        src += probe;
                        dst += probe;
                        row_pos += probe;
                    }
                    if row_pos >= row_width {
                        break;
                    }
                }
            } else {
                set_at(&mut data, subarray(b, src, src + w), dst)?;
                dst += w;
            }
        }
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_gates() {
        assert_eq!(tex_name(17), "TEXTURE.017");
        assert!(is_spectral_archive(278));
        assert!(TextureFile::load(&[0; 64], "TEXTURE.215", None).is_err());
        assert!(TextureFile::load(&[0; 64], "IMG.000", None).is_err());
        assert!(TextureFile::load(&[1], "TEXTURE.017", None).is_err()); // header read past the end
    }
    #[test]
    fn solid_archive_colours_by_record() {
        // one record header at 26 pointing at a 28-byte record at 46
        let mut b = vec![0u8; 74];
        b[0] = 1;
        b[28..32].copy_from_slice(&46i32.to_le_bytes());
        let t = TextureFile::load(&b, "TEXTURE.001", None).unwrap();
        assert_eq!(t.size(0), (32, 32));
        assert_eq!(t.frame_count(0), 1);
        assert_eq!(t.bitmap(0, 0).unwrap().unwrap().data[5], 128);
        assert_eq!(t.bitmap(1, 0).unwrap(), None);
    }
}
