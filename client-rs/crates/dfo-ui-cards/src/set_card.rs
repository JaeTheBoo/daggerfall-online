//! A sigil set's card and the pack's strip of worn sets (setCard.js). The view (`setCardView`, the stage words, the
//! catch-up and sleep words) is the rules' (dfo-scenerules); this file lays it out in the set's own colour.

use crate::card::{hex_color, Ink, Line, Pip};

pub const SET_PLACE_WORDS: [&str; 9] =
    ["Head", "Right arm", "Left arm", "Chest", "Hands", "Legs", "Feet", "Shield", "Weapon"];
/// The colour a set without a good one is drawn in.
pub const SET_DEFAULT_COLOUR: &str = "#b9ab93";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tier {
    pub at: u32,
    pub name: String,
    /// Seconds to recover, for a tier that has one.
    pub recover: Option<u32>,
    pub text: String,
    pub brief: String,
    pub awake: bool,
}

/// `setCardView` as the card reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SetView {
    pub name: String,
    pub colour: String,
    pub count: u32,
    pub of: u32,
    /// `-1` asleep.
    pub stage: i32,
    pub stage_name: String,
    /// The next stage's name, none at the top.
    pub next_stage: Option<String>,
    pub prince: String,
    pub role: String,
    pub aetheric: bool,
    pub places: Vec<bool>,
    pub tiers: Vec<Tier>,
    /// The worn piece to grow, named, and its catch-up words.
    pub held_piece: Option<String>,
    pub catch_up: Option<String>,
    pub renown_next: Option<u32>,
    /// `setSleepText`'s words, when asleep.
    pub sleep: Option<String>,
}

/// `setShades`: the set's colour, lightened and darkened.
pub fn set_shades(colour: &str) -> ([f64; 4], [f64; 4], [f64; 4]) {
    let c = hex_color(colour, hex_color(SET_DEFAULT_COLOUR, [1.0; 4]));
    let mix = |to: f64, t: f64| {
        let m = |v: f64| ((v * 255.0 + (to * 255.0 - v * 255.0) * t) + 0.5).floor() / 255.0;
        [m(c[0]), m(c[1]), m(c[2]), 1.0]
    };
    (c, mix(1.0, 0.45), mix(0.0, 0.55))
}

/// `setStageText`.
pub fn set_stage_text(v: &SetView, compact: bool) -> String {
    if v.stage >= 0 {
        let at = if compact { String::new() } else { format!("{} \u{b7} ", v.stage_name) };
        let Some(next) = &v.next_stage else {
            return if compact { String::new() } else { v.stage_name.clone() };
        };
        let piece = v.held_piece.as_ref().map(|p| match &v.catch_up {
            Some(c) => format!("grow your {p} ({c})"),
            None => format!("grow your {p}"),
        });
        return match (piece, v.renown_next) {
            (Some(p), Some(r)) => format!("{at}{next}: {p}, reach Renown {r}"),
            (Some(p), None) => format!("{at}{next}: {p}"),
            (None, Some(r)) => format!("{at}{next} at Renown {r}"),
            (None, None) if compact => String::new(),
            (None, None) => v.stage_name.clone(),
        };
    }
    if let Some(s) = v.sleep.as_ref().filter(|s| !s.is_empty()) {
        return format!("Inactive \u{b7} {s}");
    }
    if v.count > 0 {
        String::new()
    } else {
        "Wear 2 pieces to activate it".into()
    }
}

/// `setCard`: the head (name and count), the role (full card), the places worn, the stage line and each tier.
pub fn set_card_lines(v: &SetView, full: bool) -> Vec<Line> {
    let (c, hi, _) = set_shades(&v.colour);
    let count = if full || v.stage < 0 {
        format!("{}/{}", v.count, v.of)
    } else {
        format!("{}/{} \u{b7} {}", v.count, v.of, v.stage_name)
    };
    let mut out = vec![Line { spans: vec![(v.name.clone(), Ink::Rgb(hi)), (count, Ink::Dim)], ..Line::default() }];
    if full {
        let aeth = if v.aetheric { " \u{b7} Aetheric" } else { "" };
        out.push(Line::text(format!("{} \u{b7} {}{aeth}", v.prince, v.role), Ink::Dim));
    }
    out.push(Line { pips: v.places.iter().map(|&on| Pip { on, ink: Ink::Rgb(c) }).collect(), ..Line::default() });
    let stage = set_stage_text(v, !full);
    if !stage.is_empty() {
        out.push(Line::text(stage, Ink::Plain));
    }
    for t in &v.tiers {
        let ink = if t.awake { Ink::Plain } else { Ink::Dim };
        let mut spans = vec![(t.at.to_string(), Ink::Rgb(c)), (t.name.clone(), ink)];
        if let (false, Some(r)) = (full, t.recover) {
            spans.push((format!("{r}s"), Ink::Dim));
        }
        out.push(Line { spans, ..Line::default() });
        // the tier's words sit on their own line under its name, beside the number badge, as the JS's body does
        let words = if full { t.text.clone() } else { t.brief.clone() };
        out.push(Line { spans: vec![("  ".into(), ink), (words, ink)], ..Line::default() });
    }
    out
}

/// One worn set on the pack's strip: a button that picks the set's first worn piece.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WornSet {
    pub id: String,
    pub name: String,
    pub colour: String,
    pub count: u32,
    /// Of the 9 places.
    pub stage: i32,
    pub stage_name: String,
    pub tiers: Vec<Tier>,
}

/// `setStrip`'s rows: name, count of 9, a pip a tier, and the stage ("Asleep" below the first).
pub fn set_strip_lines(sets: &[WornSet]) -> Vec<Line> {
    sets.iter()
        .map(|s| {
            let (c, hi, _) = set_shades(&s.colour);
            let stage = if s.stage < 0 { "Asleep".to_string() } else { s.stage_name.clone() };
            Line {
                spans: vec![(s.name.clone(), Ink::Rgb(hi)), (format!("{}/9", s.count), Ink::Dim), (stage, Ink::Plain)],
                pips: s.tiers.iter().map(|t| Pip { on: t.awake, ink: Ink::Rgb(c) }).collect(),
                ..Line::default()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_words() {
        let mut v = SetView { stage: 0, stage_name: "Kindled".into(), count: 2, ..SetView::default() };
        assert_eq!(set_stage_text(&v, false), "Kindled");
        v.next_stage = Some("Bright".into());
        v.held_piece = Some("Helm".into());
        v.renown_next = Some(40);
        assert_eq!(set_stage_text(&v, false), "Kindled \u{b7} Bright: grow your Helm, reach Renown 40");
        assert_eq!(set_stage_text(&v, true), "Bright: grow your Helm, reach Renown 40");
        let asleep = SetView { stage: -1, ..SetView::default() };
        assert_eq!(set_stage_text(&asleep, false), "Wear 2 pieces to activate it");
        let (c, hi, lo) = set_shades("#808080");
        assert_eq!(c[0], 128.0 / 255.0);
        assert_eq!(hi[0], 185.0 / 255.0); // 128 + 127 x 0.45 = 185.15
        assert_eq!(lo[0], 58.0 / 255.0); // 128 x 0.45 = 57.6
    }
}
