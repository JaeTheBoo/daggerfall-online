//! What the shop's Folios offer, from the account's card as it stands (`src/ui/enhanced/enhancedPass.js`
//! passShownSeason, passItemsIn, passCannot, passItemState, passUnlockState). The window that says it is dfo-ui-enhanced
//! `menu::enhanced_pass`; the pass law (the seasons, the pages, the buy's block) is dfo-trades `pass`.

use dfo_items::js::{to_number, truthy};
use dfo_motor::jsmath::max;
use dfo_trades::pass::{
    pass_buy_block, pass_item_of, pass_panels_of, pass_season_by_id, pass_season_shown, pass_spent_on,
    pass_tracks_open, Season, PASS_PREMIUM_AURUM, PASS_TRACKS,
};
use serde_json::Value;

/// What an item, or the Gilded Folio's unlock, offers: `state` is `held`, `afford`, `short` (`need` more Aurum),
/// `panel` (its page shut: `need` more spent in its folio), `track`, `soon`, `item`, or why nobody can buy here
/// (`reading`, `out`, `guest`, `closed`).
#[derive(Clone, Debug, PartialEq)]
pub struct FolioState {
    pub state: &'static str,
    pub price: f64,
    pub need: Option<f64>,
}

/// One item a season's folios hold (`passItemsIn`'s `{ grant, aurum, track, panel }`).
#[derive(Clone, Debug, PartialEq)]
pub struct FolioItem {
    pub grant: &'static str,
    pub aurum: f64,
    pub track: &'static str,
    pub panel: usize,
}

/// `passShownSeason(flow, nowMs)`: the card's season, else the one the calendar shows.
pub fn pass_shown_season(flow: &Value, now_ms: f64) -> Option<&'static Season> {
    flow.pointer("/pass/season")
        .and_then(Value::as_str)
        .and_then(pass_season_by_id)
        .or_else(|| pass_season_shown(now_ms))
}

/// `passItemsIn(season)`: every item its folios hold, in their order.
pub fn pass_items_in(season: &str) -> Vec<FolioItem> {
    PASS_TRACKS
        .iter()
        .flat_map(|&track| {
            pass_panels_of(season, track).iter().enumerate().flat_map(move |(panel, p)| {
                p.items.iter().map(move |it| FolioItem { grant: it.grant, aurum: it.aurum, track, panel })
            })
        })
        .collect()
}

/// `passCannot(flow)`: why nobody can buy here, or None.
pub fn pass_cannot(flow: &Value) -> Option<&'static str> {
    if !truthy(Some(flow)) || flow.get("stage").and_then(Value::as_str) == Some("loading") {
        return Some("reading");
    }
    if flow.get("stage").and_then(Value::as_str) != Some("in") {
        return Some("out");
    }
    if !truthy(flow.pointer("/account/handle")) {
        return Some("guest");
    }
    if !truthy(flow.pointer("/pass/open")) || !truthy(flow.pointer("/aurum/open")) {
        return Some("closed");
    }
    None
}

/// `cardFor(flow, season)`: the account's card for a season.
fn card_for<'a>(flow: &'a Value, season: &str) -> Option<&'a Value> {
    let card = flow.get("pass")?;
    (card.get("season").and_then(Value::as_str) == Some(season)).then_some(card)
}

/// `boughtOf(flow, season)`: the grants bought (only strings can match a grant).
fn bought_of(flow: &Value, season: &str) -> Vec<String> {
    card_for(flow, season)
        .and_then(|c| c.get("bought"))
        .and_then(Value::as_array)
        .map(|b| b.iter().filter_map(|g| g.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

/// `pay(flow, price)`: afford or short, off the Aurum balance (a debt counts).
fn pay(flow: &Value, price: f64) -> FolioState {
    let bal = to_number(flow.pointer("/aurum/balance"));
    let bal = if bal.is_nan() || bal == 0.0 { 0.0 } else { bal };
    if bal >= price {
        FolioState { state: "afford", price, need: None }
    } else {
        FolioState { state: "short", price, need: Some(price - bal) }
    }
}

fn premium_held(flow: &Value) -> bool {
    flow.pointer("/pass/tracks/premium") == Some(&Value::Bool(true))
}

/// `passItemState(flow, season, grant, nowMs)`.
pub fn pass_item_state(flow: &Value, season: &str, grant: &str, now_ms: f64) -> FolioState {
    let at = pass_item_of(season, grant);
    let price = at.as_ref().map_or(0.0, |a| a.aurum);
    let bought = bought_of(flow, season);
    if bought.iter().any(|b| b == grant) {
        return FolioState { state: "held", price, need: None };
    }
    let no = pass_cannot(flow).or_else(|| card_for(flow, season).is_none().then_some("closed"));
    if let Some(no) = no {
        return FolioState { state: no, price, need: None };
    }
    let block = pass_buy_block(season, grant, premium_held(flow), &bought, now_ms);
    if let (Some("panel"), Some(at)) = (block, &at) {
        let open = pass_panels_of(season, at.track)[at.panel].open;
        return FolioState {
            state: "panel",
            price,
            need: Some(max(0.0, open - pass_spent_on(season, at.track, &bought))),
        };
    }
    match block {
        Some(b) => FolioState { state: b, price, need: None },
        None => pay(flow, price),
    }
}

/// `passUnlockState(flow, season, nowMs)`: the Gilded Folio's unlock.
pub fn pass_unlock_state(flow: &Value, season: &str, now_ms: f64) -> FolioState {
    let price = PASS_PREMIUM_AURUM.iter().find(|(s, _)| *s == season).map_or(0.0, |(_, p)| *p);
    if card_for(flow, season).is_some_and(|c| c.pointer("/tracks/premium") == Some(&Value::Bool(true))) {
        return FolioState { state: "held", price, need: None };
    }
    let no = pass_cannot(flow).or_else(|| card_for(flow, season).is_none().then_some("closed"));
    if let Some(no) = no {
        return FolioState { state: no, price, need: None };
    }
    if pass_tracks_open(pass_season_by_id(season), now_ms) {
        pay(flow, price)
    } else {
        FolioState { state: "soon", price, need: None }
    }
}
