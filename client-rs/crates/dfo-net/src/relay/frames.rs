//! The feature frames a room sends in (online.js `_receive`'s arms past the welcome, and `_directedIn`). Each is held to
//! the JS's room, sender and rate checks and its wire law, then told to the game as [`Event::Feature`] under the JS
//! host hook's name with the hook's arguments. The few that only change this session's state change it here.

use super::{laws, Event, RelaySession};
use crate::gate::{token_gate, Bucket};
use crate::rooms;
use crate::smooth::truthy;
use dfo_wire::relay::law::core::{sanitize_chat_str, sanitize_name};
use dfo_wire::relay::limits as L;
use indexmap::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// `TRADE_IN_SENDERS_MAX`: a directed kind's per-sender gates are let go past this many senders.
const IN_SENDERS_MAX: usize = 64;
const HUB_FIND_MAX: usize = 32;
const HUB_GUILD_WHO_MAX: usize = 100;
const CHAT_ROSTER_MAX: usize = 512;

/// Whether the game hears an account (`hears(sub)`): a blocked one's directed frames are dropped.
pub type Hears = Box<dyn FnMut(Option<&str>) -> bool + Send>;

/// What the feature frames keep between them.
#[derive(Default)]
pub struct Heard {
    /// The senders the relay vouched stand on grants (`grantSenders`), oldest first.
    pub grant_senders: IndexSet<String>,
    /// The hub's live event (`liveEvent`): `{kind, at}` or null.
    pub live_event: Value,
    /// My own guild tag (`gt`), as a room last said it.
    pub gt: Value,
    pub(super) hears: Option<Hears>,
    directed: HashMap<&'static str, HashMap<String, Bucket>>,
    trav: HashMap<String, Bucket>,
    social: HashMap<String, Bucket>,
    note: HashMap<String, Bucket>,
    party: HashMap<String, Bucket>,
    amap_room: HashMap<String, Bucket>,
    amap: IndexMap<String, f64>,
    quest_room: HashMap<String, Bucket>,
    quest: IndexMap<String, f64>,
    home: Option<Bucket>,
}

/// The JS law of this name (dfo-wire's port of it); an unknown name refuses.
fn law(name: &str, v: &Value) -> Value {
    dfo_wire::relay::law::by_name(name).map_or(Value::Null, |f| f(v))
}

fn obj(v: Option<&Value>) -> Option<&Value> {
    v.filter(|d| d.is_object())
}

fn k_of(r: &Value) -> &str {
    r.get("k").and_then(Value::as_str).unwrap_or("")
}

