//! The leveling question's Plus face, ported from `src/ui/enhanced/enhancedLevelingChoice.js` (layout from the Plus
//! sheet's `.lvl-*` rules): one window holding a card - eyebrow, title, lead, the options side by side (three widen
//! the window), and a hint. The question itself stays the classic LevelingChoiceScreen's: its cursor, its locks and
//! its one answer; a press here answers through it.
//!
//! The JS draws this face only under Enhanced Plus; under plain Enhanced the same window is drawn in the plain paint.
//! The draw watchdog is the app's frame loop's concern.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{ink_of, modal, GOLD, QUIET};

/// `LEVELING_FACE_WATCHDOG_MS`.
pub const LEVELING_FACE_WATCHDOG_MS: u32 = 400;

/// `LEVELING_FACE_TEXT`: the words around the options.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceText {
    pub eyebrow: String,
    pub title: String,
    pub lead: String,
    pub pick: String,
    pub hint: String,
}

impl Default for FaceText {
    fn default() -> FaceText {
        FaceText {
            eyebrow: "A new character".into(),
            title: "How will you grow?".into(),
            lead: "Choose how this character will level. It cannot be changed later.".into(),
            pick: "Choose".into(),
            hint: "Click one · up/down and Enter · 1 or 2".into(),
        }
    }
}

/// `LEVELING_FACE_TAGS`: each option's short tag.
pub fn face_tag(id: &str) -> &'static str {
    match id {
        "classic" => "Classic",
        "virtue" => "Skill bar",
        _ => "",
    }
}

/// One answer (`levelingOptions`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LevelingOption {
    pub id: String,
    pub title: String,
    pub lines: Vec<String>,
    pub locked: bool,
    pub lock_note: String,
}

/// What the classic screen holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LevelingData {
    pub options: Vec<LevelingOption>,
    pub cursor: usize,
    /// Another one-time question's own words on the same face (`faceText`).
    pub text: FaceText,
    /// Tags by option id (`faceTags`); empty means `face_tag`.
    pub tags: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LevelingRequest {
    /// The pointer over an option (`hoverIndex`).
    Hover(usize),
    /// An option pressed (`pickIndex`).
    Pick(usize),
}

/// The card shell the leveling and start questions share: the window, the eyebrow, title and lead. Answers the
/// card's inner box below the lead and the hint's line.
pub(crate) fn card<R: Clone>(v: &View, s: &mut Sheet<R>, win_w: f64, body_h: f64, t: [&str; 4]) -> (Rect, f64) {
    let [eyebrow, title, lead, hint] = t;
    let narrow = v.w <= 640.0;
    let pad = if narrow { 12.0 } else { 26.0 };
    let (ls, lb, lt) = (v.measure.line_h(Face::Small), v.measure.line_h(Face::Body), v.measure.line_h(Face::Title));
    let inner_w = win_w.min(v.w - 32.0) - 2.0 * pad;
    let lead_lines = v.measure.wrap(Face::Body, lead, inner_w);
    let hint_lines = v.measure.wrap(Face::Small, hint, inner_w);
    let head_h = ls + 6.0 + lt + 8.0 + lead_lines.len() as f64 * lb + 18.0;
    let hint_h = 16.0 + hint_lines.len() as f64 * ls;
    let h = 22.0 + head_h + body_h + hint_h + 18.0;
    let win = modal(v, s, win_w.min(v.w - 32.0), h);
    let k = v.kit();
    let cx = win.x + win.w / 2.0;
    let mut y = win.y + 22.0;
    s.text(cx, y, eyebrow.to_uppercase(), Face::Small, k.brass(), Align::Centre);
    y += ls + 6.0;
    s.text(cx, y, title.to_uppercase(), Face::Title, k.brass(), Align::Centre);
    y += lt + 8.0;
    for l in lead_lines {
        s.text(cx, y, l, Face::Body, ink_of(v, "#c9bfa4"), Align::Centre);
        y += lb;
    }
    y += 18.0;
    let body = Rect::new(win.x + pad, y, win.w - 2.0 * pad, (win.bottom() - 18.0 - hint_h - y).max(0.0));
    let mut hy = body.bottom() + 16.0;
    for l in hint_lines {
        s.text(cx, hy, l, Face::Small, ink_of(v, QUIET), Align::Centre);
        hy += ls;
    }
    (body, hint_h)
}

/// `.lvl-key`: the option's number in a small box, brass while chosen.
pub(crate) fn num_key<R: Clone>(v: &View, s: &mut Sheet<R>, x: f64, y: f64, n: usize, on: bool) -> f64 {
    let t = n.to_string();
    let w = (v.measure.width(Face::Small, &t) + 8.0).max(22.0);
    let h = v.measure.line_h(Face::Small) + 4.0;
    let r = Rect::new(x, y, w, h);
    s.boxed(r, Role::Chip, Look::on(on));
    s.label(v, r, &t, Face::Small, if on { v.kit().gold() } else { ink_of(v, "#a89f88") });
    w
}

