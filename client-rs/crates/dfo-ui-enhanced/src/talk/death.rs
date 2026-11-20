//! The death screen, ported from `src/ui/enhanced/enhancedDeath.js` (layout from its DEATH_CSS): over the world gone
//! black, a blood-dark edge, and a black band across the middle holding YOU DIED, a rule with a gem, one line (or
//! the gold the death cost), the respawn count online, the open zone's block, and the key plates.
//!
//! It is paint: `src/ui/deathScreen.js` owns the sequence and the keys. Departures: the animations (the veil's fall,
//! the band opening, the title's rise and settle) are drawn at their end state, with the edge tightening by `fade`;
//! the radial edge is drawn as bands; the title is the Title face, not the CSS's clamp(44px, 9vw, 104px).

use crate::kit::Rect;
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{diamond, flat_ink};
use crate::tones::c;

/// `ENHANCED_DEATH_ID`.
pub const ENHANCED_DEATH_ID: &str = "enhanced-death";

/// One key plate (`deathKeys`).
#[derive(Debug, Clone, PartialEq)]
pub struct DeathKey {
    pub key: &'static str,
    pub word: &'static str,
    /// Enter: a press on the plate is the screen's own confirm.
    pub confirm: bool,
}

/// `deathKeys`: online one plate (Enter rises); offline Enter ends the tale (or rises, for a Legacy death), and F11
/// loads only when the screen's own hint names it.
pub fn death_keys(hint: &str, online: bool, rises: bool) -> Vec<DeathKey> {
    if online {
        return vec![DeathKey { key: "Enter", word: "Rise now", confirm: true }];
    }
    let mut keys = vec![DeathKey { key: "Enter", word: if rises { "Rise" } else { "End your tale" }, confirm: true }];
    if hint.to_uppercase().contains("F11") {
        keys.push(DeathKey { key: "F11", word: "Load last save", confirm: false });
    }
    keys
}

/// The line under the rule: the gold the death cost, else the tale's words.
pub fn death_line(loss_line: &str, online: bool, rises: bool) -> String {
    if !loss_line.is_empty() {
        loss_line.to_string()
    } else if online || rises {
        "Your body falls. The world is not done with you yet.".into()
    } else {
        "Your tale ends here.".into()
    }
}

/// The count to the respawn: a clock from a minute up.
pub fn rising_text(left: u32) -> String {
    if left >= 60 {
        format!("Rising in {}:{:02}", left / 60, left % 60)
    } else {
        format!("Rising in {left}")
    }
}

/// How a line of the open zone's block is dressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WildLine {
    Plain,
    /// The killer's claim, in the red.
    Claim,
    /// "Slain by", first and larger.
    Slain,
}

/// What the screen shows (the DeathScreen and the host).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DeathData {
    pub online: bool,
    pub rises: bool,
    pub hint: String,
    /// `goldLossLine` / `deathPenaltyLine`, empty when the death cost nothing.
    pub loss_line: String,
    /// Seconds to the respawn, online.
    pub respawn_in: Option<u32>,
    pub wild: Vec<(String, WildLine)>,
    pub can_rise: bool,
    /// The sequence's own 0..1.
    pub fade: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeathRequest {
    /// The Enter plate pressed: the screen's `input('confirm')`.
    Confirm,
}

