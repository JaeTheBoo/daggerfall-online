//! A seat's works and gifts on the notice board, ported from `src/ui/seatWorks.js`: "The Works" (each standing or
//! raisable work's line, a lever under each the guild may raise, the stockpile) and the gift box (the rule line, a
//! row a material the member holds with its count and Give, the Siege Camp's holdings, the recent gifts).
//!
//! Which works stand, which may be raised, their lines and their grades' silver are src/net/fortLaw.js's; what a member may
//! give is src/net/seatGiftLaw.js's: the host hands them in as rows. A press is a request ([`SeatAsk`]); the count typed is
//! kept between 1 and the most held, the server judges the rest.

use crate::draw::{bordered, hex, thousands, wrap};
use dfo_ui::Quads;
use dfo_ui_enhanced::webfont::WebFace;

pub const WORKS_HEAD: &str = "The Works";
pub const EMPTY_STOCK: &str = "The stockpile is empty.";
pub const READING: &str = "Reading the works...";

/// `fortLeverText`: a lever's words for raising `work` to `grade` at `marks` silver.
pub fn fort_lever_text(work: &str, grade: u32, marks: i64) -> String {
    format!("Raise the {work} to grade {grade} ({} silver)", thousands(marks))
}

/// The works' stockpile line.
pub fn stock_line(stock: &[(String, i64)]) -> String {
    let held: Vec<String> =
        stock.iter().filter(|(_, n)| *n > 0).map(|(k, n)| format!("{} {k}", thousands(*n))).collect();
    if held.is_empty() {
        EMPTY_STOCK.into()
    } else {
        format!("The stockpile: {}.", held.join(", "))
    }
}

/// Where a gift goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GiftPlace {
    Stockpile,
    Camp,
}

pub fn gift_head(p: GiftPlace) -> &'static str {
    match p {
        GiftPlace::Camp => "Give to the Siege Camp",
        GiftPlace::Stockpile => "Give to the stockpile",
    }
}

pub fn gift_rule_line(p: GiftPlace) -> &'static str {
    match p {
        GiftPlace::Camp => "Any member may give materials from their Stores or their bag - what they gathered, made or bought with silver, never with gold. The Siege Camp is spent at the Turning on the siege it is raised for, and nothing given comes back. Each unit you gathered or made counts 1 influence a silver of its value for your guild here, as a seat writ's delivery does.",
        GiftPlace::Stockpile => "Any member may give materials from their Stores or their bag - what they gathered, made or bought with silver, never with gold. The works take what they need from the stockpile, and nothing given comes back. Each unit you gathered or made counts 1 influence a silver of its value for your guild here, as a seat writ's delivery does.",
    }
}

pub const GIFT_NONE: &str = "You hold none of what it takes, in your Stores or your bag.";

/// `giftLine`: a recent gift.
pub fn gift_line(who: &str, units: i64, material: &str) -> String {
    format!("{who} gave {} {material}.", thousands(units))
}

/// `giftDoneText`: the answer to a gift (`repeat` already made; `counted` it counted as influence).
pub fn gift_done_text(place: GiftPlace, units: i64, material: &str, seat: &str, repeat: bool, counted: bool) -> String {
    if repeat {
        return "That gift was already made.".into();
    }
    let n = thousands(units);
    let done = match place {
        GiftPlace::Camp => format!("You gave {n} {material} to the Siege Camp at {seat}."),
        GiftPlace::Stockpile => format!("You gave {n} {material} to the stockpile at {seat}."),
    };
    let tail = if counted {
        "It counts as influence for your guild here."
    } else {
        "It counts no influence this week: only a member seven days in the guild, whose account fights for it this week, counts."
    };
    format!("{done} {tail}")
}

/// `seat.gift.choice`.
pub fn gift_choice_text(material: &str, stores: i64, bag: i64) -> String {
    format!("{material}: {} in your Stores, {} in your bag", thousands(stores), thousands(bag))
}

/// The camp's holdings line.
pub fn camp_line(contents: &[(String, i64)]) -> String {
    let held: Vec<String> =
        contents.iter().filter(|(_, q)| *q > 0).map(|(k, q)| format!("{} {k}", thousands(*q))).collect();
    if held.is_empty() {
        "The Siege Camp is empty.".into()
    } else {
        format!("The Siege Camp holds: {}.", held.join(", "))
    }
}

/// A work as the law reads it: its line, and its lever when the guild may raise it now (`(work id, words)`).
#[derive(Debug, Clone, PartialEq)]
pub struct WorkRow {
    pub line: String,
    pub lever: Option<(String, String)>,
}

/// A material the member may give: its key, its name, what is in their Stores and bag, the most they may give.
#[derive(Debug, Clone, PartialEq)]
pub struct GiftChoice {
    pub key: String,
    pub name: String,
    pub stores: i64,
    pub bag: i64,
    pub most: i64,
}

/// The panel's state: the works (none while reading), the stockpile, the gifts, the counts typed and whether a
/// request is in flight (the buttons are off).
#[derive(Debug, Clone, PartialEq)]
pub struct SeatWorksView {
    pub works: Option<Vec<WorkRow>>,
    pub stock: Vec<(String, i64)>,
    pub gift_place: Option<GiftPlace>,
    pub choices: Vec<GiftChoice>,
    pub counts: Vec<i64>,
    pub camp: Vec<(String, i64)>,
    pub recent: Vec<String>,
    pub busy: bool,
}

/// A press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeatAsk {
    Begin(String),
    Give { material: String, units: i64 },
}

