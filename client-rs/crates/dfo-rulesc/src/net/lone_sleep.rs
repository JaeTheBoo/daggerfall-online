//! A lone page's sleep (`src/net/loneSleep.js`), the pure part: whether a relay keeps lone poses, whether a page is alone
//! in its room and may hold its poses, whether a fight moved, and what the next pose does. The session's own wiring
//! (its sockets, halo and welcomes) stays the host's: it hands in what the JS reads off the session.

use serde_json::Value;

use crate::js::to_int32;

/// `LONE_RELAY_MIN` (src/net/wire.js WORLD_WIDE_RELAY_MIN): the first relay that keeps lone poses.
pub const LONE_RELAY_MIN: f64 = 276.0;
/// `LONE_POSE_MS`: a lone page still sends a pose this often.
pub const LONE_POSE_MS: f64 = 60_000.0;
/// `LONE_HOLD_MS`: how long a fight's move keeps a page awake.
pub const LONE_HOLD_MS: f64 = 5_000.0;
/// `LONE_FIGHT_KEYS`: the pose's fight words.
pub const LONE_FIGHT_KEYS: [&str; 6] = ["wd", "an", "cn", "ar", "hk", "hu"];
/// `LONE_HOLD`: hold the pose.
pub const LONE_HOLD: &str = "hold";
/// `LONE_SAY`: send the lone pose.
pub const LONE_SAY: &str = "lone";
/// `LONE_GO`: send poses as ever.
pub const LONE_GO: &str = "go";

/// `loneSupported`: a relay version `worldN` at or past [`LONE_RELAY_MIN`].
pub fn lone_supported(v: Option<&Value>) -> bool {
    let n = v
        .and_then(Value::as_str)
        .and_then(|s| s.strip_prefix("world"))
        .filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        .map_or(0.0, crate::js::string_to_number);
    n >= LONE_RELAY_MIN
}

/// `aloneNow`: no referee, no one else and no peer, in a world cell or a world room (`cell`/`world` the room's kind).
pub fn alone_now(refereed: bool, others: f64, peers: f64, cell: bool, world: bool) -> bool {
    !refereed && others == 0.0 && peers == 0.0 && (cell || world)
}

/// What `loneNow` reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoneState {
    pub alone: bool,
    pub ok: bool,
    pub presence: bool,
    /// The room is a world cell.
    pub cell: bool,
    pub open: bool,
    pub zone: bool,
    pub now: f64,
    pub hold_until: f64,
}

/// `loneNow`: alone, allowed, present, in a cell, open, out of a wild zone and past the hold.
pub fn lone_now(s: &LoneState) -> bool {
    s.alone && s.ok && s.presence && s.cell && s.open && !s.zone && s.now >= s.hold_until
}

/// `fightMoved`: whether a fight word of the pose moved since the last.
pub fn fight_moved(last: Option<&Value>, pose: Option<&Value>) -> bool {
    let (Some(last), Some(pose)) =
        (last.filter(|v| crate::js::truthy(Some(v))), pose.filter(|v| crate::js::truthy(Some(v))))
    else {
        return false;
    };
    let w = |v: &Value, k: &str| to_int32(crate::js::to_number(v.get(k)));
    LONE_FIGHT_KEYS.iter().any(|k| w(last, k) != w(pose, k))
}

/// `loneStep`'s answer, once the hold is moved and `lone` is read: go, or say the lone pose when it is due, else hold.
pub fn lone_step_word(lone: bool, now: f64, last_sent_at: f64) -> &'static str {
    if !lone {
        LONE_GO
    } else if now - last_sent_at >= LONE_POSE_MS {
        LONE_SAY
    } else {
        LONE_HOLD
    }
}
