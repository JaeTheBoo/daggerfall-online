//! The hub's and the room's spoken sends (online.js `sendRoll` ... `shareAutomap`), and the held orders - renown,
//! guild and home - that wait for a socket whose relay knows them.

use super::{HaloStatus, RelaySession, SockId};
use crate::gate::{token_gate, Bucket};
use crate::js::{number, stringify};
use crate::rooms;
use dfo_wire::relay::law::{core::sanitize_chat_str, hub, peers};
use dfo_wire::relay::limits as L;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// `GUILD_SEND_MS`: one held guild or home order a socket this often.
pub const GUILD_SEND_MS: f64 = 1_500.0;
/// `GUILD_RESEND_MS`: a held order said once more after this.
pub const GUILD_RESEND_MS: f64 = 5_000.0;
/// `RENOWN_RESEND_MS`: a rise a room has not confirmed goes again after this.
pub const RENOWN_RESEND_MS: f64 = 3_000.0;
const ORDER_KEEP_MS: f64 = 50_000.0;
const HUB_FIND_Q_MAX: usize = 24;
const HUB_FIND_ASK_MS: f64 = 1_500.0;
const HUB_FIND_FRESH_MS: f64 = 15_000.0;
const HUB_WHO_MS: f64 = 15_000.0;
const HUB_GUILD_WHO_MS: f64 = 30_000.0;
const CHAT_ROSTER_MAX: f64 = 512.0;
const PARTY_SEND_MS: f64 = 1_000.0;
const TRAV_SEND_MIN_MS: f64 = 10_000.0;
const QUEST_SEND_MS: f64 = 10_000.0;
const AMAP_SEND_MS: f64 = 6_000.0;
const WHERE_NOTE_MOVING_MS: f64 = 5_000.0;
const WHERE_NOTE_STILL_MS: f64 = 60_000.0;

/// A held guild order (`_gdHeld`'s entry): what each socket has had of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildHeld {
    t: String,
    frame: String,
    until: f64,
    sent: HashMap<SockId, (u32, f64)>,
}

/// A held home order (`_hmHeld`'s entry).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HomeHeld {
    frame: String,
    until: f64,
    n: u32,
    at: f64,
}

/// A socket's renown state (`_rnOf`): its relay knows the frame, the level it confirmed, the last said.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenownSock {
    pub(super) ok: bool,
    pub(super) lv: f64,
    sent: f64,
    at: f64,
    bucket: Option<Bucket>,
}

impl Default for RenownSock {
    fn default() -> Self {
        Self {
            ok: false,
            lv: 0.0,
            sent: 0.0,
            at: f64::NEG_INFINITY,
            bucket: None,
        }
    }
}

/// The held orders and the hub's asks' clocks.
#[derive(Debug, Clone, PartialEq)]
pub struct Orders {
    pub(super) rn_order: Option<(String, f64, f64)>,
    pub(super) rn_sock: HashMap<SockId, RenownSock>,
    pub(super) gd_held: Vec<GuildHeld>,
    pub(super) gd_sock: HashMap<SockId, (bool, f64)>,
    pub(super) hm_held: Vec<HomeHeld>,
    pub(super) hm_at: f64,
    /// My own renown level (`lv`).
    pub lv: f64,
    pub(super) box_asks: Vec<(String, f64)>,
    pub(super) box_ask_at: f64,
    /// The hub's last search answer's question and when (`hubFound`).
    pub hub_found: Option<(String, Value, f64)>,
    pub(super) quest_sent: Option<(Value, f64)>,
    /// Everyone online the hub listed (`hubOnline`), by id.
    pub hub_online: indexmap::IndexMap<String, Value>,
    /// My guild online (`guildOnline`), by id.
    pub guild_online: indexmap::IndexMap<String, Value>,
    pub(super) hub_who_at: f64,
    pub(super) guild_who_at: f64,
    pub(super) last_party: Option<String>,
    pub(super) last_party_at: f64,
    pub(super) last_trav_at: f64,
    pub(super) last_quest_at: f64,
    pub(super) last_amap_at: f64,
}

