//! Parts the goods screens share: the `.px-win` window and its `.sb-top` head, the `.px-divider`, the `.act` press,
//! the item's tile (its tier's frame, its picture or initials, its wear bar and count), a list row, the Yes/No card
//! (`.sb-ask`), and the small text helpers several JS files spell alike (`plural`, the tile's initials).
//!
//! Departure: a word too wide for its box is cut with "..." (the CSS lets it overflow or ellipsis it per rule);
//! the FNT faces are wider than the web fonts, so every screen cuts the same way.

use dfo_ui::TexId;

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::{c, Rgba};

/// A key the goods windows answer, already read through the player's bindings (`overlayAction`, `eventActions`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// `overlayAction(e) === 'back'` (Escape, the pad's B).
    Back,
    Enter,
    Up,
    Down,
    /// `KeyY` / `KeyN` on a Yes/No card.
    Yes,
    No,
    /// A bound action's key: the pack's, the sheet's, the book's.
    Inventory,
    CharacterSheet,
    CastSpell,
}

/// `.act`'s height (`min-height: 46px`).
pub const ACT_H: f64 = 44.0;
/// `.px-win`'s border and its head band (`.sb-top`).
pub const HEAD_H: f64 = 52.0;

/// `"3 items"` / `"1 item"` (src/ui/enhanced/enhancedInventory.js `plural`).
pub fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// The tile's fallback when an item has no picture: the first letters of its first two words, upper case
/// (src/ui/enhanced/enhancedInventory.js `itemTile`).
pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

/// A loot tier as the state names it. The client never decides one; it only colours what it is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rarity {
    Magic,
    Rare,
    Legendary,
    Aetheric,
    Artifact,
    Gilded,
}

impl Rarity {
    /// The JS attribute value (`data-rarity`).
    pub fn parse(s: &str) -> Option<Rarity> {
        Some(match s {
            "magic" => Rarity::Magic,
            "rare" => Rarity::Rare,
            "legendary" => Rarity::Legendary,
            "aetheric" => Rarity::Aetheric,
            "artifact" => Rarity::Artifact,
            "gilded" => Rarity::Gilded,
            _ => return None,
        })
    }
    /// The name's colour (src/ui/enhanced/enhancedStyle.js `.itemrow[data-rarity=...]`).
    pub fn css(self) -> &'static str {
        match self {
            Rarity::Magic => "#6f9ee8",
            Rarity::Rare => "#e4c34f",
            Rarity::Legendary => "#e07a2e",
            Rarity::Aetheric => "#bfe8ff",
            Rarity::Artifact => "#b57bee",
            Rarity::Gilded => "#ff3b4a",
        }
    }
    pub fn color(self) -> Rgba {
        c(self.css())
    }
}

/// The hotbar's worn line: under it the wear bar turns red (`WEAR_WORN_PCT`).
pub const WEAR_WORN_PCT: f64 = 40.0;

/// One item as a list or tile shows it: `itemLine`'s display half, computed by the app.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemLine {
    /// The app's handle for the item; requests carry it back.
    pub id: u64,
    pub name: String,
    pub rarity: Option<Rarity>,
    pub icon: Option<TexId>,
    /// The picture's opaque part, which is drawn and which the fit law sizes; none fills the room with the whole.
    pub icon_cut: Option<dfo_ui::itemicon::Cut>,
    /// More than one in the stack.
    pub stack: Option<u32>,
    /// `wearPct`: the share of condition left, 0..100, or none for a piece that shows no bar.
    pub wear: Option<f64>,
    pub material: Option<String>,
    /// The condition word ("Worn").
    pub word: Option<String>,
    pub lit: bool,
    /// The quest's name when a quest owns it ("" for a quest no journal names).
    pub quest: Option<String>,
    pub weight: f64,
    pub locked: bool,
    pub junk: bool,
}

impl ItemLine {
    /// The row's sub-line: material, condition, "lit", "quest item", joined with " · ".
    pub fn sub(&self) -> String {
        let mut bits: Vec<&str> = Vec::new();
        bits.extend(self.material.as_deref());
        bits.extend(self.word.as_deref());
        if self.lit {
            bits.push("lit");
        }
        if self.quest.is_some() {
            bits.push(QUEST_WORD);
        }
        bits.join(" · ")
    }
    /// The name with its stack (`"Arrow ×24"`).
    pub fn name_stack(&self) -> String {
        match self.stack {
            Some(n) if n > 1 => format!("{} ×{n}", self.name),
            _ => self.name.clone(),
        }
    }
}

