//! *.GFX scrolling parchment (SCRL00I0.GFX, SCRL01I0.GFX), ported from `src/formats/gfxFile.js` (DFU's GfxFile.cs).
//!
//! A 14-byte header (frame count, width, height, pixel data length, two unknowns), a row table of `height *
//! frameCount` entries `{offset u16 from the file start, encoding u16}`, then rows: 0x8000 rows use the texture RLE
//! (a u16 row width, then i16 probes: negative = a run of `-probe` copies of the next byte, positive = that many raw
//! bytes); other rows are `width` raw bytes.

use crate::le::{i16_at, u16_at};
use crate::{FormatError, Result};

const IS_RLE_ENCODED: u16 = 0x8000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GfxFrame {
    pub width: i32,
    pub height: i32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GfxFile {
    pub frame_count: i16,
    pub width: i16,
    pub height: i16,
    pub pixel_data_length: i16,
    pub frames: Vec<GfxFrame>,
}

/// `Uint8Array.set(src, at)`: the whole source fits or it is a RangeError.
fn set(data: &mut [u8], src: &[u8], at: i64) -> Result<()> {
    usize::try_from(at)
        .ok()
        .and_then(|at| data.get_mut(at..at + src.len()))
        .ok_or_else(|| FormatError("GfxFile: offset is out of bounds".into()))?
        .copy_from_slice(src);
    Ok(())
}

impl GfxFile {
    /// `load`: `Ok(None)` for a name not ending .GFX (the JS answers false), Err where the JS throws.
    pub fn load(bytes: &[u8], file_name: &str) -> Result<Option<Self>> {
        if !file_name.to_uppercase().ends_with(".GFX") {
            return Ok(None);
        }
        let frame_count = i16_at(bytes, 0)?;
        let width = i16_at(bytes, 2)?;
        let height = i16_at(bytes, 4)?;
        let pixel_data_length = i16_at(bytes, 6)?;
        let row_count = usize::try_from(height as i32 * frame_count as i32)
            .map_err(|_| FormatError("GfxFile: Invalid array length".into()))?;
        // The JS reads the table entry by entry and throws at the first past the end: check it whole up front.
        if row_count > 0 && 14 + 4 * row_count > bytes.len() {
            return Err(FormatError("GfxFile: the row table runs past the end of the file".into()));
        }
        let rows: Vec<(usize, bool)> = (0..row_count)
            .map(|i| {
                (u16_at(bytes, 14 + 4 * i).unwrap() as usize, u16_at(bytes, 16 + 4 * i).unwrap() == IS_RLE_ENCODED)
            })
            .collect();
        // A short read past the file is undefined in the JS, stored as 0; a single write outside the frame is dropped.
        let byte = |p: usize| bytes.get(p).copied().unwrap_or(0);
        let mut frames = Vec::new();
        for frame in 0..frame_count.max(0) as usize {
            let len = usize::try_from(pixel_data_length)
                .map_err(|_| FormatError("GfxFile: Invalid typed array length".into()))?;
            let mut data = vec![0u8; len];
            let mut dst = 0i64;
            for row_index in 0..height.max(0) as usize {
                let (mut p, rle) = rows[height as usize * frame + row_index];
                if rle {
                    let mut row_pos = 0i32;
                    let row_width = u16_at(bytes, p)? as i32;
                    p += 2;
                    loop {
                        let probe = i16_at(bytes, p)?;
                        p += 2;
                        if probe < 0 {
                            let pixel = byte(p);
                            p += 1;
                            for _ in 0..-(probe as i32) {
                                if let Some(d) = usize::try_from(dst).ok().and_then(|i| data.get_mut(i)) {
                                    *d = pixel;
                                }
                                dst += 1;
                                row_pos += 1;
                            }
                        } else if probe > 0 {
                            let n = probe as usize;
                            set(&mut data, &bytes[p.min(bytes.len())..(p + n).min(bytes.len())], dst)?;
                            dst += n as i64;
                            p += n;
                            row_pos += probe as i32;
                        }
                        if row_pos >= row_width {
                            break;
                        }
                    }
                } else {
                    // A negative width reads nothing and moves the write position back, as in the JS.
                    let w = width.max(0) as usize;
                    set(&mut data, &bytes[p.min(bytes.len())..(p + w).min(bytes.len())], dst)?;
                    dst += width as i64;
                }
            }
            frames.push(GfxFrame { width: width as i32, height: height as i32, data });
        }
        Ok(Some(Self { frame_count, width, height, pixel_data_length, frames }))
    }

    /// `getDFBitmap`: record 0 only.
    pub fn bitmap(&self, record: i32, frame: usize) -> Option<&GfxFrame> {
        if record == 0 {
            self.frames.get(frame)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crafted_headers_fail_like_the_js() {
        // A huge row table on a tiny file is refused before anything is allocated.
        assert!(GfxFile::load(&[0xff, 0x7f, 0, 0, 0xff, 0x7f, 0, 0], "A.GFX").is_err());
        // A negative row count is the JS's invalid array length.
        assert!(GfxFile::load(&[1, 0, 0, 0, 0xff, 0xff, 0, 0], "A.GFX").is_err());
        // No frames: a negative pixel data length is never allocated.
        let f = GfxFile::load(&[0, 0, 0, 0, 0, 0, 0xff, 0xff], "A.GFX").unwrap().unwrap();
        assert!(f.frames.is_empty());
        assert!(GfxFile::load(&[], "A.IMG").unwrap().is_none());
    }
}
