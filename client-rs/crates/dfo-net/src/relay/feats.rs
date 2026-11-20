//! The lease (net/roomLease.js), the yard push (net/yardPush.js), the look, the welcome's word on what the relay
//! knows, and the sends of the features this port carries.

use super::{Effect, Event, RelaySession, SockId, Status};
use crate::gate::{token_gate, Bucket};
use crate::js::{is_safe_integer, number, stringify};
use crate::rooms::{self, relay_at_least};
use dfo_wire::relay::law::core::valid_look;
use dfo_wire::relay::law::{hub::valid_yard_frame, tables};
use dfo_wire::relay::limits as L;
use serde_json::{json, Map, Value};

/// `LEASE_MS`: the hub's lease is asked this often while the door is on.
pub const LEASE_MS: f64 = 120_000.0;
/// `LEASE_FRAME_MIN_MS`: the relay's least gap between two lease frames.
pub const LEASE_FRAME_MIN_MS: f64 = 5_000.0;
/// `LEASE_HELD_MS`: a lease older than this is handed on nowhere.
pub const LEASE_HELD_MS: f64 = (300.0 - 15.0) * 1000.0;
/// `LEASE_HAND_MIN_MS`: a socket hands a newer lease no sooner than this after its last.
pub const LEASE_HAND_MIN_MS: f64 = LEASE_FRAME_MIN_MS + 1000.0;
/// `LEASE_ASK_SLACK_MS`: an ask the relay's word brought forward waits this past the frame gap.
pub const LEASE_ASK_SLACK_MS: f64 = 500.0;
/// `LEASE_RELAY_MIN`: the relay that knows the lease frame.
pub const LEASE_RELAY_MIN: i64 = 242;
/// `YARD_ORDER_KEEP_MS`: a yard order is carried this long.
pub const YARD_ORDER_KEEP_MS: f64 = 50_000.0;
/// `YARD_SEND_MS`: one yard order a gap this long (`ceil(1000 / YARD_ORDER_HZ_MAX) + 100`, the hub's rate 2).
pub const YARD_SEND_MS: f64 = 600.0;
/// `YARD_IN_HZ_MAX`: yard frames heard a second.
pub const YARD_IN_HZ_MAX: f64 = 2.0;

