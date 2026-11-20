//! The spyglass's view (`src/ui/spyglassView.js`): while the glass is up the world is seen through a dark tube with a
//! ring, four hairs and a pip at its heart; under the pip, the card of the ship the glass holds; at the foot, the
//! magnification and the presses that turn and lower it.
//!
//! The view math the camera reads (the lens's ease, the field, the near plane that looks past my own ship) is here
//! too, as in the JS. The card's words, its tone and its study come from the host (the JS's shipKnowledge glassCard).

use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::native::Metrics;
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::Quads;
use dfo_ui_world::canvas::{hex, Canvas, Rgba};
use dfo_ui_world::gate::{fade, Hud};
use dfo_ui_world::kit::draw_art;

/// The share of the view's shorter side the glass's circle spans.
pub const GLASS_FIELD: f64 = 0.92;
/// The lens eases to its magnification (and home) over about this long (s).
pub const GLASS_EASE_S: f64 = 0.12;
pub const GLASS_NEAR_MIN: f64 = 0.2;
pub const GLASS_NEAR_MAX: f64 = 120.0;
pub const GLASS_CLEAR_PAD: f64 = 0.5;
pub const GLASS_SEA_MARGIN: f64 = 0.6;
pub const GLASS_SEA_SHARE: f64 = 0.85;

/// What the held ship is to me; its name wears the tone's colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassTone {
    Hostile,
    Pirate,
    Friendly,
    #[default]
    Neutral,
    Unknown,
}

impl GlassTone {
    pub fn color(self) -> Rgba {
        hex(
            match self {
                GlassTone::Hostile => 0xe8705e,
                GlassTone::Pirate => 0xd9a05a,
                GlassTone::Friendly => 0x9fd69a,
                GlassTone::Neutral => 0xe6dcb8,
                GlassTone::Unknown => 0xb8c2ca,
            },
            1.0,
        )
    }
}

/// `easeLens`: `lens` toward `want` (1: no glass) over [`GLASS_EASE_S`], snapped home within a hair.
pub fn ease_lens(lens: f64, want: f64, dt: f64) -> f64 {
    let next = lens + (want - lens) * (1.0 - (-dt.max(0.0) / GLASS_EASE_S).exp());
    if (want - next).abs() < 0.01 {
        want
    } else {
        next
    }
}

/// `glassFov`: the vertical field through the glass; a glass of x4 shows a quarter of the eye's height.
pub fn glass_fov(fov: f64, lens: f64) -> f64 {
    if lens > 1.0 {
        2.0 * ((fov / 2.0).tan() / lens).atan()
    } else {
        fov
    }
}

/// `glassLookScale`: the look slowed by the magnification, so a held ship stays on the pip.
pub fn glass_look_scale(lens: f64) -> f64 {
    1.0 / lens.max(1.0)
}

/// `glassNear`'s inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearIn {
    pub lens: f64,
    pub zoom: f64,
    pub fov_y: f64,
    pub pitch: f64,
    pub eye_over_sea: f64,
    /// How deep my own ship reaches into the view ([`glass_clear_depth`]); 0 aboard nothing.
    pub own: f64,
}

/// `glassNear`: the near plane stands out past my own ship as the lens comes in, never so far the sea at the view's
/// foot is cut.
pub fn glass_near(n: NearIn) -> f64 {
    if n.lens.is_nan() || n.lens <= 1.0 || n.zoom.is_nan() || n.zoom <= 1.0 || n.own.is_nan() || n.own <= 0.0 {
        return GLASS_NEAR_MIN;
    }
    let t = ((n.lens - 1.0) / (n.zoom - 1.0)).min(1.0);
    let half = n.fov_y / 2.0;
    let dip = half - n.pitch;
    let h = n.eye_over_sea - GLASS_SEA_MARGIN;
    let mut reach = GLASS_NEAR_MAX.min(n.own + GLASS_CLEAR_PAD);
    if dip > 1e-3 {
        reach = if h > 0.0 { reach.min(GLASS_SEA_SHARE * h * half.cos() / dip.sin()) } else { GLASS_NEAR_MIN };
    }
    GLASS_NEAR_MIN + (reach.max(GLASS_NEAR_MIN) - GLASS_NEAR_MIN) * t
}