/// `questWord()`.
pub const QUEST_WORD: &str = "quest item";

/// A built goods screen made drawable: a word that is only a diamond (`\u{25c6}` filled, `\u{25c7}` open) becomes a
/// drawn diamond the size of its face; the faces fold any other mark they lack when they draw.
pub fn finish<R: Clone>(v: &View, s: Sheet<R>) -> Sheet<R> {
    use crate::sheet::Item;
    let mut out = Sheet::new();
    for item in s.items {
        match item {
            Item::Text { x, y, text, face, ink, align } if text == "\u{25c6}" || text == "\u{25c7}" => {
                let size = (v.measure.line_h(face) * 0.55).round().max(4.0);
                let cx = match align {
                    Align::Left => x + size / 2.0,
                    Align::Centre => x,
                    Align::Right => x - size / 2.0,
                };
                diamond(&mut out, cx, y + v.measure.line_h(face) / 2.0 - 1.0, size, ink.color, text == "\u{25c6}");
            }
            Item::Text { x, y, text, face, ink, align } => out.items.push(Item::Text { x, y, text, face, ink, align }),
            other => out.items.push(other),
        }
    }
    out
}

/// A diamond `size` tall centred on `(cx, cy)`, in whole-pixel rows: filled, or its 2px outline.
pub fn diamond<R: Clone>(s: &mut Sheet<R>, cx: f64, cy: f64, size: f64, color: Rgba, filled: bool) {
    let half = (size / 2.0).floor();
    for i in 0..(2.0 * half) as i32 {
        let dy = i as f64 - half;
        let w = (half - (dy + 0.5).abs()).max(0.0) * 2.0 + 1.0;
        let y = (cy + dy).floor();
        if filled || w <= 3.0 {
            s.fill(Rect::new((cx - w / 2.0).floor(), y, w.ceil(), 1.0), color);
        } else {
            s.fill(Rect::new((cx - w / 2.0).floor(), y, 2.0, 1.0), color);
            s.fill(Rect::new((cx + w / 2.0).ceil() - 2.0, y, 2.0, 1.0), color);
        }
    }
}

/// `text` cut with "..." to fit `max_w` in `face`.
pub fn fit(v: &View, face: Face, text: &str, max_w: f64) -> String {
    if v.measure.width(face, text) <= max_w {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let s: String = chars.iter().collect::<String>().trim_end().to_string() + "...";
        if v.measure.width(face, &s) <= max_w {
            return s;
        }
    }
    String::new()
}

/// A `.px-win` of at most `w` x `h`, centred on the screen and kept 8px inside it; answers the window.
pub fn window<R: Clone>(s: &mut Sheet<R>, v: &View, w: f64, h: f64) -> Rect {
    let w = w.min(v.w - 16.0).max(0.0);
    let h = h.min(v.h - 16.0).max(0.0);
    let r = v.screen().centre(w, h);
    s.boxed(r, Role::Window, Look::REST);
    r
}

/// The `.sb-top` head: the title centred, an optional Close at the right. Answers the body under it.
pub fn head<R: Clone>(s: &mut Sheet<R>, v: &View, win: Rect, title: &str, close: Option<R>) -> Rect {
    let (top, body) = win.cut_top(HEAD_H);
    s.boxed(top, Role::Header, Look::REST);
    let k = v.kit();
    let room = top.w - if close.is_some() { 2.0 * 110.0 } else { 24.0 };
    s.label(v, top, &fit(v, Face::Body, &title.to_uppercase(), room), Face::Body, k.brass());
    if let Some(req) = close {
        let b = Rect::new(top.right() - 104.0, top.y + (top.h - 36.0) / 2.0, 92.0, 36.0);
        s.button(v, b, "Close", Role::Button, Look::REST, req);
    }
    body
}

