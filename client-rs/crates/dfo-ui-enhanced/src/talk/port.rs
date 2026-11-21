//! The ported service windows' mechanism, ported from `src/ui/enhanced/enhancedPort.js` with its layout from
//! `src/ui/enhanced/enhancedPortStyle.js` PORT_CSS (`.port-*`): a classic service window read into a plain view model (title, sub,
//! size, blocks, foot) and drawn in the kit. `ports` holds the specs that build the views.
//!
//! Every press is an act the spec names (`PortRequest::Act`); the app runs it on the live classic window, as the
//! JS's act functions click the classic button's own centre. Departures: the JS's acts are closures indexed per
//! frame; here they are names. Lists and grids start at their `first` row; the window's body is one scroll window
//! (`sheet_at`). The hold-to-repeat on a spinner is the app's clock (`hold_repeat_delay`). A `canvas` block is the
//! app's picture (`TexId`).

use dfo_ui::TexId;

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{diamond, ink_of, key_cap, key_cap_w, scroll_window, GOLD};
use crate::tones::c;

/// `PORT_WATCHDOG_MS`.
pub const PORT_WATCHDOG_MS: u32 = 250;

/// `centreOf`: a classic rect's centre, panel-relative rects taking their panel's origin.
pub fn centre_of(r: [f64; 4], ox: f64, oy: f64) -> (f64, f64) {
    (ox + r[0] + r[2] / 2.0, oy + r[1] + r[3] / 2.0)
}

/// `HOLD_REPEAT`: a held spinner's first delay, its repeat, its fast repeat and after how many.
pub const HOLD_REPEAT: (u32, u32, u32, u32) = (400, 100, 40, 10);

/// `holdRepeatDelay`: the wait before the `n`th repeat.
pub fn hold_repeat_delay(n: u32) -> u32 {
    if n == 0 {
        HOLD_REPEAT.0
    } else if n < HOLD_REPEAT.3 {
        HOLD_REPEAT.1
    } else {
        HOLD_REPEAT.2
    }
}

/// `typedSpinValue`: one to three digits (spaces around allowed), else None.
pub fn typed_spin_value(text: &str) -> Option<u32> {
    let t = text.trim();
    (!t.is_empty()
        && t.len() <= 3
        && t.chars().all(|ch| ch.is_ascii_digit())
        && text.chars().all(|ch| ch.is_ascii_digit() || ch.is_whitespace()))
    .then(|| t.parse().ok())
    .flatten()
}

/// A press: its words, its act's name, and how it is dressed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PortButton {
    pub label: String,
    pub act: Option<String>,
    pub key: Option<String>,
    pub primary: bool,
    pub on: bool,
    pub disabled: bool,
    pub icon: Option<TexId>,
}

impl PortButton {
    pub fn new(label: impl Into<String>, act: impl Into<String>) -> PortButton {
        PortButton { label: label.into(), act: Some(act.into()), ..PortButton::default() }
    }
    pub fn primary(mut self, on: bool) -> PortButton {
        self.primary = on;
        self
    }
    pub fn disabled(mut self, on: bool) -> PortButton {
        self.disabled = on;
        self
    }
    pub fn key(mut self, k: &str) -> PortButton {
        self.key = Some(k.into());
        self
    }
}

/// A tile or a list row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PortItem {
    pub label: String,
    pub sub: String,
    pub value: Option<String>,
    pub icon: Option<TexId>,
    pub badge: Option<String>,
    pub act: Option<String>,
    pub on: bool,
    pub disabled: bool,
    pub muted: bool,
    /// What a press does, said at the row's end (`hint`).
    pub hint: String,
}

