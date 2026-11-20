//! The New Era's paper over the screen (`src/ui/newEraCanvas.js`): the picture cracks along the shards' edges, each
//! shard peels away as a folding flap of paper and leaves white, then the white closes in from the edges, the voice's
//! words stand in the middle, and a flash. The show's clock and its shards are the scene's (dfo-scene
//! `events::newera`: `new_era_phase`, `new_era_shards`, `new_era_peel_of`); the host hands each frame's reading here.
//!
//! [`paint`] answers the picture (at most [`NEWERA_CANVAS_MAX_W`] wide) the host uploads and stretches over the window
//! at the show's weight; [`draw_words`] lays the caption over it. Departures: the flap is one flat paper colour (the
//! JS's fold-to-edge gradient and its blurred shadow are not drawn), and the words are in the skin's face, not Times.

use dfo_ui::image::UiImage;
use dfo_ui::Quads;
use dfo_ui_enhanced::webfont::WebFace;
use dfo_ui_world::canvas::{Canvas, Pt};

pub const NEWERA_CANVAS_IDLE_MS: f64 = 300.0;
pub const NEWERA_CANVAS_MAX_W: f64 = 1600.0;
/// How far past the fold the flap reaches, as a share of what has peeled.
pub const NEWERA_FLAP: f64 = 0.55;
/// Seconds a shard's crack takes to run its edge.
pub const NEWERA_EDGE_S: f64 = 0.4;
pub const NEWERA_PAPER: [f64; 3] = [0.93, 0.92, 0.9];
pub const NEWERA_INK: [f64; 3] = [0.06, 0.06, 0.07];

/// One shard as the scene reads it now.
#[derive(Debug, Clone, PartialEq)]
pub struct ShardView {
    /// Its polygon on the unit square (x right, y down).
    pub poly: Vec<Pt>,
    /// The way it peels (unit square units).
    pub way: Pt,
    /// When its crack starts after the screen's crack begins, seconds.
    pub delay: f64,
    /// `newEraPeelOf(shard, peel)`: 0 untouched to 1 gone.
    pub peel: f64,
}

/// One phrase of the caption.
#[derive(Debug, Clone, PartialEq)]
pub struct Phrase {
    pub text: String,
    pub alpha: f64,
}

/// The show's frame (dfo-scene's `Phase` and the weight).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NewEraState {
    pub weight: f64,
    pub flash: f64,
    pub screen_crack: f64,
    pub peel: f64,
    pub white: f64,
    pub caption: Vec<Phrase>,
}

impl NewEraState {
    /// Anything to draw at all (the JS hides its canvas otherwise).
    pub fn any(&self) -> bool {
        self.weight > 0.001
            && (self.flash > 0.002
                || self.screen_crack > 0.0
                || self.peel > 0.0
                || self.white > 0.002
                || self.caption.iter().any(|p| p.alpha > 0.001))
    }
}

fn keep_side(poly: &[Pt], way: Pt, cut: f64, above: bool) -> Vec<Pt> {
    let side = |p: Pt| (p.0 * way.0 + p.1 * way.1 - cut) * if above { -1.0 } else { 1.0 };
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (here, next) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sh, sn) = (side(here), side(next));
        if sh <= 0.0 {
            out.push(here);
        }
        if (sh <= 0.0) != (sn <= 0.0) {
            let k = sh / (sh - sn);
            out.push((here.0 + (next.0 - here.0) * k, here.1 + (next.1 - here.1) * k));
        }
    }
    out
}

/// `newEraPeelShape`: what is left of a shard peeled `k` along `way`, the flap folded back over it, and the fold.
pub fn new_era_peel_shape(poly: &[Pt], way: Pt, k: f64) -> (Vec<Pt>, Vec<Pt>, f64) {
    let along: Vec<f64> = poly.iter().map(|p| p.0 * way.0 + p.1 * way.1).collect();
    let low = along.iter().copied().fold(f64::INFINITY, f64::min);
    let high = along.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let fold = low + (high - low) * k.clamp(0.0, 1.0);
    let revealed = keep_side(poly, way, fold, false);
    let flap = revealed
        .iter()
        .map(|p| {
            let back = (fold - (p.0 * way.0 + p.1 * way.1)) * (1.0 + NEWERA_FLAP);
            (p.0 + way.0 * back, p.1 + way.1 * back)
        })
        .collect();
    (revealed, flap, fold)
}

/// The canvas's size for a `width` x `height` window.
pub fn canvas_size(width: f64, height: f64) -> (u32, u32) {
    let (w, h) = (width.max(1.0), height.max(1.0));
    let k = (NEWERA_CANVAS_MAX_W / w).min(1.0);
    ((w * k).round() as u32, (h * k).round() as u32)
}

const WHITE: [f64; 4] = [1.0, 1.0, 1.0, 1.0];

fn draw_white(c: &mut Canvas, white: f64) {
    let (w, h) = (c.width as f64, c.height as f64);
    if white >= 1.0 {
        c.clear(WHITE);
        return;
    }
    let diag = w.hypot(h);
    let hole = (1.0 - white) * diag * 0.8;
    let edge = diag * 0.25;
    for y in 0..c.height {
        for x in 0..c.width {
            let r = (x as f64 + 0.5 - w / 2.0).hypot(y as f64 + 0.5 - h / 2.0);
            // the radial gradient's alpha, cut out of the white (destination-out)
            let gone = if r <= hole { 1.0 } else { 1.0 - white * ((r - hole) / edge).min(1.0) };
            c.blend_px(x as usize, y as usize, [1.0, 1.0, 1.0, 1.0 - gone]);
        }
    }
}

