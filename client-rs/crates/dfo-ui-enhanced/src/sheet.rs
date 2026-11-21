//! A screen, built once a frame as a flat list of what to draw and where a press lands (`Sheet`), then drawn as
//! dfo-ui quads. The JS screens are DOM trees laid out by CSS; here each screen states its boxes in window pixels
//! from the same CSS numbers, and the kit paints them.
//!
//! Text: the JS dresses words in web fonts (Pixelify Sans and Silkscreen under Plus, Cormorant and Barlow under plain
//! Enhanced). Plus's faces are vendored and drawn as they are (`webfont`, when `Fonts::web` holds them); plain
//! Enhanced's are not, so its words are drawn in Daggerfall's own FNT faces, scaled.

use dfo_ui::text::{draw_text, measure_text, wrap_text, Font};
use dfo_ui::{Quad, Quads, TexId};

use crate::kit::{Ink, Kit, Look, Rect, Role};
use crate::skin::Dress;
use crate::tones::Rgba;
use crate::webfont::{WebFace, WebFaces};

/// A type size. Each maps to an FNT face and a scale (`Fonts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    /// A window's name, a big number.
    Title,
    /// Body words and labels (the CSS's 15-17px).
    Body,
    /// Captions, key hints, small print (the CSS's 11-13px).
    Small,
    /// Small at half the capitals' letter-spacing (0.06em): the pack's page tabs.
    Tight,
}

/// Widths and line heights, so a screen can lay out without a GPU. `Fonts` measures the real faces; a test can use
/// `MonoMeasure`.
pub trait Measure {
    fn width(&self, face: Face, text: &str) -> f64;
    fn line_h(&self, face: Face) -> f64;
    /// `text` broken into lines no wider than `max_w`, at spaces.
    fn wrap(&self, face: Face, text: &str, max_w: f64) -> Vec<String>;
}

/// The drawing faces: an FNT font and a scale per `Face`, or the Plus skin's own faces where `web` holds them.
pub struct Fonts {
    pub title: (Font, f64),
    pub body: (Font, f64),
    pub small: (Font, f64),
    pub web: Option<WebFaces>,
}

impl Fonts {
    fn of(&self, face: Face) -> &(Font, f64) {
        match face {
            Face::Title => &self.title,
            Face::Body => &self.body,
            Face::Small | Face::Tight => &self.small,
        }
    }
    fn web_of(&self, face: Face) -> Option<&WebFace> {
        self.web.as_ref().map(|w| match face {
            Face::Title => &w.title,
            Face::Body => &w.body,
            Face::Small => &w.small,
            Face::Tight => &w.tight,
        })
    }
}

impl Measure for Fonts {
    fn width(&self, face: Face, text: &str) -> f64 {
        if let Some(w) = self.web_of(face) {
            return w.width(text);
        }
        let (f, s) = self.of(face);
        measure_text(&f.fnt, &fold_typography(text)) * s
    }
    fn line_h(&self, face: Face) -> f64 {
        if let Some(w) = self.web_of(face) {
            return w.line_h;
        }
        let (f, s) = self.of(face);
        (f.fnt.fixed_height as f64 + 3.0) * s
    }
    fn wrap(&self, face: Face, text: &str, max_w: f64) -> Vec<String> {
        if self.web.is_some() {
            return greedy_wrap(text, max_w, |t| self.width(face, t));
        }
        let (f, s) = self.of(face);
        fold_typography(text)
            .split('\n')
            .flat_map(|para| {
                let lines = wrap_text(&f.fnt, para, max_w / s);
                // a blank paragraph keeps its line, as the mono measure and the JS's pre-wrap do
                if lines.is_empty() {
                    vec![String::new()]
                } else {
                    lines
                }
            })
            .collect()
    }
}

/// `text` broken at spaces into lines no wider than `max_w` by `width` (a word wider than that stands alone); every
/// paragraph keeps at least one line.
fn greedy_wrap(text: &str, max_w: f64, width: impl Fn(&str) -> f64) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ').filter(|w| !w.is_empty()) {
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && width(&next) > max_w {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = next;
            }
        }
        lines.push(line);
    }
    lines
}

/// A fixed-pitch stand-in for tests: every glyph `glyph` pixels wide.
pub struct MonoMeasure {
    pub glyph: f64,
}

impl Measure for MonoMeasure {
    fn width(&self, face: Face, text: &str) -> f64 {
        text.chars().count() as f64 * self.glyph * if face == Face::Title { 2.0 } else { 1.0 }
    }
    fn line_h(&self, face: Face) -> f64 {
        if face == Face::Title {
            self.glyph * 4.0
        } else {
            self.glyph * 2.0
        }
    }
    fn wrap(&self, face: Face, text: &str, max_w: f64) -> Vec<String> {
        let mut lines = Vec::new();
        for para in text.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if !line.is_empty() && self.width(face, &next) > max_w {
                    lines.push(std::mem::replace(&mut line, word.to_string()));
                } else {
                    line = next;
                }
            }
            lines.push(line);
        }
        lines
    }
}

