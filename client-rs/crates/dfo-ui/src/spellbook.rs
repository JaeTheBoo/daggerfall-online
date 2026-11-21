//! The spellbook list, ported from `src/ui/spellbookWindow.js` (DaggerfallSpellBookWindow.cs): SPBK00I0 (cast) or
//! SPBK01I0 (buy) centred on a half pixel, sixteen rows of "cost - name", the selection and hover colours, the dimmed
//! rows the caster cannot afford, the scroll thumb, the selected spell's name, points, icons and effect labels, and
//! the delete, sort and buy confirmations.
//!
//! The rows come from the caller ([`SpellRow`]); every edit is a [`SpellIntent`]. Departures: no thumb drag and no
//! hover tooltips (the same as the inventory list); the rename field and the icon picker are the caller's windows
//! ([`SpellIntent::Rename`], [`SpellIntent::PickIcon`]); the effect description box shows the rows the caller hands
//! [`Spellbook::note`].

use crate::hud::Art;
use crate::inventory::draw_thumb;
use crate::msgbox::{
    draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt,
    DEFAULT_HIGHLIGHT_COLOR,
};
use crate::native::{draw_img_crop, draw_rect, Metrics, DEFAULT_TEXT_COLOR};
use crate::text::{draw_text, shadow_text, Font, Label};
use crate::Quads;

/// `SPELLBOOK_RECTS`, panel-relative (x, y, w, h).
pub mod rects {
    pub const MAIN: [f64; 4] = [0.0, 0.0, 259.0, 164.0];
    pub const LIST: [f64; 4] = [5.0, 13.0, 110.0, 130.0];
    pub const DELETE_OR_BUY: [f64; 4] = [3.0, 152.0, 38.0, 9.0];
    pub const UP: [f64; 4] = [48.0, 152.0, 38.0, 9.0];
    pub const SORT: [f64; 4] = [90.0, 152.0, 38.0, 9.0];
    pub const DOWN: [f64; 4] = [132.0, 152.0, 38.0, 9.0];
    pub const UP_ARROW: [f64; 4] = [121.0, 11.0, 9.0, 16.0];
    pub const DOWN_ARROW: [f64; 4] = [121.0, 132.0, 9.0, 16.0];
    pub const EXIT: [f64; 4] = [216.0, 149.0, 43.0, 15.0];
    pub const SCROLL_BAR: [f64; 4] = [122.0, 28.0, 7.0, 103.0];
    pub const SPELL_ICON: [f64; 4] = [149.25, 14.0, 16.0, 16.0];
    pub const TARGET_ICON: [f64; 4] = [182.0, 14.0, 25.0, 16.0];
    pub const ELEMENT_ICON: [f64; 4] = [223.0, 14.0, 16.0, 16.0];
    pub const EFFECT: [[f64; 4]; 3] =
        [[138.0, 40.0, 118.0, 28.0], [138.0, 78.0, 118.0, 28.0], [138.0, 116.0, 118.0, 28.0]];
    /// The name label's click rect (rename), from LABEL_POS.name.
    pub const NAME: [f64; 4] = [123.0, 2.0, 110.0, 10.0];
}

/// The panel's top-left: centred on the 320x200 screen, x on a half pixel.
pub const PANEL_X: f64 = (320.0 - rects::MAIN[2]) / 2.0;
pub const PANEL_Y: f64 = (200.0 - rects::MAIN[3]) / 2.0;
pub const ROWS_DISPLAYED: usize = 16;
/// ListBox RowSpacing.
pub const ROW_SPACING: f64 = 1.0;
const LABEL_POINTS: (f64, f64) = (214.0, 2.0);
const LABEL_COST: (f64, f64) = (76.0, 154.0);
const LABEL_GOLD: (f64, f64) = (116.0, 154.0);
const EFFECT_LABEL_ROWS: [f64; 2] = [5.0, 17.0];
const EFFECT_LABEL_MAX_CHARS: usize = 24;
pub const DESATURATION: f64 = 0.75;
const SELECTED_TEXT_COLOR: [f64; 4] = [162.0 / 255.0, 36.0 / 255.0, 12.0 / 255.0, 1.0];
const HIGHLIGHT_TEXT_COLOR: [f64; 4] = [1.0, 130.0 / 255.0, 40.0 / 255.0, 1.0];
const HIGHLIGHT_SELECTED_TEXT_COLOR: [f64; 4] = [254.0 / 255.0, 56.0 / 255.0, 18.0 / 255.0, 1.0];
/// DaggerfallAlternateShadowColor1.
const ALT_SHADOW_1: [f64; 4] = [44.0 / 255.0, 60.0 / 255.0, 60.0 / 255.0, 1.0];
/// THUMB_MIN_H of DFU's VerticalScrollBar.
const THUMB_MIN_H: f64 = 10.0;
const DOUBLE_CLICK_S: f64 = 0.3;

