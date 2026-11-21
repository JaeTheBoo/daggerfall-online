//! The menu on a body (`src/ui/socialMenu.js`): a small card under the crosshair over the player the ray struck, with
//! their name and the acts that can be had - Add friend and Invite to party always, lit or not, each refused one
//! saying why; Inspect, Read their page, Trade and the duel's answers only where the host offers them; and Cancel.
//!
//! Nothing here sends. A press answers the [`SocialAct`] and the menu closes, whether or not the send goes.

use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_world::canvas::hex;
use dfo_ui_world::gate::{fade, Hud};

/// An act as the wire names it (`k`), with the peer it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialAct {
    pub k: String,
    pub peer: String,
}

/// The duel's row while there is something to answer: its label and wire key come from the host's duel law.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuelRow {
    pub label: String,
    pub k: String,
    pub enabled: bool,
    pub why: Option<String>,
}

/// `actionsFor(peerId)` as it stands at the press. `None` on an optional act leaves its row off the card.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeerActions {
    pub can_friend: bool,
    pub can_invite: bool,
    pub why_not_friend: Option<String>,
    pub why_not_invite: Option<String>,
    pub can_trade: Option<bool>,
    pub why_not_trade: Option<String>,
    pub trade_label: Option<String>,
    pub can_inspect: Option<bool>,
    pub can_read_page: bool,
    pub duel_row: Option<DuelRow>,
    pub can_decline_duel: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuRow {
    pub key: &'static str,
    pub label: String,
    pub enabled: bool,
    pub why: Option<String>,
    /// `None` is Cancel's.
    pub act: Option<SocialAct>,
}

fn row(key: &'static str, label: &str, enabled: bool, why: Option<&String>, k: &str, peer: &str) -> MenuRow {
    MenuRow {
        key,
        label: label.into(),
        enabled,
        why: if enabled { None } else { why.cloned() },
        act: Some(SocialAct { k: k.into(), peer: peer.into() }),
    }
}

/// `socialMenuRows`: the card's rows in order.
pub fn social_menu_rows(peer: &str, a: &PeerActions) -> Vec<MenuRow> {
    let mut rows = Vec::new();
    if let Some(can) = a.can_inspect {
        rows.push(row("inspect", "Inspect", can, None, "profile.inspect", peer));
    }
    if a.can_read_page {
        rows.push(row("page", "Read their page", true, None, "page.read", peer));
    }
    rows.push(row("friend", "Add friend", a.can_friend, a.why_not_friend.as_ref(), "friend.request", peer));
    rows.push(row("invite", "Invite to party", a.can_invite, a.why_not_invite.as_ref(), "party.invite", peer));
    if let Some(can) = a.can_trade {
        let label = a.trade_label.as_deref().filter(|l| !l.is_empty()).unwrap_or("Trade");
        rows.push(row("trade", label, can, a.why_not_trade.as_ref(), "trade.request", peer));
    }
    if let Some(d) = &a.duel_row {
        rows.push(row("duel", &d.label, d.enabled, d.why.as_ref(), &d.k, peer));
    }
    if a.can_decline_duel {
        rows.push(row("duel-decline", "Decline duel", true, None, "duel.decline", peer));
    }
    rows.push(MenuRow { key: "cancel", label: "Cancel".into(), enabled: true, why: None, act: None });
    rows
}

/// `socialPlaqueRows`: the same acts as the world tooltip's plaque lists them, `(id, label, refusal)`.
pub fn social_plaque_rows(peer: &str, a: &PeerActions) -> Vec<(&'static str, String, Option<Option<String>>)> {
    social_menu_rows(peer, a)
        .into_iter()
        .filter(|r| r.act.is_some())
        .map(|r| (r.key, r.label, (!r.enabled).then_some(r.why)))
        .collect()
}

/// `plaqueRowFor`: a plaque press re-read now - the act if it is offered, else the card's refusal in a line.
pub fn plaque_row_for(id: &str, peer: &str, a: &PeerActions) -> Option<Result<SocialAct, String>> {
    let r = social_menu_rows(peer, a).into_iter().find(|r| r.key == id && r.act.is_some())?;
    Some(if r.enabled {
        Ok(r.act.expect("filtered"))
    } else {
        Err(format!("{}: {}.", r.label, r.why.as_deref().filter(|w| !w.is_empty()).unwrap_or("not now")))
    })
}

/// What the menu asks of the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocialRequest {
    /// The card opened: free the pointer.
    Opened,
    /// The card closed: take the pointer back.
    Closed,
    /// An act, sent after the close the same press made.
    Act(SocialAct),
}

const BONE: u32 = 0xe9e4d9;
const IRON: u32 = 0x2b323b;
const DIM: u32 = 0x9a9486;
const WHY: u32 = 0xc8c2b4;

