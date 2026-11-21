//! The item maker (`src/ui/item/itemMakerWindow.js`, DFU's DaggerfallItemMakerWindow): ITEM00I0 as a full 320x200
//! background, the four tabs on the right (the selected one cut from ITEM01I0's 81x36 strip), the two enchantment
//! lists, the four labels and the pack's item column.
//!
//! The window draws and hit-tests. What is listed, every refusal, both costs and the enchant itself are the host's
//! (the JS's src/systems/enchanting.js and src/systems/enchantmentCatalogue.js), read through [`ItemMakerState`]; a press answers a
//! [`MakerRequest`]. The pickers and the rename box are other windows the app opens on the request.

use dfo_ui::hud::Art;
use dfo_ui::inventory::{apply_scroll, draw_stack_label, scroller_hit, ItemCell, RailHit, CELL_MARGIN, CELL_W, CELL_X};
use dfo_ui::inventory::{LIST_SLOTS, SLOT_H};
use dfo_ui::msgbox::{draw_message_box, layout_message_box, BoxRow, MsgBoxArt, DEFAULT_HIGHLIGHT_COLOR};
use dfo_ui::native::{draw_backdrop, draw_img, draw_img_crop, draw_rect, native_metrics, Metrics, BLACK};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const BASE_IMG: &str = "ITEM00I0.IMG";
pub const TABS_IMG: &str = "ITEM01I0.IMG";

/// The four tabs, in the order their buttons stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MakerTab {
    #[default]
    WeaponsAndArmor,
    MagicItems,
    ClothingAndMisc,
    Ingredients,
}

pub const TAB_PAGES: [MakerTab; 4] =
    [MakerTab::WeaponsAndArmor, MakerTab::MagicItems, MakerTab::ClothingAndMisc, MakerTab::Ingredients];

/// `ITEM_RECTS`: screen-absolute, since ITEM00I0 fills the screen.
pub mod rects {
    pub const TABS: [[f64; 4]; 4] =
        [[175.0, 6.0, 81.0, 9.0], [175.0, 15.0, 81.0, 9.0], [175.0, 24.0, 81.0, 9.0], [175.0, 33.0, 81.0, 9.0]];
    pub const POWERS_BUTTON: [f64; 4] = [8.0, 183.0, 77.0, 10.0];
    pub const SIDE_EFFECTS_BUTTON: [f64; 4] = [106.0, 183.0, 77.0, 10.0];
    pub const EXIT: [f64; 4] = [202.0, 176.0, 39.0, 22.0];
    pub const ENCHANT: [f64; 4] = [200.0, 115.0, 43.0, 15.0];
    pub const SELECTED_ITEM: [f64; 4] = [196.0, 68.0, 50.0, 37.0];
    pub const NAME_ITEM: [f64; 4] = [4.0, 2.0, 157.0, 7.0];
    pub const POWERS_LIST: [f64; 4] = [10.0, 58.0, 75.0, 120.0];
    pub const SIDE_EFFECTS_LIST: [f64; 4] = [108.0, 58.0, 75.0, 120.0];
    pub const ITEM_LIST: [f64; 4] = [253.0, 49.0, 60.0, 148.0];
    /// `ITEM_LABELS`: item name, available gold, gold cost, enchantment cost.
    pub const LABELS: [[f64; 2]; 4] = [[52.0, 3.0], [71.0, 15.0], [64.0, 27.0], [98.0, 39.0]];
}

pub const ROW_H_PLAIN: f64 = 7.0;
pub const ROW_H_SECONDARY: f64 = 12.0;
pub const ROW_GAP: f64 = 5.0;
pub const ROW_START_Y: f64 = 2.0;
pub const ROWS_VISIBLE: usize = 7;
pub const ENCH_SCROLLER_W: f64 = 4.0;
pub const ENCH_SCROLLER_STEP: f64 = 8.0;
pub const SECONDARY_INDENT: &str = "  ";
/// DaggerfallForcedEnchantmentTextColor: a row a bound soul forced, or one the piece keeps.
pub const FORCED_TEXT_COLOR: [f64; 4] = [186.0 / 255.0, 207.0 / 255.0, 125.0 / 255.0, 1.0];
const SCROLLER_COLOR: [f64; 4] = [0.53, 0.53, 0.53, 1.0];