impl Default for Orders {
    fn default() -> Self {
        let never = f64::NEG_INFINITY;
        Self {
            rn_order: None,
            rn_sock: HashMap::new(),
            gd_held: Vec::new(),
            gd_sock: HashMap::new(),
            hm_held: Vec::new(),
            hm_at: never,
            lv: 0.0,
            box_asks: Vec::new(),
            box_ask_at: never,
            hub_found: None,
            quest_sent: None,
            hub_online: indexmap::IndexMap::new(),
            guild_online: indexmap::IndexMap::new(),
            hub_who_at: never,
            guild_who_at: never,
            last_party: None,
            last_party_at: never,
            last_trav_at: never,
            last_quest_at: never,
            last_amap_at: never,
        }
    }
}

fn order_ok(o: &str) -> bool {
    !o.is_empty() && dfo_wire::relay::js_len(o) <= 1024
}

/// `relayKnowsLiveEvent(v, kind)`.
fn knows_event(v: Option<&str>, kind: &str) -> bool {
    let min = match kind {
        "dread" => L::EVENT_RELAY_MIN,
        "sunbaby" => 163,
        "rocket" => 253,
        "newera" => 303,
        _ => return false,
    };
    rooms::relay_at_least(v, min)
}

/// relayCfg.js `relayCfgSupported(v, k)`.
fn cfg_knows(v: Option<&str>, k: &str) -> bool {
    let key = match k {
        "gateThread" | "serpentThread" | "sdThread" | "egThread" => 250,
        "ktRole" | "ktThread" => 255,
        "cellSeed" => 260,
        "lootDoor" => 273,
        "sdCollapse" => 275,
        "claims" => 315,
        "moves" => 319,
        "eventKills" => 335,
        "stockLaw" | "arenaPvp" | "bossBlows" => 337,
        _ => 0,
    };
    rooms::relay_at_least(v, key.max(192))
}

impl RelaySession {
    /// The open sockets of my room and my halos, mine first (`down(this._ws) ... down(h.ws)`).
    fn order_socks(&self) -> Vec<SockId> {
        let mut l: Vec<SockId> = self.open_ws().into_iter().collect();
        l.extend(
            self.halo
                .values()
                .filter(|h| h.status == HaloStatus::Open)
                .filter_map(|h| h.ws),
        );
        l
    }

    fn hub_ws(&self) -> Option<SockId> {
        self.open_ws()
            .filter(|_| rooms::is_social_room(&self.room.clone().unwrap_or_default()))
    }

    /// One gate on a named bucket, spent when `go` says the frame went.
    fn gate_go(
        &mut self,
        bucket: &str,
        hz: f64,
        now: f64,
        go: impl FnOnce(&mut Self) -> bool,
    ) -> bool {
        let g = token_gate(self.buckets.get(bucket).copied(), now, hz, hz);
        if !g.pass || !go(self) {
            return false;
        }
        self.buckets.insert(bucket.to_string(), g.bucket);
        true
    }

    /// `sendRoll(spec, {ch})`: dice for the room (or a channel) to see.
    pub fn send_roll(&mut self, spec: &Value, ch: Option<&str>, now: f64) -> bool {
        let int = |k: &str, lo: f64, hi: f64| {
            crate::js::is_integer(spec.get(k)) && (lo..=hi).contains(&number(spec.get(k)))
        };
        let ok = int("n", 1.0, L::ROLL_DICE_MAX as f64)
            && int("m", 2.0, L::ROLL_SIDES_MAX as f64)
            && int("k", -(L::ROLL_MOD_MAX as f64), L::ROLL_MOD_MAX as f64);
        if !ok || !self.ok("roll") {
            return false;
        }
        if let Some(c) = ch {
            let routed = if c == "guild" {
                self.guild_ok
            } else {
                self.chan_ok
            };
            if !dfo_wire::relay::CHAT_LINE_CHANNELS.contains(&c) || !routed {
                return false;
            }
        }
        let mut f = Map::new();
        f.insert("t".into(), json!("roll"));
        for k in ["n", "m", "k"] {
            f.insert(k.into(), spec[k].clone());
        }
        if let Some(c) = ch {
            f.insert("ch".into(), json!(c));
        }
        self.gate_go("roll", L::ROLL_HZ_MAX as f64, now, |s| {
            s.send(&Value::Object(f), now)
        })
    }