/// What a welcome's relay version must reach for each feature (`relaySupports*`), and whether a halo's welcome says
/// it for its own socket.
const FLAGS: &[(&str, i64, bool)] = &[
    ("trade", L::TRADE_RELAY_MIN, false),
    ("cast", L::CAST_RELAY_MIN, false),
    ("lang", L::LANG_RELAY_MIN, false),
    ("tradeChan", L::TRADE_CHAN_RELAY_MIN, false),
    ("roll", L::ROLL_RELAY_MIN, false),
    ("holdem", L::HOLDEM_RELAY_MIN, false),
    ("gambit", L::GAMBIT_RELAY_MIN, false),
    ("iliac", L::ILIAC_RELAY_MIN, false),
    ("dm", L::DM_RELAY_MIN, false),
    ("ban", L::BAN_RELAY_MIN, false),
    ("lease", LEASE_RELAY_MIN, false),
    ("card", L::CARD_RELAY_MIN, false),
    ("page", L::PAGE_RELAY_MIN, false),
    ("duel", L::DUEL_REF_RELAY_MIN, false),
    ("wed", L::WED_RELAY_MIN, false),
    ("vit", L::VIT_RELAY_MIN, false),
    ("own", L::OWN_RELAY_MIN, false),
    ("gp", L::GP_RELAY_MIN, false),
    ("eg", L::EG_RELAY_MIN, false),
    ("park", L::PARK_RELAY_MIN, false),
    ("home", L::HOME_RELAY_MIN, false),
    ("find", L::HUB_SHARDS_RELAY_MIN, false),
    ("trav", L::TRAVELLER_RELAY_MIN, false),
    ("amap", L::PARTY_MAP_RELAY_MIN, false),
    ("foeInventory", L::FOE_INVENTORY_RELAY_MIN, true),
    ("boss", L::BOSS_REF_RELAY_MIN, true),
    ("wild", L::WILD_REF_RELAY_MIN, true),
    ("wildStreets", L::WILD_STREETS_RELAY_MIN, true),
    ("seaPvp", L::SEA_PVP_RELAY_MIN, true),
    ("wildCollect", L::WILD_COLLECT_RELAY_MIN, true),
    ("raid", L::RAID_RELAY_MIN, true),
    ("raidWorld", L::RAID_WORLD_RELAY_MIN, true),
    ("rite", L::RITE_RELAY_MIN, true),
    ("star", L::STAR_RELAY_MIN, true),
    ("ww5", L::WW5_RELAY_MIN, true),
    ("sd", L::SD_RELAY_MIN, true),
    ("serpent", L::SERPENT_RELAY_MIN, true),
    ("dragon", L::DRAGON_RELAY_MIN, true),
    ("dragonBody", L::DRAGON_BODY_RELAY_MIN, true),
    ("ow", L::OW_RELAY_MIN, true),
    ("owGrave", L::OW_GRAVE_RELAY_MIN, true),
    ("owWorld", L::OW_WORLD_RELAY_MIN, true),
    ("look", L::LOOK_RELAY_MIN, true),
    ("sev", 256, true),
    ("caravan", L::CARAVAN_RELAY_MIN, false),
    ("wdun", L::WDUN_RELAY_MIN, false),
    ("wdunGiants", L::WDUN_GIANTS_RELAY_MIN, false),
    ("wdunSea", L::WDUN_SEA_RELAY_MIN, false),
    ("wdunWorld", L::WDUN_WORLD_RELAY_MIN, false),
    ("gate", L::GATE_RELAY_MIN, false),
    ("portents", L::GATE_PORTENTS_RELAY_MIN, false),
    ("siege", L::SIEGE_BATTLE_RELAY_MIN, false),
    ("royal", L::ROYAL_RELAY_MIN, false),
    ("arena", L::ARENA_RELAY_MIN, false),
    ("gateSpent", L::GATE_SPENT_RELAY_MIN, false),
    ("gateSite", L::GATE_SITE_RELAY_MIN, false),
    ("gateLanes", L::GATE_LANES_RELAY_MIN, false),
    ("gateHeal", L::GATE_HEAL_RELAY_MIN, false),
    ("delve", L::DELVE_RELAY_MIN, false),
    ("kt", L::KT_RELAY_MIN, false),
    ("ktTheatres", L::KT_THEATRES_RELAY_MIN, false),
    ("egLand", L::EG_LAND_RELAY_MIN, false),
    ("egPot", L::EG_POT_RELAY_MIN, false),
    ("serpentSite", L::SERPENT_SITE_RELAY_MIN, false),
    ("worldPixels", L::WORLD_WIDE_RELAY_MIN, false),
    ("courtWatch", L::COURT_WATCH_RELAY_MIN, false),
    ("event", L::EVENT_RELAY_MIN, false),
    ("partyTravel", L::PARTY_TRAVEL_RELAY_MIN, false),
    ("restOpt", L::REST_OPT_RELAY_MIN, false),
    ("partyWalk", L::PARTY_WALK_RELAY_MIN, false),
    ("partyLead", L::PARTY_LEAD_RELAY_MIN, false),
    ("provinceRegions", L::PROVINCE_REGIONS_RELAY_MIN, false),
    ("relayCfg", 192, false),
    ("staffTeleport", 159, false),
    ("staffPull", 281, false),
    ("abyssWorld", 284, false),
    ("follow", 247, false),
    ("instance", 208, false),
    ("guildInstance", 276, false),
];

/// One carried yard order: kept until `until`, and due at `due` when a flush was put off for the hub's rate (the JS
/// arms one timer; here the order holds its due time and the next `tick` at or past it sends).
#[derive(Debug, Clone, PartialEq)]
struct YardOrder {
    order: String,
    until: f64,
    due: Option<f64>,
}

/// The yard push's link to the hub (net/yardPush.js, a module of one link in the JS; here the session's own).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Yard {
    linked: bool,
    /// The hub said it hears yard orders (`yd: 1`).
    pub healthy: bool,
    /// Welcomes heard.
    pub epoch: u64,
    held: Vec<YardOrder>,
    sent_at: Option<f64>,
    in_bucket: Option<Bucket>,
}