/// One enchantment row as the host words it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EnchantRow {
    pub name: String,
    /// The effect takes a parameter: the row is twelve tall, whether or not one is shown.
    pub has_params: bool,
    /// The parameter's name, drawn indented under the name.
    pub secondary: Option<String>,
    /// Forced by a bound soul or kept by the piece: drawn in the forced colour, never removable.
    pub forced: bool,
}

/// The four labels; empty strings draw nothing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MakerLabels {
    pub item_name: String,
    pub available_gold: String,
    pub gold_cost: String,
    pub enchantment_cost: String,
}

/// What the maker shows (the host filters, prices and words it).
pub trait ItemMakerState {
    /// The pack's items on `tab` (the JS's itemMakerFilter is the host's).
    fn items(&self, tab: MakerTab) -> Vec<ItemCell>;
    /// The piece being worked on, in the well.
    fn selected(&self) -> Option<ItemCell>;
    /// The two lists as shown: the piece's kept rows first, then the player's.
    fn powers(&self) -> Vec<EnchantRow>;
    fn side_effects(&self) -> Vec<EnchantRow>;
    fn labels(&self) -> MakerLabels;
    /// itemMakerWindow.js `_openPicker`: the refusal line, else the primary list's rows `(effect, name)`.
    fn primary_list(&self, _powers: bool) -> Result<Vec<(String, String)>, String> {
        Ok(Vec::new())
    }
    /// `_pickPrimary`: `(true, [the one param])` to add straight, `(false, rows)` for the secondary picker's
    /// `(param, label)` rows, `None` for nothing.
    fn secondary(&self, _powers: bool, _kind: &str) -> Option<(bool, Vec<(f64, String)>)> {
        None
    }
    /// `_openRename`: the refusal line (a Gilded piece), else the box's seed.
    fn rename_seed(&self) -> Result<String, String> {
        Ok(String::new())
    }
}

/// A press, for the host. Every one plays ButtonClick except the item rail's arrows (their own click).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MakerRequest {
    Close,
    Tab(MakerTab),
    /// The item at this index of the tab's list.
    SelectItem(usize),
    Deselect,
    /// Open the rename box (DaggerfallInputMessageBox, 31 characters).
    Rename,
    /// Open the primary picker: `true` powers, `false` side effects.
    Picker(bool),
    Enchant,
    /// Take a row off: the list (`true` powers) and its index in the shown list.
    Remove(bool, usize),
    /// The item rail moved (the scroller's arrow click).
    Scrolled,
    /// Consumed, nothing to do.
    None,
}

/// `rowLayout`: each row's `(y, h)` from the list's top, through the scroll.
pub fn row_layout(rows: &[EnchantRow], scroll_px: f64) -> Vec<(f64, f64)> {
    let mut y = ROW_START_Y - scroll_px;
    rows.iter()
        .map(|r| {
            let h = if r.has_params { ROW_H_SECONDARY } else { ROW_H_PLAIN };
            let at = (y, h);
            y += h + ROW_GAP;
            at
        })
        .collect()
}

/// `enchContentH`: the scroller's total units.
pub fn content_h(rows: &[EnchantRow]) -> f64 {
    row_layout(rows, 0.0).iter().fold(0.0, |a, (y, h)| f64::max(a, y + h + ROW_GAP))
}

