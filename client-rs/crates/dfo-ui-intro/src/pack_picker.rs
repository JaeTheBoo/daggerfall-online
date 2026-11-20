//! The pack, pictured, where a piece is chosen to sell (`src/ui/packPicker.js`): the Market's List form, its auctions and a
//! trader's "Put up a piece" all choose a piece here.
//!
//! The picker is a sift over the caller's entries (search, page, tier, metal), tiles of what may go, a fold of what may
//! not go and why, and a card for the piece chosen. Which page, tier and metal a piece is on is the store filter's law
//! (`src/ui/storeFilter.js`); that law stays in dfo-scenerules and comes in through `SiftRules`. A press answers a
//! `PackPress`; the picker never chooses a piece by itself, since a sale takes the piece out of the pack.
//!
//! Drawn in the Notice Board's Plus dress with the dfo-ui-enhanced kit. Departures: the words are Daggerfall's FNT
//! faces, not Pixelify; a name is cut to one line, not clamped at two; the search field is a press that asks the app
//! to focus its text entry, as the kit has no DOM input.

use dfo_ui::TexId;
use dfo_ui_enhanced::kit::{Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::{c, Rgba};

/// A tier the loot ladder gives (`src/systems/loot/lootRarity.js` RARITIES and the sheet's RARITY_VARS): id, label, colour, light edge,
/// dark edge.
pub const RARITIES: [(&str, &str, &str, &str, &str); 7] = [
    ("common", "Common", "#e9e4d9", "#e9e4d9", "#e9e4d9"),
    ("magic", "Magic", "#6f9ee8", "#b3cdf6", "#34568f"),
    ("rare", "Rare", "#e4c34f", "#f6e398", "#8f7420"),
    ("legendary", "Legendary", "#e07a2e", "#f7b684", "#8e4518"),
    ("aetheric", "Aetheric", "#bfe8ff", "#f0faff", "#4d7fa3"),
    ("artifact", "Artifact", "#b57bee", "#dcbcf8", "#683a9c"),
    ("gilded", "Gilded", "#ff3b4a", "#ff7480", "#8e1622"),
];

fn rarity_row(id: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str, &'static str)> {
    RARITIES.iter().find(|r| r.0 == id)
}

/// A piece's tier in words for its tile's line ("Rare"), from the tier the caller read (`rarityAttr`, which is None
/// for Common and while the ladder is off).
pub fn pack_tier_word(rarity: Option<&str>) -> Option<&'static str> {
    rarity.and_then(rarity_row).map(|r| r.1)
}

/// The search as the store filter reads it (`storeQuery`): trimmed, lower case, at most 40 characters.
pub fn store_query(q: &str) -> String {
    q.trim().to_lowercase().chars().take(40).collect()
}

/// The sift a picker opens on (`freshPackSift`).
#[derive(Debug, Clone, PartialEq)]
pub struct PackSift {
    pub query: String,
    pub cat: String,
    pub rarity: String,
    pub material: String,
    pub refused_open: bool,
    pub top: f64,
    pub off_top: f64,
}

impl Default for PackSift {
    fn default() -> Self {
        PackSift {
            query: String::new(),
            cat: "all".into(),
            rarity: "all".into(),
            material: "all".into(),
            refused_open: false,
            top: 0.0,
            off_top: 0.0,
        }
    }
}

impl PackSift {
    /// Whether the sift leaves every piece in.
    pub fn is_all(&self) -> bool {
        store_query(&self.query).is_empty() && self.cat == "all" && self.rarity == "all" && self.material == "all"
    }
    /// "Show everything": a fresh sift that keeps the fold as it was.
    pub fn show_all(&mut self) {
        *self = PackSift { refused_open: self.refused_open, ..PackSift::default() };
    }
}

/// One piece the caller offers: its focus key, its item, the name its tile wears, the line under it, and why it may
/// not go (None: it may).
#[derive(Debug, Clone, PartialEq)]
pub struct PackEntry<I> {
    pub key: Option<String>,
    pub item: I,
    pub name: String,
    pub sub: Option<String>,
    pub why: Option<String>,
}

/// The store filter's law (`storeFilterAccepts`, `storeRarityAccepts`, `storeMaterialAccepts`, `rarityAttr`): rule
/// functions flagged back for dfo-scenerules.
pub trait SiftRules<I> {
    fn page_accepts(&self, item: &I, cat: &str) -> bool;
    fn rarity_accepts(&self, item: &I, rarity: &str) -> bool;
    fn material_accepts(&self, item: &I, material: &str) -> bool;
    /// The piece's tier id, or None for Common and while the ladder is off.
    fn rarity(&self, item: &I) -> Option<String>;
}

