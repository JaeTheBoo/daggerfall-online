//! The professions in the world's face, ported from `src/ui/professions/profHud.js` with its places from
//! `src/ui/enhanced/enhancedPlusStyle.js`'s PROF_CSS: the prompt above the hotbar ("[E] Pick Red Rose - Herbalism 34"), the toasts on
//! the right (four at most, three seconds each), the chip under the compass and a rank's banner. The act on the
//! crosshair is [`super::reticle`]. The toasts' queue is the JS's pure law; the rest draws what the host hands it.

use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

use super::reticle::{BRASS_HI, INK, PARCH};

/// `PROF_TOASTS_MAX`, `PROF_TOAST_S`, `PROF_BANNER_S`.
pub const PROF_TOASTS_MAX: usize = 4;
pub const PROF_TOAST_S: f64 = 3.0;
pub const PROF_BANNER_S: f64 = 4.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub text: String,
    pub left: f64,
    pub keep: bool,
}

/// `createToastQueue`: `push` a line (past `max` the oldest unkept goes), `tick` ages them.
#[derive(Debug, Clone, PartialEq)]
pub struct ToastQueue {
    pub max: usize,
    pub ttl: f64,
    seq: u64,
    rows: Vec<Toast>,
}

impl Default for ToastQueue {
    fn default() -> Self {
        ToastQueue { max: PROF_TOASTS_MAX, ttl: PROF_TOAST_S, seq: 0, rows: Vec::new() }
    }
}

impl ToastQueue {
    pub fn push(&mut self, text: &str, keep: bool) {
        let t = text.trim();
        if t.is_empty() {
            return;
        }
        self.seq += 1;
        self.rows.push(Toast { id: self.seq, text: t.into(), left: self.ttl, keep });
        while self.rows.len() > self.max {
            let i = self.rows.iter().position(|r| !r.keep).unwrap_or(0);
            self.rows.remove(i);
        }
    }

    pub fn tick(&mut self, dt: f64) {
        let step = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        for r in &mut self.rows {
            r.left -= step;
        }
        self.rows.retain(|r| r.left > 0.0);
    }

    pub fn lines(&self) -> &[Toast] {
        &self.rows
    }

    pub fn clear(&mut self) {
        self.rows.clear();
    }
}

/// `setPrompt`'s `{ key, verb, rest, alt }`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Prompt {
    pub key: String,
    pub verb: String,
    pub rest: String,
    pub alt: String,
}

/// The prompt's dim words and the chip's ground.
const DIM: [f64; 4] = [0xb9 as f64 / 255.0, 0xab as f64 / 255.0, 0x93 as f64 / 255.0, 1.0];
const GROUND: [f64; 4] = [10.0 / 255.0, 8.0 / 255.0, 6.0 / 255.0, 0.78];

/// The HUD's own state: the toasts, the prompt, the chip and the banner's time.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProfHud {
    pub toasts: ToastQueue,
    pub prompt: Option<Prompt>,
    pub chip: String,
    banner: String,
    banner_left: f64,
}

impl ProfHud {
    pub fn toast(&mut self, text: &str, keep: bool) {
        self.toasts.push(text, keep);
    }

    pub fn banner(&mut self, text: &str) {
        self.banner = text.into();
        self.banner_left = if text.is_empty() { 0.0 } else { PROF_BANNER_S };
    }

    pub fn banner_text(&self) -> &str {
        &self.banner
    }

    /// Every frame: the toasts and the banner age.
    pub fn frame(&mut self, dt: f64) {
        self.toasts.tick(dt);
        if self.banner_left > 0.0 {
            self.banner_left -= dt.max(0.0);
            if self.banner_left <= 0.0 {
                self.banner.clear();
            }
        }
    }

