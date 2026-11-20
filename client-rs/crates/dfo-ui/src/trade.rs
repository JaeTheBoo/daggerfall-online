//! The classic trade window, ported from `src/ui/native/nativeTrade.js` (DFU's DaggerfallTradeWindow): INVE00I0 with
//! the selected tab cut from INVE01I0, the mode's action panel (INVE08I0 buy, INVE10I0 sell, INVE12I0 repair,
//! INVE14I0 identify), SHOP00I0's cost strip with the cost and the gold, the two target icons and the two four-row
//! lists (the pack on the left, the shelf, the anvil or the counter on the right).
//!
//! The window keeps only the tab and the two scrolls. The lists, the cost, the gold and every price or decision come
//! from [`TradeState`]: a press answers a [`TradeIntent`] (stage a piece, the mode's action, clear, steal), the caller
//! decides, and any confirmation or refusal comes back as a [`ServiceBoxes`] chain. Departures: tooltips, the thumb
//! drag, the wheel and the how-many split box (a Field box the caller pushes).

use crate::hud::Art;
use crate::inventory::{
    apply_scroll, clamp_scroll, draw_list, draw_target_icon, rects as inv, scroller_hit, InventoryArt, ItemCell,
    RailHit, Tab, CELL_MARGIN, CELL_X, LIST_SLOTS, SLOT_H, TABS,
};
use crate::menu::in_rect;
use crate::msgbox::MsgBoxArt;
use crate::native::{draw_backdrop, draw_img, draw_img_sub, native_metrics, Metrics, SCREEN_DIM};
use crate::servicebox::{Answered, ServiceBoxes};
use crate::text::{shadow_text, Font, Label};
use crate::Quads;

/// WindowModes the shop windows open in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeMode {
    Buy,
    Sell,
    SellMagic,
    Repair,
    Identify,
}

impl TradeMode {
    /// `MODE_ACTION_ART`: the action panel picture.
    pub fn action_art(self) -> &'static str {
        match self {
            TradeMode::Buy => "INVE08I0.IMG",
            TradeMode::Sell | TradeMode::SellMagic => "INVE10I0.IMG",
            TradeMode::Repair => "INVE12I0.IMG",
            TradeMode::Identify => "INVE14I0.IMG",
        }
    }

    /// The mode action's DaggerfallShortcut default letter (TradeBuy B, TradeIdentify D, TradeRepair R, TradeSell L).
    fn action_key(self) -> &'static str {
        match self {
            TradeMode::Buy => "KeyB",
            TradeMode::Identify => "KeyD",
            TradeMode::Repair => "KeyR",
            TradeMode::Sell | TradeMode::SellMagic => "KeyL",
        }
    }
}

pub const COST_IMG: &str = "SHOP00I0.IMG";
/// `TRADE_RECTS`.
pub const COST_PANEL: [f64; 4] = [49.0, 13.0, 111.0, 9.0];
pub const ACTION_PANEL: [f64; 4] = [222.0, 10.0, 39.0, 190.0];
pub const EXIT: [f64; 4] = [222.0, 178.0, 39.0, 22.0];
pub const MODE_ACTION: [f64; 4] = [226.0, 134.0, 31.0, 14.0];
pub const CLEAR: [f64; 4] = [226.0, 156.0, 31.0, 14.0];
pub const STEAL: [f64; 4] = [226.0, 112.0, 31.0, 14.0];

/// `initialTradeTab`.
pub fn initial_tab(mode: TradeMode) -> Tab {
    if mode == TradeMode::Identify {
        Tab::Magic
    } else {
        Tab::Weapons
    }
}

/// What the trade shows, from the caller's trade rules.
pub trait TradeState {
    fn mode(&self) -> TradeMode;
    /// The pack on `tab` as the mode accepts it (the basket first when buying), staged pieces left out.
    fn local_items(&self, tab: Tab) -> Vec<ItemCell>;
    /// The shelf (buy), the pieces at the anvil (repair) or the staged pieces (sell, identify).
    fn remote_items(&self) -> Vec<ItemCell>;
    /// A remote row's repair status label (repair mode, not instant repairs).
    fn repair_label(&self, _index: usize) -> Option<String> {
        None
    }
    /// `tradeCost(...).cost`, the strip's left figure.
    fn cost(&self) -> i64;
    fn gold(&self) -> i64;
    fn local_target(&self) -> (Option<Art>, String);
    fn remote_target(&self) -> (Option<Art>, String);
}