/// The indices of the entries a sift shows, in their own order (`siftEntries`).
pub fn sift_entries<I>(entries: &[PackEntry<I>], pick: &[usize], s: &PackSift, rules: &dyn SiftRules<I>) -> Vec<usize> {
    if s.is_all() {
        return pick.to_vec();
    }
    let q = store_query(&s.query);
    pick.iter()
        .copied()
        .filter(|&i| {
            let e = &entries[i];
            rules.page_accepts(&e.item, &s.cat)
                && rules.rarity_accepts(&e.item, &s.rarity)
                && rules.material_accepts(&e.item, &s.material)
                && (q.is_empty() || e.name.to_lowercase().contains(&q))
        })
        .collect()
}

/// Each entry's focus key: the caller's, or its name and which of that name it is (`focusKeys`).
pub fn focus_keys<I>(entries: &[PackEntry<I>]) -> Vec<String> {
    let mut seen: Vec<(&str, usize)> = Vec::new();
    entries
        .iter()
        .map(|e| {
            let n = match seen.iter_mut().find(|(k, _)| *k == e.name) {
                Some((_, n)) => {
                    *n += 1;
                    *n
                }
                None => {
                    seen.push((&e.name, 1));
                    1
                }
            };
            e.key.clone().unwrap_or_else(|| format!("{}#{n}", e.name))
        })
        .collect()
}

/// A key that walks the tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Walk {
    Right,
    Left,
    Down,
    Up,
    Home,
    End,
}

/// Where a walk from tile `i` of `len` lands with `across` tiles a row, or None when it stays (`walk`).
pub fn walk(i: usize, len: usize, key: Walk, across: usize) -> Option<usize> {
    if len == 0 || i >= len {
        return None;
    }
    let a = across.max(1) as i64;
    let to = match key {
        Walk::Home => 0,
        Walk::End => len as i64 - 1,
        Walk::Right => i as i64 + 1,
        Walk::Left => i as i64 - 1,
        Walk::Down => i as i64 + a,
        Walk::Up => i as i64 - a,
    }
    .clamp(0, len as i64 - 1) as usize;
    (to != i).then_some(to)
}

/// The count by the bar: "N pieces" while nothing is sifted, else "x of N".
pub fn count_text(shown: usize, ok: usize, all: bool) -> String {
    if all {
        format!("{ok} {}", if ok == 1 { "piece" } else { "pieces" })
    } else {
        format!("{shown} of {ok}")
    }
}

/// The fold's name and count (`{what} ({n})`).
pub fn refused_text(what: &str, n: usize) -> String {
    format!("{what} ({n})")
}

/// One choice of a sift menu, with its count over the pieces that may go (`storeFilterOptions` and its kin).
#[derive(Debug, Clone, PartialEq)]
pub struct SiftOption {
    pub id: String,
    pub label: String,
    pub count: usize,
}

/// Which sift a menu sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiftKey {
    Page,
    Tier,
    Metal,
}

/// The menus the bar stands: pages while there are more than two (or one is chosen), tiers likewise while the ladder
/// is on, and metals while there is more than one.
pub fn menus_shown(pages: usize, tiers: usize, metals: usize, s: &PackSift, ladder_on: bool) -> Vec<SiftKey> {
    let mut out = Vec::new();
    if pages > 2 || s.cat != "all" {
        out.push(SiftKey::Page);
    }
    if ladder_on && (tiers > 2 || s.rarity != "all") {
        out.push(SiftKey::Tier);
    }
    if metals > 1 {
        out.push(SiftKey::Metal);
    }
    out
}

/// A menu's word for a choice: its label, with its count unless it is "all".
pub fn option_text(o: &SiftOption) -> String {
    if o.id == "all" {
        o.label.clone()
    } else {
        format!("{} ({})", o.label, o.count)
    }
}

/// What a press on the picker asks. The app answers each; the picker decides nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum PackPress {
    /// The tile of entry `i` was pressed: choose that piece.
    Pick(usize),
    /// Focus the search's text entry.
    Find,
    /// Open the menu that sets this sift.
    Menu(SiftKey),
    /// "Show everything".
    ShowAll,
    /// Fold or unfold what may not go.
    Refused,
}

