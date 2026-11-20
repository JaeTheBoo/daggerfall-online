//! The classic inventory screen, ported from `src/ui/native/nativeInventory.js` (DFU's DaggerfallInventoryWindow)
//! and the list scroller of `src/ui/item/itemScroller.js`: INVE00I0 with INVE01I0's selected tab and mode drawn back
//! over it, the two target-icon panels, the paper doll at (49, 13) with its seven armour labels, the twelve accessory
//! buttons, the two four-row item lists with their arrows (INVE06I0/INVE07I0) and thumb, and the item info panel
//! (a cut-out of ITEM00I0 with its 0.43-scale text).
//!
//! The window holds only what is on screen: the tab, the action mode and the two scroll indices. The items, their
//! icons, the doll and the panel's rows come through [`InventoryState`]; equipping, using, dropping and the boxes are
//! the caller's, answered as [`InvIntent`]s. Departures: no hover tooltip, thumb drag, wheel, Shift/middle-click
//! shortcuts or rebindable hotkeys (Escape and Enter close; N and P scroll, as the JS's fixed codes).

use crate::hud::Art;
use crate::menu::in_rect;
use crate::native::{
    draw_backdrop, draw_img, draw_img_crop, draw_img_sub, draw_rect, native_metrics, Metrics, DEFAULT_TEXT_COLOR,
    SCREEN_DIM,
};
use crate::text::{draw_text, measure_text, shadow_text, Font, Label};
use crate::{Quad, Quads, TexId, FULL_UV, WHITE};

pub const BASE_IMG: &str = "INVE00I0.IMG";
pub const SELECTED_IMG: &str = "INVE01I0.IMG";
pub const INFO_IMG: &str = "ITEM00I0.IMG";
pub const ARROWS_GREEN_IMG: &str = "INVE06I0.IMG";
pub const ARROWS_RED_IMG: &str = "INVE07I0.IMG";

/// `INV_RECTS`, virtual `[x, y, w, h]`.
pub mod rects {
    pub const TAB_RECTS: [[f64; 4]; 4] =
        [[0.0, 0.0, 92.0, 10.0], [93.0, 0.0, 69.0, 10.0], [163.0, 0.0, 91.0, 10.0], [255.0, 0.0, 65.0, 10.0]];
    pub const WAGON: [f64; 4] = [226.0, 14.0, 31.0, 14.0];
    pub const INFO: [f64; 4] = [226.0, 36.0, 31.0, 14.0];
    pub const EQUIP: [f64; 4] = [226.0, 58.0, 31.0, 14.0];
    pub const REMOVE: [f64; 4] = [226.0, 80.0, 31.0, 14.0];
    pub const USE: [f64; 4] = [226.0, 103.0, 31.0, 14.0];
    pub const GOLD: [f64; 4] = [226.0, 126.0, 31.0, 14.0];
    pub const PAPER_DOLL: [f64; 4] = [49.0, 13.0, 110.0, 184.0];
    pub const LOCAL_LIST: [f64; 4] = [163.0, 48.0, 59.0, 152.0];
    pub const REMOTE_LIST: [f64; 4] = [261.0, 48.0, 59.0, 152.0];
    pub const LOCAL_TARGET_ICON: [f64; 4] = [165.0, 12.0, 55.0, 34.0];
    pub const REMOTE_TARGET_ICON: [f64; 4] = [263.0, 12.0, 55.0, 34.0];
    pub const EXIT: [f64; 4] = [222.0, 178.0, 39.0, 22.0];
    pub const ITEM_INFO_PANEL: [f64; 4] = [223.0, 145.0, 37.0, 32.0];
    pub const INFO_CUTOUT: [f64; 4] = [196.0, 68.0, 50.0, 37.0];
}

