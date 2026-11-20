//! The service popups a shop or a hall puts up when its keeper is clicked: `src/ui/merchant/merchantServiceWindow.js`
//! (GNRC01I0: Talk, Sell or Banking, Exit), `src/ui/merchant/merchantRepairWindow.js` (REPR01I0: Repair, Talk, Sell,
//! Exit) and `src/ui/guildServiceWindow.js` (GILD00I0/GILD01I0: Join, Talk, the hall's service, Exit), with the
//! port's rows under the panel (the Portal Stone and the Wardrobe; the Reforge, Lift Curse and Heal Curse rows).
//!
//! Each press answers a [`ShopIntent`]; the caller opens the trade, talk or service window, and every intent but
//! `None` plays ButtonClick. The guild's prompts (the join question, a service's refusal) ride a [`ServiceBoxes`]
//! chain the caller fills. Hotkeys are DFU's default DaggerfallShortcut letters (the rebinding table is the caller's).

use crate::hud::Art;
use crate::menu::in_rect;
use crate::msgbox::{js_round, MsgBoxArt};
use crate::native::{
    draw_backdrop, draw_img, draw_img_crop, draw_rect, native_metrics, Metrics, DEFAULT_TEXT_COLOR, SCREEN_DIM,
};
use crate::servicebox::{Answered, ServiceBoxes};
use crate::text::{draw_text, measure_text, shadow_text, Font, Label};
use crate::Quads;

pub const MERCHANT_IMG: &str = "GNRC01I0.IMG";
pub const REPAIR_IMG: &str = "REPR01I0.IMG";
pub const GUILD_IMG: &str = "GILD00I0.IMG";
pub const GUILD_MEMBER_IMG: &str = "GILD01I0.IMG";

pub const MERCHANT_PANEL: [f64; 4] = [95.0, 79.0, 130.0, 42.0];
pub const MERCHANT_TALK: [f64; 4] = [5.0, 5.0, 120.0, 7.0];
pub const MERCHANT_SERVICE: [f64; 4] = [5.0, 14.0, 120.0, 7.0];
pub const MERCHANT_EXIT: [f64; 4] = [44.0, 24.0, 43.0, 15.0];
/// REPR01I0 and GILD00I0 share one 130x51 panel.
pub const TALL_PANEL: [f64; 4] = [95.0, 75.0, 130.0, 51.0];
pub const REPAIR_REPAIR: [f64; 4] = [5.0, 5.0, 120.0, 7.0];
pub const REPAIR_TALK: [f64; 4] = [5.0, 14.0, 120.0, 7.0];
pub const REPAIR_SELL: [f64; 4] = [5.0, 23.0, 120.0, 7.0];
pub const REPAIR_EXIT: [f64; 4] = [44.0, 33.0, 43.0, 15.0];
pub const GUILD_JOIN: [f64; 4] = [5.0, 5.0, 120.0, 7.0];
pub const GUILD_TALK: [f64; 4] = [5.0, 14.0, 120.0, 7.0];
pub const GUILD_SERVICE: [f64; 4] = [5.0, 23.0, 120.0, 7.0];
pub const GUILD_EXIT: [f64; 4] = [44.0, 33.0, 43.0, 15.0];
/// The Reforge (or Lift Curse) row under the guild panel; Heal Curse stands under it.
pub const REFORGE_RECT: [f64; 4] = [5.0, 53.0, 120.0, 10.0];
/// The port-drawn rows' parchment dark.
pub const ROW_BG: [f64; 4] = [0.16, 0.11, 0.06, 0.92];
/// A row's inset frame over the stone: shadowed top and left, lit bottom and right, as the classic buttons are.
const ROW_EDGE_DARK: [f64; 4] = [0.12, 0.12, 0.13, 1.0];
const ROW_EDGE_LIGHT: [f64; 4] = [0.62, 0.62, 0.64, 1.0];
const SERVICE_LABEL_OFFSET_Y: f64 = 1.0;