/// `.px-divider`: a word between two rules. Answers the height used.
pub fn divider<R: Clone>(s: &mut Sheet<R>, v: &View, x: f64, y: f64, w: f64, word: &str) -> f64 {
    let k = v.kit();
    let word = word.to_uppercase();
    let ww = v.measure.width(Face::Small, &word);
    let lh = v.measure.line_h(Face::Small);
    let mid = y + 16.0 + lh / 2.0;
    let side = ((w - ww) / 2.0 - 14.0).clamp(0.0, 140.0);
    let cx = x + w / 2.0;
    let rule = c("rgba(125,116,96,0.55)");
    s.fill(Rect::new(cx - ww / 2.0 - 12.0 - side, mid - 1.0, side, 2.0), rule);
    s.fill(Rect::new(cx + ww / 2.0 + 12.0, mid - 1.0, side, 2.0), rule);
    s.text(cx, y + 16.0, word, Face::Small, k.dim(), Align::Centre);
    16.0 + lh + 12.0
}

/// A row of `.act` presses laid left to right from `x`, each its word's width plus `.act`'s 20px a side.
/// Answers the x after the last. A press is `(word, role, look, request)`.
pub fn acts<R: Clone>(s: &mut Sheet<R>, v: &View, x: f64, y: f64, presses: Vec<(String, Role, Look, R)>) -> f64 {
    let mut x = x;
    for (word, role, look, req) in presses {
        let w = act_w(v, &word);
        s.button(v, Rect::new(x, y, w, ACT_H), &word, role, look, req);
        x += w + 8.0;
    }
    x
}

/// An `.act`'s width for `word`.
pub fn act_w(v: &View, word: &str) -> f64 {
    (v.measure.width(Face::Body, word) + 32.0).max(72.0).ceil()
}

/// `.px-journal`: the rail (`.px-qrail`, 240px, a rule at its right) and the detail beside it (`.px-qdetail`, 22px
/// in). A narrow body stacks them (the rail at most a third of it), as the 640px rule does.
pub fn journal<R: Clone>(s: &mut Sheet<R>, body: Rect) -> (Rect, Rect) {
    let rule = c("rgba(125,116,96,0.45)");
    if body.w < 560.0 {
        let (rail, detail) = body.cut_top((body.h * 0.32).floor());
        s.fill(Rect::new(rail.x, rail.bottom() - 2.0, rail.w, 2.0), rule);
        return (rail, detail.inset(0.0).shift(0.0, 6.0));
    }
    let (rail, detail) = body.cut_left(240.0);
    s.fill(Rect::new(rail.right() - 2.0, rail.y, 2.0, rail.h), rule);
    (Rect::new(rail.x, rail.y, rail.w - 14.0, rail.h), Rect::new(detail.x + 22.0, detail.y, detail.w - 28.0, detail.h))
}

/// A rail row (`.px-qrow`): 44px, upper case, gold with its diamond when chosen or hovered; `right` a figure at its
/// end (a spell's cost).
pub fn rail_row<R: Clone>(s: &mut Sheet<R>, v: &View, r: Rect, text: &str, on: bool, right: Option<&str>, req: R) {
    let look = Look { on, ..v.look_at(r) };
    let k = v.kit();
    let lit = on || look.hover;
    let ink = if lit { k.gold() } else { k.ink(Role::Button, Look::REST) };
    let y = r.y + (r.h - v.measure.line_h(Face::Body)) / 2.0 + 2.0;
    if lit {
        s.text(
            r.x + 8.0,
            r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0,
            "\u{25c6}",
            Face::Small,
            k.gold(),
            Align::Left,
        );
    }
    let mut room = r.w - 30.0;
    if let Some(fig) = right {
        s.text(r.right() - 6.0, y, fig, Face::Body, k.dim(), Align::Right);
        room -= v.measure.width(Face::Body, fig) + 10.0;
    }
    s.text(r.x + 26.0, y, fit(v, Face::Body, &text.to_uppercase(), room), Face::Body, ink, Align::Left);
    s.hit(r, req);
}

/// `.px-qname`: a heading between two wings. Answers the height used.
pub fn qname<R: Clone>(s: &mut Sheet<R>, v: &View, x: f64, y: f64, w: f64, text: &str) -> f64 {
    let k = v.kit();
    let word = fit(v, Face::Title, &text.to_uppercase(), w - 40.0);
    let ww = v.measure.width(Face::Title, &word);
    let lh = v.measure.line_h(Face::Title);
    let wing = ((w - ww) / 2.0 - 14.0).clamp(0.0, 120.0);
    let mid = y + 6.0 + lh / 2.0;
    let rule = c("rgba(125,116,96,0.7)");
    s.fill(Rect::new(x + w / 2.0 - ww / 2.0 - 14.0 - wing, mid - 1.0, wing, 2.0), rule);
    s.fill(Rect::new(x + w / 2.0 + ww / 2.0 + 14.0, mid - 1.0, wing, 2.0), rule);
    s.text(x + w / 2.0, y + 6.0, word, Face::Title, k.body(), Align::Centre);
    6.0 + lh + 14.0
}