/// The twelve accessory buttons (Amulet0..Crystal1): two columns at x 1 and 24, 21x20, from y 11 down by 31.
pub fn accessory_rect(i: usize) -> [f64; 4] {
    [if i.is_multiple_of(2) { 1.0 } else { 24.0 }, 11.0 + 31.0 * (i / 2) as f64, 21.0, 20.0]
}
pub const ACCESSORY_COUNT: usize = 12;
pub const ACCESSORY_MARGIN: f64 = 1.0;
/// PaperDoll.armourLabelPos, doll-relative: Head, RightArm, LeftArm, Chest, Hands, Legs, Feet.
pub const ARMOR_LABEL_POS: [[f64; 2]; 7] =
    [[70.0, 12.0], [20.0, 38.0], [86.0, 38.0], [12.0, 58.0], [6.0, 90.0], [18.0, 120.0], [22.0, 168.0]];
/// The item info panel label: x, TextScale, ExtraLeading.
pub const INFO_LABEL: [f64; 3] = [2.0, 0.43, 3.0];
pub const TARGET_ICON_LABEL_POS: [f64; 2] = [1.0, 2.0];
pub const TOOLTIP_TEXT_FG: [f64; 4] = [230.0 / 255.0, 230.0 / 255.0, 200.0 / 255.0, 1.0];

/// ItemListScroller's geometry, scroller-relative.
pub const LIST_SLOTS: usize = 4;
pub const CELL_X: f64 = 9.0;
pub const CELL_W: f64 = 50.0;
pub const SLOT_H: f64 = 38.0;
pub const ARROW_W: f64 = 9.0;
pub const ARROW_H: f64 = 16.0;
pub const DOWN_ARROW_Y: f64 = 136.0;
pub const CELL_MARGIN: f64 = 2.0;
pub const STACK_LABEL_COLOR: [f64; 4] = TOOLTIP_TEXT_FG;
pub const SCROLLBAR_Y: f64 = 18.0;
pub const SCROLLBAR_W: f64 = 6.0;
pub const SCROLLBAR_H: f64 = 117.0;
pub const THUMB_MIN_H: f64 = 10.0;
/// VScrollThumbTop/Body/Bottom, one grey a column.
pub const THUMB_ROWS: [[u8; 5]; 3] = [[77, 223, 223, 223, 223], [77, 186, 186, 186, 223], [77, 77, 77, 77, 77]];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Weapons,
    Magic,
    Clothing,
    Ingredients,
}
pub const TABS: [Tab; 4] = [Tab::Weapons, Tab::Magic, Tab::Clothing, Tab::Ingredients];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    Info,
    #[default]
    Equip,
    Remove,
    Use,
}

impl Mode {
    fn rect(self) -> [f64; 4] {
        match self {
            Mode::Info => rects::INFO,
            Mode::Equip => rects::EQUIP,
            Mode::Remove => rects::REMOVE,
            Mode::Use => rects::USE,
        }
    }
    /// `_rightMode`: a right press swaps equip and remove.
    fn right(self) -> Mode {
        match self {
            Mode::Equip => Mode::Remove,
            Mode::Remove => Mode::Equip,
            m => m,
        }
    }
}

/// One list cell: its icon (fitted, never scaled up), the background colour DFU paints first (quest, light, summoned,
/// or the rarity tint) and the stack count (drawn above 1).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ItemCell {
    pub icon: Option<Art>,
    pub background: Option<[f64; 4]>,
    pub stack: u32,
}

/// What the inventory shows.
pub trait InventoryState {
    /// The bag's items on `tab`, worn items already left out (`filterByTab`).
    fn local_items(&self, tab: Tab) -> Vec<ItemCell>;
    /// The remote pile: the loot target, the wagon or the dropped items.
    fn remote_items(&self) -> Vec<ItemCell>;
    fn using_wagon(&self) -> bool;
    fn doll(&self) -> Option<TexId>;
    /// The seven armour values, `(100 - av) / 5 + mod`, or none.
    fn armor_labels(&self) -> Option<[i32; 7]>;
    /// The worn accessory's icon, slot 0..12.
    fn accessory(&self, slot: usize) -> Option<Art>;
    /// A target-icon panel: its container picture and label (the carried weight, the pile's place).
    fn local_target(&self) -> (Option<Art>, String);
    fn remote_target(&self) -> (Option<Art>, String);
    /// The item info panel's rows; `None` when the setting turns the panel off.
    fn info_rows(&self) -> Option<Vec<String>>;
}

