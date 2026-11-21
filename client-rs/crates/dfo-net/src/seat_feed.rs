//! The seats and my guild as the seat hall reads them (src/scenes/seatHallHost.js deps `seatHere`, `guild`):
//! src/net/townSeatBook.js `read` (the seats' list, held SEAT_LIST_CACHE_MS and only within its seat week) and
//! src/net/guild/guildBook.js's `mine` (the guild as its member reads it, fresh GUILD_FRESH_MS). The game layer sends
//! [`SeatFeed::take_asks`] and hands each answer to [`SeatFeed::heard`].
//!
//! Shortcut: the Turning's spread re-read (redTick's `seatWeekOf(nowMs() - turnSpreadMs)`) is the plain week turn here.
//! The seat itself is the client's (dfo-app derives the seat of the place it stands in, seatOfLocation); this dresses
//! it as townSeatBook.js `dressed` does.

use std::collections::HashMap;

use serde_json::Value;

use dfo_seats::seat_law::seat_week_of;

use crate::account_routes::{account_guilds_mine, account_seats_list, Ask};

/// townSeatBook.js SEAT_LIST_CACHE_MS.
pub const SEAT_LIST_CACHE_MS: f64 = 5.0 * 60_000.0;
/// guildBook.js GUILD_FRESH_MS.
pub const GUILD_FRESH_MS: f64 = 30_000.0;
/// townSeatBook.js SHUT: the answers that close the seats to this account.
const SHUT: [&str; 3] = ["seats-closed", "no-session", "auth"];

#[derive(Debug, Default)]
pub struct SeatFeed {
    /// Whether the seats are open to this account (None: not read).
    pub open: Option<bool>,
    /// The seat week Season 0 began (`townSeatBook.zero`, the list's `data.zero`), None unsaid.
    pub zero: Option<i64>,
    /// Each listed seat by key.
    seats: HashMap<String, Value>,
    list_at: Option<f64>,
    list_busy: bool,
    /// The guild as its member reads it (`guildBook.guild`), None outside one.
    pub guild: Option<Value>,
    guild_at: Option<f64>,
    guild_busy: bool,
    guild_of: Option<String>,
    // pkg-winrows-timers
    /// The list's seats as it said them (`seatBook.data.seats`), None before a list is read.
    pub list: Option<Value>,
}

fn key_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

impl SeatFeed {
    /// The reads due at `now` (ms) for `character` (None: no guild read).
    pub fn take_asks(&mut self, now: f64, character: Option<&str>) -> Vec<Ask> {
        let mut out = Vec::new();
        // townSeatBook.js read: held its minutes and only within its seat week (a list before the Turning is last week's)
        let stale = |at: f64| now - at >= SEAT_LIST_CACHE_MS || seat_week_of(at) != seat_week_of(now);
        if !self.list_busy && self.list_at.is_none_or(stale) {
            if let Ok(a) = account_seats_list() {
                self.list_busy = true;
                out.push(a);
            }
        }
        if character.map(str::to_owned) != self.guild_of {
            self.guild_of = character.map(str::to_owned);
            (self.guild, self.guild_at) = (None, None);
        }
        if let Some(c) = character {
            if !self.guild_busy && self.guild_at.is_none_or(|at| now - at >= GUILD_FRESH_MS) {
                if let Ok(a) = account_guilds_mine(&Value::String(c.to_owned())) {
                    self.guild_busy = true;
                    out.push(a);
                }
            }
        }
        out
    }

    /// An answer to one of [`SeatFeed::take_asks`]' reads at `now`: whether it was one.
    pub fn heard(&mut self, ask: &Ask, answer: &Value, now: f64) -> bool {
        let ok = answer.get("ok") == Some(&Value::Bool(true));
        let data = answer.get("data").unwrap_or(&Value::Null);
        let err = answer.get("error").and_then(Value::as_str);
        match ask.path.as_str() {
            "/v1/seats/list" => {
                self.list_busy = false;
                // a session not yet there is asked again at once; any other answer holds the list's minutes
                self.list_at = (err != Some("no-session")).then_some(now);
                if ok {
                    self.open = Some(true);
                    self.zero = data.get("zero").and_then(Value::as_i64);
                    let rows = data.get("seats").and_then(Value::as_array).cloned().unwrap_or_default();
                    self.seats = rows.iter().filter_map(|s| Some((key_of(s.get("key")?), s.clone()))).collect();
                    // pkg-winrows-timers
                    self.list = Some(Value::Array(rows));
                    self.zero =
                        data.get("zero").and_then(Value::as_i64).filter(|z| z.unsigned_abs() <= 9_007_199_254_740_991);
                } else if err.is_some_and(|e| SHUT.contains(&e)) {
                    self.open = Some(false);
                    self.seats.clear();
                    self.list = None; // pkg-winrows-timers
                }
                true
            }
            "/v1/guilds/mine" => {
                self.guild_busy = false;
                self.guild_at = Some(now);
                if ok {
                    self.guild = data.get("guild").filter(|g| !g.is_null()).cloned();
                }
                true
            }
            _ => false,
        }
    }