/// An oriented box: centre, three unit axes and their half-lengths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassBox {
    pub c: [f64; 3],
    pub ax: [f64; 3],
    pub ay: [f64; 3],
    pub az: [f64; 3],
    pub h: [f64; 3],
}

const BOX_FACES: [[usize; 4]; 6] = [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]];

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `glassClearDepth`: how deep along the look a box reaches into the square about the glass's view (`field` its
/// half-angle); 0 where none of it is. Each face is cut to the view's four sides and its deepest corner taken.
pub fn glass_clear_depth(b: &GlassBox, eye: [f64; 3], yaw: f64, pitch: f64, field: f64) -> f64 {
    if field.is_nan() || field <= 0.0 {
        return 0.0;
    }
    let (sy, cy, sp, cp) = (yaw.sin(), yaw.cos(), pitch.sin(), pitch.cos());
    let f = [sy * cp, sp, cy * cp];
    let r = [cy, 0.0, -sy];
    let u = [-sy * sp, cp, -cy * sp];
    let k = field.min(1.5).tan();
    let sign = |bit: bool| if bit { 1.0 } else { -1.0 };
    let pts: Vec<[f64; 3]> = (0..8)
        .map(|i| {
            let w: [f64; 3] = std::array::from_fn(|d| {
                b.c[d] - eye[d]
                    + sign(i & 1 != 0) * b.ax[d] * b.h[0]
                    + sign(i & 2 != 0) * b.ay[d] * b.h[1]
                    + sign(i & 4 != 0) * b.az[d] * b.h[2]
            });
            [dot(w, r), dot(w, u), dot(w, f)]
        })
        .collect();
    let sides = [[1.0, 0.0, -k], [-1.0, 0.0, -k], [0.0, 1.0, -k], [0.0, -1.0, -k]];
    let mut deepest: f64 = 0.0;
    for face in BOX_FACES {
        let mut poly: Vec<[f64; 3]> = face.iter().map(|&i| pts[i]).collect();
        for n in sides {
            let mut kept = Vec::new();
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                let (da, db) = (dot(n, a), dot(n, b));
                if da <= 0.0 {
                    kept.push(a);
                }
                if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
                    let t = da / (da - db);
                    kept.push(std::array::from_fn(|d| a[d] + (b[d] - a[d]) * t));
                }
            }
            poly = kept;
            if poly.is_empty() {
                break;
            }
        }
        deepest = poly.iter().fold(deepest, |m, p| m.max(p[2]));
    }
    deepest
}

/// `glassEyeOverSea`: the eye's height over where the view's lower edge meets the sea, or the ground there where it
/// stands higher (`ground_at(x, z)`; a non-finite answer is open sea).
#[allow(clippy::too_many_arguments)]
pub fn glass_eye_over_sea(
    eye_x: f64,
    eye_z: f64,
    yaw: f64,
    eye_y: f64,
    sea_y: f64,
    fov_y: f64,
    pitch: f64,
    ground_at: Option<&dyn Fn(f64, f64) -> f64>,
) -> f64 {
    let h = eye_y - sea_y;
    let dip = fov_y / 2.0 - pitch;
    let Some(ground_at) = ground_at.filter(|_| h > 0.0 && dip > 1e-3) else { return h };
    let run = h / dip.tan();
    let g = ground_at(eye_x + yaw.sin() * run, eye_z + yaw.cos() * run);
    eye_y - if g.is_finite() { sea_y.max(g) } else { sea_y }
}

/// The presses the foot names: the one that lowers the glass, and the pad's that magnifies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlassKeys {
    pub glass: Option<String>,
    pub zoom: Option<String>,
}

/// `glassFootWords`: the magnification, then how to turn and lower the glass. Under a finger the buttons say it.
pub fn glass_foot_words(zoom: f64, keys: &GlassKeys, touch: bool, pad: bool) -> String {
    let x = format!("x{}", zoom.round());
    if touch {
        return x;
    }
    let magnify = if pad { keys.zoom.as_ref().map(|k| format!("{k}: magnify")) } else { Some("Wheel: magnify".into()) };
    let lower = keys.glass.as_ref().map_or("Lower the glass".into(), |k| format!("{k}: lower the glass"));
    [Some(x), magnify, Some(lower)].into_iter().flatten().collect::<Vec<_>>().join(" - ")
}

