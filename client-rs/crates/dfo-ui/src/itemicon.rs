//! An item's picture as the lists draw it: `requestIcon`'s classic arm (src/ui/textureCanvas.js; DFU's
//! GetInventoryImage with the mask removed, then ChangeDye by the item's dye on the swatch it names) and the fit law
//! that sizes it in its slot (src/ui/iconFit.js `opaqueBounds`, `fitIcon`).
//!
//! The picture is uploaded whole (the classic lists fit the whole record); the enhanced lists draw its opaque part
//! ([`Cut`]). Departure: the JS makes the fitted picture at its device size with a smooth resample where the scale
//! is not a whole number; here the quad is drawn at the fitted size.

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::TextureFile;

use crate::image::{bitmap_rgba, UiImage};
use crate::paperdoll::{apply_dye_to_index, DyeTarget};

/// `ICON_CAP`: the most CSS pixels one source pixel grows to.
pub const ICON_CAP: f64 = 4.0;
/// `SNAP`: the share of the fitted size a whole-number scale must keep to be taken instead.
pub const SNAP: f64 = 0.75;

/// `SLOT_BOX`: each surface's picture box, CSS pixels a side.
pub mod slot_box {
    pub const GRID: f64 = 48.0;
    pub const WORN: f64 = 28.0;
    pub const WORN_WIDE: f64 = 48.0;
    pub const WORN_HALF_WIDE: f64 = 38.0;
    pub const LOOT: f64 = 30.0;
    pub const ROW: f64 = 26.0;
    pub const SOCKET: f64 = 32.0;
    pub const CARD: f64 = 96.0;
}

/// The record's indexed picture as a list draws it: the item mask (0xff) cut out, then ChangeDye by `dye` on its
/// swatch. `None` past the archive's records or on one that will not read.
pub fn icon_bitmap(tex: &TextureFile, record: i32, dye: Option<(u8, DyeTarget)>) -> Option<DfBitmap> {
    if record < 0 || record >= tex.record_count() {
        return None;
    }
    let mut bmp = tex.bitmap(record, 0).ok()??;
    for p in bmp.data.iter_mut() {
        if *p == 0xff {
            *p = 0;
        }
        if let Some((d, t)) = dye {
            *p = apply_dye_to_index(*p, d, t);
        }
    }
    Some(bmp)
}

/// The picture's RGBA (`bitmapCanvas`: index 0 the cutout).
pub fn icon_rgba(bmp: &DfBitmap, palette: &DfPalette) -> UiImage {
    bitmap_rgba(bmp, palette, Some(0))
}

/// A picture's opaque part within it, which the enhanced lists draw and the fit law sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    /// The whole picture's size.
    pub full: (f64, f64),
    /// The opaque part: x, y, w, h in its pixels.
    pub part: [f64; 4],
}

impl Cut {
    /// The part of `img` it draws; the whole picture where nothing is drawn.
    pub fn of(img: &UiImage) -> Cut {
        let full = (img.width as f64, img.height as f64);
        let part =
            opaque_bounds(img).map_or([0.0, 0.0, full.0, full.1], |b| [b.x as f64, b.y as f64, b.w as f64, b.h as f64]);
        Cut { full, part }
    }
    /// The part's texture coordinates: u0, v0, u1, v1.
    pub fn uv(&self) -> [f64; 4] {
        let [x, y, w, h] = self.part;
        let (fw, fh) = (self.full.0.max(1.0), self.full.1.max(1.0));
        [x / fw, y / fh, (x + w) / fw, (y + h) / fh]
    }
}

/// `{ x, y, w, h }`: the opaque part of a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// `opaqueBounds`: the box round every pixel with alpha, or none for a picture with nothing drawn.
pub fn opaque_bounds(img: &UiImage) -> Option<Bounds> {
    let (w, h) = (img.width, img.height);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    let mut any = false;
    for y in 0..h {
        for x in 0..w {
            if img.rgba[((y * w + x) * 4 + 3) as usize] == 0 {
                continue;
            }
            any = true;
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
    }
    any.then(|| Bounds { x: x0, y: y0, w: x1 - x0 + 1, h: y1 - y0 + 1 })
}

/// `fitIcon`'s answer: nearest neighbour to `prescale` times the source, then (when `smooth`) a resample to
/// `out_w` x `out_h` device pixels, drawn at `css_w` x `css_h`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub prescale: f64,
    pub out_w: f64,
    pub out_h: f64,
    pub smooth: bool,
    pub css_w: f64,
    pub css_h: f64,
}