/// A trade press. Every button plays ButtonClick; a list arrow plays its own arrow click (`Scrolled`).
#[derive(Debug, Clone, PartialEq)]
pub enum TradeIntent {
    None,
    Close,
    Tab(Tab),
    /// Buy, Sell, Repair or Identify the staged pieces: the caller prices them and asks.
    ModeAction,
    Clear,
    Steal,
    /// Stage (or unstage) a piece by its index in the whole list.
    PickLocal(usize),
    PickRemote(usize),
    Scrolled,
    Box(Answered),
}

pub struct TradeArt {
    pub inventory: InventoryArt,
    pub cost: Art,
    /// The mode's action panel.
    pub action: Option<Art>,
}

pub struct TradeWindow {
    pub tab: Tab,
    pub scroll: usize,
    pub remote_scroll: usize,
    /// The confirm or refusal standing over the window.
    pub boxes: ServiceBoxes,
}

fn tab_rect(t: Tab) -> [f64; 4] {
    inv::TAB_RECTS[TABS.iter().position(|x| *x == t).unwrap_or(0)]
}

impl TradeWindow {
    pub fn new(mode: TradeMode) -> Self {
        TradeWindow { tab: initial_tab(mode), scroll: 0, remote_scroll: 0, boxes: ServiceBoxes::default() }
    }

    fn set_tab(&mut self, t: Tab) -> TradeIntent {
        self.tab = t;
        self.scroll = 0;
        TradeIntent::Tab(t)
    }

    /// A key's down edge (`e.code`, with the character it typed for a field box).
    pub fn key_down(&mut self, s: &dyn TradeState, code: &str, typed: Option<char>) -> TradeIntent {
        if !self.boxes.done() {
            return self.boxes.key_down(code, typed).map_or(TradeIntent::None, TradeIntent::Box);
        }
        let mode = s.mode();
        match code {
            "Escape" | "KeyX" => return TradeIntent::Close,
            "Enter" => return TradeIntent::ModeAction,
            "KeyC" => return TradeIntent::Clear,
            "KeyT" if mode == TradeMode::Buy => return TradeIntent::Steal,
            _ => {}
        }
        // the tab pages' F1..F4 (InventoryWeapons..InventoryIngredients)
        let tab = match code {
            "F1" => Some(Tab::Weapons),
            "F2" => Some(Tab::Magic),
            "F3" => Some(Tab::Clothing),
            "F4" => Some(Tab::Ingredients),
            _ => None,
        };
        if let Some(t) = tab {
            return self.set_tab(t);
        }
        if code == mode.action_key() {
            return TradeIntent::ModeAction;
        }
        let remote = s.remote_items().len();
        match code {
            "Digit1" | "Digit2" | "Digit3" | "Digit4" => {
                let slot = (code.as_bytes()[5] - b'1') as usize;
                let i = self.remote_scroll + slot;
                if i < remote {
                    return TradeIntent::PickRemote(i);
                }
            }
            "KeyN" => self.remote_scroll = apply_scroll(self.remote_scroll, RailHit::Down, remote),
            "KeyP" => self.remote_scroll = apply_scroll(self.remote_scroll, RailHit::Up, remote),
            _ => {}
        }
        TradeIntent::None
    }