fn in_rect(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

fn in_panel(r: [f64; 4], vx: f64, vy: f64) -> bool {
    in_rect(r, vx - PANEL_X, vy - PANEL_Y)
}

/// `lerpGrey`: the row a caster cannot afford.
fn grey(c: [f64; 4]) -> [f64; 4] {
    let g = |v: f64| v + (0.5 - v) * DESATURATION;
    [g(c[0]), g(c[1]), g(c[2]), c[3]]
}

/// One spell as the book lists it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpellRow {
    /// The name as shown.
    pub name: String,
    /// The spell point cost the row shows.
    pub cost: i32,
    /// The caster has fewer points than the cost.
    pub dim: bool,
    /// Each effect panel's two labels (group, subgroup), or empty.
    pub effects: [(String, String); 3],
    /// The vampire or lycanthropy spell: the book refuses to delete it with this note.
    pub undeletable: Option<String>,
}

/// The selected spell's three icons, drawn into their black panels.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpellIcons {
    pub spell: Option<Art>,
    pub target: Option<Art>,
    pub element: Option<Art>,
    /// Each icon's source rect in its picture's pixels (spell, target, element); none draws the whole picture.
    pub src: [Option<[f64; 4]>; 3],
}

/// `classicSpellIconsRowCount`, SpellIconCollection.SpellIconCount and the MASK04I0 icon sizes (src/ui/spell/spellIcons.js).
pub const SPELL_ICON_ROW_COUNT: i32 = 20;
pub const SPELL_ICON_COUNT: i32 = 69;
pub const TARGET_ICON_W: f64 = 24.0;
pub const ELEMENT_ICON_W: f64 = 16.0;
pub const ICON_H: f64 = 16.0;
/// The two icon sheets.
pub const ICON_SHEET: &str = "ICON00I0.IMG";
pub const MASK_SHEET: &str = "MASK04I0.IMG";

/// `spellIconRect`: icon `index` on ICON00I0 (the square side is the sheet's width / 20), none past the 69.
pub fn spell_icon_rect(sheet_w: f64, index: i32) -> Option<[f64; 4]> {
    if !(0..SPELL_ICON_COUNT).contains(&index) {
        return None;
    }
    let dim = (sheet_w / SPELL_ICON_ROW_COUNT as f64).trunc();
    Some([(index % SPELL_ICON_ROW_COUNT) as f64 * dim, (index / SPELL_ICON_ROW_COUNT) as f64 * dim, dim, dim])
}

/// `targetIconRect`: the five target icons down MASK04I0's left.
pub fn target_icon_rect(target_type: i32) -> [f64; 4] {
    [0.0, target_type.clamp(0, 4) as f64 * ICON_H, TARGET_ICON_W, ICON_H]
}

/// `elementIconRect`: the five element icons down MASK04I0's right.
pub fn element_icon_rect(element_type: i32) -> [f64; 4] {
    [TARGET_ICON_W, element_type.clamp(0, 4) as f64 * ICON_H, ELEMENT_ICON_W, ICON_H]
}

impl SpellIcons {
    /// The selected spell's three icons cut from the two sheets (`drawSpellIcon`, `drawTargetIcon`,
    /// `drawElementIcon`). A spell icon past the 69 leaves its panel black, as GetSpellIcon's null does.
    pub fn from_sheets(icons: Option<Art>, mask: Option<Art>, spell_icon: i32, target: i32, element: i32) -> Self {
        let spell_src = icons.and_then(|a| spell_icon_rect(a.w, spell_icon));
        SpellIcons {
            spell: icons.filter(|_| spell_src.is_some()),
            target: mask,
            element: mask,
            src: [spell_src, Some(target_icon_rect(target)), Some(element_icon_rect(element))],
        }
    }
}

