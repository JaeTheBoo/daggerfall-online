//! The Aurum shop (`src/ui/enhanced/enhancedShop.js`, `shopWindow`): the `.px-shopwin` window - its head (Shop, the
//! Pre-alpha mark, the Aurum balance, Close), the proceeds line, then a scrolled part: the featured carousel (prev,
//! pause, next, its dots, the slide's stage and its words), the section tabs with their counts, the section's ware
//! panels (stage | name, kind, look, tags, the featured window, the price, the state and the press), the day's deals
//! head with the week's deeds, the line the shop says, and the foot (who a purchase is for, the Terms).
//!
//! Prices are DISPLAYED from the state, never computed: the card's own row (a deal's price, a giver's share) and the
//! ware's list price come in, and `ware_state` only picks which the panel says, as `shopWareState` does. The pure
//! parts are ported: `ware_state`, the state words, `aurum_turns_text`, `shop_until_text`, `carousel_turns`,
//! `shop_who_text`, the section and tier words.
//!
//! Departures: a ware's stage (its aura, its effect, its mount, a title on its flame) is a picture the app hands in
//! (`art`), or the ware's name on the stage; the Folios' section is the pass's own sheet
//! ([`crate::menu::enhanced_pass`]), drawn after the panels in a block of [`FOLIOS_H`]; the scrolled part is clipped to its view (`scroll` moves it; the app keeps the offset, clamped by `scroll_max`).

use dfo_ui::TexId;

use super::common::{finish, fit, Key, ACT_H};
use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

// ── the pure parts ───────────────────────────────────────────────────

/// `SHOP_CATEGORY_TEXT`: each section's tab.
pub fn category_text(id: &str) -> Option<&'static str> {
    Some(match id {
        "pass" => "Folios",
        "kills" => "Kill Effects",
        "portals" => "Portal Skins",
        "mounts" => "Mounts",
        "names" => "Name Visuals",
        "auras" => "Auras",
        "armory" => "Aura Armory",
        "bundles" => "Bundles",
        "daily" => "Daily Deals",
        "icons" => "Profile Icons",
        "aurum" => "Aurum",
        _ => return None,
    })
}

/// `SHOP_TIER_TEXT`.
pub fn tier_text(id: &str) -> Option<&'static str> {
    Some(match id {
        "standard" => "Standard",
        "premium" => "Premium",
        "exclusive" => "Exclusive",
        _ => return None,
    })
}

/// `KIND_TEXT` (the effect kind's word is the effect text's, and so the app's).
pub fn kind_text(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "title" => "Title",
        "glyph" => "Glyph",
        "aura" => "Aura",
        "armory" => "Aura Armory",
        "portal" => "Portal skin",
        "mount" => "Mount look",
        "bundle" => "Bundle",
        "icon" => "Profile icon",
        "aurum" => "Aurum pack",
        _ => return None,
    })
}

/// Where the visit's account stands (`flow.stage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Loading,
    Out,
    In,
}

/// The account flow, as much of it as the shop reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Flow {
    pub stage: Stage,
    pub handle: Option<String>,
    /// The shop's card was read, and whether it takes payments.
    pub shop: Option<bool>,
    /// Aurum: open to this account, and its balance.
    pub aurum: Option<(bool, i64)>,
}

/// The card's row for a ware.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WareRow {
    pub held: bool,
    pub sale: bool,
    pub price: Option<i64>,
    pub deal: bool,
    pub cents: Option<i64>,
    /// A buy link stands.
    pub buy: bool,
}

/// A ware: bought with Aurum (anything not a repeatable pack), its list price in Aurum, its money price in cents.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ware {
    pub aurum: bool,
    pub price: i64,
    pub cents: i64,
}

/// What a panel says and offers (`shopWareState`'s `state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WareStateKind {
    Held,
    Reading,
    Out,
    Guest,
    Closed,
    Gone,
    Afford,
    Short,
    Buy,
}

/// `shopWareState`'s answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WareState {
    pub state: WareStateKind,
    pub worn: bool,
    pub price: i64,
    pub list: i64,
    pub deal: bool,
    pub cents: i64,
    pub need: i64,
}

