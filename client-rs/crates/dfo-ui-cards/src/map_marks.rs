//! Marks on the world maps' ink (src/ui/vendor/vendorMapMark.js, src/ui/witnessMapMark.js, src/ui/lodeMapMark.js): the trader waypoint's
//! ring, post and coin; the witnessed ground's wash; the motherlodes' rings and words. They paint on dfo-ui-world's
//! CPU canvas, in the map's view; text (the coin's label) is answered as a place for the caller's text pass.

use dfo_ui_world::canvas::{Canvas, Pt, Rgba};
use dfo_ui_world::gate::{gate_ring_texels, GateRing};
use dfo_ui_world::ink::{to_paper, View};

pub const VENDOR_MARK: Rgba = [240.0 / 255.0, 199.0 / 255.0, 90.0 / 255.0, 1.0];
pub const VENDOR_RIM: Rgba = [90.0 / 255.0, 58.0 / 255.0, 14.0 / 255.0, 1.0];
pub const VENDOR_DOT_RGB: [u8; 3] = [240, 199, 90];
pub const VENDOR_LEGEND_TEXT: &str = "Trader waypoint";
pub const VENDOR_RING_R: f64 = 2.5;
pub const VENDOR_MARK_LIFT: f64 = 34.0;
pub const VENDOR_COIN_R: f64 = 10.0;
const LABEL_MAX: usize = 48;

/// The trader waypoint, in world pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct VendorMark {
    pub key: String,
    pub px: i32,
    pub py: i32,
    pub label: String,
    pub town: String,
}

impl VendorMark {
    pub fn ring(&self) -> GateRing {
        GateRing { cx: self.px as f64 + 0.5, cy: self.py as f64 + 0.5, r: VENDOR_RING_R }
    }
}

/// `readVendorMarkIn`: the mark when its pixel is inside `[x0, y0, w, h]`, its words cut to 48 characters.
pub fn read_vendor_mark(px: i32, py: i32, label: Option<&str>, town: &str, bbox: [i32; 4]) -> Option<VendorMark> {
    let [x0, y0, w, h] = bbox;
    if px < x0 || py < y0 || px >= x0 + w || py >= y0 + h {
        return None;
    }
    let cut = |s: &str| s.chars().take(LABEL_MAX).collect::<String>();
    let label = cut(label.unwrap_or(VENDOR_LEGEND_TEXT));
    let town = cut(town);
    Some(VendorMark { key: format!("{px},{py}|{label}|{town}"), px, py, label, town })
}

/// `vendorRingTexels`: the ring's texels on a map page.
pub fn vendor_ring_texels(m: &VendorMark, ox: i32, oy: i32, w: i32, h: i32) -> Vec<(i32, i32)> {
    gate_ring_texels(&m.ring(), ox, oy, w, h)
}

fn rgba(r: f64, g: f64, b: f64, a: f64) -> Rgba {
    [r / 255.0, g / 255.0, b / 255.0, a]
}

/// `paintVendorMark`: the ring on the pixel, a post up to a coin with a balance on it. Answers where its label
/// starts (left, vertically middle) in paper pixels.
pub fn paint_vendor_mark(c: &mut Canvas, view: View, m: &VendorMark) -> Pt {
    let (x, y) = to_paper(view, m.px as f64 + 0.5, m.py as f64 + 0.5);
    let r = VENDOR_COIN_R;
    let cy = y - VENDOR_MARK_LIFT;
    c.stroke_circle((x, y), 8.0, 3.2, VENDOR_RIM);
    c.stroke_circle((x, y), 8.0, 1.8, VENDOR_MARK);
    c.stroke(&[(x, y - 8.0), (x, cy + r)], 2.0, VENDOR_RIM);
    c.fill_circle((x, cy), r + 5.0, rgba(240.0, 199.0, 90.0, 0.30));
    c.fill_circle((x, cy), r, VENDOR_MARK);
    c.stroke_circle((x, cy), r, 2.0, VENDOR_RIM);
    c.stroke_circle((x, cy), r - 3.0, 1.0, rgba(90.0, 58.0, 14.0, 0.75));
    c.fill_circle((x - 3.4, cy - 3.4), 1.8, rgba(255.0, 246.0, 214.0, 0.85));
    let pen = 1.3;
    c.stroke(&[(x, cy - 4.0), (x, cy + 4.0)], pen, VENDOR_RIM);
    c.stroke(&[(x - 4.5, cy - 2.5), (x + 4.5, cy - 2.5)], pen, VENDOR_RIM);
    c.stroke_ring(&[(x - 4.5, cy - 2.5), (x - 5.5, cy + 1.0), (x - 3.5, cy + 1.0)], pen, VENDOR_RIM);
    c.stroke_ring(&[(x + 4.5, cy - 2.5), (x + 3.5, cy + 1.0), (x + 5.5, cy + 1.0)], pen, VENDOR_RIM);
    c.stroke(&[(x - 2.5, cy + 4.0), (x + 2.5, cy + 4.0)], pen, VENDOR_RIM);
    (x + r + 6.0, cy)
}