/// One block of a view (`blockNode`'s types).
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// Label, value, warn.
    Stats(Vec<(String, String, bool)>),
    Heading(String),
    Text {
        rows: Vec<String>,
        center: bool,
    },
    /// Presses, in a column or a centred row.
    Actions {
        items: Vec<PortButton>,
        column: bool,
    },
    Chips {
        label: Option<String>,
        items: Vec<PortButton>,
    },
    Tiles {
        title: Option<String>,
        items: Vec<PortItem>,
        list: bool,
        empty: String,
        first: usize,
        max_h: Option<f64>,
    },
    Rows {
        title: Option<String>,
        items: Vec<PortItem>,
        empty: String,
        first: usize,
        max_h: Option<f64>,
    },
    Field {
        label: Option<String>,
        value: String,
        active: bool,
        placeholder: String,
        button: Option<PortButton>,
    },
    /// A stepped value: its label, value, and the names of its down and up acts.
    Spinner {
        label: String,
        value: String,
        down: String,
        up: String,
        disabled: bool,
    },
    Group {
        title: Option<String>,
        blocks: Vec<Block>,
        card: bool,
    },
    Cols(Vec<Vec<Block>>),
    Picture {
        tex: Option<TexId>,
        alt: String,
    },
    Canvas(Option<TexId>),
    IconGrid {
        items: Vec<PortItem>,
        first: usize,
    },
}

/// `size`: the window's width class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PortSize {
    Narrow,
    #[default]
    Medium,
    Wide,
}

/// A view (`spec.view(win)`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PortView {
    pub kind: String,
    pub title: String,
    pub sub: String,
    pub size: PortSize,
    pub blocks: Vec<Block>,
    pub foot: Vec<PortButton>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PortRequest {
    /// Run the spec's act of this name on the classic window.
    Act(String),
    /// The wheel over the window's body, which scrolls up to this many pixels.
    Scroll(f64),
}

const BTN_H: f64 = 40.0;

fn btn_w(v: &View, b: &PortButton) -> f64 {
    let cap = b.key.as_deref().map_or(0.0, |k| key_cap_w(v, k) + 8.0);
    (v.measure.width(Face::Body, &b.label.to_uppercase()) + 32.0 + cap).max(104.0)
}

fn button(v: &View, s: &mut Sheet<PortRequest>, r: Rect, b: &PortButton, chip: bool) {
    let role = if b.primary { Role::Primary } else { Role::Button };
    let look = Look { on: b.on, disabled: b.disabled, ..if b.disabled { Look::REST } else { v.look_at(r) } };
    s.boxed(r, role, look);
    let face = if chip { Face::Small } else { Face::Body };
    let word = if chip { b.label.clone() } else { b.label.to_uppercase() };
    let ww = v.measure.width(face, &word);
    let cap = b.key.as_deref().map_or(0.0, |k| key_cap_w(v, k) + 8.0);
    let icon = if b.icon.is_some() { 24.0 } else { 0.0 };
    let mut x = (r.x + (r.w - ww - cap - icon) / 2.0).floor();
    if let Some(t) = b.icon {
        s.image(Rect::new(x, r.y + (r.h - 18.0) / 2.0, 18.0, 18.0), t);
        x += icon;
    }
    if let Some(k) = &b.key {
        key_cap(v, s, Rect::new(x, (r.y + (r.h - 20.0) / 2.0).floor(), key_cap_w(v, k), 20.0), k, b.primary);
        x += cap;
    }
    let ink = v.kit().ink(role, look);
    s.text(x, (r.y + (r.h - v.measure.line_h(face)) / 2.0 + 2.0).floor(), word, face, ink, Align::Left);
    if let (Some(a), false) = (&b.act, b.disabled) {
        s.hit(r, PortRequest::Act(a.clone()));
    }
}

fn rows_fit(v: &View, items: usize, max_h: Option<f64>, row_h: f64) -> usize {
    let cap = max_h.unwrap_or(v.h * 0.4);
    ((cap / row_h).floor() as usize).max(1).min(items.max(1))
}

