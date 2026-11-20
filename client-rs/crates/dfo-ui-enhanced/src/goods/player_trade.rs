//! Trade between two players (`src/ui/enhanced/enhancedPlayerTrade.js`, `mountEnhancedPlayerTrade`): the counter's
//! window - "Trade with <peer>" - with three columns (the pack and its four pages, your offer with its lock mark and
//! gold field, their offer with theirs), the detail strip (the picked piece, Offer with its how-many, Remove, Close),
//! and the footer (the session's status line, Cancel trade / Close, Lock / Unlock, Confirm).
//!
//! The session (dfo-net's trade session) decides every lock, refusal and outcome; this draws what it says. The pure
//! words are ported: the status line (`status_text`), the count, the lock mark, the limit's refusal.
//!
//! Departures: a double-click is the app's to time (a press answers `Row`); the three columns stand side by side at
//! every width (the JS stacks them under 1100px); a long list is cut at its column's foot.

use super::common::{finish, fit, item_row, tile, window, ItemLine, Key, ACT_H};
use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

/// The pack's four pages (`TAB_LABEL`).
pub const TAB_LABEL: [&str; 4] = ["Weapons & Armor", "Magic Items", "Clothing & Misc", "Ingredients"];
pub const PACK_EMPTY: &str = "Nothing here fits this page.";
pub const OFFER_EMPTY: &str = "Double-click an item to offer it.";
pub const THEIRS_EMPTY: &str = "Nothing offered yet.";
pub const COMMITTING: &str = "Exchanging goods...";
pub const BOTH_LOCKED: &str = "Both locked. Press Confirm to finish, or change your offer to reopen.";

/// The session's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Open,
    Committing,
    Done,
    Cancelled,
}

/// `"3 items"`.
pub fn count_text(n: usize) -> String {
    format!("{n} item{}", if n == 1 { "" } else { "s" })
}

/// A side's lock mark: `"You - locked"`.
pub fn lock_mark(label: &str, on: bool) -> String {
    if on {
        format!("{label} - locked")
    } else {
        label.to_string()
    }
}

/// The refusal past the item limit (`stage`).
pub fn too_many_text(max: usize) -> String {
    format!("At most {max} items in one trade.")
}

/// The footer's status line (`footer`): the phase's, the session's last word, the peer's turn, or the rule.
pub fn status_text(
    phase: Phase,
    last: &str,
    withdrawing: bool,
    both_locked: bool,
    my_lock: bool,
    peer: &str,
    range_m: u32,
) -> String {
    match phase {
        Phase::Committing => COMMITTING.into(),
        Phase::Done | Phase::Cancelled => last.into(),
        Phase::Open if withdrawing => format!("Canceling. Waiting for {peer} to answer..."),
        Phase::Open if both_locked => BOTH_LOCKED.into(),
        Phase::Open if my_lock => format!("Locked. Waiting for {peer} to lock..."),
        Phase::Open => format!("Any change to either offer unlocks both sides. Stay within {range_m} m of {peer}."),
    }
}

/// Which list a row is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Pack,
    Offer,
    Theirs,
}

/// The picked piece's strip.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Detail {
    pub line: ItemLine,
    pub bits: String,
    pub powers: Vec<String>,
    pub stolen: Option<String>,
    /// The how-many field (Offer from the pack, a stack): its text and its most.
    pub qty: Option<(String, u32)>,
}

/// The trade, one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerTradeData {
    pub peer: String,
    pub tab: usize,
    pub pack: Vec<ItemLine>,
    /// My offer: each line with its count.
    pub offer: Vec<ItemLine>,
    pub theirs: Vec<ItemLine>,
    pub my_gold: String,
    pub purse: u64,
    pub their_gold: u64,
    pub my_lock: bool,
    pub their_lock: bool,
    pub my_confirm: bool,
    pub both_locked: bool,
    pub has_content: bool,
    pub withdrawing: bool,
    pub phase: Phase,
    /// The status line, or the last refusal (which stands in its place).
    pub status: String,
    pub selected: Option<(u64, Side, Detail)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerTradeRequest {
    Tab(usize),
    Row { id: u64, side: Side },
    Offer,
    Remove,
    DetailClose,
    Gold,
    Cancel,
    Close,
    Lock,
    Confirm,
    Inside,
}

fn small(
    s: &mut Sheet<PlayerTradeRequest>,
    v: &View,
    r: Rect,
    word: &str,
    role: Role,
    base: Look,
    req: PlayerTradeRequest,
) {
    let look = Look { on: base.on, disabled: base.disabled, ..if base.disabled { Look::REST } else { v.look_at(r) } };
    s.boxed(r, role, look);
    s.label(v, r, word, Face::Small, v.kit().ink(role, look));
    if !base.disabled {
        s.hit(r, req);
    }
}