/// The count a Give sends: the typed count, held between 1 and the most.
pub fn give_units(typed: i64, most: i64) -> i64 {
    typed.max(1).min(most)
}

/// The panel as drawn: its buttons' rects and what each asks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeatWorksLayout {
    pub buttons: Vec<([f64; 4], SeatAsk)>,
    pub height: f64,
}

/// Draws the panel into the column `[x, y, w]` with `body` (15px) and `small` (13px) faces.
pub fn draw_seat_works(
    out: &mut Quads,
    v: &SeatWorksView,
    body: &WebFace,
    small: &WebFace,
    x: f64,
    y: f64,
    w: f64,
) -> SeatWorksLayout {
    let text = hex("#e9e1cf", 1.0);
    let head = hex("#c08a3e", 1.0);
    let mut lay = SeatWorksLayout::default();
    let mut yy = y;
    let para = |out: &mut Quads, yy: &mut f64, face: &WebFace, t: &str, c| {
        for l in wrap(face, t, w) {
            face.draw(out, &l, x, *yy, c);
            *yy += face.line_h;
        }
        *yy += 6.0;
    };
    let mut button = |out: &mut Quads, yy: &mut f64, label: &str, ask: SeatAsk, bx: f64, busy: bool| {
        let bw = body.width(label) + 20.0;
        let r = [bx, *yy, bw, body.line_h + 8.0];
        bordered(out, r, hex("#1b1712", if busy { 0.5 } else { 0.95 }), hex("#7a5424", 1.0), 1.0);
        body.draw(out, label, bx + 10.0, *yy + 4.0, if busy { hex("#8f8676", 1.0) } else { text });
        if !busy {
            lay.buttons.push((r, ask));
        }
        r
    };
    small.draw(out, &WORKS_HEAD.to_uppercase(), x, yy, head);
    yy += small.line_h + 8.0;
    match &v.works {
        None => para(out, &mut yy, body, READING, text),
        Some(rows) => {
            for r in rows {
                para(out, &mut yy, body, &r.line, text);
                if let Some((id, words)) = &r.lever {
                    let b = button(out, &mut yy, words, SeatAsk::Begin(id.clone()), x, v.busy);
                    yy += b[3] + 8.0;
                }
            }
            para(out, &mut yy, body, &stock_line(&v.stock), text);
        }
    }
    if let Some(place) = v.gift_place {
        yy += 10.0;
        small.draw(out, &gift_head(place).to_uppercase(), x, yy, head);
        yy += small.line_h + 8.0;
        para(out, &mut yy, body, gift_rule_line(place), text);
        if v.choices.is_empty() {
            para(out, &mut yy, body, GIFT_NONE, text);
        }
        for (i, c) in v.choices.iter().enumerate() {
            let what = gift_choice_text(&c.name, c.stores, c.bag);
            let typed = v.counts.get(i).copied().unwrap_or(c.most);
            let n = give_units(typed, c.most).to_string();
            let tail = 84.0 + 8.0 + body.width("Give") + 20.0;
            let lines = wrap(body, &what, (w - tail - 8.0).max(120.0));
            for (k, l) in lines.iter().enumerate() {
                body.draw(out, l, x, yy + k as f64 * body.line_h, text);
            }
            let fx = x + w - tail;
            bordered(out, [fx, yy, 84.0, body.line_h + 8.0], hex("#0e0c09", 0.9), hex("#5a4a30", 1.0), 1.0);
            body.draw(out, &n, fx + 6.0, yy + 4.0, text);
            let ask = SeatAsk::Give { material: c.key.clone(), units: give_units(typed, c.most) };
            let mut by = yy;
            let b = button(out, &mut by, "Give", ask, fx + 92.0, v.busy);
            yy += (lines.len() as f64 * body.line_h).max(b[3]) + 8.0;
        }
        if place == GiftPlace::Camp {
            para(out, &mut yy, body, &camp_line(&v.camp), text);
        }
        for g in &v.recent {
            for l in wrap(small, g, w) {
                small.draw(out, &l, x, yy, hex("#cdbf9f", 1.0));
                yy += small.line_h;
            }
            yy += 4.0;
        }
    }
    lay.height = yy - y;
    lay
}

impl SeatWorksLayout {
    /// The press under `(px, py)`.
    pub fn hit(&self, px: f64, py: f64) -> Option<&SeatAsk> {
        self.buttons
            .iter()
            .find(|(r, _)| px >= r[0] && py >= r[1] && px < r[0] + r[2] && py < r[1] + r[3])
            .map(|(_, a)| a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words() {
        assert_eq!(fort_lever_text("Walls", 2, 12000), "Raise the Walls to grade 2 (12,000 silver)");
        assert_eq!(stock_line(&[("stone".into(), 0)]), EMPTY_STOCK);
        assert_eq!(stock_line(&[("stone".into(), 1500), ("iron".into(), 3)]), "The stockpile: 1,500 stone, 3 iron.");
        assert_eq!(gift_line("Ana", 20, "timber"), "Ana gave 20 timber.");
        assert!(gift_done_text(GiftPlace::Camp, 5, "iron", "Wayrest", false, true)
            .starts_with("You gave 5 iron to the Siege Camp at Wayrest. It counts"));
        assert_eq!(gift_done_text(GiftPlace::Camp, 5, "iron", "W", true, true), "That gift was already made.");
        assert_eq!(camp_line(&[]), "The Siege Camp is empty.");
        assert_eq!((give_units(0, 9), give_units(50, 9), give_units(4, 9)), (1, 9, 4));
    }
}
