//! The shop counter (`src/ui/enhanced/enhancedTrade.js`, `mountEnhancedTrade`): buy, sell, sell magic, repair and
//! identify. The `.px-win` (960 x 640) with its head (List / Pictures, "<shop> — <mode>", Close), the player's pack
//! (its four pages) beside the counter's column (the shelf, or what is staged), the detail strip (the picked
//! piece's line, its quote, the how-many field, a repair's ready line), the footer (what the lot costs or brings,
//! the purse, Steal, Sell junk, Clear and the mode's press), and the Yes/No card.
//!
//! Every price, quote and refusal is the server's (the app hands the figures in as `TradeData`); this draws them.
//! The pure words are ported (`TRADE_TITLE`, `trade_gold_text`, `trade_count_text`, `remote_heading`, the detail
//! strip's bits).
//!
//! Departures: a double-click is the app's to time (`DOUBLE_CLICK_MS`); a press answers `Row`. The hover card is not
//! drawn (the detail strip carries the same words). Each list is clipped to its column and scrolled by `scroll` (the app
//! keeps the offsets, clamped by `scroll_max`).

use super::common::{ask, finish, fit, item_row, tile, window, ItemLine, Key, ACT_H};
use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

/// The counter's modes (`MODE_LABEL`'s keys).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Buy,
    Sell,
    SellMagic,
    Repair,
    Identify,
}

impl Mode {
    /// `MODE_LABEL`: the mode's press.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Buy => "Buy",
            Mode::Sell | Mode::SellMagic => "Sell",
            Mode::Repair => "Repair",
            Mode::Identify => "Identify",
        }
    }
    /// `TRADE_TITLE`: the mode whole.
    pub fn title(self) -> &'static str {
        match self {
            Mode::SellMagic => "Sell magic items",
            m => m.label(),
        }
    }
    /// `TRADE_COST_WORD`.
    pub fn cost_word(self) -> &'static str {
        match self {
            Mode::Sell | Mode::SellMagic => "You get",
            _ => "To pay",
        }
    }
}

pub const TRADE_OWN_HEAD: &str = "Your pack";
pub const TRADE_GOLD_WORD: &str = "Your gold";
/// `TRADE_VIEW_WORDS`.
pub const TRADE_VIEW_WORDS: [&str; 2] = ["List", "Pictures"];
/// The pack's four pages (`TAB_LABEL`, in `TABS`' order).
pub const TAB_LABEL: [&str; 4] = ["Weapons & Armor", "Magic Items", "Clothing & Misc", "Ingredients"];
pub const DETAIL_EMPTY: &str = "Click an item to see it and its price here. Double-click to move it.";
pub const PACK_EMPTY: &str = "Nothing here fits this page.";
pub const STAGED_EMPTY: &str = "Nothing staged yet.";
pub const DOUBLE_CLICK_MS: f64 = 500.0;

/// `tradeGoldText`: `"1,840 gold"`, never below nought.
pub fn trade_gold_text(n: f64) -> String {
    let n = if n.is_finite() { n.round().max(0.0) as u64 } else { 0 };
    format!("{} gold", super::inventory::group_thousands(n))
}

/// `tradeCountText`.
pub fn trade_count_text(n: usize) -> String {
    format!("{n} item{}", if n == 1 { "" } else { "s" })
}

/// `remoteHeading`: the counter's column's name.
pub fn remote_heading(mode: Mode) -> &'static str {
    match mode {
        Mode::Buy => "On the shelf",
        Mode::Repair => "At the counter",
        Mode::Identify => "Staged",
        _ => "Staged to sell",
    }
}

/// The window's title: `"<shop> — <mode>"`.
pub fn trade_title(shop: Option<&str>, mode: Mode) -> String {
    format!("{} — {}", shop.unwrap_or("Shop"), mode.title())
}