/// `nextGlassZoom`: x2, x4, x8 and back to x2.
pub fn next_glass_zoom(zoom: f64) -> f64 {
    if zoom >= 8.0 {
        2.0
    } else if zoom >= 4.0 {
        8.0
    } else {
        4.0
    }
}

/// The card of the ship the glass holds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlassCard {
    pub title: String,
    pub tone: GlassTone,
    pub sub: String,
    /// 0..1; the bar shows until she is fully made out.
    pub study: f64,
    pub rows: Vec<(String, String)>,
    pub hint: String,
}

/// The glass this frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlassModel {
    pub card: Option<GlassCard>,
    pub zoom: f64,
}

/// A finger's press on the foot's buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpyglassRequest {
    Magnify,
    Lower,
}

const INK: u32 = 0xe6dcb8;
const BRASS: u32 = 0xc9a25c;
const DARK: u32 = 0x050608;

/// The tube, its ring and the pip baked for a `w` x `h` strip; the host uploads it once a size (and a `held`).
pub fn tube_image(w: u32, h: u32, held: bool) -> UiImage {
    let mut c = Canvas::new(w, h);
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    let side = w.min(h) as f64;
    let m = side / 100.0;
    let edge = side / 2.0; // closest-side
    let f = (GLASS_FIELD * 100.0).round() / 100.0;
    let ring = GLASS_FIELD * 50.0 * m;
    for y in 0..h as usize {
        for x in 0..w as usize {
            let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt() / edge;
            let a = if d <= f - 0.04 {
                0.0
            } else if d <= f {
                0.86 * (d - (f - 0.04)) / 0.04
            } else if d <= f + 0.03 {
                0.86 + 0.14 * (d - f) / 0.03
            } else {
                1.0
            };
            // the ring's inner shade, its 6m blur read as a ramp
            let r = d * edge;
            let shade = if r < ring && r > ring - 6.0 * m { 0.55 * (1.0 - (ring - r) / (6.0 * m)) } else { 0.0 };
            let a = a.max(if r < ring { shade } else { 0.0 });
            if a > 0.0 {
                c.blend_px(x, y, hex(DARK, a));
            }
        }
    }
    c.stroke_circle((cx, cy), ring - 1.0, 2.0, hex(BRASS, 0.55));
    let pen = if held { 2.0 } else { 1.0 };
    c.stroke_circle((cx, cy), 0.8 * m + pen / 2.0, pen, hex(INK, if held { 0.95 } else { 0.8 }));
    c.image()
}

/// The glass's window. `taps` hold a finger's presses until the host reads them.
#[derive(Debug, Clone, Default)]
pub struct SpyglassView {
    buttons: Vec<([f64; 4], SpyglassRequest)>,
}

impl SpyglassView {
    /// A finger at window `(x, y)` on a foot button.
    pub fn press(&self, x: f64, y: f64) -> Option<SpyglassRequest> {
        self.buttons
            .iter()
            .find(|([bx, by, bw, bh], _)| x >= *bx && y >= *by && x < bx + bw && y < by + bh)
            .map(|b| b.1)
    }