#[derive(Debug, Clone, Default)]
pub struct SocialMenu {
    open: bool,
    name: String,
    peer: Option<String>,
    rows: Vec<MenuRow>,
    hits: Vec<([f64; 4], usize)>,
    hover: Option<usize>,
}

impl SocialMenu {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn peer(&self) -> Option<&str> {
        self.peer.as_deref()
    }

    /// Draws the card for one peer. `can_open` is the host's word (no window up, no pause). The rows are rebuilt each
    /// show, so a stale row never stands. Answers `Opened` only on the first open.
    pub fn show(&mut self, name: &str, peer: &str, a: &PeerActions, can_open: bool) -> Option<Option<SocialRequest>> {
        if peer.is_empty() || !can_open {
            return None;
        }
        self.name = if name.is_empty() { "Someone".into() } else { name.into() };
        self.rows = social_menu_rows(peer, a);
        self.peer = Some(peer.into());
        let was = std::mem::replace(&mut self.open, true);
        Some((!was).then_some(SocialRequest::Opened))
    }

    pub fn hide(&mut self) -> Option<SocialRequest> {
        if !self.open {
            return None;
        }
        (self.open, self.peer) = (false, None);
        Some(SocialRequest::Closed)
    }

    /// Escape closes, unless a surface stands above the card (then the key is not the card's at all).
    pub fn key(&mut self, code: &str, above: bool) -> Option<SocialRequest> {
        if !self.open || code != "Escape" || above {
            return None;
        }
        self.hide()
    }

    /// A window covers the HUD: the card goes with it.
    pub fn covered(&mut self) -> Option<SocialRequest> {
        self.hide()
    }

    pub fn pointer_move(&mut self, x: f64, y: f64) {
        self.hover = self.hit(x, y);
    }

    fn hit(&self, x: f64, y: f64) -> Option<usize> {
        self.hits.iter().find(|([bx, by, bw, bh], _)| x >= *bx && y >= *by && x < bx + bw && y < by + bh).map(|h| h.1)
    }

    /// A press: a lit row closes the card and answers its act after the close. A refused row is nothing.
    pub fn press(&mut self, x: f64, y: f64) -> Vec<SocialRequest> {
        if !self.open {
            return Vec::new();
        }
        let Some(row) = self.hit(x, y).and_then(|i| self.rows.get(i)).filter(|r| r.enabled).cloned() else {
            return Vec::new();
        };
        let mut out: Vec<SocialRequest> = self.hide().into_iter().collect();
        out.extend(row.act.map(SocialRequest::Act));
        out
    }

    /// Whether a press at `(x, y)` lands on the card (and so is not the world's).
    pub fn swallows(&self, x: f64, y: f64, hud: Hud, font: &Font) -> bool {
        let [cx, cy, cw, ch] = self.card_rect(hud, font);
        self.open && x >= cx && y >= cy && x < cx + cw && y < cy + ch
    }

    fn widths(&self, hud: Hud, font: &Font) -> f64 {
        let (s14, s11) = (14.0 / 13.0, 11.0 / 13.0);
        let row_w = self
            .rows
            .iter()
            .map(|r| {
                let why =
                    r.why.as_ref().filter(|_| !r.enabled).map_or(0.0, |w| hud.css(6.0) + hud.text_w(font, w, s11));
                hud.text_w(font, &r.label, s14) + why + hud.css(16.0)
            })
            .fold(hud.text_w(font, &self.name, 15.0 / 13.0) + hud.css(4.0), f64::max);
        (row_w + hud.css(16.0) + 2.0).clamp(hud.css(208.0), hud.css(320.0).min(hud.w - hud.css(28.0)))
    }

    fn row_h(&self, hud: Hud, font: &Font, r: &MenuRow) -> f64 {
        if r.key == "cancel" {
            hud.line_h(font, 14.0 / 13.0) + hud.css(4.0)
        } else {
            hud.css(44.0)
        }
    }

    fn card_rect(&self, hud: Hud, font: &Font) -> [f64; 4] {
        let w = self.widths(hud, font);
        let name_h = hud.css(15.0 * 1.3) + hud.css(4.0) + 1.0 + hud.css(2.0);
        let rows: f64 = dfo_js::sum(self.rows.iter().map(|r| self.row_h(hud, font, r) + hud.css(4.0)));
        let h = 2.0 + hud.css(16.0) + name_h + rows;
        [(hud.w / 2.0 - w / 2.0).round(), (hud.h * 0.52).round(), w, h]
    }

