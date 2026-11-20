//! The hotbar (`src/ui/enhanced/enhancedHotbar.js`, its sheet `HOTBAR_CSS` with `CROSSBAR_CSS` and `GEM_CSS`): the ten
//! sockets in a row over the vitals, the diamond's four in the quickslot corner, the row in diamond sockets (Gems), and
//! Plus's crossbar of two sets of eight; the press caption, the hint, the strike and deny flashes, the drop layer under
//! a window, the freed mouse's edit mode, the pad's arrange mode with a slot in hand, and the PvP set's marks and door.
//!
//! Departures, each named:
//! - A slot's picture (an item's art, a spell's icon) and the crossbar's pad glyphs are the app's pictures: the sheet
//!   draws the sigil or the initials the JS falls back to, and a crossbar badge as its button's word.
//! - The strike's ring and flash and the deny's shake are the app's animation: the state says which slot is struck
//!   now (`strike`) and the sheet draws its lit frame.
//! - A drag's ghost tile is drawn at the pointer while `drag` holds one; the drag itself (slop, hold) is the app's.

use crate::kit::Rect;
use crate::sheet::{Align, Face, Sheet, View};
use crate::skin::Skin;
use crate::tones::{alpha, c, Rgba};

use super::paint::{border, fit, frame, ink, ink_rgba, width};

/// The row's ten, the diamond's four, the crossbar's sixteen.
pub const HOTBAR_SIZE: usize = 10;
pub const DIAMOND_SIZE: usize = 4;
pub const HOTBAR_CAPACITY: usize = 16;
pub const CROSSBAR_SET: usize = 8;
/// The diamond's four places, in d-pad order.
pub const DIAMOND_POS: [&str; 4] = ["top", "bottom", "left", "right"];
/// How long the press caption stands (ms).
pub const CAPTION_MS: f64 = 1100.0;

pub const HINT_DROP: &str = "Drag any item or a spell onto a slot. Drag a slot off the bar to clear it.";
pub const HINT_EDIT: &str = "Click a slot to use it. Drag to move it, drag it off the bar or right-click to clear it.";
pub const HINT_XB: &str =
    "Drag onto a slot. In play, hold LB or RB and press the button the slot shows. The d-pad alone never uses a slot.";
pub const ARRANGE_HINT: &str = "Select a slot to take it in hand, then another to put it there. Options clears a slot.";
pub const ARRANGE_HINT_HAND: &str = "Choose a slot, or hold a bumper and press the slot's button.";
pub const ARRANGE_HINT_HAND_ROW: &str = "Select a slot to choose it.";
pub const EMPTY_SLOT: &str = "That hotbar slot is empty.";
pub const HOTBAR_FULL: &str = "The hotbar is full. Drag onto a slot to replace what is there.";

/// `PAD_ARRANGE_TEXT.choose`.
pub fn arrange_choose(name: &str) -> String {
    format!("Choose a hotbar slot for {name}.")
}
/// `PAD_ARRANGE_TEXT.picked`.
pub fn arrange_picked(name: &str) -> String {
    format!("{name} is in hand. Choose a slot for it.")
}
/// `HOTBAR_TEXT.added`.
pub fn added_text(name: &str, n: usize) -> String {
    format!("{name} is on hotbar slot {n}.")
}

/// A spell's range marks and words (self, touch, target, area, area at range).
pub const RANGE_MARK: [&str; 5] = ["\u{25cf}", "\u{270b}", "\u{2192}", "\u{25ce}", "\u{2735}"];
pub const RANGE_WORD: [&str; 5] = ["Caster only", "Touch", "Target at range", "Area around caster", "Area at range"];
/// The element's accent on a spell's stone (fire, frost, poison, shock, magic).
pub const ELEMENT_ACCENT: [&str; 5] = ["#d9643a", "#7fcbe6", "#86c255", "#e2cf6a", "#8fb4e8"];

/// How many slots stand and answer: the crossbar's sixteen, the diamond's four, the row's ten.
pub fn hotbar_size(shape: Shape) -> usize {
    match shape {
        Shape::Crossbar => HOTBAR_CAPACITY,
        Shape::Diamond => DIAMOND_SIZE,
        _ => HOTBAR_SIZE,
    }
}

