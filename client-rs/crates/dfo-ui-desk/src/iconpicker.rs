//! The spell icon picker (`src/ui/spell/spellIconPickerWindow.js`, DFU's SpellIconPickerWindow): a black panel with a
//! white outline over a dimmed screen, the "Classic" header and the 69 classic icons twelve to a row. The pick is
//! whatever icon the pointer rests on; a click on an icon closes with it, a click on none does nothing, and Escape
//! closes with no pick (keep the old icon).

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img_crop, draw_rect, native_metrics};
use dfo_ui::spellbook::{spell_icon_rect, SPELL_ICON_COUNT};
use dfo_ui::text::{draw_text, Font};
use dfo_ui::Quads;
use dfo_ui_cards::scrollbar::VerticalScrollBar;
use dfo_ui_social::chargen_art::draw_dim;

pub const PANEL_SIZE: [f64; 2] = [274.0, 180.0];
pub const SCROLL_PANEL: [f64; 4] = [2.0, 2.0, 262.0, 176.0];
pub const SCROLLER: [f64; 4] = [265.0, 2.0, 8.0, 176.0];
pub const ICONS_PER_ROW: usize = 12;
pub const ICON_SIZE: f64 = 16.0;
pub const ICON_SPACING: f64 = 22.0;
/// TextManager's `classicIcons`.
pub const CLASSIC_ICONS_HEADER: &str = "Classic";

const SCROLL_PANEL_BG: [f64; 4] = [0.5, 0.5, 0.5, 0.2];
const PANEL_BG: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
const OUTLINE: [f64; 4] = [1.0; 4];

/// One laid-out item, scrolling-panel relative.
#[derive(Debug, Clone, PartialEq)]
pub enum PickerItem {
    Header { text: String, x: f64, y: f64 },
    Icon { index: i32, x: f64, y: f64 },
}

impl PickerItem {
    fn at(&self) -> (f64, f64) {
        match self {
            PickerItem::Header { x, y, .. } | PickerItem::Icon { x, y, .. } => (*x, *y),
        }
    }
}

/// `buildIconPickerLayout`: the header, then the grid; answers the items and ScrollSteps.
pub fn build_layout(icon_count: i32, header: &str) -> (Vec<PickerItem>, i64) {
    let (start_x, mut x, mut y) = (2.0, 2.0, 2.0);
    let mut items = vec![PickerItem::Header { text: header.into(), x, y: y + 4.0 }];
    y += ICON_SPACING;
    for index in 0..icon_count {
        items.push(PickerItem::Icon { index, x, y });
        x += ICON_SPACING;
        if (index as usize + 1).is_multiple_of(ICONS_PER_ROW) {
            (x, y) = (start_x, y + ICON_SPACING);
        }
    }
    (items, (y / ICON_SPACING).trunc() as i64 + 1)
}

/// `visibleIconPickerItems`: an item shows whole when its scrolled top-left point is inside the panel.
pub fn visible(items: &[PickerItem], scroll: i64) -> impl Iterator<Item = &PickerItem> {
    let [sx, sy, sw, sh] = SCROLL_PANEL;
    let dy = -(scroll as f64) * ICON_SPACING;
    items.iter().filter(move |it| {
        let (x, y) = it.at();
        x >= sx && x < sx + sw && y + dy >= sy && y + dy < sy + sh
    })
}

/// The panel's top-left on the 320x200 screen.
pub fn panel_origin() -> [f64; 2] {
    [(320.0 - PANEL_SIZE[0]) / 2.0, (200.0 - PANEL_SIZE[1]) / 2.0]
}

#[derive(Debug, Clone)]
pub struct SpellIconPicker {
    pub items: Vec<PickerItem>,
    pub scroll_steps: i64,
    pub display_units: i64,
    pub scroll: i64,
    pub bar: VerticalScrollBar,
    /// The icon under the pointer.
    pub selected: Option<i32>,
    pointer: Option<(f64, f64)>,
    /// `Some(pick)` once closed; the pick is `None` on Escape.
    pub closed: Option<Option<i32>>,
}

impl SpellIconPicker {
    pub fn new(header: &str) -> SpellIconPicker {
        let (items, scroll_steps) = build_layout(SPELL_ICON_COUNT, header);
        SpellIconPicker {
            items,
            scroll_steps,
            display_units: (SCROLL_PANEL[3] / ICON_SPACING).trunc() as i64,
            scroll: 0,
            bar: VerticalScrollBar::new(SCROLLER),
            selected: None,
            pointer: None,
            closed: None,
        }
    }

    fn sync(&mut self) {
        self.bar.reset(self.display_units, self.scroll_steps, self.scroll);
    }

    fn set_scroll(&mut self, v: i64) {
        self.scroll = v.clamp(0, (self.scroll_steps - self.display_units).max(0));
        self.update_selected();
    }

    pub fn reset_scroll(&mut self) {
        self.set_scroll(0);
    }

    /// `UpdateSelectedIcon`: every icon is tested at its scrolled rect, drawn or not; on none the pick is cleared.
    fn update_selected(&mut self) {
        let dy = -(self.scroll as f64) * ICON_SPACING;
        self.selected = self.pointer.and_then(|(px, py)| {
            self.items
                .iter()
                .rev()
                .filter_map(|it| match *it {
                    PickerItem::Icon { index, x, y } => Some((index, x, y + dy)),
                    PickerItem::Header { .. } => None,
                })
                .filter(|&(_, x, y)| px >= x && px < x + ICON_SIZE && py >= y && py < y + ICON_SIZE)
                .map(|h| h.0)
                .next()
        });
    }