fn in_rect([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

pub struct ItemMakerArt {
    pub base: Art,
    pub tabs: Art,
    /// SPOP.RCI and BUTTONS.RCI, for the click-anywhere notice.
    pub boxes: Option<MsgBoxArt>,
}

/// The window's own state: the tab, the scrolls, the cursor and the notice the host last said.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemMakerWindow {
    pub tab: MakerTab,
    pub scroll: usize,
    pub powers_scroll: f64,
    pub side_effects_scroll: f64,
    pub mouse: (f64, f64),
    /// A notice box (a refusal, the enchant's words); any press clears it.
    pub notice: Option<String>,
}

impl ItemMakerWindow {
    pub fn say(&mut self, text: impl Into<String>) {
        self.notice = Some(text.into());
    }

    /// Selecting a piece starts the lists' scroll over (the host clears both lists).
    pub fn selected_changed(&mut self) {
        self.powers_scroll = 0.0;
        self.side_effects_scroll = 0.0;
    }

    pub fn hover(&mut self, vx: f64, vy: f64) {
        self.mouse = (vx, vy);
    }

    /// The wheel over a list past seven rows steps it 8 pixels, clamped to its content.
    pub fn wheel(&mut self, s: &dyn ItemMakerState, dir: i32) {
        if dir == 0 {
            return;
        }
        let (vx, vy) = self.mouse;
        for (rect, list, scroll) in [
            (rects::POWERS_LIST, s.powers(), &mut self.powers_scroll),
            (rects::SIDE_EFFECTS_LIST, s.side_effects(), &mut self.side_effects_scroll),
        ] {
            if !in_rect(rect, vx, vy) {
                continue;
            }
            if list.len() <= ROWS_VISIBLE {
                return;
            }
            let max = (content_h(&list) - rect[3]).max(0.0);
            *scroll = (*scroll + dir.signum() as f64 * ENCH_SCROLLER_STEP).clamp(0.0, max);
            return;
        }
    }

    /// A key: any key clears a notice; Escape and E close.
    pub fn key(&mut self, code: &str) -> Option<MakerRequest> {
        if self.notice.take().is_some() {
            return Some(MakerRequest::None);
        }
        matches!(code, "Escape" | "KeyE").then_some(MakerRequest::Close)
    }

    /// A press at virtual `(vx, vy)`: the background is the whole screen, so every press is taken.
    pub fn click(&mut self, s: &dyn ItemMakerState, vx: f64, vy: f64) -> MakerRequest {
        if self.notice.take().is_some() {
            return MakerRequest::None;
        }
        if in_rect(rects::EXIT, vx, vy) {
            return MakerRequest::Close;
        }
        if let Some(i) = rects::TABS.iter().position(|&r| in_rect(r, vx, vy)) {
            self.tab = TAB_PAGES[i];
            self.scroll = 0;
            return MakerRequest::Tab(self.tab);
        }
        if in_rect(rects::POWERS_BUTTON, vx, vy) {
            return MakerRequest::Picker(true);
        }
        if in_rect(rects::SIDE_EFFECTS_BUTTON, vx, vy) {
            return MakerRequest::Picker(false);
        }
        if in_rect(rects::ENCHANT, vx, vy) {
            return MakerRequest::Enchant;
        }
        if in_rect(rects::SELECTED_ITEM, vx, vy) {
            return if s.selected().is_some() { MakerRequest::Deselect } else { MakerRequest::None };
        }
        if in_rect(rects::NAME_ITEM, vx, vy) {
            return MakerRequest::Rename;
        }
        for (powers, rect, list, scroll) in [
            (true, rects::POWERS_LIST, s.powers(), self.powers_scroll),
            (false, rects::SIDE_EFFECTS_LIST, s.side_effects(), self.side_effects_scroll),
        ] {
            if !in_rect(rect, vx, vy) {
                continue;
            }
            let hit = row_layout(&list, scroll).iter().position(|&(y, h)| vy >= rect[1] + y && vy < rect[1] + y + h);
            // a forced child comes off with its parent, and a kept row stays on the piece
            return match hit {
                Some(i) if !list[i].forced => MakerRequest::Remove(powers, i),
                _ => MakerRequest::None,
            };
        }
        let len = s.items(self.tab).len();
        let start = safe_scroll(self.scroll, len);
        match scroller_hit(rects::ITEM_LIST, vx, vy, start, len) {
            Some(RailHit::Slot(i)) if start + i < len => MakerRequest::SelectItem(start + i),
            Some(RailHit::Slot(_)) | Some(RailHit::Thumb) => MakerRequest::None,
            Some(hit) => {
                self.scroll = apply_scroll(self.scroll, hit, len);
                MakerRequest::Scrolled
            }
            None => MakerRequest::None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        out: &mut Quads,
        art: &ItemMakerArt,
        s: &dyn ItemMakerState,
        width: f64,
        height: f64,
        font: &Font,
        font4: &Font,
    ) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, BLACK);
        draw_img(out, art.base, m, 0.0, 0.0);
        let ti = TAB_PAGES.iter().position(|&t| t == self.tab).unwrap_or(0);
        draw_img_crop(out, art.tabs, m, [0.0, ti as f64 * 9.0, art.tabs.w, 9.0], rects::TABS[ti]);

        let l = s.labels();
        for (text, [x, y]) in
            [&l.item_name, &l.available_gold, &l.gold_cost, &l.enchantment_cost].into_iter().zip(rects::LABELS)
        {
            shadow_text(out, font, text, m, x, y, Label::default());
        }

        for (rect, list, scroll) in [
            (rects::POWERS_LIST, s.powers(), self.powers_scroll),
            (rects::SIDE_EFFECTS_LIST, s.side_effects(), self.side_effects_scroll),
        ] {
            for (r, (y, h)) in list.iter().zip(row_layout(&list, scroll)) {
                if y + h <= 0.0 || y >= rect[3] {
                    continue;
                }
                let lab =
                    if r.forced { Label { color: FORCED_TEXT_COLOR, ..Label::default() } } else { Label::default() };
                shadow_text(out, font, &r.name, m, rect[0], rect[1] + y + 2.0, lab);
                if let Some(sec) = r.secondary.as_ref().filter(|_| r.has_params) {
                    shadow_text(out, font, &format!("{SECONDARY_INDENT}{sec}"), m, rect[0], rect[1] + y + 8.0, lab);
                }
            }
            if list.len() > ROWS_VISIBLE {
                let total = content_h(&list);
                let th = (rect[3] * (rect[3] / total)).max(4.0);
                let ty = scroll * (rect[3] - th) / (total - rect[3]).max(1.0);
                draw_rect(
                    out,
                    m,
                    rect[0] + rect[2] - ENCH_SCROLLER_W,
                    rect[1] + ty,
                    ENCH_SCROLLER_W,
                    th,
                    SCROLLER_COLOR,
                );
            }
        }

        let items = s.items(self.tab);
        let start = safe_scroll(self.scroll, items.len());
        for (slot, it) in items.iter().skip(start).take(LIST_SLOTS).enumerate() {
            draw_cell(out, m, rects::ITEM_LIST, slot, it);
            draw_stack_label(out, m, font4, rects::ITEM_LIST, slot, it.stack);
        }
        if let Some(sel) = s.selected() {
            let [sx, sy, ..] = rects::SELECTED_ITEM;
            draw_cell(out, m, [sx - CELL_X, sy, 0.0, 0.0], 0, &sel);
        }

        if let (Some(text), Some(boxes)) = (&self.notice, &art.boxes) {
            let b = layout_message_box(font, vec![BoxRow::centred(text.clone())], &[]);
            draw_message_box(out, boxes, m, font, &b, None, DEFAULT_HIGHLIGHT_COLOR);
        }
        m
    }
}