/// What the detail strip says of a piece (`detailStrip`'s bits), joined with " · ".
pub fn detail_bits(
    line: &ItemLine,
    damage: Option<&str>,
    armour: Option<&str>,
    armor_type: Option<&str>,
    hands: Option<&str>,
    survival: &[String],
) -> String {
    let mut bits: Vec<String> = Vec::new();
    bits.extend(line.material.clone());
    bits.extend(line.word.clone());
    bits.push(format!("{:.2} kg", line.weight));
    if let Some(d) = damage {
        bits.push(format!("Damage {d}"));
    }
    if let Some(a) = armour {
        bits.push(format!("Armour {a}"));
    }
    if let Some(t) = armor_type {
        bits.push(format!("{t} armor"));
    }
    bits.extend(hands.map(String::from));
    bits.extend(survival.iter().cloned());
    bits.into_iter().filter(|b| !b.is_empty()).collect::<Vec<_>>().join(" · ")
}

/// A row on either side.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TradeRow {
    pub line: ItemLine,
    /// What it costs or brings, on its own row.
    pub price: Option<f64>,
    /// A repair's time line and whether it is done (a job not done draws as a ghost).
    pub repair: Option<(String, bool)>,
}

/// The picked piece's strip.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Detail {
    pub line: ItemLine,
    pub bits: String,
    /// `"<label> <price> gold"`.
    pub quote: Option<String>,
    /// The how-many field's text and its most.
    pub qty: Option<(String, u32)>,
    pub ready: Option<String>,
}

/// Which list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Local,
    Remote,
}

