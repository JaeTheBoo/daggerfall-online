//! The social panel's flat look (`SOCIAL_CSS` in `src/ui/socialPanel.js` and the guild window's `GUILD_WINDOW_CSS`),
//! as the guild window's pages draw it: a card a section, its brass heading, its notes, fields and small presses. The
//! panel's own chrome (header, tabs, the guild's column) is the panel's, not these pages'.
use dfo_ui_enhanced::kit::{Ink, Rect};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet};
use dfo_ui_enhanced::tones::c;

use crate::flow::{button_w, Flow};

pub const BONE: &str = "#e9e4d9";
pub const DIM: &str = "#9a9486";
pub const BRASS: &str = "#c08a3e";
pub const IRON: &str = "#2b323b";
pub const NOTE: &str = "#e6d3ad";

pub fn ink(css: &str) -> Ink {
    Ink { color: c(css), shadow: None, outline: false }
}

/// A one-pixel frame around `r`.
pub fn frame<R: Clone>(s: &mut Sheet<R>, r: Rect, css: &str) {
    let k = c(css);
    s.fill(Rect::new(r.x, r.y, r.w, 1.0), k);
    s.fill(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), k);
    s.fill(Rect::new(r.x, r.y + 1.0, 1.0, r.h - 2.0), k);
    s.fill(Rect::new(r.right() - 1.0, r.y + 1.0, 1.0, r.h - 2.0), k);
}

/// `.dfguild-card`: what `body` lays, with the card's padding (6 14 12), its ground and its brass top edge. Answers the
/// card's box; the flow stands 12px under it (`.dfguild-main { gap: 12px }`).
pub fn card<R: Clone>(f: &mut Flow<'_, '_, R>, body: impl FnOnce(&mut Flow<'_, '_, R>)) -> Rect {
    let top = f.y;
    let at = f.sheet.items.len();
    let (x0, w0) = (f.x, f.w);
    f.x = x0 + 1.0 + 14.0;
    f.w = w0 - 2.0 - 28.0;
    f.y = top + 2.0 + 6.0;
    body(f);
    let r = Rect::new(x0, top, w0, f.y + 12.0 + 1.0 - top);
    let mut back: Sheet<R> = Sheet::new();
    back.fill(r, c("rgba(255,255,255,0.025)"));
    frame(&mut back, r, IRON);
    back.fill(Rect::new(r.x, r.y, r.w, 2.0), c("rgba(192,138,62,0.45)"));
    let mut rest = f.sheet.items.split_off(at);
    f.sheet.items.append(&mut back.items);
    f.sheet.items.append(&mut rest);
    f.x = x0;
    f.w = w0;
    f.y = r.bottom() + 12.0;
    r
}

/// `.dfguild-card > .dfsocial-sec`: the card's heading, a diamond before it and a rule under it.
pub fn sec<R: Clone>(f: &mut Flow<'_, '_, R>, text: &str) {
    let y = f.y + 6.0;
    f.sheet.fill(Rect::new(f.x + 1.0, y + 5.0, 5.0, 5.0), c("rgba(192,138,62,0.8)"));
    f.sheet.text(f.x + 14.0, y, text.to_uppercase(), Face::Small, ink(BRASS), Align::Left);
    f.y = y + 15.0 + 6.0;
    f.sheet.fill(Rect::new(f.x, f.y, f.w, 1.0), c(IRON));
    f.y += 1.0 + 4.0;
}

/// `.dfguild-main .dfsocial-note`: 13px words at a line and a half, 3px above and below. Empty draws nothing.
pub fn note<R: Clone>(f: &mut Flow<'_, '_, R>, text: &str) {
    if text.is_empty() {
        return;
    }
    f.y += 3.0;
    f.para(text, Face::Body, ink(NOTE), 19.5, 0.0);
    f.y += 3.0;
}

/// `.dfguild-main .dfsocial-btn`: a small flat press (13px, padding 5 12), its reason beside its label when it is shut.
pub struct Press<'s> {
    pub label: &'s str,
    pub enabled: bool,
    pub why: Option<&'s str>,
    pub warn: bool,
}

pub const PRESS_H: f64 = 26.0;

impl Press<'_> {
    pub fn width(&self, f: &Flow<'_, '_, impl Clone>) -> f64 {
        let why = match (self.enabled, self.why) {
            (false, Some(w)) => 4.0 + f.v.measure.width(Face::Small, w),
            _ => 0.0,
        };
        button_w(f.v, Face::Body, self.label, 12.0) - 4.0 + why
    }

    pub fn draw<R: Clone>(&self, s: &mut Sheet<R>, f_v: &dfo_ui_enhanced::sheet::View, r: Rect, hit: R) {
        let a = if self.enabled { 1.0 } else { 0.45 };
        let ground = if self.warn { (107, 47, 40) } else { (43, 50, 59) };
        s.fill(r, c(&format!("rgba({},{},{},{a})", ground.0, ground.1, ground.2)));
        let fade = |css: (u8, u8, u8)| ink(&format!("rgba({},{},{},{a})", css.0, css.1, css.2));
        s.text(r.x + 12.0, r.y + 5.0, self.label, Face::Body, fade((233, 228, 217)), Align::Left);
        if let (false, Some(w)) = (self.enabled, self.why) {
            let x = r.x + 12.0 + f_v.measure.width(Face::Body, self.label) + 4.0;
            s.text(x, r.y + 7.0, w, Face::Small, fade((154, 148, 134)), Align::Left);
        }
        if self.enabled {
            s.hit(r, hit);
        }
    }
}

/// `.dfsocial-acts`: presses in a wrapping row (gap 6, padding 4 0).
pub fn acts<R: Clone>(f: &mut Flow<'_, '_, R>, presses: &[(Press<'_>, R)]) {
    f.y += 4.0;
    let sizes: Vec<(f64, f64)> = presses.iter().map(|(p, _)| (p.width(f), PRESS_H)).collect();
    let v = f.v;
    f.wrap_row(&sizes, (6.0, 6.0), |s, r, i| presses[i].0.draw(s, v, r, presses[i].1.clone()));
    f.y += 4.0;
}

/// `.dfsocial-label` and `.dfsocial-field` (14px, padding 6 8): a typed field, brass-edged while it has the caret.
pub fn field<R: Clone>(f: &mut Flow<'_, '_, R>, w: f64, label: &str, value: &str, focused: bool, hit: R) {
    f.y += 6.0;
    f.sheet.text(f.x, f.y, label.to_uppercase(), Face::Small, ink(DIM), Align::Left);
    f.y += 13.0 + 4.0;
    let r = Rect::new(f.x, f.y, w, 30.0);
    f.sheet.fill(r, c("rgba(0,0,0,0.35)"));
    frame(f.sheet, r, if focused { BRASS } else { IRON });
    let shown = if focused { format!("{value}_") } else { value.to_string() };
    f.sheet.text(r.x + 9.0, r.y + 7.0, shown, Face::Body, ink(BONE), Align::Left);
    f.sheet.hit(r, hit);
    f.y = r.bottom();
}