fn sw(v: &View, word: &str) -> f64 {
    (v.measure.width(Face::Small, word) + 24.0).ceil()
}

fn rows(
    s: &mut Sheet<PlayerTradeRequest>,
    v: &View,
    at: Rect,
    list: &[ItemLine],
    side: Side,
    picked: Option<(u64, Side)>,
    empty: &str,
) {
    let k = v.kit();
    if list.is_empty() {
        s.para(v, Rect::new(at.x + 4.0, at.y + 4.0, at.w - 8.0, 0.0), empty, Face::Small, k.dim());
        return;
    }
    for (i, l) in list.iter().enumerate() {
        let r = Rect::new(at.x, at.y + i as f64 * 50.0, at.w, 48.0);
        if r.bottom() > at.bottom() {
            break;
        }
        item_row(
            s,
            v,
            r,
            l,
            picked == Some((l.id, side)),
            None,
            at.w >= 300.0,
            PlayerTradeRequest::Row { id: l.id, side },
        );
        if side == Side::Offer {
            super::common::rim(s, r, c("#c08a3e"));
        }
    }
}

/// A column's head: its title and count at the left, the lock mark at the right. Answers the y under it.
fn col_head(
    s: &mut Sheet<PlayerTradeRequest>,
    v: &View,
    r: Rect,
    title: &str,
    n: usize,
    lock: Option<(String, bool)>,
) -> f64 {
    let k = v.kit();
    let lh = v.measure.line_h(Face::Small);
    let mut room = r.w;
    if let Some((word, on)) = lock {
        let w = v.measure.width(Face::Small, &word) + 16.0;
        let m = Rect::new(r.right() - w, r.y + 2.0, w, lh + 4.0);
        s.boxed(m, if on { Role::Primary } else { Role::Chip }, Look::on(on));
        s.label(v, m, &word, Face::Small, if on { k.ink(Role::Primary, Look::REST) } else { k.dim() });
        room -= w + 8.0;
    }
    s.text(r.x + 2.0, r.y, fit(v, Face::Body, &title.to_uppercase(), room), Face::Body, k.body(), Align::Left);
    let y = r.y + v.measure.line_h(Face::Body);
    s.text(r.x + 2.0, y, count_text(n), Face::Small, k.dim(), Align::Left);
    y + lh + 8.0
}