/// An inventory press, for the caller. Every button press plays ButtonClick, and so does Close from a key; the list
/// rail and thumb play nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvIntent {
    Close,
    /// The tab or mode changed (the caller clears the info panel on a tab change).
    Tab(Tab),
    Mode(Mode),
    Wagon,
    DropGold,
    /// A list item, by its index in the whole list, in the mode the press means.
    LocalItem(usize, Mode),
    RemoteItem(usize, Mode),
    Accessory(usize, Mode),
    /// A press on the paper doll, doll-relative pixels (the caller finds the slot: `slotAtPaperDoll`).
    Doll(i32, i32, Mode),
    /// The remote target icon: +1 left press, -1 right press (turn the pile or cycle the drop picture).
    RemoteIcon(i32),
    /// An arrow moved the list (ButtonClick).
    Scrolled,
    /// Consumed, nothing to do.
    None,
}

pub struct InventoryArt {
    pub base: Art,
    pub selected: Art,
    pub info: Option<Art>,
    /// `(green, red)` arrow strips.
    pub arrows: Option<(Art, Art)>,
    /// FONT0004, the stack labels.
    pub font4: Font,
}

/// A rail press's kind (`scrollerHit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailHit {
    Up,
    Down,
    PageUp,
    PageDown,
    Thumb,
    Slot(usize),
}

/// `scrollThumbSpan`: the thumb's `(y, h)` bar-local, none when the list fits.
pub fn thumb_span(scroll: usize, len: usize) -> Option<(f64, f64)> {
    if len <= LIST_SLOTS {
        return None;
    }
    let h = (SCROLLBAR_H * (LIST_SLOTS as f64 / len as f64)).max(THUMB_MIN_H);
    Some(((scroll as f64 * (SCROLLBAR_H - h)) / (len - LIST_SLOTS) as f64, h))
}

/// `scrollerHit`: the rail pages off the thumb, never off its own middle.
pub fn scroller_hit(rect: [f64; 4], vx: f64, vy: f64, scroll: usize, len: usize) -> Option<RailHit> {
    if !in_rect(rect, vx, vy) {
        return None;
    }
    let (x, y) = (vx - rect[0], vy - rect[1]);
    if x >= CELL_X {
        return Some(RailHit::Slot((y / SLOT_H).floor() as usize));
    }
    Some(if y < ARROW_H {
        RailHit::Up
    } else if y >= DOWN_ARROW_Y {
        RailHit::Down
    } else {
        match thumb_span(scroll, len) {
            None => RailHit::PageDown,
            Some((ty, th)) => {
                let by = y - SCROLLBAR_Y;
                if by < ty {
                    RailHit::PageUp
                } else if by > ty + th {
                    RailHit::PageDown
                } else {
                    RailHit::Thumb
                }
            }
        }
    })
}

/// `applyScroll`: arrows one row, the rail a page, clamped to the list.
pub fn apply_scroll(current: usize, hit: RailHit, len: usize) -> usize {
    let max = len.saturating_sub(LIST_SLOTS) as i64;
    let d = match hit {
        RailHit::Up => -1,
        RailHit::Down => 1,
        RailHit::PageUp => -(LIST_SLOTS as i64),
        RailHit::PageDown => LIST_SLOTS as i64,
        _ => 0,
    };
    (current as i64 + d).clamp(0, max.max(0)) as usize
}

/// `arrowStates`: `(up_green, down_green)`; a list that fits shows both red.
pub fn arrow_states(index: usize, count: usize) -> (bool, bool) {
    if count <= LIST_SLOTS {
        return (false, false);
    }
    (index > 0, index + LIST_SLOTS < count)
}

/// DFU's delayScrollUp: an index past the end of a shrunk list comes back to show its last row.
pub(crate) fn clamp_scroll(scroll: usize, len: usize) -> usize {
    if scroll > 0 && scroll >= len {
        len.saturating_sub(LIST_SLOTS)
    } else {
        scroll
    }
}

