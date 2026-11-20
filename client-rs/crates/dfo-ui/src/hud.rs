//! The classic HUD, ported from `src/ui/hud/`: the vitals bars (hud.js + hudVitals.js), the compass (hud.js
//! drawCompassStrip), the crosshair (hudCrosshair.js) and the popup message rows (hudText.js, DFU's PopupText).
//!
//! It reads the game through [`HudState`], which the network and rules crates implement; the HUD only shows it.
//!
//! Not ported yet: the vitals' loss and gain trails and their smoothing (the bars show the live ratio at once), the
//! breath and grip bars, the arrow count, the compass's Detect, party and quest marks, the interaction-mode icon,
//! the active-spell rows, the large HUD and the enhanced skin.

use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_render::Gpu;

use crate::gpu::UiRenderer;
use crate::image::img_rgba;
use crate::native::{native_metrics, DEFAULT_TEXT_COLOR, NATIVE_W};
use crate::text::{draw_text, measure_text, Font};
use crate::{Quad, Quads, TexId};

/// HUDVitals.borderSize: 10 window pixels at every scale.
pub const HUD_BORDER: f64 = 10.0;
pub const HUD_NATIVE_BAR_WIDTH: f64 = 4.0;
pub const HUD_BAR_STRIDE: f64 = HUD_NATIVE_BAR_WIDTH * 2.0;
pub const COMPASS_BOX_OUTLINE: f64 = 2.0;
pub const COMPASS_BOX_INTERIOR: f64 = 64.0;
/// The strip's tail repeats its head, so the 64 px window never wraps.
pub const COMPASS_NON_WRAPPED: f64 = 258.0;
pub const CROSSHAIR_ARM: f64 = 4.0;
pub const CROSSHAIR_THICK: f64 = 1.0;
pub const CROSSHAIR_COLOR: [f64; 4] = [0.86, 0.82, 0.68, 0.85];

/// What the HUD shows, read once a frame. The server decides these values; the client only displays them.
pub trait HudState {
    /// `(current, max)` health.
    fn health(&self) -> (f64, f64);
    /// `(current, max)` fatigue.
    fn fatigue(&self) -> (f64, f64);
    /// `(current, max)` magicka.
    fn magicka(&self) -> (f64, f64);
    /// The camera's heading as a fraction of a turn (0 north, 0.25 east); any value, it wraps.
    fn heading01(&self) -> f64;
    /// The GUI/Crosshair setting.
    fn crosshair_enabled(&self) -> bool {
        true
    }
    /// A freed mouse cursor hides the crosshair.
    fn cursor_active(&self) -> bool {
        false
    }
}

/// `hudScale`: classic pixels to window pixels, the 320x200 screen fitted inside the window, at least 1.
pub fn hud_scale(width: f64, height: f64) -> f64 {
    (width / 320.0).min(height / 200.0).floor().max(1.0)
}

/// `compassScroll`: the strip's left edge in texels for a heading.
pub fn compass_scroll(heading01: f64) -> f64 {
    (COMPASS_NON_WRAPPED * (((heading01 % 1.0) + 1.0) % 1.0)).trunc()
}

/// Unity's Mathf.Round: halves round to the even neighbour.
pub fn mathf_round(v: f64) -> f64 {
    let f = v.floor();
    let d = v - f;
    // above a half, or exactly a half from an odd floor, rounds up
    if d > 0.5 || (d == 0.5 && f % 2.0 != 0.0) {
        f + 1.0
    } else {
        f
    }
}

/// `barFill`: the drawn fraction (0 when max is 0) and the source window `(v0, v1)` of a bottom-anchored bar.
pub fn bar_fill(current: f64, max: f64) -> (f64, f64, f64) {
    let ratio = if max > 0.0 { (current / max).clamp(0.0, 1.0) } else { 0.0 };
    (ratio, 1.0 - ratio, 1.0)
}

/// One uploaded picture and its classic size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Art {
    pub tex: TexId,
    pub w: f64,
    pub h: f64,
}

/// The five classic HUD pictures.
pub struct HudArt {
    pub health: Art,
    pub fatigue: Art,
    pub magicka: Art,
    pub compass: Art,
    pub compass_box: Art,
}

impl HudArt {
    /// `loadHud`: MAIN03I0 (health), MAIN04I0 (fatigue), MAIN05I0 (magicka), COMPASS and COMPBOX, read by `read`
    /// (an ARENA2 file's bytes by name) and drawn with `palette` (the game passes ART_PAL.COL).
    pub fn load(
        gpu: &Gpu,
        ui: &mut UiRenderer,
        read: impl Fn(&str) -> Option<Vec<u8>>,
        palette: &DfPalette,
    ) -> Result<HudArt, String> {
        let mut one = |name: &str| -> Result<Art, String> {
            let bytes = read(name).ok_or_else(|| format!("{name} is missing"))?;
            let img = ImgFile::load(&bytes, name, Some(palette.clone())).map_err(|e| format!("{name}: {e}"))?;
            let pic = img_rgba(&img)
                .filter(|p| p.width > 0 && p.height > 0)
                .ok_or_else(|| format!("{name} has no picture"))?;
            let tex = ui.upload(gpu, pic.width, pic.height, &pic.rgba);
            Ok(Art { tex, w: pic.width as f64, h: pic.height as f64 })
        };
        Ok(HudArt {
            health: one("MAIN03I0.IMG")?,
            fatigue: one("MAIN04I0.IMG")?,
            magicka: one("MAIN05I0.IMG")?,
            compass: one("COMPASS.IMG")?,
            compass_box: one("COMPBOX.IMG")?,
        })
    }
}