/// What a press asks of the caller. Sounds are the JS's: ButtonClick on Close in buy mode and on a box's answer,
/// PageTurn on Close in cast mode and after an edit.
#[derive(Debug, Clone, PartialEq)]
pub enum SpellIntent {
    None,
    Close,
    /// Ready spell `i` and close (Enter or a double click in cast mode).
    Use(usize),
    /// The delete box said yes for spell `i`.
    Delete(usize),
    /// Swap spell `i` with its neighbour (`-1` up, `+1` down); the book already moved the selection.
    Swap {
        i: usize,
        dir: i32,
    },
    /// The sort box said yes: sort by name (by cost when already sorted) and close.
    Sort,
    /// Open the rename field for spell `i`.
    Rename(usize),
    /// Open the icon picker for spell `i`.
    PickIcon(usize),
    /// Show effect `slot` of spell `i`: the caller hands its description to [`Spellbook::note`].
    EffectInfo {
        i: usize,
        slot: usize,
    },
    /// Buy mode: the buy button for spell `i`. The caller checks the book and the gold and calls
    /// [`Spellbook::note`] or [`Spellbook::ask_trade`].
    Buy(usize),
    /// The trade box said yes for spell `i`: buy it, and close (a No closes too).
    BuyConfirmed(usize),
}

#[derive(Debug, Clone, PartialEq)]
enum Top {
    Delete(usize),
    Sort,
    Trade(usize, Vec<String>),
    Note(Vec<String>),
}

/// `SpellbookWindow`.
pub struct Spellbook {
    pub buy_mode: bool,
    pub selected: Option<usize>,
    pub scroll: usize,
    pub highlighted: Option<usize>,
    top: Option<Top>,
    row_h: f64,
    boxed: Option<BoxLayout>,
    last_row_click: Option<f64>,
}

impl Spellbook {
    /// The caller plays OpenBook (cast) or ButtonClick (buy) on open.
    pub fn new(buy_mode: bool, rows: &[SpellRow]) -> Spellbook {
        Spellbook {
            buy_mode,
            selected: (!rows.is_empty()).then_some(0),
            scroll: 0,
            highlighted: None,
            top: None,
            row_h: 7.0,
            boxed: None,
            last_row_click: None,
        }
    }

    /// A click-anywhere box over the book (an effect's description, a refusal).
    pub fn note(&mut self, rows: Vec<String>) {
        self.top = Some(Top::Note(rows));
    }

    /// The trade box (Yes/No) for spell `i` with the caller's priced rows.
    pub fn ask_trade(&mut self, i: usize, rows: Vec<String>) {
        self.top = Some(Top::Trade(i, rows));
    }

    /// The list changed under the book (an edit landed): keep the scroll and clamp the selection.
    pub fn refresh(&mut self, len: usize) {
        self.selected = match self.selected {
            Some(s) if s >= len => len.checked_sub(1),
            s => s,
        };
        self.clamp(len);
    }

    fn clamp(&mut self, len: usize) {
        self.scroll = self.scroll.min(len.saturating_sub(ROWS_DISPLAYED));
    }

    fn select_previous(&mut self) {
        if let Some(s) = self.selected.filter(|&s| s > 0) {
            self.selected = Some(s - 1);
            self.scroll = self.scroll.min(s - 1);
        }
    }

    fn select_next(&mut self, len: usize) {
        if let Some(s) = self.selected.filter(|&s| s + 1 < len) {
            self.selected = Some(s + 1);
            if s + 1 > self.scroll + ROWS_DISPLAYED - 1 {
                self.scroll += 1;
            }
        }
    }

    fn delete_button(&mut self, rows: &[SpellRow]) {
        let Some(i) = self.selected else { return };
        self.top = Some(match rows.get(i).and_then(|r| r.undeletable.clone()) {
            Some(why) => Top::Note(vec![why]),
            None => Top::Delete(i),
        });
    }