/// `shopRowRect`: the `i`-th port row under a panel `panel_h` tall (panel-relative).
pub fn shop_row_rect(panel_h: f64, i: usize) -> [f64; 4] {
    [5.0, panel_h + 2.0 + 12.0 * i as f64, 120.0, 10.0]
}

/// `healCurseRect`: under the Reforge/Lift row when there is one.
pub fn heal_curse_rect(row_above: bool) -> [f64; 4] {
    let [x, y, w, h] = REFORGE_RECT;
    [x, y + if row_above { h + 2.0 } else { 0.0 }, w, h]
}

fn at(panel: [f64; 4], r: [f64; 4]) -> [f64; 4] {
    [panel[0] + r[0], panel[1] + r[1], r[2], r[3]]
}

/// What a popup press asks of the caller.
#[derive(Debug, Clone, PartialEq)]
pub enum ShopIntent {
    None,
    /// The popup closed by Exit, Escape or Enter.
    Exit,
    Talk,
    /// The merchant's one service (Sell or Banking), or the hall's service.
    Service,
    Repair,
    Sell,
    Portal,
    Wardrobe,
    Join,
    Reforge,
    Lift,
    HealCurse,
    /// A guild prompt was answered.
    Box(Answered),
}

/// The port's rows under a shop panel.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShopRows {
    /// The Portal Stone row's label, where the shop sells one.
    pub portal: Option<String>,
    /// The Wardrobe row's label.
    pub wardrobe: Option<String>,
}

impl ShopRows {
    fn wardrobe_index(&self) -> usize {
        usize::from(self.portal.is_some())
    }

    fn hit(&self, panel: [f64; 4], vx: f64, vy: f64) -> ShopIntent {
        if self.portal.is_some() && in_rect(at(panel, shop_row_rect(panel[3], 0)), vx, vy) {
            return ShopIntent::Portal;
        }
        if self.wardrobe.is_some() && in_rect(at(panel, shop_row_rect(panel[3], self.wardrobe_index())), vx, vy) {
            return ShopIntent::Wardrobe;
        }
        ShopIntent::None
    }

    fn key(&self, code: &str) -> ShopIntent {
        match code {
            "KeyP" if self.portal.is_some() => ShopIntent::Portal,
            "KeyW" if self.wardrobe.is_some() => ShopIntent::Wardrobe,
            _ => ShopIntent::None,
        }
    }

    fn draw(&self, out: &mut Quads, m: Metrics, font: &Font, panel: [f64; 4], art: Option<Art>) {
        let rows = [(0, &self.portal), (self.wardrobe_index(), &self.wardrobe)];
        for (i, label) in rows {
            if let Some(l) = label {
                draw_row(out, m, font, panel, shop_row_rect(panel[3], i), l, art);
            }
        }
    }
}

/// `drawShopRow`: a row (panel-relative `r`) and its centred label. The JS draws a flat dark bar; here the row is a
/// slab of the panel's own stone (the plain stone left of its Exit) with the classic buttons' dark inset frame, so the
/// port's rows read as part of the DFU panel. With no art, the JS's bar.
fn draw_row(out: &mut Quads, m: Metrics, font: &Font, panel: [f64; 4], r: [f64; 4], label: &str, art: Option<Art>) {
    let r = at(panel, r);
    match art {
        Some(a) => {
            let slab = [panel[0], r[1] - 1.0, panel[2], r[3] + 2.0];
            draw_img_crop(out, a, m, [4.0, panel[3] - 16.0, 38.0, 12.0], slab);
            for (x, y, w, h, c) in [
                (r[0], r[1], r[2], 1.0, ROW_EDGE_DARK),
                (r[0], r[1], 1.0, r[3], ROW_EDGE_DARK),
                (r[0], r[1] + r[3] - 1.0, r[2], 1.0, ROW_EDGE_LIGHT),
                (r[0] + r[2] - 1.0, r[1], 1.0, r[3], ROW_EDGE_LIGHT),
            ] {
                draw_rect(out, m, x, y, w, h, c);
            }
        }
        None => draw_rect(out, m, r[0], r[1], r[2], r[3], ROW_BG),
    }
    shadow_text(out, font, label, m, r[0], r[1] + 2.0, Label { center_in: Some(r[2]), ..Label::default() });
}