fn solid(x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) -> Quad {
    Quad { tex: None, x, y, w, h, uv: crate::FULL_UV, color }
}

/// The HUD for one `width` x `height` window frame: the vitals bottom-left, the compass in the bottom-right corner
/// and the crosshair at the centre, in the JS's draw order.
pub fn draw_hud(out: &mut Quads, art: &HudArt, state: &dyn HudState, width: f64, height: f64) {
    let s = hud_scale(width, height);
    let bottom = height - HUD_BORDER;
    let mut x = HUD_BORDER;
    for (img, (cur, max)) in
        [(art.health, state.health()), (art.fatigue, state.fatigue()), (art.magicka, state.magicka())]
    {
        let (rw, rh) = (img.w * s, img.h * s);
        let a = cur / max;
        let a = if a.is_nan() { 0.0 } else { a.clamp(0.0, 1.0) };
        if a > 0.0 {
            // VerticalProgress rounds the drawn height to whole window pixels; the source window is not rounded
            let h = mathf_round(rh * a);
            out.push(Quad {
                tex: Some(img.tex),
                x,
                y: bottom - h,
                w: rw,
                h,
                uv: [0.0, 1.0 - a, 1.0, 1.0],
                color: crate::WHITE,
            });
        }
        x += HUD_BAR_STRIDE * s;
    }

    let (bw, bh) = (art.compass_box.w * s, art.compass_box.h * s);
    draw_compass_strip(out, art.compass, art.compass_box, width - bw, height - bh, s, state.heading01());

    if !state.cursor_active() && state.crosshair_enabled() {
        let (cx, cy) = (width / 2.0, height / 2.0);
        let (arm, th) = (CROSSHAIR_ARM * s, CROSSHAIR_THICK * s);
        out.push(solid(cx - arm, cy - th / 2.0, arm * 2.0, th, CROSSHAIR_COLOR));
        out.push(solid(cx - th / 2.0, cy - arm, th, arm * 2.0, CROSSHAIR_COLOR));
    }
}

/// `drawCompassStrip`: the strip scrolled to `heading01` inside its box, the box's top-left at window `(x, y)`.
pub fn draw_compass_strip(out: &mut Quads, strip: Art, box_: Art, x: f64, y: f64, s: f64, heading01: f64) {
    let (bw, bh) = (box_.w * s, box_.h * s);
    let scroll = compass_scroll(heading01);
    out.push(Quad {
        tex: Some(strip.tex),
        x: x + COMPASS_BOX_OUTLINE * s,
        y: y + COMPASS_BOX_OUTLINE * s,
        w: bw - COMPASS_BOX_OUTLINE * 2.0 * s,
        h: strip.h * s,
        uv: [scroll / strip.w, 0.0, (scroll + COMPASS_BOX_INTERIOR) / strip.w, 1.0],
        color: crate::WHITE,
    });
    out.push(Quad { tex: Some(box_.tex), x, y, w: bw, h: bh, uv: crate::FULL_UV, color: crate::WHITE });
}

pub const HUD_TEXT_POP_DELAY: f64 = 1.0;
pub const HUD_TEXT_MAX_ROWS: usize = 7;
pub const HUD_TEXT_SPACING: f64 = 1.0;
pub const HUD_TEXT_RUBBERBAND: f64 = 0.8;
pub const HUD_TEXT_TOP: f64 = 4.0;

/// The popup message rows at the top of the screen (DFU's PopupText): one timer for the front row; each time it
/// passes -1 s the front row pops and the block slides up. More than 7 rows run the clock faster.
#[derive(Debug, Clone, PartialEq)]
pub struct HudText {
    pub lines: Vec<String>,
    pub timer: f64,
    pub next_pop_delay: f64,
}

impl Default for HudText {
    fn default() -> Self {
        HudText { lines: Vec::new(), timer: 0.0, next_pop_delay: HUD_TEXT_POP_DELAY }
    }
}

impl HudText {
    /// `add` with the default 1 s dwell.
    pub fn say(&mut self, text: &str) {
        self.add(text, HUD_TEXT_POP_DELAY);
    }

