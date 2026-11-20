//! The notice stack (`src/ui/enhanced/enhancedNotice.js`, its sheet `src/ui/enhanced/enhancedStyle.js` `.notice-*`): a click-anywhere
//! box's words as a panel sliding in at the right edge, its quiet "click or press a key" caption under them, and the
//! HUD's PopupText lines as toasts in the same stack (one panel a line, a quest herald's kind, title and line as one).
//!
//! Departures, each named:
//! - The slide in and out is the app's: each panel carries its `slide` (0 out, 1 in) and the sheet moves it by that
//!   share of its width, fading it the same.
//! - The draw watchdog (a box that stops drawing is released) is the app's timer; `ToastModel` keeps the toast ids.
//! - Under Plus a box is the kit's Panel (the kit's FRAME_ROLES name `.notice`); plain Enhanced draws the sheet's own
//!   ground, edge and brass left rule.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::skin::Skin;
use crate::tones::{alpha, c};

use super::paint::{frame, ink, ink_rgba};

/// The panel's slide (ms), a toast's fade under Plus (ms), and how long a box may go undrawn before it is released.
pub const NOTICE_SLIDE_MS: f64 = 260.0;
pub const TOAST_FADE_MS: f64 = 700.0;
pub const NOTICE_WATCHDOG_MS: f64 = 400.0;
/// ClickAnywhereToClose, said the enhanced way.
pub const NOTICE_HINT: &str = "click or press a key";

/// A row's own face (a quest herald's three weights).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowClass {
    HeraldKind,
    HeraldTitle { main: bool },
    HeraldLine,
}

/// One line of a box: a string, a centred or highlighted record, or tab-stopped cells.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Text { text: String, center: bool, highlight: bool, class: Option<RowClass> },
    Cells(Vec<String>),
}

impl Row {
    pub fn plain(text: &str) -> Row {
        Row::Text { text: text.into(), center: false, highlight: false, class: None }
    }
}

/// One panel: a box's rows and its hint (None for no hint), or a toast.
#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub rows: Vec<Row>,
    pub hint: Option<String>,
    pub toast: bool,
    /// 0 out, 1 in.
    pub slide: f64,
}

impl Panel {
    /// A box with the default caption.
    pub fn boxed(rows: Vec<Row>) -> Panel {
        Panel { rows, hint: Some(NOTICE_HINT.into()), toast: false, slide: 1.0 }
    }
    /// A HUD line.
    pub fn toast(rows: Vec<Row>) -> Panel {
        Panel { rows, hint: None, toast: true, slide: 1.0 }
    }
}

/// The stack: boxes first, toasts under them (a box is put ahead of the first toast).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NoticeData {
    pub panels: Vec<Panel>,
    /// Where the travel view's block stands at the right edge: the stack keeps clear of it (`data-tview-block`).
    pub block_foot_top: Option<f64>,
}

/// What a press asks: a box is dismissed by any click or key (the box's own ClickAnywhereToClose).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeRequest {
    Dismiss,
}

/// Any key dismisses while a box (not a toast) stands.
pub fn key(d: &NoticeData) -> Option<NoticeRequest> {
    d.panels.iter().any(|p| !p.toast).then_some(NoticeRequest::Dismiss)
}

/// A PopupText model's toasts by row id: which ids are new, and which were popped and slide out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToastModel {
    pub ids: Vec<u64>,
}

impl ToastModel {
    /// One frame's ids: answers (the new ones, the released ones). A hidden frame with no rows keeps them all.
    pub fn step(&mut self, ids: &[u64], visible: bool) -> (Vec<u64>, Vec<u64>) {
        let fresh: Vec<u64> = ids.iter().copied().filter(|i| !self.ids.contains(i)).collect();
        if !visible && ids.is_empty() {
            return (fresh, Vec::new());
        }
        let gone: Vec<u64> = self.ids.iter().copied().filter(|i| !ids.contains(i)).collect();
        self.ids.retain(|i| ids.contains(i));
        self.ids.extend(fresh.iter().copied());
        (fresh, gone)
    }
}

fn plus(v: &View) -> bool {
    v.dress.skin == Skin::EnhancedPlus
}