impl RelaySession {
    /// What the welcome said this session's relay knows, by the JS's name less `Ok` (`tradeOk` is `ok("trade")`).
    pub fn ok(&self, k: &str) -> bool {
        self.oks.get(k).copied().unwrap_or(false)
    }

    /// The welcome's flags, for my socket (`primary`) or a halo's.
    pub(super) fn welcome_flags(&mut self, v: Option<&str>, room: &str, primary: bool) {
        for &(k, min, halo) in FLAGS {
            let on = relay_at_least(v, min);
            if primary {
                self.oks.insert(k, on);
            } else if halo {
                if let Some(h) = self.halo.get_mut(room) {
                    h.oks.insert(k, on);
                }
            }
        }
    }

    // ── the lease ────────────────────────────────────────────────

    /// `sendLease(l)`: my hub's newest lease, to hand on to every lease room. Whether this session takes it now.
    pub fn send_lease(&mut self, l: &str, now: f64) -> bool {
        if l.is_empty() {
            return false;
        }
        self.lease = Some(l.to_string());
        self.lease_at = now;
        self.ok("lease")
            && (self.room.as_deref().is_some_and(rooms::lease_room)
                || self.halo.keys().any(|k| rooms::lease_room(k)))
    }

    /// `leaseFrom(s)`: a second lane of mine takes my session's lease, when it is the newer.
    pub fn lease_from(&mut self, s: &RelaySession) {
        if let Some(l) = &s.lease {
            if s.lease_at > self.lease_at {
                self.lease = Some(l.clone());
                self.lease_at = s.lease_at;
            }
        }
    }

    /// `_leased`'s send: a lease room's socket hands my newest lease on just ahead of its next frame.
    pub(super) fn lease_send(&mut self, sock: SockId, text: String, now: f64) {
        let leased = self
            .made_room
            .get(&sock)
            .is_some_and(|r| rooms::lease_room(r));
        if leased {
            let l = self
                .lease
                .clone()
                .filter(|_| now - self.lease_at < LEASE_HELD_MS);
            let (handed, at) = self
                .lease_hand
                .get(&sock)
                .cloned()
                .unwrap_or((None, f64::NEG_INFINITY));
            let quiet = ["{\"t\":\"ping\"", "{\"t\":\"hello\"", "{\"t\":\"lease\""]
                .iter()
                .any(|p| text.starts_with(p));
            if let Some(l) = l {
                if Some(&l) != handed.as_ref()
                    && now - at >= LEASE_HAND_MIN_MS
                    && self.ok("lease")
                    && self.welcomed.contains(&sock)
                    && !quiet
                {
                    self.effects.push(Effect::Send {
                        sock,
                        text: stringify(&json!({"t": "lease", "l": l})),
                    });
                    self.lease_hand.insert(sock, (Some(l), now));
                }
            }
        }
        self.effects.push(Effect::Send { sock, text });
    }

    /// `tick`'s lease ask: my hub's lease, every LEASE_MS while the door is on (or once, after the relay's word).
    pub(super) fn tick_lease(&mut self, now: f64) {
        if self.ok("lease")
            && (self.lease_door || self.lease_once)
            && self.status == Status::Open
            && self.room.as_deref().is_some_and(rooms::is_social_room)
            && now - self.lease_ask_at >= LEASE_MS
            && self.send(&json!({"t": "lease"}), now)
        {
            self.lease_ask_at = now;
            self.lease_once = false;
        }
    }

    /// A relay's word that rides the lease (a freeze): the lease is asked once, soon.
    pub(super) fn lease_soon(&mut self, now: f64) {
        self.lease_once = true;
        self.lease_ask_at =
            now.max(self.lease_ask_at + LEASE_FRAME_MIN_MS + LEASE_ASK_SLACK_MS) - LEASE_MS;
    }

    // ── the yard push ────────────────────────────────────────────

    pub(super) fn yard_link_welcomed(&mut self, m: &Value, now: f64) {
        self.yard.linked = true;
        self.yard.healthy = m.get("yd").and_then(Value::as_f64) == Some(1.0);
        self.yard.epoch += 1;
        self.yard.sent_at = None;
        self.flush_yard(now);
    }

