//! The "!" over an alerted foe in the open zone, ported from `src/ui/wild/wildMarks.js`: the nearest
//! [`WILD_MARKS_MAX`] foes within [`WILD_MARK_RANGE`] get the mark in the HUD's yellow with a dark outline, smaller
//! and fainter with distance. Points come in projected (window pixels, the head point). Departure: no pop-in.

use dfo_ui::native::{DEFAULT_SHADOW_COLOR, DEFAULT_TEXT_COLOR};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

pub const WILD_MARK: &str = "!";
pub const WILD_MARKS_MAX: usize = 12;
/// Window pixels between the head point and the mark's foot.
pub const WILD_MARK_LIFT: f64 = 6.0;
pub const WILD_MARK_RANGE: f64 = 140.0;
pub const WILD_MARK_FADE_FROM: f64 = 90.0;

/// `wildMarkScale`: larger near, smaller far.
pub fn wild_mark_scale(distance: f64) -> f64 {
    (1.35 - distance.max(0.0) / 160.0).clamp(0.6, 1.25)
}

/// `wildMarkAlpha`: full to [`WILD_MARK_FADE_FROM`], down to a third at the range's edge, none past it.
pub fn wild_mark_alpha(distance: f64) -> f64 {
    if distance.is_nan() || distance <= WILD_MARK_FADE_FROM {
        return 1.0;
    }
    if distance >= WILD_MARK_RANGE {
        return 0.0;
    }
    1.0 - ((distance - WILD_MARK_FADE_FROM) / (WILD_MARK_RANGE - WILD_MARK_FADE_FROM)) * (2.0 / 3.0)
}

/// A foe's head on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlertPoint {
    pub x: f64,
    pub y: f64,
    pub distance: f64,
}

/// `drawWildMarks`: `scale` is the HUD's scale (the JS's 26px glyph is about 3.25 classic-font pixels a texel).
/// `covered`: a window stands over the HUD, so none.
pub fn draw_wild_marks(out: &mut Quads, font: &Font, points: &[AlertPoint], covered: bool, scale: f64) {
    if covered {
        return;
    }
    let mut want: Vec<&AlertPoint> =
        points.iter().filter(|p| p.x.is_finite() && p.y.is_finite() && p.distance < WILD_MARK_RANGE).collect();
    dfo_js::sort_by(&mut want, |a, b| a.distance - b.distance);
    for p in want.into_iter().take(WILD_MARKS_MAX) {
        let s = (wild_mark_scale(p.distance) * scale * 100.0).round() / 100.0 * 3.25;
        let a = (wild_mark_alpha(p.distance) * 100.0).round() / 100.0;
        let w = measure_text(&font.fnt, WILD_MARK) * s;
        let h = font.fnt.fixed_height as f64 * s;
        let (x, y) = (p.x.round() - w / 2.0, p.y.round() - h - WILD_MARK_LIFT);
        let dark = [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, a];
        let sh = [DEFAULT_SHADOW_COLOR[0], DEFAULT_SHADOW_COLOR[1], DEFAULT_SHADOW_COLOR[2], a];
        draw_text(out, font, WILD_MARK, x + 2.0, y + 2.0, s, sh);
        for (dx, dy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0)] {
            draw_text(out, font, WILD_MARK, x + dx, y + dy, s, dark);
        }
        let c = DEFAULT_TEXT_COLOR;
        draw_text(out, font, WILD_MARK, x, y, s, [c[0], c[1], c[2], a]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_shrink_and_fade_with_distance() {
        assert_eq!(wild_mark_scale(0.0), 1.25);
        assert_eq!(wild_mark_scale(500.0), 0.6);
        assert_eq!(wild_mark_alpha(50.0), 1.0);
        assert!((wild_mark_alpha(115.0) - (1.0 - 0.5 * 2.0 / 3.0)).abs() < 1e-12);
        assert_eq!(wild_mark_alpha(140.0), 0.0);
    }
}