fn alnum(w: &str) -> String {
    w.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

/// A spell's sigil: the initials of its words (the possessive dropped), two letters of a one-word name.
pub fn spell_sigil(name: &str) -> String {
    let dropped = drop_possessive(name);
    let words: Vec<&str> = dropped
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|w| w.chars().any(|c| c.is_ascii_alphanumeric()))
        .collect();
    if words.is_empty() {
        return "?".into();
    }
    if words.len() == 1 {
        let w: Vec<char> = alnum(words[0]).chars().collect();
        let first = w.first().map(|c| c.to_ascii_uppercase().to_string()).unwrap_or_else(|| "?".into());
        let second = w.get(1).map(|c| c.to_ascii_lowercase().to_string()).unwrap_or_default();
        return first + &second;
    }
    words.iter().take(3).filter_map(|w| alnum(w).chars().next()).collect::<String>().to_uppercase()
}

/// `'s` / `’s` at a word's end, case-blind, taken out (the JS's `/['’]s\b/gi`).
fn drop_possessive(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let apos = chars[i] == '\'' || chars[i] == '\u{2019}';
        let s = chars.get(i + 1).is_some_and(|c| *c == 's' || *c == 'S');
        let boundary = !chars.get(i + 2).is_some_and(|c| c.is_alphanumeric() || *c == '_');
        if apos && s && boundary {
            i += 2;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// A spell set to "No icon": the first letter of its first two words.
pub fn spell_initials(name: &str) -> String {
    let s: String = name
        .split(|c: char| c.is_whitespace() || c == '-')
        .map(alnum)
        .filter(|w| !w.is_empty())
        .take(2)
        .filter_map(|w| w.chars().next())
        .collect::<String>()
        .to_uppercase();
    if s.is_empty() {
        "?".into()
    } else {
        s
    }
}

/// An item's initials (the pack's tile fallback).
pub fn item_initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

/// How the bar stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shape {
    #[default]
    Row,
    /// The row of ten in diamond sockets.
    Gems,
    /// The bar's first four, laid out as the quickslot diamond.
    Diamond,
    /// Plus's two sets of eight, for a pad.
    Crossbar,
}

/// What a slot holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Empty,
    Item,
    Spell,
    /// A PvP toolkit spell.
    Kit,
}

/// The PvP set's marks on a slot.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Marks {
    pub cost: Option<u32>,
    pub short: bool,
    pub last: bool,
    /// The cast clock's shade, 0..1.
    pub cd: f64,
    pub lock: bool,
}

/// One socket (`hotbarView`'s entry).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Slot {
    pub kind: Kind,
    pub name: String,
    pub count: Option<u32>,
    /// Condition 0..100: the wear strip.
    pub condition: Option<f64>,
    /// Its kind ran out of the pack.
    pub gone: bool,
    /// The spell in hand.
    pub active: bool,
    pub element: Option<usize>,
    pub range: Option<usize>,
    pub no_icon: bool,
    /// The key (row) or pad button (crossbar) that presses it.
    pub key: String,
    /// A rarity's frame colour.
    pub rarity: Option<Rgba>,
    pub marks: Option<Marks>,
}

/// Where the bar is and what it does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// In play, over the vitals.
    #[default]
    Play,
    /// In play with the mouse freed: click, drag, right-click to clear.
    Editing,
    /// Under a window, a drop target in the drop layer.
    Dropping,
}

/// Everything the bar shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HotbarData {
    pub shape: Shape,
    pub mode: Mode,
    pub slots: Vec<Slot>,
    /// The press caption: its words, refused, and its fade (0..1).
    pub caption: Option<(String, bool, f64)>,
    /// The pad's arrange mode, and the slot in hand.
    pub arranging: bool,
    pub in_hand: Option<usize>,
    /// Something not a slot in hand (an item, a spell): the hint says so.
    pub hand_thing: bool,
    /// The struck slot now, and whether it acted.
    pub strike: Option<(usize, bool)>,
    /// A drag over a slot.
    pub dragover: Option<usize>,
    /// A drag under way: its ghost's word and whether it is clearing.
    pub drag: Option<(String, bool)>,
    /// The PvP set in force: the door's word, and its own hint under a window.
    pub pvp: Option<String>,
    pub pvp_hint: Option<String>,
    /// The crossbar's held set.
    pub held_set: Option<usize>,
    /// Under Plus the bar tucks away under a window until a drag.
    pub tucked: bool,
    /// Where the row's foot stands in play (the HUD's bottom column), and the diamond's box (the HUD's corner).
    pub foot: f64,
    pub diamond: Option<Rect>,
    pub touch: bool,
}

/// What a press on the bar asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotbarRequest {
    /// A slot pressed (a click in edit mode, a tap, its key).
    Press(usize),
    /// A right-click (or a drag off the bar) clears it.
    Clear(usize),
    /// A drag from one slot onto another.
    Move(usize, usize),
    /// Something dragged from a window onto a slot.
    Drop(usize),
    /// The pad's arrange: take a slot in hand, or put what is in hand down.
    Take(usize),
    Place(usize),
    /// The PvP menu's door.
    SecondSet,
}

