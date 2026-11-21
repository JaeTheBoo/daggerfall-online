//! Pictures from the game's bitmaps (`src/ui/bitmapCanvas.js`) and the character's face (`src/ui/facePortrait.js`).
//!
//! [`bitmap_picture`] is a palettised bitmap as RGBA with index 0 cut out, scaled by whole pixels; [`color32_picture`]
//! turns a bottom-up Color32 picture top row first; [`fit_picture`] trims a picture to what it draws and fits it to
//! a box by the icon fit law (dfo-ui's `itemicon`). [`face_pictures`] reads the ten classic faces of a race's FACE
//! CIF (`races.raceArt(race, gender).heads`, the host's to name). The Morrowind heads drawn by the portrait renderer
//! (src/characters/headPortraits.js) are not here: where the JS has one, it stands in for the classic face. Their box, the fit of a
//! head in a well ([`head_fit`]) and a live character's head key ([`player_head_key`]) are.

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::palette::DfPalette;
use dfo_ui::image::{bitmap_rgba, UiImage};
use dfo_ui::itemicon::{fit_icon, ICON_CAP};

/// `FACES_PER_RACE` (src/systems/races.js): the records in each FACE*.CIF.
pub const FACES_PER_RACE: usize = 10;
/// `TRIM_ALPHA`: a pixel this faint or fainter is trimmed off the edge.
pub const TRIM_ALPHA: u8 = 8;

/// A picture `scale` times its size, nearest neighbour.
pub fn scale_nearest(img: &UiImage, scale: u32) -> UiImage {
    if scale <= 1 {
        return img.clone();
    }
    let (w, h) = (img.width * scale, img.height * scale);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let s = (((y / scale) * img.width + x / scale) * 4) as usize;
            let d = ((y * w + x) * 4) as usize;
            rgba[d..d + 4].copy_from_slice(&img.rgba[s..s + 4]);
        }
    }
    UiImage { width: w, height: h, rgba }
}

/// `bitmapCanvas(bmp, palette, { scale })`: `None` for an empty bitmap.
pub fn bitmap_picture(bmp: &DfBitmap, palette: &DfPalette, scale: u32) -> Option<UiImage> {
    if bmp.data.is_empty() {
        return None;
    }
    Some(scale_nearest(&bitmap_rgba(bmp, palette, Some(0)), scale))
}

/// `color32Canvas(image, { scale })`: the rows of a bottom-up Color32 picture flipped top row first.
pub fn color32_picture(width: u32, height: u32, colors: &[u8], scale: u32) -> Option<UiImage> {
    let row = (width * 4) as usize;
    if width == 0 || height == 0 || colors.len() < row * height as usize {
        return None;
    }
    let mut rgba = vec![0u8; row * height as usize];
    for y in 0..height as usize {
        let from = (height as usize - 1 - y) * row;
        rgba[y * row..(y + 1) * row].copy_from_slice(&colors[from..from + row]);
    }
    Some(scale_nearest(&UiImage { width, height, rgba }, scale))
}

/// A fitted picture and the CSS size it is drawn at.
#[derive(Debug, Clone, PartialEq)]
pub struct Fitted {
    pub picture: UiImage,
    pub css_w: f64,
    pub css_h: f64,
    pub smooth: bool,
}

fn box_down(img: &UiImage, w: u32, h: u32) -> UiImage {
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let (kx, ky) = (img.width as f64 / w as f64, img.height as f64 / h as f64);
    for y in 0..h {
        for x in 0..w {
            let (x0, x1) = ((x as f64 * kx) as u32, (((x + 1) as f64 * kx).ceil() as u32).min(img.width));
            let (y0, y1) = ((y as f64 * ky) as u32, (((y + 1) as f64 * ky).ceil() as u32).min(img.height));
            let mut acc = [0f64; 4];
            let mut n = 0.0;
            for sy in y0..y1.max(y0 + 1) {
                for sx in x0..x1.max(x0 + 1) {
                    let i = ((sy.min(img.height - 1) * img.width + sx.min(img.width - 1)) * 4) as usize;
                    let a = img.rgba[i + 3] as f64;
                    for (k, v) in acc.iter_mut().enumerate().take(3) {
                        *v += img.rgba[i + k] as f64 * a;
                    }
                    acc[3] += a;
                    n += 1.0;
                }
            }
            let d = ((y * w + x) * 4) as usize;
            if acc[3] > 0.0 {
                for k in 0..3 {
                    rgba[d + k] = (acc[k] / acc[3]).round() as u8;
                }
                rgba[d + 3] = (acc[3] / n).round() as u8;
            }
        }
    }
    UiImage { width: w, height: h, rgba }
}

