//! The where note and following a player (src/net/staffFollow.js): the law both ends run. The hub reads the note for
//! staff alone; a follow is a hidden spectator's link whose token the account service mints and audits.
//! The `fol` frame's own check is dfo-wire's (`valid_follow_out`).

use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use super::re;
use super::rooms::{is_cell_room, is_world_room, private_interior_of};
use crate::js::{is_integer, js_len, js_string};

/// `FOLLOW_RELAY_MIN`: the first relay that speaks the follow law.
pub const FOLLOW_RELAY_MIN: f64 = 247.0;
/// `followSupported(v)`: does the relay at version `v` follow?
pub fn follow_supported(version: &str) -> bool {
    super::relay_at_least(version, FOLLOW_RELAY_MIN)
}

/// `WHERE_NOTE_MOVING_MS`: the fewest ms between two where notes outside a party while the note changes.
pub const WHERE_NOTE_MOVING_MS: f64 = 5_000.0;
/// `WHERE_NOTE_STILL_MS`: the most ms between two while it does not (a keepalive).
pub const WHERE_NOTE_STILL_MS: f64 = 60_000.0;
/// `NOTE_STALE_MS`: a note older than this, at the hub, is no note.
pub const NOTE_STALE_MS: f64 = 2.0 * WHERE_NOTE_STILL_MS + 30_000.0;
/// `FOLLOW_KINDS`: the frame kinds the hub says to a spectator.
pub const FOLLOW_KINDS: [&str; 5] = ["on", "note", "in", "out", "gone"];
/// `FOLLOW_INTERNAL_SAY`: the internal door a room tells the bus by.
pub const FOLLOW_INTERNAL_SAY: &str = "/internal/follow/say";
/// `FOLLOWERS_MAX` / `FOLLOWED_MAX`: followers of one target, and targets followed at once.
pub const FOLLOWERS_MAX: usize = 16;
pub const FOLLOWED_MAX: usize = 256;

/// `whereNoteDue(now, lastAt, changed)`: a changed note `WHERE_NOTE_MOVING_MS` after the last, an unchanged one
/// `WHERE_NOTE_STILL_MS` after it. `last_at` is -infinity before the first.
pub fn where_note_due(now: f64, last_at: f64, changed: bool) -> bool {
    now - last_at >= if changed { WHERE_NOTE_MOVING_MS } else { WHERE_NOTE_STILL_MS }
}

/// The room a note names, with its layer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NoteRoom {
    pub room: String,
    pub ly: f64,
}

/// A room a spectator can stand in: a world room, a cell, or a private room.
fn standing_room(key: &str) -> bool {
    is_world_room(key) || is_cell_room(key) || private_interior_of(key).is_some()
}

/// `noteRoom(p)`: the room a note names (`rk`, with its layer), or `None` for one that names none.
pub fn note_room(p: &Value) -> Option<NoteRoom> {
    let rk = p.get("rk")?.as_str().filter(|rk| standing_room(rk))?;
    let ly = p.get("ly").and_then(Value::as_f64).filter(|l| is_integer(*l) && *l > 0.0).unwrap_or(0.0);
    Some(NoteRoom { room: rk.into(), ly })
}

/// `noteWhere(p)`: where a note says its sender stands, as one string; a changed one is a changed room.
pub fn note_where(p: &Value) -> String {
    // `a ?? b`: the field unless it is absent or null
    let or = |k: &str, b: &str| p.get(k).filter(|v| !v.is_null()).map_or_else(|| b.to_string(), js_string);
    let rk = p.get("rk").filter(|v| !v.is_null()).map_or_else(
        || {
            let s = |k: &str| p.get(k).map_or_else(|| "undefined".into(), js_string);
            format!("{},{}", s("px"), s("py"))
        },
        js_string,
    );
    let inside = p.get("in");
    let bk = if inside.and_then(Value::as_f64) == Some(2.0) { or("bk", "") } else { String::new() };
    format!("{}|{rk}|{}|{}|{bk}", or("in", "0"), or("ly", "0"), or("ins", ""))
}

/// A room's word to the bus that a followed account joined or left it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FollowSay {
    pub sub: String,
    pub k: String,
    pub room: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ly: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

static ID: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Za-z0-9_-]{4,40}$"));
static ROOM: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Za-z0-9_:.,#@+-]+$"));

/// src/net/identityToken.js `ID_RE`: an account's or a socket's id.
pub fn id_ok(s: &str) -> bool {
    ID.is_match(s)
}

/// `validFollowSay(b)`: a room's word, checked at the bus's door, or `None`.
pub fn valid_follow_say(b: &Value) -> Option<FollowSay> {
    let sub = b.get("sub")?.as_str().filter(|s| id_ok(s))?;
    let k = b.get("k")?.as_str().filter(|k| *k == "in" || *k == "out")?;
    let room = b.get("room")?.as_str().filter(|r| js_len(r) <= 128 && ROOM.is_match(r))?;
    let ly = b.get("ly").and_then(Value::as_f64).filter(|l| is_integer(*l) && *l > 0.0 && *l < 64.0);
    let id = b.get("id").and_then(Value::as_str).filter(|i| id_ok(i)).map(str::to_string);
    Some(FollowSay { sub: sub.into(), k: k.into(), room: room.into(), ly, id })
}