    /// Draws the faces over a `width` x `height` window at HUD scale `scale` (the font's pixel in window pixels).
    pub fn draw(&self, out: &mut Quads, width: f64, height: f64, scale: f64, font: &Font) {
        let fh = font.fnt.fixed_height as f64 * scale;
        let w = |t: &str| measure_text(&font.fnt, t) * scale;
        let ground = |out: &mut Quads, x: f64, y: f64, w: f64, h: f64| {
            out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color: GROUND });
        };
        let text = |out: &mut Quads, t: &str, x: f64, y: f64, c: [f64; 4]| {
            draw_text(out, font, t, x + scale, y + scale, scale, INK);
            draw_text(out, font, t, x, y, scale, c)
        };
        if let Some(p) = &self.prompt {
            let key = format!("[{}]", p.key);
            let verb = format!(" {}", p.verb);
            let rest = if p.rest.is_empty() { String::new() } else { format!(" - {}", p.rest) };
            let alt = if p.alt.is_empty() { String::new() } else { format!("   {}", p.alt) };
            let total = w(&key) + w(&verb) + w(&rest) + w(&alt);
            let (mut x, y) = ((width - total) / 2.0, height - 96.0 * scale / 2.0 - fh);
            ground(out, x - 4.0 * scale, y - 2.0 * scale, total + 8.0 * scale, fh + 4.0 * scale);
            x += text(out, &key, x, y, BRASS_HI);
            x += text(out, &verb, x, y, PARCH);
            x += text(out, &rest, x, y, DIM);
            text(out, &alt, x, y, DIM);
        }
        let mut y = height * 0.34;
        for t in self.toasts.lines() {
            let tw = w(&t.text);
            let x = width - 12.0 - tw - 10.0 * scale;
            let alpha = if t.left < 0.4 { 0.4 } else { 1.0 };
            ground(out, x - 10.0 * scale, y, tw + 20.0 * scale, fh + 6.0 * scale);
            out.push(Quad {
                tex: None,
                x: x - 10.0 * scale,
                y,
                w: 2.0,
                h: fh + 6.0 * scale,
                uv: FULL_UV,
                color: BRASS_HI,
            });
            let mut c = PARCH;
            c[3] = alpha;
            text(out, &t.text, x, y + 3.0 * scale, c);
            y += fh + 10.0 * scale;
        }
        if !self.chip.is_empty() {
            let tw = w(&self.chip);
            let (x, y) = ((width - tw) / 2.0, 52.0);
            ground(out, x - 10.0 * scale, y - scale, tw + 20.0 * scale, fh + 2.0 * scale);
            text(out, &self.chip, x, y, PARCH);
        }
        if !self.banner.is_empty() {
            let s = scale * 2.0;
            let tw = measure_text(&font.fnt, &self.banner) * s;
            let (x, y) = ((width - tw) / 2.0, height * 0.22);
            let bh = font.fnt.fixed_height as f64 * s;
            ground(out, x - 24.0 * scale, y - 8.0 * scale, tw + 48.0 * scale, bh + 16.0 * scale);
            draw_text(out, font, &self.banner, x + s, y + s, s, INK);
            draw_text(out, font, &self.banner, x, y, s, BRASS_HI);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_lines_outlast_unkept_past_four() {
        let mut q = ToastQueue::default();
        q.push("+3 Red Roses to your Stores", true);
        for t in ["a", "b", "c", "d"] {
            q.push(t, false);
        }
        let lines: Vec<_> = q.lines().iter().map(|l| l.text.as_str()).collect();
        assert_eq!(lines, ["+3 Red Roses to your Stores", "b", "c", "d"]);
        q.push("  ", false);
        assert_eq!(q.lines().len(), 4);
        q.tick(2.9);
        assert_eq!(q.lines().len(), 4);
        q.tick(0.2);
        assert!(q.lines().is_empty());
    }

    #[test]
    fn the_banner_stands_four_seconds() {
        let mut h = ProfHud::default();
        h.banner("Journeyman");
        h.frame(3.9);
        assert_eq!(h.banner_text(), "Journeyman");
        h.frame(0.2);
        assert_eq!(h.banner_text(), "");
    }
}
