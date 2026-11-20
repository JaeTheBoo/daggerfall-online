//! BSS (src/formats/bssFile.js, DFU API/BssFile.cs): a ten-byte header of five signed 16-bit fields, then
//! `frame_count` raw frames of width x height ART_PAL.COL indexes back to back. Only the compass uses it
//! (CMPA00I0..CMPA02I0, 32 frames each, at three frame sizes), so the size always comes from the header.

use crate::baseimage::DfBitmap;

pub const BSS_HEADER_BYTES: usize = 10;
pub const BSS_PALETTE: &str = "ART_PAL.COL";

#[derive(Clone, Debug, PartialEq)]
pub struct BssFile {
    /// Classic's screen position for the needle; DFU's HUD places the compass itself and reads neither.
    pub x_pos: i16,
    pub y_pos: i16,
    pub width: i16,
    pub height: i16,
    pub frames: Vec<DfBitmap>,
}

impl BssFile {
    /// None when the name does not end in .BSS (any case), the header is short, or a size is negative. A
    /// truncated body loads, its trailing frames short, as DFU's BinaryReader hands them back.
    pub fn load(bytes: &[u8], file_name: &str) -> Option<BssFile> {
        if !file_name.to_ascii_uppercase().ends_with(".BSS") || bytes.len() < BSS_HEADER_BYTES {
            return None;
        }
        let at = |i: usize| i16::from_le_bytes([bytes[i], bytes[i + 1]]);
        let (x_pos, y_pos, width, height, count) = (at(0), at(2), at(4), at(6), at(8));
        let stride = i32::from(width) * i32::from(height);
        if count < 0 || stride < 0 {
            return None;
        }
        let stride = stride as usize;
        let frames = (0..count as usize)
            .map(|i| {
                let pos = (BSS_HEADER_BYTES + i * stride).min(bytes.len());
                let end = (pos + stride).min(bytes.len());
                DfBitmap { width: i32::from(width), height: i32::from(height), data: bytes[pos..end].to_vec() }
            })
            .collect();
        Some(BssFile { x_pos, y_pos, width, height, frames })
    }

    /// GetDFBitmap: the one record's frame, None past the end.
    pub fn bitmap(&self, record: i32, frame: usize) -> Option<&DfBitmap> {
        if record != 0 {
            return None;
        }
        self.frames.get(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_frames_and_truncation() {
        let mut b = vec![16, 1, 157, 0, 2, 0, 2, 0, 3, 0];
        b.extend([1, 2, 3, 4, 5, 6, 7]);
        let f = BssFile::load(&b, "cmpa00i0.bss").unwrap();
        assert_eq!((f.x_pos, f.y_pos, f.width, f.height), (272, 157, 2, 2));
        let data: Vec<&[u8]> = f.frames.iter().map(|d| d.data.as_slice()).collect();
        assert_eq!(data, [&[1u8, 2, 3, 4][..], &[5, 6, 7], &[]]);
        assert!(BssFile::load(&b, "x.img").is_none());
        assert!(BssFile::load(&b[..9], "x.bss").is_none());
        b[9] = 0x80;
        assert!(BssFile::load(&b, "x.bss").is_none(), "negative count");
    }

    #[test]
    fn the_three_compasses() {
        let Some(dir) = crate::arena2_path() else { return };
        for (name, w, h) in [("CMPA00I0.BSS", 48, 40), ("CMPA01I0.BSS", 34, 28), ("CMPA02I0.BSS", 30, 25)] {
            let bytes = std::fs::read(dir.join(name)).unwrap();
            let f = BssFile::load(&bytes, name).unwrap();
            assert_eq!((f.width, f.height, f.frames.len()), (w, h, 32), "{name}");
            assert_eq!(bytes.len(), BSS_HEADER_BYTES + 32 * (w * h) as usize, "{name}");
        }
    }
}