/// `shopWareState`: the row's price where it has one (a deal's, a giver's share), the list's where not.
pub fn ware_state(flow: Option<&Flow>, ware: Ware, row: Option<WareRow>, held_any: bool, worn: bool) -> WareState {
    let (price, list, deal, cents) = if ware.aurum {
        (row.and_then(|r| r.price).unwrap_or(ware.price), ware.price, row.is_some_and(|r| r.deal), 0)
    } else {
        (0, 0, false, row.and_then(|r| r.cents).unwrap_or(ware.cents))
    };
    let st = |state| WareState { state, worn: false, price, list, deal, cents, need: 0 };
    if row.is_some_and(|r| r.held) || (ware.aurum && held_any) {
        return WareState { worn, ..st(WareStateKind::Held) };
    }
    let Some(f) = flow.filter(|f| f.stage != Stage::Loading) else { return st(WareStateKind::Reading) };
    if f.stage != Stage::In {
        return st(WareStateKind::Out);
    }
    if f.handle.as_deref().is_none_or(str::is_empty) {
        return st(WareStateKind::Guest);
    }
    let Some(on) = f.shop else { return st(WareStateKind::Closed) };
    if row.is_some_and(|r| !r.sale) {
        return st(WareStateKind::Gone);
    }
    if ware.aurum {
        return match (row, f.aurum) {
            (Some(_), Some((true, balance))) if balance >= price => st(WareStateKind::Afford),
            (Some(_), Some((true, balance))) => WareState { need: price - balance, ..st(WareStateKind::Short) },
            _ => st(WareStateKind::Closed),
        };
    }
    if !on || !row.is_some_and(|r| r.buy) {
        return st(WareStateKind::Closed);
    }
    st(WareStateKind::Buy)
}

/// A whole number as English writes it (`Intl.NumberFormat`).
pub fn num(n: i64) -> String {
    let s = super::inventory::group_thousands(n.unsigned_abs());
    if n < 0 {
        format!("-{s}")
    } else {
        s
    }
}

/// `stateWords`: the Aurum still needed, Aurum shut, or the state's own words.
pub fn state_words(st: &WareState, in_aurum: bool) -> String {
    match st.state {
        WareStateKind::Short => format!("You need {} more Aurum", num(st.need)),
        WareStateKind::Closed if in_aurum => "Aurum is not open yet".into(),
        WareStateKind::Held => "Owned".into(),
        WareStateKind::Gone => "No longer sold".into(),
        WareStateKind::Closed => "Not on sale yet".into(),
        WareStateKind::Guest => "Needs a username".into(),
        WareStateKind::Out => "Sign in to buy".into(),
        _ => String::new(),
    }
}

/// `aurumTurnsText`: how long until the day's deals turn.
pub fn aurum_turns_text(until_ms: f64, now_ms: f64) -> String {
    let min = ((until_ms - now_ms) / 60_000.0).ceil().max(1.0) as i64;
    let h = min / 60;
    if h > 0 {
        format!("New deals in {h} h {} min", min % 60)
    } else {
        format!("New deals in {min} min")
    }
}

/// A date as a panel says it, in UTC, as the English locale writes it: `"Nov 12"` (`dayText`).
pub fn day_text(ms: f64) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    // days since 1970-01-01 to a civil date (Howard Hinnant's days_from_civil, inverted)
    let z = (ms / 86_400_000.0).floor() as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{} {d}", MONTHS[(m - 1) as usize])
}

/// `shopUntilText`: how long a featured window has left.
pub fn shop_until_text(until_ms: f64, limited: bool, now_ms: f64) -> String {
    let days = ((until_ms - now_ms) / 86_400_000.0).ceil() as i64;
    let left = if days <= 1 { "Ends today".to_string() } else { format!("{days} days left") };
    if limited {
        format!("Limited: sold only until {}. {left}.", day_text(until_ms - 1.0))
    } else {
        format!("Featured until {}. {left}.", day_text(until_ms - 1.0))
    }
}

/// `CAROUSEL_TURN_MS`.
pub const CAROUSEL_TURN_MS: f64 = 8000.0;

/// The carousel's state (`carouselTurns`' argument).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Carousel {
    pub n: usize,
    pub paused: bool,
    pub reduced: bool,
    pub hovered: bool,
    pub focused_in: bool,
    pub since: f64,
    pub hidden: bool,
}

/// `carouselTurns`: two slides or more, nobody holding it, shown long enough.
pub fn carousel_turns(c: Carousel, now_ms: f64) -> bool {
    c.n > 1
        && !c.paused
        && !c.reduced
        && !c.hovered
        && !c.focused_in
        && !c.hidden
        && now_ms - c.since >= CAROUSEL_TURN_MS
}

