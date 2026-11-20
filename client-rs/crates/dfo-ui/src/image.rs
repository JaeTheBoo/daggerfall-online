//! Classic UI art as RGBA for upload, ported from `bitmapToColor32` (`src/formats/color32Order.js`): top row first,
//! palette index 0 transparent (the box corners), every other index opaque. IMG and CIF bitmaps come from the
//! dfo-assets readers.

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;

/// A picture ready for [`crate::gpu::UiRenderer::upload`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// `bitmapToColor32(bmp, palette, alphaIndex)`; `None` keeps every pixel opaque (the JS's -1).
pub fn bitmap_rgba(bmp: &DfBitmap, palette: &DfPalette, alpha_index: Option<u8>) -> UiImage {
    let (w, h) = (bmp.width.max(0) as usize, bmp.height.max(0) as usize);
    let mut rgba = vec![0u8; w * h * 4];
    for (i, &idx) in bmp.data.iter().enumerate().take(w * h) {
        if Some(idx) != alpha_index {
            let [r, g, b] = palette.get(idx);
            rgba[i * 4..i * 4 + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    UiImage { width: w as u32, height: h as u32, rgba }
}

/// An IMG file's picture as the HUD and the native panels load it: the file's own palette, index 0 transparent.
pub fn img_rgba(img: &ImgFile) -> Option<UiImage> {
    img.bitmap(0, 0).map(|b| bitmap_rgba(b, &img.palette, Some(0)))
}