    /// townSeatBook.js `dressed(seat)`: a seat this client derived, dressed in what the list last said of it - its
    /// holder, this week's battle and its works (each null for a seat not listed), while the seats are open to me.
    pub fn dressed(&self, seat: &Value) -> Option<Value> {
        if self.open != Some(true) {
            return None;
        }
        let d = seat.get("key").and_then(|k| self.seats.get(&key_of(k)));
        let mut out = seat.as_object().cloned().unwrap_or_default();
        for k in ["holder", "battle", "forts"] {
            out.insert(k.into(), d.and_then(|d| d.get(k)).cloned().unwrap_or(Value::Null));
        }
        if d.and_then(|d| d.get("domain")).is_some_and(|v| v.as_bool() == Some(true)) {
            out.insert("domain".into(), Value::Bool(true));
        }
        let charter = d.and_then(|d| d.get("charter")).filter(|c| !c.is_null());
        if let Some(c) = charter.and_then(|c| self.seats.get(&key_of(c))) {
            out.insert("charterSeat".into(), c.clone());
        }
        Some(Value::Object(out))
    }

    // pkg-winrows-timers
    /// world.js timersSource's `seatBook.read()` at `now`: a list past its minutes or its seat week is asked at the
    /// next [`SeatFeed::take_asks`] (a read already out stands for it). Whether one is owed.
    pub fn ask_list(&mut self, now: f64) -> bool {
        let stale = |at: f64| now - at >= SEAT_LIST_CACHE_MS || seat_week_of(at) != seat_week_of(now);
        let owed = !self.list_busy && self.list_at.is_none_or(stale);
        if owed {
            self.list_at = None;
        }
        owed
    }

    /// `seatHere(mapId)`: the seat on the map id I stand in, while the seats are open to me.
    pub fn seat_here(&self, map_id: &Value) -> Option<&Value> {
        (self.open == Some(true)).then(|| self.seats.get(&key_of(map_id))).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_list_and_the_guild_are_read_held_and_asked_again() {
        let mut f = SeatFeed::default();
        let asks = f.take_asks(0.0, Some("c1"));
        assert_eq!(asks.len(), 2);
        assert!(f.take_asks(1.0, Some("c1")).is_empty(), "in flight");
        let list = json!({ "ok": true, "data": { "seats": [{ "key": 7, "tier": "palace", "holder": null }] } });
        assert!(f.heard(&asks[0], &list, 10.0));
        assert!(f.heard(&asks[1], &json!({ "ok": true, "data": { "guild": { "id": "g1" } } }), 10.0));
        assert_eq!(f.seat_here(&json!(7)).unwrap()["tier"], "palace");
        let mine = f.dressed(&json!({ "key": 7, "tier": "crown" })).unwrap();
        assert_eq!((mine["tier"].as_str(), mine["holder"].is_null()), (Some("crown"), true));
        assert!(f.dressed(&json!({ "key": 8 })).unwrap()["battle"].is_null());
        assert_eq!(f.guild.as_ref().unwrap()["id"], "g1");
        assert_eq!(f.take_asks(10.0 + GUILD_FRESH_MS, Some("c1")).len(), 1, "the guild is fresh sooner");
        let closed = json!({ "ok": false, "error": "seats-closed" });
        f.heard(&asks[0], &closed, 20.0);
        assert!(f.seat_here(&json!(7)).is_none());
        // a list read just before the Turning is asked again just after it, inside its minutes
        let turn = dfo_seats::seat_law::SEAT_WEEK0_MS + 3.0 * dfo_seats::seat_law::SEAT_WEEK_MS;
        let mut g = SeatFeed::default();
        let a = g.take_asks(turn - 1000.0, None);
        g.heard(&a[0], &list, turn - 1000.0);
        assert!(g.take_asks(turn - 10.0, None).is_empty());
        assert_eq!(g.take_asks(turn + 10.0, None).len(), 1, "the week turned");
    }
}