/// `shopWhoText`: who a purchase is for, or why nothing can be bought.
pub fn shop_who_text(flow: Option<&Flow>) -> String {
    let Some(f) = flow.filter(|f| f.stage != Stage::Loading) else { return "Reading your account...".into() };
    if f.stage != Stage::In {
        return "Sign in from your profile to buy.".into();
    }
    if f.shop.is_none() {
        return "The shop could not be read. Open it again when you are online.".into();
    }
    let Some(handle) = f.handle.as_deref().filter(|h| !h.is_empty()) else {
        return "A guest account cannot buy. Add a username from your profile first.".into();
    };
    if f.shop != Some(true) && !f.aurum.is_some_and(|a| a.0) {
        return "The shop does not take payments yet.".into();
    }
    format!("Purchases go to the account {handle}, for every character on it.")
}

pub const PROCEEDS: &str = "All proceeds go to the costs of developing DFO Online.";
pub const COSMETIC: &str = "Every item is cosmetic. It gives no power in the game.";
pub const TAG_ACCOUNT: &str = "Every character on your account";
pub const TAG_PRE_ALPHA: &str = "Pre-alpha only";
pub const DEALS_LINE: &str = "Each costs a quarter less today. New deals come each day at midnight UTC.";
pub const DEEDS_LINE: &str = "Each deed pays once a week. A new week starts on Monday, UTC.";

// ── the state ────────────────────────────────────────────────────────

/// What a panel's press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// Follow the buy link (a money price).
    Buy,
    /// Buy for Aurum (a second press confirms; `armed` says the first was made).
    BuyAurum,
    Wear,
    GetAurum,
}

/// One ware's panel, as the app words it from the card.
#[derive(Debug, Clone, PartialEq)]
pub struct WarePanel {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub look: String,
    /// `"standard"`, `"premium"`, `"exclusive"`.
    pub tier: Option<String>,
    pub pre_alpha: bool,
    /// The window's tag ("Featured", "Limited", "Today's deal") and its line.
    pub window: Option<(String, String, bool)>,
    pub art: Option<TexId>,
    pub state: WareState,
    pub in_aurum: bool,
    /// The money price as the card writes it (`shopPriceText`), for a pack.
    pub money: Option<String>,
    /// The press's word and what it does.
    pub press: Option<(String, Press)>,
    pub armed: bool,
}

/// The day's deals head.
#[derive(Debug, Clone, PartialEq)]
pub struct DealsHead {
    pub turns: String,
    /// Each deed's words and its pay (`"+50 Aurum"` or `"Done this week"`) and whether it is done.
    pub deeds: Vec<(String, String, bool)>,
}

/// The shop, one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct ShopData {
    /// The balance chip: Aurum held (owing when below nought).
    pub balance: Option<i64>,
    pub sections: Vec<(String, usize)>,
    pub section: usize,
    pub carousel: Vec<WarePanel>,
    pub slide: usize,
    pub paused: bool,
    pub panels: Vec<WarePanel>,
    pub deals: Option<DealsHead>,
    pub say: Option<(String, bool)>,
    pub who: String,
    pub scroll: f64,
    /// The season's Folios, while a season is shown.
    pub folios: Option<crate::menu::enhanced_pass::PassData>,
}

/// The Folios' block in the scrolled part.
pub const FOLIOS_H: f64 = 1100.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShopRequest {
    Close,
    Prev,
    Next,
    Pause,
    Slide(usize),
    Section(usize),
    Press { id: String, press: Press },
    Terms,
    Outside,
    Inside,
    Folio(crate::menu::enhanced_pass::PassRequest),
}

fn tier_color(t: &str) -> &'static str {
    match t {
        "premium" => "#e0b8ff",
        "exclusive" => "#ffd27a",
        _ => "#b8d8ff",
    }
}