    pub(super) fn yard_link_closed(&mut self) {
        self.yard.linked = false;
        self.yard.healthy = false;
    }

    /// `carryYardOrder(order)`: a yard order down the hub link, kept YARD_ORDER_KEEP_MS. Whether it went now.
    pub fn carry_yard_order(&mut self, order: &str, now: f64) -> bool {
        if order.is_empty() || dfo_wire::relay::js_len(order) > 1024 {
            return false;
        }
        self.yard.held.push(YardOrder {
            order: order.to_string(),
            until: now + YARD_ORDER_KEEP_MS,
            due: None,
        });
        self.flush_yard(now) > 0
    }

    pub(super) fn flush_yard(&mut self, now: f64) -> usize {
        let due = self.yard_due();
        self.yard.held.retain(|h| now < h.until);
        if let (Some(at), Some(h)) = (due, self.yard.held.first_mut()) {
            // an order that lapsed hands its due time to the next, as the JS timer outlives it
            h.due.get_or_insert(at);
        }
        if self.yard.held.is_empty() || !self.yard.linked || !self.yard.healthy {
            return 0;
        }
        let wait = self
            .yard
            .sent_at
            .map_or(f64::NEG_INFINITY, |s| s + YARD_SEND_MS - now);
        if wait > 0.0 {
            self.arm_yard(now + wait);
            return 0;
        }
        let frame = stringify(&json!({"t": "yard", "order": self.yard.held[0].order}));
        if !self.yard_send(frame, now) {
            return 0;
        }
        self.yard.held.remove(0);
        self.yard.sent_at = Some(now);
        if !self.yard.held.is_empty() {
            self.arm_yard(now + YARD_SEND_MS);
        }
        1
    }

    /// `armFlush`: one flush pending at a time, its due time held by the next order.
    fn arm_yard(&mut self, at: f64) {
        if self.yard_due().is_none() {
            self.yard.held[0].due = Some(at);
        }
    }

    /// When the next carried yard order is due. The driver must tick by then (a frame's tick, every 16-100 ms, is
    /// well inside YARD_SEND_MS); an order is never lost to a late tick, only sent later.
    pub fn yard_due(&self) -> Option<f64> {
        self.yard.held.iter().find_map(|h| h.due)
    }

    pub(super) fn tick_yard(&mut self, now: f64) {
        if self.yard_due().is_some_and(|at| now >= at) {
            for h in &mut self.yard.held {
                h.due = None;
            }
            self.flush_yard(now);
        }
    }

    fn yard_send(&mut self, frame: String, now: f64) -> bool {
        let Some(ws) = self.ws else {
            return false;
        };
        if self.status != Status::Open || !self.room.as_deref().is_some_and(rooms::is_social_room) {
            return false;
        }
        self.raw_send(ws, frame, now);
        self.stats.sent += 1;
        true
    }

    /// The yard push's state: whether the hub hears orders, and how many welcomes it has had.
    pub fn yard_state(&self) -> (bool, u64) {
        (self.yard.healthy, self.yard.epoch)
    }

    pub(super) fn hear_yard(&mut self, m: &Value, now: f64) {
        if !self.yard.linked {
            return;
        }
        let words = valid_yard_frame(m);
        if words.is_null() {
            return;
        }
        let g = token_gate(self.yard.in_bucket, now, YARD_IN_HZ_MAX, YARD_IN_HZ_MAX);
        self.yard.in_bucket = Some(g.bucket);
        if g.pass {
            self.events.push(Event::YardWords(words));
        }
    }

    // ── the look ─────────────────────────────────────────────────

    /// `setLook(look)`: my look changed - said on every socket whose relay knows the frame. Whether it changed.
    pub fn set_look(&mut self, look: &Value, now: f64) -> bool {
        let v = valid_look(look);
        if v.is_null() || stringify(&v) == stringify(&valid_look(&self.look)) {
            return false;
        }
        self.look = v;
        self.look_dirty = true;
        self.flush_look(now);
        true
    }

