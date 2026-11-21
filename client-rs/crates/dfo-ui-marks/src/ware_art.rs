//! A ware's picture, ported from `src/ui/wareArt.js`: one door for every face that shows a ware or a reward by its
//! `kind:key` id, and the title's ribbon drawn in its own paint.
//!
//! Departures: the portrait, emblem, glyph and aura pictures and the medallion they are set in are the profile
//! icons' and badges' art (`src/ui/profileIcons.js`, `src/ui/effectEmblems.js`, `src/ui/playerBadge.js`), so [`ware_art_of`] names which
//! picture the host draws; the Aurum's is [`crate::aurum::draw_aurum`]. An armory piece's aura line is the armory law's.
//! The ribbon's gradient is its first stop for the tails and a strip of each stop across the band.

use crate::svgpath::flatten;
use dfo_ui::image::UiImage;
use dfo_ui_world::canvas::{hex, Canvas, Pt, Rgba};

/// Which picture a ware id shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WareArt {
    Portrait(String),
    Emblem { kind: String, key: String },
    Glyph(String),
    Title(String),
    Aurum(i64),
    Aura(String),
    Armory(String),
}

/// `wareArtNode`'s choice; none for a bundle, an id with no kind or a kind with no picture.
pub fn ware_art_of(id: &str) -> Option<WareArt> {
    let (kind, key) = id.split_once(':').filter(|(k, _)| !k.is_empty())?;
    let key = key.to_string();
    Some(match kind {
        "icon" => WareArt::Portrait(key),
        "kill" | "portal" | "mount" => WareArt::Emblem { kind: kind.to_string(), key },
        "glyph" => WareArt::Glyph(key),
        "title" => WareArt::Title(key),
        "aurum" => WareArt::Aurum(key.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(0.0) as i64),
        "aura" => WareArt::Aura(key),
        "armory" => WareArt::Armory(key),
        _ => return None,
    })
}

/// Where the medallion sets the inner picture (`[x, y, w, h]` in its 64-unit frame).
pub fn medallion_frame(art: &WareArt) -> [f64; 4] {
    match art {
        WareArt::Title(_) => [8.0, 8.0, 48.0, 48.0],
        WareArt::Aura(_) | WareArt::Armory(_) => [8.0, 18.0, 48.0, 31.0],
        _ => [12.0, 12.0, 40.0, 40.0],
    }
}

const TAILS: &str = "M8 17 L1 18.6 L4.4 22 L1 25.4 L8 27 Z M32 17 L39 18.6 L35.6 22 L39 25.4 L32 27 Z";
const STAR: &str =
    "M20 15.6 L21.4 18.6 L24.6 19 L22.2 21.1 L22.9 24.2 L20 22.6 L17.1 24.2 L17.8 21.1 L15.4 19 L18.6 18.6 Z";

/// `ribbon`: a title's banner with folded tails in its paint (`stops`, at least one), a gold star on it, at `size`
/// pixels (the JS's 40-unit frame).
pub fn draw_ribbon(stops: &[Rgba], size: u32) -> UiImage {
    let mut cv = Canvas::new(size, size);
    let k = size as f64 / 40.0;
    let first = stops.first().copied().unwrap_or(hex(0xc9a55a, 1.0));
    let edge = hex(0x1a1208, 1.0);
    let path = |d: &str| flatten(d, &|(x, y)| (x * k, y * k));
    let tails = path(TAILS);
    let rings: Vec<&[Pt]> = tails.iter().map(|s| s.pts.as_slice()).collect();
    cv.fill_polys(&rings, first);
    cv.fill_polys(&rings, [0.0, 0.0, 0.0, 0.35]);
    for s in &tails {
        cv.stroke_ring(&s.pts, 0.9 * k, edge);
    }
    let n = stops.len().max(1);
    let (bx, bw) = (5.5, 29.0);
    for (i, c) in stops.iter().enumerate() {
        let x = bx + bw * i as f64 / n as f64;
        cv.fill_rect(x * k, 13.5 * k, bw / n as f64 * k, 12.0 * k, *c);
    }
    if stops.is_empty() {
        cv.fill_rect(bx * k, 13.5 * k, bw * k, 12.0 * k, first);
    }
    let band = [(bx * k, 13.5 * k), ((bx + bw) * k, 13.5 * k), ((bx + bw) * k, 25.5 * k), (bx * k, 25.5 * k)];
    cv.stroke_ring(&band, 0.9 * k, edge);
    cv.stroke(&[(6.5 * k, 15.0 * k), (33.5 * k, 15.0 * k)], 0.8 * k, [1.0, 1.0, 1.0, 0.45]);
    let star = path(STAR);
    cv.fill_poly(&star[0].pts, hex(0xf3d78a, 1.0));
    cv.stroke_ring(&star[0].pts, 0.5 * k, hex(0x4a3010, 1.0));
    cv.image()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_the_ribbon() {
        assert_eq!(ware_art_of("aurum:2500"), Some(WareArt::Aurum(2500)));
        assert_eq!(ware_art_of("aurum:x"), Some(WareArt::Aurum(0)));
        assert_eq!(ware_art_of("kill:ember"), Some(WareArt::Emblem { kind: "kill".into(), key: "ember".into() }));
        assert_eq!(ware_art_of("bundle"), None);
        assert_eq!(ware_art_of(":x"), None);
        assert_eq!(ware_art_of("pass:x"), None);
        assert_eq!(medallion_frame(&WareArt::Title("x".into())), [8.0, 8.0, 48.0, 48.0]);
        let img = draw_ribbon(&[hex(0xff0000, 1.0), hex(0x0000ff, 1.0)], 40);
        let at = |x: usize, y: usize| img.rgba[(y * 40 + x) * 4..][..4].to_vec();
        assert_eq!(at(8, 22), vec![255, 0, 0, 255]);
        assert_eq!(at(31, 22), vec![0, 0, 255, 255]);
        assert!(at(20, 20)[0] > 200 && at(20, 20)[2] < 160);
    }
}
