//! The client's half of the event kill law (`src/net/eventKillLaw.js`): the tag a held foe carries, the roles and the
//! bounds of a tagged kill's fields. The ledgers' tallies, the tag kinds and the kill modes are the servers' alone.

use serde_json::Value;

use crate::js::is_safe_integer;

/// A foe of the pack.
pub const EVENT_ROLE_PACK: f64 = 0.0;
/// The chief, by a mark the game server holds on the foe.
pub const EVENT_ROLE_CHIEF: f64 = 1.0;
/// The chief, by its page's word alone.
pub const EVENT_ROLE_NAMED: f64 = 2.0;
/// `EVENT_ROLES`.
pub const EVENT_ROLES: [f64; 3] = [EVENT_ROLE_PACK, EVENT_ROLE_CHIEF, EVENT_ROLE_NAMED];
/// The longest room key a kill carries (UTF-16 units).
pub const EVENT_ROOM_MAX: usize = 96;
/// The longest account a kill carries (UTF-16 units).
pub const EVENT_ACCOUNT_MAX: usize = 128;
/// The most health a kill names.
pub const EVENT_HEALTH_MAX: f64 = 1_000_000_000.0;
/// The most other strikers a kill names.
pub const EVENT_STRIKERS_MAX: usize = 8;
/// The most tagged foes one account has standing in a room.
pub const EVENT_STANDING_MAX: f64 = 41.0;
/// The most tagged foes one account asks a room to stand in a window.
pub const EVENT_ASKS_PER_WINDOW: f64 = 3.0 * EVENT_STANDING_MAX;
/// That window.
pub const EVENT_ASKS_WINDOW_MS: f64 = 10_000.0;

/// `EVENT_TAG_RE` (`^[A-Za-z0-9][A-Za-z0-9:._-]{0,39}$`) on a string.
pub fn event_tag_ok(tag: &str) -> bool {
    let b = tag.as_bytes();
    !b.is_empty()
        && b.len() <= 40
        && b[0].is_ascii_alphanumeric()
        && b[1..].iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b':' | b'.' | b'_' | b'-'))
}

/// `eventTagOk(v)` on any JSON value: a string that is a tag.
pub fn event_tag_value_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(event_tag_ok)
}

/// A string of 1 to `max` UTF-16 units.
fn text_ok(v: Option<&Value>, max: usize) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| {
        let n = s.encode_utf16().count();
        n > 0 && n <= max
    })
}

/// The fields a kill of a tagged foe carries beside its kind and level.
const TAG_FIELDS: [&str; 6] = ["r", "q", "a", "h", "w", "nb"];

/// `eventKillFieldsOk(ev)`: no tag and none of its fields, or a tag `e` with a role `r`, a room `q`, an account `a`,
/// a health `h` and other strikers `w`, and `nb` absent or 1.
pub fn event_kill_fields_ok(ev: &Value) -> bool {
    let get = |k: &str| ev.get(k);
    if get("e").is_none() {
        return TAG_FIELDS.iter().all(|k| get(k).is_none());
    }
    let role_ok = get("r").and_then(Value::as_f64).is_some_and(|r| EVENT_ROLES.contains(&r));
    if !event_tag_value_ok(get("e")) || !role_ok {
        return false;
    }
    if !text_ok(get("q"), EVENT_ROOM_MAX) || !text_ok(get("a"), EVENT_ACCOUNT_MAX) {
        return false;
    }
    let h_ok =
        get("h").and_then(Value::as_f64).is_some_and(|h| is_safe_integer(h) && (1.0..=EVENT_HEALTH_MAX).contains(&h));
    if !h_ok {
        return false;
    }
    let w_ok = get("w")
        .and_then(Value::as_array)
        .is_some_and(|w| w.len() <= EVENT_STRIKERS_MAX && w.iter().all(|a| text_ok(Some(a), EVENT_ACCOUNT_MAX)));
    w_ok && get("nb").is_none_or(|nb| nb.as_f64() == Some(1.0))
}