    /// `sendGuildOrder(order)`: a guild order held until a socket whose relay knows guilds takes it.
    pub fn send_guild_order(&mut self, order: &str, now: f64) -> bool {
        self.hold_guild("guild", order, now)
    }

    /// `sendGuildOut(order)`: a guild's word out, held as the order is.
    pub fn send_guild_out(&mut self, order: &str, now: f64) -> bool {
        self.hold_guild("guildout", order, now)
    }

    fn hold_guild(&mut self, t: &str, order: &str, now: f64) -> bool {
        if !order_ok(order) {
            return false;
        }
        let held = GuildHeld {
            t: t.into(),
            frame: stringify(&json!({"t": t, "order": order})),
            until: now + ORDER_KEEP_MS,
            sent: HashMap::new(),
        };
        let o = &mut self.orders;
        if t == "guild" {
            o.gd_held.retain(|h| h.t != "guild");
            o.gd_held.push(held);
        } else {
            o.gd_held.insert(0, held);
        }
        self.flush_guild(now) > 0
    }

    /// `_flushGuild`: each socket whose relay knows guilds, one held order every GUILD_SEND_MS.
    pub(super) fn flush_guild(&mut self, now: f64) -> usize {
        self.orders.gd_held.retain(|h| now < h.until);
        if self.orders.gd_held.is_empty() {
            return 0;
        }
        let mut went = 0;
        for ws in self.order_socks() {
            let (ok, at) = self
                .orders
                .gd_sock
                .get(&ws)
                .copied()
                .unwrap_or((false, f64::NEG_INFINITY));
            if !ok || now - at < GUILD_SEND_MS {
                continue;
            }
            let held = &self.orders.gd_held;
            let i = held
                .iter()
                .position(|x| !x.sent.contains_key(&ws))
                .or_else(|| {
                    held.iter().position(|x| {
                        x.sent
                            .get(&ws)
                            .is_some_and(|(n, a)| *n == 1 && now - a >= GUILD_RESEND_MS)
                    })
                });
            let Some(i) = i else {
                continue;
            };
            let frame = self.orders.gd_held[i].frame.clone();
            self.put(ws, frame, now);
            self.orders.gd_sock.insert(ws, (true, now));
            went += 1;
            let e = self.orders.gd_held[i].sent.entry(ws).or_insert((0, now));
            e.0 += 1;
        }
        went
    }

    /// `sendHomeOrder(order)`: a home order to the hub, held HOME_ORDER_KEEP_MS and said twice at most.
    pub fn send_home_order(&mut self, order: &str, now: f64) -> bool {
        if !order_ok(order) {
            return false;
        }
        self.orders.hm_held.push(HomeHeld {
            frame: stringify(&json!({"t": "home", "order": order})),
            until: now + ORDER_KEEP_MS,
            n: 0,
            at: f64::NEG_INFINITY,
        });
        self.flush_home(now) > 0
    }

    pub(super) fn flush_home(&mut self, now: f64) -> usize {
        self.orders.hm_held.retain(|h| now < h.until && h.n < 2);
        let Some(ws) = self.hub_ws().filter(|_| self.ok("home")) else {
            return 0;
        };
        if self.orders.hm_held.is_empty() || now - self.orders.hm_at < GUILD_SEND_MS {
            return 0;
        }
        let held = &self.orders.hm_held;
        let Some(i) = held.iter().position(|x| x.n == 0).or_else(|| {
            held.iter()
                .position(|x| x.n == 1 && now - x.at >= GUILD_RESEND_MS)
        }) else {
            return 0;
        };
        let frame = held[i].frame.clone();
        self.put(ws, frame, now);
        self.orders.hm_at = now;
        let h = &mut self.orders.hm_held[i];
        h.n += 1;
        h.at = now;
        1
    }