    /// `HudText.add`: a blank row is not queued, and the same row said again at the back of the queue is not queued
    /// twice (alone, it only keeps its dwell). The grammar processor is the caller's (English is unchanged by it).
    pub fn add(&mut self, text: &str, delay: f64) {
        // JS String.trim also strips U+FEFF, which Rust's trim keeps
        if text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}').is_empty() {
            return;
        }
        let repeat = self.lines.last().is_some_and(|b| b == text);
        if repeat && self.lines.len() > 1 {
            return;
        }
        if self.lines.is_empty() {
            self.timer = delay;
        } else if self.timer >= 0.0 {
            self.timer = self.timer.max(delay);
        } else {
            self.next_pop_delay = self.next_pop_delay.max(delay);
        }
        if !repeat {
            self.lines.push(text.to_string());
        }
    }

    /// `HudText.tick`: `dt` in game seconds (the caller applies the time scale).
    pub fn tick(&mut self, dt: f64) {
        if self.lines.is_empty() {
            return;
        }
        let late = self.lines.len() as f64 - HUD_TEXT_MAX_ROWS as f64;
        self.timer -= if late > 0.0 { dt * (1.0 + HUD_TEXT_RUBBERBAND * late) } else { dt };
        while !self.lines.is_empty() && self.timer < -HUD_TEXT_POP_DELAY {
            self.timer += self.next_pop_delay;
            self.lines.remove(0);
            self.next_pop_delay = HUD_TEXT_POP_DELAY;
        }
    }

    /// Where the rows [`HudText::draw`] shows end (virtual pixels), or None when it shows none.
    pub fn bottom(&self, font: &Font) -> Option<f64> {
        let rows = self.lines.len().min(HUD_TEXT_MAX_ROWS + 1);
        (rows > 0).then_some(HUD_TEXT_TOP + rows as f64 * (font.fnt.fixed_height as f64 + HUD_TEXT_SPACING))
    }

    /// `HudText.draw` (the classic skin): each row centred on the 320-wide virtual screen from y 4, at most 8 rows
    /// (DFU's Draw breaks after the row that passes 7).
    pub fn draw(&self, out: &mut Quads, width: f64, height: f64, font: &Font) {
        if self.lines.is_empty() {
            return;
        }
        let m = native_metrics(width, height);
        let row_h = font.fnt.fixed_height as f64;
        let mut y = HUD_TEXT_TOP;
        if self.timer < 0.0 {
            y += ((row_h + HUD_TEXT_SPACING) * self.timer) / HUD_TEXT_POP_DELAY;
        }
        let max_count = self.lines.len().min(HUD_TEXT_MAX_ROWS);
        for (count, l) in self.lines.iter().enumerate() {
            let x = (NATIVE_W - measure_text(&font.fnt, l)) / 2.0;
            draw_text(out, font, l, m.ox + x * m.s, m.oy + y * m.s, m.s, DEFAULT_TEXT_COLOR);
            y += row_h + HUD_TEXT_SPACING;
            if count + 1 > max_count {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct S(f64);
    impl HudState for S {
        fn health(&self) -> (f64, f64) {
            (50.0, 100.0)
        }
        fn fatigue(&self) -> (f64, f64) {
            (0.0, 100.0)
        }
        fn magicka(&self) -> (f64, f64) {
            (0.0, 0.0)
        }
        fn heading01(&self) -> f64 {
            self.0
        }
    }

    fn art(n: u32, w: f64, h: f64) -> Art {
        Art { tex: TexId(n), w, h }
    }

    #[test]
    fn hud_geometry_follows_the_js() {
        let a = HudArt {
            health: art(1, 4.0, 33.0),
            fatigue: art(2, 4.0, 33.0),
            magicka: art(3, 4.0, 33.0),
            compass: art(4, 322.0, 13.0),
            compass_box: art(5, 69.0, 17.0),
        };
        let mut q = Quads::new();
        // 960x600: scale 3
        draw_hud(&mut q, &a, &S(0.25), 960.0, 600.0);
        // health half full: 99 px tall bar, 49.5 rounds to the even 50, bottom on 600 - 10; fatigue empty and magicka
        // at 0 of 0 (NaN in the JS) draw nothing
        assert_eq!((q[0].tex, q[0].x, q[0].y, q[0].w, q[0].h), (Some(TexId(1)), 10.0, 540.0, 12.0, 50.0));
        assert_eq!(q[0].uv, [0.0, 0.5, 1.0, 1.0]);
        // the strip inset 2 px in the flush corner box, scrolled 64 texels (a quarter of 258), then the box
        let (strip, box_) = (q[1], q[2]);
        assert_eq!(
            (strip.tex, strip.x, strip.y, strip.w, strip.h),
            (Some(TexId(4)), 960.0 - 207.0 + 6.0, 600.0 - 51.0 + 6.0, 207.0 - 12.0, 39.0)
        );
        assert_eq!(strip.uv, [64.0 / 322.0, 0.0, 128.0 / 322.0, 1.0]);
        assert_eq!((box_.tex, box_.x, box_.y, box_.w, box_.h), (Some(TexId(5)), 753.0, 549.0, 207.0, 51.0));
        // the crosshair: two solid arms 12 px each way, 3 px thick, about the centre
        assert_eq!((q[3].tex, q[3].x, q[3].y, q[3].w, q[3].h), (None, 468.0, 298.5, 24.0, 3.0));
        assert_eq!((q[4].x, q[4].y, q[4].w, q[4].h), (478.5, 288.0, 3.0, 24.0));
        assert_eq!(q.len(), 5);
    }
}
