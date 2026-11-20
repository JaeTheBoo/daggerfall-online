//! IMAGE.RAW (src/formats/save/saveImageFile.js, DFU API/Save/SaveImage.cs): the classic save's 80x50 screenshot,
//! a headerless raw of ART_PAL.COL indexes. The bitmap is the file's bytes as they are (a short or long file passes
//! through); the size answers 80x50 regardless.

use crate::baseimage::DfBitmap;

pub const SAVE_IMAGE_FILENAME: &str = "IMAGE.RAW";
pub const SAVE_IMAGE_PALETTE: &str = "ART_PAL.COL";
pub const SAVE_IMAGE_WIDTH: i32 = 80;
pub const SAVE_IMAGE_HEIGHT: i32 = 50;

/// The one bitmap, or None when the name is not IMAGE.RAW (any case) or the file is empty.
pub fn save_image(bytes: &[u8], file_name: &str) -> Option<DfBitmap> {
    if !file_name.eq_ignore_ascii_case(SAVE_IMAGE_FILENAME) || bytes.is_empty() {
        return None;
    }
    Some(DfBitmap { width: SAVE_IMAGE_WIDTH, height: SAVE_IMAGE_HEIGHT, data: bytes.to_vec() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bytes_pass_through() {
        let b = save_image(&[1, 2, 3], "image.raw").unwrap();
        assert_eq!((b.width, b.height, b.data), (80, 50, vec![1, 2, 3]));
        assert!(save_image(&[1], "IMAGE.IMG").is_none());
        assert!(save_image(&[], "IMAGE.RAW").is_none());
    }
}