/// The hint the bar shows, by the JS's own ladder.
pub fn hint_text(d: &HotbarData) -> String {
    if let (Some(_), Mode::Dropping, Some(h)) = (&d.pvp, d.mode, &d.pvp_hint) {
        return h.clone();
    }
    let xb = d.shape == Shape::Crossbar;
    if d.in_hand.is_some() || d.hand_thing {
        return if xb { ARRANGE_HINT_HAND } else { ARRANGE_HINT_HAND_ROW }.into();
    }
    if d.arranging {
        return ARRANGE_HINT.into();
    }
    if xb {
        return HINT_XB.into();
    }
    if d.mode == Mode::Editing {
        return HINT_EDIT.into();
    }
    HINT_DROP.into()
}

/// A slot's tooltip (`title`): its name and a spell's range.
pub fn slot_title(i: usize, s: &Slot) -> String {
    match s.kind {
        Kind::Empty => format!("Slot {}", i + 1),
        Kind::Spell => match s.range.and_then(|r| RANGE_WORD.get(r)) {
            Some(w) => format!("{} ({w})", s.name),
            None => s.name.clone(),
        },
        _ => s.name.clone(),
    }
}

/// A key's slot: `slot` the slot action the key means (0-based), answered while the bar is up and the slot shows.
pub fn key(d: &HotbarData, slot: Option<usize>, paused: bool) -> Option<HotbarRequest> {
    let i = slot?;
    if paused || d.mode == Mode::Dropping || i >= hotbar_size(d.shape) {
        return None;
    }
    Some(HotbarRequest::Press(i))
}

fn plus(v: &View) -> bool {
    v.dress.skin == Skin::EnhancedPlus
}

/// The bar.
pub fn sheet(v: &View, d: &HotbarData) -> Sheet<HotbarRequest> {
    let mut s = Sheet::new();
    if d.mode == Mode::Dropping && d.tucked && d.drag.is_none() && !d.arranging && d.in_hand.is_none() {
        return s;
    }
    let cells = layout(v, d);
    let dropping = d.mode == Mode::Dropping;
    for (i, r) in &cells {
        let Some(slot) = d.slots.get(*i) else { continue };
        draw_slot(v, &mut s, d, *i, slot, *r);
        if dropping || d.mode == Mode::Editing || d.touch {
            let req = if d.in_hand.is_some() || d.hand_thing {
                HotbarRequest::Place(*i)
            } else if d.arranging {
                HotbarRequest::Take(*i)
            } else if dropping {
                HotbarRequest::Drop(*i)
            } else {
                HotbarRequest::Press(*i)
            };
            s.hit(*r, req);
        }
    }
    let Some(bounds) = cells.iter().map(|(_, r)| *r).reduce(union) else { return s };
    if d.shape == Shape::Crossbar {
        crossbar_heads(v, &mut s, d, bounds);
    }
    if let Some((text, bad, fade)) = &d.caption {
        caption(v, &mut s, d, bounds, text, *bad, *fade);
    }
    if hint_shown(v, d) {
        let text = hint_text(d);
        let max = if d.shape == Shape::Diamond { bounds.w + 80.0 } else { (v.w - 32.0).min(bounds.w.max(560.0)) };
        let lines = v.measure.wrap(Face::Small, &text, max);
        let lh = v.measure.line_h(Face::Small);
        for (n, line) in lines.iter().enumerate() {
            s.text(
                bounds.x + bounds.w / 2.0,
                bounds.bottom() + 7.0 + n as f64 * lh,
                line.clone(),
                Face::Small,
                ink(v, "#a89f88"),
                Align::Centre,
            );
        }
    }
    if let (Some(word), false) = (&d.pvp, dropping) {
        let w = width(v, Face::Small, word) + 14.0;
        let r = Rect::new(bounds.x - 6.0 - w, bounds.bottom() - 22.0, w, 22.0);
        s.fill(r, c("rgba(14,16,19,0.88)"));
        frame(&mut s, r, 1.0, c("rgba(192,138,62,0.65)"));
        s.label(v, r, word, Face::Small, ink(v, "#e9d9b0"));
        s.hit(r, HotbarRequest::SecondSet);
    }
    if let Some((word, clearing)) = &d.drag {
        let (px, py) = (v.pointer.x, v.pointer.y);
        let t = Rect::new(px - 23.0, py - 23.0 - 14.0, 46.0, 46.0);
        s.fill(t, c("rgba(23,27,33,0.94)"));
        frame(&mut s, t, 2.0, c(if *clearing { "#8c3a32" } else { "#c08a3e" }));
        let ww = width(v, Face::Small, word) + 12.0;
        let wr = Rect::new(px - ww / 2.0, t.bottom() + 4.0, ww, 16.0);
        s.fill(wr, c(if *clearing { "#8c3a32" } else { "#c08a3e" }));
        s.label(v, wr, &word.to_uppercase(), Face::Small, ink(v, if *clearing { "#e9e4d9" } else { "#171b21" }));
    }
    s
}

fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect::new(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
}

/// Each shown slot's box.
/// The hint stands under the bar (`.hb-hint`, in the bar's own column): while dropping, editing or arranging.
fn hint_shown(v: &View, d: &HotbarData) -> bool {
    (d.mode != Mode::Play || d.arranging) && v.w > 760.0
}

pub fn layout(v: &View, d: &HotbarData) -> Vec<(usize, Rect)> {
    let dropping = d.mode == Mode::Dropping;
    // the drop layer stands 10px over the foot (58px under Plus, clear of the pad's prompt bar)
    let foot = if dropping { v.h - if plus(v) { 58.0 } else { 10.0 } } else { d.foot };
    match d.shape {
        Shape::Row | Shape::Gems => {
            let (cell, gap): (f64, f64) = if d.shape == Shape::Gems {
                if v.w <= 480.0 {
                    (38.0, 1.0)
                } else if v.w <= 760.0 {
                    (50.0, 2.0)
                } else {
                    (64.0, 3.0)
                }
            } else if v.w <= 480.0 {
                (32.0, 2.0)
            } else if v.w <= 760.0 {
                (40.0, 3.0)
            } else {
                (50.0, 5.0)
            };
            let n = HOTBAR_SIZE.min(d.slots.len());
            // in play the HUD's corner block owns its column: the row steps its cells down to clear it
            let room = match (dropping, d.diamond) {
                (false, Some(dr)) => v.w - 2.0 * (dr.right() + 8.0),
                _ => v.w,
            };
            let cell = cell.min(((room - (n as f64 - 1.0) * gap) / n as f64).floor()).max(32.0);
            let total = n as f64 * cell + (n.saturating_sub(1)) as f64 * gap;
            let x0 = ((v.w - total) / 2.0).floor();
            let hint = if hint_shown(v, d) { 7.0 + 2.0 * v.measure.line_h(Face::Small) } else { 0.0 };
            let y = foot - hint - cell;
            (0..n).map(|i| (i, Rect::new(x0 + i as f64 * (cell + gap), y, cell, cell))).collect()
        }
        Shape::Diamond => {
            let (cell, boxw) = if dropping || v.w <= 860.0 { (60.0, 124.0) } else { (84.0, 172.0) };
            let dr = match (dropping, d.diamond) {
                (false, Some(r)) => Rect::new(r.x, r.bottom() - boxw, boxw, boxw),
                _ => Rect::new(((v.w - boxw) / 2.0).floor(), foot - boxw - 8.0, boxw, boxw),
            };
            let mid = (boxw - cell) / 2.0;
            let at = [
                Rect::new(dr.x + mid, dr.y, cell, cell),
                Rect::new(dr.x + mid, dr.bottom() - cell, cell, cell),
                Rect::new(dr.x, dr.y + mid, cell, cell),
                Rect::new(dr.right() - cell, dr.y + mid, cell, cell),
            ];
            at.into_iter().enumerate().take(d.slots.len()).collect()
        }
        Shape::Crossbar => {
            let cell = if v.w <= 560.0 {
                30.0
            } else if v.w <= 900.0 {
                38.0
            } else {
                46.0
            };
            let (set_gap, body_gap) = if v.w <= 900.0 { (12.0, 6.0) } else { (22.0, 10.0) };
            let cluster = 3.0 * cell;
            let set_w = 2.0 * cluster + body_gap;
            let total = 2.0 * set_w + 2.0 * set_gap + 2.0;
            let x0 = ((v.w - total) / 2.0).floor();
            let y = foot - cluster;
            // where each position of a set stands in its 3x3 cluster: [cluster, row, column]
            const GRID: [(usize, f64, f64); 8] = [
                (0, 1.0, 2.0),
                (0, 3.0, 2.0),
                (0, 2.0, 1.0),
                (0, 2.0, 3.0),
                (1, 1.0, 2.0),
                (1, 2.0, 3.0),
                (1, 3.0, 2.0),
                (1, 2.0, 1.0),
            ];
            (0..HOTBAR_CAPACITY.min(d.slots.len()))
                .map(|i| {
                    let set = i / CROSSBAR_SET;
                    let (cl, row, col) = GRID[i % CROSSBAR_SET];
                    let sx = x0 + set as f64 * (set_w + 2.0 * set_gap + 2.0) + cl as f64 * (cluster + body_gap);
                    let r =
                        Rect::new(sx + (col - 1.0) * cell + 2.0, y + (row - 1.0) * cell + 2.0, cell - 4.0, cell - 4.0);
                    (i, r)
                })
                .collect()
        }
    }
}

