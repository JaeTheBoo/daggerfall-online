//! Player-to-player trade as the client shows and sends it (`src/net/tradeSession.js`): how near two bodies must
//! stand, why a trade ended in the player's words, and whether an offer fits the one frame (and the commit) it rides.
//!
//! The session's state machine and the asks' manager stay with the JS host for now; the frames they send are
//! `dfo-wire`'s and `dfo-net`'s.

use dfo_motor::jsmath::hypot3;
use serde_json::{Map, Value};

use crate::js::{js_len, num_text};

// shortcut: private copies of src/net/wire.js TRADE_FRAME_MAX, TRADE_DATA_MAX, TRADE_REV_MAX (dfo-wire relay::limits,
// not a dependency of this crate), dedupe at merge
/// `TRADE_FRAME_MAX`: the longest trade frame the relay reads.
pub const TRADE_FRAME_MAX: usize = 12288;
/// `TRADE_DATA_MAX`: the longest trade data the wire's projection keeps.
pub const TRADE_DATA_MAX: usize = 12224;
/// `TRADE_REV_MAX`: the highest revision a trade frame carries.
pub const TRADE_REV_MAX: f64 = 1_000_000.0;

/// `OUTBOX_TTL_MS`: how long a frame waits for the socket before the trade is called broken.
pub const OUTBOX_TTL_MS: f64 = 6000.0;
/// `ASK_TTL_MS`: how long an ask stands.
pub const ASK_TTL_MS: f64 = 30_000.0;
/// `COMMIT_WAIT_MS`: how long a side waits for the peer's commit before it says so.
pub const COMMIT_WAIT_MS: f64 = 20_000.0;
/// `OUTBOX_MAX`: the most frames one session holds unsent.
pub const OUTBOX_MAX: usize = 32;
/// `REALM_TRADE_REV_BASE`: a realm trade's revisions start at half the wire's bound.
pub const REALM_TRADE_REV_BASE: f64 = TRADE_REV_MAX / 2.0;
/// `TRADE_RANGE_M`: how near, in metres, two players stand to trade.
pub const TRADE_RANGE_M: f64 = 5.0;

/// `OFFER_TOO_BIG_TEXT`.
pub const OFFER_TOO_BIG_TEXT: &str = "That is too much for one trade. Offer fewer items.";
/// `OLDER_BUILD_TRADE_TEXT`.
pub const OLDER_BUILD_TRADE_TEXT: &str = "They are playing an older version. Both of you must reload to trade.";

/// `isPos(v)`: at least three numbers, the first three finite.
fn pos(v: Option<&[f64]>) -> Option<[f64; 3]> {
    match v? {
        [x, y, z, ..] if x.is_finite() && y.is_finite() && z.is_finite() => Some([*x, *y, *z]),
        _ => None,
    }
}

/// `tradeDistance(a, b)`: the straight line between two scene positions in metres; infinite where either is no
/// position (an unknown place is never near).
pub fn trade_distance(a: Option<&[f64]>, b: Option<&[f64]>) -> f64 {
    match (pos(a), pos(b)) {
        (Some(a), Some(b)) => hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2]),
        _ => f64::INFINITY,
    }
}

/// `inTradeRange(a, b, max)`: within `max` metres (TRADE_RANGE_M by default), inclusive.
pub fn in_trade_range(a: Option<&[f64]>, b: Option<&[f64]>, max_m: f64) -> bool {
    trade_distance(a, b) <= max_m
}

/// `tradeWhyText(why, name)`: why a trade ended, from the wire's TRADE_WHY codes (`name` "They" where the JS's
/// default stands).
pub fn trade_why_text(why: &str, name: &str) -> String {
    match why {
        "declined" => format!("{name} declined the trade"),
        "left" => format!("{name} left. The trade is off"),
        "busy" => format!("{name} is already trading"),
        "timeout" => "The trade timed out".into(),
        "range" => format!("You are more than {} m apart. The trade is off", num_text(TRADE_RANGE_M)),
        "refused" => format!("{name}'s offer was not valid. The trade is off"),
        _ => format!("{name} canceled the trade"),
    }
}

/// `tradeRefusedText(name)`: the peer's game refused the trade.
pub fn trade_refused_text(name: &str) -> String {
    format!("{name}'s game refused the trade. Nothing changed hands")
}

/// `tradeUnreadableText(name)`: the peer's offer holds a piece this build does not know.
pub fn trade_unreadable_text(name: &str) -> String {
    format!("{name}'s offer has an item your game does not recognize. Reload for the newest version. The trade is off")
}

/// `tradeFrameBytes(data)`: a trade frame's length as the relay reads it, the socket's wrapper around `data`.
pub fn trade_frame_bytes(data: &Value) -> usize {
    let mut frame = Map::new();
    frame.insert("t".into(), Value::from("trade"));
    frame.insert("data".into(), data.clone());
    js_len(&dfo_items::js::stringify(&Value::Object(frame)))
}

/// `tradeCommitBytes({ items, g, to, s, r })`: the longest data an offer's goods ride - its commit, at the peer's
/// highest revision. `to` `None` is a frame with no addressee (the JS drops an undefined key).
pub fn trade_commit_bytes(items: &Value, g: f64, to: Option<&str>, s: &str, r: f64) -> usize {
    let mut d = Map::new();
    if let Some(to) = to {
        d.insert("to".into(), Value::from(to));
    }
    d.insert("k".into(), Value::from("commit"));
    d.insert("s".into(), Value::from(s));
    d.insert("r".into(), dfo_items::js::number(r));
    d.insert("o".into(), dfo_items::js::number(TRADE_REV_MAX));
    d.insert("items".into(), items.clone());
    d.insert("g".into(), dfo_items::js::number(g));
    js_len(&dfo_items::js::stringify(&Value::Object(d)))
}

/// Whether an offer fits the wire, as `setOffer` measures it: the offer frame under TRADE_FRAME_MAX and its commit
/// under TRADE_DATA_MAX. `rev` is the session's revision before the offer (the offer carries `rev + 1`).
pub fn offer_fits(items: &Value, g: f64, peer: &str, sid: &str, rev: f64) -> bool {
    let mut offer = Map::new();
    offer.insert("k".into(), Value::from("offer"));
    offer.insert("r".into(), dfo_items::js::number(rev + 1.0));
    offer.insert("items".into(), items.clone());
    offer.insert("g".into(), dfo_items::js::number(g));
    offer.insert("to".into(), Value::from(peer));
    offer.insert("s".into(), Value::from(sid));
    trade_frame_bytes(&Value::Object(offer)) <= TRADE_FRAME_MAX
        && trade_commit_bytes(items, g, Some(peer), sid, rev + 1.0) <= TRADE_DATA_MAX
}