    pub(super) fn flush_look(&mut self, now: f64) {
        if !self.look_dirty {
            return;
        }
        let mut socks = Vec::new();
        if let (Status::Open, Some(ws)) = (self.status, self.ws) {
            if !self.welcomed.contains(&ws) {
                return;
            }
            if self.ok("look") {
                socks.push(ws);
            }
        }
        for h in self.halo.values() {
            if let (super::HaloStatus::Open, Some(ws)) = (h.status, h.ws) {
                if !self.welcomed.contains(&ws) {
                    return;
                }
                if h.oks.get("look").copied().unwrap_or(false) {
                    socks.push(ws);
                }
            }
        }
        if socks.is_empty() {
            self.look_dirty = false;
            return;
        }
        let g = token_gate(self.lk_bucket, now, L::LOOK_HZ_MAX, 1.0);
        if !g.pass {
            return;
        }
        self.lk_bucket = Some(g.bucket);
        self.look_dirty = false;
        let s = stringify(&json!({"t": "look", "look": self.look}));
        for ws in socks {
            self.raw_send(ws, s.clone(), now);
            self.stats.sent += 1;
        }
    }

    // ── the features' sends ──────────────────────────────────────

    /// `sendWorld(data, {final})`: the room's memory out - the host's alone, never past the room's frame cap.
    pub fn send_world(&mut self, data: &Value, fin: bool, now: f64) -> bool {
        if !data.is_object() {
            return false;
        }
        let room = self.room.clone().unwrap_or_default();
        if !self.is_host()
            || !rooms::is_world_room(&room)
            || self.ws.is_none()
            || self.status != Status::Open
        {
            return false;
        }
        let s = if fin {
            stringify(&json!({"t": "world", "data": data, "final": true}))
        } else {
            stringify(&json!({"t": "world", "data": data}))
        };
        let max = if room.starts_with("interior:") {
            L::WORLD_FRAME_MAX_INTERIOR
        } else {
            L::WORLD_FRAME_MAX
        };
        let Some(ws) = self.ws.filter(|w| self.welcomed.contains(w)) else {
            return false;
        };
        if dfo_wire::relay::js_len(&s) > max as usize {
            return false;
        }
        self.raw_send(ws, s, now);
        self.stats.sent += 1;
        true
    }

    /// `sendHoldem(word)`, `sendIliac(word)`, `sendGambit(word)`: a word to the room's card table, to a relay that
    /// deals that game, on the table's gate (each game its own bucket).
    pub fn send_table(&mut self, game: &str, word: &Value, now: f64) -> bool {
        let w = match game {
            "holdem" => tables::valid_holdem_in(word),
            "iliac" => tables::valid_iliac_in(word),
            "gambit" => tables::valid_gambit_in(word),
            _ => return false,
        };
        let Value::Object(w) = w else {
            return false;
        };
        if !self.ok(game) {
            return false;
        }
        let bucket = self.buckets.get(game).copied();
        let g = token_gate(
            bucket,
            now,
            L::HOLDEM_HZ_MAX as f64,
            L::HOLDEM_HZ_MAX as f64,
        );
        if !g.pass {
            return false;
        }
        let mut f = Map::new();
        f.insert("t".into(), json!(game));
        f.extend(w);
        if !self.send(&Value::Object(f), now) {
            return false;
        }
        self.buckets.insert(game.to_string(), g.bucket);
        true
    }

    /// The `frozen` frame: the hub's word that a staff hand froze me. Rides the lease.
    pub(super) fn frozen_in(&mut self, m: &Value, room: &str, now: f64) {
        let until = m.get("until");
        if !is_safe_integer(until) || number(until) < 0.0 || !self.law_in(room, now) {
            return;
        }
        if rooms::is_social_room(room) {
            self.staff_ok = true;
            self.lease_soon(now);
        }
        self.events.push(Event::Law {
            kind: "frozen".into(),
            value: json!({"until": until}),
        });
    }

    /// The `lease` frame: my hub's lease, for the game to hand on (`sendLease`).
    pub(super) fn lease_in(&mut self, m: &Value, room: &str, now: f64) {
        let Some(l) = m
            .get("l")
            .and_then(Value::as_str)
            .filter(|l| !l.is_empty() && dfo_wire::relay::js_len(l) <= L::LEASE_WIRE_MAX as usize)
        else {
            return;
        };
        if !rooms::is_social_room(room) || !self.law_in(room, now) {
            return;
        }
        self.events.push(Event::Lease(l.to_string()));
    }
}