fn draw_slot(v: &View, s: &mut Sheet<HotbarRequest>, d: &HotbarData, i: usize, slot: &Slot, r: Rect) {
    let empty = slot.kind == Kind::Empty;
    let gem = matches!(d.shape, Shape::Gems | Shape::Diamond);
    let struck = d.strike.filter(|(n, _)| *n == i);
    let r = match struck {
        Some((_, true)) => r.shift(0.0, 2.0),
        _ if d.in_hand == Some(i) => r.shift(0.0, -3.0),
        _ => r,
    };
    let marks = slot.marks.unwrap_or_default();
    let edge = if d.in_hand == Some(i) {
        "#f3cf86"
    } else if d.dragover == Some(i) {
        "#4e7f72"
    } else if let Some((_, good)) = struck {
        if good {
            "#f1d49a"
        } else {
            "#8c3a32"
        }
    } else if marks.last {
        "#e8b62c"
    } else if slot.active {
        "#c08a3e"
    } else if empty {
        "rgba(125,116,96,0.22)"
    } else {
        "rgba(125,116,96,0.55)"
    };
    let held_set = d.shape == Shape::Crossbar && d.held_set == Some(i / CROSSBAR_SET);
    let ground = if d.mode == Mode::Dropping { "rgba(10,12,17,0.92)" } else { "rgba(10,12,17,0.78)" };
    let ground = if d.dragover == Some(i) { "rgba(78,127,114,0.35)" } else { ground };
    let lit_edge = |s: &mut Sheet<HotbarRequest>, r: Rect| {
        if held_set {
            border(s, r, 2.0, ["#e8c374", "#b08a4a", "#6b5129", "#d6ad5c"].map(c));
        } else if let (Some(rar), false) = (slot.rarity, empty) {
            frame(s, r, 2.0, rar);
        } else if empty && d.in_hand != Some(i) && d.dragover != Some(i) {
            dashed(s, r, c(edge));
        } else {
            frame(s, r, 2.0, c(edge));
        }
    };
    if gem {
        diamond_fill(s, r, c(ground));
        let rim = if empty { "rgba(125,116,96,0.3)" } else { edge };
        let rim = if slot.active && d.in_hand != Some(i) && struck.is_none() { "#c08a3e" } else { rim };
        diamond_ring(s, r, slot.rarity.filter(|_| !empty).unwrap_or(c(rim)));
    } else {
        s.fill(Rect::new(r.x, r.bottom(), r.w, 2.0), c("rgba(0,0,0,0.6)"));
        s.fill(r, c(ground));
        lit_edge(s, r);
        if slot.active {
            // the brass diamond over the socket's top
            for (n, w) in [(0.0, 2.0), (1.0, 4.0), (2.0, 6.0), (3.0, 4.0), (4.0, 2.0)] {
                s.fill(Rect::new(r.x + r.w / 2.0 - w / 2.0, r.y - 4.0 + n, w, 1.0), c("#c08a3e"));
            }
        }
    }
    let face = if gem {
        r.inset(r.w * if slot.kind == Kind::Spell { 0.26 } else { 0.24 })
    } else {
        r.inset(if matches!(slot.kind, Kind::Spell | Kind::Kit) { 6.0 } else { 4.0 })
    };
    let spellish = matches!(slot.kind, Kind::Spell | Kind::Kit);
    let accent = c(slot.element.and_then(|e| ELEMENT_ACCENT.get(e)).copied().unwrap_or("#6f93c4"));
    if spellish && !gem {
        s.fill(face, c("#15253d"));
        s.fill(face.inset(face.w * 0.2), c("#1d3352"));
        frame(s, face, 1.0, accent);
    }
    let dim = slot.gone || marks.short || marks.lock;
    if !empty {
        let glyph = match slot.kind {
            Kind::Spell if slot.no_icon => spell_initials(&slot.name),
            Kind::Spell | Kind::Kit => spell_sigil(&slot.name),
            _ => item_initials(&slot.name),
        };
        let col = if spellish { "#e6eefa" } else { "#d8cfae" };
        let col = if dim { alpha(c(col), 0.4) } else { c(col) };
        let gface = if glyph.chars().count() <= 2 && r.w >= 46.0 { Face::Body } else { Face::Small };
        s.label(v, face, &glyph, gface, ink_rgba(v, col));
    }
    let small = Face::Small;
    if d.shape != Shape::Crossbar && !slot.key.is_empty() {
        let kc = if struck.is_some_and(|(_, g)| g) { "#fff3d0" } else { "#a89f88" };
        let (kx, ky, align) = match (d.shape, i) {
            (Shape::Diamond, 0) => (r.x + r.w / 2.0, r.y + 6.0, Align::Centre),
            (Shape::Diamond, 1) => (r.x + r.w / 2.0, r.bottom() - 6.0 - v.measure.line_h(small), Align::Centre),
            (Shape::Diamond, 2) => (r.x + 7.0, r.y + (r.h - v.measure.line_h(small)) / 2.0, Align::Left),
            (Shape::Diamond, _) => (r.right() - 7.0, r.y + (r.h - v.measure.line_h(small)) / 2.0, Align::Right),
            (Shape::Gems, _) => (r.x + r.w / 2.0, r.y + r.h * 0.05, Align::Centre),
            _ => (r.x + 3.0, r.y + 1.0, Align::Left),
        };
        s.text(kx, ky, slot.key.clone(), small, ink(v, kc), align);
    }
    if d.shape == Shape::Crossbar && !slot.key.is_empty() {
        let b = Rect::new(r.x - 7.0, r.y - 7.0, 20.0, 20.0);
        s.fill(b, c("rgba(10,12,17,0.9)"));
        frame(s, b, 1.0, c("rgba(176,138,74,0.7)"));
        s.label(v, b, &fit(v, small, &slot.key, 18.0), small, ink(v, "#e9d9b0"));
    }
    let count = match slot.kind {
        Kind::Kit => marks.cost,
        Kind::Item => slot.count,
        _ => None,
    };
    if let Some(n) = count {
        let col = if slot.gone || marks.short { "#d98074" } else { "#e9e4d9" };
        let (cx, cy, align) = match d.shape {
            Shape::Gems => (r.x + r.w / 2.0, r.bottom() - r.h * 0.04 - v.measure.line_h(small), Align::Centre),
            Shape::Diamond => (r.right() - r.w * 0.22, r.bottom() - r.h * 0.36 - v.measure.line_h(small), Align::Right),
            _ => (r.right() - 3.0, r.bottom() - 1.0 - v.measure.line_h(small), Align::Right),
        };
        s.text(cx, cy, n.to_string(), small, ink(v, col), align);
    }
    if slot.kind == Kind::Spell {
        if let Some(mark) = slot.range.and_then(|r| RANGE_MARK.get(r)) {
            let _ = mark;
            // the range pip: its glyph is not in the FNT faces, so a dot in the element's accent stands for it
            let p = match d.shape {
                Shape::Gems => Rect::new(r.right() - r.w * 0.16 - 4.0, r.y + r.h * 0.24, 4.0, 4.0),
                Shape::Diamond => Rect::new(r.right() - r.w * 0.26 - 4.0, r.y + r.h * 0.24, 4.0, 4.0),
                _ => Rect::new(r.right() - 7.0, r.y + 3.0, 4.0, 4.0),
            };
            s.fill(p, accent);
        }
    }
    if let (Some(cond), Kind::Item) = (slot.condition, slot.kind) {
        let pct = cond.clamp(0.0, 100.0);
        let wr = match d.shape {
            Shape::Gems => Rect::new(r.x + r.w * 0.3, r.bottom() - r.h * 0.25, r.w * 0.4, 3.0),
            Shape::Diamond => Rect::new(r.x + r.w * 0.32, r.bottom() - r.h * 0.3, r.w * 0.36, 3.0),
            _ => Rect::new(r.x + 5.0, r.bottom() - 7.0, r.w - 10.0, 3.0),
        };
        s.fill(wr, c("rgba(0,0,0,0.65)"));
        s.fill(
            Rect::new(wr.x, wr.y, (wr.w * pct / 100.0).round(), wr.h),
            c(if pct < 40.0 { "#d98074" } else { "#74d9a0" }),
        );
    }
    if marks.cd > 0.0 {
        let h = (r.h * (marks.cd.clamp(0.0, 1.0) * 20.0).round() / 20.0).round();
        s.fill(Rect::new(r.x, r.bottom() - h, r.w, h), c("rgba(0,0,0,0.62)"));
    }
    if marks.lock {
        let l = Rect::new((r.x + r.w / 2.0 - 6.0).round(), (r.y + r.h / 2.0 - 1.0).round(), 12.0, 9.0);
        s.fill(l.shift(1.0, 1.0), c("#000"));
        s.fill(l, c("#c9b27a"));
        frame(s, Rect::new(l.x + 2.0, l.y - 7.0, 8.0, 7.0), 2.0, c("#c9b27a"));
    }
}