/// Where a word stands against its x.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Centre,
    Right,
}

/// The pointer this frame, in window pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pointer {
    pub x: f64,
    pub y: f64,
    pub down: bool,
}

/// What every screen builds against: the window's size, the dress, the faces' measures and the pointer.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub w: f64,
    pub h: f64,
    pub dress: Dress,
    pub measure: &'a dyn Measure,
    pub pointer: Pointer,
}

impl<'a> View<'a> {
    pub fn new(w: f64, h: f64, dress: Dress, measure: &'a dyn Measure) -> View<'a> {
        View { w, h, dress, measure, pointer: Pointer { x: -1.0, y: -1.0, down: false } }
    }
    pub fn screen(&self) -> Rect {
        Rect::new(0.0, 0.0, self.w, self.h)
    }
    /// The look a pressable at `r` has under the pointer.
    pub fn look_at(&self, r: Rect) -> Look {
        let over = r.contains(self.pointer.x, self.pointer.y);
        Look { hover: over, pressed: over && self.pointer.down, ..Look::REST }
    }
    pub fn kit(&self) -> Kit {
        Kit::new(self.dress, None)
    }
}

/// One thing a sheet draws or answers.
#[derive(Debug, Clone, PartialEq)]
pub enum Item<R> {
    /// A surface painted by the kit.
    Box { r: Rect, role: Role, look: Look },
    /// A flat colour.
    Fill { r: Rect, color: Rgba },
    /// A meter: the channel is `r`, the fill its left `frac`.
    Meter { r: Rect, frac: f64, color: Rgba },
    /// One line of words with its top-left at `(x, y)` (or its centre / right edge, by `align`).
    Text { x: f64, y: f64, text: String, face: Face, ink: Ink, align: Align },
    /// A picture the app uploaded.
    Image { r: Rect, tex: TexId, uv: [f64; 4], tint: Rgba },
    /// The page behind a full screen.
    Backdrop { r: Rect },
    /// Where a press answers `req`. Later hits stand over earlier ones.
    Hit { r: Rect, req: R },
    /// From here on, only what falls inside `r` is drawn or pressed (`None` lifts it): a scrolling list's window.
    Clip { r: Option<Rect> },
}

/// A built screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet<R> {
    pub items: Vec<Item<R>>,
}

impl<R> Default for Sheet<R> {
    fn default() -> Self {
        Sheet { items: Vec::new() }
    }
}

impl<R: Clone> Sheet<R> {
    pub fn new() -> Sheet<R> {
        Sheet::default()
    }

    pub fn boxed(&mut self, r: Rect, role: Role, look: Look) {
        self.items.push(Item::Box { r, role, look });
    }
    pub fn fill(&mut self, r: Rect, color: Rgba) {
        self.items.push(Item::Fill { r, color });
    }
    pub fn meter(&mut self, r: Rect, frac: f64, color: Rgba) {
        self.items.push(Item::Meter { r, frac: frac.clamp(0.0, 1.0), color });
    }
    pub fn backdrop(&mut self, r: Rect) {
        self.items.push(Item::Backdrop { r });
    }
    pub fn image(&mut self, r: Rect, tex: TexId) {
        self.items.push(Item::Image { r, tex, uv: dfo_ui::FULL_UV, tint: [1.0; 4] });
    }
    /// The `uv` part of a picture in `r`.
    pub fn image_part(&mut self, r: Rect, tex: TexId, uv: [f64; 4]) {
        self.items.push(Item::Image { r, tex, uv, tint: [1.0; 4] });
    }
    pub fn hit(&mut self, r: Rect, req: R) {
        self.items.push(Item::Hit { r, req });
    }
    /// Cut what follows to `r`, until `unclip`.
    pub fn clip(&mut self, r: Rect) {
        self.items.push(Item::Clip { r: Some(r) });
    }
    pub fn unclip(&mut self) {
        self.items.push(Item::Clip { r: None });
    }
    pub fn text(&mut self, x: f64, y: f64, text: impl Into<String>, face: Face, ink: Ink, align: Align) {
        self.items.push(Item::Text { x, y, text: crate::i18n::word(text.into()), face, ink, align });
    }

    /// Words centred in `r` (both ways).
    pub fn label(&mut self, v: &View, r: Rect, text: &str, face: Face, ink: Ink) {
        let y = (r.y + (r.h - v.measure.line_h(face)) / 2.0 + 2.0).floor();
        self.text(r.x + r.w / 2.0, y, text, face, ink, Align::Centre);
    }