/// `clampDpr`: a usable device pixel ratio, within [0.5, 8], else 1.
pub fn clamp_dpr(dpr: f64) -> f64 {
    if dpr.is_finite() && dpr > 0.0 {
        dpr.clamp(0.5, 8.0)
    } else {
        1.0
    }
}

/// `fitIcon(w, h, { box, dpr, cap, snap })`: a picture of `w` x `h` source pixels fitted to a box `bx` CSS pixels a
/// side. None for a picture or a box with no size.
pub fn fit_icon(w: f64, h: f64, bx: f64, dpr: f64, cap: f64, snap: bool) -> Option<Fit> {
    if !(w > 0.0 && h > 0.0 && bx > 0.0) {
        return None;
    }
    let r = clamp_dpr(dpr);
    let box_dev = (bx * r).floor().max(1.0);
    let side = w.max(h);
    let s = (box_dev / side).min((if cap > 0.0 { cap } else { ICON_CAP }) * r);
    let whole = (s + 1e-9).floor();
    if whole >= 1.0 && ((whole - s).abs() < 1e-9 || (snap && whole / s >= SNAP)) {
        let (ow, oh) = (w * whole, h * whole);
        return Some(Fit { prescale: whole, out_w: ow, out_h: oh, smooth: false, css_w: ow / r, css_h: oh / r });
    }
    // Math.round: halves go up
    let round = |x: f64| (x + 0.5).floor();
    let (ow, oh) = (round(w * s).max(1.0), round(h * s).max(1.0));
    let prescale = if s > 1.0 { s.ceil() } else { 1.0 };
    Some(Fit { prescale, out_w: ow, out_h: oh, smooth: true, css_w: ow / r, css_h: oh / r })
}

/// The picture's place in a `room` (x, y, w, h) at the fit law's size for box `bx`, centred: a picture of no size
/// fills the room.
pub fn fit_rect(room: [f64; 4], size: (f64, f64), bx: f64) -> [f64; 4] {
    match fit_icon(size.0, size.1, bx, 1.0, ICON_CAP, true) {
        Some(f) => {
            // a room smaller than the box shrinks the picture whole (`fittedImg`)
            let k = (room[2] / f.css_w).min(room[3] / f.css_h).min(1.0);
            let (w, h) = (f.css_w * k, f.css_h * k);
            [room[0] + (room[2] - w) / 2.0, room[1] + (room[3] - h) / 2.0, w, h]
        }
        None => room,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gem_grows_by_whole_pixels_and_a_sword_shrinks_smoothly() {
        // a 7x9 ruby in the 48px grid box: capped at 4 source pixels a pixel
        let f = fit_icon(7.0, 9.0, 48.0, 1.0, ICON_CAP, true).unwrap();
        assert_eq!((f.prescale, f.out_w, f.out_h, f.smooth), (4.0, 28.0, 36.0, false));
        // an 88px blade in the same box
        let f = fit_icon(88.0, 30.0, 48.0, 1.0, ICON_CAP, true).unwrap();
        assert_eq!((f.out_w, f.out_h, f.smooth), (48.0, 16.0, true));
        assert_eq!(fit_icon(0.0, 4.0, 48.0, 1.0, ICON_CAP, true), None);
    }

    #[test]
    fn the_picture_is_cut_to_what_it_draws() {
        let mut rgba = vec![0u8; 4 * 4 * 4];
        for (x, y) in [(1, 1), (2, 3)] {
            rgba[((y * 4 + x) * 4 + 3) as usize] = 255;
        }
        let img = UiImage { width: 4, height: 4, rgba };
        let b = opaque_bounds(&img).unwrap();
        assert_eq!(b, Bounds { x: 1, y: 1, w: 2, h: 3 });
        let cut = Cut::of(&img);
        assert_eq!((cut.part, cut.uv()), ([1.0, 1.0, 2.0, 3.0], [0.25, 0.25, 0.75, 1.0]));
        assert_eq!(fit_rect([0.0, 0.0, 52.0, 52.0], (7.0, 9.0), 48.0), [12.0, 8.0, 28.0, 36.0]);
    }
}