    pub fn draw(&mut self, out: &mut Quads, font: &Font, hud: Hud) {
        self.hits.clear();
        if !self.open {
            return;
        }
        let (s15, s14, s11) = (15.0 / 13.0, 14.0 / 13.0, 11.0 / 13.0);
        let [x, y, w, h] = self.card_rect(hud, font);
        let bone = hex(BONE, 1.0);
        hud.rect(out, x, y, w, h, hex(0x0e1013, 0.9));
        hud.frame(out, [x, y, w, h], 1.0, hex(IRON, 1.0));
        let pad = hud.css(8.0);
        let (ix, iw) = (x + 1.0 + pad, w - 2.0 - 2.0 * pad);
        let mut cy = y + 1.0 + pad;
        let name_line = hud.css(15.0 * 1.3);
        let nh = hud.line_h(font, s15);
        let name = hud.fit(font, &self.name, s15, iw - hud.css(4.0));
        hud.text(out, font, &name, ix + hud.css(2.0), cy + (name_line - nh) / 2.0, s15, bone);
        cy += name_line + hud.css(4.0);
        hud.rect(out, ix, cy, iw, 1.0, hex(IRON, 1.0));
        cy += 1.0 + hud.css(2.0) + hud.css(4.0);
        for (i, r) in self.rows.iter().enumerate() {
            let rh = self.row_h(hud, font, r);
            let cancel = r.key == "cancel";
            let lit = r.enabled && self.hover == Some(i) && !cancel;
            let alpha = if r.enabled { 1.0 } else { 0.75 };
            if !cancel {
                let bg = if lit { hex(0xc08a3e, 1.0) } else { hex(IRON, 1.0) };
                hud.rect(out, ix, cy, iw, rh, fade(bg, alpha));
            }
            let ink = if lit {
                hex(0x0e1013, 1.0)
            } else if cancel {
                hex(DIM, 1.0)
            } else {
                fade(bone, alpha)
            };
            let lh = hud.line_h(font, s14);
            let ty = cy + hud.css(if cancel { 2.0 } else { 6.0 });
            hud.text(out, font, &r.label, ix + hud.css(8.0), ty, s14, ink);
            if let (false, Some(why)) = (r.enabled, &r.why) {
                let ww = hud.text_w(font, why, s11);
                let wy = ty + lh - hud.line_h(font, s11);
                hud.text(out, font, why, ix + iw - hud.css(8.0) - ww, wy, s11, fade(hex(WHY, 1.0), alpha));
            }
            self.hits.push(([ix, cy, iw, rh], i));
            cy += rh + hud.css(4.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acts() -> PeerActions {
        PeerActions {
            can_invite: true,
            why_not_friend: Some("already friends".into()),
            can_inspect: Some(true),
            can_trade: Some(false),
            why_not_trade: Some("too far".into()),
            ..PeerActions::default()
        }
    }

    #[test]
    fn rows_in_order_with_reasons() {
        let rows = social_menu_rows("p1", &acts());
        let keys: Vec<_> = rows.iter().map(|r| r.key).collect();
        assert_eq!(keys, ["inspect", "friend", "invite", "trade", "cancel"]);
        assert_eq!(rows[1].why.as_deref(), Some("already friends"));
        assert_eq!(rows[2].why, None);
        assert_eq!(rows[2].act, Some(SocialAct { k: "party.invite".into(), peer: "p1".into() }));
        let plain = social_menu_rows("p1", &PeerActions::default());
        assert_eq!(plain.iter().map(|r| r.key).collect::<Vec<_>>(), ["friend", "invite", "cancel"]);
        assert_eq!(plaque_row_for("friend", "p1", &acts()), Some(Err("Add friend: already friends.".into())));
        assert_eq!(plaque_row_for("cancel", "p1", &acts()), None);
        assert_eq!(social_plaque_rows("p1", &acts()).len(), 4);
    }

    #[test]
    fn a_press_closes_then_acts() {
        let font = crate::test_font();
        let hud = Hud::new(960.0, 600.0);
        let mut m = SocialMenu::default();
        assert_eq!(m.show("", "p1", &acts(), false), None);
        assert_eq!(m.show("Ada", "p1", &acts(), true), Some(Some(SocialRequest::Opened)));
        assert_eq!(m.show("Ada", "p1", &acts(), true), Some(None));
        m.draw(&mut Quads::default(), &font, hud);
        // the refused friend row is nothing
        let [fx, fy, ..] = m.hits[1].0;
        assert!(m.press(fx + 1.0, fy + 1.0).is_empty());
        let [ix, iy, ..] = m.hits[2].0;
        assert!(m.swallows(ix + 1.0, iy + 1.0, hud, &font));
        let got = m.press(ix + 1.0, iy + 1.0);
        assert_eq!(got[0], SocialRequest::Closed);
        assert_eq!(got[1], SocialRequest::Act(SocialAct { k: "party.invite".into(), peer: "p1".into() }));
        assert!(!m.is_open());
        m.show("Ada", "p1", &acts(), true);
        assert_eq!(m.key("Escape", true), None);
        assert_eq!(m.key("Escape", false), Some(SocialRequest::Closed));
    }
}
