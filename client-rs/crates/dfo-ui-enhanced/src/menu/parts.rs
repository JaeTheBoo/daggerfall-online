//! Pieces every menu-group screen lays out with, from the enhanced sheet's shared classes (`enhancedStyle.js`): the
//! `.px-win` window, the `.act` press and its `.acts` row, the `.card`, the `.stats` pairs, the `.px-meter`, and a
//! column cursor (`Flow`) that stands in for a scrolling body. Not in the kit because they are layout, not paint.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Item, Sheet, View};
use crate::tones::{alpha, c, tokens, Rgba};

/// `.act`: its padding (8px 16px) and its least height (38px, `.rowact`).
pub const ACT_PAD_X: f64 = 16.0;
pub const ACT_H: f64 = 38.0;
/// `.acts`: 8px between presses.
pub const ACTS_GAP: f64 = 8.0;

/// One press in an `.acts` row.
#[derive(Debug, Clone, PartialEq)]
pub struct Act<R> {
    pub label: String,
    pub role: Role,
    pub disabled: bool,
    pub on: bool,
    pub req: R,
}

impl<R> Act<R> {
    pub fn new(label: impl Into<String>, req: R) -> Act<R> {
        Act { label: label.into(), role: Role::Button, disabled: false, on: false, req }
    }
    pub fn primary(label: impl Into<String>, req: R) -> Act<R> {
        Act { role: Role::Primary, ..Act::new(label, req) }
    }
    pub fn warn(label: impl Into<String>, req: R) -> Act<R> {
        Act { role: Role::Warn, ..Act::new(label, req) }
    }
    pub fn disabled(mut self, d: bool) -> Act<R> {
        self.disabled = d;
        self
    }
    pub fn on(mut self, on: bool) -> Act<R> {
        self.on = on;
        self
    }
}

/// A press's width for its word.
pub fn act_w(v: &View, label: &str) -> f64 {
    (v.measure.width(Face::Body, label) + 2.0 * ACT_PAD_X).ceil().max(ACT_H)
}

/// One press at `r`.
pub fn press<R: Clone>(s: &mut Sheet<R>, v: &View, r: Rect, a: &Act<R>) {
    let base = Look { on: a.on, disabled: a.disabled, ..Look::REST };
    s.button(v, r, &a.label, a.role, base, a.req.clone());
}

/// `.acts`: presses left to right from `(x, y)`, wrapping at `max_w`. Answers the height used.
pub fn acts<R: Clone>(s: &mut Sheet<R>, v: &View, x: f64, y: f64, max_w: f64, list: &[Act<R>]) -> f64 {
    let (mut cx, mut cy) = (x, y);
    for a in list {
        let w = act_w(v, &a.label).min(max_w);
        if cx > x && cx + w > x + max_w {
            cx = x;
            cy += ACT_H + ACTS_GAP;
        }
        press(s, v, Rect::new(cx, cy, w, ACT_H), a);
        cx += w + ACTS_GAP;
    }
    if list.is_empty() {
        0.0
    } else {
        cy + ACT_H - y
    }
}

/// The total width of an unwrapped `.acts` row.
pub fn acts_w<R>(v: &View, list: &[Act<R>]) -> f64 {
    list.iter().map(|a| act_w(v, &a.label)).sum::<f64>() + ACTS_GAP * list.len().saturating_sub(1) as f64
}

/// A column that fills from the top of `area`, scrolled by `scroll`: each `take` reserves a band and answers it
/// only while it stands wholly inside the area, so a long pane drops what falls off its foot instead of drawing
/// over the window's frame. Departure: the JS bodies scroll natively; here the app feeds `scroll` from the wheel.
#[derive(Debug, Clone, Copy)]
pub struct Flow {
    pub area: Rect,
    pub y: f64,
    /// Some band did not fit: the pane has more below.
    pub cut: bool,
}