    fn swap(&mut self, len: usize, dir: i32) -> SpellIntent {
        let Some(i) = self.selected else { return SpellIntent::None };
        if dir > 0 && i + 1 < len {
            self.select_next(len);
            if self.selected == Some(self.scroll + ROWS_DISPLAYED - 1) {
                self.scroll += 1;
                self.clamp(len);
            }
            SpellIntent::Swap { i, dir }
        } else if dir < 0 && i > 0 {
            self.select_previous();
            if self.selected == Some(self.scroll) {
                self.scroll = self.scroll.saturating_sub(1);
            }
            SpellIntent::Swap { i, dir }
        } else {
            SpellIntent::None
        }
    }

    fn answer(&mut self, yes: bool) -> SpellIntent {
        match self.top.take() {
            Some(Top::Delete(i)) if yes => SpellIntent::Delete(i),
            Some(Top::Sort) => {
                if yes {
                    self.selected = Some(0);
                    self.scroll = 0;
                    SpellIntent::Sort
                } else {
                    SpellIntent::Close
                }
            }
            Some(Top::Trade(i, _)) if yes => SpellIntent::BuyConfirmed(i),
            Some(Top::Trade(..)) => SpellIntent::Close,
            _ => SpellIntent::None,
        }
    }

    /// `input(code)` with the browser's key codes; `cast_key` is the player's CastSpell binding.
    pub fn key(&mut self, rows: &[SpellRow], code: &str, cast_key: bool) -> SpellIntent {
        match &self.top {
            Some(Top::Delete(_) | Top::Sort | Top::Trade(..)) => {
                return match code {
                    "KeyY" => self.answer(true),
                    "KeyN" | "Escape" => self.answer(false),
                    _ => SpellIntent::None,
                };
            }
            Some(Top::Note(_)) => {
                self.top = None;
                return SpellIntent::None;
            }
            None => {}
        }
        if code == "Escape" || cast_key || code == "KeyE" {
            return SpellIntent::Close;
        }
        let len = rows.len();
        match code {
            "ArrowUp" => self.select_previous(),
            "ArrowDown" => self.select_next(len),
            "Enter" | "NumpadEnter" if !self.buy_mode => {
                return self.selected.map_or(SpellIntent::None, SpellIntent::Use);
            }
            "KeyB" if self.buy_mode => return self.selected.map_or(SpellIntent::None, SpellIntent::Buy),
            "KeyL" if !self.buy_mode => self.delete_button(rows),
            "KeyU" if !self.buy_mode => return self.swap(len, -1),
            "KeyD" if !self.buy_mode => return self.swap(len, 1),
            "KeyS" if !self.buy_mode => self.top = Some(Top::Sort),
            _ => {}
        }
        SpellIntent::None
    }

    /// `wheel(dir)`.
    pub fn wheel(&mut self, len: usize, dir: f64) {
        if dir == 0.0 || self.top.is_some() {
            return;
        }
        self.scroll = (self.scroll as i64 + dir.signum() as i64).max(0) as usize;
        self.clamp(len);
    }

    /// `hover(vx, vy)`: the row under the pointer takes the hover colour.
    pub fn hover(&mut self, len: usize, vx: f64, vy: f64) {
        let (x, y) = (vx - PANEL_X, vy - PANEL_Y);
        self.highlighted = None;
        if self.top.is_some() || !in_rect(rects::LIST, x, y) {
            return;
        }
        let i = self.scroll as i64 + ((y - rects::LIST[1]) / self.row_h).floor() as i64;
        self.highlighted = (i >= 0 && (i as usize) < len).then_some(i as usize);
    }