    /// Words wrapped to `r`'s width from its top; answers the height used.
    pub fn para(&mut self, v: &View, r: Rect, text: &str, face: Face, ink: Ink) -> f64 {
        let lh = v.measure.line_h(face);
        let text = crate::i18n::word(text.to_string());
        let lines = v.measure.wrap(face, &text, r.w);
        for (i, line) in lines.iter().enumerate() {
            self.text(r.x, r.y + i as f64 * lh, line.clone(), face, ink, Align::Left);
        }
        lines.len() as f64 * lh
    }

    /// A press: the role painted in the look the pointer gives it (over `base`'s `on` and `disabled`), its word
    /// centred, and its hit (none while disabled).
    pub fn button(&mut self, v: &View, r: Rect, text: &str, role: Role, base: Look, req: R) {
        let disabled = base.disabled;
        let look =
            Look { on: base.on, disabled, focus: base.focus, ..if disabled { Look::REST } else { v.look_at(r) } };
        self.boxed(r, role, look);
        let ink = v.kit().ink(role, look);
        let r = if look.pressed && !disabled { r.shift(1.0, 1.0) } else { r };
        self.label(v, r, text, Face::Body, ink);
        if !disabled {
            self.hit(r, req);
        }
    }

    /// The topmost request under `(x, y)`; a hit cut away by a clip does not answer there.
    pub fn hit_at(&self, x: f64, y: f64) -> Option<R> {
        self.hits().into_iter().rev().find(|(r, _)| r.contains(x, y)).map(|(_, req)| req)
    }

    /// Every request with its box (cut to the clip in force), in order (for pad focus and tests).
    pub fn hits(&self) -> Vec<(Rect, R)> {
        let mut clip: Option<Rect> = None;
        let mut out = Vec::new();
        for i in &self.items {
            match i {
                Item::Clip { r } => clip = *r,
                Item::Hit { r, req } => {
                    let r = match clip {
                        Some(c) => {
                            let (x0, y0) = (r.x.max(c.x), r.y.max(c.y));
                            let (x1, y1) = (r.right().min(c.right()), r.bottom().min(c.bottom()));
                            if x1 <= x0 || y1 <= y0 {
                                continue;
                            }
                            Rect::new(x0, y0, x1 - x0, y1 - y0)
                        }
                        None => *r,
                    };
                    out.push((r, req.clone()));
                }
                _ => {}
            }
        }
        out
    }