impl Flow {
    pub fn new(area: Rect, scroll: f64) -> Flow {
        Flow { area, y: area.y - scroll.max(0.0), cut: false }
    }
    /// The next `h` pixels, then `gap` more; `None` when the band is not wholly visible.
    pub fn take(&mut self, h: f64, gap: f64) -> Option<Rect> {
        let r = Rect::new(self.area.x, self.y, self.area.w, h);
        self.y += h + gap;
        if r.y >= self.area.y && r.bottom() <= self.area.bottom() + 0.5 {
            Some(r)
        } else {
            if r.bottom() > self.area.bottom() {
                self.cut = true;
            }
            None
        }
    }
    pub fn gap(&mut self, h: f64) {
        self.y += h;
    }
    /// Words wrapped to the column; each line a band of its own.
    pub fn para<R: Clone>(&mut self, s: &mut Sheet<R>, v: &View, text: &str, face: Face, ink: crate::kit::Ink) {
        let lh = v.measure.line_h(face);
        for line in v.measure.wrap(face, text, self.area.w) {
            if let Some(r) = self.take(lh, 0.0) {
                s.text(r.x, r.y, line, face, ink, Align::Left);
            }
        }
    }
    /// The column narrowed by `l` on the left and `r` on the right.
    pub fn indent(&mut self, l: f64, r: f64) {
        self.area = Rect::new(self.area.x + l, self.area.y, (self.area.w - l - r).max(0.0), self.area.h);
    }
}

/// `.px-win`: the floating window, `w` x `h` centred in `outer` and clamped to it with a 16px gutter.
pub fn px_window(outer: Rect, w: f64, h: f64) -> Rect {
    outer.centre(w.min(outer.w - 32.0).max(0.0), h.min(outer.h - 32.0).max(0.0))
}

/// `.stats`: a two-column list of key and value (`dt` dim, `dd` bone), 7px apart. Answers the height used.
pub fn stats<R: Clone>(s: &mut Sheet<R>, v: &View, f: &mut Flow, pairs: &[(String, String)]) {
    let k = v.kit();
    let key_w = pairs.iter().map(|(a, _)| v.measure.width(Face::Small, a)).fold(0.0, f64::max) + 18.0;
    let lh = v.measure.line_h(Face::Body);
    for (a, b) in pairs {
        if let Some(r) = f.take(lh, 7.0) {
            let ky = r.y + (lh - v.measure.line_h(Face::Small)) / 2.0;
            s.text(r.x, ky, a.clone(), Face::Small, k.dim(), Align::Left);
            s.text(r.x + key_w, r.y, b.clone(), Face::Body, k.body(), Align::Left);
        }
    }
}

/// `.px-meter`: a 2px-framed channel (10px tall) and its flat fill.
pub fn meter<R: Clone>(s: &mut Sheet<R>, r: Rect, now: f64, max: f64, color: Rgba) {
    s.boxed(r, Role::Well, Look::REST);
    let frac = if max > 0.0 { now / max } else { 0.0 };
    s.meter(r.inset(2.0), frac, color);
}

/// A meter's tone (`.px-fill`, `.blood`, `.verdigris`, `.thin`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Bone,
    Blood,
    Verdigris,
    Thin,
    Gold,
}

impl Tone {
    pub fn rgba(self) -> Rgba {
        match self {
            Tone::Bone => c(tokens::ACT_WORD),
            Tone::Blood => c(tokens::BLOOD),
            Tone::Verdigris => c(tokens::VERDIGRIS),
            Tone::Thin => alpha(c(tokens::ACT_WORD), 0.75),
            Tone::Gold => c("#c9a227"),
        }
    }
}

/// `.card`: a panel with its `h3` and a dim `.meta` line under it. Answers the box it drew, from the flow.
pub fn card_head<R: Clone>(s: &mut Sheet<R>, v: &View, f: &mut Flow, title: &str, meta: &[String]) {
    let k = v.kit();
    if !title.is_empty() {
        if let Some(r) = f.take(v.measure.line_h(Face::Title), 4.0) {
            s.text(r.x, r.y, title, Face::Title, k.body(), Align::Left);
        }
    }
    for m in meta {
        f.para(s, v, m, Face::Small, k.dim());
    }
    if !meta.is_empty() {
        f.gap(12.0);
    }
}

/// `.px-qname`: a name in capitals between two wing rules.
pub fn qname<R: Clone>(s: &mut Sheet<R>, v: &View, f: &mut Flow, name: &str) {
    let k = v.kit();
    let lh = v.measure.line_h(Face::Title);
    if let Some(r) = f.take(lh, 14.0) {
        let up = name.to_uppercase();
        let w = v.measure.width(Face::Title, &up);
        let cx = r.x + r.w / 2.0;
        s.text(cx, r.y, up, Face::Title, k.body(), Align::Centre);
        let wing = ((r.w - w) / 2.0 - 14.0).clamp(0.0, 120.0);
        let wy = (r.y + lh / 2.0).floor();
        let edge = alpha(c(tokens::FRAME_EDGE), 0.7);
        s.fill(Rect::new(cx - w / 2.0 - 14.0 - wing, wy, wing, 2.0), edge);
        s.fill(Rect::new(cx + w / 2.0 + 14.0, wy, wing, 2.0), edge);
    }
}