/// The vendor label's ink and halo.
pub const VENDOR_LABEL_INK: Rgba = [0x6b as f64 / 255.0, 0x43 as f64 / 255.0, 0x10 as f64 / 255.0, 1.0];

pub const WITNESS_TINT: Rgba = [184.0 / 255.0, 98.0 / 255.0, 36.0 / 255.0, 0.42];
pub const WITNESS_TINT_RGBA: [u8; 4] = [184, 98, 36, 107];
pub const WITNESS_LEGEND_TEXT: &str = "Witnessed ground";
pub const WITNESS_KEY_TEXT: &str = "Ground";
pub const WITNESS_FAR_TEXT: &str = "Witnessed ground - zoom in to see";
pub const WITNESS_WASH_MARGIN: i32 = 2;
/// `WITNESS_TILE`: a ground tile's side in world pixels.
pub const WITNESS_TILE: i32 = 64;
/// `WORLD_PIXEL_BOUND / WITNESS_TILE`: the world's grid in tiles, `[-TILES_SPAN, TILES_SPAN)`.
pub const TILES_SPAN: i32 = 8192 / WITNESS_TILE;

/// `witnessTipText`.
pub fn witness_tip_text(on: bool) -> &'static str {
    if on {
        "Hide witnessed ground"
    } else {
        "Show witnessed ground, where every vein, gem and pearl can appear"
    }
}

/// `tileRange`: the tiles a world-pixel box `[x0, y0, x1, y1]` touches, widened by `margin`.
pub fn tile_range(b: [f64; 4], margin: i32) -> [i32; 4] {
    let t = WITNESS_TILE as f64;
    let lo = |v: f64| (-TILES_SPAN).max((v / t).floor() as i32 - margin);
    let hi = |v: f64| (TILES_SPAN - 1).min((v / t).ceil() as i32 - 1 + margin);
    [lo(b[0]), lo(b[1]), hi(b[2]), hi(b[3])]
}

/// `tilesInView`: the box's tiles, nearest its middle first (the order they are asked for).
pub fn tiles_in_view(b: [f64; 4]) -> Vec<(i32, i32)> {
    let r = tile_range(b, 0);
    let t = WITNESS_TILE as f64;
    let (cx, cy) = ((b[0] + b[2]) / 2.0 / t - 0.5, (b[1] + b[3]) / 2.0 / t - 0.5);
    let mut out: Vec<(i32, i32)> = (r[1]..=r[3]).flat_map(|ty| (r[0]..=r[2]).map(move |tx| (tx, ty))).collect();
    let d = |p: &(i32, i32)| (p.0 as f64 - cx).powi(2) + (p.1 as f64 - cy).powi(2);
    dfo_js::sort_by(&mut out, |a, b| d(a) - d(b));
    out
}

/// One witnessed tile's lit pixels (world pixels).
#[derive(Debug, Clone, PartialEq)]
pub struct GroundTile {
    pub tx: i32,
    pub ty: i32,
    pub pixels: Vec<(i32, i32)>,
}

/// `syncWashLayer`: the wash as one RGBA picture over `[x0, y0, x1, y1)` (world pixels), one texel a pixel.
pub fn wash_layer(tiles: &[GroundTile], b: [i32; 4]) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h) = (b[2] - b[0], b[3] - b[1]);
    if tiles.is_empty() || w <= 0 || h <= 0 {
        return None;
    }
    let mut d = vec![0u8; (w * h * 4) as usize];
    for t in tiles {
        for &(x, y) in &t.pixels {
            let (col, row) = (x - b[0], y - b[1]);
            if col < 0 || row < 0 || col >= w || row >= h {
                continue;
            }
            let i = (4 * (row * w + col)) as usize;
            d[i..i + 4].copy_from_slice(&WITNESS_TINT_RGBA);
        }
    }
    Some((w as u32, h as u32, d))
}