    /// Every word drawn, in order (for tests).
    pub fn words(&self) -> Vec<&str> {
        self.items
            .iter()
            .filter_map(|i| match i {
                Item::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// The same sheet with its requests mapped (a screen nested in another, or erased for a snapshot).
    pub fn map<S>(self, f: impl Fn(R) -> S) -> Sheet<S> {
        Sheet {
            items: self
                .items
                .into_iter()
                .map(|i| match i {
                    Item::Box { r, role, look } => Item::Box { r, role, look },
                    Item::Fill { r, color } => Item::Fill { r, color },
                    Item::Meter { r, frac, color } => Item::Meter { r, frac, color },
                    Item::Text { x, y, text, face, ink, align } => Item::Text { x, y, text, face, ink, align },
                    Item::Image { r, tex, uv, tint } => Item::Image { r, tex, uv, tint },
                    Item::Backdrop { r } => Item::Backdrop { r },
                    Item::Hit { r, req } => Item::Hit { r, req: f(req) },
                    Item::Clip { r } => Item::Clip { r },
                })
                .collect(),
        }
    }

    /// Another sheet's items laid over this one's.
    pub fn extend(&mut self, other: Sheet<R>) {
        self.items.extend(other.items);
    }

    /// The quads, in order, painted by `kit` with `fonts`.
    pub fn draw(&self, kit: &Kit, fonts: &Fonts, out: &mut Quads) {
        self.draw_spans(kit, fonts, out);
    }

    /// [`Sheet::draw`], answering the run of quads each item drew (a HUD piece's quads are moved after).
    pub fn draw_spans(&self, kit: &Kit, fonts: &Fonts, out: &mut Quads) -> Vec<std::ops::Range<usize>> {
        let mut clip: Option<Rect> = None;
        let mut spans = Vec::with_capacity(self.items.len());
        for item in &self.items {
            let from = out.len();
            match item {
                Item::Box { r, role, look } => kit.paint(out, *role, *r, *look),
                Item::Fill { r, color } => kit.fill(out, *r, *color),
                Item::Meter { r, frac, color } => {
                    kit.meter(out, Rect::new(r.x, r.y, (r.w * frac).round(), r.h), *color);
                }
                Item::Backdrop { r } => kit.backdrop(out, *r),
                Item::Image { r, tex, uv, tint } => {
                    out.push(Quad { tex: Some(*tex), x: r.x, y: r.y, w: r.w, h: r.h, uv: *uv, color: *tint })
                }
                Item::Text { x, y, text, face, ink, align } if fonts.web.is_some() => {
                    let w = fonts.width(*face, text);
                    let x = match align {
                        Align::Left => *x,
                        Align::Centre => (x - w / 2.0).floor(),
                        Align::Right => x - w,
                    };
                    draw_web_words(out, fonts.web_of(*face).expect("web faces"), text, x, *y, *ink);
                }
                Item::Text { x, y, text, face, ink, align } => {
                    let text = &fold_typography(text);
                    let (font, s) = fonts.of(*face);
                    let w = fonts.width(*face, text);
                    let x = match align {
                        Align::Left => *x,
                        Align::Centre => (x - w / 2.0).floor(),
                        Align::Right => x - w,
                    };
                    draw_words(out, font, *s, text, x, *y, *ink);
                }
                Item::Hit { .. } => {}
                Item::Clip { r } => clip = *r,
            }
            if let Some(c) = clip {
                let cut: Vec<Quad> =
                    out.drain(from..).filter_map(|q| dfo_ui::clip_quad(q, [c.x, c.y, c.w, c.h])).collect();
                out.extend(cut);
            }
            spans.push(from..out.len());
        }
        spans
    }
}

/// The JS's typographic marks as the FNT faces' ASCII (they have no curly quote, dash or ellipsis glyph).
pub fn fold_typography(text: &str) -> String {
    text.chars()
        .flat_map(|ch| match ch {
            '\u{2018}' | '\u{2019}' => vec!['\''],
            '\u{201c}' | '\u{201d}' => vec!['"'],
            '\u{2013}' | '\u{2014}' => vec!['-'],
            '\u{2026}' => vec!['.', '.', '.'],
            '\u{a0}' => vec![' '],
            '\u{2192}' => vec!['-', '>'],
            '\u{2190}' => vec!['<', '-'],
            '\u{b7}' | '\u{2022}' => vec!['-'],
            '\u{2715}' | '\u{d7}' => vec!['x'],
            '\u{2039}' => vec!['<'],
            '\u{203a}' => vec!['>'],
            '\u{2212}' => vec!['-'],
            '\u{2713}' => vec!['v'],
            '\u{25c6}' | '\u{25c7}' | '\u{25c8}' => vec!['*'],
            c => vec![c],
        })
        .collect()
}

/// Words with the dress's shadow: Plus outlines them (`OUTLINED`, a 1px dark rim and a drop), plain drops them.
fn draw_words(out: &mut Quads, font: &Font, s: f64, text: &str, x: f64, y: f64, ink: Ink) {
    let px = s.max(1.0).floor();
    if let Some(shadow) = ink.shadow {
        draw_text(out, font, text, x + px, y + px, s, shadow);
    }
    if ink.outline {
        let dark = crate::tones::c(crate::tones::frame::OUTLINE);
        for (dx, dy) in [(-px, 0.0), (px, 0.0), (0.0, -px), (0.0, px)] {
            draw_text(out, font, text, x + dx, y + dy, s, dark);
        }
    }
    draw_text(out, font, text, x, y, s, ink.color);
}

/// Words in a web face with the dress's shadow, as `draw_words` gives the FNT faces theirs.
fn draw_web_words(out: &mut Quads, face: &WebFace, text: &str, x: f64, y: f64, ink: Ink) {
    if let Some(shadow) = ink.shadow {
        face.draw(out, text, x + 1.0, y + 1.0, shadow);
    }
    if ink.outline {
        let dark = crate::tones::c(crate::tones::frame::OUTLINE);
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            face.draw(out, text, x + dx, y + dy, dark);
        }
    }
    face.draw(out, text, x, y, ink.color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin::{Dress, Skin};

    #[test]
    fn the_topmost_hit_wins_and_a_disabled_button_has_none() {
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(400.0, 300.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut s: Sheet<u8> = Sheet::new();
        s.hit(Rect::new(0.0, 0.0, 100.0, 100.0), 1);
        s.button(&v, Rect::new(10.0, 10.0, 50.0, 20.0), "Go", Role::Primary, Look::REST, 2);
        s.button(&v, Rect::new(10.0, 40.0, 50.0, 20.0), "No", Role::Button, Look::disabled(true), 3);
        assert_eq!(s.hit_at(20.0, 20.0), Some(2));
        assert_eq!(s.hit_at(20.0, 50.0), Some(1));
        assert_eq!(s.hit_at(200.0, 50.0), None);
        assert_eq!(s.words(), vec!["Go", "No"]);
        s.clip(Rect::new(0.0, 0.0, 15.0, 15.0));
        s.hit(Rect::new(10.0, 10.0, 50.0, 50.0), 4);
        s.unclip();
        assert_eq!(s.hit_at(12.0, 12.0), Some(4));
        assert_eq!(s.hit_at(30.0, 50.0), Some(1));
    }
}