/// A centred label in a panel rect, as the service row prints its name.
fn centred_label(out: &mut Quads, m: Metrics, font: &Font, panel: [f64; 4], r: [f64; 4], label: &str) {
    let lw = measure_text(&font.fnt, label);
    let x = panel[0] + r[0] + js_round((r[2] - lw) / 2.0);
    let y = panel[1] + r[1] + SERVICE_LABEL_OFFSET_Y;
    draw_text(out, font, label, m.ox + x * m.s, m.oy + y * m.s, m.s, DEFAULT_TEXT_COLOR);
}

/// DaggerfallMerchantServicePopupWindow.
pub struct MerchantServiceWindow {
    pub art: Option<Art>,
    /// The service's label: "Sell", "Banking" or a registered service's own name.
    pub label: String,
    pub rows: ShopRows,
}

impl MerchantServiceWindow {
    pub fn key_down(&self, code: &str, repeat: bool) -> ShopIntent {
        if repeat {
            return ShopIntent::None;
        }
        match code {
            "Escape" | "Enter" | "KeyE" => ShopIntent::Exit,
            "KeyT" => ShopIntent::Talk,
            "KeyS" => ShopIntent::Service,
            _ => self.rows.key(code),
        }
    }

    /// The panel eats every press; a miss answers `None`.
    pub fn click(&self, vx: f64, vy: f64) -> ShopIntent {
        let p = MERCHANT_PANEL;
        if in_rect(at(p, MERCHANT_TALK), vx, vy) {
            ShopIntent::Talk
        } else if in_rect(at(p, MERCHANT_SERVICE), vx, vy) {
            ShopIntent::Service
        } else if in_rect(at(p, MERCHANT_EXIT), vx, vy) {
            ShopIntent::Exit
        } else {
            self.rows.hit(p, vx, vy)
        }
    }

    pub fn draw(&self, out: &mut Quads, width: f64, height: f64, font: &Font) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        if let Some(a) = self.art {
            draw_img(out, a, m, MERCHANT_PANEL[0], MERCHANT_PANEL[1]);
        }
        centred_label(out, m, font, MERCHANT_PANEL, MERCHANT_SERVICE, &self.label);
        self.rows.draw(out, m, font, MERCHANT_PANEL, self.art);
        m
    }
}

/// DaggerfallMerchantRepairPopupWindow.
pub struct MerchantRepairWindow {
    pub art: Art,
    pub rows: ShopRows,
}

impl MerchantRepairWindow {
    pub fn key_down(&self, code: &str, repeat: bool) -> ShopIntent {
        if repeat {
            return ShopIntent::None;
        }
        match code {
            "Escape" | "Enter" | "KeyE" => ShopIntent::Exit,
            "KeyR" => ShopIntent::Repair,
            "KeyT" => ShopIntent::Talk,
            "KeyS" => ShopIntent::Sell,
            _ => self.rows.key(code),
        }
    }

    pub fn click(&self, vx: f64, vy: f64) -> ShopIntent {
        let p = TALL_PANEL;
        for (r, i) in [
            (REPAIR_REPAIR, ShopIntent::Repair),
            (REPAIR_TALK, ShopIntent::Talk),
            (REPAIR_SELL, ShopIntent::Sell),
            (REPAIR_EXIT, ShopIntent::Exit),
        ] {
            if in_rect(at(p, r), vx, vy) {
                return i;
            }
        }
        self.rows.hit(p, vx, vy)
    }