/// The words a picker is given (`label`, `empty`, `refusedWhat`, `words`).
#[derive(Debug, Clone, PartialEq)]
pub struct PackWords {
    pub empty: String,
    pub refused_what: String,
    pub find: String,
    pub none: String,
}

impl Default for PackWords {
    fn default() -> Self {
        PackWords {
            empty: "Nothing in your pack can go.".into(),
            refused_what: "Not for the market".into(),
            find: "Search your pack".into(),
            none: "Nothing in your pack matches.".into(),
        }
    }
}

/// The CSS numbers (`src/ui/enhanced/enhancedPlusStyle.js` `.packpick*`).
pub const TILE_MIN_W: f64 = 190.0;
pub const GAP: f64 = 4.0;
pub const BAR_GAP: f64 = 6.0;
/// A tile's height on a fine pointer (its two lines, 4px padding, a 1px edge); 44 on a coarse one.
pub const TILE_H: f64 = 38.0;
pub const PIC: f64 = 26.0;
pub const BIG_PIC: f64 = 48.0;
pub const GRID_MAX_H: f64 = 300.0;
const NAME: &str = "#f3ead8";
const SUB: &str = "#c9bba1";
const WHY: &str = "#e3a57c";
const COUNT: &str = "#b9ab93";
const FOLD: &str = "#cdbd9f";
/// The page's own text field and select: a light ground, a gold edge, dark words.
const FIELD: &str = "#b3afa6";
const FIELD_EDGE: &str = "#9c8358";
const FIELD_INK: &str = "#000000";
const HINT: &str = "#757575";

fn field(sheet: &mut Sheet<PackPress>, r: Rect) {
    fill(sheet, r, c(FIELD_EDGE));
    fill(sheet, r.inset(1.0), c(FIELD));
}

/// The fold's triangle, 9 wide: down when open, right when shut.
fn fold_mark(sheet: &mut Sheet<PackPress>, x: f64, y: f64, open: bool, ink: Rgba) {
    for k in 0..5 {
        let k = k as f64;
        if open {
            fill(sheet, Rect::new(x + k, y + k, 9.0 - 2.0 * k, 1.0), ink);
        } else {
            fill(sheet, Rect::new(x + 2.0 + k, y - 1.0 + k, 1.0, 9.0 - 2.0 * k), ink);
        }
    }
}

/// The chosen tile's tick, 9 x 6, two pixels thick.
fn check_mark(sheet: &mut Sheet<PackPress>, x: f64, y: f64, ink: Rgba) {
    for k in 0..3 {
        let k = k as f64;
        fill(sheet, Rect::new(x + k, y + 2.0 + k, 1.0, 2.0), ink);
    }
    for k in 0..6 {
        let k = k as f64;
        fill(sheet, Rect::new(x + 3.0 + k, y + 4.0 - k * 0.8, 1.0, 2.0), ink);
    }
}

/// Tiles a row in a grid `w` wide (`repeat(auto-fill, minmax(190px, 1fr))`).
pub fn across(w: f64) -> usize {
    (((w + GAP) / (TILE_MIN_W + GAP)).floor() as usize).max(1)
}

/// What one picker shows this frame: the entries split into what may go and what may not, the sift, and the menus.
pub struct PackPicker<'a, I> {
    pub entries: &'a [PackEntry<I>],
    pub chosen: Option<usize>,
    pub sift: &'a PackSift,
    pub rules: &'a dyn SiftRules<I>,
    pub words: &'a PackWords,
    /// The menus' current words, in the order `menus_shown` gives.
    pub menus: Vec<(SiftKey, String)>,
    /// A piece's picture, if the app has made it.
    pub picture: &'a dyn Fn(&I) -> Option<TexId>,
}

fn fill(sheet: &mut Sheet<PackPress>, r: Rect, color: Rgba) {
    sheet.fill(r, color);
}

