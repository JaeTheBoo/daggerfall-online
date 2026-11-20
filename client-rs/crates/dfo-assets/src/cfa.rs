//! *.CFA files, ported from `src/formats/cfaFile.js` (DFU's CfaFile.cs): one record of N same-size frames, RLE-packed
//! end to end (the horse and the cart the player rides, the moons). The RLE length is counted in COMPRESSED widths,
//! `width_compressed * height * frame_count`, while the decoded image is `width_uncompressed` wide.

use crate::baseimage::{alloc, i16_at, read_rle_data, subarray, DfBitmap};
use crate::palette::DfPalette;
use crate::{FormatError, Result};

pub const CFA_HEADER_SIZE: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfaHeader {
    pub width_uncompressed: i16,
    pub height: i16,
    pub width_compressed: i16,
    pub unknown1: i16,
    pub unknown2: i16,
    pub bits_per_pixel: u8,
    pub frame_count: u8,
    pub header_size: i16,
}

pub struct CfaFile {
    pub header: CfaHeader,
    /// Every frame's pixels, one after another.
    pub image_data: Vec<u8>,
    pub palette: DfPalette,
}

impl CfaFile {
    /// Reads the header and decodes every frame. Fails where the JS `load` throws.
    pub fn load(bytes: &[u8], palette: Option<DfPalette>) -> Result<Self> {
        if bytes.len() < CFA_HEADER_SIZE {
            return Err(FormatError("CFA file is too short for its header.".into()));
        }
        let header = CfaHeader {
            width_uncompressed: i16_at(bytes, 0)?,
            height: i16_at(bytes, 2)?,
            width_compressed: i16_at(bytes, 4)?,
            unknown1: i16_at(bytes, 6)?,
            unknown2: i16_at(bytes, 8)?,
            bits_per_pixel: bytes[10],
            frame_count: bytes[11],
            header_size: i16_at(bytes, 12)?,
        };
        let (h, n) = (header.height as i64, header.frame_count as i64);
        let mut image_data = alloc(header.width_uncompressed as i64 * h * n)?;
        read_rle_data(bytes, header.header_size as i64, header.width_compressed as i64 * h * n, &mut image_data, 0);
        Ok(Self { header, image_data, palette: palette.unwrap_or_default() })
    }

    /// Always 1.
    pub fn record_count(&self) -> i32 {
        1
    }

    /// Frames in record 0, else -1.
    pub fn frame_count(&self, record: i32) -> i32 {
        if record == 0 {
            self.header.frame_count as i32
        } else {
            -1
        }
    }

    /// `(width, height)` of record 0 (the uncompressed width).
    pub fn size(&self, record: i32) -> (i32, i32) {
        if record == 0 {
            (self.header.width_uncompressed as i32, self.header.height as i32)
        } else {
            (0, 0)
        }
    }

    /// One frame: its slice of the flat buffer. `None` for a bad record or frame.
    pub fn bitmap(&self, record: i32, frame: i32) -> Option<DfBitmap> {
        if record != 0 || frame < 0 || frame >= self.frame_count(record) {
            return None;
        }
        let (w, h) = self.size(0);
        let size = w as i64 * h as i64;
        let offset = size * frame as i64;
        Some(DfBitmap { width: w, height: h, data: subarray(&self.image_data, offset, offset + size).to_vec() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_frames_from_one_run() {
        // 2x1, compressed width 2, 2 frames: one run of 4 bytes of 7, then frame 1 is its second half
        let b = [2, 0, 1, 0, 2, 0, 0, 0, 0, 0, 8, 2, 14, 0, 0x83, 7];
        let f = CfaFile::load(&b, None).unwrap();
        assert_eq!(f.frame_count(0), 2);
        assert_eq!(f.bitmap(0, 1).unwrap().data, [7, 7]);
        assert_eq!(f.bitmap(0, 2), None);
        assert!(CfaFile::load(&b[..13], None).is_err());
    }
}