/// A dashed border, 4px on and 3px off.
fn dashed(s: &mut Sheet<HotbarRequest>, r: Rect, col: Rgba) {
    let mut i = 0.0;
    while i < r.w.max(r.h) {
        if i < r.w {
            let n = 4.0f64.min(r.w - i);
            s.fill(Rect::new(r.x + i, r.y, n, 2.0), col);
            s.fill(Rect::new(r.x + i, r.bottom() - 2.0, n, 2.0), col);
        }
        if i < r.h {
            let n = 4.0f64.min(r.h - i);
            s.fill(Rect::new(r.x, r.y + i, 2.0, n), col);
            s.fill(Rect::new(r.right() - 2.0, r.y + i, 2.0, n), col);
        }
        i += 7.0;
    }
}

/// A rhombus filled, as horizontal runs two pixels tall.
fn diamond_fill(s: &mut Sheet<HotbarRequest>, r: Rect, col: Rgba) {
    let mut y = 0.0;
    while y < r.h {
        let dy = (y + 1.0 - r.h / 2.0).abs();
        let w = (r.w * (1.0 - dy / (r.h / 2.0))).max(0.0).round();
        s.fill(Rect::new((r.x + (r.w - w) / 2.0).round(), r.y + y, w, 2.0f64.min(r.h - y)), col);
        y += 2.0;
    }
}