/// `fitCanvas(src, { box, dpr, cap, trim, snap })`. Departure (shortcut): the smooth path is one box filter to the
/// fitted size, not the JS's halvings and high-quality resample; upgrade if a fitted icon reads soft.
pub fn fit_picture(src: &UiImage, bx: f64, dpr: f64, trim: bool, snap: bool) -> Option<Fitted> {
    let (w, h) = (src.width, src.height);
    if w == 0 || h == 0 {
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (0, 0, w - 1, h - 1);
    if trim {
        let (mut a, mut b, mut c, mut d, mut any) = (w, h, 0, 0, false);
        for y in 0..h {
            for x in 0..w {
                if src.rgba[((y * w + x) * 4 + 3) as usize] > TRIM_ALPHA {
                    (a, b, c, d, any) = (a.min(x), b.min(y), c.max(x), d.max(y), true);
                }
            }
        }
        if !any {
            return None;
        }
        (x0, y0, x1, y1) = (a, b, c, d);
    }
    let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
    let f = fit_icon(bw as f64, bh as f64, bx, dpr, ICON_CAP, snap)?;
    let mut cut = vec![0u8; (bw * bh * 4) as usize];
    for y in 0..bh {
        let s = (((y0 + y) * w + x0) * 4) as usize;
        cut[(y * bw * 4) as usize..((y + 1) * bw * 4) as usize].copy_from_slice(&src.rgba[s..s + (bw * 4) as usize]);
    }
    let big = scale_nearest(&UiImage { width: bw, height: bh, rgba: cut }, f.prescale as u32);
    let picture = if f.smooth { box_down(&big, f.out_w as u32, f.out_h as u32) } else { big };
    Some(Fitted { picture, css_w: f.css_w, css_h: f.css_h, smooth: f.smooth })
}

/// The classic faces of a FACE CIF (`classicFaceCanvases`): record `i`'s first frame, `scale` times its size, under
/// ART_PAL.COL. A record that will not read is left out, as the JS's load gives none.
pub fn face_pictures(bytes: &[u8], name: &str, art_pal: &DfPalette, scale: u32) -> Vec<UiImage> {
    let Ok(cif) = CifRciFile::load(bytes, name, Some(art_pal.clone())) else { return Vec::new() };
    (0..FACES_PER_RACE as i32)
        .filter_map(|i| cif.bitmap(i, 0).ok().flatten())
        .filter_map(|b| bitmap_picture(&b, art_pal, scale))
        .collect()
}

/// `loadFace(who)`'s pick: the save's face, else the first.
pub fn face_of(faces: &[UiImage], face_index: Option<usize>) -> Option<&UiImage> {
    face_index.and_then(|i| faces.get(i)).or_else(|| faces.first())
}

/// `HEAD_RECORD` (src/characters/headPortraits.js): the box a Morrowind head is drawn in where a door draws a head at its record's own
/// size (the widest FACE##I0.CIF head is 31 x 32), taken `scale` times over so it is drawn smooth.
pub const HEAD_RECORD_W: u32 = 32;
pub const HEAD_RECORD_H: u32 = 34;
pub const HEAD_RECORD_SCALE: u32 = 3;

/// `headCanvas`'s fit: a `pw` x `ph` head picture fitted and centred in a `w` x `h` box, as (x, y, width, height).
/// None where no box is given (the picture stands at its own size).
pub fn head_fit(pw: u32, ph: u32, w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    if w == 0 || h == 0 || pw == 0 || ph == 0 {
        return None;
    }
    let s = (w as f64 / pw as f64).min(h as f64 / ph as f64);
    // Math.round on values that are never negative here
    let round = |x: f64| (x + 0.5).floor();
    let (dw, dh) = (round(pw as f64 * s), round(ph as f64 * s));
    Some((round((w as f64 - dw) / 2.0) as u32, round((h as f64 - dh) / 2.0) as u32, dw as u32, dh as u32))
}

/// `playerHeadKey`: a live character's Morrowind head as a key - the data's generation (0: no data, "0") and the helm
/// as it is drawn (template, material and the steel and beast helm switches), "-" bare-headed.
pub fn player_head_key(stamp: u64, helm: Option<(u32, u32, &str, &str)>) -> String {
    if stamp == 0 {
        return "0".into();
    }
    match helm {
        Some((t, m, steel, beast)) => format!("{stamp}|{t}/{m}/{steel}/{beast}"),
        None => format!("{stamp}|-"),
    }
}

#[cfg(test)]
mod head_tests {
    use super::*;

    #[test]
    fn head_fits_and_keys() {
        // a 128-square head in the classic 64 x 74 well: scaled to 64, centred down by 5
        assert_eq!(head_fit(128, 128, 64, 74), Some((0, 5, 64, 64)));
        assert_eq!(head_fit(96, 102, 32, 34), Some((0, 0, 32, 34)));
        assert_eq!(head_fit(10, 10, 0, 34), None);
        assert_eq!(player_head_key(0, None), "0");
        assert_eq!(player_head_key(3, None), "3|-");
        assert_eq!(player_head_key(3, Some((115, 2, "plain", "on"))), "3|115/2/plain/on");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flips_scales_and_fits() {
        let c32 = [1, 0, 0, 255, 2, 0, 0, 255];
        let p = color32_picture(1, 2, &c32, 2).unwrap();
        assert_eq!((p.width, p.height), (2, 4));
        assert_eq!(p.rgba[0], 2, "the bottom row comes first");
        let mut rgba = vec![0u8; 16 * 16 * 4];
        for y in 4..8 {
            for x in 4..10 {
                rgba[(y * 16 + x) * 4 + 3] = 255;
            }
        }
        let f = fit_picture(&UiImage { width: 16, height: 16, rgba }, 48.0, 1.0, true, true).unwrap();
        assert!(!f.smooth);
        assert_eq!((f.picture.width, f.picture.height), (24, 16), "a 6x4 cut capped at 4 a pixel");
        assert_eq!(face_of(&[], Some(3)), None);
    }
}