#[derive(Default)]
pub struct InventoryWindow {
    pub tab: Tab,
    pub mode: Mode,
    pub scroll: usize,
    pub remote_scroll: usize,
}

impl InventoryWindow {
    pub fn key(&mut self, s: &dyn InventoryState, code: &str) -> InvIntent {
        match code {
            "Escape" | "Enter" => InvIntent::Close,
            "KeyN" => {
                self.scroll = apply_scroll(self.scroll, RailHit::Down, s.local_items(self.tab).len());
                InvIntent::None
            }
            "KeyP" => {
                self.scroll = apply_scroll(self.scroll, RailHit::Up, s.local_items(self.tab).len());
                InvIntent::None
            }
            _ => InvIntent::None,
        }
    }

    /// A press at virtual `(vx, vy)`; `right` for the right button.
    pub fn click(&mut self, s: &dyn InventoryState, vx: f64, vy: f64, right: bool) -> InvIntent {
        use rects::*;
        if in_rect(REMOTE_TARGET_ICON, vx, vy) {
            return InvIntent::RemoteIcon(if right { -1 } else { 1 });
        }
        if !right {
            if in_rect(EXIT, vx, vy) {
                return InvIntent::Close;
            }
            if let Some(i) = TAB_RECTS.iter().position(|r| in_rect(*r, vx, vy)) {
                self.tab = TABS[i];
                self.scroll = 0;
                return InvIntent::Tab(self.tab);
            }
            if in_rect(WAGON, vx, vy) {
                return InvIntent::Wagon;
            }
            for m in [Mode::Info, Mode::Equip, Mode::Remove, Mode::Use] {
                if in_rect(m.rect(), vx, vy) {
                    self.mode = m;
                    return InvIntent::Mode(m);
                }
            }
            if in_rect(GOLD, vx, vy) {
                return InvIntent::DropGold;
            }
        }
        let mode = if right { self.mode.right() } else { self.mode };
        if let Some(i) = (0..ACCESSORY_COUNT).find(|&i| in_rect(accessory_rect(i), vx, vy)) {
            return InvIntent::Accessory(i, mode);
        }
        if in_rect(PAPER_DOLL, vx, vy) {
            return InvIntent::Doll((vx - PAPER_DOLL[0]).floor() as i32, (vy - PAPER_DOLL[1]).floor() as i32, mode);
        }
        // `_pick` clamps before it indexes: a press after the list shrank, before the next draw
        let (local, remote) = (s.local_items(self.tab).len(), s.remote_items().len());
        self.scroll = clamp_scroll(self.scroll, local);
        self.remote_scroll = clamp_scroll(self.remote_scroll, remote);
        if let Some(h) = scroller_hit(LOCAL_LIST, vx, vy, self.scroll, local) {
            return self.rail(h, false, local, mode, right);
        }
        if let Some(h) = scroller_hit(REMOTE_LIST, vx, vy, self.remote_scroll, remote) {
            return self.rail(h, true, remote, mode, right);
        }
        InvIntent::None
    }

    fn rail(&mut self, h: RailHit, remote: bool, len: usize, mode: Mode, right: bool) -> InvIntent {
        let scroll = if remote { &mut self.remote_scroll } else { &mut self.scroll };
        match h {
            RailHit::Slot(slot) => {
                let index = *scroll + slot;
                if index >= len {
                    InvIntent::None
                } else if remote {
                    InvIntent::RemoteItem(index, mode)
                } else {
                    InvIntent::LocalItem(index, mode)
                }
            }
            RailHit::Thumb => InvIntent::None,
            _ if right => InvIntent::None,
            _ => {
                *scroll = apply_scroll(*scroll, h, len);
                if matches!(h, RailHit::Up | RailHit::Down) {
                    InvIntent::Scrolled
                } else {
                    InvIntent::None
                }
            }
        }
    }