/// A row's face, ink and centring.
fn row_style(v: &View, row: &Row, toast: bool) -> (Face, crate::kit::Ink, bool) {
    let gold = ink_rgba(v, c("rgb(243,239,44)"));
    let gold = crate::kit::Ink { shadow: Some(c("rgb(93,77,12)")), ..gold };
    match row {
        Row::Cells(_) => (Face::Body, ink(v, "#d8cfae"), false),
        Row::Text { center, highlight, class, .. } => match (class, toast) {
            (Some(RowClass::HeraldKind), true) => (Face::Small, ink(v, "#c08a3e"), true),
            (Some(RowClass::HeraldTitle { main: true }), true) => (Face::Body, ink(v, "#e8c170"), true),
            (Some(RowClass::HeraldLine), true) => (Face::Small, ink(v, "#d8cfae"), true),
            (_, true) => (Face::Body, gold, true),
            _ if *highlight => (Face::Body, ink(v, "#8c3a32"), *center),
            _ => (Face::Body, ink(v, "#d8cfae"), *center),
        },
    }
}

/// The lines a row wraps to inside `w`.
fn row_lines(v: &View, row: &Row, face: Face, w: f64) -> Vec<String> {
    match row {
        Row::Cells(cells) => vec![cells.join("    ")],
        Row::Text { text, class, .. } => {
            let t = if matches!(class, Some(RowClass::HeraldKind)) { text.to_uppercase() } else { text.clone() };
            if t.is_empty() {
                vec![String::new()]
            } else {
                v.measure.wrap(face, &t, w)
            }
        }
    }
}

/// The stack at the right edge, centred on the screen's height.
/// A row's wrapped lines, its face, its ink and whether it is centred.
type Line = (Vec<String>, Face, crate::kit::Ink, bool);