    /// `sendRenownOrder(order, lv)`: a renown rise, held until each room confirms it.
    pub fn send_renown_order(&mut self, order: &str, lv: &Value, now: f64) -> bool {
        let level = peers::read_renown(&json!({"lv": lv}));
        if level.is_number() && number(Some(&level)) > self.orders.lv {
            self.orders.lv = number(Some(&level));
        }
        if !order_ok(order) || level.is_null() {
            return false;
        }
        let level = number(Some(&level));
        if self.orders.rn_order.as_ref().is_none_or(|o| level >= o.1) {
            self.orders.rn_order = Some((order.to_string(), level, now + ORDER_KEEP_MS));
        }
        self.flush_renown(now) > 0
    }

    /// `heldRenown()`: the rise still held, `(order, lv)`.
    pub fn held_renown(&self, now: f64) -> Option<(String, f64)> {
        self.orders
            .rn_order
            .as_ref()
            .filter(|o| now < o.2)
            .map(|o| (o.0.clone(), o.1))
    }

    pub(super) fn flush_renown(&mut self, now: f64) -> usize {
        let Some((order, lv, until)) = self.orders.rn_order.clone() else {
            return 0;
        };
        if now >= until {
            self.orders.rn_order = None;
            return 0;
        }
        let frame = stringify(&json!({"t": "renown", "order": order}));
        let mut went = 0;
        for ws in self.order_socks() {
            let st = self.orders.rn_sock.get(&ws).copied().unwrap_or_default();
            if !st.ok || st.lv >= lv || (st.sent >= lv && now - st.at < RENOWN_RESEND_MS) {
                continue;
            }
            let hz = L::RENOWN_HZ_MAX as f64;
            let g = token_gate(st.bucket, now, hz, hz);
            if !g.pass {
                continue;
            }
            self.put(ws, frame.clone(), now);
            self.orders.rn_sock.insert(
                ws,
                RenownSock {
                    bucket: Some(g.bucket),
                    at: now,
                    sent: lv,
                    ..st
                },
            );
            went += 1;
        }
        went
    }

    /// `sendRed(text)`: the server's red line.
    pub fn send_red(&mut self, text: &str, now: f64) -> bool {
        let line = sanitize_chat_str(text);
        !line.is_empty()
            && self.gate_go("red", L::RED_HZ_MAX as f64, now, |s| {
                s.send(&json!({"t": "say", "text": line}), now)
            })
    }

    /// `sendDm(text)`: the dungeon master's narration.
    pub fn send_dm(&mut self, text: &str, now: f64) -> bool {
        let line = sanitize_chat_str(text);
        !line.is_empty()
            && self.ok("dm")
            && self.gate_go("dm", L::DM_HZ_MAX as f64, now, |s| {
                s.send(&json!({"t": "narrate", "text": line}), now)
            })
    }

    /// `sendStage(kind)`: a live event staged on the hub (`""` ends it).
    pub fn send_stage(&mut self, kind: &str, now: f64) -> bool {
        if !kind.is_empty() && !knows_event(self.relay_v.as_deref(), kind) {
            return false;
        }
        let room = self.room.clone().unwrap_or_default();
        if !self.ok("event") || !rooms::is_social_room(&room) {
            return false;
        }
        self.gate_go("event", L::EVENT_HZ_MAX as f64, now, |s| {
            s.send(&json!({"t": "stage", "kind": kind}), now)
        })
    }

