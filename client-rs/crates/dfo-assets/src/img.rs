//! *.IMG files (one image each), ported from `src/formats/imgFile.js` (DFU's ImgFile.cs). Headerless files take their
//! size from an exact file-length table and are never compressed. Six files carry their own very dark palette after
//! the pixels, multiplied by 4 on read. The pixels are copied raw whatever the header's compression says, as in DFU.
//!
//! Departure from the JS: the image and any palette of its own are read at load, not on the first bitmap call, so
//! [`ImgFile::size`], [`ImgFile::is_palettized`] and [`ImgFile::palette_name`] answer what the JS answers after it.

use crate::baseimage::{alloc, read_img_file_header, set_at, subarray, DfBitmap, ImgFileHeader};
use crate::palette::DfPalette;
use crate::{FormatError, Result};

/// These three IMG files have no image data.
pub const UNSUPPORTED_IMG_FILENAMES: [&str; 3] = ["FMAP0I00.IMG", "FMAP0I01.IMG", "FMAP0I16.IMG"];

/// The IMG files with their own palette after the image data: these six and no others.
pub const PALETTIZED_FILENAMES: [&str; 6] =
    ["CHGN00I0.IMG", "DIE_00I0.IMG", "PICK02I0.IMG", "PICK03I0.IMG", "PRIS00I0.IMG", "TITL00I0.IMG"];

/// The fixed size of a headerless IMG by its exact file length; `None` when the file has a real header.
pub fn headerless_dimensions(length: usize) -> Option<(i16, i16)> {
    Some(match length {
        44 => (22, 22),
        289 => (17, 17),
        441 => (49, 9),
        512 => (32, 16),
        720 => (9, 80),
        990 => (45, 22),
        1720 => (43, 40),
        2140 => (107, 20),
        2916 => (81, 36),
        3200 => (40, 80),
        3938 => (179, 22),
        4280 => (107, 40),
        4508 => (322, 14),
        20480 => (320, 64),
        26496 => (184, 144),
        64000 | 64768 => (320, 200),
        68800 => (320, 215),
        112128 => (512, 219),
        _ => return None,
    })
}

pub struct ImgFile {
    file_name: String,
    header: ImgFileHeader,
    bitmap: DfBitmap,
    is_palettized: bool,
    /// The palette for this image: the one handed to [`ImgFile::load`], or for a palettized file that one with the
    /// file's own colours read into it.
    pub palette: DfPalette,
}

impl ImgFile {
    /// Loads and reads an IMG file. Fails where the JS `load` answers false or its first bitmap call throws.
    pub fn load(bytes: &[u8], file_name: &str, palette: Option<DfPalette>) -> Result<Self> {
        if !file_name.to_ascii_uppercase().ends_with(".IMG") {
            return Err(FormatError(format!("{file_name} is not an IMG file.")));
        }
        if UNSUPPORTED_IMG_FILENAMES.contains(&file_name) {
            return Err(FormatError(format!("{file_name} has no image data.")));
        }
        let header = match headerless_dimensions(bytes.len()) {
            None => read_img_file_header(bytes, 0)?,
            Some((width, height)) => ImgFileHeader {
                width,
                height,
                // truncated to the header's u16 (512x219 does not fit); IMG reads width * height, never this
                pixel_data_length: (width as i32 * height as i32) as u16,
                ..Default::default()
            },
        };
        let mut data = alloc(header.width as i64 * header.height as i64)?;
        let pos = header.data_position;
        let len = data.len() as i64;
        set_at(&mut data, subarray(bytes, pos, pos + len), 0)?;
        let mut palette = palette.unwrap_or_default();
        let is_palettized = PALETTIZED_FILENAMES.contains(&file_name);
        if is_palettized {
            // a palette that runs past the end leaves the old one, still multiplied, as in DFU
            palette.read_embedded(bytes, pos as usize + data.len());
            palette.multiply(4);
        }
        let bitmap = DfBitmap { width: header.width as i32, height: header.height as i32, data };
        Ok(Self { file_name: file_name.to_string(), header, bitmap, is_palettized, palette })
    }

    pub fn file_name(&self) -> &str {
        &self.file_name
    }
    pub fn header(&self) -> &ImgFileHeader {
        &self.header
    }
    pub fn is_palettized(&self) -> bool {
        self.is_palettized
    }

    /// The palette file this image is drawn with; "" for a palettized file (it has its own).
    pub fn palette_name(&self) -> &'static str {
        if self.is_palettized {
            return "";
        }
        let f = self.file_name.as_str();
        if f.starts_with("FMAP") {
            "FMAP_PAL.COL"
        } else if f.starts_with("NITE") {
            "NIGHTSKY.COL"
        } else {
            match f {
                "DANK02I0.IMG" => "DANKBMAP.COL",
                "TMAP00I0.IMG" => "MAP.PAL",
                _ => "ART_PAL.COL",
            }
        }
    }

    /// The header's `(x, y)` offset.
    pub fn image_offset(&self) -> (i16, i16) {
        (self.header.x_offset, self.header.y_offset)
    }

    /// The one bitmap (record 0, frame 0); `None` for any other.
    pub fn bitmap(&self, record: i32, frame: i32) -> Option<&DfBitmap> {
        (record == 0 && frame == 0).then_some(&self.bitmap)
    }

    /// 1 for record 0, else -1.
    pub fn frame_count(&self, record: i32) -> i32 {
        if record == 0 {
            1
        } else {
            -1
        }
    }

    /// `(width, height)` of record 0.
    pub fn size(&self, record: i32) -> (i32, i32) {
        if record == 0 {
            (self.bitmap.width, self.bitmap.height)
        } else {
            (0, 0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn headerless_and_palettized() {
        let f = ImgFile::load(&[3u8; 44], "X.IMG", None).unwrap();
        assert_eq!(f.size(0), (22, 22));
        assert_eq!(f.palette_name(), "ART_PAL.COL");
        // a header, 2x1 pixels, then 768 palette bytes
        let mut b = vec![0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 2, 0, 5, 6];
        b.extend(std::iter::repeat_n(0x11u8, 768));
        let f = ImgFile::load(&b, "TITL00I0.IMG", None).unwrap();
        assert!(f.is_palettized());
        assert_eq!(f.palette_name(), "");
        assert_eq!(f.palette.get(9), [0x44; 3]);
        assert_eq!(f.bitmap(0, 0).unwrap().data, [5, 6]);
        assert!(ImgFile::load(&[0; 5], "X.IMG", None).is_err());
        assert!(ImgFile::load(&[0; 44], "FMAP0I00.IMG", None).is_err());
    }
}
