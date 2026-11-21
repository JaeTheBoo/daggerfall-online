//! The rest window, ported from `src/ui/enhanced/enhancedRest.js` (layout from ENHANCED_CSS's `.rest-shell` rules and
//! the Plus sheet's resting card): a small centred window holding one card per state of the rest - the four
//! choices, the hours prompt, the illegal-rest confirm, a refusal, the resting readout, the act's channel, the camp's
//! wait, and the wake-up.
//!
//! The law stays RestSession's and src/systems/rest/restAct.js's (the app runs them and says which card stands); every press goes out
//! as a request. Under plain Enhanced the resting card's vitals are one line; under Plus they are three readouts
//! (the JS's `isEnhancedPlus()` arm).

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{ink_of, modal};
use crate::tones::{c, frame};

/// `MODE_LABEL`: the resting card's title per mode.
pub fn mode_label(mode: &str) -> &'static str {
    match mode {
        "loiter" => "Loitering",
        "timed" => "Resting",
        "full" => "Resting Until Healed",
        _ => "Resting",
    }
}

/// The resting card's readout (`updateRestingDisplay`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resting {
    /// "loiter", "timed" or "full".
    pub mode: String,
    pub total_hours: u32,
    pub hours_remaining: u32,
    pub health: f64,
    pub max_health: f64,
    /// Plain Enhanced's one line (`restVitalsLine`), empty without vitals.
    pub vitals_line: String,
    /// Plus's three readouts' values (`restVital`): health "now/max", fatigue, magicka.
    pub vitals: Option<[String; 3]>,
    /// `restClockLine`, empty offline.
    pub clock_line: String,
}

/// The meter's caption, its value and its fill (`updateRestingDisplay`).
pub fn resting_meter(r: &Resting) -> (&'static str, String, f64) {
    let total = (r.total_hours + r.hours_remaining).max(1) as f64;
    let done = if r.mode == "loiter" { r.total_hours as f64 } else { total - r.hours_remaining as f64 };
    let timed = r.mode == "timed";
    let caption = if timed { "Hours remaining" } else { "Time passed" };
    let value = format!("{}h", if timed { r.hours_remaining } else { r.total_hours });
    let frac = if r.mode == "full" {
        if r.max_health > 0.0 {
            r.health / r.max_health
        } else {
            0.0
        }
    } else {
        done / total
    };
    (caption, value, frac.clamp(0.0, 1.0))
}