/// One ware: its stage at the left, its words at the right (`.sh-ware`), in `r`.
fn ware(s: &mut Sheet<ShopRequest>, v: &View, r: Rect, w: &WarePanel) {
    let k = v.kit();
    s.boxed(r, Role::Panel, Look::REST);
    let inner = r.inset(12.0);
    let stage_w = (inner.w * 0.5).max(160.0).min(inner.w * 0.6).floor();
    let (stage, info) = inner.cut_left(stage_w);
    s.boxed(stage, Role::Well, Look::REST);
    if let Some(t) = &w.tier {
        let glow = if t == "exclusive" {
            "rgba(255,190,80,0.12)"
        } else if t == "premium" {
            "rgba(190,120,255,0.12)"
        } else {
            "rgba(0,0,0,0)"
        };
        s.fill(stage.inset(2.0), c(glow));
    }
    match w.art {
        Some(tex) => {
            let side = (stage.h - 24.0).min(stage.w - 24.0).min(148.0);
            s.image(stage.centre(side, side), tex);
        }
        None => s.label(v, stage, &fit(v, Face::Body, &w.name, stage.w - 20.0), Face::Body, k.tinted(c("#ffe2a8"))),
    }
    let x = info.x + 16.0;
    let iw = info.w - 16.0;
    let mut y = info.y;
    let lh = v.measure.line_h(Face::Small);
    s.text(x, y, fit(v, Face::Body, &w.name, iw), Face::Body, k.tinted(c("#f4ecd8")), Align::Left);
    y += v.measure.line_h(Face::Body);
    s.text(x, y, fit(v, Face::Small, &w.kind.to_uppercase(), iw), Face::Small, k.tinted(c("#d8b56a")), Align::Left);
    y += lh + 6.0;
    let buy_h = ACT_H + 4.0 + lh;
    for l in v.measure.wrap(Face::Small, &w.look, iw) {
        if y + lh > info.bottom() - buy_h - lh - 8.0 {
            break;
        }
        s.text(x, y, l, Face::Small, k.tinted(c("#e2dccd")), Align::Left);
        y += lh;
    }
    y += 6.0;
    // the tags: the tier, Pre-alpha, every character, the window's
    let mut tags: Vec<(String, &str)> = Vec::new();
    if let Some(t) = w.tier.as_deref().and_then(tier_text) {
        tags.push((t.to_uppercase(), tier_color(w.tier.as_deref().unwrap_or(""))));
    }
    if let Some((tag, _, limited)) = &w.window {
        tags.push((tag.clone(), if *limited { "#ffb08f" } else { "#ffd27a" }));
    }
    if w.pre_alpha {
        tags.push((TAG_PRE_ALPHA.into(), "#d6b8ff"));
    }
    tags.push((TAG_ACCOUNT.into(), "#e2dccd"));
    let mut tx = x;
    for (t, col) in tags {
        let tw = v.measure.width(Face::Small, &t) + 16.0;
        if tx + tw > x + iw {
            tx = x;
            y += lh + 10.0;
        }
        if y + lh + 6.0 > info.bottom() - buy_h {
            break;
        }
        let tr = Rect::new(tx, y, tw, lh + 6.0);
        s.boxed(tr, Role::Chip, Look::REST);
        s.text(tx + 8.0, y + 3.0, t, Face::Small, k.tinted(c(col)), Align::Left);
        tx += tw + 6.0;
    }
    if let Some((_, line, limited)) = &w.window {
        let ly = y + lh + 12.0;
        if ly + lh < info.bottom() - buy_h {
            s.text(
                x,
                ly,
                fit(v, Face::Small, line, iw),
                Face::Small,
                k.tinted(c(if *limited { "#ff9a7a" } else { "#ffd27a" })),
                Align::Left,
            );
        }
    }
    // the buy row, at the foot: price (the list's struck beside a lower one), state, press
    let by = info.bottom() - ACT_H;
    let held = w.state.state == WareStateKind::Held;
    let price = if w.in_aurum { format!("{} Aurum", num(w.state.price)) } else { w.money.clone().unwrap_or_default() };
    let pface = if held { Face::Small } else { Face::Body };
    let mut px = x;
    s.text(
        px,
        by + (ACT_H - v.measure.line_h(pface)) / 2.0,
        price.clone(),
        pface,
        k.tinted(c(if w.in_aurum { "#ffe29a" } else { "#fff4e0" })),
        Align::Left,
    );
    px += v.measure.width(pface, &price) + 10.0;
    if w.in_aurum && w.state.price < w.state.list && !held {
        let was = num(w.state.list);
        let wy = by + (ACT_H - lh) / 2.0;
        s.text(px, wy, was.clone(), Face::Small, k.dim(), Align::Left);
        let ww = v.measure.width(Face::Small, &was);
        s.fill(Rect::new(px, wy + lh / 2.0 - 1.0, ww, 1.0), k.dim().color);
        px += ww + 10.0;
    }
    let words = state_words(&w.state, w.in_aurum);
    if let Some((word, press)) = &w.press {
        let bw = (v.measure.width(Face::Small, word) + 36.0).ceil().min(x + iw - px);
        let br = Rect::new(x + iw - bw, by, bw, ACT_H);
        let role = if *press == Press::Wear { Role::Button } else { Role::Primary };
        let look = Look { on: w.armed, ..v.look_at(br) };
        s.boxed(br, role, look);
        s.label(
            v,
            br,
            &fit(v, Face::Small, word, bw - 8.0),
            Face::Small,
            if w.armed { k.gold() } else { k.ink(role, look) },
        );
        s.hit(br, ShopRequest::Press { id: w.id.clone(), press: *press });
    }
    if !words.is_empty() {
        let col = match w.state.state {
            WareStateKind::Held => "#9fe8b4",
            WareStateKind::Short => "#ffb08f",
            _ => "#9a9486",
        };
        s.text(x, by - lh - 2.0, fit(v, Face::Small, &words, iw), Face::Small, k.tinted(c(col)), Align::Left);
    }
}