    /// Draws the glass over `rect` (the world's strip, window pixels). `tube` is [`tube_image`] for that size.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        font: &Font,
        hud: Hud,
        rect: [f64; 4],
        tube: Option<Art>,
        model: &GlassModel,
        keys: &GlassKeys,
        touch: bool,
        pad: bool,
    ) {
        self.buttons.clear();
        let [rx, ry, rw, rh] = rect;
        let m = rw.min(rh) / 100.0;
        let (cx, cy) = ((rx + rw / 2.0).floor(), (ry + rh / 2.0).floor());
        if let Some(t) = tube {
            draw_art(out, t, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, rect);
        }
        let hair = hex(INK, 0.7);
        let shadow = hex(DARK, 0.35);
        for [x, y, w, h] in [
            [cx - 30.0 * m, cy, 27.0 * m, 1.0],
            [cx + 3.0 * m, cy, 27.0 * m, 1.0],
            [cx, cy - 30.0 * m, 1.0, 27.0 * m],
            [cx, cy + 3.0 * m, 1.0, 27.0 * m],
        ] {
            hud.frame(out, [x - 1.0, y - 1.0, w + 2.0, h + 2.0], 1.0, shadow);
            hud.rect(out, x, y, w, h, hair);
        }

        // the foot: its bottom 2m above the circle's
        let foot = glass_foot_words(model.zoom, keys, touch, pad);
        let s12 = 12.0 / 13.0;
        let fh = hud.line_h(font, s12);
        let bottom = cy + GLASS_FIELD * 50.0 * m - 2.0 * m;
        let tw = hud.text_w(font, &foot, s12);
        let btn = |label: &str| hud.text_w(font, label, 1.0) + hud.css(24.0);
        let total = if touch { tw + hud.css(10.0) * 2.0 + btn("Magnify") + btn("Lower") } else { tw };
        let mut x = cx - total / 2.0;
        let ink = fade(hex(INK, 1.0), 0.85);
        if touch {
            let bh = hud.line_h(font, 1.0) + hud.css(12.0);
            let ty = bottom - bh + (bh - fh) / 2.0;
            hud.text(out, font, &foot, x, ty, s12, ink);
            x += tw;
            for (label, req) in [("Magnify", SpyglassRequest::Magnify), ("Lower", SpyglassRequest::Lower)] {
                x += hud.css(10.0);
                let b = [x, bottom - bh, btn(label), bh];
                hud.rect(out, b[0], b[1], b[2], b[3], hex(0x0a0c10, 0.8));
                hud.frame(out, b, 1.0, hex(BRASS, 0.7));
                hud.text(out, font, label, x + hud.css(12.0), b[1] + hud.css(6.0), 1.0, hex(INK, 1.0));
                self.buttons.push((b, req));
                x += b[2];
            }
        } else {
            hud.text(out, font, &foot, x, bottom - fh, s12, ink);
        }

        let Some(c) = &model.card else { return };
        self.draw_card(out, font, hud, cx, cy + 8.0 * m, (40.0 * m).max(hud.css(260.0)) + hud.css(20.0) + 2.0, c);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_card(&self, out: &mut Quads, font: &Font, hud: Hud, cx: f64, top: f64, w: f64, c: &GlassCard) {
        let (s17, s12) = (17.0 / 13.0, 12.0 / 13.0);
        let (pad_x, pad_t, pad_b) = (hud.css(10.0), hud.css(8.0), hud.css(9.0));
        let line12 = hud.line_h(font, s12);
        let study = c.study.clamp(0.0, 1.0);
        let inner = w - 2.0 - 2.0 * pad_x;
        let hint = if c.hint.is_empty() { Vec::new() } else { wrap_text(&font.fnt, &c.hint, inner / (hud.u * s12)) };
        let label_w = c.rows.iter().map(|(l, _)| hud.text_w(font, l, s12)).fold(0.0, f64::max);
        let mut h = pad_t + hud.css(17.0 * 1.15) + hud.css(2.0) + line12;
        if study < 1.0 {
            h += hud.css(13.0);
        }
        if !c.rows.is_empty() {
            h += hud.css(4.0) + c.rows.len() as f64 * (line12 + hud.css(2.0)) - hud.css(2.0);
        }
        if !hint.is_empty() {
            h += hud.css(6.0) + hint.len() as f64 * line12;
        }
        h += pad_b;
        let x = (cx - w / 2.0).floor();
        hud.rect(out, x, top, w, h, hex(0x0a0c10, 0.72));
        hud.frame(out, [x, top, w, h], 1.0, hex(BRASS, 0.55));
        let ink = hex(INK, 1.0);
        let lx = x + 1.0 + pad_x;
        let mut y = top + 1.0 + pad_t;
        hud.text(out, font, &hud.fit(font, &c.title, s17, inner), lx, y, s17, c.tone.color());
        y += hud.css(17.0 * 1.15) + hud.css(2.0);
        hud.text(out, font, &hud.fit(font, &c.sub, s12, inner), lx, y, s12, fade(ink, 0.8));
        y += line12;
        if study < 1.0 {
            y += hud.css(6.0);
            let bar = hud.css(3.0);
            hud.rect(out, lx, y, inner, bar, hex(INK, 0.15));
            hud.rect(out, lx, y, (inner * (study * 100.0).round() / 100.0).floor(), bar, hex(BRASS, 1.0));
            y += bar + hud.css(4.0);
        }
        if !c.rows.is_empty() {
            y += hud.css(4.0);
            for (label, text) in &c.rows {
                hud.text(out, font, label, lx, y, s12, fade(ink, 0.7));
                let vx = lx + label_w + hud.css(10.0);
                hud.text(out, font, &hud.fit(font, text, s12, lx + inner - vx), vx, y, s12, ink);
                y += line12 + hud.css(2.0);
            }
            y -= hud.css(2.0);
        }
        if !hint.is_empty() {
            y += hud.css(6.0);
            for line in &hint {
                hud.text(out, font, line, lx, y, s12, hex(BRASS, 1.0));
                y += line12;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lens_math_matches_the_js() {
        assert_eq!(ease_lens(3.995, 4.0, 0.016), 4.0);
        let e = ease_lens(1.0, 4.0, 0.12);
        assert!((e - (1.0 + 3.0 * (1.0 - (-1.0f64).exp()))).abs() < 1e-12);
        assert_eq!(glass_fov(1.0, 1.0), 1.0);
        assert!((glass_fov(1.0, 4.0) - 2.0 * (0.5f64.tan() / 4.0).atan()).abs() < 1e-12);
        assert_eq!(glass_look_scale(0.5), 1.0);
        assert_eq!(next_glass_zoom(2.0), 4.0);
        assert_eq!(next_glass_zoom(4.0), 8.0);
        assert_eq!(next_glass_zoom(8.0), 2.0);
        let n = NearIn { lens: 4.0, zoom: 4.0, fov_y: 0.2, pitch: 0.5, eye_over_sea: 10.0, own: 30.0 };
        assert_eq!(glass_near(n), 30.5);
        assert_eq!(glass_near(NearIn { own: 0.0, ..n }), GLASS_NEAR_MIN);
        assert_eq!(glass_near(NearIn { lens: 2.5, ..n }), GLASS_NEAR_MIN + 30.3 * 0.5);
    }

    #[test]
    fn clear_depth_and_eye() {
        // a 2 m cube 10 m dead ahead: its far face at 11 m
        let b = GlassBox {
            c: [0.0, 0.0, 10.0],
            ax: [1.0, 0.0, 0.0],
            ay: [0.0, 1.0, 0.0],
            az: [0.0, 0.0, 1.0],
            h: [1.0; 3],
        };
        assert!((glass_clear_depth(&b, [0.0; 3], 0.0, 0.0, 0.5) - 11.0).abs() < 1e-9);
        // behind the eye: nothing
        let back = GlassBox { c: [0.0, 0.0, -10.0], ..b };
        assert_eq!(glass_clear_depth(&back, [0.0; 3], 0.0, 0.0, 0.5), 0.0);
        let shore = |_: f64, _: f64| 4.0;
        assert_eq!(glass_eye_over_sea(0.0, 0.0, 0.0, 10.0, 0.0, 1.0, 0.0, Some(&shore)), 6.0);
        assert_eq!(glass_eye_over_sea(0.0, 0.0, 0.0, 10.0, 0.0, 1.0, 0.0, None), 10.0);
    }

    #[test]
    fn foot_words() {
        let keys = GlassKeys { glass: Some("G".into()), zoom: None };
        assert_eq!(glass_foot_words(4.0, &keys, false, false), "x4 - Wheel: magnify - G: lower the glass");
        assert_eq!(glass_foot_words(8.0, &keys, false, true), "x8 - G: lower the glass");
        assert_eq!(glass_foot_words(2.0, &GlassKeys::default(), true, false), "x2");
        assert_eq!(glass_foot_words(2.0, &GlassKeys::default(), false, false), "x2 - Wheel: magnify - Lower the glass");
    }

    #[test]
    fn touch_buttons_answer() {
        let font = crate::test_font();
        let mut v = SpyglassView::default();
        let model = GlassModel { card: Some(GlassCard { title: "Gull".into(), ..GlassCard::default() }), zoom: 4.0 };
        let mut out = Quads::default();
        v.draw(
            &mut out,
            &font,
            Hud::new(960.0, 600.0),
            [0.0, 0.0, 960.0, 600.0],
            None,
            &model,
            &GlassKeys::default(),
            true,
            false,
        );
        let b = v.buttons[1].0;
        assert_eq!(v.press(b[0] + 1.0, b[1] + 1.0), Some(SpyglassRequest::Lower));
        assert_eq!(v.press(0.0, 0.0), None);
        let img = tube_image(40, 30, true);
        assert_eq!((img.width, img.height), (40, 30));
        assert_eq!(img.rgba[3], 255); // a corner is the tube's full dark
    }
}
