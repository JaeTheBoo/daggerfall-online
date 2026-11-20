//! Classic UI art as RGBA for upload, ported from `bitmapToColor32` (`src/formats/color32Order.js`): top row first,
//! palette index 0 transparent (the box corners), every other index opaque. IMG and CIF bitmaps come from the
//! dfo-assets readers.

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;

use crate::hud::Art;
use crate::TexId;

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

/// `loadImg`: an IMG by name as an uploaded [`Art`] at its classic size. `upload` hands the picture to the GPU
/// ([`crate::gpu::UiRenderer::upload`]); tests pass a counter. A palettized IMG (TITL00I0, PICK03I0) reads its own
/// colours into a copy of `palette`, never into the shared one.
pub fn load_img_art(
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    palette: &DfPalette,
    name: &str,
    upload: &mut dyn FnMut(&UiImage) -> TexId,
) -> Result<Art, String> {
    let bytes = read(name).ok_or_else(|| format!("{name} is missing"))?;
    let img = ImgFile::load(&bytes, name, Some(palette.clone())).map_err(|e| format!("{name}: {e}"))?;
    let pic = img_rgba(&img).filter(|p| p.width > 0 && p.height > 0).ok_or_else(|| format!("{name} has no picture"))?;
    Ok(Art { tex: upload(&pic), w: pic.width as f64, h: pic.height as f64 })
}

/// Every record of a CIF or RCI (frame 0) as uploaded [`Art`], index 0 transparent: SPOP.RCI's nine slices,
/// BUTTONS.RCI's buttons.
pub fn load_cif_arts(
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    palette: &DfPalette,
    name: &str,
    upload: &mut dyn FnMut(&UiImage) -> TexId,
) -> Result<Vec<Art>, String> {
    let bytes = read(name).ok_or_else(|| format!("{name} is missing"))?;
    let cif = CifRciFile::load(&bytes, name, Some(palette.clone())).map_err(|e| format!("{name}: {e}"))?;
    (0..cif.record_count() as i32)
        .map(|r| {
            let bmp = cif.bitmap(r, 0).map_err(|e| format!("{name} #{r}: {e}"))?.unwrap_or_default();
            let pic = bitmap_rgba(&bmp, &cif.palette, Some(0));
            Ok(Art { tex: upload(&pic), w: pic.width as f64, h: pic.height as f64 })
        })
        .collect()
}
