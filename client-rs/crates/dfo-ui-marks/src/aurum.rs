//! The Aurum's pictures, ported from `src/ui/aurumArt.js`: the coin (struck with the sun of Aetherius, its rim
//! milled) beside every balance and price, and a pack's or reward's picture by how much it gives: one coin, a fan of
//! three, a heap, a coffer brimming. Drawn on a [`Canvas`] in the JS's 64-unit frame.
//!
//! Departure: the JS paints the face, rim, sun, wood and band with SVG gradients; the canvas has none, so each is its
//! middle stop, and the glow behind a pack is six stacked discs.

use crate::svgpath::flatten;
use dfo_ui::image::UiImage;
use dfo_ui_world::canvas::{hex, Canvas, Pt, Rgba};

/// The flat paints standing for the JS's gradients.
const FACE: u32 = 0xe8b23a;
const RIM: u32 = 0xf2c25a;
const SUN: u32 = 0xfff2b0;
const WOOD: u32 = 0x4a2a12;
const BAND: u32 = 0xc9963a;
const GLOW: u32 = 0xffe58a;

/// Which picture an amount shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AurumScene {
    Coin,
    Three,
    Heap,
    Coffer,
}

/// `sceneOf`'s thresholds; 0 or less is the balance's lone coin.
pub fn aurum_scene(n: i64) -> AurumScene {
    match n {
        5000.. => AurumScene::Coffer,
        2000.. => AurumScene::Heap,
        1000.. => AurumScene::Three,
        _ => AurumScene::Coin,
    }
}

fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<Pt> {
    let n = 48;
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

struct Pen<'a> {
    cv: &'a mut Canvas,
    k: f64,
}

impl Pen<'_> {
    fn pts(&self, p: &[Pt]) -> Vec<Pt> {
        p.iter().map(|&(x, y)| (x * self.k, y * self.k)).collect()
    }
    fn fill(&mut self, ring: &[Pt], c: Rgba) {
        let r = self.pts(ring);
        self.cv.fill_poly(&r, c);
    }
    fn ring(&mut self, ring: &[Pt], w: f64, c: Rgba) {
        let r = self.pts(ring);
        self.cv.stroke_ring(&r, w * self.k, c);
    }
    fn path(&mut self, d: &str, fill: Option<Rgba>, stroke: Option<(Rgba, f64)>) {
        let k = self.k;
        let subs = flatten(d, &|(x, y)| (x * k, y * k));
        if let Some(c) = fill {
            let rings: Vec<&[Pt]> = subs.iter().map(|s| s.pts.as_slice()).collect();
            self.cv.fill_polys(&rings, c);
        }
        if let Some((c, w)) = stroke {
            for s in &subs {
                if s.closed {
                    self.cv.stroke_ring(&s.pts, w * k, c);
                } else {
                    self.cv.stroke(&s.pts, w * k, c);
                }
            }
        }
    }

    /// `coin`: one coin at `(cx, cy)`, `r` its radius, `tilt` its squash.
    fn coin(&mut self, cx: f64, cy: f64, r: f64, tilt: f64) {
        let ry = r * tilt;
        let dark = hex(0x3a2006, 1.0);
        self.fill(&ellipse(cx, cy + r * 0.12, r, ry), dark);
        let rim = ellipse(cx, cy, r, ry);
        self.fill(&rim, hex(RIM, 1.0));
        self.ring(&rim, r * 0.06, dark);
        let mut mill = self.pts(&ellipse(cx, cy, r * 0.98, ry * 0.98));
        mill.push(mill[0]);
        self.cv.stroke_dashed(&mill, r * 0.05 * self.k, r * 0.06 * self.k, r * 0.1 * self.k, hex(0xfff6c8, 0.6));
        let face = ellipse(cx, cy, r * 0.8, ry * 0.8);
        self.fill(&face, hex(FACE, 1.0));
        self.ring(&face, r * 0.05, hex(0x8a5212, 1.0));
        // twelve rays about a disc, squashed with the coin
        let rays: Vec<Pt> = (0..24)
            .map(|i| {
                let a = -std::f64::consts::FRAC_PI_2 + i as f64 * std::f64::consts::PI / 12.0;
                let rr = if i % 2 == 1 { r * 0.62 * 0.55 } else { r * 0.62 };
                (cx + a.cos() * rr, cy + a.sin() * rr * tilt)
            })
            .collect();
        self.fill(&rays, hex(0xc9861e, 0.55));
        let sun = ellipse(cx, cy, r * 0.28, r * 0.28 * tilt);
        self.fill(&sun, hex(SUN, 1.0));
        self.ring(&sun, r * 0.04, hex(0xa8661a, 1.0));
        let d = format!(
            "M{} {} Q{} {} {} {}",
            cx - r * 0.62,
            cy - ry * 0.3,
            cx - r * 0.5,
            cy - ry * 0.68,
            cx - r * 0.1,
            cy - ry * 0.72
        );
        self.path(&d, None, Some((hex(0xffffff, 0.75), r * 0.09)));
    }
}