/// The trade, built.
pub fn sheet(v: &View, d: &PlayerTradeData) -> Sheet<PlayerTradeRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let win = window(&mut s, v, 960.0_f64.min(v.w * 0.96), 640.0_f64.min(v.h * 0.86));
    s.hit(win, PlayerTradeRequest::Inside);
    let (top, body) = win.cut_top(52.0);
    s.boxed(top, Role::Header, Look::REST);
    s.label(
        v,
        top,
        &fit(v, Face::Body, &format!("Trade with {}", d.peer).to_uppercase(), top.w - 24.0),
        Face::Body,
        k.brass(),
    );
    let lh = v.measure.line_h(Face::Small);
    let open = d.phase == Phase::Open;
    // the footer: the status line over the presses
    let (foot, rest) = body.cut_bottom(lh + 10.0 + ACT_H + 20.0);
    s.fill(Rect::new(foot.x, foot.y, foot.w, 2.0), c("rgba(125,116,96,0.35)"));
    s.text(
        foot.x + 26.0,
        foot.y + 8.0,
        fit(v, Face::Small, &d.status, foot.w - 52.0),
        Face::Small,
        k.dim(),
        Align::Left,
    );
    let py = foot.y + 8.0 + lh + 6.0;
    let cancel = if open { "Cancel trade" } else { "Close" };
    let lock = if d.my_lock { "Unlock" } else { "Lock" };
    let confirm = if d.my_confirm { "Confirmed" } else { "Confirm" };
    let presses = [
        (
            cancel,
            Role::Button,
            Look::disabled(d.phase == Phase::Committing || d.withdrawing),
            if open { PlayerTradeRequest::Cancel } else { PlayerTradeRequest::Close },
        ),
        (
            lock,
            Role::Button,
            Look::disabled(!open || d.my_confirm || (!d.my_lock && !d.has_content)),
            PlayerTradeRequest::Lock,
        ),
        (confirm, Role::Primary, Look::disabled(!open || !d.both_locked || d.my_confirm), PlayerTradeRequest::Confirm),
    ];
    let mut px = foot.right() - 26.0;
    for (word, role, look, req) in presses.into_iter().rev() {
        let w = sw(v, word);
        px -= w;
        small(&mut s, v, Rect::new(px, py, w, ACT_H - 6.0), word, role, look, req);
        px -= 8.0;
    }
    let inner = Rect::new(rest.x + 26.0, rest.y + 18.0, rest.w - 52.0, rest.h - 18.0);
    // the detail strip, when a piece is picked
    let lists = match &d.selected {
        None => inner,
        Some((_, side, det)) => {
            let (strip, lists) = inner.cut_bottom(78.0);
            let strip = strip.inset(2.0);
            s.boxed(strip, Role::Panel, Look::REST);
            let t = Rect::new(strip.x + 12.0, strip.y + (strip.h - 48.0) / 2.0, 48.0, 48.0);
            tile(&mut s, v, t, &det.line, Look::REST);
            let mut bx = strip.right() - 12.0;
            let cw = sw(v, "Close");
            bx -= cw;
            small(
                &mut s,
                v,
                Rect::new(bx, strip.y + (strip.h - 34.0) / 2.0, cw, 34.0),
                "Close",
                Role::Button,
                Look::REST,
                PlayerTradeRequest::DetailClose,
            );
            let can = open && !d.my_confirm;
            if *side == Side::Pack && can {
                let ow = sw(v, "Offer");
                bx -= ow + 8.0;
                small(
                    &mut s,
                    v,
                    Rect::new(bx, strip.y + (strip.h - 34.0) / 2.0, ow, 34.0),
                    "Offer",
                    Role::Primary,
                    Look::REST,
                    PlayerTradeRequest::Offer,
                );
                if let Some((text, max)) = &det.qty {
                    bx -= 72.0;
                    let f = Rect::new(bx, strip.y + (strip.h - 34.0) / 2.0, 64.0, 34.0);
                    s.boxed(f, Role::Input, Look { focus: true, ..Look::REST });
                    s.text(
                        f.x + 6.0,
                        f.y + (34.0 - lh) / 2.0,
                        fit(v, Face::Small, &format!("{text}/{max}"), 54.0),
                        Face::Small,
                        k.body(),
                        Align::Left,
                    );
                }
            } else if *side == Side::Offer && can {
                let rw = sw(v, "Remove");
                bx -= rw + 8.0;
                small(
                    &mut s,
                    v,
                    Rect::new(bx, strip.y + (strip.h - 34.0) / 2.0, rw, 34.0),
                    "Remove",
                    Role::Button,
                    Look::REST,
                    PlayerTradeRequest::Remove,
                );
            }
            let ix = t.right() + 14.0;
            let room = bx - ix - 12.0;
            let mut iy = strip.y + 8.0;
            let ink = det.line.rarity.map_or(k.body(), |r| k.tinted(r.color()));
            s.text(ix, iy, fit(v, Face::Small, &det.line.name_stack(), room), Face::Small, ink, Align::Left);
            iy += lh;
            s.text(ix, iy, fit(v, Face::Small, &det.bits, room), Face::Small, k.tinted(c("#a99b7a")), Align::Left);
            iy += lh;
            for l in det.stolen.iter().chain(det.powers.iter()) {
                if iy + lh > strip.bottom() - 4.0 {
                    break;
                }
                let col = if Some(l) == det.stolen.as_ref() { "#e3a08f" } else { "#d8cfae" };
                s.text(ix, iy, fit(v, Face::Small, l, room), Face::Small, k.tinted(c(col)), Align::Left);
                iy += lh;
            }
            Rect::new(lists.x, lists.y, lists.w, lists.h - 10.0)
        }
    };
    let cols = lists.columns(3, 18.0);
    let picked = d.selected.as_ref().map(|(id, side, _)| (*id, *side));
    // the pack: its pages two by two over its rows
    let pc = cols[0];
    let tabs = Rect::new(pc.x, pc.y, pc.w, 0.0).columns(2, 4.0);
    for (i, label) in TAB_LABEL.iter().enumerate() {
        let r = Rect::new(tabs[i % 2].x, pc.y + (i / 2) as f64 * 32.0, tabs[i % 2].w, 30.0);
        let look = Look { on: i == d.tab, ..v.look_at(r) };
        s.boxed(r, Role::Tab, look);
        s.label(v, r, &fit(v, Face::Small, &label.to_uppercase(), r.w - 8.0), Face::Small, k.ink(Role::Tab, look));
        s.hit(r, PlayerTradeRequest::Tab(i));
    }
    rows(&mut s, v, Rect::new(pc.x, pc.y + 70.0, pc.w, pc.h - 70.0), &d.pack, Side::Pack, picked, PACK_EMPTY);
    // the offers: each with its gold under it
    let gold_h = ACT_H - 6.0 + 8.0;
    let oc = cols[1];
    let oy = col_head(&mut s, v, oc, "Your offer", d.offer.len(), Some((lock_mark("You", d.my_lock), d.my_lock)));
    rows(&mut s, v, Rect::new(oc.x, oy, oc.w, oc.bottom() - gold_h - oy), &d.offer, Side::Offer, picked, OFFER_EMPTY);
    let gy = oc.bottom() - gold_h + 8.0;
    s.text(oc.x + 2.0, gy + (ACT_H - 6.0 - lh) / 2.0, "Gold", Face::Small, k.dim(), Align::Left);
    let gx = oc.x + 2.0 + v.measure.width(Face::Small, "Gold") + 8.0;
    let f = Rect::new(gx, gy, 110.0_f64.min(oc.right() - gx - 60.0).max(40.0), ACT_H - 6.0);
    let frozen = !open || d.my_confirm;
    s.boxed(f, Role::Input, Look::disabled(frozen));
    s.text(
        f.x + 6.0,
        f.y + (f.h - lh) / 2.0,
        fit(v, Face::Small, &d.my_gold, f.w - 10.0),
        Face::Small,
        k.body(),
        Align::Left,
    );
    if !frozen {
        s.hit(f, PlayerTradeRequest::Gold);
    }
    s.text(
        f.right() + 8.0,
        gy + (ACT_H - 6.0 - lh) / 2.0,
        fit(v, Face::Small, &format!("of {}", d.purse), (oc.right() - f.right() - 8.0).max(0.0)),
        Face::Small,
        k.dim(),
        Align::Left,
    );
    let tc = cols[2];
    let ty = col_head(
        &mut s,
        v,
        tc,
        &format!("{}'s offer", d.peer),
        d.theirs.len(),
        Some((lock_mark(&d.peer, d.their_lock), d.their_lock)),
    );
    rows(
        &mut s,
        v,
        Rect::new(tc.x, ty, tc.w, tc.bottom() - gold_h - ty),
        &d.theirs,
        Side::Theirs,
        picked,
        THEIRS_EMPTY,
    );
    s.text(
        tc.x + 2.0,
        gy + (ACT_H - 6.0 - lh) / 2.0,
        format!("Gold: {}", d.their_gold),
        Face::Small,
        k.body(),
        Align::Left,
    );
    finish(v, s)
}