    /// `sendMuteOrder(order)`, `sendBanOrder(order)`: a moderator's signed order, on one bucket.
    pub fn send_mod_order(&mut self, t: &str, order: &str, now: f64) -> bool {
        if !order_ok(order) || (t == "ban" && !self.ok("ban")) || !["mute", "ban"].contains(&t) {
            return false;
        }
        self.gate_go("mute", L::MUTE_HZ_MAX as f64, now, |s| {
            s.send(&json!({"t": t, "order": order}), now)
        })
    }

    /// `sendRelayCfg(frame)`: a relay setting, to a hub whose relay knows it.
    pub fn send_relay_cfg(&mut self, frame: &Value, now: f64) -> bool {
        if !self.ok("relayCfg") || !rooms::is_social_room(&self.room.clone().unwrap_or_default()) {
            return false;
        }
        let m = hub::valid_relay_cfg_in(frame);
        let Value::Object(m) = m else {
            return false;
        };
        let k = m.get("k").and_then(Value::as_str).unwrap_or_default();
        if !cfg_knows(self.relay_v.as_deref(), k) {
            return false;
        }
        let mut f = Map::new();
        f.insert("t".into(), json!("cfg"));
        f.extend(m);
        self.send(&Value::Object(f), now)
    }

    /// `sendFind(q)`: a search of everyone online by name.
    pub fn send_find(&mut self, q: &str, now: f64) -> bool {
        if !self.ok("find") || !rooms::is_social_room(&self.room.clone().unwrap_or_default()) {
            return false;
        }
        let t = js_cut(q.trim(), HUB_FIND_Q_MAX);
        self.orders.box_asks.retain(|(k, _)| *k != t);
        !t.is_empty() && self.send(&json!({"t": "find", "q": t}), now)
    }

    /// `askFind(q)`: the chat box's search, asked of the hub only when its list is cut.
    pub fn ask_find(&mut self, q: &str, now: f64) -> bool {
        let t = js_cut(&q.trim().to_lowercase(), HUB_FIND_Q_MAX)
            .trim()
            .to_string();
        if t.is_empty() {
            self.orders.hub_found = None;
            return false;
        }
        let room = self.room.clone().unwrap_or_default();
        if t.starts_with('#')
            || !self.ok("find")
            || !rooms::is_social_room(&room)
            || !self.ws.is_some_and(|w| self.welcomed.contains(&w))
        {
            return false;
        }
        let known = (self.peers.len() + self.orders.hub_online.len() + 1) as f64;
        if self.room_count.is_none_or(|n| n <= known) {
            return false;
        }
        let o = &mut self.orders;
        if now - o.box_ask_at < HUB_FIND_ASK_MS {
            return false;
        }
        if o.hub_found
            .as_ref()
            .is_some_and(|(fq, _, at)| *fq == t && now - at < HUB_FIND_FRESH_MS)
        {
            return false;
        }
        o.box_asks.retain(|(_, at)| now - at < HUB_FIND_FRESH_MS);
        if o.box_asks.iter().any(|(k, _)| *k == t) {
            return false;
        }
        if !self.send(&json!({"t": "find", "q": t}), now) {
            return false;
        }
        self.orders.box_ask_at = now;
        self.orders.box_asks.push((t, now));
        true
    }

    /// `sendHubWho()`: everyone online on my channel's shard, while its count is small.
    pub fn send_hub_who(&mut self, now: f64) -> bool {
        let room = self.room.clone().unwrap_or_default();
        if !rooms::is_channel_shard(&room) || !self.ws.is_some_and(|w| self.welcomed.contains(&w)) {
            return false;
        }
        if self.room_count.is_some_and(|n| n > CHAT_ROSTER_MAX) {
            self.orders.hub_online.clear();
            return false;
        }
        if now - self.orders.hub_who_at < HUB_WHO_MS {
            return false;
        }
        self.orders.hub_who_at = now;
        self.send(&json!({"t": "find", "all": 1}), now)
    }