/// `paintWitnessedGround`: each witnessed pixel a square of the wash; `visible(x, y, r)` culls.
pub fn paint_witnessed_ground(
    c: &mut Canvas,
    view: View,
    tiles: &[GroundTile],
    visible: &dyn Fn(f64, f64, f64) -> bool,
) {
    let (s, t) = (view.scale, WITNESS_TILE as f64);
    for tile in tiles {
        if !visible((tile.tx as f64 + 0.5) * t, (tile.ty as f64 + 0.5) * t, t) {
            continue;
        }
        for &(x, y) in &tile.pixels {
            if visible(x as f64 + 0.5, y as f64 + 0.5, 1.0) {
                c.fill_rect((x as f64 - view.ox) * s, (y as f64 - view.oy) * s, s, s, WITNESS_TINT);
            }
        }
    }
}

pub const LODE_RING: Rgba = [14.0 / 255.0, 107.0 / 255.0, 94.0 / 255.0, 1.0];
pub const LODE_FILL: Rgba = [14.0 / 255.0, 107.0 / 255.0, 94.0 / 255.0, 0.16];
pub const LODE_DOT_RGB: [u8; 3] = [0, 229, 200];
pub const LODE_LEGEND_TEXT: &str = "Motherlode";
/// `BOUNTY_RING_R`: the ring the lodes share with the bounties.
pub const LODE_RING_R: f64 = 1.5;

/// A motherlode as the server lists it: its pixel, its ore's name, and when it rises (a time not yet come).
#[derive(Debug, Clone, PartialEq)]
pub struct Lode {
    pub x: i64,
    pub y: i64,
    pub ore: String,
    /// `clock(opensAt)`'s words when it has not risen yet.
    pub rises: Option<String>,
}

/// `lodeLabel`.
pub fn lode_label(l: &Lode) -> String {
    match &l.rises {
        Some(when) => format!("{} Motherlode, {when}", l.ore),
        None => format!("{} Motherlode", l.ore),
    }
}

/// `lodeMapMarks`: each lode's ring and label.
pub fn lode_map_marks(lodes: &[Lode]) -> Vec<(GateRing, String)> {
    lodes
        .iter()
        .map(|l| (GateRing { cx: l.x as f64 + 0.5, cy: l.y as f64 + 0.5, r: LODE_RING_R }, lode_label(l)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_and_tiles() {
        assert!(read_vendor_mark(5, 5, None, "", [0, 0, 5, 10]).is_none());
        let m = read_vendor_mark(-3, 4, None, "Sentinel", [-10, 0, 20, 10]).unwrap();
        assert_eq!(m.key, "-3,4|Trader waypoint|Sentinel");
        assert_eq!(tile_range([0.0, 0.0, 64.0, 65.0], 0), [0, 0, 0, 1]);
        assert_eq!(tile_range([-9000.0, 0.0, 10.0, 10.0], 1)[0], -TILES_SPAN);
        assert_eq!(tiles_in_view([0.0, 0.0, 128.0, 64.0]), [(0, 0), (1, 0)]);
        let (w, h, d) = wash_layer(&[GroundTile { tx: 0, ty: 0, pixels: vec![(1, 0)] }], [0, 0, 2, 1]).unwrap();
        assert_eq!((w, h, &d[4..8]), (2, 1, &WITNESS_TINT_RGBA[..]));
        let l = Lode { x: 1, y: 2, ore: "Ebony".into(), rises: Some("at dusk".into()) };
        assert_eq!(lode_label(&l), "Ebony Motherlode, at dusk");
    }

    #[test]
    fn the_coin_paints() {
        let mut c = Canvas::new(64, 64);
        let m = read_vendor_mark(10, 50, Some("My stall"), "", [0, 0, 64, 64]).unwrap();
        let at = paint_vendor_mark(&mut c, View { ox: 0.0, oy: 0.0, scale: 1.0 }, &m);
        assert_eq!(at, (10.5 + VENDOR_COIN_R + 6.0, 50.5 - VENDOR_MARK_LIFT));
        assert!(c.get(10, 16)[3] > 0.5); // the coin's middle
    }
}