/// Back cancels an open trade, or closes one that is over (`onKey`); the app first blurs a field that has the focus.
pub fn key(d: &PlayerTradeData, k: Key) -> Option<PlayerTradeRequest> {
    match (k, d.phase) {
        (Key::Back, Phase::Open) => Some(PlayerTradeRequest::Cancel),
        (Key::Back, Phase::Done | Phase::Cancelled) => Some(PlayerTradeRequest::Close),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::goods::common::{boxes_inside, hits_inside};
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    pub fn sample() -> PlayerTradeData {
        let l = |id: u64, n: &str| ItemLine { id, name: n.into(), weight: 1.0, ..Default::default() };
        PlayerTradeData {
            peer: "Brynja".into(),
            tab: 0,
            pack: vec![l(1, "Iron Dagger"), l(2, "Silver Ring")],
            offer: vec![l(3, "Potion of Healing")],
            theirs: vec![],
            my_gold: "100".into(),
            purse: 1840,
            their_gold: 0,
            my_lock: false,
            their_lock: true,
            my_confirm: false,
            both_locked: false,
            has_content: true,
            withdrawing: false,
            phase: Phase::Open,
            status: status_text(Phase::Open, "", false, false, false, "Brynja", 8),
            selected: None,
        }
    }

    #[test]
    fn the_trade_lays_out_inside_and_its_presses_land() {
        let m = MonoMeasure { glyph: 7.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let mut d = sample();
            d.selected = Some((
                1,
                Side::Pack,
                Detail {
                    line: d.pack[0].clone(),
                    bits: "1.00 kg".into(),
                    qty: Some(("1".into(), 3)),
                    ..Default::default()
                },
            ));
            let s = sheet(&v, &d);
            assert!(hits_inside(&s, v.screen()) && boxes_inside(&s, v.screen()));
            for req in [PlayerTradeRequest::Lock, PlayerTradeRequest::Offer, PlayerTradeRequest::Tab(2)] {
                let (r, _) = s.hits().into_iter().find(|(_, q)| *q == req).unwrap_or_else(|| panic!("{req:?}"));
                assert_eq!(s.hit_at(r.x + 2.0, r.y + 2.0), Some(req));
            }
            // Confirm waits for both locks
            assert!(!s.hits().iter().any(|(_, q)| *q == PlayerTradeRequest::Confirm));
        }
    }

    #[test]
    fn status_and_keys() {
        assert_eq!(
            status_text(Phase::Open, "", false, false, true, "Brynja", 8),
            "Locked. Waiting for Brynja to lock..."
        );
        assert_eq!(status_text(Phase::Done, "Trade complete.", false, false, false, "B", 8), "Trade complete.");
        assert_eq!(lock_mark("You", true), "You - locked");
        assert_eq!(key(&sample(), Key::Back), Some(PlayerTradeRequest::Cancel));
    }
}