/// `aurumArtNode`: the picture at `size` pixels; `n` 0 the balance's coin, else a pack's or reward's by its Aurum,
/// set in a glow of its own.
pub fn draw_aurum(n: i64, size: u32) -> UiImage {
    let mut cv = Canvas::new(size, size);
    let mut p = Pen { cv: &mut cv, k: size as f64 / 64.0 };
    if n <= 0 {
        p.coin(32.0, 32.0, 30.0, 1.0);
        return cv.image();
    }
    for i in 0..6 {
        p.fill(&ellipse(32.0, 34.0, 30.0 * (1.0 - i as f64 / 6.0), 30.0 * (1.0 - i as f64 / 6.0)), hex(GLOW, 0.1));
    }
    let shadow = hex(0x000000, 0.35);
    match aurum_scene(n) {
        AurumScene::Coffer => {
            p.fill(&ellipse(32.0, 50.0, 25.0, 6.0), shadow);
            p.path("M10 30 L54 30 L51 52 L13 52 Z", Some(hex(WOOD, 1.0)), Some((hex(0x1a0c04, 1.0), 1.0)));
            let band = Some(hex(BAND, 1.0));
            let band_edge = Some((hex(0x2a1806, 1.0), 0.6));
            p.path("M10 30 L54 30 L53.4 34 L10.6 34 Z M12 45 L52 45 L51.4 49 L12.6 49 Z", band, band_edge);
            p.path("M30 34 H34 Q35 34 35 35 V41 Q35 42 34 42 H30 Q29 42 29 41 V35 Q29 34 30 34 Z", band, band_edge);
            p.fill(&ellipse(32.0, 38.0, 1.2, 1.2), hex(0x1a0c04, 1.0));
            p.path(
                "M12 30 Q14 20 22 21 Q26 14 33 17 Q40 13 44 19 Q52 18 52 30 Z",
                Some(hex(FACE, 1.0)),
                Some((hex(0x8a5212, 1.0), 0.8)),
            );
            for (x, y, r, t) in [
                (22.0, 22.0, 6.0, 0.55),
                (40.0, 20.0, 6.4, 0.6),
                (31.0, 15.0, 6.8, 0.7),
                (46.0, 26.0, 5.0, 0.5),
                (16.0, 27.0, 4.6, 0.5),
            ] {
                p.coin(x, y, r, t);
            }
            p.path("M48 10 L49 13 L52 14 L49 15 L48 18 L47 15 L44 14 L47 13 Z", Some(hex(0xffffff, 1.0)), None);
        }
        AurumScene::Heap => {
            p.fill(&ellipse(32.0, 50.0, 22.0, 5.0), shadow);
            p.path(
                "M10 50 Q14 34 24 30 Q32 22 40 30 Q50 34 54 50 Z",
                Some(hex(FACE, 1.0)),
                Some((hex(0x8a5212, 1.0), 0.8)),
            );
            for (x, y, r, t) in [
                (20.0, 44.0, 6.4, 0.5),
                (44.0, 44.0, 6.4, 0.5),
                (32.0, 42.0, 7.0, 0.55),
                (26.0, 33.0, 6.4, 0.55),
                (38.0, 33.0, 6.4, 0.55),
                (32.0, 24.0, 7.2, 0.7),
            ] {
                p.coin(x, y, r, t);
            }
        }
        AurumScene::Three => {
            for (x, y, r, t) in [(20.0, 36.0, 10.0, 0.8), (44.0, 36.0, 10.0, 0.8), (32.0, 30.0, 12.4, 0.92)] {
                p.coin(x, y, r, t);
            }
        }
        AurumScene::Coin => p.coin(32.0, 32.0, 19.0, 1.0),
    }
    cv.image()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_and_the_coin() {
        assert_eq!(
            [0, 999, 1000, 2000, 5000].map(aurum_scene),
            [AurumScene::Coin, AurumScene::Coin, AurumScene::Three, AurumScene::Heap, AurumScene::Coffer]
        );
        let img = draw_aurum(0, 64);
        let at = |x: usize, y: usize| &img.rgba[(y * 64 + x) * 4..][..4];
        // the face's gold left of the sun, nothing in the corner
        assert_eq!(at(1, 1)[3], 0);
        let p = at(17, 32);
        assert!(p[3] == 255 && p[0] > p[1] && p[1] > p[2], "{p:?}");
        // a coffer draws dark wood low in the middle
        let c = draw_aurum(5000, 64);
        let w = &c.rgba[(44 * 64 + 20) * 4..][..4];
        assert!(w[0] < 120 && w[3] > 200, "{w:?}");
    }
}
