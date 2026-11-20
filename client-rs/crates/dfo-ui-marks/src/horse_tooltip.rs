//! The horse's name under the crosshair on both skins, ported from `src/ui/horseNameTooltip.js` (Horse Cart and
//! Cargo's HorseNameTooltipController: one label at native y 112, centred). The host says each frame what it reads
//! (the ray, the reach, the ownership); '' hides it. The classic skin draws DFU's bitmap line; the enhanced skin's is
//! a mid-screen label line (dfo-ui-enhanced's hud_text) at the same height.

use dfo_ui::native::{native_metrics, DEFAULT_TEXT_COLOR, NATIVE_W};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;
use dfo_ui_enhanced::play::hud_text::{mid_text_top_px, MidLine};

/// TooltipPosition's y, in native rows.
pub const HORSE_TOOLTIP_Y: f64 = 112.0;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HorseNameTooltip {
    pub text: String,
}

impl HorseNameTooltip {
    pub fn set(&mut self, text: &str) {
        self.text = text.to_string();
    }

    /// The classic skin: the line centred on the 320-wide panel of a `w` x `h` canvas.
    pub fn draw_classic(&self, out: &mut Quads, font: &Font, w: f64, h: f64) {
        if self.text.is_empty() {
            return;
        }
        let m = native_metrics(w, h);
        let x = (NATIVE_W - measure_text(&font.fnt, &self.text)) / 2.0;
        draw_text(out, font, &self.text, m.ox + x * m.s, m.oy + HORSE_TOOLTIP_Y * m.s, m.s, DEFAULT_TEXT_COLOR);
    }

    /// The enhanced skin: the mid label line at the classic line's height, none while hidden.
    pub fn enhanced_line(&self, canvas_w: f64, canvas_h: f64, client_w: f64) -> Option<MidLine> {
        if self.text.is_empty() {
            return None;
        }
        let top = mid_text_top_px(canvas_w, canvas_h, client_w, HORSE_TOOLTIP_Y);
        Some(MidLine { text: self.text.clone(), top, prison: false })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_enhanced_line_sits_at_row_112() {
        let mut t = HorseNameTooltip::default();
        assert!(t.enhanced_line(960.0, 600.0, 960.0).is_none());
        t.set("Shadowmere");
        let l = t.enhanced_line(960.0, 600.0, 960.0).unwrap();
        assert_eq!((l.text.as_str(), l.top), ("Shadowmere", Some(336.0)));
    }
}