/// `safeScrollIndex`: a scroll past a shrunk list's end comes back to show its last rows.
fn safe_scroll(scroll: usize, len: usize) -> usize {
    if scroll > 0 && scroll >= len {
        len.saturating_sub(LIST_SLOTS)
    } else {
        scroll
    }
}

/// One scroller cell: its tint, then the icon fitted inside the margin, never scaled up, centred.
pub(crate) fn draw_cell(out: &mut Quads, m: Metrics, rect: [f64; 4], slot: usize, it: &ItemCell) {
    let (cx, cy) = (rect[0] + CELL_X, rect[1] + slot as f64 * SLOT_H);
    if let Some(c) = it.background {
        draw_rect(out, m, cx, cy, CELL_W, SLOT_H, c);
    }
    let Some(a) = it.icon.filter(|a| a.w > 0.0 && a.h > 0.0) else { return };
    let fit = 1f64.min((CELL_W - CELL_MARGIN * 2.0) / a.w).min((SLOT_H - CELL_MARGIN * 2.0) / a.h);
    let (w, h) = (a.w * fit, a.h * fit);
    draw_img_crop(out, a, m, [0.0, 0.0, a.w, a.h], [cx + (CELL_W - w) / 2.0, cy + (SLOT_H - h) / 2.0, w, h]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(params: bool) -> EnchantRow {
        EnchantRow { name: "x".into(), has_params: params, ..EnchantRow::default() }
    }

    struct S(Vec<EnchantRow>, usize);
    impl ItemMakerState for S {
        fn items(&self, _: MakerTab) -> Vec<ItemCell> {
            vec![ItemCell::default(); self.1]
        }
        fn selected(&self) -> Option<ItemCell> {
            None
        }
        fn powers(&self) -> Vec<EnchantRow> {
            self.0.clone()
        }
        fn side_effects(&self) -> Vec<EnchantRow> {
            Vec::new()
        }
        fn labels(&self) -> MakerLabels {
            MakerLabels::default()
        }
    }

    #[test]
    fn rows_stride_by_their_own_height() {
        // rowLayout: 2, then 2+12+5, then +7+5
        let l = row_layout(&[row(true), row(false), row(false)], 0.0);
        assert_eq!(l, vec![(2.0, 12.0), (19.0, 7.0), (31.0, 7.0)]);
        assert_eq!(content_h(&[row(true), row(false), row(false)]), 43.0);
        assert_eq!(row_layout(&[row(false)], 8.0), vec![(-6.0, 7.0)]);
    }

    #[test]
    fn presses_map_to_requests() {
        let s = S(vec![row(false), EnchantRow { forced: true, ..row(false) }], 6);
        let mut w = ItemMakerWindow::default();
        assert_eq!(w.click(&s, 210.0, 180.0), MakerRequest::Close);
        assert_eq!(w.click(&s, 180.0, 26.0), MakerRequest::Tab(MakerTab::ClothingAndMisc));
        assert_eq!(w.click(&s, 20.0, 185.0), MakerRequest::Picker(true));
        assert_eq!(w.click(&s, 120.0, 185.0), MakerRequest::Picker(false));
        // the first row (58+2 .. 58+9) comes off; the forced second (58+14 ..) does not
        assert_eq!(w.click(&s, 20.0, 61.0), MakerRequest::Remove(true, 0));
        assert_eq!(w.click(&s, 20.0, 73.0), MakerRequest::None);
        // the item column: slot 1 (49+38 ..), and the down arrow moves the rail
        assert_eq!(w.click(&s, 270.0, 49.0 + 40.0), MakerRequest::SelectItem(1));
        assert_eq!(w.click(&s, 255.0, 49.0 + 137.0), MakerRequest::Scrolled);
        assert_eq!(w.scroll, 1);
        w.say("No.");
        assert_eq!(w.click(&s, 210.0, 180.0), MakerRequest::None);
        assert!(w.notice.is_none());
    }

    #[test]
    fn the_wheel_steps_only_a_long_list() {
        let mut w = ItemMakerWindow::default();
        w.hover(20.0, 70.0);
        w.wheel(&S(vec![row(false); 7], 0), 1);
        assert_eq!(w.powers_scroll, 0.0);
        let long = S(vec![row(true); 12], 0);
        w.wheel(&long, 1);
        assert_eq!(w.powers_scroll, 8.0);
        for _ in 0..20 {
            w.wheel(&long, 1);
        }
        // twelve rows: 2 + 12 * 17 = 206 tall, so the list stops 86 down
        assert_eq!(w.powers_scroll, 86.0);
    }
}