pub fn sheet(v: &View, d: &DeathData) -> Sheet<DeathRequest> {
    let mut s = Sheet::new();
    let scr = v.screen();
    s.fill(scr, c("#000"));
    // the edge: rings of blood-dark closing in as the fade runs
    let fade = d.fade.clamp(0.0, 1.0);
    let inner = 0.62 - fade * 0.24;
    for i in 0..6 {
        let t = inner + (1.0 - inner) * i as f64 / 6.0;
        let (iw, ih) = (v.w * t, v.h * t);
        let r = scr.centre(iw, ih);
        let a = 0.12 * (i as f64 + 1.0) / 6.0;
        for band in [
            Rect::new(0.0, 0.0, v.w, r.y),
            Rect::new(0.0, r.bottom(), v.w, v.h - r.bottom()),
            Rect::new(0.0, r.y, r.x, r.h),
            Rect::new(r.right(), r.y, v.w - r.right(), r.h),
        ] {
            s.fill(band, [40.0 / 255.0, 4.0 / 255.0, 4.0 / 255.0, a]);
        }
    }
    let (lb, ls, lt) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small), v.measure.line_h(Face::Title));
    let pad = (v.h * 0.05).clamp(22.0, 46.0);
    let line = death_line(&d.loss_line, d.online, d.rises);
    let line_lines = v.measure.wrap(Face::Body, &line, (v.w * 0.92).min(760.0));
    let keys = if d.can_rise { death_keys(&d.hint, d.online, d.rises) } else { vec![] };
    let wild_h = if d.wild.is_empty() { 0.0 } else { 20.0 + d.wild.len() as f64 * (lb + 6.0) + 12.0 };
    let count_h = if d.online && d.respawn_in.is_some() { ls + 12.0 } else { 0.0 };
    let keys_h = if keys.is_empty() { 0.0 } else { 10.0 + 28.0 + 12.0 };
    let h = 2.0 * pad + lt * 1.5 + 12.0 + 8.0 + 12.0 + line_lines.len() as f64 * lb + wild_h + count_h + keys_h;
    let band = Rect::new(0.0, ((v.h - h) / 2.0).floor(), v.w, h);
    // the band's fade at its ends, as steps
    let edge_w = (v.w * 0.18).floor();
    for i in 0..6 {
        let a = 0.82 * (i as f64 + 1.0) / 7.0;
        let w = edge_w / 6.0;
        s.fill(Rect::new(i as f64 * w, band.y, w.ceil(), band.h), [0.0, 0.0, 0.0, a]);
        s.fill(Rect::new(v.w - (i as f64 + 1.0) * w, band.y, w.ceil(), band.h), [0.0, 0.0, 0.0, a]);
    }
    s.fill(Rect::new(edge_w, band.y, v.w - 2.0 * edge_w, band.h), c("rgba(0,0,0,0.86)"));
    let lip = Rect::new(v.w * 0.12, band.y, v.w * 0.76, 1.0);
    s.fill(lip, c("rgba(138,26,20,0.7)"));
    s.fill(lip.shift(0.0, band.h - 1.0), c("rgba(138,26,20,0.7)"));
    let cx = v.w / 2.0;
    let mut y = band.y + pad;
    let title = flat_ink(c("#8e1b14"));
    let title = crate::kit::Ink { shadow: Some(c("#1a0302")), ..title };
    s.text(cx, y, "Y O U   D I E D", Face::Title, title, Align::Centre);
    y += lt * 1.5 + 12.0;
    let rw = 420f64.min(v.w * 0.7);
    s.fill(Rect::new(cx - rw / 2.0, y + 3.0, rw / 2.0 - 10.0, 1.0), c("rgba(192,138,62,0.45)"));
    s.fill(Rect::new(cx + 10.0, y + 3.0, rw / 2.0 - 10.0, 1.0), c("rgba(192,138,62,0.45)"));
    diamond(&mut s, cx, y + 3.0, 8.0, c("#6b1510"));
    y += 8.0 + 12.0;
    let shadow = |color: &str| crate::kit::Ink { color: c(color), shadow: Some(c("#000")), outline: false };
    for l in &line_lines {
        s.text(cx, y, l.clone(), Face::Body, shadow("#b3a893"), Align::Centre);
        y += lb;
    }
    if !d.wild.is_empty() {
        y += 10.0;
        let block = Rect::new(cx - (v.w * 0.46).min(360.0), y, (v.w * 0.92).min(720.0), wild_h - 20.0);
        s.fill(block, c("rgba(40,6,4,0.55)"));
        s.fill(Rect::new(block.x, block.y, block.w, 1.0), c("rgba(142,27,20,0.45)"));
        s.fill(Rect::new(block.x, block.bottom() - 1.0, block.w, 1.0), c("rgba(142,27,20,0.45)"));
        let mut wy = block.y + 10.0;
        for (l, kind) in &d.wild {
            let ink = match kind {
                WildLine::Plain => shadow("#b3a893"),
                WildLine::Claim => shadow("#d0563f"),
                WildLine::Slain => shadow("#e8c9a0"),
            };
            s.text(cx, wy, l.clone(), Face::Body, ink, Align::Centre);
            wy += lb + 6.0;
        }
        y = block.bottom() + 10.0;
    }
    if count_h > 0.0 {
        y += 2.0;
        let t = rising_text(d.respawn_in.unwrap_or(0)).to_uppercase();
        s.text(cx, y, t, Face::Small, shadow("#9c917b"), Align::Centre);
        y += ls + 10.0;
    }
    if !keys.is_empty() {
        y += 10.0;
        let widths: Vec<f64> = keys
            .iter()
            .map(|k| {
                16.0 + v.measure.width(Face::Small, &k.key.to_uppercase()) + 9.0 + v.measure.width(Face::Body, k.word)
            })
            .collect();
        let total = dfo_js::sum(widths.iter().copied()) + 26.0 * (keys.len() - 1) as f64;
        let mut x = (cx - total / 2.0).floor();
        for (k, w) in keys.iter().zip(widths) {
            let cap_w = 16.0 + v.measure.width(Face::Small, &k.key.to_uppercase());
            let cap = Rect::new(x, y + 4.0, cap_w, 20.0);
            s.fill(cap, c("rgba(20,4,3,0.8)"));
            let e = c("rgba(142,27,20,0.75)");
            for r in [
                Rect::new(cap.x, cap.y, cap.w, 2.0),
                Rect::new(cap.x, cap.bottom() - 2.0, cap.w, 2.0),
                Rect::new(cap.x, cap.y, 2.0, cap.h),
                Rect::new(cap.right() - 2.0, cap.y, 2.0, cap.h),
            ] {
                s.fill(r, e);
            }
            s.label(v, cap, &k.key.to_uppercase(), Face::Small, shadow("#d8cfae"));
            let plate = Rect::new(x, y, w, 28.0);
            let over = k.confirm && plate.contains(v.pointer.x, v.pointer.y);
            let wy = (y + (28.0 - lb) / 2.0 + 2.0).floor();
            s.text(
                cap.right() + 9.0,
                wy,
                k.word,
                Face::Body,
                shadow(if over { "#e0b7ac" } else { "#9c917b" }),
                Align::Left,
            );
            if k.confirm {
                s.hit(plate, DeathRequest::Confirm);
            }
            x += w + 26.0;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    #[test]
    fn keys_lines_and_counts() {
        assert_eq!(death_keys("ENTER end  F11 load", false, false).len(), 2);
        assert_eq!(death_keys("ENTER end", false, true)[0].word, "Rise");
        assert_eq!(death_keys("F11", true, false)[0].word, "Rise now");
        assert_eq!(rising_text(125), "Rising in 2:05");
        assert_eq!(rising_text(9), "Rising in 9");
        assert_eq!(death_line("", false, false), "Your tale ends here.");
        let d = DeathData {
            online: true,
            respawn_in: Some(7),
            can_rise: true,
            wild: vec![
                ("Slain by Vex".into(), WildLine::Slain),
                ("Your pack lies where you fell.".into(), WildLine::Plain),
            ],
            ..Default::default()
        };
        for v in views() {
            let s = sheet(&v, &d);
            assert!(inside(&v, &s));
            assert_eq!(s.hits().len(), 1);
        }
        assert!(sheet(&views()[0], &DeathData { can_rise: false, ..d }).hits().is_empty());
    }
}