/// `REALM_CHARACTER_RE`: a realm character's id, `r` and 20 hex.
fn sc_of(m: &Value) -> Value {
    m.get("sc")
        .and_then(Value::as_str)
        .filter(|s| {
            s.len() == 21
                && s.starts_with('r')
                && s[1..]
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .map_or(Value::Null, |s| json!(s))
}

fn park_key(k: Option<&Value>) -> Option<&str> {
    k.and_then(Value::as_str).filter(|k| {
        k.len() == 24
            && k.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// `s.slice(0, 32)` in UTF-16 units, never splitting a char.
fn name32(v: Option<&Value>) -> String {
    let mut used = 0;
    v.and_then(Value::as_str)
        .unwrap_or("")
        .chars()
        .take_while(|c| {
            used += c.len_utf16();
            used <= 32
        })
        .collect()
}

fn finite(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|f| f.is_finite())
}

impl RelaySession {
    fn tell(&mut self, on: &'static str, args: Vec<Value>) {
        self.events.push(Event::Feature { on, args });
    }

    /// `hears`: whom the game hears; a directed frame from a blocked account goes no further.
    pub fn set_hears(&mut self, hears: Hears) {
        self.heard.hears = Some(hears);
    }

    /// A feature frame in, after the welcome: whether this port knows its kind.
    pub(super) fn feature_frame(
        &mut self,
        kind: &str,
        m: &Value,
        room: &str,
        primary: bool,
        now: f64,
    ) -> bool {
        let id = m.get("id").and_then(Value::as_str).map(str::to_string);
        let here = self.room.clone().unwrap_or_default();
        let cell = rooms::is_cell_room(room);
        let social = rooms::is_social_room(room);
        let data = obj(m.get("data")).cloned();
        let other = id.clone().filter(|i| *i != self.id);
        match kind {
            "world" => {
                if let (true, Some(i), Some(d)) = (primary, &other, &data) {
                    if Some(i) == self.host.as_ref() {
                        self.events.push(Event::World(d.clone()));
                    }
                }
            }
            "foes" => {
                let sender = match &other {
                    Some(i) if rooms::is_cell_room(&here) => {
                        self.peers.get(i).is_some_and(|p| p.told)
                    }
                    Some(i) => Some(i) == self.host.as_ref(),
                    None => false,
                };
                match (sender, &other, &data) {
                    (true, Some(i), Some(d)) => {
                        if primary && Some(i) == self.host.as_ref() {
                            self.seat_heard_at = now;
                        }
                        if m.get("g").and_then(Value::as_f64) == Some(1.0) {
                            self.grant_sender(i);
                        }
                        self.tell("onFoes", vec![json!(i), d.clone()]);
                    }
                    _ if rooms::is_cell_room(&here) => {
                        if let Some(i) = &id {
                            self.ask_who(room, i, now);
                        }
                    }
                    _ => {}
                }
            }
            "own" => {
                if let (true, Some(i), Some(d)) = (rooms::is_world_room(&here), &other, &data) {
                    if self.peers.contains_key(i) {
                        if m.get("g").and_then(Value::as_f64) == Some(1.0) {
                            self.grant_sender(i);
                        }
                        self.tell("onOwnFoes", vec![json!(i), d.clone()]);
                    }
                }
            }
            "hit" => {
                let raw = m.get("data").unwrap_or(&Value::Null);
                let own = raw.get("own").and_then(Value::as_f64) == Some(1.0);
                let mine = if rooms::is_cell_room(&here) || own {
                    laws::hit_owner_of(raw).as_deref() == Some(self.id.as_str())
                } else {
                    self.is_host()
                };
                if let (true, Some(i), Some(d)) = (mine, &other, &data) {
                    self.tell("onHit", vec![json!(i), d.clone()]);
                    if rooms::is_cell_room(&here) {
                        self.ask_who(room, i, now);
                    }
                }
            }
            "trade" => self.directed_in("trade", m, now),
            "cast" => self.directed_in("cast", m, now),
            "card" => self.directed_in("card", m, now),
            "page" => self.directed_in("page", m, now),
            "duel" => self.directed_in("duel", m, now),
            "wed" => self.directed_in("wed", m, now),
            "wild" if m.get("data").is_some() => self.directed_in("wild", m, now),
            "wild" => self.room_word("onWildRoom", law("validWildOut", m), room),
            "dref" => self.room_word("onDuelRef", law("validDuelRefOut", m), room),
            "vit" => {
                let g = law("validVitOut", m);
                if truthy(Some(&g)) {
                    self.tell("onVit", vec![g]);
                }
            }
            "wref" => self.room_word("onWildRef", law("validWildRefOut", m), room),
            "arena" => {
                if primary {
                    self.room_word("onArena", law("readArenaOut", m), room);
                }
            }
            "gate" => {
                if primary || rooms::is_chat_room(room) {
                    self.room_word("onGate", law("validGateOut", m), room);
                }
            }
            "siege" => {
                if primary && rooms::is_battle_room(room) {
                    self.room_word("onSiege", law("validSiegeOut", m), room);
                }
            }
            "raid" => {
                let r = law("validRaidOut", m);
                let ok = match k_of(&r) {
                    "cl" | "rc" => cell || social,
                    "cls" | "tw" => social,
                    _ => cell,
                };
                if ok {
                    self.room_word("onRaid", r, room);
                }
            }
            "sev" => {
                let r = law("validStaffEventOut", m);
                let ok = if matches!(k_of(&r), "st" | "bd" | "rc") {
                    cell
                } else {
                    social
                };
                if ok && truthy(Some(&r)) {
                    self.tell("onRaid", vec![json!({"k": "sev", "sev": r}), json!(room)]);
                }
            }
            "serpent" => {
                let r = law("validSerpentOut", m);
                let k = k_of(&r);
                let ok = if social {
                    matches!(k, "fell" | "rcpt" | "at")
                } else {
                    cell && k != "at"
                };
                if ok {
                    self.room_word("onSerpent", r, room);
                }
            }
            "dragon" => {
                let r = law("validDragonOut", m);
                let ok = if social {
                    k_of(&r) == "rcpt"
                } else {
                    cell || k_of(&r) == "omen"
                };
                if ok {
                    self.room_word("onDragon", r, room);
                }
            }
            "wdun" => {
                let w = if social {
                    law("validWdunOut", m)
                } else {
                    Value::Null
                };
                if truthy(Some(&w)) {
                    self.tell("onWdun", vec![w]);
                }
            }
            "rite" => {
                if social {
                    self.room_word("onRite", law("validRiteOut", m), room);
                }
            }
            "dv" => {
                if rooms::is_world_room(room) {
                    self.room_word("onDelve", law("validDelveOut", m), room);
                }
            }
            // maulProof.js reads and keeps the proof itself; the game's own module takes the frame whole.
            "maul" => {
                if cell {
                    self.tell("hearMaulProof", vec![m.clone()]);
                }
            }
            "star" => {
                let r = law("validStarOut", m);
                let ok = match k_of(&r) {
                    "hd" | "rc" => cell || social,
                    "hds" => social,
                    _ => cell,
                };
                if ok {
                    self.room_word("onStar", r, room);
                }
            }
            "sd" => self.sd_in(m, room),
            "kt" => {
                let r = law("validKetchOut", m);
                let mine = Some(room) == self.room.as_deref() && laws::is_ketch_room(room);
                if mine || (k_of(&r) == "rcpt" && social) {
                    self.room_word("onKetch", r, room);
                }
            }
            "eg" => {
                let r = law("validEgOut", m);
                let ok = if social {
                    matches!(k_of(&r), "call" | "no" | "rcpt")
                } else {
                    Some(room) == self.room.as_deref() && laws::is_eg_room(room)
                };
                if ok {
                    self.room_word("onEg", r, room);
                }
            }
            "watch" => {
                let r = m.get("r").cloned().unwrap_or(Value::Null);
                let w = if primary && cell {
                    law("readWatchReceipt", &r)
                } else {
                    Value::Null
                };
                if truthy(Some(&w)) {
                    self.tell("onWatch", vec![r, w]);
                }
            }
            "grant" => {
                let g = if primary && rooms::streams_foes(room) {
                    law("validGrantOut", m)
                } else {
                    Value::Null
                };
                if k_of(&g) == "off" {
                    self.grant_mode = Some("off".into());
                } else if let Some(gm) = g
                    .get("gm")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    self.grant_mode = Some(gm.to_string());
                }
                if truthy(Some(&g)) {
                    self.tell("onGrant", vec![g]);
                }
            }
            "ow" => {
                if cell {
                    self.room_word("onOverworld", law("validOwOut", m), room);
                }
            }
            "park" => self.park_in(m, room),
            "parks" => self.parks_in(m, room),
            "parkYeet" => {
                let y = if cell {
                    law("validParkYeet", m)
                } else {
                    Value::Null
                };
                if truthy(Some(&y)) {
                    self.tell("onParkYeet", vec![json!(room), y]);
                }
            }
            "caravan" => {
                let d = m.get("data");
                let shaped = d.is_some_and(|d| d.is_null() || d.is_object());
                if primary && laws::is_caravan_room(room) && shaped {
                    self.tell(
                        "onCaravan",
                        vec![json!(room), d.cloned().unwrap_or(Value::Null)],
                    );
                }
            }
            "act" => {
                if let (true, true, Some(i), Some(d)) =
                    (primary, rooms::is_world_room(&here), &other, &data)
                {
                    self.tell("onAct", vec![json!(i), d.clone()]);
                }
            }
            "trav" => self.trav_in(m, room, now),
            "renown" => self.renown_in(m, room, primary),
            "guild" => self.guild_in(m),
            "holdem" | "iliac" | "gambit" => {
                let (name, on, key) = match kind {
                    "holdem" => ("validHoldemOut", "onHoldem", "cashout"),
                    "iliac" => ("validIliacOut", "onIliac", "receipt"),
                    _ => ("validGambitOut", "onGambit", "receipt"),
                };
                if truthy(Some(&law(name, m))) && (primary || m.get(key).is_some()) {
                    let mut f = m.as_object().cloned().unwrap_or_default();
                    f.insert("at".into(), json!(now));
                    self.tell(on, vec![Value::Object(f)]);
                }
            }
            "roll" => self.roll_in(m, room, now),
            "red" | "dm" => {
                let text = m
                    .get("text")
                    .and_then(Value::as_str)
                    .map(sanitize_chat_str)
                    .unwrap_or_default();
                if text.is_empty() || !self.line_in(room, None, now) {
                    return true;
                }
                let at = finite(m.get("at")).unwrap_or(now);
                let on = if kind == "red" { "onRed" } else { "onDm" };
                self.tell(on, vec![json!({"text": text, "at": at})]);
            }
            "smsg" => {
                let mi = m
                    .get("mi")
                    .and_then(Value::as_str)
                    .filter(|s| dfo_wire::relay::js_len(s) <= 64);
                if let (true, true, Some(mi)) = (primary, social, mi) {
                    self.tell("onStaffMessage", vec![json!(mi)]);
                }
            }
            // restartSoon.js keeps the restart's word and saves the page; the game's own module takes it.
            "restart" => {
                if primary && social {
                    self.tell(
                        "restartHeard",
                        vec![m.get("s").cloned().unwrap_or(Value::Null)],
                    );
                }
            }
            "event" => {
                if !primary || !social {
                    return true;
                }
                if m.get("kind").and_then(Value::as_str) == Some("") {
                    self.set_event(Value::Null, true);
                    return true;
                }
                let ev = json!({"kind": m.get("kind"), "at": m.get("at")});
                if truthy(Some(&law("validLiveEvent", &ev))) {
                    let live = m.get("w").and_then(Value::as_f64) != Some(1.0);
                    self.set_event(ev, live);
                }
            }
            "home" => {
                if !primary || !social {
                    return true;
                }
                let words = law("validHomeFrame", m);
                if !truthy(Some(&words)) {
                    return true;
                }
                let hz = L::HOME_IN_HZ_MAX as f64;
                let g = token_gate(self.heard.home, now, hz, hz);
                self.heard.home = Some(g.bucket);
                if g.pass {
                    self.tell("onHome", vec![words]);
                }
            }
            "muted" => {
                let until = law("mutedUntilOf", m);
                if until.is_null() || !self.law_in(room, now) {
                    return true;
                }
                if social {
                    self.lease_soon(now);
                }
                self.events.push(Event::Law {
                    kind: "muted".into(),
                    value: json!({"until": until}),
                });
            }
            "social" => self.social_in(m, room, now),
            "stp" | "fol" | "cfg" => {
                let (name, on) = match kind {
                    "stp" => ("validStaffTeleportOut", "onStaffTeleport"),
                    "fol" => ("validFollowOut", "onFollow"),
                    _ => ("validRelayCfgOut", "onRelayCfg"),
                };
                let f = if primary && social {
                    law(name, m)
                } else {
                    Value::Null
                };
                if truthy(Some(&f)) {
                    self.tell(on, vec![f]);
                }
            }
            // stepSay.js steps the camera back to the place it names; the game's own module takes it.
            "back" => {
                if primary {
                    self.tell("stepBack", vec![m.get("p").cloned().unwrap_or(Value::Null)]);
                }
            }
            "rf" => {
                let ws = if primary {
                    self.ws
                } else {
                    self.halo.get(room).and_then(|h| h.ws)
                };
                let on = m
                    .get("on")
                    .and_then(Value::as_f64)
                    .filter(|o| *o == 0.0 || *o == 1.0);
                if let (Some(ws), Some(on)) = (ws, on) {
                    self.rf_on.insert(ws, on == 1.0);
                }
            }
            "hub" => {
                let key = law("hubHopOf", m);
                if let Some(key) = key.as_str().filter(|k| {
                    primary && rooms::is_chat_room(room) && Some(*k) != self.room.as_deref()
                }) {
                    if rooms::channel_of(key) == rooms::channel_of(room) {
                        let key = key.to_string();
                        self.join(&key, None, now);
                    }
                }
            }
            "found" => self.found_in(m, room, primary, now),
            "ldo" => {
                if primary && social {
                    self.lease_door = m.get("on").and_then(Value::as_f64) == Some(1.0);
                    if self.lease_door {
                        self.lease_ask_at = f64::NEG_INFINITY;
                    }
                }
            }
            "party" => {
                let hz = L::PARTY_IN_HZ_MAX as f64;
                let g = token_gate(self.heard.party.get(room).copied(), now, hz, hz);
                self.heard.party.insert(room.to_string(), g.bucket);
                if !g.pass {
                    return true;
                }
                let f = law("validPartyFrame", m);
                if truthy(Some(&f)) && f.get("acct").and_then(Value::as_str) != self.acct_id() {
                    self.tell("onParty", vec![f["acct"].clone(), f["p"].clone()]);
                }
            }
            "amap" | "quest" => self.shared_in(kind, m, room, now),
            _ => return false,
        }
        true
    }

    fn acct_id(&self) -> Option<&str> {
        self.acct.as_ref().map(|a| a.0.as_str())
    }

    /// A validated word for the room it came on: `on(word, room)` when the law took it.
    fn room_word(&mut self, on: &'static str, w: Value, room: &str) {
        if truthy(Some(&w)) {
            self.tell(on, vec![w, json!(room)]);
        }
    }

    /// `_grantSender(id)`: the relay vouched this sender stands on grants.
    fn grant_sender(&mut self, id: &str) {
        let s = &mut self.heard.grant_senders;
        if s.contains(id) {
            return;
        }
        s.insert(id.to_string());
        if s.len() > 4 * L::SOCKETS_MAX as usize {
            s.shift_remove_index(0);
        }
    }

    /// `_setEvent(ev, live)`: the hub's live event changed.
    pub(super) fn set_event(&mut self, ev: Value, live: bool) {
        let cur = &self.heard.live_event;
        let same =
            |a: &Value, b: &Value| a.get("kind") == b.get("kind") && a.get("at") == b.get("at");
        if *cur == ev || (!cur.is_null() && !ev.is_null() && same(cur, &ev)) {
            return;
        }
        self.heard.live_event = ev.clone();
        self.tell("onEvent", vec![ev, json!({"live": live})]);
    }

    /// `_directedIn`: a frame one peer meant for me alone, gated per sender.
    fn directed_in(&mut self, kind: &'static str, m: &Value, now: f64) {
        let Some(id) = m
            .get("id")
            .and_then(Value::as_str)
            .filter(|i| *i != self.id)
        else {
            return;
        };
        let (hz, name) = match kind {
            "trade" => (L::TRADE_IN_HZ_MAX, "validTradeData"),
            "cast" => (L::CAST_IN_HZ_MAX, "validCastData"),
            "card" => (L::CARD_IN_HZ_MAX, "validCardData"),
            "page" => (L::PAGE_IN_HZ_MAX, "validPageData"),
            "duel" => (L::DUEL_IN_HZ_MAX, "validDuelData"),
            "wed" => (L::WED_IN_HZ_MAX, "validWedData"),
            _ => (L::WILD_IN_HZ_MAX, "validWildData"),
        };
        let hz = hz as f64;
        let b = self.heard.directed.entry(kind).or_default();
        if b.len() > IN_SENDERS_MAX {
            b.clear();
        }
        let g = token_gate(b.get(id).copied(), now, hz, hz);
        b.insert(id.to_string(), g.bucket);
        if !g.pass {
            return;
        }
        let sub = super::sub_of(m);
        if ["trade", "card", "page", "duel", "wed"].contains(&kind) {
            let who = sub
                .clone()
                .or_else(|| self.peers.get(id).and_then(|p| p.sub.clone()));
            if let Some(h) = self.heard.hears.as_mut() {
                if !h(who.as_deref()) {
                    return;
                }
            }
        }
        let raw = m.get("data").unwrap_or(&Value::Null);
        let mut d = law(name, raw);
        if kind == "wild" && !truthy(Some(&law("wildDirected", &d))) {
            d = Value::Null;
        }
        if !truthy(Some(&d)) || d.get("to").and_then(Value::as_str) != Some(self.id.as_str()) {
            return;
        }
        let sub = sub.map_or(Value::Null, Value::String);
        let (on, args) = match kind {
            "trade" => ("onTrade", vec![json!(id), d]),
            "cast" => ("onCast", vec![json!(id), d]),
            "card" => ("onCard", vec![json!(id), d, sub]),
            "page" => ("onPage", vec![json!(id), d]),
            "duel" => ("onDuel", vec![json!(id), d, sub]),
            "wed" => ("onWed", vec![json!(id), d, sub, sc_of(m)]),
            _ => ("onWild", vec![json!(id), d, sub]),
        };
        self.tell(on, args);
    }

    fn sd_in(&mut self, m: &Value, room: &str) {
        let r = law("validSdOut", m);
        if !truthy(Some(&r)) {
            return;
        }
        let mine = Some(room) == self.room.as_deref() && laws::is_sd_room(room);
        let social = rooms::is_social_room(room);
        match k_of(&r) {
            "pz" if mine => self.tell("onSdHall", vec![r, json!(room)]),
            "pz" => {}
            "rcpt" if mine || social => self.tell("onSdReceipt", vec![r["r"].clone(), json!(room)]),
            "rcpt" => {}
            k if k != "ev" && k != L::SD_LANE_KIND => {
                if mine {
                    self.tell("onSdFight", vec![r, json!(room)]);
                }
            }
            _ if social => self.tell("onSd", vec![r, json!(room)]),
            _ => {}
        }
    }

    fn park_in(&mut self, m: &Value, room: &str) {
        let id = m
            .get("id")
            .and_then(Value::as_str)
            .filter(|i| *i != self.id);
        let (true, Some(k), Some(id)) = (rooms::is_cell_room(room), park_key(m.get("k")), id)
        else {
            return;
        };
        let data = m.get("data").cloned().unwrap_or(Value::Null);
        let mut e = json!({"k": k, "id": id, "name": name32(m.get("name")), "r": data, "ttl": L::PARK_TTL_MS});
        if let (true, Some(y)) = (truthy(Some(&data)), finite(m.get("y"))) {
            e["y"] = json!(y);
        }
        self.tell("onPark", vec![json!(room), e]);
    }

    fn parks_in(&mut self, m: &Value, room: &str) {
        let (true, Some(rows)) = (
            rooms::is_cell_room(room),
            m.get("data").and_then(Value::as_array),
        ) else {
            return;
        };
        let stamp = finite(m.get("now"));
        let ttl_max = L::PARK_TTL_MS as f64;
        let list: Vec<Value> = rows
            .iter()
            .take(L::PARK_CELL_MAX as usize)
            .filter_map(|e| {
                let k = park_key(e.get("k"))?;
                let id = e
                    .get("id")
                    .and_then(Value::as_str)
                    .filter(|i| *i != self.id)?;
                let ttl = match (stamp, finite(e.get("at"))) {
                    (Some(n), Some(at)) => 0f64.max(ttl_max.min(ttl_max - (n - at))),
                    _ => ttl_max,
                };
                let mut row = json!({"k": k, "id": id, "name": name32(e.get("name")),
                    "r": e.get("r").cloned().unwrap_or(Value::Null), "ttl": ttl});
                if let Some(y) = finite(e.get("y")) {
                    row["y"] = json!(y);
                }
                Some(row)
            })
            .collect();
        self.tell("onParks", vec![json!(room), json!(list)]);
    }

    fn trav_in(&mut self, m: &Value, room: &str, now: f64) {
        if !rooms::is_region_room(room) {
            return;
        }
        if m.get("p") != Some(&Value::Null) {
            let hz = L::TRAV_IN_HZ_MAX as f64;
            let g = token_gate(self.heard.trav.get(room).copied(), now, hz, 2.0 * hz);
            self.heard.trav.insert(room.to_string(), g.bucket);
            if !g.pass {
                return;
            }
        }
        let f = law("validTravellerFrame", m);
        if truthy(Some(&f)) && f.get("id").and_then(Value::as_str) != Some(self.id.as_str()) {
            self.tell("onTraveller", vec![f]);
        }
    }

    /// A player's renown rose: mine confirms the room's held order; a peer's only ever rises.
    fn renown_in(&mut self, m: &Value, room: &str, primary: bool) {
        let lv = dfo_wire::relay::law::peers::read_renown(m);
        let (Some(lv), Some(id)) = (lv.as_f64(), m.get("id").and_then(Value::as_str)) else {
            return;
        };
        if id == self.id {
            let ws = if primary {
                self.ws
            } else {
                self.halo.get(room).and_then(|h| h.ws)
            };
            if let Some(ws) = ws {
                let st = self.orders.rn_sock.entry(ws).or_default();
                if lv > st.lv {
                    st.lv = lv;
                }
            }
            if lv > self.orders.lv {
                self.orders.lv = lv;
            }
            return;
        }
        if let Some(p) = self.peers.get_mut(id) {
            if lv > p.lv.as_f64().unwrap_or(0.0) {
                p.lv = json!(lv);
            }
        }
        if let Some(k) = self.known.get_mut(id) {
            if lv > k.lv.as_f64().unwrap_or(0.0) {
                k.lv = json!(lv);
            }
        }
    }

    fn guild_in(&mut self, m: &Value) {
        let Some(id) = m.get("id").and_then(Value::as_str) else {
            return;
        };
        let gt = dfo_wire::relay::law::peers::read_guild_tag(m);
        if id == self.id {
            let was = std::mem::replace(&mut self.heard.gt, gt.clone());
            if !was.is_null() && gt.is_null() {
                self.tell("onGuildGone", vec![]);
            }
            return;
        }
        if let Some(p) = self.peers.get_mut(id) {
            p.gt = gt.clone();
        }
        if let Some(k) = self.known.get_mut(id) {
            k.gt = gt;
        }
    }

    fn roll_in(&mut self, m: &Value, room: &str, now: f64) {
        let mut roll = Map::new();
        for k in ["n", "m", "k", "dice", "total"] {
            if let Some(v) = m.get(k) {
                roll.insert(k.into(), v.clone());
            }
        }
        let roll = Value::Object(roll);
        let Some(id) = m.get("id").and_then(Value::as_str) else {
            return;
        };
        if !truthy(Some(&law("validRoll", &roll))) {
            return;
        }
        let ch = m
            .get("ch")
            .and_then(Value::as_str)
            .filter(|c| dfo_wire::relay::CHAT_LINE_CHANNELS.contains(c));
        if !self.line_in(room, ch, now) {
            return;
        }
        let line = json!({
            "id": id, "name": sanitize_name(m.get("name").unwrap_or(&Value::Null)),
            "at": finite(m.get("at")).unwrap_or(now), "mine": id == self.id,
            "sub": super::sub_of(m), "ch": ch, "roll": roll,
        });
        self.tell("onRoll", vec![line]);
    }

    fn social_in(&mut self, m: &Value, room: &str, now: f64) {
        let k = m.get("k").and_then(Value::as_str);
        let line = matches!(k, Some("note" | "error"));
        let (book, hz) = if line {
            (&mut self.heard.note, L::NOTE_IN_HZ_MAX)
        } else {
            (&mut self.heard.social, L::SOCIAL_IN_HZ_MAX)
        };
        let g = token_gate(book.get(room).copied(), now, hz as f64, hz as f64);
        book.insert(room.to_string(), g.bucket);
        if !g.pass {
            return;
        }
        let f = law("validSocialFrame", m);
        let busy = k_of(&f) == "error" && f.get("m").and_then(Value::as_str) == Some("busy");
        if busy {
            if let Some((quest, at)) = self.orders.quest_sent.clone() {
                if now - at <= L::QUEST_HUB_MIN_MS as f64 {
                    self.orders.quest_sent = None;
                    self.tell("onQuestBusy", vec![quest]);
                }
            }
        }
        if truthy(Some(&f)) {
            self.tell("onSocial", vec![f]);
        }
    }

    fn found_in(&mut self, m: &Value, room: &str, primary: bool, now: f64) {
        let Some(l) = m.get("l").and_then(Value::as_array) else {
            return;
        };
        let all = m.get("all").and_then(Value::as_f64) == Some(1.0);
        if !primary || !rooms::is_chat_room(room) || (!rooms::is_social_room(room) && !all) {
            return;
        }
        let read = |n: usize| -> Vec<(String, Value)> {
            l.iter()
                .take(n)
                .filter_map(|p| {
                    let id = p.get("id").and_then(Value::as_str)?;
                    let mut row = json!({"id": id, "name": sanitize_name(p.get("name").unwrap_or(&Value::Null)),
                        "sub": super::sub_of(p)});
                    if let (Some(r), Value::Object(b)) = (row.as_object_mut(), law("readBadge", p)) {
                        r.extend(b);
                    }
                    Some((id.to_string(), row))
                })
                .collect()
        };
        if m.get("g").and_then(Value::as_f64) == Some(1.0) {
            self.orders.guild_online = read(HUB_GUILD_WHO_MAX).into_iter().collect();
            return;
        }
        if all {
            self.orders.hub_online = read(CHAT_ROSTER_MAX).into_iter().collect();
            return;
        }
        let Some(q) = m.get("q").and_then(Value::as_str) else {
            return;
        };
        let list: Vec<Value> = read(HUB_FIND_MAX).into_iter().map(|(_, p)| p).collect();
        let asks = &mut self.orders.box_asks;
        let had = asks.len();
        asks.retain(|(k, _)| k != q);
        let boxed = asks.len() != had;
        let busy = m.get("busy").and_then(Value::as_f64) == Some(1.0);
        if !busy {
            self.orders.hub_found = Some((q.to_string(), json!(list), now));
        }
        if !boxed {
            self.tell("onFound", vec![json!({"q": q, "l": list, "busy": busy})]);
        }
    }

    /// A party member's automap piece or quest, gated by room and by sender.
    fn shared_in(&mut self, kind: &str, m: &Value, room: &str, now: f64) {
        let quest = kind == "quest";
        let f = law(
            if quest {
                "validQuestFrame"
            } else {
                "validAmapFrame"
            },
            m,
        );
        let Some(acct) = f
            .get("acct")
            .and_then(Value::as_str)
            .filter(|_| truthy(Some(&f)))
        else {
            return;
        };
        if Some(acct) == self.acct_id() {
            return;
        }
        let min = if quest {
            L::QUEST_HUB_MIN_MS
        } else {
            L::AMAP_HUB_MIN_MS
        } as f64;
        let cap = (L::PARTY_MAX - 1) as f64;
        let h = &mut self.heard;
        let (rooms_b, by) = if quest {
            (&mut h.quest_room, &mut h.quest)
        } else {
            (&mut h.amap_room, &mut h.amap)
        };
        let g = token_gate(rooms_b.get(room).copied(), now, cap * 1000.0 / min, cap);
        rooms_b.insert(room.to_string(), g.bucket);
        if !g.pass {
            return;
        }
        if by.len() > IN_SENDERS_MAX {
            by.clear();
        }
        let key = format!("{room}|{acct}");
        if by.get(&key).is_some_and(|last| now - last < min) {
            return;
        }
        by.insert(key, now);
        let name = f["name"].clone();
        if quest {
            self.tell("onQuestShared", vec![json!(acct), name, f["quest"].clone()]);
        } else {
            self.tell(
                "onAmap",
                vec![json!(acct), name, f["k"].clone(), f["r"].clone()],
            );
        }
    }

    /// A room let go takes its inbound gates with it.
    pub(super) fn forget_heard(&mut self, room: &str) {
        let h = &mut self.heard;
        h.social.remove(room);
        h.note.remove(room);
        h.party.remove(room);
        h.quest_room.remove(room);
        h.amap_room.remove(room);
        let pre = format!("{room}|");
        h.quest.retain(|k, _| !k.starts_with(&pre));
        h.amap.retain(|k, _| !k.starts_with(&pre));
    }

    /// `_renameRoom`'s half for the inbound gates: a crossing my socket covers keeps each room's buckets under the new
    /// name, so a flood spent before the crossing stays spent after it.
    pub(super) fn rename_heard(&mut self, from: &str, to: &str) {
        let h = &mut self.heard;
        for m in [
            &mut h.social,
            &mut h.note,
            &mut h.party,
            &mut h.quest_room,
            &mut h.amap_room,
        ] {
            if let Some(b) = m.remove(from) {
                m.insert(to.to_string(), b);
            }
        }
        let pre = format!("{from}|");
        for m in [&mut h.quest, &mut h.amap] {
            let keys: Vec<String> = m.keys().filter(|k| k.starts_with(&pre)).cloned().collect();
            for k in keys {
                if let Some(v) = m.shift_remove(&k) {
                    m.insert(format!("{to}{}", &k[from.len()..]), v);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_law_named_here_is_ported() {
        for n in [
            "validWildOut",
            "validDuelRefOut",
            "validVitOut",
            "validWildRefOut",
            "readArenaOut",
            "validGateOut",
            "validSiegeOut",
            "validRaidOut",
            "validStaffEventOut",
            "validSerpentOut",
            "validDragonOut",
            "validWdunOut",
            "validRiteOut",
            "validDelveOut",
            "validStarOut",
            "validSdOut",
            "validKetchOut",
            "validEgOut",
            "readWatchReceipt",
            "validGrantOut",
            "validOwOut",
            "validParkYeet",
            "validHoldemOut",
            "validIliacOut",
            "validGambitOut",
            "validLiveEvent",
            "validHomeFrame",
            "mutedUntilOf",
            "validStaffTeleportOut",
            "validFollowOut",
            "validRelayCfgOut",
            "hubHopOf",
            "validPartyFrame",
            "validTradeData",
            "validCastData",
            "validCardData",
            "validPageData",
            "validDuelData",
            "validWedData",
            "validWildData",
            "wildDirected",
            "validTravellerFrame",
            "validRoll",
            "validSocialFrame",
            "readBadge",
            "validQuestFrame",
            "validAmapFrame",
        ] {
            assert!(dfo_wire::relay::law::by_name(n).is_some(), "{n}");
        }
    }
}
