//! The relay wire: every frame the game client and the relay exchange, both ways, as `src/net/wire.js` rules them.
//!
//! JSON text frames, one message each, tagged by `t`. The client sends [`ClientToRelay`] frames and the relay
//! checks each with `parseClient` (ported as [`parse_client`]); the relay sends [`RelayToClient`] frames and the
//! client's reader (`OnlineSession._receive`/`_frame` in `src/net/online.js`) takes or drops each (ported as
//! [`parse_relay`]). A socket whose hello offered the second wire (`w2: 1`) hears its poses and frames batched
//! (`poses` and `fb`, see [`unbatch`]).
//!
//! What is ported:
//! - every kind both ways, with its top-level fields under their JS names;
//! - `parseClient` whole: every refusal in its order and its words, and what the relay keeps of a frame it takes
//!   (each kind's own law's projection: the pose's clamps, `sanitizeName`, `validLook`, the chat line's cleaning and
//!   word mask, every body law), key order included. A [`ClientToRelay`] is that kept frame; `vit` and `raidtowns`
//!   are kept in the relay's own shape, which differs from the one a client sends;
//! - the client reader's drops: each arm's own law, the ones that hold in any room ([`parse_relay`]); a relay frame
//!   it takes is kept as it came, and what the reader makes of it is the law's answer ([`law`], by its JS name);
//! - JSON itself, except where serde_json cannot follow `JSON.parse`: a lone surrogate escape (a Rust string cannot
//!   hold one), nesting past 128 levels and a number past `f64` are refused as "not JSON" (pinned by the tests).
//!
//! The JS stays the source of truth: `conformance/relay.fixture.mjs` writes the fixtures the tests read.

#![forbid(unsafe_code)]

pub mod law;
pub mod limits;

mod client;
mod server;

pub use client::{
    parse_client, Chat, ClientToRelay, Find, Hello, Order, QuestShare, Refusal, Roll,
    CHAT_LINE_CHANNELS, LIVE_EVENTS,
};
pub use server::{
    parse_relay, parse_relay_value, unbatch, Ignored, Join, RelayToClient, Said, Until,
};

use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value};

/// A frame's body that this crate carries exactly but does not read: a kind whose law lives in its own module.
pub type Body = Map<String, Value>;

/// A pose: where a player stands and what their body is doing, in the room's frame. `x`, `y`, `z`, `yaw` and
/// `pitch` are always there; every other field (`mv`, `wd`, `an`, `rd`, `ts`...) rides in `rest`, absent at its
/// default, as `validPose` writes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    /// East, in the room's units.
    #[serde(serialize_with = "js_f64")]
    pub x: f64,
    /// Up.
    #[serde(serialize_with = "js_f64")]
    pub y: f64,
    /// North.
    #[serde(serialize_with = "js_f64")]
    pub z: f64,
    /// The turn, radians.
    #[serde(serialize_with = "js_f64")]
    pub yaw: f64,
    /// The look up or down, radians.
    #[serde(serialize_with = "js_f64")]
    pub pitch: f64,
    /// Every other pose field, in the order it came.
    #[serde(flatten)]
    pub rest: Body,
}

/// Writes a number as JavaScript's `JSON.stringify` does: a whole number without a fraction (`3`, not `3.0`).
pub(crate) fn js_f64<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    if v.fract() == 0.0 && v.abs() < 9_007_199_254_740_992.0 {
        s.serialize_i64(*v as i64)
    } else {
        s.serialize_f64(*v)
    }
}

/// A parsed value with every object's keys in JavaScript's order: the keys that are array indices (canonical
/// decimals below 2^32 - 1) first, ascending, then the rest as they came. `JSON.parse` builds its objects so, and
/// `JSON.stringify` writes them back in that order.
pub fn js_ordered(v: Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.into_iter().map(js_ordered).collect()),
        Value::Object(m) => {
            let index = |k: &str| {
                (k == "0" || (!k.starts_with('0') && !k.is_empty() && k.len() <= 10))
                    .then(|| k.parse::<u64>().ok())
                    .flatten()
                    .filter(|n| *n < u32::MAX as u64)
            };
            let (mut ix, rest): (Vec<_>, Vec<_>) =
                m.into_iter().partition(|(k, _)| index(k).is_some());
            ix.sort_by_key(|(k, _)| index(k));
            Value::Object(
                ix.into_iter()
                    .chain(rest)
                    .map(|(k, v)| (k, js_ordered(v)))
                    .collect(),
            )
        }
        v => v,
    }
}

/// A string's length as JavaScript counts it (UTF-16 code units): the unit every wire bound is written in.
pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// The number a JSON value holds, when it is a finite one (JavaScript's `Number.isFinite` on a JSON value).
pub(crate) fn finite(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|f| f.is_finite())
}

/// The whole number a JSON value holds (`Number.isInteger`), as an `f64`.
pub(crate) fn integer(v: Option<&Value>) -> Option<f64> {
    finite(v).filter(|f| f.fract() == 0.0)
}

/// The safe integer a JSON value holds (`Number.isSafeInteger`).
pub(crate) fn safe_int(v: Option<&Value>) -> Option<i64> {
    integer(v)
        .filter(|f| f.abs() <= 9_007_199_254_740_991.0)
        .map(|f| f as i64)
}

/// Is this value a JSON object that is not an array (the JS's `v && typeof v === 'object' && !Array.isArray(v)`)?
pub(crate) fn is_object(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_)))
}