/// The height a block takes at width `w`.
pub fn block_h(v: &View, b: &Block, w: f64) -> f64 {
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let narrow = v.w <= 760.0;
    match b {
        Block::Stats(items) => {
            let cols = ((w + 20.0) / 220.0).floor().max(1.0) as usize;
            items.len().div_ceil(cols) as f64 * (lb + 12.0)
        }
        Block::Heading(_) => ls + 8.0,
        Block::Text { rows, .. } => {
            dfo_js::sum(rows.iter().map(|r| v.measure.wrap(Face::Body, r, w).len().max(1) as f64 * lb * 1.2))
        }
        Block::Actions { items, column } => {
            if *column {
                items.len() as f64 * (BTN_H + 8.0) - 8.0
            } else {
                let widths: Vec<f64> = items.iter().map(|i| btn_w(v, i)).collect();
                crate::talk::common::wrap_centred(&widths, w, 8.0, BTN_H, 0.0, 0.0).1
            }
        }
        Block::Chips { label, items } => {
            let widths: Vec<f64> = items.iter().map(|i| v.measure.width(Face::Small, &i.label) + 20.0).collect();
            let lab = if label.is_some() { ls + 6.0 } else { 0.0 };
            lab + crate::talk::common::wrap_centred(&widths, w, 6.0, 34.0, 0.0, 0.0).1
        }
        Block::Tiles { title, items, list, max_h, .. } => {
            let head = if title.is_some() { ls + 8.0 } else { 0.0 };
            let (rh, per) =
                if *list { (60.0, 1) } else { (64.0, (((w - 8.0) + 6.0) / 64.0).floor().max(1.0) as usize) };
            let rows = items.len().div_ceil(per).max(1);
            head + 8.0 + rows_fit(v, rows, *max_h, rh) as f64 * rh
        }
        Block::Rows { title, items, max_h, .. } => {
            let head = if title.is_some() { ls + 8.0 } else { 0.0 };
            head + rows_fit(v, items.len(), *max_h, 40.0) as f64 * 40.0
        }
        Block::Field { label, .. } => {
            if narrow && label.is_some() {
                ls + 6.0 + 38.0
            } else {
                38.0
            }
        }
        Block::Spinner { .. } => 34.0,
        Block::Group { title, blocks, card } => {
            let pad = if *card { 24.0 } else { 0.0 };
            let head = if title.is_some() { ls + 8.0 } else { 0.0 };
            let inner = w - pad;
            pad + head + dfo_js::sum(blocks.iter().map(|x| block_h(v, x, inner) + 10.0))
                - if blocks.is_empty() { 0.0 } else { 10.0 }
        }
        Block::Cols(cols) => {
            if narrow {
                dfo_js::sum(cols.iter().flatten().map(|x| block_h(v, x, w) + 10.0)) - 10.0
            } else {
                let cw = (w - 18.0 * (cols.len().saturating_sub(1)) as f64) / cols.len().max(1) as f64;
                cols.iter()
                    .map(|col| dfo_js::sum(col.iter().map(|x| block_h(v, x, cw) + 10.0)) - 10.0)
                    .fold(0.0, f64::max)
            }
        }
        Block::Picture { .. } => 52.0,
        Block::Canvas(_) => (w.min(640.0) * 200.0 / 320.0).floor().min(v.h * 0.4),
        Block::IconGrid { items, .. } => {
            let per = (((w - 8.0) + 6.0) / 52.0).floor().max(1.0) as usize;
            rows_fit(v, items.len().div_ceil(per), Some(v.h * 0.5), 52.0) as f64 * 52.0 + 8.0
        }
    }
}

fn heading(v: &View, s: &mut Sheet<PortRequest>, x: f64, y: f64, t: &str) {
    s.text(x, y, t.to_uppercase(), Face::Small, ink_of(v, "#a89f88"), Align::Left);
}

fn tile(v: &View, s: &mut Sheet<PortRequest>, r: Rect, t: &PortItem, list: bool) {
    let k = v.kit();
    let look = Look { on: t.on, disabled: t.disabled, ..if t.disabled { Look::REST } else { v.look_at(r) } };
    s.boxed(r, Role::Tile, look);
    let pic = Rect::new(r.x + if list { 4.0 } else { (r.w - 42.0) / 2.0 }, r.y + (r.h - 42.0) / 2.0, 42.0, 42.0);
    match t.icon {
        Some(tex) => s.image(pic, tex),
        None => {
            let initials: String =
                t.label.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase();
            s.label(v, pic, &initials, Face::Small, ink_of(v, "#c5bda2"));
        }
    }
    if list {
        let x = pic.right() + 10.0;
        let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
        let y = r.y + (r.h - lb - if t.sub.is_empty() { 0.0 } else { ls + 2.0 }) / 2.0;
        s.text(x, y, t.label.clone(), Face::Body, k.body(), Align::Left);
        if !t.sub.is_empty() {
            s.text(x, y + lb + 2.0, t.sub.clone(), Face::Small, ink_of(v, "#8f8670"), Align::Left);
        }
    }
    if let Some(b) = &t.badge {
        s.text(
            r.right() - 3.0,
            r.bottom() - 2.0 - v.measure.line_h(Face::Small),
            b.clone(),
            Face::Small,
            ink_of(v, "#e2b064"),
            Align::Right,
        );
    }
    if let (Some(a), false) = (&t.act, t.disabled) {
        s.hit(r, PortRequest::Act(a.clone()));
    }
}