impl<I> PackPicker<'_, I> {
    pub fn ok(&self) -> Vec<usize> {
        (0..self.entries.len()).filter(|&i| self.entries[i].why.is_none()).collect()
    }
    pub fn refused(&self) -> Vec<usize> {
        (0..self.entries.len()).filter(|&i| self.entries[i].why.is_some()).collect()
    }
    /// The tiles of what may go, sifted.
    pub fn shown(&self) -> Vec<usize> {
        sift_entries(self.entries, &self.ok(), self.sift, self.rules)
    }
    /// The folded, sifted only while the bar that sifts them stands.
    pub fn off_shown(&self) -> Vec<usize> {
        let ok = self.ok();
        let refused = self.refused();
        if ok.is_empty() {
            refused
        } else {
            sift_entries(self.entries, &refused, self.sift, self.rules)
        }
    }

    /// One tile: frame (its tier's bevel), picture, name and line.
    fn tile(&self, v: &View, sheet: &mut Sheet<PackPress>, r: Rect, i: usize, off: bool) {
        let e = &self.entries[i];
        let rar = self.rules.rarity(&e.item);
        let row = rar.as_deref().and_then(rarity_row);
        let on = !off && self.chosen == Some(i);
        let over = !off && r.contains(v.pointer.x, v.pointer.y);
        let dim = if off { 0.62 } else { 1.0 };
        let a = |mut c: Rgba| {
            c[3] *= dim;
            c
        };
        let ground = if on { [0.75, 0.54, 0.24, 0.2] } else { [10.0 / 255.0, 8.0 / 255.0, 6.0 / 255.0, 0.62] };
        fill(sheet, r, a(ground));
        let (hi, lo) = match row {
            Some(r) => (c(r.3), c(r.4)),
            None => {
                let edge = if over { [0.75, 0.54, 0.24, 0.65] } else { [0.75, 0.54, 0.24, 0.25] };
                (edge, edge)
            }
        };
        let (hi, lo) = if on && row.is_none() { (c("#c08a3e"), c("#c08a3e")) } else { (hi, lo) };
        fill(sheet, Rect::new(r.x, r.y, r.w, 1.0), a(hi));
        fill(sheet, Rect::new(r.x, r.y + 1.0, 1.0, r.h - 2.0), a(hi));
        fill(sheet, Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), a(lo));
        fill(sheet, Rect::new(r.right() - 1.0, r.y + 1.0, 1.0, r.h - 2.0), a(lo));
        if on {
            let w = c(NAME);
            let ins = r.inset(1.0);
            fill(sheet, Rect::new(ins.x, ins.y, ins.w, 2.0), w);
            fill(sheet, Rect::new(ins.x, ins.bottom() - 2.0, ins.w, 2.0), w);
            fill(sheet, Rect::new(ins.x, ins.y + 2.0, 2.0, ins.h - 4.0), w);
            fill(sheet, Rect::new(ins.right() - 2.0, ins.y + 2.0, 2.0, ins.h - 4.0), w);
            check_mark(sheet, r.right() - 16.0, r.y + 5.0, w);
        }
        let pic = Rect::new(r.x + 1.0 + 4.0, r.y + (r.h - PIC) / 2.0, PIC, PIC);
        // the folded are pictured only once unfolded
        let tex = if off && !self.sift.refused_open { None } else { (self.picture)(&e.item) };
        match tex {
            Some(t) => sheet.image(pic, t),
            None => {
                fill(sheet, pic, [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, 0.5 * dim]);
                // the empty frame's own edge
                let e = [0.75, 0.54, 0.24, 0.18 * dim];
                fill(sheet, Rect::new(pic.x, pic.y, pic.w, 1.0), e);
                fill(sheet, Rect::new(pic.x, pic.bottom() - 1.0, pic.w, 1.0), e);
                fill(sheet, Rect::new(pic.x, pic.y + 1.0, 1.0, pic.h - 2.0), e);
                fill(sheet, Rect::new(pic.right() - 1.0, pic.y + 1.0, 1.0, pic.h - 2.0), e);
            }
        }
        let tx = pic.right() + 8.0;
        let room = r.right() - 8.0 - tx;
        let name_ink = row.map(|r| c(r.3)).unwrap_or_else(|| c(NAME));
        let mut lines: Vec<(String, Face, Rgba)> = vec![(e.name.clone(), Face::Small, name_ink)];
        if let Some(s) = &e.sub {
            lines.push((s.clone(), Face::Small, c(SUB)));
        }
        if off {
            if let Some(w) = &e.why {
                lines.push((w.clone(), Face::Small, c(WHY)));
            }
        }
        let lh = v.measure.line_h(Face::Small);
        let top = (r.y + (r.h - lh * lines.len() as f64) / 2.0).floor() + 1.0;
        for (k, (t, f, ink)) in lines.into_iter().enumerate() {
            let t = cut_to(v, f, &t, room);
            sheet.text(tx, top + k as f64 * lh, t, f, v.kit().tinted(a(ink)), Align::Left);
        }
        if !off {
            sheet.hit(r, PackPress::Pick(i));
        }
    }

    /// The picker in `r`; answers the height it used.
    pub fn sheet(&self, v: &View, r: Rect) -> (Sheet<PackPress>, f64) {
        let mut sheet = Sheet::new();
        let kit = v.kit();
        let ok = self.ok();
        let refused = self.refused();
        let mut y = r.y;
        if ok.is_empty() {
            let h = sheet.para(v, Rect::new(r.x, y, r.w, 0.0), &self.words.empty, Face::Body, kit.dim());
            y += h + BAR_GAP;
        } else {
            // the bar: the search, the menus, the count
            let shown = self.shown();
            let count = count_text(shown.len(), ok.len(), self.sift.is_all());
            let bar_h = 32.0;
            let cw = v.measure.width(Face::Small, &count);
            let (count_r, rest) = Rect::new(r.x, y, r.w, bar_h).cut_right(cw + BAR_GAP);
            // the page's select draws at least 110 wide with its arrow
            let menu_w: Vec<f64> =
                self.menus.iter().map(|(_, t)| (v.measure.width(Face::Small, t) + 28.0).max(110.0)).collect();
            let find_w = (rest.w - dfo_js::sum(menu_w.iter().map(|w| w + BAR_GAP))).max(160.0);
            let find = Rect::new(rest.x, y, find_w, bar_h);
            field(&mut sheet, find);
            let (word, ink) = if self.sift.query.is_empty() {
                (self.words.find.as_str(), kit.tinted(c(HINT)))
            } else {
                (self.sift.query.as_str(), kit.tinted(c(FIELD_INK)))
            };
            let ty = (find.y + (bar_h - v.measure.line_h(Face::Small)) / 2.0 + 2.0).floor();
            sheet.text(find.x + 8.0, ty, word, Face::Small, ink, Align::Left);
            sheet.hit(find, PackPress::Find);
            let mut mx = find.right() + BAR_GAP;
            for ((key, t), w) in self.menus.iter().zip(menu_w) {
                let m = Rect::new(mx, y, w, bar_h);
                field(&mut sheet, m);
                sheet.text(m.x + 8.0, ty, t.clone(), Face::Small, kit.tinted(c(FIELD_INK)), Align::Left);
                sheet.text(m.right() - 8.0, ty, "v", Face::Small, kit.tinted(c(FIELD_INK)), Align::Right);
                sheet.hit(m, PackPress::Menu(*key));
                mx += w + BAR_GAP;
            }
            sheet.text(count_r.right(), ty, count, Face::Small, kit.tinted(c(COUNT)), Align::Right);
            y += bar_h + BAR_GAP;
            // the tiles
            let n = across(r.w - 2.0);
            let tw = ((r.w - 2.0) - GAP * (n as f64 - 1.0)) / n as f64;
            if shown.is_empty() {
                let none = Rect::new(r.x + 1.0, y + 5.0, r.w - 2.0, 28.0);
                let nw = v.measure.width(Face::Body, &self.words.none);
                sheet.text(none.x, none.y + 6.0, self.words.none.clone(), Face::Body, kit.dim(), Align::Left);
                let b =
                    Rect::new(none.x + nw + 8.0, none.y, v.measure.width(Face::Body, "Show everything") + 24.0, 28.0);
                sheet.button(v, b, "Show everything", Role::Button, Look::REST, PackPress::ShowAll);
                y += 38.0 + BAR_GAP;
            } else {
                let rows = shown.len().div_ceil(n);
                let full_h = rows as f64 * TILE_H + (rows as f64 - 1.0) * GAP + 2.0;
                let grid = Rect::new(r.x, y, r.w, full_h.min(GRID_MAX_H));
                sheet.clip(grid);
                for (k, &i) in shown.iter().enumerate() {
                    let (col, row) = (k % n, k / n);
                    let t = Rect::new(
                        (grid.x + 1.0 + col as f64 * (tw + GAP)).round(),
                        grid.y + 1.0 + row as f64 * (TILE_H + GAP) - self.sift.top,
                        tw.floor(),
                        TILE_H,
                    );
                    if t.bottom() > grid.y && t.y < grid.bottom() {
                        self.tile(v, &mut sheet, t, i, false);
                    }
                }
                sheet.unclip();
                y += grid.h + BAR_GAP;
            }
        }
        if !refused.is_empty() {
            let off = self.off_shown();
            let said = refused_text(&self.words.refused_what, off.len());
            let lh = v.measure.line_h(Face::Small);
            let s = Rect::new(r.x, y, v.measure.width(Face::Small, &said) + 16.0, lh.max(16.0));
            fold_mark(&mut sheet, s.x, s.y, self.sift.refused_open, c(FOLD));
            sheet.text(s.x + 13.0, s.y, said, Face::Small, kit.tinted(c(FOLD)), Align::Left);
            sheet.hit(s, PackPress::Refused);
            y += s.h;
            if self.sift.refused_open {
                y += BAR_GAP;
                let n = across(r.w - 2.0);
                let tw = ((r.w - 2.0) - GAP * (n as f64 - 1.0)) / n as f64;
                let rows = off.len().div_ceil(n);
                let full_h = rows as f64 * TILE_H + (rows as f64 - 1.0).max(0.0) * GAP + 2.0;
                let grid = Rect::new(r.x, y, r.w, full_h.min(GRID_MAX_H));
                sheet.clip(grid);
                for (k, &i) in off.iter().enumerate() {
                    let (col, row) = (k % n, k / n);
                    let t = Rect::new(
                        (grid.x + 1.0 + col as f64 * (tw + GAP)).round(),
                        grid.y + 1.0 + row as f64 * (TILE_H + GAP) - self.sift.off_top,
                        tw.floor(),
                        TILE_H,
                    );
                    if t.bottom() > grid.y && t.y < grid.bottom() {
                        self.tile(v, &mut sheet, t, i, true);
                    }
                }
                sheet.unclip();
                y += grid.h;
            }
        }
        (sheet, y - r.y)
    }
}