    /// `sendGuildWho()`: my guild online.
    pub fn send_guild_who(&mut self, now: f64) -> bool {
        let room = self.room.clone().unwrap_or_default();
        if !self.ok("find")
            || !rooms::is_social_room(&room)
            || !self.ws.is_some_and(|w| self.welcomed.contains(&w))
        {
            return false;
        }
        if now - self.orders.guild_who_at < HUB_GUILD_WHO_MS {
            return false;
        }
        self.orders.guild_who_at = now;
        self.send(&json!({"t": "find", "g": 1}), now)
    }

    /// `sendStaffTeleport(frame)`: a staff teleport's word to the hub.
    pub fn send_staff_teleport(&mut self, frame: &Value, now: f64) -> bool {
        if !self.ok("staffTeleport")
            || !rooms::is_social_room(&self.room.clone().unwrap_or_default())
        {
            return false;
        }
        let m = hub::valid_staff_teleport_in(frame);
        let k = m.get("k").and_then(Value::as_str);
        let dest = m.get("dest").filter(|d| !d.is_null());
        let unavailable = |s: &mut Self| {
            s.send(
                &json!({"t": "stp", "k": "answer", "ticket": m["ticket"], "error": "unavailable"}),
                now,
            )
        };
        if k == Some("answer") && dest.is_some() && !self.ok("worldPixels") {
            let p = &m["dest"]["pixel"];
            if !super::laws::bay_map_pixel(p.get("x"), p.get("y")) {
                return unavailable(self);
            }
        }
        if k == Some("pull") && !self.ok("staffPull") {
            return false;
        }
        if dest.and_then(|d| d.get("kind")).and_then(Value::as_str) == Some("abyss")
            && !self.ok("abyssWorld")
        {
            let a = &m["dest"]["abyss"];
            if !super::laws::bay_map_pixel(a.get("PitMapX"), a.get("PitMapY")) {
                return k == Some("answer") && unavailable(self);
            }
        }
        let Value::Object(m) = m else {
            return false;
        };
        let mut f = Map::new();
        f.insert("t".into(), json!("stp"));
        f.extend(m);
        self.send(&Value::Object(f), now)
    }

    /// `sendSocial(act)`: a friend, party or guild act, to the hub.
    pub fn send_social(&mut self, act: &Value, now: f64) -> bool {
        if self.acct.is_none() {
            return false;
        }
        let Value::Object(shaped) = hub::valid_social_act(act) else {
            return false;
        };
        if shaped.get("k").and_then(Value::as_str) == Some("party.lead") && !self.ok("partyLead") {
            return false;
        }
        let mut f = Map::new();
        f.insert("t".into(), json!("social"));
        f.extend(shaped);
        self.gate_go("social", L::SOCIAL_HZ_MAX as f64, now, |s| {
            s.send(&Value::Object(f), now)
        })
    }

    /// `sendParty(p, {force, urgent})`: my place to my party (or my where note, alone).
    pub fn send_party(&mut self, p: &Value, force: bool, urgent: bool, now: f64) -> bool {
        if self.acct.is_none() {
            return false;
        }
        let pose = hub::valid_party_pose(p);
        if pose.is_null() {
            return false;
        }
        let s = stringify(&pose);
        let o = &self.orders;
        let changed = o.last_party.as_deref() != Some(s.as_str());
        if self.solo {
            let due = now - o.last_party_at
                >= if changed {
                    WHERE_NOTE_MOVING_MS
                } else {
                    WHERE_NOTE_STILL_MS
                };
            if !self.ok("follow") || !due {
                return false;
            }
        } else if !urgent && (now - o.last_party_at < PARTY_SEND_MS || (!force && !changed)) {
            return false;
        }
        let frame = json!({"t": "party", "p": pose});
        if !self.gate_go("party", L::PARTY_HZ_MAX as f64, now, |x| {
            x.send(&frame, now)
        }) {
            return false;
        }
        self.orders.last_party = Some(s);
        self.orders.last_party_at = now;
        true
    }