/// A word clipped with an ellipsis to `max_w` (CSS `text-overflow: ellipsis`).
pub fn clip(v: &View, face: Face, text: &str, max_w: f64) -> String {
    if v.measure.width(face, text) <= max_w {
        return text.to_string();
    }
    let mut out: String = String::new();
    for ch in text.chars() {
        let next = format!("{out}{ch}...");
        if v.measure.width(face, &next) > max_w {
            break;
        }
        out.push(ch);
    }
    format!("{out}...")
}

/// The veil under a window that stands over the page (`.px-timersstage`'s `rgba(8,10,15,0.6)`).
pub fn stage_veil<R: Clone>(s: &mut Sheet<R>, v: &View) {
    s.fill(v.screen(), c("rgba(8,10,15,0.6)"));
}

/// What of `from` lies in `area`'s height (`overflow: auto` for content taller than its pane): surfaces and hits are
/// cut at its edges, lines of words not wholly inside are dropped.
pub fn clip_sheet<R: Clone>(v: &View, from: Sheet<R>, area: Rect) -> Sheet<R> {
    let (top, foot) = (area.y, area.bottom());
    let cut = |r: Rect| {
        let y = r.y.max(top);
        let b = r.bottom().min(foot);
        (b > y).then(|| Rect::new(r.x, y, r.w, b - y))
    };
    let mut out = Sheet::new();
    for item in from.items {
        let kept = match item {
            Item::Box { r, role, look } => cut(r).map(|r| Item::Box { r, role, look }),
            Item::Fill { r, color } => cut(r).map(|r| Item::Fill { r, color }),
            Item::Meter { r, frac, color } => cut(r).map(|r| Item::Meter { r, frac, color }),
            Item::Image { r, tex, uv, tint } => {
                (r.y >= top && r.bottom() <= foot).then_some(Item::Image { r, tex, uv, tint })
            }
            Item::Backdrop { r } => Some(Item::Backdrop { r }),
            Item::Clip { r } => Some(Item::Clip { r }),
            Item::Hit { r, req } => cut(r).map(|r| Item::Hit { r, req }),
            Item::Text { x, y, text, face, ink, align } => {
                (y >= top && y + v.measure.line_h(face) <= foot).then_some(Item::Text { x, y, text, face, ink, align })
            }
        };
        out.items.extend(kept);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    #[test]
    fn a_flow_drops_what_falls_off_its_foot() {
        let mut f = Flow::new(Rect::new(0.0, 0.0, 100.0, 50.0), 0.0);
        assert!(f.take(20.0, 0.0).is_some());
        assert!(f.take(20.0, 0.0).is_some());
        assert!(f.take(20.0, 0.0).is_none());
        assert!(f.cut);
        let mut f = Flow::new(Rect::new(0.0, 0.0, 100.0, 50.0), 20.0);
        assert!(f.take(20.0, 0.0).is_none());
        assert!(f.take(20.0, 0.0).is_some());
    }

    #[test]
    fn a_clipped_sheet_keeps_only_its_band() {
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(400.0, 300.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut s: Sheet<u8> = Sheet::new();
        s.hit(Rect::new(0.0, 0.0, 50.0, 200.0), 1);
        s.text(0.0, 150.0, "gone", Face::Body, v.kit().body(), Align::Left);
        s.text(0.0, 20.0, "kept", Face::Body, v.kit().body(), Align::Left);
        let s = clip_sheet(&v, s, Rect::new(0.0, 10.0, 400.0, 90.0));
        assert_eq!(s.words(), vec!["kept"]);
        assert_eq!(s.hits()[0].0, Rect::new(0.0, 10.0, 50.0, 90.0));
        assert_eq!(s.hit_at(5.0, 150.0), None);
    }

    #[test]
    fn acts_wrap_inside_their_width() {
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(400.0, 300.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut s: Sheet<u8> = Sheet::new();
        let list = vec![Act::new("One one one", 1), Act::new("Two two two", 2), Act::new("Three", 3)];
        let h = acts(&mut s, &v, 10.0, 10.0, 200.0, &list);
        assert_eq!(h, ACT_H * 2.0 + ACTS_GAP);
        for (r, _) in s.hits() {
            assert!(r.right() <= 210.0);
        }
    }
}