/// `.px-mrow`: a label and `now / max` over a meter (`.px-meter`, 10px). Answers the height used.
#[allow(clippy::too_many_arguments)]
pub fn meter_row<R: Clone>(
    s: &mut Sheet<R>,
    v: &View,
    x: f64,
    y: f64,
    w: f64,
    label: &str,
    value: &str,
    frac: f64,
    fill: Rgba,
) -> f64 {
    let k = v.kit();
    let lh = v.measure.line_h(Face::Small).max(v.measure.line_h(Face::Body) - 4.0);
    s.text(x, y + (lh - v.measure.line_h(Face::Small)), label.to_uppercase(), Face::Small, k.dim(), Align::Left);
    s.text(x + w, y, value.to_string(), Face::Body, k.body(), Align::Right);
    let m = Rect::new(x, y + lh + 5.0, w, 10.0);
    s.boxed(m, Role::Well, Look::REST);
    s.meter(m.inset(2.0), frac, fill);
    lh + 5.0 + 10.0 + 14.0
}

/// `.px-stat`: a key at the left and its value at the right over an engraved rule. Answers the height used.
pub fn stat_row<R: Clone>(s: &mut Sheet<R>, v: &View, x: f64, y: f64, w: f64, key: &str, value: &str) -> f64 {
    let k = v.kit();
    let lh = v.measure.line_h(Face::Body);
    let vw = v.measure.width(Face::Body, value).min(w * 0.6);
    s.text(
        x + 2.0,
        y + 6.0 + (lh - v.measure.line_h(Face::Small)) / 2.0,
        fit(v, Face::Small, &key.to_uppercase(), w - vw - 12.0),
        Face::Small,
        k.dim(),
        Align::Left,
    );
    s.text(x + w - 2.0, y + 6.0, fit(v, Face::Body, value, w * 0.6), Face::Body, k.body(), Align::Right);
    s.fill(Rect::new(x, y + 6.0 + lh + 4.0, w, 2.0), c("rgba(125,116,96,0.3)"));
    6.0 + lh + 6.0 + 6.0
}

/// An item's picture in `room`, sized by the fit law for box `bx` (`fitIcon`) and centred; one of no known size fills
/// the room.
pub fn picture<R: Clone>(s: &mut Sheet<R>, room: Rect, tex: TexId, cut: Option<dfo_ui::itemicon::Cut>, bx: f64) {
    let Some(cut) = cut else { return s.image(room, tex) };
    let [x, y, w, h] = dfo_ui::itemicon::fit_rect([room.x, room.y, room.w, room.h], (cut.part[2], cut.part[3]), bx);
    s.image_part(Rect::new(x, y, w, h), tex, cut.uv());
}

/// The fit law's box for a tile `r` (`SLOT_BOX`): the room inside its frame less two pixels a side; a grid slot
/// (56px and up) frames its room 6px a side, as the pack's 64px slot round a 48px box.
pub fn slot_box(r: Rect) -> f64 {
    let side = r.w.min(r.h);
    if side >= 56.0 {
        side - 16.0
    } else {
        side - 12.0
    }
}

/// `.wear` (the Plus sheet's WEAR-UI): a 3px track in a hard black ring, the share left in green with a lit top pixel
/// (red-brown once worn under WEAR_WORN_PCT); a broken piece's track goes to blood.
pub fn wear_track<R: Clone>(s: &mut Sheet<R>, bar: Rect, p: f64) {
    s.fill(bar.grow(1.0), c("#050608"));
    s.fill(bar, c(if p <= 0.0 { "rgba(122,29,22,0.9)" } else { "rgba(5,6,8,0.82)" }));
    let w = (bar.w * (p / 100.0).clamp(0.0, 1.0)).round();
    if w > 0.0 {
        let (lit, fill) = if p < WEAR_WORN_PCT { ("#f5bdb4", "#d98074") } else { ("#c8f5da", "#74d9a0") };
        s.fill(Rect::new(bar.x, bar.y, w, 1.0), c(lit));
        s.fill(Rect::new(bar.x, bar.y + 1.0, w, bar.h - 1.0), c(fill));
    }
}