/// Draws a block into `r` (its height is `block_h`).
pub fn draw_block(v: &View, s: &mut Sheet<PortRequest>, b: &Block, r: Rect) {
    let k = v.kit();
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let narrow = v.w <= 760.0;
    match b {
        Block::Stats(items) => {
            let cols = ((r.w + 20.0) / 220.0).floor().max(1.0) as usize;
            let cw = (r.w - 20.0 * (cols - 1) as f64) / cols as f64;
            for (i, (label, value, warn)) in items.iter().enumerate() {
                let cell = Rect::new(
                    r.x + (i % cols) as f64 * (cw + 20.0),
                    r.y + (i / cols) as f64 * (lb + 12.0),
                    cw,
                    lb + 12.0,
                );
                s.text(
                    cell.x + 2.0,
                    cell.y + (lb - ls) / 2.0 + 5.0,
                    label.to_uppercase(),
                    Face::Small,
                    ink_of(v, "#8f8670"),
                    Align::Left,
                );
                let val = if value.is_empty() { "-".to_string() } else { value.clone() };
                s.text(
                    cell.right() - 2.0,
                    cell.y + 5.0,
                    val,
                    Face::Body,
                    ink_of(v, if *warn { "#e0584a" } else { "#efe8d6" }),
                    Align::Right,
                );
                s.fill(Rect::new(cell.x, cell.bottom() - 2.0, cell.w, 2.0), c("rgba(125,116,96,0.3)"));
            }
        }
        Block::Heading(t) => heading(v, s, r.x, r.y, t),
        Block::Text { rows, center } => {
            let mut y = r.y;
            for row in rows {
                for l in v.measure.wrap(Face::Body, row, r.w) {
                    if *center {
                        s.text(r.x + r.w / 2.0, y, l, Face::Body, ink_of(v, "#d8cfae"), Align::Centre);
                    } else {
                        s.text(r.x, y, l, Face::Body, ink_of(v, "#d8cfae"), Align::Left);
                    }
                    y += lb * 1.2;
                }
            }
        }
        Block::Actions { items, column } => {
            if *column {
                for (i, it) in items.iter().enumerate() {
                    button(v, s, Rect::new(r.x, r.y + i as f64 * (BTN_H + 8.0), r.w, BTN_H), it, false);
                }
            } else {
                let widths: Vec<f64> = items.iter().map(|i| btn_w(v, i)).collect();
                let (at, _) = crate::talk::common::wrap_centred(&widths, r.w, 8.0, BTN_H, r.x + r.w / 2.0, r.y);
                for ((it, (x, y)), w) in items.iter().zip(at).zip(widths) {
                    button(v, s, Rect::new(x, y, w, BTN_H), it, false);
                }
            }
        }
        Block::Chips { label, items } => {
            let mut y = r.y;
            if let Some(l) = label {
                heading(v, s, r.x, y, l);
                y += ls + 6.0;
            }
            let (mut x, mut row_y) = (r.x, y);
            for it in items {
                let w = v.measure.width(Face::Small, &it.label) + 20.0 + if it.icon.is_some() { 24.0 } else { 0.0 };
                if x + w > r.right() && x > r.x {
                    x = r.x;
                    row_y += 40.0;
                }
                button(v, s, Rect::new(x, row_y, w, 34.0), it, true);
                x += w + 6.0;
            }
        }
        Block::Tiles { title, items, list, empty, first, max_h } => {
            let mut y = r.y;
            if let Some(t) = title {
                heading(v, s, r.x, y, t);
                y += ls + 8.0;
            }
            if items.is_empty() {
                s.text(r.x + 4.0, y + 6.0, empty.clone(), Face::Body, ink_of(v, "#9c937d"), Align::Left);
                return;
            }
            let (rh, per) =
                if *list { (60.0, 1) } else { (64.0, (((r.w - 8.0) + 6.0) / 64.0).floor().max(1.0) as usize) };
            let fit = rows_fit(v, items.len().div_ceil(per), *max_h, rh) * per;
            for (n, t) in items.iter().skip(*first).take(fit).enumerate() {
                let tr = if *list {
                    Rect::new(r.x + 4.0, y + 4.0 + n as f64 * rh, r.w - 8.0, 54.0)
                } else {
                    Rect::new(r.x + 4.0 + (n % per) as f64 * 64.0, y + 4.0 + (n / per) as f64 * rh, 58.0, 58.0)
                };
                tile(v, s, tr, t, *list);
            }
        }
        Block::Rows { title, items, empty, first, max_h } => {
            let mut y = r.y;
            if let Some(t) = title {
                heading(v, s, r.x, y, t);
                y += ls + 8.0;
            }
            if items.is_empty() {
                s.text(r.x + 4.0, y + 6.0, empty.clone(), Face::Body, ink_of(v, "#9c937d"), Align::Left);
                return;
            }
            let fit = rows_fit(v, items.len(), *max_h, 40.0);
            for (n, it) in items.iter().skip(*first).take(fit).enumerate() {
                let rr = Rect::new(r.x, y + n as f64 * 40.0, r.w, 38.0);
                let live = it.act.is_some() && !it.disabled;
                let lit = it.on || (live && rr.contains(v.pointer.x, v.pointer.y));
                if lit {
                    diamond(s, rr.x + 14.0, rr.y + 19.0, 6.0, c(GOLD));
                }
                s.fill(Rect::new(rr.x, rr.bottom(), rr.w, 2.0), c("rgba(125,116,96,0.25)"));
                let ink = if lit {
                    k.gold()
                } else if it.muted {
                    ink_of(v, "#9c937d")
                } else {
                    ink_of(v, "#d8cfae")
                };
                let ty = rr.y + (38.0 - lb - if it.sub.is_empty() { 0.0 } else { ls + 2.0 }) / 2.0 + 1.0;
                s.text(rr.x + 26.0, ty.floor(), it.label.clone(), Face::Body, ink, Align::Left);
                if !it.sub.is_empty() {
                    s.text(
                        rr.x + 26.0,
                        (ty + lb + 2.0).floor(),
                        it.sub.clone(),
                        Face::Small,
                        ink_of(v, "#8f8670"),
                        Align::Left,
                    );
                }
                if let Some(val) = &it.value {
                    s.text(rr.right() - 10.0, ty.floor(), val.clone(), Face::Body, ink, Align::Right);
                }
                if !it.hint.is_empty() {
                    let room = rr.w - 36.0 - v.measure.width(Face::Body, &it.label);
                    let under = it.value.is_some() || v.measure.width(Face::Small, &it.hint.to_uppercase()) > room;
                    let hy = if under { ty + lb + 2.0 } else { rr.y + (38.0 - ls) / 2.0 };
                    s.text(
                        rr.right() - 10.0,
                        hy.floor(),
                        it.hint.to_uppercase(),
                        Face::Small,
                        ink_of(v, "#8f8670"),
                        Align::Right,
                    );
                }
                if let (Some(a), true) = (&it.act, live) {
                    s.hit(rr, PortRequest::Act(a.clone()));
                }
            }
        }
        Block::Field { label, value, active, placeholder, button: b } => {
            let mut x = r.x;
            let mut y = r.y;
            if let Some(l) = label {
                if narrow {
                    heading(v, s, x, y, l);
                    y += ls + 6.0;
                } else {
                    let lw = v.measure.width(Face::Small, &l.to_uppercase());
                    s.text(x, y + (38.0 - ls) / 2.0, l.to_uppercase(), Face::Small, ink_of(v, "#8f8670"), Align::Left);
                    x += lw + 10.0;
                }
            }
            let bw = b.as_ref().map_or(0.0, |b| btn_w(v, b) + 10.0);
            let f = Rect::new(x, y, (r.right() - x - bw).max(150f64.min(r.w)), 38.0);
            s.boxed(f, Role::Input, Look { focus: *active, ..Look::REST });
            let (text, ink) = if value.is_empty() && !active {
                (placeholder.clone(), ink_of(v, "#8f8670"))
            } else {
                (value.clone(), ink_of(v, "#efe8d6"))
            };
            let ty = f.y + (38.0 - lb) / 2.0 + 2.0;
            s.text(f.x + 10.0, ty, text.clone(), Face::Body, ink, Align::Left);
            if *active {
                s.text(f.x + 10.0 + v.measure.width(Face::Body, &text), ty, "_", Face::Body, k.gold(), Align::Left);
            }
            if let Some(b) = b {
                button(v, s, Rect::new(f.right() + 10.0, y, bw - 10.0, 38.0), b, false);
            }
        }
        Block::Spinner { label, value, down, up, disabled } => {
            let ink = ink_of(v, if *disabled { "rgba(168,159,136,0.4)" } else { "#a89f88" });
            s.text(r.x, r.y + (34.0 - ls) / 2.0, label.clone(), Face::Small, ink, Align::Left);
            let x = r.right() - 36.0 - 6.0 - 52.0 - 6.0 - 36.0;
            let dn = PortButton {
                label: "\u{2212}".into(),
                act: Some(down.clone()),
                disabled: *disabled,
                ..PortButton::default()
            };
            let upb =
                PortButton { label: "+".into(), act: Some(up.clone()), disabled: *disabled, ..PortButton::default() };
            button(v, s, Rect::new(x, r.y + 1.0, 36.0, 32.0), &dn, false);
            let shown = if *disabled { "-".to_string() } else { value.clone() };
            s.text(
                x + 36.0 + 6.0 + 26.0,
                r.y + (34.0 - lb) / 2.0 + 2.0,
                shown,
                Face::Body,
                ink_of(v, "#efe8d6"),
                Align::Centre,
            );
            button(v, s, Rect::new(x + 36.0 + 6.0 + 52.0 + 6.0, r.y + 1.0, 36.0, 32.0), &upb, false);
        }
        Block::Group { title, blocks, card } => {
            let inner = if *card {
                s.boxed(r, Role::Panel, Look::REST);
                r.inset(12.0)
            } else {
                r
            };
            let mut y = inner.y;
            if let Some(t) = title {
                heading(v, s, inner.x, y, t);
                y += ls + 8.0;
            }
            for x in blocks {
                let h = block_h(v, x, inner.w);
                draw_block(v, s, x, Rect::new(inner.x, y, inner.w, h));
                y += h + 10.0;
            }
        }
        Block::Cols(cols) => {
            if narrow {
                let mut y = r.y;
                for x in cols.iter().flatten() {
                    let h = block_h(v, x, r.w);
                    draw_block(v, s, x, Rect::new(r.x, y, r.w, h));
                    y += h + 10.0;
                }
            } else {
                let cells = r.columns(cols.len().max(1), 18.0);
                for (col, cell) in cols.iter().zip(cells) {
                    let mut y = cell.y;
                    for x in col {
                        let h = block_h(v, x, cell.w);
                        draw_block(v, s, x, Rect::new(cell.x, y, cell.w, h));
                        y += h + 10.0;
                    }
                }
            }
        }
        Block::Picture { tex, alt } => {
            let p = Rect::new(r.x + (r.w - 52.0) / 2.0, r.y, 52.0, 52.0);
            s.boxed(p, Role::Well, Look::REST);
            match tex {
                Some(t) => s.image(p.inset(2.0), *t),
                None => s.label(v, p, alt, Face::Small, k.body()),
            }
        }
        Block::Canvas(tex) => {
            let w = r.h * 320.0 / 200.0;
            let p = Rect::new((r.x + (r.w - w) / 2.0).floor(), r.y, w.floor(), r.h);
            s.fill(p, c("#000"));
            if let Some(t) = tex {
                s.image(p.inset(2.0), *t);
            }
            s.boxed(p, Role::Well, Look::REST);
        }
        Block::IconGrid { items, first } => {
            let per = (((r.w - 8.0) + 6.0) / 52.0).floor().max(1.0) as usize;
            let fit = rows_fit(v, items.len().div_ceil(per), Some(v.h * 0.5), 52.0) * per;
            for (n, it) in items.iter().skip(*first).take(fit).enumerate() {
                let cr =
                    Rect::new(r.x + 4.0 + (n % per) as f64 * 52.0, r.y + 4.0 + (n / per) as f64 * 52.0, 46.0, 46.0);
                s.boxed(cr, Role::Tile, Look { on: it.on, ..v.look_at(cr) });
                match it.icon {
                    Some(t) => s.image(cr.centre(32.0, 32.0), t),
                    None => s.label(v, cr, &it.label, Face::Small, ink_of(v, "#8f8670")),
                }
                if let Some(a) = &it.act {
                    s.hit(cr, PortRequest::Act(a.clone()));
                }
            }
        }
    }
}