    /// `click(vx, vy)` in virtual pixels at time `now` seconds (two row clicks within 0.3 s use or buy).
    pub fn click(&mut self, rows: &[SpellRow], vx: f64, vy: f64, now: f64) -> SpellIntent {
        let len = rows.len();
        match &self.top {
            Some(Top::Delete(_) | Top::Sort | Top::Trade(..)) => {
                return match self.boxed.as_ref().and_then(|b| message_box_hit(b, vx, vy)) {
                    Some(MbButton::Yes) => self.answer(true),
                    Some(MbButton::No) => self.answer(false),
                    _ => SpellIntent::None,
                };
            }
            Some(Top::Note(_)) => {
                self.top = None;
                return SpellIntent::None;
            }
            None => {}
        }
        if in_panel(rects::EXIT, vx, vy) {
            return SpellIntent::Close;
        }
        if in_panel(rects::UP_ARROW, vx, vy) {
            self.select_previous();
            return SpellIntent::None;
        }
        if in_panel(rects::DOWN_ARROW, vx, vy) {
            self.select_next(len);
            return SpellIntent::None;
        }
        if in_panel(rects::DELETE_OR_BUY, vx, vy) {
            if self.buy_mode {
                return self.selected.map_or(SpellIntent::None, SpellIntent::Buy);
            }
            self.delete_button(rows);
            return SpellIntent::None;
        }
        if !self.buy_mode {
            if in_panel(rects::UP, vx, vy) {
                return self.swap(len, -1);
            }
            if in_panel(rects::DOWN, vx, vy) {
                return self.swap(len, 1);
            }
            if in_panel(rects::SORT, vx, vy) {
                self.top = Some(Top::Sort);
                return SpellIntent::None;
            }
            if in_panel(rects::NAME, vx, vy) {
                return self.selected.map_or(SpellIntent::None, SpellIntent::Rename);
            }
            if in_panel(rects::SPELL_ICON, vx, vy) {
                return self.selected.map_or(SpellIntent::None, SpellIntent::PickIcon);
            }
        }
        for (slot, r) in rects::EFFECT.iter().enumerate() {
            if in_panel(*r, vx, vy) {
                let has = self.selected.and_then(|i| rows.get(i)).is_some_and(|row| !row.effects[slot].0.is_empty());
                return match (has, self.selected) {
                    (true, Some(i)) => SpellIntent::EffectInfo { i, slot },
                    _ => SpellIntent::None,
                };
            }
        }
        let (x, y) = (vx - PANEL_X, vy - PANEL_Y);
        if in_rect(rects::SCROLL_BAR, x, y) {
            let span = thumb_span(len, self.scroll);
            let ly = y - rects::SCROLL_BAR[1];
            let (lo, hi) = span.map_or((0.0, 0.0), |(sy, sh)| (sy, sy + sh));
            let next = if ly < lo {
                self.scroll as i64 - ROWS_DISPLAYED as i64
            } else if ly > hi {
                self.scroll as i64 + ROWS_DISPLAYED as i64
            } else {
                self.scroll as i64
            };
            self.scroll = next.max(0) as usize;
            self.clamp(len);
            return SpellIntent::None;
        }
        if in_rect(rects::LIST, x, y) {
            let i = self.scroll as i64 + ((y - rects::LIST[1]) / self.row_h).floor() as i64;
            if i >= 0 && (i as usize) < len {
                let i = i as usize;
                let double = self.last_row_click.is_some_and(|t| now - t < DOUBLE_CLICK_S);
                self.selected = Some(i);
                self.last_row_click = Some(now);
                if double {
                    return if self.buy_mode { SpellIntent::Buy(i) } else { SpellIntent::Use(i) };
                }
            }
        }
        SpellIntent::None
    }