/// An item's tile in `r`: its tier's frame (the Plus sheet's `ITEM_FRAME_CSS`), the picture or the initials, the
/// wear bar along its foot and the stack count at its bottom right.
pub fn tile<R: Clone>(s: &mut Sheet<R>, v: &View, r: Rect, line: &ItemLine, look: Look) {
    s.boxed(r, Role::Tile, look);
    if let Some(t) = line.rarity {
        rim(s, r, t.color());
    }
    tile_face(s, v, r, line, look);
}

/// What a tile holds, on no ground of its own (the pack's list rows: `.pack-shell .itemrow .tile`, border 0): the
/// picture or the initials, the wear bar, the count and the marks.
pub fn tile_face<R: Clone>(s: &mut Sheet<R>, v: &View, r: Rect, line: &ItemLine, look: Look) {
    let k = v.kit();
    let room = r.inset(4.0);
    match line.icon {
        Some(tex) => picture(s, room, tex, line.icon_cut, slot_box(r)),
        None => s.label(v, room, &initials(&line.name), Face::Body, k.ink(Role::Tile, look)),
    }
    if let Some(p) = line.wear {
        wear_track(s, Rect::new(r.x + 4.0, r.bottom() - 5.0, r.w - 8.0, 3.0), p);
    }
    if let Some(n) = line.stack.filter(|n| *n > 1) {
        s.text(
            r.right() - 3.0,
            r.bottom() - v.measure.line_h(Face::Small) - 1.0,
            n.to_string(),
            Face::Small,
            k.brass(),
            Align::Right,
        );
    }
    if line.locked {
        s.text(r.x + 3.0, r.y + 2.0, "L", Face::Small, k.brass(), Align::Left);
    }
    if line.junk {
        s.fill(r.inset(2.0), c("rgba(0,0,0,0.35)"));
    }
}

/// A 2px ring inside `r`.
pub fn rim<R: Clone>(s: &mut Sheet<R>, r: Rect, color: Rgba) {
    s.fill(Rect::new(r.x, r.y, r.w, 2.0), color);
    s.fill(Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), color);
    s.fill(Rect::new(r.x, r.y + 2.0, 2.0, r.h - 4.0), color);
    s.fill(Rect::new(r.right() - 2.0, r.y + 2.0, 2.0, r.h - 4.0), color);
}

/// A list row (`.itemrow`, the trade windows' shape): tile, name (in its tier's colour) over its sub-line, weight,
/// and an optional figure at the right (a price, a repair's time). `on` marks the picked row.
#[allow(clippy::too_many_arguments)]
pub fn item_row<R: Clone>(
    s: &mut Sheet<R>,
    v: &View,
    r: Rect,
    line: &ItemLine,
    on: bool,
    right: Option<&str>,
    weight: bool,
    req: R,
) {
    let look = Look { on, ..v.look_at(r) };
    s.boxed(r, Role::ListRow, look);
    let k = v.kit();
    let t = Rect::new(r.x + 4.0, r.y + (r.h - 36.0) / 2.0, 36.0, 36.0);
    tile(s, v, t, line, Look::REST);
    let mut rx = r.right() - 6.0;
    if let Some(fig) = right {
        s.text(rx, r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0, fig, Face::Small, k.gold(), Align::Right);
        rx -= v.measure.width(Face::Small, fig) + 10.0;
    }
    if weight {
        let wt = format!("{:.2} kg", line.weight);
        s.text(rx, r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0, wt.clone(), Face::Small, k.dim(), Align::Right);
        rx -= v.measure.width(Face::Small, &wt) + 10.0;
    }
    let nx = t.right() + 10.0;
    let room = (rx - nx).max(0.0);
    let ink = match line.rarity {
        Some(t) => k.tinted(t.color()),
        None => k.ink(Role::ListRow, look),
    };
    let sub = line.sub();
    let lh = v.measure.line_h(Face::Body);
    let sh = if sub.is_empty() { 0.0 } else { v.measure.line_h(Face::Small) };
    let y = r.y + (r.h - lh - sh) / 2.0;
    s.text(nx, y, fit(v, Face::Body, &line.name_stack(), room), Face::Body, ink, Align::Left);
    if !sub.is_empty() {
        s.text(nx, y + lh, fit(v, Face::Small, &sub, room), Face::Small, k.dim(), Align::Left);
    }
    s.hit(r, req);
}