    /// `sendTraveller(p)`: my mark on my region's map (null takes it off), with its words.
    pub fn send_traveller(&mut self, p: &Value, now: f64) -> bool {
        if !self.ok("trav") || !rooms::is_region_room(&self.room.clone().unwrap_or_default()) {
            return false;
        }
        let mut rest = p.as_object().cloned().unwrap_or_default();
        let bd = rest.remove("bd");
        let sr = rest.remove("sr");
        let rest = Value::Object(rest);
        let mark = if p.is_null() {
            Value::Null
        } else {
            hub::valid_traveller_mark(&rest)
        };
        if !p.is_null() && mark.is_null() {
            return false;
        }
        let mut f = Map::new();
        f.insert("t".into(), json!("trav"));
        f.insert("p".into(), mark.clone());
        if !mark.is_null() {
            for (k, w) in [("bd", bd), ("sr", sr)] {
                let some = w.as_ref().is_some_and(|w| {
                    w.as_array().is_some_and(|a| !a.is_empty())
                        || w.as_str().is_some_and(|s| !s.is_empty())
                });
                if !some {
                    continue;
                }
                let ok = hub::valid_trav_words(&json!({"p": rest, k: w}));
                if let Some(v) = ok.get(k).filter(|v| crate::smooth::truthy(Some(v))) {
                    f.insert(k.into(), v.clone());
                }
            }
            if now - self.orders.last_trav_at < TRAV_SEND_MIN_MS {
                return false;
            }
        }
        if !self.send(&Value::Object(f), now) {
            return false;
        }
        if !mark.is_null() {
            self.orders.last_trav_at = now;
        }
        true
    }

    /// `shareQuest({questName, displayName, data})`: a quest shared with my party.
    pub fn share_quest(&mut self, share: &Value, now: f64) -> bool {
        let name = share
            .get("questName")
            .and_then(Value::as_str)
            .filter(|n| !n.is_empty());
        let data = share.get("data").filter(|d| d.is_object() || d.is_array());
        let (Some(name), Some(data), true) = (name, data, self.acct.is_some()) else {
            return false;
        };
        if now - self.orders.last_quest_at < QUEST_SEND_MS {
            return false;
        }
        let shown = share
            .get("displayName")
            .and_then(Value::as_str)
            .unwrap_or("");
        let quest = quest_of(name, shown, data);
        if !self.send(&json!({"t": "quest", "quest": quest}), now) {
            return false;
        }
        self.orders.last_quest_at = now;
        self.orders.quest_sent = Some((quest_of(name, shown, data), now));
        true
    }

    /// `shareAutomap(k, r)`: a piece of my automap shared with my party.
    pub fn share_automap(&mut self, k: &Value, r: &Value, now: f64) -> bool {
        if self.acct.is_none() || !self.ok("amap") {
            return false;
        }
        let Value::Object(body) = hub::amap_body(&json!({"k": k, "r": r})) else {
            return false;
        };
        if now - self.orders.last_amap_at < AMAP_SEND_MS {
            return false;
        }
        let mut f = Map::new();
        f.insert("t".into(), json!("amap"));
        f.extend(body);
        if !self.send(&Value::Object(f), now) {
            return false;
        }
        self.orders.last_amap_at = now;
        true
    }

    /// `_forgetHubLists()`: the hub's lists go with the room they were asked in.
    pub(super) fn forget_hub_lists(&mut self) {
        let o = &mut self.orders;
        o.hub_online.clear();
        o.hub_who_at = f64::NEG_INFINITY;
        o.guild_online.clear();
        o.guild_who_at = f64::NEG_INFINITY;
        o.hub_found = None;
        o.box_asks.clear();
        o.box_ask_at = f64::NEG_INFINITY;
    }
}

fn quest_of(name: &str, shown: &str, data: &Value) -> Value {
    json!({"questName": name, "displayName": shown, "data": data})
}

/// `s.slice(0, n)` in UTF-16 units, never splitting a char.
fn js_cut(s: &str, n: usize) -> String {
    let mut used = 0;
    s.chars()
        .take_while(|c| {
            used += c.len_utf16();
            used <= n
        })
        .collect()
}