/// The counter, one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct TradeData {
    pub shop: Option<String>,
    pub mode: Mode,
    pub grid: bool,
    pub tab: usize,
    pub local: Vec<TradeRow>,
    pub remote: Vec<TradeRow>,
    pub selected: Option<(u64, Side, Detail)>,
    pub lot: f64,
    pub gold: f64,
    /// The Steal press (Buy mode, a keeper who looks away), and whether there is anything to steal.
    pub steal: Option<bool>,
    pub junk: usize,
    /// The mode's press: its word (`Sell` for a quick sale) and whether it acts.
    pub action: (String, bool),
    /// A box: its lines and whether it asks Yes/No.
    pub boxed: Option<(Vec<String>, bool)>,
    /// How far the pack's list and the counter's list are scrolled.
    pub scroll: [f64; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TradeRequest {
    View(bool),
    Tab(usize),
    Row { id: u64, side: Side },
    DetailClose,
    Steal,
    SellJunk,
    Clear,
    Action,
    Close,
    Yes,
    No,
    Outside,
    Inside,
}

fn small(s: &mut Sheet<TradeRequest>, v: &View, r: Rect, word: &str, role: Role, base: Look, req: TradeRequest) {
    let look = Look { on: base.on, disabled: base.disabled, ..if base.disabled { Look::REST } else { v.look_at(r) } };
    s.boxed(r, role, look);
    // the kit's `.act` sets its word in capitals
    s.label(v, r, &word.to_uppercase(), Face::Small, v.kit().ink(role, look));
    if !base.disabled {
        s.hit(r, req);
    }
}

fn sw(v: &View, word: &str) -> f64 {
    (v.measure.width(Face::Small, &word.to_uppercase()) + 24.0).ceil()
}

#[allow(clippy::too_many_arguments)]
fn column(
    s: &mut Sheet<TradeRequest>,
    v: &View,
    r: Rect,
    title: &str,
    rows: &[TradeRow],
    grid: bool,
    side: Side,
    picked: Option<u64>,
    empty: &str,
    scroll: f64,
) -> f64 {
    let k = v.kit();
    s.text(r.x + 2.0, r.y, title.to_uppercase(), Face::Body, k.body(), Align::Left);
    let y0 = r.y + v.measure.line_h(Face::Body);
    s.text(r.x + 2.0, y0, trade_count_text(rows.len()), Face::Small, k.dim(), Align::Left);
    let at = Rect::new(r.x, y0 + v.measure.line_h(Face::Small) + 8.0, r.w, 0.0);
    list(s, v, at, r.bottom(), rows, grid, side, picked, empty, scroll)
}

#[allow(clippy::too_many_arguments)]
fn list(
    s: &mut Sheet<TradeRequest>,
    v: &View,
    at: Rect,
    bottom: f64,
    rows: &[TradeRow],
    grid: bool,
    side: Side,
    picked: Option<u64>,
    empty: &str,
    scroll: f64,
) -> f64 {
    let k = v.kit();
    if rows.is_empty() {
        s.text(at.x + 6.0, at.y + 6.0, empty, Face::Small, k.dim(), Align::Left);
        return 0.0;
    }
    // answers how far the list runs past its view
    let view = Rect::new(at.x, at.y, at.w, bottom - at.y);
    let seen = |r: Rect| r.bottom() > view.y && r.y < view.bottom();
    let top = at.y - scroll.max(0.0);
    s.clip(view);
    if grid {
        // `[data-view="grid"]`: 112px cells, the tile over the name and the price
        let per = ((at.w / 112.0).floor() as usize).max(1);
        let cw = at.w / per as f64;
        let ch = 56.0 + 8.0 + 2.0 * v.measure.line_h(Face::Small) + 6.0;
        for (i, row) in rows.iter().enumerate() {
            let r = Rect::new(at.x + (i % per) as f64 * cw, top + (i / per) as f64 * ch, cw - 4.0, ch - 4.0);
            if !seen(r) {
                continue;
            }
            let on = Some(row.line.id) == picked;
            let look = Look { on, ..v.look_at(r) };
            s.boxed(r, Role::ListRow, look);
            tile(s, v, Rect::new(r.x + (r.w - 56.0) / 2.0, r.y + 4.0, 56.0, 56.0), &row.line, Look::REST);
            let ink = row.line.rarity.map_or(k.ink(Role::ListRow, look), |t| k.tinted(t.color()));
            s.text(
                r.x + r.w / 2.0,
                r.y + 64.0,
                fit(v, Face::Small, &row.line.name_stack(), r.w - 6.0),
                Face::Small,
                ink,
                Align::Centre,
            );
            if let Some(p) = row.price {
                s.text(
                    r.x + r.w / 2.0,
                    r.y + 64.0 + v.measure.line_h(Face::Small),
                    trade_gold_text(p),
                    Face::Small,
                    k.gold(),
                    Align::Centre,
                );
            }
            if row.repair.as_ref().is_some_and(|(_, done)| !done) {
                s.fill(r, c("rgba(10,12,17,0.5)"));
            }
            s.hit(r, TradeRequest::Row { id: row.line.id, side });
        }
        s.unclip();
        return (rows.len().div_ceil(per) as f64 * ch - view.h).max(0.0);
    }
    let rh = 48.0;
    for (i, row) in rows.iter().enumerate() {
        let r = Rect::new(at.x, top + i as f64 * (rh + 2.0), at.w, rh);
        if !seen(r) {
            continue;
        }
        let right = match (&row.repair, row.price) {
            (Some((t, _)), _) => Some(t.clone()),
            (None, Some(p)) => Some(trade_gold_text(p)),
            _ => None,
        };
        item_row(
            s,
            v,
            r,
            &row.line,
            Some(row.line.id) == picked,
            right.as_deref(),
            at.w >= 360.0,
            TradeRequest::Row { id: row.line.id, side },
        );
        if row.repair.as_ref().is_some_and(|(_, done)| !done) {
            s.fill(r, c("rgba(10,12,17,0.5)"));
        }
    }
    s.unclip();
    (rows.len() as f64 * (rh + 2.0) - view.h).max(0.0)
}

/// The width at and under which the two lists stack (src/ui/enhanced/enhancedStyle.js `@media (max-width: 1100px)`).
const STACK_W: f64 = 1100.0;

/// The counter, built.
pub fn sheet(v: &View, d: &TradeData) -> Sheet<TradeRequest> {
    finish(v, lay(v, d).0)
}

/// How far each list (the pack's, the counter's) runs past its view, for the app's scroll clamp.
pub fn scroll_max(v: &View, d: &TradeData) -> [f64; 2] {
    lay(v, d).1
}

fn lay(v: &View, d: &TradeData) -> (Sheet<TradeRequest>, [f64; 2]) {
    let mut s = Sheet::new();
    let k = v.kit();
    s.hit(v.screen(), TradeRequest::Outside);
    let win = window(&mut s, v, 960.0_f64.min(v.w * 0.96), 640.0_f64.min(v.h * 0.86));
    s.hit(win, TradeRequest::Inside);
    // the head: the views at the left, the title centred, Close at the right
    let (head, body) = win.cut_top(54.0);
    s.boxed(head, Role::Header, Look::REST);
    let mut x = head.x + 14.0;
    for (i, word) in TRADE_VIEW_WORDS.iter().enumerate() {
        let w = sw(v, word);
        small(
            &mut s,
            v,
            Rect::new(x, head.y + 11.0, w, 32.0),
            word,
            Role::Button,
            Look::on(d.grid == (i == 1)),
            TradeRequest::View(i == 1),
        );
        x += w + 4.0;
    }
    let cw = sw(v, "Close");
    small(
        &mut s,
        v,
        Rect::new(head.right() - 14.0 - cw, head.y + 9.0, cw, 36.0),
        "Close",
        Role::Button,
        Look::REST,
        TradeRequest::Close,
    );
    let room = head.w - 2.0 * (x - head.x).max(cw + 28.0) - 16.0;
    s.label(
        v,
        head,
        &fit(v, Face::Body, &trade_title(d.shop.as_deref(), d.mode).to_uppercase(), room),
        Face::Body,
        k.brass(),
    );
    // the footer
    let (foot, rest) = body.cut_bottom(ACT_H + 28.0);
    s.fill(Rect::new(foot.x, foot.y, foot.w, 2.0), c("rgba(125,116,96,0.35)"));
    let fy = foot.y + 14.0;
    let sl = v.measure.line_h(Face::Small);
    let mut fx = foot.x + 26.0;
    for (i, (word, value)) in
        [(d.mode.cost_word(), trade_gold_text(d.lot)), (TRADE_GOLD_WORD, trade_gold_text(d.gold))].iter().enumerate()
    {
        s.text(fx, fy, word.to_uppercase(), Face::Small, k.dim(), Align::Left);
        s.text(fx, fy + sl, value.clone(), Face::Small, if i == 0 { k.gold() } else { k.body() }, Align::Left);
        fx += v.measure.width(Face::Small, value).max(v.measure.width(Face::Small, &word.to_uppercase())) + 26.0;
    }
    let mut presses: Vec<(String, Role, Look, TradeRequest)> = Vec::new();
    if let Some(any) = d.steal {
        presses.push(("Steal".into(), Role::Warn, Look::disabled(!any), TradeRequest::Steal));
    }
    if d.junk > 0 {
        presses.push((format!("Sell junk ({})", d.junk), Role::Button, Look::REST, TradeRequest::SellJunk));
    }
    presses.push(("Clear".into(), Role::Button, Look::REST, TradeRequest::Clear));
    presses.push((d.action.0.clone(), Role::Primary, Look::disabled(!d.action.1), TradeRequest::Action));
    let mut px = foot.right() - 26.0;
    for (word, role, look, req) in presses.into_iter().rev() {
        let w = sw(v, &word);
        if px - w < fx {
            break;
        }
        px -= w;
        small(&mut s, v, Rect::new(px, foot.y + 14.0, w, ACT_H - 6.0), &word, role, look, req);
        px -= 8.0;
    }
    // the detail strip (78px, kept filled or not)
    let inner = Rect::new(rest.x + 26.0, rest.y + 18.0, rest.w - 52.0, rest.h - 18.0);
    let (strip, lists) = inner.cut_bottom(78.0);
    let strip = strip.inset(2.0);
    s.boxed(strip, Role::Panel, Look::REST);
    match &d.selected {
        None => {
            s.label(v, strip, &fit(v, Face::Small, DETAIL_EMPTY, strip.w - 20.0), Face::Small, k.dim());
        }
        Some((_, _, det)) => {
            let t = Rect::new(strip.x + 12.0, strip.y + (strip.h - 48.0) / 2.0, 48.0, 48.0);
            tile(&mut s, v, t, &det.line, Look::REST);
            let close_w = sw(v, "Close");
            let close = Rect::new(strip.right() - 12.0 - close_w, strip.y + (strip.h - 34.0) / 2.0, close_w, 34.0);
            small(&mut s, v, close, "Close", Role::Button, Look::REST, TradeRequest::DetailClose);
            let ix = t.right() + 14.0;
            let mut iroom = close.x - ix - 12.0;
            if let Some((text, max)) = &det.qty {
                let f = Rect::new(close.x - 12.0 - 90.0, close.y, 90.0, 34.0);
                s.boxed(f, Role::Input, Look { focus: true, ..Look::REST });
                s.text(
                    f.x + 8.0,
                    f.y + (f.h - sl) / 2.0,
                    format!("{text} / {max}"),
                    Face::Small,
                    k.body(),
                    Align::Left,
                );
                iroom -= 102.0;
            }
            let mut iy = strip.y + 8.0;
            let ink = det.line.rarity.map_or(k.body(), |r| k.tinted(r.color()));
            s.text(ix, iy, fit(v, Face::Small, &det.line.name_stack(), iroom), Face::Small, ink, Align::Left);
            iy += sl;
            s.text(ix, iy, fit(v, Face::Small, &det.bits, iroom), Face::Small, k.tinted(c("#a99b7a")), Align::Left);
            iy += sl;
            for l in [det.quote.as_ref(), det.ready.as_ref()].into_iter().flatten() {
                if iy + sl > strip.bottom() - 4.0 {
                    break;
                }
                s.text(ix, iy, fit(v, Face::Small, l, iroom), Face::Small, k.gold(), Align::Left);
                iy += sl;
            }
        }
    }
    // the two columns
    let lists = Rect::new(lists.x, lists.y, lists.w, lists.h - 10.0);
    let picked_l = d.selected.as_ref().filter(|x| x.1 == Side::Local).map(|x| x.0);
    let picked_r = d.selected.as_ref().filter(|x| x.1 == Side::Remote).map(|x| x.0);
    let heading = remote_heading(d.mode);
    let tabs_of = |s: &mut Sheet<TradeRequest>, lc: Rect, ly: f64| {
        let tabs = Rect::new(lc.x, ly, lc.w, 64.0).columns(2, 4.0);
        for (i, label) in TAB_LABEL.iter().enumerate() {
            let r = Rect::new(tabs[i % 2].x, ly + (i / 2) as f64 * 32.0, tabs[i % 2].w, 30.0);
            let look = Look { on: i == d.tab, ..v.look_at(r) };
            s.boxed(r, Role::Tab, look);
            s.label(v, r, &fit(v, Face::Small, &label.to_uppercase(), r.w - 8.0), Face::Small, k.ink(Role::Tab, look));
            s.hit(r, TradeRequest::Tab(i));
        }
    };
    let bl = v.measure.line_h(Face::Body);
    let (far_l, far_r) = if v.w <= STACK_W {
        // `.packlists` under 1100px: one column, the pack over the counter, scrolled as one (`d.scroll[0]`)
        let rows_h = |rows: &[TradeRow]| match (rows.is_empty(), d.grid) {
            (true, _) => 24.0,
            (false, true) => {
                let per = ((lists.w / 112.0).floor() as usize).max(1);
                rows.len().div_ceil(per) as f64 * (56.0 + 8.0 + 2.0 * sl + 6.0)
            }
            (false, false) => rows.len() as f64 * 50.0 - 2.0,
        };
        let local_rows_at = bl + sl + 6.0 + 70.0;
        let local_h = local_rows_at + rows_h(&d.local) + 18.0;
        let remote_rows_at = bl + sl + 8.0;
        let total = local_h + remote_rows_at + rows_h(&d.remote) + 18.0;
        let scroll = d.scroll[0].clamp(0.0, (total - lists.h).max(0.0));
        let top = lists.y - scroll;
        // a list's rows from `y`, clipped to the view however far they are scrolled
        let rows_at = |s: &mut Sheet<TradeRequest>, y: f64, rows: &[TradeRow], side, picked, empty: &str| {
            let at = Rect::new(lists.x, y.max(lists.y), lists.w, 0.0);
            if at.y < lists.bottom() {
                list(s, v, at, lists.bottom(), rows, d.grid, side, picked, empty, at.y - y);
            }
        };
        // the boxes stand in the lists' padding, so their clip is the lists' grown by it
        let pad = Rect::new(lists.x - 10.0, lists.y - 6.0, lists.w + 20.0, lists.h + 6.0);
        s.clip(pad);
        packcol(&mut s, Rect::new(lists.x, top, lists.w, local_h - 8.0));
        s.clip(lists);
        s.text(lists.x + 2.0, top, TRADE_OWN_HEAD.to_uppercase(), Face::Body, k.body(), Align::Left);
        s.text(lists.x + 2.0, top + bl, trade_count_text(d.local.len()), Face::Small, k.dim(), Align::Left);
        tabs_of(&mut s, lists, top + bl + sl + 6.0);
        rows_at(&mut s, top + local_rows_at, &d.local, Side::Local, picked_l, PACK_EMPTY);
        let ry = top + local_h;
        s.clip(pad);
        packcol(&mut s, Rect::new(lists.x, ry, lists.w, total - local_h - 8.0));
        s.clip(lists);
        s.text(lists.x + 2.0, ry, heading.to_uppercase(), Face::Body, k.body(), Align::Left);
        s.text(lists.x + 2.0, ry + bl, trade_count_text(d.remote.len()), Face::Small, k.dim(), Align::Left);
        s.unclip();
        rows_at(&mut s, ry + remote_rows_at, &d.remote, Side::Remote, picked_r, STAGED_EMPTY);
        let far = (total - lists.h).max(0.0);
        (far, far)
    } else {
        let cols = lists.columns(2, 26.0);
        // the pack: its head, its pages two by two, its rows
        let lc = cols[0];
        packcol(&mut s, lc);
        packcol(&mut s, cols[1]);
        s.text(lc.x + 2.0, lc.y, TRADE_OWN_HEAD.to_uppercase(), Face::Body, k.body(), Align::Left);
        let mut ly = lc.y + bl;
        s.text(lc.x + 2.0, ly, trade_count_text(d.local.len()), Face::Small, k.dim(), Align::Left);
        ly += sl + 6.0;
        tabs_of(&mut s, lc, ly);
        ly += 70.0;
        let at = Rect::new(lc.x, ly, lc.w, 0.0);
        let far_l = list(&mut s, v, at, lc.bottom(), &d.local, d.grid, Side::Local, picked_l, PACK_EMPTY, d.scroll[0]);
        let far_r =
            column(&mut s, v, cols[1], heading, &d.remote, d.grid, Side::Remote, picked_r, STAGED_EMPTY, d.scroll[1]);
        (far_l, far_r)
    };
    if let Some((lines, yes_no)) = &d.boxed {
        s.hit(win, TradeRequest::No);
        if *yes_no {
            ask(&mut s, v, win, lines, ("Yes", TradeRequest::Yes), Some(TradeRequest::No));
        } else {
            ask(&mut s, v, win, lines, ("OK", TradeRequest::No), None);
        }
    }
    (s, [far_l, far_r])
}

/// `.trade-shell .packcol` (the Plus sheet): a list's own box, a faint ground in a 2px brass-grey edge, around the
/// content `r` with the column's padding (6px over, 10px aside).
fn packcol(s: &mut Sheet<TradeRequest>, r: Rect) {
    let b = Rect::new(r.x - 10.0, r.y - 6.0, r.w + 20.0, r.h + 6.0);
    s.fill(b, c("rgba(0,0,0,0.2)"));
    let edge = c("rgba(125,116,96,0.4)");
    s.fill(Rect::new(b.x, b.y, b.w, 2.0), edge);
    s.fill(Rect::new(b.x, b.bottom() - 2.0, b.w, 2.0), edge);
    s.fill(Rect::new(b.x, b.y + 2.0, 2.0, b.h - 4.0), edge);
    s.fill(Rect::new(b.right() - 2.0, b.y + 2.0, 2.0, b.h - 4.0), edge);
}

/// The counter's keys (`onKey`): Y / N / Back / Enter on a box; Back closes; Enter runs the mode's press (or, from
/// the how-many field, moves the picked piece - the app knows which has the focus and passes `in_qty`).
pub fn key(d: &TradeData, k: Key, in_qty: bool) -> Option<TradeRequest> {
    if let Some((_, yes_no)) = &d.boxed {
        return match k {
            Key::Yes if *yes_no => Some(TradeRequest::Yes),
            Key::No | Key::Back => Some(TradeRequest::No),
            Key::Enter if !yes_no => Some(TradeRequest::No),
            _ => None,
        };
    }
    match k {
        Key::Back => Some(TradeRequest::Close),
        Key::Enter if in_qty && d.selected.is_some() => Some(TradeRequest::Row {
            id: d.selected.as_ref().map_or(0, |x| x.0),
            side: d.selected.as_ref().map_or(Side::Local, |x| x.1),
        }),
        Key::Enter => Some(TradeRequest::Action),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::goods::common::{boxes_inside, hits_inside};
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    pub fn sample() -> TradeData {
        let row = |id: u64, n: &str, p: Option<f64>| TradeRow {
            line: ItemLine { id, name: n.into(), weight: 2.0, ..Default::default() },
            price: p,
            repair: None,
        };
        TradeData {
            shop: Some("The Silver Anvil".into()),
            mode: Mode::Buy,
            grid: false,
            tab: 0,
            local: vec![row(1, "Iron Dagger", None), row(2, "Leather Boots", None)],
            remote: vec![row(10, "Steel Longsword", Some(240.0)), row(11, "Chain Helm", Some(130.0))],
            selected: None,
            lot: 240.0,
            gold: 1840.0,
            steal: Some(true),
            junk: 2,
            action: ("Buy".into(), true),
            boxed: None,
            scroll: [0.0; 2],
        }
    }

    #[test]
    fn the_counter_lays_out_inside_and_presses_land() {
        let m = MonoMeasure { glyph: 7.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            for grid in [false, true] {
                let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
                let mut d = sample();
                d.grid = grid;
                d.selected = Some((
                    10,
                    Side::Remote,
                    Detail {
                        line: d.remote[0].line.clone(),
                        bits: "2.00 kg".into(),
                        quote: Some("Price 240 gold".into()),
                        qty: None,
                        ready: None,
                    },
                ));
                let s = sheet(&v, &d);
                assert!(hits_inside(&s, v.screen()));
                assert!(boxes_inside(&s, v.screen()));
                // the stacked lists scroll as one: the counter's ware shows once scrolled to the end
                let mut end = d.clone();
                end.scroll = scroll_max(&v, &d);
                let far = sheet(&v, &end);
                assert!(hits_inside(&far, v.screen()) && boxes_inside(&far, v.screen()));
                for (s, req) in [
                    (&s, TradeRequest::Action),
                    (&s, TradeRequest::Tab(3)),
                    (&far, TradeRequest::Row { id: 10, side: Side::Remote }),
                ] {
                    let (r, _) = s.hits().into_iter().find(|(_, q)| *q == req).unwrap_or_else(|| panic!("{req:?}"));
                    assert_eq!(s.hit_at(r.x + 3.0, r.y + 3.0), Some(req));
                }
            }
        }
    }

    #[test]
    fn a_long_grid_scrolls_inside_its_column() {
        let m = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut d = sample();
        d.grid = true;
        let row = |id: u64| TradeRow {
            line: ItemLine { id, name: format!("Ware {id}"), ..Default::default() },
            ..Default::default()
        };
        d.remote = (10..22).map(row).collect();
        // at 960 the two lists stack and share the pack's scroll
        let col = if v.w <= STACK_W { 0 } else { 1 };
        let far = scroll_max(&v, &d)[col];
        assert!(far > 0.0);
        let last = TradeRequest::Row { id: 21, side: Side::Remote };
        assert!(!sheet(&v, &d).hits().iter().any(|(_, q)| *q == last));
        d.scroll[col] = far;
        let s = sheet(&v, &d);
        assert!(hits_inside(&s, v.screen()) && boxes_inside(&s, v.screen()));
        let (r, _) = s.hits().into_iter().find(|(_, q)| *q == last).expect("the last ware shows");
        assert_eq!(s.hit_at(r.x + 3.0, r.y + 3.0), Some(last));
        // two columns: the first ware has scrolled out (stacked, the twelve fit under the pack's two)
        let first = s.hits().iter().any(|(_, q)| *q == TradeRequest::Row { id: 10, side: Side::Remote });
        assert_eq!(first, col == 0);
    }

    #[test]
    fn a_disabled_action_has_no_hit_and_words_match() {
        let m = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::Enhanced, None), &m);
        let mut d = sample();
        d.action.1 = false;
        d.steal = Some(false);
        let s = sheet(&v, &d);
        assert!(!s.hits().iter().any(|(_, q)| matches!(q, TradeRequest::Action | TradeRequest::Steal)));
        assert_eq!(trade_gold_text(1234.6), "1,235 gold");
        assert_eq!(trade_gold_text(-3.0), "0 gold");
        assert_eq!(trade_count_text(1), "1 item");
        assert_eq!(trade_title(None, Mode::SellMagic), "Shop — Sell magic items");
        assert_eq!(key(&d, Key::Enter, false), Some(TradeRequest::Action));
    }
}