    pub fn draw(&self, out: &mut Quads, width: f64, height: f64, font: &Font) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        draw_img(out, self.art, m, TALL_PANEL[0], TALL_PANEL[1]);
        self.rows.draw(out, m, font, TALL_PANEL, Some(self.art));
        m
    }
}

/// The hall's side of the guild popup.
pub trait GuildPopupState {
    /// A member sees GILD01I0, with no Join row.
    fn member(&self) -> bool;
    /// `serviceLabel`: the middle row's name.
    fn service_label(&self) -> String;
    /// The service's accelerator letter (`serviceShortcutButton`'s default key), none for Buttons.None.
    fn service_key(&self) -> Option<char>;
    /// The port's rows: the Reforge row, else the temple's Lift Curse row; Heal Curse under either.
    fn reforge(&self) -> bool;
    fn lift(&self) -> bool;
    fn heal_curse(&self) -> bool;
}

/// DaggerfallGuildServicePopupWindow.
pub struct GuildServiceWindow {
    pub art: Art,
    pub member_art: Art,
    /// The prompts standing over the popup (OnPush's stack first).
    pub boxes: ServiceBoxes,
}

pub const REFORGE_ROW: &str = "Reforge";
pub const LIFT_ROW: &str = "Lift Curse";
pub const HEAL_CURSE_ROW: &str = "Heal Curse";

impl GuildServiceWindow {
    pub fn key_down(&mut self, s: &dyn GuildPopupState, code: &str, typed: Option<char>) -> ShopIntent {
        if !self.boxes.done() {
            return self.boxes.key_down(code, typed).map_or(ShopIntent::None, ShopIntent::Box);
        }
        if code == "Escape" || code == "Enter" {
            return ShopIntent::Exit;
        }
        if s.heal_curse() && code == "KeyH" {
            return ShopIntent::HealCurse;
        }
        if s.reforge() && code == "KeyF" {
            return ShopIntent::Reforge;
        }
        let letter = code.strip_prefix("Key").and_then(|l| l.chars().next());
        // firstHotkey's order: Join (non-members), Talk, the service, Exit
        if !s.member() && letter == Some('J') {
            return ShopIntent::Join;
        }
        if letter == Some('T') {
            return ShopIntent::Talk;
        }
        if letter.is_some() && letter == s.service_key() {
            return ShopIntent::Service;
        }
        if letter == Some('E') {
            return ShopIntent::Exit;
        }
        if !s.reforge() && s.lift() && code == "KeyL" {
            return ShopIntent::Lift;
        }
        ShopIntent::None
    }