/// The shop, built.
pub fn sheet(v: &View, d: &ShopData) -> Sheet<ShopRequest> {
    finish(v, lay(v, d).0)
}

/// The shop laid out, with how far its scrolled part runs past its view.
fn lay(v: &View, d: &ShopData) -> (Sheet<ShopRequest>, f64) {
    let mut s = Sheet::new();
    let k = v.kit();
    s.hit(v.screen(), ShopRequest::Outside);
    let win = super::common::window(&mut s, v, 840.0_f64.min(v.w * 0.95), 820.0_f64.min(v.h * 0.92));
    s.hit(win, ShopRequest::Inside);
    let body = Rect::new(win.x + 18.0, win.y + 14.0, win.w - 36.0, win.h - 26.0);
    // the head
    let lh = v.measure.line_h(Face::Small);
    let th = v.measure.line_h(Face::Title);
    s.text(body.x + 2.0, body.y, "SHOP", Face::Title, k.tinted(c("#efe8d6")), Align::Left);
    let mut hx = body.x + 2.0 + v.measure.width(Face::Title, "SHOP") + 12.0;
    let pa = "PRE-ALPHA";
    let pw = v.measure.width(Face::Small, pa) + 14.0;
    let pr = Rect::new(hx, body.y + (th - lh - 4.0) / 2.0, pw, lh + 4.0);
    s.boxed(pr, Role::Chip, Look::REST);
    s.text(hx + 7.0, pr.y + 2.0, pa, Face::Small, k.tinted(c("#f3cf86")), Align::Left);
    hx += pw + 10.0;
    let cw = (v.measure.width(Face::Small, "Close") + 32.0).ceil();
    let close = Rect::new(body.right() - cw, body.y + (th - 40.0) / 2.0, cw, 40.0);
    let look = v.look_at(close);
    s.boxed(close, Role::Button, look);
    s.label(v, close, "Close", Face::Small, k.ink(Role::Button, look));
    s.hit(close, ShopRequest::Close);
    if let Some(b) = d.balance {
        let word = format!("{} Aurum", num(b));
        let bw = v.measure.width(Face::Small, &word) + 20.0;
        let br = Rect::new(close.x - 10.0 - bw, body.y + (th - 30.0) / 2.0, bw, 30.0);
        if br.x > hx {
            s.boxed(br, Role::Chip, Look::REST);
            s.label(v, br, &word, Face::Small, k.tinted(c(if b < 0 { "#ff9a7a" } else { "#ffe29a" })));
        }
    }
    let mut y = body.y + th.max(40.0) + 10.0;
    s.fill(Rect::new(body.x, y - 4.0, body.w, 2.0), c("rgba(125,116,96,0.45)"));
    // the proceeds line
    let ph = 2.0 * lh + 16.0;
    let pr = Rect::new(body.x, y + 4.0, body.w, ph);
    s.boxed(pr, Role::Panel, Look::REST);
    s.fill(Rect::new(pr.x, pr.y, 4.0, pr.h), c("#c08a3e"));
    s.text(
        pr.x + 14.0,
        pr.y + 8.0,
        fit(v, Face::Small, PROCEEDS, pr.w - 24.0),
        Face::Small,
        k.tinted(c("#fff4e0")),
        Align::Left,
    );
    s.text(
        pr.x + 14.0,
        pr.y + 8.0 + lh,
        fit(v, Face::Small, COSMETIC, pr.w - 24.0),
        Face::Small,
        k.tinted(c("#e2dccd")),
        Align::Left,
    );
    y = pr.bottom() + 10.0;
    // the foot: the say line and who it is for
    let foot_h = 2.0 * lh + 10.0 + if d.say.is_some() { lh + 4.0 } else { 0.0 };
    let foot = Rect::new(body.x, body.bottom() - foot_h, body.w, foot_h);
    let mut fy = foot.y;
    if let Some((word, bad)) = &d.say {
        s.text(
            foot.x,
            fy,
            fit(v, Face::Small, word, foot.w),
            Face::Small,
            k.tinted(c(if *bad { "#e8a49c" } else { "#9fe8b4" })),
            Align::Left,
        );
        fy += lh + 4.0;
    }
    s.fill(Rect::new(foot.x, fy, foot.w, 1.0), c("rgba(125,116,96,0.35)"));
    s.text(foot.x, fy + 5.0, fit(v, Face::Small, &d.who, foot.w), Face::Small, k.tinted(c("#e2dccd")), Align::Left);
    let terms = "Terms of Service";
    let tr = Rect::new(foot.x, fy + 5.0 + lh, v.measure.width(Face::Small, terms), lh);
    s.text(tr.x, tr.y, terms, Face::Small, k.tinted(c("#f3cf86")), Align::Left);
    s.hit(tr, ShopRequest::Terms);
    // the scrolled part: blocks laid top to bottom, cut to its view
    let view = Rect::new(body.x, y, body.w, foot.y - 8.0 - y);
    let top = view.y - d.scroll.max(0.0);
    let mut by = top;
    let shows = |r: Rect| r.bottom() > view.y && r.y < view.bottom();
    s.clip(view);
    if !d.carousel.is_empty() {
        let at = d.slide.min(d.carousel.len() - 1);
        let ctrl = Rect::new(view.x, by, view.w, 36.0);
        if shows(ctrl) {
            let mut x = ctrl.x + 10.0;
            for (word, req) in [
                ("<", ShopRequest::Prev),
                (if d.paused { "Play" } else { "Pause" }, ShopRequest::Pause),
                (">", ShopRequest::Next),
            ] {
                let w = if word.len() == 1 { 44.0 } else { (v.measure.width(Face::Small, word) + 24.0).ceil() };
                let r = Rect::new(if word == ">" { ctrl.right() - 10.0 - w } else { x }, ctrl.y, w, 36.0);
                let look = v.look_at(r);
                s.boxed(r, Role::Button, look);
                s.label(v, r, &word.to_uppercase(), Face::Small, k.ink(Role::Button, look));
                s.hit(r, req);
                x += w + 6.0;
            }
            let dots_w = d.carousel.len() as f64 * 26.0;
            let mut dx = ctrl.x + (ctrl.w - dots_w) / 2.0;
            for i in 0..d.carousel.len() {
                let r = Rect::new(dx, ctrl.y + 6.0, 24.0, 24.0);
                let col = c(if i == at { "#f3cf86" } else { "#c9a55a" });
                super::common::diamond(&mut s, r.x + 12.0, r.y + 12.0, 12.0, col, i == at);
                s.hit(r, ShopRequest::Slide(i));
                dx += 26.0;
            }
        }
        by += 42.0;
        let slide_h = 280.0_f64.min(view.h - 42.0).max(200.0);
        let r = Rect::new(view.x, by, view.w, slide_h);
        if shows(r) {
            ware(&mut s, v, r, &d.carousel[at]);
        }
        by += slide_h + 12.0;
    }
    // the section tabs
    let tabs_x0 = view.x;
    let mut tx = tabs_x0;
    let mut row_y = by;
    for (i, (label, n)) in d.sections.iter().enumerate() {
        let word = label.to_uppercase();
        let w = v.measure.width(Face::Small, &word) + v.measure.width(Face::Small, &n.to_string()) + 28.0;
        if tx + w > view.right() {
            tx = tabs_x0;
            row_y += 40.0;
        }
        let r = Rect::new(tx, row_y, w, 40.0);
        if shows(r) {
            let on = i == d.section;
            let look = Look { on, ..v.look_at(r) };
            s.boxed(r, Role::Tab, look);
            let ink = if on || look.hover { k.gold() } else { k.ink(Role::Tab, Look::REST) };
            s.text(r.x + 10.0, r.y + (40.0 - lh) / 2.0, word, Face::Small, ink, Align::Left);
            s.text(r.right() - 10.0, r.y + (40.0 - lh) / 2.0, n.to_string(), Face::Small, k.dim(), Align::Right);
            s.hit(r, ShopRequest::Section(i));
        }
        tx += w + 4.0;
    }
    by = row_y + 52.0;
    if let Some(dh) = &d.deals {
        let rows = dh.deeds.len().div_ceil(2).max(1);
        let h = 14.0 + v.measure.line_h(Face::Body) + lh + 14.0 + lh + 6.0 + rows as f64 * (lh + 18.0) + 8.0;
        let r = Rect::new(view.x, by, view.w, h);
        if shows(r) {
            s.boxed(r, Role::Panel, Look::REST);
            let mut yy = r.y + 12.0;
            s.text(r.x + 14.0, yy, "Today's deals", Face::Body, k.tinted(c("#ffe2a8")), Align::Left);
            s.text(r.right() - 14.0, yy + 4.0, dh.turns.clone(), Face::Small, k.tinted(c("#9fdcff")), Align::Right);
            yy += v.measure.line_h(Face::Body);
            s.text(
                r.x + 14.0,
                yy,
                fit(v, Face::Small, DEALS_LINE, r.w - 28.0),
                Face::Small,
                k.tinted(c("#e2dccd")),
                Align::Left,
            );
            yy += lh + 12.0;
            s.text(r.x + 14.0, yy, "THIS WEEK'S DEEDS", Face::Small, k.tinted(c("#d8b56a")), Align::Left);
            yy += lh + 6.0;
            let cols = Rect::new(r.x + 14.0, yy, r.w - 28.0, 0.0).columns(2, 6.0);
            for (i, (name, pay, done)) in dh.deeds.iter().enumerate() {
                let cr = Rect::new(cols[i % 2].x, yy + (i / 2) as f64 * (lh + 18.0), cols[i % 2].w, lh + 12.0);
                s.boxed(cr, Role::Chip, Look::REST);
                s.text(
                    cr.x + 10.0,
                    cr.y + 6.0,
                    fit(v, Face::Small, name, cr.w * 0.6),
                    Face::Small,
                    if *done { k.dim() } else { k.body() },
                    Align::Left,
                );
                s.text(
                    cr.right() - 10.0,
                    cr.y + 6.0,
                    pay.clone(),
                    Face::Small,
                    k.tinted(c(if *done { "#9fe8b4" } else { "#ffe29a" })),
                    Align::Right,
                );
            }
        }
        by += h + 12.0;
    }
    let two = view.w >= 1000.0;
    let pw = if two { (view.w - 12.0) / 2.0 } else { view.w };
    let ph = 260.0;
    for (i, p) in d.panels.iter().enumerate() {
        let r = if two {
            Rect::new(view.x + (i % 2) as f64 * (pw + 12.0), by + (i / 2) as f64 * (ph + 12.0), pw, ph)
        } else {
            Rect::new(view.x, by + i as f64 * (ph + 12.0), pw, ph)
        };
        if shows(r) {
            ware(&mut s, v, r, p);
        }
    }
    let rows = if two { d.panels.len().div_ceil(2) } else { d.panels.len() };
    let mut end = by + rows as f64 * (ph + 12.0);
    if let Some(pd) = &d.folios {
        let r = Rect::new(view.x, end, view.w, FOLIOS_H);
        if shows(r) {
            s.extend(crate::menu::enhanced_pass::sheet(v, r, pd).map(ShopRequest::Folio));
        }
        end += FOLIOS_H + 12.0;
    }
    s.unclip();
    (s, (end - top - view.h).max(0.0))
}

