//! The court and prison screens (`src/ui/prisonScreen.js`, DFU's DaggerfallCourtWindow art and
//! DaggerfallPrisonScreenWindow): CORT01I0 while the court decides, PRIS00I0 and "%d days until freedom." while the
//! sentence runs a day each 0.3 s (0.001 s sped up). The sentence's end goes out as [`PrisonOut::Served`]; the host
//! sets the clock forward. The Enhanced label (src/ui/enhanced/enhancedHudText.js) is not here: both skins draw the classic one.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, draw_rect, native_metrics, NATIVE_W};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const COURT_IMG: &str = "CORT01I0.IMG";
pub const PRISON_IMG: &str = "PRIS00I0.IMG";
pub const PRISON_UPDATE_INTERVAL: f64 = 0.3;
pub const PRISON_UPDATE_INTERVAL_FAST: f64 = 0.001;
pub const DAYS_LABEL_POS: [f64; 2] = [156.0, 165.0];
pub const DAYS_LABEL_COLOR: [f64; 4] = [232.0 / 255.0, 196.0 / 255.0, 76.0 / 255.0, 1.0];
pub const DAYS_LABEL_SHADOW: [f64; 4] = [48.0 / 255.0, 36.0 / 255.0, 20.0 / 255.0, 1.0];
pub const DAYS_UNTIL_FREEDOM: &str = "%d days until freedom.";

/// `daysUntilFreedomText` with the English line (the host passes a localised one through `line`).
pub fn days_until_freedom_text(days: i64, line: Option<&str>) -> String {
    line.unwrap_or(DAYS_UNTIL_FREEDOM).replace("%d", &days.to_string())
}

const NO_ART: [f64; 4] = [0.03, 0.03, 0.04, 1.0];

fn backdrop(out: &mut Quads, art: Option<Art>, width: f64, height: f64) {
    let m = native_metrics(width, height);
    match art {
        Some(a) => draw_img(out, a, m, ((NATIVE_W - a.w) / 2.0).floor(), 0.0),
        None => draw_rect(out, m, 0.0, 0.0, NATIVE_W, 200.0, NO_ART),
    }
}

/// `CourtScreenWindow`: the court's picture, centred; no input.
pub fn draw_court(out: &mut Quads, court: Option<Art>, width: f64, height: f64) {
    backdrop(out, court, width, height);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrisonOut {
    /// The last day passed: the days served.
    Served(i64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrisonScreen {
    pub days: i64,
    pub days_left: i64,
    pub label: String,
    pub done: bool,
    line: Option<String>,
    timer: f64,
}

impl PrisonScreen {
    pub fn new(days: i64, line: Option<String>) -> Self {
        let label = days_until_freedom_text(days, line.as_deref());
        PrisonScreen { days, days_left: days, label, done: false, line, timer: 0.0 }
    }

    /// One frame; `fast` while the host speeds the sentence up.
    pub fn tick(&mut self, dt: f64, fast: bool) -> Option<PrisonOut> {
        if self.done {
            return None;
        }
        let interval = if fast { PRISON_UPDATE_INTERVAL_FAST } else { PRISON_UPDATE_INTERVAL };
        self.timer += dt;
        if self.timer < interval {
            return None;
        }
        self.timer = 0.0;
        self.days_left -= 1;
        self.label = days_until_freedom_text(self.days_left, self.line.as_deref());
        if self.days_left == 0 {
            self.done = true;
            return Some(PrisonOut::Served(self.days));
        }
        None
    }

    pub fn draw(&self, out: &mut Quads, prison: Option<Art>, font: &Font, width: f64, height: f64) {
        backdrop(out, prison, width, height);
        let m = native_metrics(width, height);
        let l =
            Label { color: DAYS_LABEL_COLOR, shadow: DAYS_LABEL_SHADOW, center_in: Some(NATIVE_W), ..Label::default() };
        shadow_text(out, font, &self.label, m, 0.0, DAYS_LABEL_POS[1], l);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_each_interval_and_served_at_zero() {
        let mut p = PrisonScreen::new(2, None);
        assert_eq!(p.label, "2 days until freedom.");
        assert_eq!(p.tick(0.2, false), None);
        assert_eq!(p.tick(0.2, false), None);
        assert_eq!(p.days_left, 1);
        assert_eq!(p.tick(0.002, true), Some(PrisonOut::Served(2)));
        assert!(p.done);
        assert_eq!(p.tick(1.0, false), None);
    }
}