/// `text` cut with an ellipsis to fit `w`.
fn cut_to(v: &View, face: Face, text: &str, w: f64) -> String {
    if v.measure.width(face, text) <= w {
        return text.to_string();
    }
    let mut s: String = text.to_string();
    while !s.is_empty() && v.measure.width(face, &format!("{s}...")) > w {
        s.pop();
    }
    format!("{}...", s.trim_end())
}

/// What the piece chosen looks like on its card (`src/systems/item/itemLook.js`): rows and magic.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PackLook {
    pub rows: Vec<String>,
    pub magic: Vec<String>,
}

/// `itemLookRows`: a piece's look - its stat rows as "Label: text" (or the text alone; src/systems/item/itemInfo.js itemStatRows), and
/// its magic: the loot ladder's lines (`rarityLines` with the sigil and set, no lore), then, unless the ladder speaks
/// for a rarity piece, an enchanted piece's power lines not already said (src/systems/item/itemPowers.js magicPowersLines). The stolen
/// line (src/systems/stolenGoods.js) is the caller's to add.
pub fn item_look(
    stat_rows: &[(Option<&str>, &str)],
    rarity_lines: Vec<String>,
    ladder_speaks: bool,
    enchanted: bool,
    power_lines: &[String],
) -> PackLook {
    let rows = stat_rows
        .iter()
        .map(|(l, t)| l.filter(|l| !l.is_empty()).map_or_else(|| t.to_string(), |l| format!("{l}: {t}")))
        .collect();
    let mut magic = rarity_lines;
    if !ladder_speaks && enchanted {
        for t in power_lines {
            if !t.is_empty() && !magic.contains(t) {
                magic.push(t.clone());
            }
        }
    }
    PackLook { rows, magic }
}

