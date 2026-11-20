//! The relay wire: every frame the game client and the relay exchange, both ways, as `src/net/wire.js` rules them.
//!
//! JSON text frames, one message each, tagged by `t`. The client sends [`ClientToRelay`] frames and the relay
//! checks each with `parseClient` (ported as [`parse_client`]); the relay sends [`RelayToClient`] frames and the
//! client's reader (`OnlineSession._receive`/`_frame` in `src/net/online.js`) takes or drops each (ported as
//! [`parse_relay`]). A socket whose hello offered the second wire (`w2: 1`) hears its poses and frames batched
//! (`poses` and `fb`, see [`unbatch`]).
//!
//! What is ported, and what is not yet:
//! - every kind both ways, with its top-level fields under their JS names;
//! - every refusal `parseClient` makes before a kind's own body law (sizes, the hello, JSON, the order and chat
//!   shapes, the pose's bounds), with the JS's own error words;
//! - the kinds whose body has a law of its own (a gate's, a siege's, a card table's...) carry that body as a JSON
//!   map ([`Body`]): it travels exactly, but its law is not ported, so a body the JS refuses is still taken here.
//!   `conformance/fixtures/relay/c2r.json` marks those refusals `layer: "body"`. `social` and `amap` are ported;
//! - what the JS takes is kept as it came: its projections (the pose's clamps and yaw wrap, `sanitizeName`,
//!   `validLook`, the chat line's cut and word mask, the quest name's cut) are not ported;
//! - JSON itself: serde_json refuses a lone surrogate escape, nesting past 128 levels and a number past `f64`,
//!   which `JSON.parse` takes; a line of nothing but Unicode format characters outside [`chat_says_something`]'s
//!   table is taken here and refused by the JS.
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

/// `validPose`'s refusal: a pose is null unless `x`, `y`, `z`, `yaw` and `pitch` are finite numbers and the place
/// is inside the world's bounds. (Its projection - the clamps and the defaults it fills - is not ported: a pose
/// it takes is kept as it came.)
pub fn pose_ok(p: Option<&Value>) -> bool {
    let Some(Value::Object(p)) = p else {
        return false;
    };
    let f = |k: &str| finite(p.get(k));
    let (Some(x), Some(y), Some(z)) = (f("x"), f("y"), f("z")) else {
        return false;
    };
    if f("yaw").is_none() || f("pitch").is_none() {
        return false;
    }
    let bound = limits::POSE_BOUND as f64;
    x.abs() <= bound && z.abs() <= bound && y.abs() <= limits::POSE_Y_BOUND as f64
}

/// The characters `sanitizeChat` keeps visible, collapsed and trimmed: is anything left to say? A line with nothing
/// left is refused both ways.
///
/// shortcut: drops control characters and the common Unicode format characters (Cf) from a fixed table, not the
/// full Cf category, and does not run the word filter (which never empties a line); upgrade to a Unicode table if a
/// fixture ever shows a line the JS empties and this keeps.
pub fn chat_says_something(text: &str) -> bool {
    text.chars().any(|c| {
        let n = c as u32;
        !(c.is_whitespace()
            || n < 32
            || (0x7f..=0x9f).contains(&n)
            || matches!(n, 0xad | 0x61c | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfeff)
            || (0xfe00..=0xfe0e).contains(&n)
            || (0xfff9..=0xfffb).contains(&n)
            || (0xe0000..=0xe007f).contains(&n)
            || (0xe0100..=0xe01ef).contains(&n))
    })
}