    fn panel_point(vx: f64, vy: f64) -> Option<(f64, f64)> {
        let [px, py] = panel_origin();
        let [sx, sy, sw, sh] = SCROLL_PANEL;
        let (x, y) = (vx - px - sx, vy - py - sy);
        (x >= 0.0 && y >= 0.0 && x < sw && y < sh).then_some((x, y))
    }

    /// Pointer motion in virtual pixels with the left button state. A negative point is the host's off-panel
    /// sentinel: the drag skips that frame.
    pub fn hover(&mut self, vx: f64, vy: f64, held: bool) {
        let [_, py] = panel_origin();
        if vx >= 0.0 && vy >= 0.0 {
            self.sync();
            if self.bar.update(held, vy - py) {
                self.set_scroll(self.bar.scroll);
            }
        }
        self.pointer = Self::panel_point(vx, vy);
        self.update_selected();
    }

    pub fn release(&mut self) {
        self.bar.dragging = false;
    }

    pub fn wheel(&mut self, dir: f64) {
        if dir != 0.0 {
            self.set_scroll(self.scroll + dir.signum() as i64);
        }
    }

    /// A click: the bar takes its own presses; otherwise a click on an icon closes with it.
    pub fn click(&mut self, vx: f64, vy: f64) {
        let [px, py] = panel_origin();
        self.sync();
        if let Some(moved) = self.bar.press(vx - px, vy - py) {
            if moved {
                self.set_scroll(self.bar.scroll);
            }
            return;
        }
        self.pointer = Self::panel_point(vx, vy);
        self.update_selected();
        if let Some(i) = self.selected {
            self.close(Some(i));
        }
    }

    /// Escape cancels with no pick; every other key stops here.
    pub fn key(&mut self, code: &str) {
        if code == "Escape" {
            self.selected = None;
            self.close(None);
        }
    }

    fn close(&mut self, pick: Option<i32>) {
        if self.closed.is_none() {
            self.closed = Some(pick);
        }
    }

    /// Draws the picker; `icons` is ICON00I0.
    pub fn draw(&mut self, out: &mut Quads, font: Option<&Font>, icons: Option<Art>, width: f64, height: f64) {
        let m = native_metrics(width, height);
        draw_dim(out, m);
        let [px, py] = panel_origin();
        let [pw, ph] = PANEL_SIZE;
        let outline = |out: &mut Quads, [x, y, w, h]: [f64; 4]| {
            draw_rect(out, m, x - 1.0, y - 1.0, w + 2.0, 1.0, OUTLINE);
            draw_rect(out, m, x - 1.0, y + h, w + 2.0, 1.0, OUTLINE);
            draw_rect(out, m, x - 1.0, y, 1.0, h, OUTLINE);
            draw_rect(out, m, x + w, y, 1.0, h, OUTLINE);
        };
        outline(out, [px, py, pw, ph]);
        draw_rect(out, m, px, py, pw, ph, PANEL_BG);
        let [sx, sy, sw, sh] = SCROLL_PANEL;
        draw_rect(out, m, px + sx, py + sy, sw, sh, SCROLL_PANEL_BG);
        let dy = -(self.scroll as f64) * ICON_SPACING;
        for it in visible(&self.items, self.scroll) {
            match it {
                PickerItem::Header { text, x, y } => {
                    if let Some(f) = font {
                        let (tx, ty) = (m.ox + (px + sx + x) * m.s, m.oy + (py + sy + y + dy) * m.s);
                        draw_text(out, f, text, tx, ty, m.s, [1.0; 4]);
                    }
                }
                &PickerItem::Icon { index, x, y } => {
                    let dst = [px + sx + x, py + sy + y + dy, ICON_SIZE, ICON_SIZE];
                    if let Some((a, src)) = icons.and_then(|a| spell_icon_rect(a.w, index).map(|s| (a, s))) {
                        draw_img_crop(out, a, m, src, dst);
                    }
                    if self.selected == Some(index) {
                        outline(out, dst);
                    }
                }
            }
        }
        self.sync();
        let [cx, cy, cw, ch] = SCROLLER;
        let mut bar = self.bar.clone();
        bar.rect = [px + cx, py + cy, cw, ch];
        bar.draw(out, m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_is_dfus() {
        let (items, steps) = build_layout(69, CLASSIC_ICONS_HEADER);
        assert_eq!(items.len(), 70);
        assert_eq!(items[0], PickerItem::Header { text: "Classic".into(), x: 2.0, y: 6.0 });
        assert_eq!(items[13], PickerItem::Icon { index: 12, x: 2.0, y: 46.0 });
        // 69 icons end on row six (y 134): 134 / 22 = 6, plus one
        assert_eq!(steps, 7);
        assert_eq!(visible(&items, 0).count(), 70);
    }

    #[test]
    fn hover_picks_and_click_closes() {
        let mut p = SpellIconPicker::new(CLASSIC_ICONS_HEADER);
        let [px, py] = panel_origin();
        // icon 13: x 24, y 46, panel-relative; plus the panel (2,2)
        let (vx, vy) = (px + 2.0 + 25.0, py + 2.0 + 47.0);
        p.hover(vx, vy, false);
        assert_eq!(p.selected, Some(13));
        p.click(px + 2.0 + 20.0, py + 2.0 + 47.0); // the gap between icons
        assert_eq!(p.closed, None);
        p.click(vx, vy);
        assert_eq!(p.closed, Some(Some(13)));
        let mut q = SpellIconPicker::new(CLASSIC_ICONS_HEADER);
        q.wheel(1.0); // content fits: no scroll
        assert_eq!(q.scroll, 0);
        q.key("Escape");
        assert_eq!(q.closed, Some(None));
    }
}