    pub fn draw(
        &mut self,
        out: &mut Quads,
        art: &InventoryArt,
        s: &dyn InventoryState,
        width: f64,
        height: f64,
        font: &Font,
    ) {
        use rects::*;
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        draw_img(out, art.base, m, 0.0, 0.0);
        draw_img_sub(out, art.selected, m, TAB_RECTS[TABS.iter().position(|t| *t == self.tab).unwrap_or(0)]);
        draw_img_sub(out, art.selected, m, self.mode.rect());
        if s.using_wagon() {
            draw_img_sub(out, art.selected, m, WAGON);
        }
        for (rect, (icon, label)) in [(LOCAL_TARGET_ICON, s.local_target()), (REMOTE_TARGET_ICON, s.remote_target())] {
            draw_target_icon(out, m, font, rect, icon, &label);
        }
        if let Some(tex) = s.doll() {
            let [x, y, w, h] = PAPER_DOLL;
            out.push(Quad {
                tex: Some(tex),
                x: m.ox + x * m.s,
                y: m.oy + y * m.s,
                w: w * m.s,
                h: h * m.s,
                uv: FULL_UV,
                color: WHITE,
            });
        }
        if let Some(av) = s.armor_labels() {
            for (i, [lx, ly]) in ARMOR_LABEL_POS.iter().enumerate() {
                shadow_text(out, font, &av[i].to_string(), m, PAPER_DOLL[0] + lx, PAPER_DOLL[1] + ly, Label::default());
            }
        }
        for slot in 0..ACCESSORY_COUNT {
            if let Some(icon) = s.accessory(slot) {
                fit_icon(out, m, icon, accessory_rect(slot), ACCESSORY_MARGIN);
            }
        }
        let local = s.local_items(self.tab);
        let remote = s.remote_items();
        self.scroll = clamp_scroll(self.scroll, local.len());
        self.remote_scroll = clamp_scroll(self.remote_scroll, remote.len());
        for (rect, scroll, items) in [(LOCAL_LIST, self.scroll, &local), (REMOTE_LIST, self.remote_scroll, &remote)] {
            draw_list(out, m, art, rect, scroll, items);
        }
        if let (Some(info), Some(rows)) = (art.info, s.info_rows()) {
            draw_img_crop(out, info, m, INFO_CUTOUT, ITEM_INFO_PANEL);
            let [px, py, _, ph] = ITEM_INFO_PANEL;
            let [lx, scale, lead] = INFO_LABEL;
            let line_h = font.fnt.fixed_height as f64 * scale + lead;
            let top = py + ((ph - rows.len() as f64 * line_h) / 2.0).max(0.0);
            for (i, r) in rows.iter().enumerate() {
                let (x, y) = (m.ox + (px + lx) * m.s, m.oy + (top + i as f64 * line_h) * m.s);
                draw_text(out, font, r, x, y, m.s * scale, DEFAULT_TEXT_COLOR);
            }
        }
    }
}

/// One four-row list: its cells, the two arrows and the thumb (the shared item scroller).
pub(crate) fn draw_list(
    out: &mut Quads,
    m: Metrics,
    art: &InventoryArt,
    rect: [f64; 4],
    scroll: usize,
    items: &[ItemCell],
) {
    for (slot, it) in items.iter().skip(scroll).take(LIST_SLOTS).enumerate() {
        draw_cell(out, m, &art.font4, rect, slot, it);
    }
    if let Some((green, red)) = art.arrows {
        let (up, down) = arrow_states(scroll, items.len());
        let pick = |g: bool| if g { green } else { red };
        draw_img_crop(out, pick(up), m, [0.0, 0.0, ARROW_W, ARROW_H], [rect[0], rect[1], ARROW_W, ARROW_H]);
        let src = [0.0, DOWN_ARROW_Y, ARROW_W, ARROW_H];
        draw_img_crop(out, pick(down), m, src, [rect[0], rect[1] + DOWN_ARROW_Y, ARROW_W, ARROW_H]);
    }
    draw_thumb(
        out,
        m,
        [rect[0] + 1.0, rect[1] + SCROLLBAR_Y, SCROLLBAR_W, SCROLLBAR_H],
        thumb_span(scroll, items.len()),
    );
}

