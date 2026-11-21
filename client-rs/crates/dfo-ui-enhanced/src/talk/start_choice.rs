//! The start-choice page's Plus face, ported from `src/ui/enhanced/enhancedStartChoice.js` (layout from the Plus
//! sheet's `.lvl-*` and `.stc-*` rules): the leveling question's card, with the starts as a list down the left and
//! the chosen one's story on the right (stacked on a phone), and a Choose press under it. The question stays the
//! classic StartChoiceScreen's; a press answers through it.
//!
//! The JS draws this face only under Enhanced Plus; under plain Enhanced the same window is drawn in the plain paint.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{ink_of, QUIET};
use crate::talk::leveling_choice::{card, num_key};
use crate::tones::{c, frame};

/// `START_FACE_WATCHDOG_MS`.
pub const START_FACE_WATCHDOG_MS: u32 = 400;

/// The screen's own words (`START_CHOICE_TEXT`), the hint already counted for the options.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StartText {
    pub eyebrow: String,
    pub heading: String,
    pub lead: String,
    pub homeland: String,
    pub pick: String,
    pub hint: String,
}

/// One start.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StartOption {
    pub id: String,
    pub title: String,
    pub place: String,
    pub body: String,
    pub locked: bool,
    pub lock_note: String,
    pub homeland: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StartData {
    pub options: Vec<StartOption>,
    pub cursor: usize,
    pub text: StartText,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StartRequest {
    /// `hoverIndex`.
    Hover(usize),
    /// `pressIndex`: a tap selects, and answers once its story is up.
    Press(usize),
    /// `pickIndex(cursor)`: the Choose press.
    Pick(usize),
}

pub fn sheet(v: &View, d: &StartData) -> Sheet<StartRequest> {
    let mut s = Sheet::new();
    // the phone stacks the story under the list; a short view keeps them side by side (the JS scrolls instead)
    let stacked = v.w <= 640.0 && v.h >= 600.0;
    let (lb, ls, lt) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small), v.measure.line_h(Face::Title));
    let n = d.options.len().max(1) as f64;
    let head = 22.0 + ls + 6.0 + lt + 8.0 + 2.0 * lb + 18.0 + 16.0 + 2.0 * ls + 18.0;
    let room = ((v.h * 0.92).floor() - head + 6.0) / n - 6.0;
    let row_h = (lb + 12.0).max(if stacked { 44.0 } else { 0.0 }).min(room.max(lb + 2.0));
    let list_h = d.options.len() as f64 * (row_h + 6.0) - 6.0;
    let pad = if stacked { 12.0 } else { 26.0 };
    let inner_w = 940f64.min(v.w - 32.0) - 2.0 * pad;
    let list_w = if stacked { inner_w } else { (inner_w - 16.0) * 0.4 }.max(250f64.min(inner_w));
    let detail_w = if stacked { inner_w } else { inner_w - 16.0 - list_w };
    let opt = d.options.get(d.cursor).cloned().unwrap_or_default();
    let body_lines = v.measure.wrap(Face::Body, &opt.body, detail_w - 36.0);
    let pick_h = if stacked { 44.0 } else { lb + 16.0 };
    let detail_h = 14.0 + lb + 10.0 + ls + 10.0 + body_lines.len() as f64 * lb + 10.0 + pick_h + 14.0;
    let body_h = if stacked { list_h + 16.0 + detail_h } else { list_h.max(detail_h) };
    let t = &d.text;
    let (body, _) = card(v, &mut s, 940.0, body_h, [&t.eyebrow, &t.heading, &t.lead, &t.hint]);
    for (i, o) in d.options.iter().enumerate() {
        let r = Rect::new(body.x, body.y + i as f64 * (row_h + 6.0), list_w, row_h);
        let on = i == d.cursor;
        let look = Look { on, disabled: o.locked, ..if o.locked { Look::REST } else { v.look_at(r) } };
        s.boxed(r, Role::Tile, look);
        let ty = (r.y + (row_h - lb) / 2.0 + 2.0).floor();
        let kw = num_key(v, &mut s, r.x + 10.0, ty, i + 1, on);
        let ink = if on { v.kit().gold() } else { ink_of(v, "#efe8d6") };
        s.text(r.x + 20.0 + kw, ty, o.title.to_uppercase(), Face::Body, ink, Align::Left);
        let tag = if o.locked {
            o.lock_note.clone()
        } else if o.homeland {
            t.homeland.clone()
        } else {
            String::new()
        };
        s.text(r.right() - 10.0, ty + 4.0, tag.to_uppercase(), Face::Small, ink_of(v, QUIET), Align::Right);
        if !o.locked {
            s.hit(r, StartRequest::Press(i));
        }
    }
    let dr = if stacked {
        Rect::new(body.x, body.y + list_h + 16.0, detail_w, detail_h)
    } else {
        Rect::new(body.x + list_w + 16.0, body.y, body.right() - body.x - list_w - 16.0, body.h)
    };
    s.fill(dr, c("rgba(0,0,0,0.32)"));
    s.boxed(dr, Role::Well, Look::REST);
    let (x, mut y) = (dr.x + 16.0, dr.y + 14.0);
    s.text(x, y, opt.title.to_uppercase(), Face::Body, ink_of(v, "#efe8d6"), Align::Left);
    y += lb + 10.0;
    s.text(x, y, opt.place.to_uppercase(), Face::Small, ink_of(v, frame::BRASS), Align::Left);
    y += ls + 10.0;
    for l in body_lines {
        s.text(x, y, l, Face::Body, ink_of(v, "#c5bda2"), Align::Left);
        y += lb;
    }
    let pw = v.measure.width(Face::Body, &t.pick.to_uppercase()) + 36.0;
    let pr = if stacked {
        Rect::new(dr.x + 16.0, dr.bottom() - 14.0 - pick_h, dr.w - 32.0, pick_h)
    } else {
        Rect::new(dr.right() - 16.0 - pw, dr.bottom() - 14.0 - pick_h, pw, pick_h)
    };
    let locked = d.options.get(d.cursor).is_none_or(|o| o.locked);
    s.button(v, pr, &t.pick.to_uppercase(), Role::Primary, Look::disabled(locked), StartRequest::Pick(d.cursor));
    s
}