pub fn sheet(v: &View, d: &LevelingData) -> Sheet<LevelingRequest> {
    let mut s = Sheet::new();
    let three = d.options.len() >= 3;
    let win_w: f64 = if three { 1000.0 } else { 780.0 };
    let min_col = if three { 210.0 } else { 240.0 };
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let pad = if v.w <= 640.0 { 12.0 } else { 26.0 };
    let inner_w = win_w.min(v.w - 32.0) - 2.0 * pad;
    let n = d.options.len().max(1);
    let per_row = (((inner_w + 14.0) / (min_col + 14.0)).floor() as usize).clamp(1, n);
    let col_w = (inner_w - 14.0 * (per_row - 1) as f64) / per_row as f64;
    let card_h = |o: &LevelingOption| {
        let body = v.measure.wrap(Face::Body, &o.lines.join(" "), col_w - 32.0).len() as f64;
        16.0 + lb + 10.0 + body * lb + 10.0 + 12.0 + ls + 14.0
    };
    let tallest = d.options.iter().map(card_h).fold(0.0, f64::max);
    let rows = n.div_ceil(per_row);
    let body_h = rows as f64 * tallest + 14.0 * (rows - 1) as f64;
    let t = &d.text;
    let (body, _) = card(v, &mut s, win_w, body_h, [&t.eyebrow, &t.title, &t.lead, &t.hint]);
    for (i, o) in d.options.iter().enumerate() {
        let (row, col) = (i / per_row, i % per_row);
        let r = Rect::new(body.x + col as f64 * (col_w + 14.0), body.y + row as f64 * (tallest + 14.0), col_w, tallest);
        let on = i == d.cursor;
        let look = Look { on, disabled: o.locked, ..if o.locked { Look::REST } else { v.look_at(r) } };
        s.boxed(r, Role::Tile, look);
        let (x, mut y) = (r.x + 16.0, r.y + 16.0);
        let kw = num_key(v, &mut s, x, y + 2.0, i + 1, on);
        let title_ink = if on { v.kit().gold() } else { ink_of(v, "#efe8d6") };
        s.text(x + kw + 10.0, y, o.title.to_uppercase(), Face::Body, title_ink, Align::Left);
        let tag = d.tags.iter().find(|(id, _)| *id == o.id).map_or(face_tag(&o.id), |(_, t)| t.as_str());
        s.text(r.right() - 16.0, y + 4.0, tag.to_uppercase(), Face::Small, ink_of(v, QUIET), Align::Right);
        y += lb + 10.0;
        y += s.para(v, Rect::new(x, y, col_w - 32.0, 0.0), &o.lines.join(" "), Face::Body, ink_of(v, "#c5bda2"));
        let foot_y = r.bottom() - 14.0 - ls - 12.0;
        s.fill(Rect::new(x, foot_y, col_w - 32.0, 2.0), crate::tones::c("rgba(5,6,8,0.5)"));
        let (word, ink) = if o.locked {
            (o.lock_note.to_uppercase(), ink_of(v, crate::tones::frame::BRASS))
        } else {
            (t.pick.to_uppercase(), if on { ink_of(v, GOLD) } else { ink_of(v, "#a89f88") })
        };
        s.text(x, foot_y + 12.0, word, Face::Small, ink, Align::Left);
        let _ = y;
        if !o.locked {
            s.hit(r, LevelingRequest::Pick(i));
        }
    }
    s
}

/// The hover a pointer move gives (`onpointerenter`): the option under it, if it is open.
pub fn hover_at(v: &View, d: &LevelingData, x: f64, y: f64) -> Option<LevelingRequest> {
    match sheet(v, d).hit_at(x, y)? {
        LevelingRequest::Pick(i) => Some(LevelingRequest::Hover(i)),
        h => Some(h),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    pub fn sample(n: usize) -> LevelingData {
        let opt = |id: &str, title: &str, locked| LevelingOption {
            id: id.into(),
            title: title.into(),
            lines: vec!["Grow as Daggerfall did:".into(), "use skills, then rest to level.".into()],
            locked,
            lock_note: "Not on this realm".into(),
        };
        let mut options = vec![opt("classic", "Daggerfall", false), opt("virtue", "Oblivion", true)];
        if n == 3 {
            options.push(opt("legacy", "Legacy", false));
        }
        LevelingData { options, cursor: 0, ..Default::default() }
    }

    #[test]
    fn open_options_answer_and_locked_ones_do_not() {
        for n in [2, 3] {
            for v in views() {
                let s = sheet(&v, &sample(n));
                assert!(inside(&v, &s), "{n} {}x{}", v.w, v.h);
                let hits = s.hits();
                assert!(hits.iter().any(|(_, r)| *r == LevelingRequest::Pick(0)));
                assert!(!hits.iter().any(|(_, r)| *r == LevelingRequest::Pick(1)), "locked");
            }
        }
        assert_eq!(face_tag("virtue"), "Skill bar");
    }
}
