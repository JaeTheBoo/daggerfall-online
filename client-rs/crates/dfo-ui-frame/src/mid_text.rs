//! The line in the middle of the screen (`src/ui/midScreenText.js`, DFU's DaggerfallHUD midScreenTextLabel): one
//! message, centred at native y 146 (higher over the large HUD), gone after its delay. The Enhanced face is
//! src/ui/enhanced/enhancedHudText.js's and not here.

use dfo_ui::native::{native_metrics, DEFAULT_TEXT_COLOR, NATIVE_W};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

pub const MID_SCREEN_TEXT_DEFAULT_Y: f64 = 146.0;
pub const MID_SCREEN_TEXT_DEFAULT_DELAY: f64 = 1.5;
pub const MID_SCREEN_TEXT_LARGE_HUD_MARGIN: f64 = 7.0;

#[derive(Debug, Clone, PartialEq)]
pub struct MidScreenText {
    pub text: String,
    /// Seconds since set, `None` when nothing stands.
    pub timer: Option<f64>,
    pub delay: f64,
    pub y: f64,
    screen_h: f64,
    scale: f64,
    large_hud_h: Option<f64>,
}

impl Default for MidScreenText {
    fn default() -> Self {
        MidScreenText {
            text: String::new(),
            timer: None,
            delay: MID_SCREEN_TEXT_DEFAULT_DELAY,
            y: MID_SCREEN_TEXT_DEFAULT_Y,
            screen_h: 0.0,
            scale: 1.0,
            large_hud_h: None,
        }
    }
}

impl MidScreenText {
    /// `observe`: the screen's height, the HUD's scale and the large HUD's height when it shows.
    pub fn observe(&mut self, screen_h: f64, scale: f64, large_hud_h: Option<f64>) {
        self.screen_h = screen_h;
        self.scale = if scale != 0.0 { scale } else { 1.0 };
        self.large_hud_h = large_hud_h;
    }

    /// `set`: the message stands for `delay` seconds, lifted above the large HUD when it shows.
    pub fn set(&mut self, message: &str, delay: f64) {
        if let Some(h) = self.large_hud_h {
            let local = (self.screen_h - h) / self.scale - MID_SCREEN_TEXT_LARGE_HUD_MARGIN;
            self.y = if local < MID_SCREEN_TEXT_DEFAULT_Y { local.trunc() } else { MID_SCREEN_TEXT_DEFAULT_Y };
        }
        self.text = message.to_string();
        self.timer = Some(0.0);
        self.delay = delay;
    }

    /// `dt` already scaled by the game's time scale.
    pub fn tick(&mut self, dt: f64) {
        let Some(t) = self.timer.as_mut() else { return };
        *t += dt;
        if *t > self.delay {
            self.timer = None;
            self.text.clear();
        }
    }

    pub fn draw(&self, out: &mut Quads, font: &Font, width: f64, height: f64) {
        if self.text.is_empty() {
            return;
        }
        let m = native_metrics(width, height);
        let x = (NATIVE_W - measure_text(&font.fnt, &self.text)) / 2.0;
        draw_text(out, font, &self.text, m.ox + x * m.s, m.oy + self.y * m.s, m.s, DEFAULT_TEXT_COLOR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_stands_its_delay_and_climbs_over_the_large_hud() {
        let mut t = MidScreenText::default();
        t.set("Hello", 1.0);
        t.tick(0.6);
        assert_eq!(t.text, "Hello");
        t.tick(0.6);
        assert!(t.text.is_empty() && t.timer.is_none());
        t.observe(800.0, 4.0, Some(240.0));
        t.set("x", 1.5);
        assert_eq!(t.y, 133.0, "(800 - 240) / 4 - 7");
        t.observe(800.0, 4.0, Some(100.0));
        t.set("x", 1.5);
        assert_eq!(t.y, 146.0);
    }
}