/// The hover a pointer move gives: the start under it, if it is open.
pub fn hover_at(v: &View, d: &StartData, x: f64, y: f64) -> Option<StartRequest> {
    match sheet(v, d).hit_at(x, y)? {
        StartRequest::Press(i) => Some(StartRequest::Hover(i)),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    pub fn sample() -> StartData {
        let titles = ["Shipwrecked", "Prisoner", "Pilgrim", "Mercenary", "Noble heir", "Thief", "Scholar", "Exile"];
        StartData {
            options: titles
                .iter()
                .enumerate()
                .map(|(i, t)| StartOption {
                    id: t.to_lowercase(),
                    title: t.to_string(),
                    place: "Daggerfall, the Iliac Bay".into(),
                    body: "You wake on a cold shore with nothing but the clothes you wear.".into(),
                    locked: i == 7,
                    lock_note: "Not yet".into(),
                    homeland: i == 2,
                })
                .collect(),
            cursor: 1,
            text: StartText {
                eyebrow: "A new character".into(),
                heading: "Where does it begin?".into(),
                lead: "Choose where your story starts.".into(),
                homeland: "Homeland".into(),
                pick: "Begin here".into(),
                hint: "Click one · up/down and Enter · 1 to 8".into(),
            },
        }
    }

    #[test]
    fn rows_and_the_pick() {
        for v in views() {
            let s = sheet(&v, &sample());
            assert!(inside(&v, &s), "{}x{}", v.w, v.h);
            let hits = s.hits();
            assert!(hits.iter().any(|(_, r)| *r == StartRequest::Pick(1)));
            assert!(!hits.iter().any(|(_, r)| *r == StartRequest::Press(7)), "locked");
        }
    }
}