/// Which card stands.
#[derive(Debug, Clone, PartialEq)]
pub enum RestCard {
    Selection,
    /// The hours prompt: loiter or rest, and the field's text.
    Hours {
        loiter: bool,
        value: String,
    },
    /// `illegalRestWarningText()`.
    Confirm {
        text: String,
    },
    /// canRest's refusal, or the act's; Loiter offered online.
    Refused {
        lines: Vec<String>,
        loiter_offer: bool,
    },
    HoursRefused {
        lines: Vec<String>,
    },
    Resting(Resting),
    /// The act's channel: its title (`REST_ACT_TEXT`), how full, and whether it is a kneel (no Loiter).
    Channel {
        title: String,
        frac: f64,
        meditate: bool,
    },
    /// The camp's night, waiting on another (`REST_ACT_TEXT.campWait`).
    CampWait {
        title: String,
    },
    Ended {
        lines: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum RestRequest {
    RestWhile,
    RestUntilHealed,
    Loiter,
    /// Close the window (Cancel, or OK on a refusal).
    Close,
    /// The illegal-rest confirm's Yes and No.
    Yes,
    No,
    /// Start the hours typed (Start, or Enter in the field).
    Start,
    /// Back from the hours prompt (`home`).
    Back,
    /// A digit typed into the hours field, or the last one erased.
    Type(char),
    Erase,
    /// Stop (resting, the channel, the camp's wait), OK on the wake-up, or Escape: `stopOrClose`.
    Stop,
    /// From the act to the loiter prompt.
    LoiterInstead,
    /// OK on the hours refusal: back home.
    HoursOk,
}

/// The window's keys: in the hours field, digits, Backspace and Enter; Escape is `stopOrClose`, except on the
/// confirm, which its Yes and No answer. (The bound Rest key also stops; the app reads its own binding.)
pub fn key(code: &str, card: &RestCard) -> Option<RestRequest> {
    if let RestCard::Hours { .. } = card {
        if let Some(d) = code.strip_prefix("Digit").or_else(|| code.strip_prefix("Numpad")) {
            if let Some(ch) = d.chars().next().filter(|c| c.is_ascii_digit() && d.len() == 1) {
                return Some(RestRequest::Type(ch));
            }
        }
        match code {
            "Backspace" => return Some(RestRequest::Erase),
            "Enter" | "NumpadEnter" => return Some(RestRequest::Start),
            _ => {}
        }
    }
    match (code, card) {
        ("Escape", RestCard::Confirm { .. }) => None,
        ("Escape", _) => Some(RestRequest::Stop),
        _ => None,
    }
}

/// A sunk track with a banded brass fill (`.meter-track`, `.meter-fill.brass`).
fn track(s: &mut Sheet<RestRequest>, r: Rect, frac: f64) {
    s.boxed(r, Role::Well, Look::REST);
    s.fill(r.inset(2.0), c("rgba(0,0,0,0.45)"));
    let f = Rect::new(r.x + 2.0, r.y + 2.0, ((r.w - 4.0) * frac.clamp(0.0, 1.0)).round(), r.h - 4.0);
    if f.w > 0.0 {
        s.fill(f, c(frame::BRASS));
        s.fill(Rect::new(f.x, f.y, f.w, 2.0), c(frame::BRASS_HI));
        s.fill(Rect::new(f.x, f.y + 2.0, f.w, 3.0), c("#d9a452"));
        s.fill(Rect::new(f.x, f.bottom() - 2.0, f.w, 2.0), c(frame::BRASS_LO));
    }
}

pub fn sheet(v: &View, card: &RestCard) -> Sheet<RestRequest> {
    use RestRequest as Q;
    let mut s = Sheet::new();
    let plus = v.dress.skin.is_plus();
    let (lb, ls, lt) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small), v.measure.line_h(Face::Title));
    let w: f64 = if plus { 460.0 } else { 420.0 };
    let inner = w.min(v.w * 0.92) - 44.0;
    let title_ink = ink_of(v, "#efe8d6");
    let body_ink = ink_of(v, "#d8cfae");
    // each card as (title, lines, a middle block's height, the presses), then drawn into one window
    #[allow(clippy::type_complexity)]
    let (title, lines, presses, column): (Option<String>, Vec<String>, Vec<(&str, Q)>, bool) = match card {
        RestCard::Selection => (
            Some("Rest".into()),
            vec![],
            vec![
                ("Rest for a While", Q::RestWhile),
                ("Rest Until Healed", Q::RestUntilHealed),
                ("Loiter", Q::Loiter),
                ("Cancel", Q::Close),
            ],
            true,
        ),
        RestCard::Hours { loiter, .. } => (
            Some(if *loiter { "Loiter how many hours?" } else { "Rest how many hours?" }.into()),
            vec![],
            vec![("Start", Q::Start), ("Back", Q::Back)],
            false,
        ),
        RestCard::Confirm { text } => (None, vec![text.clone()], vec![("Yes", Q::Yes), ("No", Q::No)], false),
        RestCard::Refused { lines, loiter_offer } => {
            let mut p = vec![];
            if *loiter_offer {
                p.push(("Loiter", Q::LoiterInstead));
            }
            p.push((if *loiter_offer { "Cancel" } else { "OK" }, Q::Close));
            (None, lines.clone(), p, false)
        }
        RestCard::HoursRefused { lines } => (None, lines.clone(), vec![("OK", Q::HoursOk)], false),
        RestCard::Resting(r) => (Some(mode_label(&r.mode).into()), vec![], vec![("Stop", Q::Stop)], false),
        RestCard::Channel { title, meditate, .. } => {
            let mut p = vec![];
            if !meditate {
                p.push(("Loiter Instead", Q::LoiterInstead));
            }
            p.push(("Stop", Q::Stop));
            (Some(title.clone()), vec![], p, false)
        }
        RestCard::CampWait { title } => (Some(title.clone()), vec![], vec![("Stop", Q::Stop)], false),
        RestCard::Ended { lines } => (None, lines.clone(), vec![("OK", Q::Stop)], false),
    };
    let title_lines = title.as_ref().map_or(vec![], |t| v.measure.wrap(Face::Body, &t.to_uppercase(), inner));
    let text_lines: Vec<String> = lines.iter().flat_map(|l| v.measure.wrap(Face::Body, l, inner)).collect();
    let middle_h = match card {
        RestCard::Hours { .. } => 4.0 + lt + 12.0 + 22.0,
        RestCard::Resting(r) => {
            let vit = if plus && r.vitals.is_some() { 12.0 + 2.0 * ls + 14.0 } else { 14.0 + lb };
            let clock = if r.clock_line.is_empty() { 0.0 } else { 10.0 + ls };
            ls.max(lt) + 8.0 + 14.0 + 18.0 + vit + clock
        }
        RestCard::Channel { .. } => 14.0 + 18.0,
        _ => 0.0,
    };
    let btn_h = 40.0;
    let acts_h = if column { presses.len() as f64 * (btn_h + 8.0) - 8.0 } else { btn_h };
    let title_h = if title_lines.is_empty() { 0.0 } else { title_lines.len() as f64 * lb + 16.0 };
    let h = 18.0 + title_h + text_lines.len() as f64 * lb + middle_h + 20.0 + 16.0 + acts_h + 22.0;
    let win = modal(v, &mut s, w, h);
    let cx = win.x + win.w / 2.0;
    let x0 = win.x + 22.0;
    let mut y = win.y + 18.0;
    for l in &title_lines {
        s.text(cx, y, l.clone(), Face::Body, title_ink, Align::Centre);
        y += lb;
    }
    if !title_lines.is_empty() {
        y += 16.0;
    }
    for l in &text_lines {
        s.text(cx, y, l.clone(), Face::Body, body_ink, Align::Centre);
        y += lb;
    }
    match card {
        RestCard::Hours { value, .. } => {
            let f = Rect::new(cx - 70.0, y + 4.0, 140.0, lt + 12.0);
            s.boxed(f, Role::Input, Look { focus: true, ..Look::REST });
            s.label(v, f, value, Face::Title, v.kit().body());
        }
        RestCard::Resting(r) => {
            let (caption, value, frac) = resting_meter(r);
            s.text(x0, y + 8.0, caption.to_uppercase(), Face::Small, ink_of(v, "#c9bfa4"), Align::Left);
            let vink = if plus { v.kit().gold() } else { ink_of(v, frame::BRASS_HI) };
            s.text(win.right() - 22.0, y, value, Face::Title, vink, Align::Right);
            y += ls.max(lt) + 8.0;
            track(&mut s, Rect::new(x0, y, inner, 14.0), frac);
            y += 14.0 + 18.0;
            match (&r.vitals, plus) {
                (Some(vals), true) => {
                    let row = Rect::new(x0, y, inner, 12.0 + 2.0 * ls + 2.0);
                    for ((cell, k), val) in row.columns(3, 10.0).iter().zip(["Health", "Fatigue", "Magicka"]).zip(vals)
                    {
                        s.fill(*cell, c("rgba(0,0,0,0.22)"));
                        let ccx = cell.x + cell.w / 2.0;
                        s.text(ccx, cell.y + 6.0, k.to_uppercase(), Face::Small, ink_of(v, "#a89f88"), Align::Centre);
                        s.text(ccx, cell.y + 9.0 + ls, val.clone(), Face::Small, title_ink, Align::Centre);
                    }
                    y += row.h + 12.0;
                }
                _ => {
                    s.text(cx, y, r.vitals_line.clone(), Face::Body, ink_of(v, "#9a9486"), Align::Centre);
                    y += lb + 14.0;
                }
            }
            if !r.clock_line.is_empty() {
                s.text(cx, y, r.clock_line.clone(), Face::Small, body_ink, Align::Centre);
            }
        }
        RestCard::Channel { frac, .. } => track(&mut s, Rect::new(x0, y + 4.0, inner, 14.0), *frac),
        _ => {}
    }
    let acts_y = win.bottom() - 22.0 - acts_h;
    let rule_y = acts_y - 16.0;
    s.fill(Rect::new(x0, rule_y, inner, 2.0), c("rgba(5,6,8,0.5)"));
    s.fill(Rect::new(x0, rule_y + 2.0, inner, 1.0), c("rgba(163,152,128,0.2)"));
    if column {
        for (i, (label, req)) in presses.iter().enumerate() {
            let r = Rect::new(x0, acts_y + i as f64 * (btn_h + 8.0), inner, btn_h);
            s.button(v, r, &label.to_uppercase(), Role::Button, Look::REST, req.clone());
        }
    } else {
        let widths: Vec<f64> =
            presses.iter().map(|(l, _)| (v.measure.width(Face::Body, &l.to_uppercase()) + 32.0).max(130.0)).collect();
        let total = dfo_js::sum(widths.iter().copied()) + 10.0 * (widths.len().saturating_sub(1)) as f64;
        let mut x = (cx - total / 2.0).floor();
        for ((label, req), bw) in presses.iter().zip(widths) {
            s.button(v, Rect::new(x, acts_y, bw, btn_h), &label.to_uppercase(), Role::Button, Look::REST, req.clone());
            x += bw + 10.0;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    pub fn cards() -> Vec<RestCard> {
        vec![
            RestCard::Selection,
            RestCard::Hours { loiter: false, value: "8".into() },
            RestCard::Confirm { text: "Resting here is a crime. Rest anyway?".into() },
            RestCard::Refused { lines: vec!["You have not rented a room here.".into()], loiter_offer: true },
            RestCard::HoursRefused { lines: vec!["You cannot rest that long.".into()] },
            RestCard::Resting(Resting {
                mode: "timed".into(),
                total_hours: 3,
                hours_remaining: 5,
                health: 40.0,
                max_health: 60.0,
                vitals_line: "Health 40/60  Fatigue 80  Magicka 22".into(),
                vitals: Some(["40/60".into(), "80".into(), "22".into()]),
                clock_line: "Morndas, 9 of Sun's Height, 4:00 am".into(),
            }),
            RestCard::Channel { title: "Resting by the fire".into(), frac: 0.4, meditate: false },
            RestCard::CampWait { title: "Waiting for Aldo".into() },
            RestCard::Ended { lines: vec!["You wake up.".into()] },
        ]
    }

    #[test]
    fn every_card_fits_and_answers() {
        for v in views() {
            for card in cards() {
                let s = sheet(&v, &card);
                assert!(inside(&v, &s), "{card:?} {}x{}", v.w, v.h);
                assert!(!s.hits().is_empty());
            }
        }
        let s = sheet(&views()[0], &RestCard::Selection);
        assert_eq!(s.hits().len(), 4);
        assert_eq!(key("Digit7", &cards()[1]), Some(RestRequest::Type('7')));
        assert_eq!(key("Escape", &cards()[2]), None);
        assert_eq!(key("Escape", &cards()[5]), Some(RestRequest::Stop));
    }

    #[test]
    fn the_meter_reads_the_mode() {
        let RestCard::Resting(mut r) = cards()[5].clone() else { unreachable!() };
        assert_eq!(resting_meter(&r), ("Hours remaining", "5h".into(), 3.0 / 8.0));
        r.mode = "full".into();
        assert_eq!(resting_meter(&r).2, 40.0 / 60.0);
        r.mode = "loiter".into();
        assert_eq!(resting_meter(&r).1, "3h");
    }
}
