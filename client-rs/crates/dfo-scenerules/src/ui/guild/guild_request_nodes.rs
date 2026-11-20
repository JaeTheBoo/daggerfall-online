//! The guild page's join requests (`src/ui/guild/guildRequestNodes.js`): how long ago a request was sent, and why the
//! "Send request" button is off. The rows and buttons are the drawing thread's; the guild law is dfo-society's.

use dfo_society::guild_law::{guild_tag_of, GUILD_REQUESTS_MAX};
use serde_json::json;

use crate::js::t;

/// `guildAskedText(atS, nowMs)`: "sent today" or "sent N days ago" (`at_s` the request's seconds, `now_ms` the clock).
pub fn guild_asked_text(at_s: f64, now_ms: f64) -> String {
    let days = crate::js::max(0.0, ((now_ms / 1000.0 - at_s) / 86_400.0).floor());
    if days == 0.0 {
        t("guild.requests.today", "sent today", &json!({}))
    } else {
        t("guild.requests.days", "sent {n, plural, one {# day} other {# days}} ago", &json!({ "n": days }))
    }
}

/// The "Send request" button's reason to stay off (None where it may send): busy, a tag that is not a guild's
/// shape, or the player already at the most requests.
pub fn guild_send_why(busy: bool, ask_tag: &str, requests: usize) -> Option<String> {
    if busy {
        Some("a moment".into())
    } else if guild_tag_of(ask_tag).is_none() {
        Some(t("guild.requests.why.tag", "a tag of 2 to 4 letters or digits", &json!({})))
    } else if requests >= GUILD_REQUESTS_MAX {
        Some(t("guild.requests.why.max", "{max} requests at most", &json!({ "max": GUILD_REQUESTS_MAX })))
    } else {
        None
    }
}