/// The gem's 3px rim (`GEM_RING`): the rhombus's outer edge, as two runs a row.
fn diamond_ring(s: &mut Sheet<HotbarRequest>, r: Rect, col: Rgba) {
    let mut y = 0.0;
    while y < r.h {
        let dy = (y + 1.0 - r.h / 2.0).abs();
        let w = (r.w * (1.0 - dy / (r.h / 2.0))).max(0.0).round();
        let x = (r.x + (r.w - w) / 2.0).round();
        let rim = 4.0f64.min(w / 2.0);
        if w <= 8.0 {
            s.fill(Rect::new(x, r.y + y, w, 2.0), col);
        } else {
            s.fill(Rect::new(x, r.y + y, rim, 2.0), col);
            s.fill(Rect::new(x + w - rim, r.y + y, rim, 2.0), col);
        }
        y += 2.0;
    }
}

/// The crossbar's two heads: "Hold" over each set, the held one lit.
fn crossbar_heads(v: &View, s: &mut Sheet<HotbarRequest>, d: &HotbarData, bounds: Rect) {
    let half = bounds.w / 2.0;
    for set in 0..2 {
        let x = bounds.x + half * set as f64 + half / 2.0;
        let lit = d.held_set == Some(set);
        let col = if lit { "#f4d98e" } else { "#cbbf9e" };
        let col = if d.held_set.is_some() && !lit && d.mode != Mode::Dropping { alpha(c(col), 0.42) } else { c(col) };
        s.text(x, bounds.y - 6.0 - v.measure.line_h(Face::Small), "HOLD", Face::Small, ink_rgba(v, col), Align::Centre);
    }
    let sep = Rect::new((bounds.x + half - 1.0).round(), bounds.y + 4.0, 2.0, bounds.h - 8.0);
    s.fill(sep, c("rgba(176,138,74,0.7)"));
}

/// The press caption over the bar (beside the diamond), faded by `fade`.
fn caption(v: &View, s: &mut Sheet<HotbarRequest>, d: &HotbarData, bounds: Rect, text: &str, bad: bool, fade: f64) {
    let a = fade.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let w = width(v, Face::Small, text) + 20.0;
    let h = v.measure.line_h(Face::Small) + 6.0;
    let r = if d.shape == Shape::Diamond {
        Rect::new(bounds.right() + 10.0, bounds.y + (bounds.h - h) / 2.0, w, h)
    } else {
        Rect::new(
            (bounds.x + (bounds.w - w) / 2.0).round(),
            bounds.y - 6.0 - h - if d.shape == Shape::Crossbar { 20.0 } else { 0.0 },
            w,
            h,
        )
    };
    s.fill(r, alpha(c("rgba(14,16,19,0.88)"), 0.88 * a));
    frame(s, r, 1.0, alpha(c(if bad { "#8c3a32" } else { "rgba(192,138,62,0.45)" }), if bad { a } else { 0.45 * a }));
    s.label(v, r, text, Face::Small, ink_rgba(v, alpha(c(if bad { "#f0b8ae" } else { "#e9d9b0" }), a)));
}

