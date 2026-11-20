//! The HUD's loose words (`src/ui/enhanced/enhancedHudText.js`, its sheet `src/ui/enhanced/enhancedStyle.js` `.hudmid`, `.hudstatus`):
//! the mid-screen label (MidScreenText - "You are now in ...", a mod's own HUD label) at the classic line's height in
//! the popup's yellow, the prison's line in the court window's colour, and the online status line at the top left.
//!
//! Departures, each named:
//! - The HUD scale scales the mid label's place and its wrap width; its words keep their face.

use crate::kit::Ink;
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

use super::paint::{gold, ink};

/// The classic panel's native size (`src/ui/native/nativePanel.js` NATIVE_W/H).
pub const NATIVE_W: f64 = 320.0;
pub const NATIVE_H: f64 = 200.0;

/// Where the classic line at native `y` stands on the page, in CSS pixels (`midTextTopPx`): the native panel's
/// whole-number scale and its centring offset, over the canvas's device ratio. None off a sized canvas.
pub fn mid_text_top_px(canvas_w: f64, canvas_h: f64, client_w: f64, y: f64) -> Option<f64> {
    if canvas_w <= 0.0 || canvas_h <= 0.0 || !y.is_finite() {
        return None;
    }
    let s = (canvas_w / NATIVE_W).min(canvas_h / NATIVE_H).floor().max(1.0);
    let oy = ((canvas_h - NATIVE_H * s) / 2.0).floor();
    let dpr = if client_w > 0.0 { canvas_w / client_w } else { 1.0 };
    Some((oy + y * s) / dpr)
}

/// One loose line: its words and where its top stands (None: the sheet's 73%).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MidLine {
    pub text: String,
    pub top: Option<f64>,
    /// The prison's line: the court window's colour, never the HUD scale.
    pub prison: bool,
}

/// Everything loose: the mid label, any mods' labels, the status line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HudTextData {
    pub mid: Option<MidLine>,
    pub labels: Vec<MidLine>,
    pub status: Option<String>,
    pub scale: f64,
}

/// Nothing here takes a press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudTextRequest {}

fn draw_mid(v: &View, s: &mut Sheet<HudTextRequest>, m: &MidLine, k: f64) {
    if m.text.is_empty() {
        return;
    }
    let top = m.top.unwrap_or((v.h * 0.73).floor());
    let k = if m.prison { 1.0 } else { k };
    let max = (680.0f64).min(v.w * 0.86) / k * k;
    let ink: Ink =
        if m.prison { Ink { shadow: Some(c("rgb(48,36,20)")), ..ink(v, "rgb(232,196,76)") } } else { gold(v) };
    let lh = v.measure.line_h(Face::Body);
    for (i, line) in v.measure.wrap(Face::Body, &m.text, max).into_iter().enumerate() {
        s.text(v.w / 2.0, top + i as f64 * lh, line, Face::Body, ink, Align::Centre);
    }
}

pub fn sheet(v: &View, d: &HudTextData) -> Sheet<HudTextRequest> {
    let mut s = Sheet::new();
    let k = if d.scale > 0.0 { d.scale } else { 1.0 };
    if let Some(m) = &d.mid {
        draw_mid(v, &mut s, m, k);
    }
    for m in &d.labels {
        draw_mid(v, &mut s, m, k);
    }
    if let Some(line) = d.status.as_deref().filter(|l| !l.is_empty()) {
        let max = (420.0f64).min(v.w * 0.6);
        let lh = v.measure.line_h(Face::Small);
        for (i, l) in v.measure.wrap(Face::Small, line, max).into_iter().enumerate() {
            s.text(8.0, 8.0 + i as f64 * lh, l, Face::Small, ink(v, "#e0b070"), Align::Left);
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::{assert_inside, view};
    use crate::skin::Skin;

    #[test]
    fn mid_top_and_layout() {
        assert_eq!(mid_text_top_px(960.0, 600.0, 960.0, 150.0), Some(450.0));
        assert_eq!(mid_text_top_px(1920.0, 1200.0, 960.0, 150.0), Some(450.0));
        assert_eq!(mid_text_top_px(0.0, 480.0, 0.0, 10.0), None);
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = view(w, h, Skin::EnhancedPlus);
            let d = HudTextData {
                mid: Some(MidLine { text: "You are now in the Daggerfall region.".into(), top: None, prison: false }),
                status: Some("Reconnecting...".into()),
                ..HudTextData::default()
            };
            let s = sheet(&v, &d);
            assert_inside(&v, &s);
            assert!(s.hits().is_empty());
            assert_eq!(s.words().last(), Some(&"Reconnecting..."));
        }
    }
}