    pub fn click(&mut self, s: &dyn GuildPopupState, vx: f64, vy: f64) -> ShopIntent {
        if !self.boxes.done() {
            return self.boxes.click(vx, vy).map_or(ShopIntent::None, ShopIntent::Box);
        }
        let p = TALL_PANEL;
        let hit = |r| in_rect(at(p, r), vx, vy);
        if !s.member() && hit(GUILD_JOIN) {
            ShopIntent::Join
        } else if hit(GUILD_TALK) {
            ShopIntent::Talk
        } else if hit(GUILD_SERVICE) {
            ShopIntent::Service
        } else if hit(GUILD_EXIT) {
            ShopIntent::Exit
        } else if s.reforge() && hit(REFORGE_RECT) {
            ShopIntent::Reforge
        } else if s.heal_curse() && hit(heal_curse_rect(s.reforge() || s.lift())) {
            ShopIntent::HealCurse
        } else if !s.reforge() && s.lift() && hit(REFORGE_RECT) {
            ShopIntent::Lift
        } else {
            ShopIntent::None
        }
    }

    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn GuildPopupState,
        width: f64,
        height: f64,
        font: &Font,
        boxes: Option<&MsgBoxArt>,
    ) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        let p = TALL_PANEL;
        draw_img(out, if s.member() { self.member_art } else { self.art }, m, p[0], p[1]);
        centred_label(out, m, font, p, GUILD_SERVICE, &s.service_label());
        let art = Some(if s.member() { self.member_art } else { self.art });
        if s.reforge() {
            draw_row(out, m, font, p, REFORGE_RECT, REFORGE_ROW, art);
        } else if s.lift() {
            draw_row(out, m, font, p, REFORGE_RECT, LIFT_ROW, art);
        }
        if s.heal_curse() {
            draw_row(out, m, font, p, heal_curse_rect(s.reforge() || s.lift()), HEAL_CURSE_ROW, art);
        }
        self.boxes.draw(out, m, font, boxes);
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::msgbox::BoxRow;
    use crate::servicebox::{BoxAnswer, BoxKind, ServiceBox};
    use crate::TexId;

    const ART: Art = Art { tex: TexId(0), w: 130.0, h: 51.0 };

    #[test]
    fn merchant_rows_and_keys() {
        let rows = ShopRows { portal: Some("Portal Stone".into()), wardrobe: Some("Wardrobe".into()) };
        let w = MerchantServiceWindow { art: None, label: "Banking".into(), rows };
        assert_eq!(w.click(100.0, 85.0), ShopIntent::Talk);
        assert_eq!(w.click(100.0, 94.0), ShopIntent::Service);
        assert_eq!(w.click(140.0, 104.0), ShopIntent::Exit);
        assert_eq!(w.click(100.0, 79.0 + 44.0), ShopIntent::Portal);
        assert_eq!(w.click(100.0, 79.0 + 56.0), ShopIntent::Wardrobe);
        assert_eq!(w.click(10.0, 10.0), ShopIntent::None);
        assert_eq!(w.key_down("KeyW", false), ShopIntent::Wardrobe);
        assert_eq!(w.key_down("KeyS", true), ShopIntent::None);
        let r = MerchantRepairWindow { art: ART, rows: ShopRows::default() };
        assert_eq!(r.click(100.0, 75.0 + 24.0), ShopIntent::Sell);
        assert_eq!(r.key_down("KeyR", false), ShopIntent::Repair);
        assert_eq!(r.click(100.0, 75.0 + 53.0), ShopIntent::None);
    }

    struct Hall {
        member: bool,
    }
    impl GuildPopupState for Hall {
        fn member(&self) -> bool {
            self.member
        }
        fn service_label(&self) -> String {
            "Training".into()
        }
        fn service_key(&self) -> Option<char> {
            Some('R')
        }
        fn reforge(&self) -> bool {
            false
        }
        fn lift(&self) -> bool {
            true
        }
        fn heal_curse(&self) -> bool {
            true
        }
    }

    #[test]
    fn guild_popup_rows_and_its_prompt() {
        let mut w = GuildServiceWindow { art: ART, member_art: ART, boxes: ServiceBoxes::default() };
        let (guest, member) = (Hall { member: false }, Hall { member: true });
        assert_eq!(w.click(&guest, 100.0, 81.0), ShopIntent::Join);
        assert_eq!(w.click(&member, 100.0, 81.0), ShopIntent::None);
        assert_eq!(w.key_down(&member, "KeyJ", None), ShopIntent::None);
        assert_eq!(w.key_down(&guest, "KeyR", None), ShopIntent::Service);
        assert_eq!(w.click(&guest, 100.0, 75.0 + 54.0), ShopIntent::Lift);
        assert_eq!(w.click(&guest, 100.0, 75.0 + 66.0), ShopIntent::HealCurse);
        assert_eq!(w.key_down(&guest, "KeyL", None), ShopIntent::Lift);
        let ask = ServiceBox { id: 9, rows: vec![BoxRow::centred("Join?")], kind: BoxKind::YesNo, own_escape: false };
        w.boxes.push(vec![ask]);
        assert_eq!(w.key_down(&guest, "KeyT", None), ShopIntent::None);
        assert_eq!(w.key_down(&guest, "KeyY", None), ShopIntent::Box(Answered { id: 9, answer: BoxAnswer::Yes }));
    }
}