/// The piece chosen, looked at (`packCardNode`): picture at the grid's size, name in its tier's colour, its line, the
/// look's rows and its magic; `none` while nothing is chosen. Answers the sheet and the height used.
pub fn pack_card<I>(
    v: &View,
    r: Rect,
    e: Option<&PackEntry<I>>,
    rarity: Option<&str>,
    picture: Option<TexId>,
    look: Option<&PackLook>,
    none: &str,
) -> (Sheet<PackPress>, f64) {
    let mut sheet = Sheet::new();
    let kit = v.kit();
    let Some(e) = e else {
        let h = sheet.para(v, r, none, Face::Body, kit.dim());
        return (sheet, h);
    };
    let row = rarity.and_then(rarity_row);
    let small = v.measure.line_h(Face::Small);
    let body = v.measure.line_h(Face::Body);
    let inner_w = r.w - 20.0;
    let stats = look.map(|l| l.rows.join("   ")).unwrap_or_default();
    let stat_lines = if stats.is_empty() { Vec::new() } else { v.measure.wrap(Face::Small, &stats, inner_w) };
    let magic = look.map(|l| l.magic.clone()).unwrap_or_default();
    let mut h = 8.0 + BIG_PIC + 8.0;
    if !stat_lines.is_empty() {
        h += stat_lines.len() as f64 * small + 6.0;
    }
    if !magic.is_empty() {
        h += magic.len() as f64 * small + 6.0;
    }
    let card = Rect::new(r.x, r.y, r.w, h);
    sheet.fill(card, [12.0 / 255.0, 10.0 / 255.0, 8.0 / 255.0, 0.78]);
    let (hi, lo) = row.map(|r| (c(r.3), c(r.4))).unwrap_or(([0.75, 0.54, 0.24, 0.35], [0.75, 0.54, 0.24, 0.35]));
    sheet.fill(Rect::new(card.x, card.y, card.w, 1.0), hi);
    sheet.fill(Rect::new(card.x, card.y, 1.0, card.h), hi);
    sheet.fill(Rect::new(card.x, card.bottom() - 1.0, card.w, 1.0), lo);
    sheet.fill(Rect::new(card.right() - 1.0, card.y, 1.0, card.h), lo);
    let pic = Rect::new(card.x + 10.0, card.y + 8.0, BIG_PIC, BIG_PIC);
    match picture {
        Some(t) => sheet.image(pic, t),
        None => sheet.fill(pic, [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, 0.5]),
    }
    let tx = pic.right() + 10.0;
    let name_ink = row.map(|r| c(r.3)).unwrap_or_else(|| c(NAME));
    let words_h = body + if e.sub.is_some() { small } else { 0.0 };
    let wy = (pic.y + (BIG_PIC - words_h) / 2.0).floor();
    let room = card.right() - 10.0 - tx;
    sheet.text(tx, wy, cut_to(v, Face::Body, &e.name, room), Face::Body, kit.tinted(name_ink), Align::Left);
    if let Some(s) = &e.sub {
        sheet.text(tx, wy + body, cut_to(v, Face::Small, s, room), Face::Small, kit.tinted(c(SUB)), Align::Left);
    }
    let mut y = pic.bottom() + 6.0;
    for l in stat_lines {
        sheet.text(card.x + 10.0, y, l, Face::Small, kit.tinted(c("#d9cfbd")), Align::Left);
        y += small;
    }
    if !magic.is_empty() {
        y += 6.0;
        for m in magic {
            sheet.text(card.x + 10.0, y, "*", Face::Small, kit.tinted(c("#f3cf86")), Align::Left);
            sheet.text(card.x + 24.0, y, m, Face::Small, kit.tinted(c("#f3cf86")), Align::Left);
            y += small;
        }
    }
    (sheet, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    struct Law;
    /// item = (page, tier, metal)
    impl SiftRules<(&'static str, Option<&'static str>, &'static str)> for Law {
        fn page_accepts(&self, i: &(&str, Option<&str>, &str), cat: &str) -> bool {
            cat == "all" || i.0 == cat
        }
        fn rarity_accepts(&self, i: &(&str, Option<&str>, &str), r: &str) -> bool {
            r == "all" || i.1.unwrap_or("common") == r
        }
        fn material_accepts(&self, i: &(&str, Option<&str>, &str), m: &str) -> bool {
            m == "all" || i.2 == m
        }
        fn rarity(&self, i: &(&str, Option<&str>, &str)) -> Option<String> {
            i.1.map(String::from)
        }
    }

    type It = (&'static str, Option<&'static str>, &'static str);
    fn e(name: &str, item: It, why: Option<&str>) -> PackEntry<It> {
        PackEntry { key: None, item, name: name.into(), sub: None, why: why.map(String::from) }
    }
    fn pack() -> Vec<PackEntry<It>> {
        vec![
            e("Iron Longsword", ("weapons", Some("rare"), "iron"), None),
            e("Steel Dagger", ("weapons", None, "steel"), None),
            e("Iron Longsword", ("weapons", None, "iron"), None),
            e("Quest Letter", ("other", None, ""), Some("A quest needs it")),
            e("Leather Boots", ("armour", Some("magic"), "leather"), None),
        ]
    }

    #[test]
    fn sift_keeps_order_and_reads_every_law() {
        let p = pack();
        let all: Vec<usize> = (0..p.len()).collect();
        let mut s = PackSift::default();
        assert_eq!(sift_entries(&p, &all, &s, &Law), all);
        s.query = "  IRON ".into();
        assert_eq!(sift_entries(&p, &all, &s, &Law), vec![0, 2]);
        s.material = "iron".into();
        s.rarity = "rare".into();
        assert_eq!(sift_entries(&p, &all, &s, &Law), vec![0]);
        s.show_all();
        assert!(s.is_all());
    }

    #[test]
    fn focus_keys_count_names() {
        let mut p = pack();
        p[1].key = Some("k1".into());
        assert_eq!(focus_keys(&p), ["Iron Longsword#1", "k1", "Iron Longsword#2", "Quest Letter#1", "Leather Boots#1"]);
    }

    #[test]
    fn walks_rows_and_columns_and_stops_at_ends() {
        assert_eq!(walk(0, 7, Walk::Right, 3), Some(1));
        assert_eq!(walk(0, 7, Walk::Left, 3), None);
        assert_eq!(walk(1, 7, Walk::Down, 3), Some(4));
        assert_eq!(walk(5, 7, Walk::Down, 3), Some(6));
        assert_eq!(walk(4, 7, Walk::Up, 3), Some(1));
        assert_eq!(walk(4, 7, Walk::Home, 3), Some(0));
        assert_eq!(walk(6, 7, Walk::End, 3), None);
    }

    #[test]
    fn words_and_menus() {
        assert_eq!(count_text(4, 4, true), "4 pieces");
        assert_eq!(count_text(1, 1, true), "1 piece");
        assert_eq!(count_text(2, 4, false), "2 of 4");
        assert_eq!(pack_tier_word(Some("legendary")), Some("Legendary"));
        assert_eq!(pack_tier_word(None), None);
        assert_eq!(store_query(&"a".repeat(50)).len(), 40);
        let s = PackSift::default();
        assert_eq!(menus_shown(3, 3, 2, &s, true), [SiftKey::Page, SiftKey::Tier, SiftKey::Metal]);
        assert_eq!(menus_shown(2, 3, 1, &s, false), []);
        let o = SiftOption { id: "iron".into(), label: "Iron".into(), count: 2 };
        assert_eq!(option_text(&o), "Iron (2)");
        assert_eq!(across(190.0), 1);
        assert_eq!(across(388.0), 2);
    }

    #[test]
    fn tiles_press_their_entry_and_the_refused_never_press() {
        let p = pack();
        let mono = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mono);
        let sift = PackSift { refused_open: true, ..PackSift::default() };
        let words = PackWords::default();
        let none = |_: &It| None;
        let picker = PackPicker {
            entries: &p,
            chosen: Some(2),
            sift: &sift,
            rules: &Law,
            words: &words,
            menus: vec![],
            picture: &none,
        };
        let (sheet, h) = picker.sheet(&v, Rect::new(10.0, 10.0, 400.0, 500.0));
        assert!(h > 0.0);
        let picks: Vec<_> = sheet
            .hits()
            .into_iter()
            .filter_map(|(_, r)| if let PackPress::Pick(i) = r { Some(i) } else { None })
            .collect();
        assert_eq!(picks, [0, 1, 2, 4]);
        assert!(sheet.words().iter().any(|w| w.contains("Not for the market (1)")));
        let zzz = PackSift { query: "zzz".into(), ..sift.clone() };
        let picker = PackPicker { sift: &zzz, ..picker };
        let (sheet, _) = picker.sheet(&v, Rect::new(10.0, 10.0, 400.0, 500.0));
        assert!(sheet.hits().iter().any(|(_, r)| *r == PackPress::ShowAll));
        assert!(sheet.words().iter().any(|w| w.contains("0 of 4")));
    }

    #[test]
    fn a_card_or_its_none() {
        let p = pack();
        let mono = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mono);
        let (s, _) = pack_card::<It>(&v, Rect::new(0.0, 0.0, 300.0, 200.0), None, None, None, None, "Choose a piece.");
        assert_eq!(s.words(), ["Choose a piece."]);
        let look = PackLook { rows: vec!["Damage 2-12".into()], magic: vec!["Fire 5".into()] };
        let (s, h) = pack_card(&v, Rect::new(0.0, 0.0, 300.0, 200.0), Some(&p[0]), Some("rare"), None, Some(&look), "");
        assert!(h > BIG_PIC);
        assert!(s.words().contains(&"Iron Longsword") && s.words().contains(&"Fire 5"));
    }
}