/// The window's width for its size class.
pub fn port_width(v: &View, size: PortSize) -> f64 {
    match size {
        PortSize::Narrow => 420f64.min(v.w * 0.94),
        PortSize::Medium => 640f64.min(v.w * 0.94),
        PortSize::Wide => 1000f64.min(v.w * 0.96),
    }
    .floor()
}

/// The ported window over the paused world.
pub fn sheet(v: &View, view: &PortView) -> Sheet<PortRequest> {
    sheet_at(v, view, 0.0)
}

/// The window with its body scrolled `scroll` pixels (the app's, from the wheel: `Scroll`).
pub fn sheet_at(v: &View, view: &PortView, scroll: f64) -> Sheet<PortRequest> {
    let mut s = Sheet::new();
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let w = port_width(v, view.size);
    let inner = w - 40.0;
    let head_h = 12.0 + lb + if view.sub.is_empty() { 0.0 } else { 4.0 + ls } + 10.0;
    let body_h: f64 = dfo_js::sum(view.blocks.iter().map(|b| block_h(v, b, inner) + 14.0)) - 14.0 + 32.0;
    let widths: Vec<f64> = view.foot.iter().map(|b| btn_w(v, b)).collect();
    let foot_h = if view.foot.is_empty() {
        0.0
    } else {
        crate::talk::common::wrap_centred(&widths, w - 36.0, 12.0, BTN_H, 0.0, 0.0).1 + 26.0
    };
    let max_h = (v.h * 0.92).min(780.0).floor();
    let h = (head_h + body_h.max(0.0) + foot_h).min(max_h);
    s.fill(v.screen(), c("rgba(5,6,8,0.5)"));
    let win = v.screen().centre(w, h);
    s.boxed(win, Role::Window, Look::REST);
    let (head, rest) = win.cut_top(head_h);
    s.boxed(head, Role::Header, Look::REST);
    let cx = head.x + head.w / 2.0;
    s.text(cx, head.y + 12.0, view.title.to_uppercase(), Face::Body, ink_of(v, "#efe8d6"), Align::Centre);
    if !view.sub.is_empty() {
        s.text(cx, head.y + 16.0 + lb, view.sub.clone(), Face::Small, ink_of(v, "#8f8670"), Align::Centre);
    }
    let (foot, body) = rest.cut_bottom(foot_h);
    if foot_h > 0.0 {
        s.boxed(foot, Role::Footer, Look::REST);
        let (at, _) = crate::talk::common::wrap_centred(&widths, w - 36.0, 12.0, BTN_H, cx, foot.y + 12.0);
        for ((b, (x, y)), bw) in view.foot.iter().zip(at).zip(widths) {
            button(v, &mut s, Rect::new(x, y, bw, BTN_H), b, false);
        }
    }
    let mut y = body.y + 16.0 - scroll_window(&mut s, body, body_h, scroll, PortRequest::Scroll);
    for b in &view.blocks {
        let bh = block_h(v, b, inner);
        if y < body.bottom() && y + bh > body.y {
            draw_block(v, &mut s, b, Rect::new(body.x + 20.0, y, inner, bh));
        }
        y += bh + 14.0;
    }
    s.unclip();
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers() {
        assert_eq!(centre_of([10.0, 20.0, 30.0, 10.0], 100.0, 50.0), (125.0, 75.0));
        assert_eq!(hold_repeat_delay(0), 400);
        assert_eq!(hold_repeat_delay(3), 100);
        assert_eq!(hold_repeat_delay(10), 40);
        assert_eq!(typed_spin_value(" 42 "), Some(42));
        assert_eq!(typed_spin_value("1000"), None);
        assert_eq!(typed_spin_value("4a"), None);
        assert_eq!(typed_spin_value(""), None);
    }
}