pub fn sheet(v: &View, d: &NoticeData) -> Sheet<NoticeRequest> {
    let mut s = Sheet::new();
    let narrow = v.w <= 640.0;
    let cap = (520.0f64).min(v.w * if narrow { 0.88 } else { 0.7 });
    let mut boxes: Vec<(Rect, &Panel, Vec<Line>, f64)> = Vec::new();
    let mut ordered: Vec<&Panel> = d.panels.iter().filter(|p| !p.toast).collect();
    ordered.extend(d.panels.iter().filter(|p| p.toast));
    for p in ordered {
        let (pt, pr, pb, pl) = match (p.toast, narrow) {
            (true, false) => (8.0, 18.0, 8.0, 14.0),
            (true, true) => (6.0, 12.0, 6.0, 10.0),
            (false, false) => (14.0, 20.0, 10.0, 18.0),
            (false, true) => (10.0, 14.0, 8.0, 12.0),
        };
        let inner_max = cap - pl - pr - 4.0;
        let mut rows = Vec::new();
        let mut content_w: f64 = 0.0;
        let mut h = 0.0;
        for row in &p.rows {
            let (face, ink, centre) = row_style(v, row, p.toast);
            let lines = row_lines(v, row, face, inner_max);
            for l in &lines {
                content_w = content_w.max(v.measure.width(face, l));
            }
            h += lines.len() as f64 * v.measure.line_h(face) + 2.0;
            rows.push((lines, face, ink, centre));
        }
        let hint_h = match &p.hint {
            Some(hint) => {
                content_w = content_w.max(v.measure.width(Face::Small, &hint.to_uppercase()));
                10.0 + 6.0 + v.measure.line_h(Face::Small)
            }
            None => 0.0,
        };
        let w = (content_w + pl + pr + 4.0).min(cap).ceil();
        let r = Rect::new(0.0, 0.0, w, (pt + h + hint_h + pb).ceil());
        boxes.push((r, p, rows, hint_h));
    }
    let gap = if narrow { 6.0 } else { 10.0 };
    let total: f64 = dfo_js::sum(boxes.iter().map(|b| b.0.h)) + gap * boxes.len().saturating_sub(1) as f64;
    let mut y = match d.block_foot_top {
        Some(top) => (top - 12.0 - total).max(8.0),
        None => ((v.h - total) / 2.0).floor().max(8.0),
    };
    let mut any_box = false;
    for (r, p, rows, hint_h) in boxes {
        let slide = p.slide.clamp(0.0, 1.0);
        let r = Rect::new(v.w - r.w + (1.0 - slide) * r.w * 1.1, y, r.w, r.h);
        y += r.h + gap;
        if r.x >= v.w {
            continue;
        }
        let a = slide;
        let edge_left = if p.toast { alpha(c("rgb(243,239,44)"), 0.55 * a) } else { alpha(c("#c08a3e"), a) };
        if plus(v) && !p.toast {
            s.boxed(r, Role::Panel, Look::REST);
            s.fill(Rect::new(r.x, r.y, 4.0, r.h), edge_left);
        } else {
            s.fill(r, alpha(c("rgba(10,12,17,0.9)"), if p.toast { 0.82 * a } else { 0.9 * a }));
            frame(&mut s, r, 2.0, alpha(c("rgba(125,116,96,0.6)"), 0.6 * a));
            s.fill(Rect::new(r.x, r.y, 4.0, r.h), edge_left);
        }
        let (pt, pl) = if p.toast {
            (if narrow { 6.0 } else { 8.0 }, if narrow { 10.0 } else { 14.0 })
        } else if narrow {
            (10.0, 12.0)
        } else {
            (14.0, 18.0)
        };
        let inner = Rect::new(r.x + 4.0 + pl, r.y + pt, r.w - 4.0 - pl - if p.toast { 18.0 } else { 20.0 }, r.h);
        let mut ty = inner.y;
        for (lines, face, ink, centre) in rows {
            let lh = v.measure.line_h(face);
            for l in lines {
                if centre {
                    s.text(inner.x + inner.w / 2.0, ty, l, face, ink, Align::Centre);
                } else {
                    s.text(inner.x, ty, l, face, ink, Align::Left);
                }
                ty += lh;
            }
            ty += 2.0;
        }
        if let Some(hint) = &p.hint {
            let rule_y = ty + 10.0;
            s.fill(Rect::new(inner.x, rule_y, inner.w, 1.0), c("rgba(125,116,96,0.35)"));
            s.text(inner.right(), rule_y + 6.0, hint.to_uppercase(), Face::Small, ink(v, "#9c937d"), Align::Right);
            let _ = hint_h;
        }
        any_box |= !p.toast;
    }
    if any_box {
        // the box's own click-anywhere: the whole screen answers
        s.hit(v.screen(), NoticeRequest::Dismiss);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::{assert_inside, view};

    fn sample() -> NoticeData {
        NoticeData {
            panels: vec![
                Panel::boxed(vec![Row::plain("You are healthy."), Row::Cells(vec!["Gold".into(), "1,204".into()])]),
                Panel::toast(vec![Row::plain("Your Long Blade skill has increased.")]),
                Panel::toast(vec![
                    Row::Text {
                        text: "New entry".into(),
                        center: true,
                        highlight: false,
                        class: Some(RowClass::HeraldKind),
                    },
                    Row::Text {
                        text: "The Wayrest Painting".into(),
                        center: true,
                        highlight: false,
                        class: Some(RowClass::HeraldTitle { main: true }),
                    },
                ]),
            ],
            block_foot_top: None,
        }
    }

    #[test]
    fn stack_stays_inside_and_a_box_takes_the_click() {
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
                let v = view(w, h, skin);
                let s = sheet(&v, &sample());
                assert_inside(&v, &s);
                assert_eq!(s.hit_at(5.0, 5.0), Some(NoticeRequest::Dismiss));
                assert!(s.words().contains(&"CLICK OR PRESS A KEY"));
            }
        }
        let toasts = NoticeData { panels: vec![Panel::toast(vec![Row::plain("A line.")])], block_foot_top: None };
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        assert!(sheet(&v, &toasts).hits().is_empty());
        assert_eq!(key(&toasts), None);
        assert_eq!(key(&sample()), Some(NoticeRequest::Dismiss));
    }

    #[test]
    fn toasts_pop_by_id() {
        let mut m = ToastModel::default();
        assert_eq!(m.step(&[1, 2], true), (vec![1, 2], vec![]));
        assert_eq!(m.step(&[2, 3], true), (vec![3], vec![1]));
        assert_eq!(m.step(&[], false), (vec![], vec![]));
        assert_eq!(m.ids, vec![2, 3]);
        assert_eq!(m.step(&[], true), (vec![], vec![2, 3]));
    }
}