fn draw_shards(c: &mut Canvas, s: &NewEraState, shards: &[ShardView]) {
    let (w, h) = (c.width as f64, c.height as f64);
    let mut cracks: Vec<(Vec<Pt>, f64)> = Vec::new();
    let paper = [NEWERA_PAPER[0], NEWERA_PAPER[1], NEWERA_PAPER[2], 1.0];
    for sh in shards {
        let poly: Vec<Pt> = sh.poly.iter().map(|p| (p.0 * w, p.1 * h)).collect();
        if sh.peel >= 1.0 {
            c.fill_poly(&poly, WHITE);
            continue;
        }
        if s.screen_crack > 0.0 {
            cracks.push((poly.clone(), ((s.screen_crack - sh.delay) / NEWERA_EDGE_S).min(1.0)));
        }
        if sh.peel <= 0.0 {
            continue;
        }
        let (wx, wy) = (sh.way.0 * w, sh.way.1 * h);
        let len = wx.hypot(wy);
        let len = if len > 0.0 { len } else { 1.0 };
        let (revealed, flap, _) = new_era_peel_shape(&poly, (wx / len, wy / len), sh.peel);
        if revealed.len() >= 3 {
            c.fill_poly(&revealed, WHITE);
            c.fill_poly(&flap, paper);
        }
    }
    let mut lines: Vec<(Pt, Pt)> = Vec::new();
    for (poly, open) in &cracks {
        if *open <= 0.0 {
            continue;
        }
        for i in 0..poly.len() {
            let (from, to) = (poly[i], poly[(i + 1) % poly.len()]);
            let on = |a: f64, b: f64, e: f64| (a - e).abs() < 0.5 && (b - e).abs() < 0.5;
            if on(from.0, to.0, 0.0) || on(from.0, to.0, w) || on(from.1, to.1, 0.0) || on(from.1, to.1, h) {
                continue;
            }
            lines.push((from, (from.0 + (to.0 - from.0) * open, from.1 + (to.1 - from.1) * open)));
        }
    }
    for (pen, col) in [(3.2, [10.0 / 255.0, 8.0 / 255.0, 6.0 / 255.0, 0.6]), (1.2, [1.0, 1.0, 1.0, 0.95])] {
        for (a, b) in &lines {
            c.stroke(&[*a, *b], pen, col);
        }
    }
}

/// The paper's picture for a `width` x `height` window (alpha already weighted), or `None` when nothing shows.
pub fn paint(s: &NewEraState, shards: &[ShardView], width: f64, height: f64) -> Option<UiImage> {
    if !s.any() {
        return None;
    }
    let (w, h) = canvas_size(width, height);
    let mut c = Canvas::new(w, h);
    if s.white > 0.002 {
        draw_white(&mut c, s.white);
    } else if s.peel > 0.0 || s.screen_crack > 0.0 {
        draw_shards(&mut c, s, shards);
    }
    if s.flash > 0.002 {
        c.fill_rect(0.0, 0.0, w as f64, h as f64, [1.0, 1.0, 1.0, s.flash.min(1.0)]);
    }
    let mut img = c.image();
    let weight = s.weight.clamp(0.0, 1.0);
    for px in img.rgba.chunks_exact_mut(4) {
        px[3] = (px[3] as f64 * weight).round() as u8;
    }
    Some(img)
}

/// The caption's phrases, centred one under another from 44% of the height, each at the show's weight. `face` should
/// be near 7.5% of the window's smaller side.
pub fn draw_words(out: &mut Quads, face: &WebFace, s: &NewEraState, width: f64, height: f64) {
    let weight = s.weight.clamp(0.0, 1.0);
    for (i, p) in s.caption.iter().enumerate() {
        if p.alpha <= 0.001 || p.text.is_empty() {
            continue;
        }
        let x = (width - face.width(&p.text)) / 2.0;
        let y = height * (0.44 + 0.13 * i as f64) - face.line_h / 2.0;
        face.draw(out, &p.text, x, y, [NEWERA_INK[0], NEWERA_INK[1], NEWERA_INK[2], p.alpha * weight]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_peel_folds_the_flap_back_past_the_fold() {
        let sq = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let (rev, flap, fold) = new_era_peel_shape(&sq, (1.0, 0.0), 0.4);
        assert_eq!(fold, 4.0);
        assert!(rev.iter().all(|p| p.0 <= 4.0));
        assert!(flap.iter().any(|p| p.0 > 4.0));
        assert_eq!(canvas_size(3200.0, 1800.0), (1600, 900));
    }

    #[test]
    fn nothing_paints_without_weight_and_the_white_closes_in() {
        let mut s = NewEraState { weight: 0.0, white: 1.0, ..Default::default() };
        assert!(paint(&s, &[], 64.0, 32.0).is_none());
        s.weight = 1.0;
        s.white = 0.5;
        let img = paint(&s, &[], 64.0, 32.0).unwrap();
        let alpha = |x: u32, y: u32| img.rgba[((y * 64 + x) * 4 + 3) as usize];
        assert_eq!(alpha(32, 16), 0, "the hole in the middle");
        assert!(alpha(0, 0) > 0, "white at the corners");
    }
}
