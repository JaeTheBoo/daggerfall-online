//! SKY##.DAT day-sky backdrops, ported from `src/formats/skyFile.js` (DFU's SkyFile.cs).
//!
//! 32 palettes at offset 0 (stride 776, the RGB data 8 bytes into each block), then 64 raw indexed frames of 512x220
//! at offset 549120, record * 32 + frame. Record 0 is the east half, record 1 the west half. Frame `n` uses palette
//! `n`. Departure: no frame or palette cache; each call reads the bytes again.

use crate::palette::DfPalette;

pub const SKY_FRAME_WIDTH: usize = 512;
pub const SKY_FRAME_HEIGHT: usize = 220;
const FRAME_DATA_LENGTH: usize = SKY_FRAME_WIDTH * SKY_FRAME_HEIGHT;
const PALETTE_DATA_POSITION: usize = 0;
const IMAGE_DATA_POSITION: usize = 549120;

#[derive(Debug, Clone, Copy)]
pub struct SkyFile<'a> {
    bytes: &'a [u8],
}

impl<'a> SkyFile<'a> {
    /// `load`: `None` where the JS answers false. The gate is the JS's own: only a name that neither starts with SKY
    /// nor ends with .DAT is refused.
    pub fn load(bytes: &'a [u8], file_name: &str) -> Option<Self> {
        let fname = file_name.to_uppercase();
        if !fname.starts_with("SKY") && !fname.ends_with(".DAT") {
            return None;
        }
        Some(Self { bytes })
    }

    /// Always 2 (east and west).
    pub fn record_count(&self) -> usize {
        2
    }

    /// Always 32 for a valid record, -1 otherwise.
    pub fn frame_count(&self, record: i32) -> i32 {
        if (0..2).contains(&record) {
            32
        } else {
            -1
        }
    }

    /// The palette of a frame (0..32), or `None` out of range. One that runs past the end of the file stays the new
    /// palette's all-red, as `readEmbedded` leaves it.
    pub fn palette(&self, frame: i32) -> Option<DfPalette> {
        if !(0..32).contains(&frame) {
            return None;
        }
        let mut p = DfPalette::new();
        p.read_embedded(self.bytes, PALETTE_DATA_POSITION + 776 * frame as usize + 8);
        Some(p)
    }

    /// A frame's indexed pixels (512x220, top row first), cut short where the file ends; empty out of range.
    pub fn bitmap(&self, record: i32, frame: i32) -> &'a [u8] {
        if !(0..=1).contains(&record) || !(0..=31).contains(&frame) {
            return &[];
        }
        let start = IMAGE_DATA_POSITION + FRAME_DATA_LENGTH * (record * 32 + frame) as usize;
        let s = start.min(self.bytes.len());
        &self.bytes[s..(start + FRAME_DATA_LENGTH).min(self.bytes.len())]
    }

    /// `getColor32`: RGBA through the frame's palette, rows bottom-up. A pixel past the end of the file is black,
    /// as the JS's clamped array stores a missing lookup. `None` for a bad frame (the JS throws); empty for a bad
    /// record with a good frame (the JS's empty bitmap).
    pub fn color32(&self, record: i32, frame: i32) -> Option<Vec<u8>> {
        let palette = self.palette(frame)?;
        if !(0..=1).contains(&record) {
            return Some(Vec::new());
        }
        let (pal, head) = (palette.buffer(), palette.header_length());
        let data = self.bitmap(record, frame);
        let (w, h) = (SKY_FRAME_WIDTH, SKY_FRAME_HEIGHT);
        let mut colors = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let dst = ((h - 1 - y) * w + x) * 4;
                if let Some(&i) = data.get(y * w + x) {
                    let o = head + i as usize * 3;
                    colors[dst..dst + 3].copy_from_slice(&pal[o..o + 3]);
                }
                colors[dst + 3] = 255;
            }
        }
        Some(colors)
    }

    /// `SKY%02d.DAT` for an index.
    pub fn index_to_file_name(sky_index: i32) -> String {
        format!("SKY{sky_index:02}.DAT")
    }
}