/// How far the scrolled part runs (for the app's scroll clamp): its content's height less its view's.
pub fn scroll_max(v: &View, d: &ShopData) -> f64 {
    lay(v, d).1
}

/// Back closes the shop; the arrows turn the carousel.
pub fn key(k: Key) -> Option<ShopRequest> {
    match k {
        Key::Back => Some(ShopRequest::Close),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::goods::common::{boxes_inside, hits_inside};
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    fn flow() -> Flow {
        Flow { stage: Stage::In, handle: Some("aldric".into()), shop: Some(true), aurum: Some((true, 900)) }
    }

    pub fn panel(id: &str, price: i64) -> WarePanel {
        let st = ware_state(
            Some(&flow()),
            Ware { aurum: true, price, cents: 0 },
            Some(WareRow { sale: true, price: Some(price * 3 / 4), deal: true, ..Default::default() }),
            false,
            false,
        );
        WarePanel {
            id: id.into(),
            name: "Eternal Flame".into(),
            kind: "Aura".into(),
            look: "A cape of blue-violet fire on your back.".into(),
            tier: Some("premium".into()),
            pre_alpha: true,
            window: Some(("Today's deal".into(), String::new(), false)),
            art: None,
            state: st,
            in_aurum: true,
            money: None,
            press: Some((format!("Buy for {} Aurum", num(st.price)), Press::BuyAurum)),
            armed: false,
        }
    }

    pub fn sample() -> ShopData {
        ShopData {
            balance: Some(900),
            sections: vec![("Daily Deals".into(), 3), ("Auras".into(), 4), ("Bundles".into(), 3)],
            section: 1,
            carousel: vec![panel("aura:eternal", 1200), panel("title:genesis", 800)],
            slide: 0,
            paused: false,
            panels: vec![panel("aura:dominion", 600)],
            deals: None,
            say: Some(("Bought.".into(), false)),
            who: shop_who_text(Some(&flow())),
            scroll: 0.0,
            folios: None,
        }
    }

    #[test]
    fn the_state_follows_the_js() {
        let f = Flow { aurum: Some((true, 600)), ..flow() };
        let w = Ware { aurum: true, price: 1000, cents: 0 };
        let row = WareRow { sale: true, price: Some(750), deal: true, ..Default::default() };
        let st = ware_state(Some(&f), w, Some(row), false, false);
        assert_eq!((st.state, st.price, st.list, st.deal), (WareStateKind::Short, 750, 1000, true));
        assert_eq!(st.need, 150);
        assert_eq!(state_words(&st, true), "You need 150 more Aurum");
        assert_eq!(ware_state(Some(&f), w, Some(row), true, true).state, WareStateKind::Held);
        assert_eq!(ware_state(None, w, None, false, false).state, WareStateKind::Reading);
        let pack = Ware { aurum: false, price: 0, cents: 499 };
        assert_eq!(
            ware_state(Some(&f), pack, Some(WareRow { sale: true, buy: true, ..Default::default() }), false, false)
                .state,
            WareStateKind::Buy
        );
        assert_eq!(aurum_turns_text(3_600_000.0 * 2.0 + 60_000.0 * 5.0, 0.0), "New deals in 2 h 5 min");
        assert_eq!(day_text(1_763_000_000_000.0), "Nov 13");
        assert!(carousel_turns(Carousel { n: 2, since: 0.0, ..Default::default() }, 8000.0));
        assert!(!carousel_turns(Carousel { n: 2, since: 1.0, ..Default::default() }, 8000.0));
    }

    #[test]
    fn the_wares_scroll_into_view() {
        let m = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut d = sample();
        let far = scroll_max(&v, &d);
        assert!(far > 0.0);
        let buy = |s: &Sheet<ShopRequest>| {
            s.hits().iter().any(|(_, q)| matches!(q, ShopRequest::Press { id, .. } if id == "aura:dominion"))
        };
        assert!(!buy(&sheet(&v, &d)));
        d.scroll = far;
        let s = sheet(&v, &d);
        assert!(hits_inside(&s, v.screen()) && boxes_inside(&s, v.screen()));
        assert!(buy(&s));
    }

    #[test]
    fn the_shop_lays_out_inside_and_presses_land() {
        let m = MonoMeasure { glyph: 7.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0), (1280.0, 900.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let s = sheet(&v, &sample());
            assert!(hits_inside(&s, v.screen()));
            assert!(boxes_inside(&s, v.screen()));
            for req in [ShopRequest::Close, ShopRequest::Next] {
                let (r, _) = s.hits().into_iter().find(|(_, q)| *q == req).expect("press");
                assert_eq!(s.hit_at(r.x + 3.0, r.y + 3.0), Some(req));
            }
        }
    }
}