/// The caption's opacity `ms` into its fade (`CAPTION_FADE`: in by 8%, held to 75%, out by 100%).
pub fn caption_alpha(ms: f64) -> f64 {
    let t = (ms / CAPTION_MS).clamp(0.0, 1.0);
    if t < 0.08 {
        t / 0.08
    } else if t <= 0.75 {
        1.0
    } else {
        (1.0 - t) / 0.25
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::{assert_inside, view};

    pub fn sample(shape: Shape, mode: Mode) -> HotbarData {
        let mut slots: Vec<Slot> =
            (0..HOTBAR_CAPACITY).map(|i| Slot { key: ((i + 1) % 10).to_string(), ..Slot::default() }).collect();
        slots[0] = Slot { kind: Kind::Item, name: "Potion of Healing".into(), count: Some(4), ..slots[0].clone() };
        slots[1] = Slot {
            kind: Kind::Spell,
            name: "Fireball".into(),
            element: Some(0),
            range: Some(2),
            active: true,
            ..slots[1].clone()
        };
        slots[2] = Slot { kind: Kind::Item, name: "Steel Longsword".into(), condition: Some(30.0), ..slots[2].clone() };
        HotbarData {
            shape,
            mode,
            slots,
            foot: 520.0,
            caption: Some(("Fireball".into(), false, 1.0)),
            ..HotbarData::default()
        }
    }

    #[test]
    fn sigils_and_hints() {
        assert_eq!(spell_sigil("Balyna's Balm"), "BB");
        assert_eq!(spell_sigil("Fireball"), "Fi");
        assert_eq!(spell_initials("Fenrik's Door Jam"), "FD");
        assert_eq!(hint_text(&sample(Shape::Crossbar, Mode::Dropping)), HINT_XB);
        assert_eq!(hint_text(&sample(Shape::Row, Mode::Editing)), HINT_EDIT);
        assert_eq!(slot_title(1, &sample(Shape::Row, Mode::Play).slots[1]), "Fireball (Target at range)");
        assert_eq!(caption_alpha(550.0), 1.0);
    }

    #[test]
    fn every_shape_stays_inside_and_hits_land() {
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
                for shape in [Shape::Row, Shape::Gems, Shape::Diamond, Shape::Crossbar] {
                    for mode in [Mode::Play, Mode::Editing, Mode::Dropping] {
                        let v = view(w, h, skin);
                        let mut d = sample(shape, mode);
                        d.foot = h - 80.0;
                        d.diamond = Some(Rect::new(54.0, h - 260.0, 172.0, 172.0));
                        let s = sheet(&v, &d);
                        assert_inside(&v, &s);
                        let hits = s.hits();
                        assert_eq!(hits.is_empty(), mode == Mode::Play, "{shape:?} {mode:?}");
                        for (r, req) in hits {
                            assert_eq!(s.hit_at(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(req));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn arrange_takes_then_places_and_keys_respect_the_shape() {
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let mut d = sample(Shape::Row, Mode::Dropping);
        d.arranging = true;
        let s = sheet(&v, &d);
        assert!(matches!(s.hits()[3].1, HotbarRequest::Take(3)));
        d.in_hand = Some(3);
        assert!(matches!(sheet(&v, &d).hits()[5].1, HotbarRequest::Place(5)));
        let play = sample(Shape::Diamond, Mode::Play);
        assert_eq!(key(&play, Some(3), false), Some(HotbarRequest::Press(3)));
        assert_eq!(key(&play, Some(4), false), None);
        assert_eq!(key(&play, Some(0), true), None);
    }

    #[test]
    fn the_row_clears_the_corner_block_and_its_hint() {
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let dr = Rect::new(54.0, 330.0, 172.0, 172.0);
        for shape in [Shape::Row, Shape::Gems] {
            let d = HotbarData { foot: 500.0, diamond: Some(dr), ..sample(shape, Mode::Editing) };
            let cells = layout(&v, &d);
            assert!(
                cells.iter().all(|(_, r)| r.x >= dr.right() + 8.0 && r.right() <= v.w - dr.right() - 8.0),
                "{shape:?}"
            );
            // the hint's two lines stand between the row and the foot
            let lh = v.measure.line_h(Face::Small);
            assert!(cells.iter().all(|(_, r)| r.bottom() + 7.0 + 2.0 * lh <= d.foot + 0.5), "{shape:?}");
        }
    }
}