/// The `.sb-ask` card over `over`: its lines, then Yes / No (or OK alone when `no` is none). A veil covers the
/// window under it, so the presses beneath are not drawn as live.
pub fn ask<R: Clone>(s: &mut Sheet<R>, v: &View, over: Rect, lines: &[String], yes: (&str, R), no: Option<R>) {
    s.fill(over, c("rgba(5,6,8,0.6)"));
    let w = 380.0_f64.min(over.w - 32.0);
    let lh = v.measure.line_h(Face::Body);
    let wrapped: Vec<String> = lines.iter().flat_map(|l| v.measure.wrap(Face::Body, l, w - 36.0)).collect();
    let h = 18.0 + wrapped.len() as f64 * lh + 14.0 + ACT_H + 18.0;
    let card = over.centre(w, h);
    // the box catches presses that miss its buttons, so nothing under it answers
    s.boxed(card, Role::Panel, Look::REST);
    let k = v.kit();
    for (i, l) in wrapped.iter().enumerate() {
        s.text(card.x + w / 2.0, card.y + 18.0 + i as f64 * lh, l.clone(), Face::Body, k.body(), Align::Centre);
    }
    let y = card.bottom() - 18.0 - ACT_H;
    match no {
        Some(no) => {
            let bw = 100.0;
            s.button(v, Rect::new(card.x + w / 2.0 - bw - 6.0, y, bw, ACT_H), yes.0, Role::Primary, Look::REST, yes.1);
            s.button(v, Rect::new(card.x + w / 2.0 + 6.0, y, bw, ACT_H), "No", Role::Button, Look::REST, no);
        }
        None => {
            s.button(v, Rect::new(card.x + w / 2.0 - 50.0, y, 100.0, ACT_H), yes.0, Role::Primary, Look::REST, yes.1)
        }
    }
}

/// Every hit's box lies inside `bounds` (tests: the layout keeps to the view).
#[cfg(test)]
pub fn hits_inside<R: Clone>(s: &Sheet<R>, bounds: Rect) -> bool {
    s.hits().iter().all(|(r, _)| {
        r.x >= bounds.x - 0.5
            && r.y >= bounds.y - 0.5
            && r.right() <= bounds.right() + 0.5
            && r.bottom() <= bounds.bottom() + 0.5
    })
}

/// Every box and word stays inside `bounds` (tests).
#[cfg(test)]
pub fn boxes_inside<R: Clone>(s: &Sheet<R>, bounds: Rect) -> bool {
    use crate::sheet::Item;
    let mut clip: Option<Rect> = None;
    s.items.iter().all(|i| match i {
        Item::Clip { r } => {
            clip = *r;
            true
        }
        Item::Box { r, .. } | Item::Hit { r, .. } => {
            // under a clip only the part left standing must fit
            let r = match clip {
                Some(c) => {
                    let (x0, y0) = (r.x.max(c.x), r.y.max(c.y));
                    let (x1, y1) = (r.right().min(c.right()), r.bottom().min(c.bottom()));
                    if x1 <= x0 || y1 <= y0 {
                        return true;
                    }
                    Rect::new(x0, y0, x1 - x0, y1 - y0)
                }
                None => *r,
            };
            let ok = r.x >= bounds.x - 0.5
                && r.y >= bounds.y - 0.5
                && r.right() <= bounds.right() + 0.5
                && r.bottom() <= bounds.bottom() + 0.5;
            if !ok {
                eprintln!("outside {bounds:?}: {r:?}");
            }
            ok
        }
        _ => true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plural_and_initials_match_the_js() {
        assert_eq!(plural(1, "item"), "1 item");
        assert_eq!(plural(0, "item"), "0 items");
        assert_eq!(initials("Iron Long Sword"), "IL");
        assert_eq!(initials("torch"), "T");
        assert_eq!(initials(""), "");
    }

    #[test]
    fn sub_line_joins_what_is_known() {
        let l = ItemLine {
            name: "Torch".into(),
            word: Some("Used".into()),
            lit: true,
            quest: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(l.sub(), "Used · lit · quest item");
        assert_eq!(ItemLine { name: "Arrow".into(), stack: Some(24), ..Default::default() }.name_stack(), "Arrow ×24");
    }
}