/// `drawTargetIconPanel`: the container picture fitted (up or down) and centred, then the label.
pub fn draw_target_icon(out: &mut Quads, m: Metrics, font: &Font, rect: [f64; 4], icon: Option<Art>, label: &str) {
    let [rx, ry, rw, rh] = rect;
    if let Some(a) = icon.filter(|a| a.w > 0.0 && a.h > 0.0) {
        let fit = (rw / a.w).min(rh / a.h);
        let (w, h) = (a.w * fit, a.h * fit);
        draw_img_crop(out, a, m, [0.0, 0.0, a.w, a.h], [rx + (rw - w) / 2.0, ry + (rh - h) / 2.0, w, h]);
    }
    if !label.is_empty() {
        let l = Label { color: TOOLTIP_TEXT_FG, ..Label::default() };
        shadow_text(out, font, label, m, rx + TARGET_ICON_LABEL_POS[0], ry + TARGET_ICON_LABEL_POS[1], l);
    }
}

/// An icon fitted inside `rect` less its margin, never scaled up, centred. Item records are uploaded top row first
/// here, so the JS's V flip (GL rows bottom-up) is not needed.
fn fit_icon(out: &mut Quads, m: Metrics, a: Art, rect: [f64; 4], margin: f64) {
    if a.w <= 0.0 || a.h <= 0.0 {
        return;
    }
    let [rx, ry, rw, rh] = rect;
    let fit = 1f64.min((rw - margin * 2.0) / a.w).min((rh - margin * 2.0) / a.h);
    let (w, h) = (a.w * fit, a.h * fit);
    draw_img_crop(out, a, m, [0.0, 0.0, a.w, a.h], [rx + (rw - w) / 2.0, ry + (rh - h) / 2.0, w, h]);
}

/// One list cell: the background colour, the icon, the stack label (FONT0004, right/bottom inside the margin).
fn draw_cell(out: &mut Quads, m: Metrics, font4: &Font, rect: [f64; 4], slot: usize, it: &ItemCell) {
    let (cx, cy) = (rect[0] + CELL_X, rect[1] + slot as f64 * SLOT_H);
    if let Some(c) = it.background {
        draw_rect(out, m, cx, cy, CELL_W, SLOT_H, c);
    }
    if let Some(icon) = it.icon {
        fit_icon(out, m, icon, [cx, cy, CELL_W, SLOT_H], CELL_MARGIN);
    }
    draw_stack_label(out, m, font4, rect, slot, it.stack);
}

/// `drawStackLabel`: the count, only above 1, right/bottom inside the cell margin, no shadow.
pub fn draw_stack_label(out: &mut Quads, m: Metrics, font4: &Font, rect: [f64; 4], slot: usize, stack: u32) {
    if stack <= 1 {
        return;
    }
    let text = stack.to_string();
    let tw = measure_text(&font4.fnt, &text);
    let th = font4.fnt.fixed_height as f64;
    let x = rect[0] + CELL_X + CELL_W - CELL_MARGIN - tw;
    let y = rect[1] + slot as f64 * SLOT_H + SLOT_H - CELL_MARGIN - th;
    draw_text(out, font4, &text, m.ox + x * m.s, m.oy + y * m.s, m.s, STACK_LABEL_COLOR);
}

/// `drawScrollThumb`: the three grey strips, five columns, top and bottom one pixel each.
pub fn draw_thumb(out: &mut Quads, m: Metrics, rect: [f64; 4], span: Option<(f64, f64)>) {
    let Some((sy, sh)) = span else { return };
    let [rx, ry, rw, _] = rect;
    let top_y = (ry + sy).trunc();
    let body_y = top_y + 1.0;
    let body_h = (sh - 2.0).trunc();
    let col_w = rw / 5.0;
    for (row, y, h) in [(0, top_y, 1.0), (1, body_y, body_h), (2, body_y + body_h, 1.0)] {
        if h <= 0.0 {
            continue;
        }
        for (c, &g) in THUMB_ROWS[row].iter().enumerate() {
            let v = g as f64 / 255.0;
            draw_rect(out, m, rx + c as f64 * col_w, y, col_w, h, [v, v, v, 1.0]);
        }
    }
}