    /// A press at virtual `(vx, vy)`.
    pub fn click(&mut self, s: &dyn TradeState, vx: f64, vy: f64) -> TradeIntent {
        if !self.boxes.done() {
            return self.boxes.click(vx, vy).map_or(TradeIntent::None, TradeIntent::Box);
        }
        if in_rect(EXIT, vx, vy) {
            return TradeIntent::Close;
        }
        if in_rect(MODE_ACTION, vx, vy) {
            return TradeIntent::ModeAction;
        }
        if in_rect(CLEAR, vx, vy) {
            return TradeIntent::Clear;
        }
        if s.mode() == TradeMode::Buy && in_rect(STEAL, vx, vy) {
            return TradeIntent::Steal;
        }
        if let Some(t) = TABS.into_iter().find(|t| in_rect(tab_rect(*t), vx, vy)) {
            return self.set_tab(t);
        }
        let (remote, local) = (s.remote_items().len(), s.local_items(self.tab).len());
        for (rect, is_remote, len) in [(inv::REMOTE_LIST, true, remote), (inv::LOCAL_LIST, false, local)] {
            let scroll = if is_remote { &mut self.remote_scroll } else { &mut self.scroll };
            let Some(hit) = scroller_hit(rect, vx, vy, *scroll, len) else { continue };
            return match hit {
                RailHit::Slot(slot) if *scroll + slot < len => {
                    let i = *scroll + slot;
                    if is_remote {
                        TradeIntent::PickRemote(i)
                    } else {
                        TradeIntent::PickLocal(i)
                    }
                }
                RailHit::Slot(_) | RailHit::Thumb => TradeIntent::None,
                h => {
                    *scroll = apply_scroll(*scroll, h, len);
                    TradeIntent::Scrolled
                }
            };
        }
        TradeIntent::None
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        art: &TradeArt,
        s: &dyn TradeState,
        width: f64,
        height: f64,
        font: &Font,
        boxes: Option<&MsgBoxArt>,
    ) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        draw_img(out, art.inventory.base, m, 0.0, 0.0);
        draw_img_sub(out, art.inventory.selected, m, tab_rect(self.tab));
        if let Some(a) = art.action {
            draw_img(out, a, m, ACTION_PANEL[0], ACTION_PANEL[1]);
        }
        draw_img(out, art.cost, m, COST_PANEL[0], COST_PANEL[1]);
        let (cx, cy) = (COST_PANEL[0], COST_PANEL[1] + 2.0);
        shadow_text(out, font, &s.cost().to_string(), m, cx + 28.0, cy, Label::default());
        shadow_text(out, font, &s.gold().to_string(), m, cx + 68.0, cy, Label::default());
        for (rect, (icon, label)) in
            [(inv::LOCAL_TARGET_ICON, s.local_target()), (inv::REMOTE_TARGET_ICON, s.remote_target())]
        {
            draw_target_icon(out, m, font, rect, icon, &label);
        }
        let (remote, local) = (s.remote_items(), s.local_items(self.tab));
        self.remote_scroll = clamp_scroll(self.remote_scroll, remote.len());
        self.scroll = clamp_scroll(self.scroll, local.len());
        draw_list(out, m, &art.inventory, inv::REMOTE_LIST, self.remote_scroll, &remote);
        for slot in 0..LIST_SLOTS.min(remote.len().saturating_sub(self.remote_scroll)) {
            if let Some(l) = s.repair_label(self.remote_scroll + slot) {
                let (x, y) = (inv::REMOTE_LIST[0] + CELL_X + CELL_MARGIN, inv::REMOTE_LIST[1] + slot as f64 * SLOT_H);
                shadow_text(out, font, &l, m, x, y + CELL_MARGIN, Label::default());
            }
        }
        draw_list(out, m, &art.inventory, inv::LOCAL_LIST, self.scroll, &local);
        self.boxes.draw(out, m, font, boxes);
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Shop(TradeMode);
    impl TradeState for Shop {
        fn mode(&self) -> TradeMode {
            self.0
        }
        fn local_items(&self, _: Tab) -> Vec<ItemCell> {
            vec![ItemCell::default(); 3]
        }
        fn remote_items(&self) -> Vec<ItemCell> {
            vec![ItemCell::default(); 9]
        }
        fn cost(&self) -> i64 {
            0
        }
        fn gold(&self) -> i64 {
            0
        }
        fn local_target(&self) -> (Option<Art>, String) {
            (None, String::new())
        }
        fn remote_target(&self) -> (Option<Art>, String) {
            (None, String::new())
        }
    }

    #[test]
    fn presses_answer_the_trade_intents() {
        let buy = Shop(TradeMode::Buy);
        let mut w = TradeWindow::new(TradeMode::Identify);
        assert_eq!(w.tab, Tab::Magic);
        assert_eq!(w.click(&buy, 230.0, 136.0), TradeIntent::ModeAction);
        assert_eq!(w.click(&buy, 230.0, 114.0), TradeIntent::Steal);
        assert_eq!(w.click(&Shop(TradeMode::Sell), 230.0, 114.0), TradeIntent::None);
        assert_eq!(w.click(&buy, 300.0, 50.0 + 38.0), TradeIntent::PickRemote(1));
        assert_eq!(w.click(&buy, 165.0, 48.0 + 140.0), TradeIntent::Scrolled); // the local down arrow
        assert_eq!(w.click(&buy, 200.0, 48.0 + 3.0 * 38.0 + 1.0), TradeIntent::None); // an empty local row
        assert_eq!(w.click(&buy, 263.0, 48.0 + 140.0), TradeIntent::Scrolled);
        assert_eq!(w.remote_scroll, 1);
        assert_eq!(w.key_down(&buy, "Digit4", None), TradeIntent::PickRemote(4));
        assert_eq!(w.key_down(&buy, "KeyB", None), TradeIntent::ModeAction);
        assert_eq!(w.key_down(&Shop(TradeMode::Repair), "KeyR", None), TradeIntent::ModeAction);
        assert_eq!(w.key_down(&buy, "F3", None), TradeIntent::Tab(Tab::Clothing));
        assert_eq!(w.key_down(&buy, "KeyX", None), TradeIntent::Close);
    }
}