    /// The book, its rows, the selected spell's labels and icons, then any open box. `points` is
    /// (magicka, max magicka) in cast mode; `price` is (presented cost, gold) in buy mode.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        rows: &[SpellRow],
        art: Option<Art>,
        icons: SpellIcons,
        figures: (i64, i64),
        font: &Font,
        boxes: Option<&MsgBoxArt>,
        m: Metrics,
    ) {
        self.row_h = font.fnt.fixed_height as f64 + ROW_SPACING;
        let [_, _, mw, mh] = rects::MAIN;
        match art {
            Some(a) => draw_img_crop(out, a, m, [0.0, 0.0, a.w, a.h], [PANEL_X, PANEL_Y, mw, mh]),
            None => draw_rect(out, m, PANEL_X, PANEL_Y, mw, mh, [0.05, 0.04, 0.03, 0.95]),
        }
        let [lx, ly, _, _] = rects::LIST;
        for (r, i) in (self.scroll..rows.len()).take(ROWS_DISPLAYED).enumerate() {
            let row = &rows[i];
            let (sel, hot) = (self.selected == Some(i), self.highlighted == Some(i));
            let base = match (sel, hot) {
                (true, true) => HIGHLIGHT_SELECTED_TEXT_COLOR,
                (true, false) => SELECTED_TEXT_COLOR,
                (false, true) => HIGHLIGHT_TEXT_COLOR,
                (false, false) => DEFAULT_TEXT_COLOR,
            };
            let color = if row.dim { grey(base) } else { base };
            let text = format!("{} - {}", row.cost, row.name);
            let (x, y) = (PANEL_X + lx, PANEL_Y + ly + r as f64 * self.row_h);
            if sel {
                draw_text(out, font, &text, m.ox + x * m.s, m.oy + y * m.s, m.s, color);
            } else {
                shadow_text(out, font, &text, m, x, y, Label { color, ..Label::default() });
            }
        }
        let [bx, by, bw, bh] = rects::SCROLL_BAR;
        draw_thumb(out, m, [PANEL_X + bx, PANEL_Y + by, bw, bh], thumb_span(rows.len(), self.scroll));

        let alt = Label { shadow: ALT_SHADOW_1, ..Label::default() };
        let spell = self.selected.and_then(|i| rows.get(i));
        if let Some(s) = spell {
            shadow_text(out, font, &s.name, m, PANEL_X + rects::NAME[0], PANEL_Y + rects::NAME[1], alt);
        }
        if self.buy_mode {
            for (v, (x, y)) in [(figures.0, LABEL_COST), (figures.1, LABEL_GOLD)] {
                let (px, py) = (m.ox + (PANEL_X + x) * m.s, m.oy + (PANEL_Y + y) * m.s);
                draw_text(out, font, &v.to_string(), px, py, m.s, DEFAULT_TEXT_COLOR);
            }
        } else {
            let pts = format!("{}/{}", figures.0, figures.1);
            shadow_text(out, font, &pts, m, PANEL_X + LABEL_POINTS.0, PANEL_Y + LABEL_POINTS.1, alt);
        }
        if let Some(s) = spell {
            for ((r, icon), src) in [
                (rects::SPELL_ICON, icons.spell),
                (rects::TARGET_ICON, icons.target),
                (rects::ELEMENT_ICON, icons.element),
            ]
            .into_iter()
            .zip(icons.src)
            {
                let d = [PANEL_X + r[0], PANEL_Y + r[1], r[2], r[3]];
                draw_rect(out, m, d[0], d[1], d[2], d[3], [0.0, 0.0, 0.0, 1.0]);
                if let Some(a) = icon {
                    draw_img_crop(out, a, m, src.unwrap_or([0.0, 0.0, a.w, a.h]), d);
                }
            }
            for (slot, [ex, ey, ew, _]) in rects::EFFECT.iter().copied().enumerate() {
                let (g, sg) = &s.effects[slot];
                for (row, text) in [g, sg].into_iter().enumerate() {
                    if text.is_empty() {
                        continue;
                    }
                    let t: String = text.chars().take(EFFECT_LABEL_MAX_CHARS).collect();
                    let l = Label { center_in: Some(ew), ..alt };
                    shadow_text(out, font, &t, m, PANEL_X + ex, PANEL_Y + ey + EFFECT_LABEL_ROWS[row], l);
                }
            }
        }
        let (box_rows, yes_no): (Vec<String>, bool) = match &self.top {
            Some(Top::Delete(_)) => (vec!["Do you want to delete this spell?".into()], true),
            Some(Top::Sort) => (vec!["Do you want to sort spells?".into()], true),
            Some(Top::Trade(_, rows)) => (rows.clone(), true),
            Some(Top::Note(rows)) => (rows.clone(), false),
            None => (Vec::new(), false),
        };
        self.boxed = match (self.top.is_some(), boxes) {
            (true, Some(art)) => {
                let rows = box_rows.into_iter().map(BoxRow::centred).collect();
                let buttons: &[MbButton] = if yes_no { &[MbButton::Yes, MbButton::No] } else { &[] };
                let b = layout_message_box(font, rows, buttons);
                draw_message_box(out, art, m, font, &b, None, DEFAULT_HIGHLIGHT_COLOR);
                Some(b)
            }
            _ => None,
        };
    }
}

/// `thumbSpan` for the book's bar: `(y, h)` bar-local, none when the list fits.
pub fn thumb_span(len: usize, scroll: usize) -> Option<(f64, f64)> {
    if len <= ROWS_DISPLAYED {
        return None;
    }
    let bar = rects::SCROLL_BAR[3];
    let h = (bar * (ROWS_DISPLAYED as f64 / len as f64)).max(THUMB_MIN_H);
    Some((scroll as f64 * (bar - h) / (len - ROWS_DISPLAYED) as f64, h))
}
