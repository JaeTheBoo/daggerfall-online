//! The features' sends (online.js `sendFoes` ... `askGsPass`): each validated by its law, gated on its own bucket, and
//! sent down the socket its room says - my own, a halo's, or the one a peer is heard on.

use super::laws;
use super::{HaloStatus, RelaySession, SockId, Status};
use crate::gate::{token_gate, Bucket};
use crate::js::{self, number, stringify};
use crate::rooms;
use dfo_wire::relay::law::{directed, events, realms, tables};
use dfo_wire::relay::limits as L;
use serde_json::{json, Map, Value};

/// A gate's rate and burst (`foesGate` ... `bodyWordGate`), by its bucket's name.
fn rate(bucket: &str) -> (f64, f64) {
    let r = |hz: i64| (hz as f64, hz as f64);
    match bucket {
        "foes" => r(L::FOES_HZ_MAX),
        "hit" => r(L::HIT_HZ_MAX),
        "act" => r(L::ACT_HZ_MAX),
        "park" => r(L::PARK_HZ_MAX),
        "trade" => r(L::TRADE_HZ_MAX),
        "cast" => (L::CAST_HZ_MAX as f64, L::CAST_BURST_MAX as f64),
        "card" => r(L::CARD_HZ_MAX),
        "page" => r(L::PAGE_HZ_MAX),
        "duel" => r(L::DUEL_HZ_MAX),
        "wed" => r(L::WED_HZ_MAX),
        "vit" => r(L::VIT_HZ_MAX),
        "wild" => r(L::WILD_HZ_MAX),
        "arena" => r(L::ARENA_HZ_MAX),
        "gate" => r(L::GATE_HZ_MAX),
        "siege" => r(L::SIEGE_HZ_MAX),
        "raid" => r(L::RAID_HZ_MAX),
        "serpent" => r(L::SERPENT_HZ_MAX),
        "body" | "egBody" => r(L::BODY_WORD_HZ_MAX),
        "dragon" => r(L::DRAGON_HZ_MAX),
        "rite" => r(L::RITE_HZ_MAX),
        "star" => r(L::STAR_HZ_MAX),
        "delve" => r(L::DELVE_HZ_MAX),
        "sd" => r(L::SD_HZ_MAX),
        "sdPz" => r(3),
        "sdFight" => r(16),
        "kt" => r(16),
        "eg" => r(L::EG_HZ_MAX),
        "egHub" => (L::EG_HUB_HZ_MAX as f64, L::EG_HUB_BURST as f64),
        "grant" => (2.0, 8.0),
        "ow" => (L::OW_HZ_MAX as f64, L::OW_BURST_MAX as f64),
        "owGrave" => (L::OW_GRAVE_HZ_MAX as f64, L::OW_GRAVE_BURST_MAX as f64),
        _ => r(1),
    }
}

/// `{t, ...w}`: a word's fields after its type, in the law's order.
fn framed(t: &str, w: &Value) -> String {
    let mut f = Map::new();
    f.insert("t".into(), json!(t));
    if let Value::Object(m) = w {
        f.extend(m.clone());
    }
    stringify(&Value::Object(f))
}

fn law(v: Value) -> Option<Value> {
    (!v.is_null()).then_some(v)
}

fn obj(v: &Value) -> bool {
    v.is_object()
}

fn s_len(s: &str) -> usize {
    dfo_wire::relay::js_len(s)
}

impl RelaySession {
    /// A gate's verdict now: its new bucket when the frame may go.
    pub(super) fn gated(&self, bucket: &str, now: f64) -> Option<Bucket> {
        let (hz, cap) = rate(bucket);
        let g = token_gate(self.buckets.get(bucket).copied(), now, hz, cap);
        g.pass.then_some(g.bucket)
    }

    pub(super) fn spend(&mut self, bucket: &str, b: Bucket) {
        self.buckets.insert(bucket.to_string(), b);
    }

    /// One frame down `ws` (through its wrappers), counted.
    pub(super) fn put(&mut self, ws: SockId, text: String, now: f64) {
        self.raw_send(ws, text, now);
        self.stats.sent += 1;
    }

    /// Gated on `bucket`, then down `ws`: whether it went.
    fn put_gated(&mut self, bucket: &str, ws: SockId, text: String, now: f64) -> bool {
        let Some(b) = self.gated(bucket, now) else {
            return false;
        };
        self.put(ws, text, now);
        self.spend(bucket, b);
        true
    }

    /// My socket while my room is open.
    pub(super) fn open_ws(&self) -> Option<SockId> {
        self.ws.filter(|_| self.status == Status::Open)
    }

    /// `this.welcomed`.
    fn primary_welcomed(&self) -> Option<SockId> {
        self.open_ws().filter(|w| self.welcomed.contains(w))
    }

    /// The open socket of my room `r` - my own or a halo's.
    pub(super) fn room_sock(&self, r: &str) -> Option<SockId> {
        if Some(r) == self.room.as_deref() {
            self.open_ws()
        } else {
            self.halo
                .get(r)
                .filter(|h| h.status == HaloStatus::Open)
                .and_then(|h| h.ws)
        }
    }

    fn here(&self) -> String {
        self.room.clone().unwrap_or_default()
    }

    /// `_socketFor(id, said)`: the socket of the first room I hold that holds the peer.
    pub(super) fn socket_for(&self, id: &str, said: bool) -> Option<SockId> {
        let mut rs: Vec<String> = self.room.iter().cloned().collect();
        rs.extend(self.halo.keys().cloned());
        rs.iter()
            .filter(|r| self.rooms.get(*r).is_some_and(|s| s.contains(id)))
            .find_map(|r| {
                self.room_sock(r)
                    .filter(|w| said || self.welcomed.contains(w))
            })
    }

    /// `reachesPeer(id)`.
    pub fn reaches_peer(&self, id: &str) -> bool {
        self.socket_for(id, true).is_some()
    }

    /// The flag `k` of the socket that stands for `cell` - mine, or its halo's.
    fn cell_ok(&self, cell: &str, k: &str) -> bool {
        if self.mine(cell) {
            self.ok(k)
        } else {
            self.halo_for(cell)
                .is_some_and(|h| h.oks.get(k).copied().unwrap_or(false))
        }
    }

    /// The open socket that stands for `cell`.
    fn cell_ws(&self, cell: &str) -> Option<SockId> {
        if self.mine(cell) {
            self.open_ws()
        } else {
            self.halo_for(cell)
                .filter(|h| h.status == HaloStatus::Open)
                .and_then(|h| h.ws)
        }
    }

    fn cell_arg(cell: Option<&str>) -> Option<&str> {
        cell.filter(|c| rooms::is_cell_room(c))
    }

    /// The owner clock's stamp (`ownerTm`), set by the game.
    pub fn set_owner_tm(&mut self, f: super::OwnerTm) {
        self.owner_tm = Some(f);
    }

    /// ownerClock.js `stampedFrameText`: the frame with its owner's clock when that fits, else without.
    fn stamped(&mut self, t: &str, data: &Value, max: i64) -> Option<String> {
        if let Some(tm) = self.owner_tm.as_mut().and_then(|f| f()) {
            let mut d = data.as_object().cloned().unwrap_or_default();
            d.insert("tm".into(), js::num(tm));
            let s = stringify(&json!({"t": t, "data": d}));
            if s_len(&s) <= max as usize {
                return Some(s);
            }
        }
        let s = stringify(&json!({"t": t, "data": data}));
        (s_len(&s) <= max as usize).then_some(s)
    }

    /// `sendFoes(data)`: my live foes out - a cell's, or the host's in a world room.
    pub fn send_foes(&mut self, data: &Value, now: f64) -> bool {
        self.foes_out("foes", data, now)
    }

    /// `sendOwnFoes(data)`: my own foes on the own lane, in a world room.
    pub fn send_own_foes(&mut self, data: &Value, now: f64) -> bool {
        self.foes_out("own", data, now)
    }

    fn foes_out(&mut self, t: &str, data: &Value, now: f64) -> bool {
        if !obj(data) {
            return false;
        }
        let room = self.here();
        let ws = if t == "foes" {
            let f = data.get("f");
            if f.is_some_and(|f| !f.is_array()) {
                return false;
            }
            let it = f
                .and_then(Value::as_array)
                .is_some_and(|l| l.iter().any(|r| r.get("it").is_some()));
            if it && !self.ok("foeInventory") {
                return false;
            }
            let room_ok =
                rooms::is_cell_room(&room) || (self.is_host() && rooms::is_world_room(&room));
            match self.primary_welcomed() {
                Some(w) if room_ok => w,
                _ => return false,
            }
        } else {
            match self.open_ws() {
                Some(w) if self.ok("own") && rooms::is_world_room(&room) => w,
                _ => return false,
            }
        };
        if self.stalled(Some(ws), now) {
            return false;
        }
        let Some(b) = self.gated("foes", now) else {
            return false;
        };
        let Some(s) = self.stamped(t, data, L::FOES_FRAME_MAX) else {
            return false;
        };
        self.raw_send(ws, s, now);
        self.spend("foes", b);
        self.stats.sent += 1;
        true
    }

    /// `sendPark(data, cell)`: a parked team's word - to the cell that holds it when I hold one, else my room.
    /// Answers `"cell"`, `"room"` or None.
    pub fn send_park(
        &mut self,
        data: &Value,
        cell: Option<&str>,
        now: f64,
    ) -> Option<&'static str> {
        let c = data.get("c");
        let a = data.get("a");
        if !self.ok("park")
            || !obj(data)
            || !c.is_some_and(Value::is_string)
            || a.is_some_and(|a| !a.is_array())
        {
            return None;
        }
        let primary = self.primary_welcomed();
        let mine = cell.is_some_and(|c| self.mine(c));
        let halo = cell
            .filter(|_| !mine)
            .and_then(|c| self.halo_for(c))
            .filter(|h| h.status == HaloStatus::Open)
            .and_then(|h| h.ws)
            .filter(|w| self.welcomed.contains(w));
        let (ws, in_cell) = match (mine, primary, halo) {
            (true, Some(w), _) => (w, true),
            (_, _, Some(w)) => (w, true),
            (_, Some(w), _) => (w, false),
            _ => return None,
        };
        let b = self.gated("park", now)?;
        let out = if a.is_some() && !in_cell {
            json!({"c": c, "a": a})
        } else {
            data.clone()
        };
        self.raw_send(ws, stringify(&json!({"t": "park", "data": out})), now);
        self.spend("park", b);
        self.stats.sent += 1;
        Some(if in_cell { "cell" } else { "room" })
    }

    /// `sendCaravan(data)`: a word in a caravan's room.
    pub fn send_caravan(&mut self, data: &Value, now: f64) -> bool {
        let Some(d) = law(directed::valid_caravan_data(data)) else {
            return false;
        };
        if !self.ok("caravan") || !laws::is_caravan_room(&self.here()) {
            return false;
        }
        let Some(b) = self.gated_as("act", "cv", now) else {
            return false;
        };
        if !self.send(&json!({"t": "caravan", "data": d}), now) {
            return false;
        }
        self.spend("cv", b);
        true
    }

    /// A gate of one law's rate on another bucket's tokens (`actGate(this._cvBucket)`).
    fn gated_as(&self, gate: &str, bucket: &str, now: f64) -> Option<Bucket> {
        let (hz, cap) = rate(gate);
        let g = token_gate(self.buckets.get(bucket).copied(), now, hz, cap);
        g.pass.then_some(g.bucket)
    }

    /// `sendHit(data)`: a blow on a foe - to its owner's cell (my own or a halo's), or to the world room's host.
    pub fn send_hit(&mut self, data: &Value, now: f64) -> bool {
        if !obj(data) {
            return false;
        }
        let room = self.here();
        let cell = rooms::is_cell_room(&room);
        let owned = !cell && data.get("own").and_then(Value::as_f64) == Some(1.0);
        let owner = laws::hit_owner_of(data);
        let peer_ok = owner
            .as_ref()
            .is_some_and(|o| *o != self.id && self.peers.contains_key(o));
        let refused = if owned {
            !self.ok("own") || !rooms::is_world_room(&room) || !peer_ok
        } else if cell {
            !peer_ok
        } else {
            self.is_host() || self.host.is_none() || !rooms::is_world_room(&room)
        };
        if refused {
            return false;
        }
        let ws = if cell {
            let owner = owner.unwrap_or_default();
            let k = data
                .get("k")
                .and_then(Value::as_str)
                .map_or(room.clone(), str::to_string);
            let mut rs = vec![k, room.clone()];
            rs.extend(self.halo.keys().cloned());
            let via = rs.iter().find_map(|r| {
                let has = self.rooms.get(r).is_some_and(|s| s.contains(&owner));
                let w = self.room_sock(r).filter(|w| self.welcomed.contains(w));
                if has {
                    w
                } else {
                    None
                }
            });
            match via {
                Some(w) => w,
                None => return false,
            }
        } else {
            match self.primary_welcomed() {
                Some(w) => w,
                None => return false,
            }
        };
        if self.stalled(Some(ws), now) {
            return false;
        }
        let Some(b) = self.gated("hit", now) else {
            return false;
        };
        let s = stringify(&json!({"t": "hit", "data": data}));
        if s_len(&s) > L::MAX_FRAME_BYTES as usize {
            return false;
        }
        self.raw_send(ws, s, now);
        self.spend("hit", b);
        self.stats.sent += 1;
        true
    }

    /// `sendTrade`, `sendCast`, `sendCard`, `sendPage`, `sendWed`: a word to one peer, down the socket it is heard on.
    pub fn send_directed(&mut self, t: &str, data: &Value, now: f64) -> bool {
        let (d, flag, max) = match t {
            "trade" => (
                directed::valid_trade_data(data),
                "trade",
                L::TRADE_FRAME_MAX,
            ),
            "cast" => (directed::valid_cast_data(data), "cast", L::CAST_FRAME_MAX),
            "card" => (directed::valid_card_data(data), "card", L::CARD_FRAME_MAX),
            "page" => (directed::valid_page_data(data), "page", L::PAGE_FRAME_MAX),
            "wed" => (directed::valid_wed_data(data), "wed", L::WED_FRAME_MAX),
            _ => return false,
        };
        let Some(d) = law(d) else {
            return false;
        };
        let to = d
            .get("to")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if to == self.id || !self.ok(flag) {
            return false;
        }
        let Some(ws) = self.socket_for(&to, false) else {
            return false;
        };
        let Some(b) = self.gated(t, now) else {
            return false;
        };
        let s = stringify(&json!({"t": t, "data": d}));
        if s_len(&s) > max as usize {
            return false;
        }
        self.raw_send(ws, s, now);
        self.spend(t, b);
        self.stats.sent += 1;
        true
    }

    /// `sendDuel(data, {room})`: a duel's word - down the room named (a referee's), or to the peer.
    pub fn send_duel(&mut self, data: &Value, room: Option<&str>, now: f64) -> bool {
        let Some(d) = law(directed::valid_duel_data(data)) else {
            return false;
        };
        let to = d
            .get("to")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if to == self.id || !self.ok("duel") {
            return false;
        }
        let ws = match room {
            Some(r) => self.room_sock(r),
            None => self.socket_for(&to, false),
        };
        let Some(ws) = ws.filter(|w| self.welcomed.contains(w)) else {
            return false;
        };
        let Some(b) = self.gated("duel", now) else {
            return false;
        };
        let s = stringify(&json!({"t": "duel", "data": d}));
        if s_len(&s) > L::DUEL_FRAME_MAX as usize {
            return false;
        }
        self.halo_current(ws, now);
        self.raw_send(ws, s, now);
        self.spend("duel", b);
        self.stats.sent += 1;
        true
    }

    /// `_wildSocketFor(id)`: the peer's socket, or the room it fell in a while after.
    fn wild_socket_for(&self, id: &str, now: f64) -> Option<SockId> {
        if let Some(w) = self.socket_for(id, false) {
            return Some(w);
        }
        let (room, at) = self.fallen_in.get(id)?;
        if now - at > super::WILD_GHOST_MS {
            return None;
        }
        self.room_sock(room)
    }

    /// `wildCollectAt(room)`.
    pub fn wild_collect_at(&self, room: &str) -> bool {
        if Some(room) == self.room.as_deref() {
            self.ok("wildCollect")
        } else {
            self.halo
                .get(room)
                .is_some_and(|h| h.oks.get("wildCollect").copied().unwrap_or(false))
        }
    }

    /// `heldRooms()`.
    pub fn held_rooms(&self) -> Vec<String> {
        let mut l: Vec<String> = self.room.iter().cloned().collect();
        if !l.is_empty() {
            l.extend(self.halo.keys().cloned());
        }
        l
    }

    fn sea_pvp_on(&self, ws: SockId) -> bool {
        if Some(ws) == self.ws {
            return self.ok("seaPvp");
        }
        self.halo
            .values()
            .find(|h| h.ws == Some(ws))
            .is_some_and(|h| h.oks.get("seaPvp").copied().unwrap_or(false))
    }

    /// `sendVit(report)`: my health and stamina for my room's shared bars.
    pub fn send_vit(&mut self, report: &Value, now: f64) -> bool {
        if directed::valid_vit_in(report).is_null() || !self.ok("vit") {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        let mut f = Map::new();
        f.insert("t".into(), json!("vit"));
        for k in ["n", "s", "seen"] {
            f.insert(k.into(), report.get(k).cloned().unwrap_or(Value::Null));
        }
        for k in ["x", "r", "g", "w", "sh"] {
            if let Some(v) = report.get(k) {
                f.insert(k.into(), v.clone());
            }
        }
        self.put_gated("vit", ws, stringify(&Value::Object(f)), now)
    }

    /// `sendWild(data, {room})`: the open zone's word - to its peer, or to my cell (or a halo named).
    pub fn send_wild(&mut self, data: &Value, room: Option<&str>, now: f64) -> bool {
        let Some(d) = law(directed::valid_wild_data(data)) else {
            return false;
        };
        let k = d
            .get("k")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if !self.ok("wild") || k == "zone" {
            return false;
        }
        let aimed = crate::smooth::truthy(Some(&directed::wild_directed(&d)));
        let to = d
            .get("to")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if aimed && to == self.id {
            return false;
        }
        let other = room.filter(|r| Some(*r) != self.room.as_deref());
        if !aimed && other.is_some_and(|r| !self.halo.contains_key(r)) {
            return false;
        }
        let ws = if aimed {
            self.wild_socket_for(&to, now)
        } else if let Some(r) = other {
            self.halo
                .get(r)
                .filter(|h| {
                    h.status == HaloStatus::Open && h.oks.get("wild").copied().unwrap_or(false)
                })
                .and_then(|h| h.ws)
        } else {
            self.open_ws()
        };
        let Some(ws) = ws.filter(|w| self.welcomed.contains(w)) else {
            return false;
        };
        if ["helm", "shot", "board"].contains(&k.as_str()) && !self.sea_pvp_on(ws) {
            return false;
        }
        let Some(b) = self.gated("wild", now) else {
            return false;
        };
        let s = stringify(&json!({"t": "wild", "data": d}));
        if s_len(&s) > L::WILD_FRAME_MAX as usize {
            return false;
        }
        self.raw_send(ws, s, now);
        self.spend("wild", b);
        self.stats.sent += 1;
        true
    }

    /// `setWildZone(z, dead, edge)`: whether I stand in the open zone (2: its streets), said on my own cell's socket.
    pub fn set_wild_zone(&mut self, z: i64, dead: bool, edge: bool, now: f64) {
        let v = i64::from(z != 0);
        let streets = z == 2;
        if v == self.wild_zone
            && streets == self.wild_streets
            && !(v == 1 && now - self.wild_zone_at >= super::WILD_ZONE_KEEP_MS)
        {
            return;
        }
        self.wild_streets = streets;
        let entry = v == 1 && self.wild_zone != 1;
        self.wild_zone = v;
        if let Some(ws) = self.primary_welcomed().filter(|_| self.ok("wild")) {
            self.say_zone(ws, v, v == 0 && dead, entry && edge, now);
            self.wild_zone_at = now;
        }
    }

    pub(super) fn say_zone(&mut self, ws: SockId, zone: i64, dead: bool, edge: bool, now: f64) {
        let sf = zone == 1 && self.wild_streets;
        let z = if sf && !self.ok("wildStreets") {
            0
        } else {
            zone
        };
        let mut d = Map::new();
        d.insert("k".into(), json!("zone"));
        d.insert("z".into(), json!(z));
        if z == 1 && sf {
            d.insert("sf".into(), json!(1));
        }
        if dead {
            d.insert("dd".into(), json!(1));
        }
        if z == 1 {
            d.insert("fl".into(), json!(if self.wild_flag { 1 } else { 0 }));
        }
        if z == 1 && edge {
            d.insert("ed".into(), json!(1));
        }
        self.put(ws, stringify(&json!({"t": "wild", "data": d})), now);
    }

    /// `setWildFlag(on)`: my flag in the zone, said at once when I stand in it.
    pub fn set_wild_flag(&mut self, on: bool, now: f64) {
        self.wild_flag = on;
        if self.wild_zone == 1 {
            if let Some(ws) = self.primary_welcomed().filter(|_| self.ok("wild")) {
                self.say_zone(ws, 1, false, false, now);
                self.wild_zone_at = now;
            }
        }
    }

    /// `sendWdun(word)`: a world dungeon's word to the hub.
    pub fn send_wdun(&mut self, word: &Value, now: f64) -> bool {
        let Some(w) = law(directed::valid_wdun_in(word)) else {
            return false;
        };
        if !self.ok("wdun") || !rooms::is_social_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        let h = w.get("h");
        let sea = laws::sea_vault_cell(h);
        if crate::smooth::truthy(h) && !sea && !self.ok("wdunWorld") {
            return false;
        }
        if (sea || w.get("k").and_then(Value::as_str) == Some("fk")) && !self.ok("wdunSea") {
            return false;
        }
        self.put(ws, framed("wdun", &w), now);
        true
    }

    /// `sendArena(word)`: an arena's word, in an arena room.
    pub fn send_arena(&mut self, word: &Value, now: f64) -> bool {
        let Some(w) = law(tables::valid_arena_in(word)) else {
            return false;
        };
        if !self.ok("arena") || !laws::is_arena_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        self.put_gated("arena", ws, framed("arena", &w), now)
    }

    /// `_bodySend(t, w, ws, ok)`: a body's word on its own gate.
    fn body_send(&mut self, t: &str, w: &Value, ws: Option<SockId>, ok: bool, now: f64) -> bool {
        let Some(ws) = ws.filter(|_| ok) else {
            return false;
        };
        self.put_gated("body", ws, framed(t, w), now)
    }

    /// `sendGate(frame)`: a gate's word, in a gate room.
    pub fn send_gate(&mut self, frame: &Value, now: f64) -> bool {
        let Some(g) = law(events::valid_gate_in(frame)) else {
            return false;
        };
        if !self.ok("gate") || !rooms::is_gate_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        let k = g.get("k").and_then(Value::as_str);
        if k == Some("heal") && !self.ok("gateHeal") {
            return false;
        }
        if k == Some("vt") {
            let ok = self.ok("boss");
            return self.body_send("gate", &g, Some(ws), ok, now);
        }
        self.put_gated("gate", ws, framed("gate", &g), now)
    }

    /// `sendSiege(frame)`: a battle's word, in a battle room (a royal one's to a relay that runs it).
    pub fn send_siege(&mut self, frame: &Value, now: f64) -> bool {
        let Some(g) = law(events::valid_siege_in(frame)) else {
            return false;
        };
        let room = self.here();
        let ok = if laws::is_royal_room(&room) {
            self.ok("royal")
        } else {
            self.ok("siege")
        };
        if !rooms::is_battle_room(&room) || !ok {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        self.put_gated("siege", ws, framed("siege", &g), now)
    }

    /// `sendRaid(word, cell)`: a raid's word to the cell it stands in (or a staff event's).
    pub fn send_raid(&mut self, word: &Value, cell: Option<&str>, now: f64) -> bool {
        let sw = dfo_wire::relay::law::hub::valid_staff_event_in(word);
        if !sw.is_null() {
            return self.send_staff_event(&sw, cell, now);
        }
        let Some(w) = law(events::valid_raid_in(word)) else {
            return false;
        };
        let Some(cell) = Self::cell_arg(cell) else {
            return false;
        };
        if !self.cell_ok(cell, "raid") {
            return false;
        }
        if laws::raid_lane_of_key(w.get("key")) != 0 && !self.cell_ok(cell, "raidWorld") {
            return false;
        }
        let Some(ws) = self.cell_ws(cell) else {
            return false;
        };
        self.put_gated("raid", ws, framed("raid", &w), now)
    }

    /// `_sendStaffEvent(w, cell)`: a staff event's word, on the raid's gate.
    fn send_staff_event(&mut self, w: &Value, cell: Option<&str>, now: f64) -> bool {
        let Some(cell) = Self::cell_arg(cell) else {
            return false;
        };
        if !self.cell_ok(cell, "sev") {
            return false;
        }
        let Some(ws) = self.cell_ws(cell) else {
            return false;
        };
        self.put_gated("raid", ws, framed("sev", w), now)
    }

    /// `sendSerpent(word, cell)`: a serpent fight's word to its cell.
    pub fn send_serpent(&mut self, word: &Value, cell: Option<&str>, now: f64) -> bool {
        let Some(w) = law(events::valid_serpent_in(word)) else {
            return false;
        };
        let Some(cell) = Self::cell_arg(cell) else {
            return false;
        };
        if !self.cell_ok(cell, "serpent") {
            return false;
        }
        let Some(ws) = self.cell_ws(cell) else {
            return false;
        };
        if w.get("k").and_then(Value::as_str) == Some("vt") {
            let ok = self.cell_ok(cell, "boss");
            return self.body_send("serpent", &w, Some(ws), ok, now);
        }
        self.put_gated("serpent", ws, framed("serpent", &w), now)
    }

    /// `sendSerpentSite(day, sx, sz, place)`: where the day's serpent rises, to the hub once a socket and day.
    pub fn send_serpent_site(
        &mut self,
        day: &Value,
        sx: f64,
        sz: f64,
        place: &Value,
        now: f64,
    ) -> bool {
        if self.serpent_site_said.as_ref() == Some(&(self.ws, day.clone())) {
            return true;
        }
        let round = |v: f64| json!(crate::backoff::js_round(v));
        let w = events::valid_serpent_in(&json!({
            "k": "site", "d": day, "sx": round(sx), "sz": round(sz),
            "pl": laws::gate_place_wire(Some(place)), "sl": 2
        }));
        if w.is_null() {
            self.serpent_site_said = Some((self.ws, day.clone()));
            return false;
        }
        if self.acct.is_none() || !self.ok("serpentSite") || !rooms::is_social_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        if !self.put_gated("serpent", ws, framed("serpent", &w), now) {
            return false;
        }
        self.serpent_site_said = Some((self.ws, day.clone()));
        true
    }

    fn ready(&self, cell: Option<&str>, k: &str) -> bool {
        let Some(cell) = Self::cell_arg(cell) else {
            return false;
        };
        if self.mine(cell) {
            return self.ok(k) && self.open_ws().is_some();
        }
        self.halo_for(cell).is_some_and(|h| {
            h.oks.get(k).copied().unwrap_or(false) && h.status == HaloStatus::Open && h.ws.is_some()
        })
    }

    /// `serpentReady(cell)`.
    pub fn serpent_ready(&self, cell: Option<&str>) -> bool {
        self.ready(cell, "serpent")
    }
    /// `dragonReady(cell)`.
    pub fn dragon_ready(&self, cell: Option<&str>) -> bool {
        self.ready(cell, "dragon")
    }
    /// `starReady(cell)`.
    pub fn star_ready(&self, cell: Option<&str>) -> bool {
        self.ready(cell, "star")
    }

    /// `sendDragon(word, cell)`: a dragon fight's word (an ask goes down my own socket).
    pub fn send_dragon(&mut self, word: &Value, cell: Option<&str>, now: f64) -> bool {
        let Some(w) = law(events::valid_dragon_in(word)) else {
            return false;
        };
        let ask = w.get("k").and_then(Value::as_str) == Some("ask");
        let ok = if ask {
            self.ok("dragon") && self.open_ws().is_some()
        } else {
            self.dragon_ready(cell)
        };
        if !ok {
            return false;
        }
        let mine = cell.is_some_and(|c| self.mine(c));
        let ws = if ask || mine {
            self.ws
        } else {
            cell.and_then(|c| self.halo_for(c)).and_then(|h| h.ws)
        };
        if w.get("k").and_then(Value::as_str) == Some("vt") {
            let ok = if mine {
                self.ok("dragonBody")
            } else {
                cell.is_some_and(|c| self.cell_ok(c, "dragonBody"))
            };
            return self.body_send("dragon", &w, ws, ok, now);
        }
        let Some(ws) = ws else {
            return false;
        };
        self.put_gated("dragon", ws, framed("dragon", &w), now)
    }

    /// `sendRite(word, cell)`: a rite's word to its cell, my latest pose ahead of it.
    pub fn send_rite(&mut self, word: &Value, cell: Option<&str>, now: f64) -> bool {
        let Some(w) = law(events::valid_rite_in(word)) else {
            return false;
        };
        let Some(cell) = Self::cell_arg(cell) else {
            return false;
        };
        if !self.cell_ok(cell, "rite") {
            return false;
        }
        let Some(ws) = self.cell_ws(cell) else {
            return false;
        };
        let Some(b) = self.gated("rite", now) else {
            return false;
        };
        self.halo_current(ws, now);
        self.put(ws, framed("rite", &w), now);
        self.spend("rite", b);
        true
    }

    /// `sendStar(word, cell)`: a fallen star's word to its cell.
    pub fn send_star(&mut self, word: &Value, cell: Option<&str>, now: f64) -> bool {
        let Some(w) = law(events::valid_star_in(word)) else {
            return false;
        };
        if !self.star_ready(cell) {
            return false;
        }
        let cell = cell.unwrap_or_default();
        if number(w.get("k")) >= L::STAR_STARS_MAX as f64 && !self.cell_ok(cell, "ww5") {
            return false;
        }
        let ws = if self.mine(cell) {
            self.ws
        } else {
            self.halo_for(cell).and_then(|h| h.ws)
        };
        let Some(ws) = ws else {
            return false;
        };
        let Some(b) = self.gated("star", now) else {
            return false;
        };
        self.halo_current(ws, now);
        self.put(ws, framed("star", &w), now);
        self.spend("star", b);
        true
    }

    /// `delveReady()`.
    pub fn delve_ready(&self) -> bool {
        self.ok("delve") && self.welcomed() && rooms::is_world_room(&self.here())
    }

    /// `sendDelve(word)`: a delve's word, my pose current ahead of it.
    pub fn send_delve(&mut self, word: &Value, now: f64) -> bool {
        let Some(w) = law(realms::valid_delve_in(word)) else {
            return false;
        };
        if !self.delve_ready() {
            return false;
        }
        let Some(b) = self.gated("delve", now) else {
            return false;
        };
        self.pose_current(now);
        let Some(ws) = self.ws else {
            return false;
        };
        self.put(ws, framed("dv", &w), now);
        self.spend("delve", b);
        true
    }

    fn pose_out_now(&mut self, now: f64) -> Option<Value> {
        let mut out = self.pose.clone()?;
        if let Value::Object(m) = &mut out {
            m.insert("ts".into(), js::num(self.stamp_ts(now)));
        }
        Some(out)
    }

    /// `_poseCurrent()`: my pose down my socket when it moved since the last.
    fn pose_current(&mut self, now: f64) {
        let Some(pose) = self.pose.clone() else {
            return;
        };
        if !self.presence || !self.welcomed() {
            return;
        }
        if self.last_sent.is_some() && !super::pose_changed(self.last_sent.as_ref(), Some(&pose)) {
            return;
        }
        self.say_pose(pose, now);
    }

    fn say_pose(&mut self, pose: Value, now: f64) -> bool {
        let Some(out) = self.pose_out_now(now) else {
            return false;
        };
        if !self.send(&json!({"t": "pose", "p": out}), now) {
            return false;
        }
        if let Some(ws) = self.ws {
            self.ear_of(ws).posed = now;
        }
        self.last_sent = Some(pose);
        self.last_sent_at = now;
        self.stats.poses += 1;
        true
    }

    /// `sayWhere()`: my pose at once, in a cell.
    pub fn say_where(&mut self, now: f64) -> bool {
        let Some(pose) = self.pose.clone() else {
            return false;
        };
        if !self.presence || !self.welcomed() || !rooms::is_cell_room(&self.here()) {
            return false;
        }
        self.say_pose(pose, now)
    }

    /// `sendSdFound(word, cell)`: a Hollow found, to the cell it stands in.
    pub fn send_sd_found(&mut self, word: &Value, cell: Option<&str>, now: f64) -> bool {
        let mut o = word.as_object().cloned().unwrap_or_default();
        o.insert("k".into(), json!("found"));
        let Some(w) = law(realms::valid_sd_in(&Value::Object(o))) else {
            return false;
        };
        let Some(cell) = Self::cell_arg(cell) else {
            return false;
        };
        if laws::sd_lane_wire(number(w.get("s"))) > 0.0 && !self.cell_ok(cell, "ww5") {
            return false;
        }
        if !self.cell_ok(cell, "sd") {
            return false;
        }
        let Some(ws) = self.cell_ws(cell) else {
            return false;
        };
        self.put_gated("sd", ws, framed("sd", &w), now)
    }

    fn sd_room_ws(&self) -> Option<SockId> {
        (self.ok("sd") && laws::is_sd_room(&self.here()))
            .then(|| self.primary_welcomed())
            .flatten()
    }

    /// `sendSdTurn(i, a)`: my turn at a Hollow's puzzle, numbered.
    pub fn send_sd_turn(&mut self, i: &Value, a: &Value, now: f64) -> bool {
        let Some(w) = law(realms::valid_sd_in(
            &json!({"k": "pz", "i": i, "a": a, "q": self.sd_turn_q + 1.0}),
        )) else {
            return false;
        };
        let Some(ws) = self.sd_room_ws() else {
            return false;
        };
        if !self.put_gated("sdPz", ws, framed("sd", &w), now) {
            return false;
        }
        self.sd_turn_q = number(w.get("q"));
        true
    }

    /// `sendSdRaise(to)`.
    pub fn send_sd_raise(&mut self, to: &Value, now: f64) -> bool {
        let Some(w) = law(realms::valid_sd_in(&json!({"k": "rz", "to": to}))) else {
            return false;
        };
        let Some(ws) = self.sd_room_ws() else {
            return false;
        };
        self.put_gated("sd", ws, framed("sd", &w), now)
    }

    /// `sendSdSpent(s)`: a Hollow's receipt spent, to the hub.
    pub fn send_sd_spent(&mut self, s: &Value, now: f64) -> bool {
        let Some(w) = law(realms::valid_sd_in(&json!({"k": "spent", "s": s}))) else {
            return false;
        };
        if self.acct.is_none() || !self.ok("sd") || !rooms::is_social_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        self.put_gated("sd", ws, framed("sd", &w), now)
    }

    fn sd_fight_send(&mut self, w: Value, now: f64) -> bool {
        let Some(w) = law(w) else {
            return false;
        };
        let Some(ws) = self.sd_room_ws() else {
            return false;
        };
        if w.get("k").and_then(Value::as_str) == Some("vt") {
            let ok = self.ok("boss");
            return self.body_send("sd", &w, Some(ws), ok, now);
        }
        self.put_gated("sdFight", ws, framed("sd", &w), now)
    }

    /// `sendSdIn(lv)`.
    pub fn send_sd_in(&mut self, lv: &Value, now: f64) -> bool {
        let w = realms::valid_sd_in(&json!({"k": "in", "lv": lv, "bv": L::SD_BRAIN_V}));
        self.sd_fight_send(w, now)
    }

    /// `sendSdBlow(k, fields)`.
    pub fn send_sd_blow(&mut self, k: &str, fields: &Value, now: f64) -> bool {
        let mut o = fields.as_object().cloned().unwrap_or_default();
        o.insert("k".into(), json!(k));
        let w = realms::valid_sd_in(&Value::Object(o));
        self.sd_fight_send(w, now)
    }

    /// `sendKetchSpent(n)`.
    pub fn send_ketch_spent(&mut self, n: &Value, now: f64) -> bool {
        let Some(w) = law(realms::valid_ketch_in(&json!({"k": "spent", "n": n}))) else {
            return false;
        };
        if self.acct.is_none() || !self.ok("kt") || !rooms::is_social_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        self.put_gated("kt", ws, framed("kt", &w), now)
    }

    /// `sendKetch(k, fields)`: a ship's word, in its room.
    pub fn send_ketch(&mut self, k: &str, fields: &Value, now: f64) -> bool {
        let mut o = fields.as_object().cloned().unwrap_or_default();
        o.insert("k".into(), json!(k));
        if k == "in" {
            o.insert("bv".into(), json!(L::KT_BRAIN_V));
        }
        let Some(w) = law(realms::valid_ketch_in(&Value::Object(o))) else {
            return false;
        };
        if !self.ok("kt") || !laws::is_ketch_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.primary_welcomed() else {
            return false;
        };
        if k == "vt" {
            let ok = self.ok("boss");
            return self.body_send("kt", &w, Some(ws), ok, now);
        }
        self.put_gated("kt", ws, framed("kt", &w), now)
    }

    /// `egSiteOk(site)`.
    pub fn eg_site_ok(&self, site: Option<&Value>) -> bool {
        site.is_some_and(|s| {
            crate::smooth::truthy(Some(s))
                && (self.ok("worldPixels") || laws::bay_map_pixel(s.get("px"), s.get("py")))
        })
    }

    /// `sendEg(k, fields)`: an Elite Breach's word - its open, void and claim to the hub, the rest in its room.
    pub fn send_eg(&mut self, k: &str, fields: &Value, now: f64) -> bool {
        let mut o = fields.as_object().cloned().unwrap_or_default();
        o.insert("k".into(), json!(k));
        if k == "in" {
            o.insert("bv".into(), json!(L::EG_BRAIN_V));
        }
        let Some(w) = law(realms::valid_eg_in(&Value::Object(o))) else {
            return false;
        };
        if !self.ok("eg") {
            return false;
        }
        let Some(ws) = self.primary_welcomed() else {
            return false;
        };
        if w.get("k").and_then(Value::as_str) == Some("open") && !self.eg_site_ok(w.get("site")) {
            return false;
        }
        let hub = ["open", "void", "claimed"].contains(&k);
        let room = self.here();
        if if hub {
            !rooms::is_social_room(&room)
        } else {
            !laws::is_eg_room(&room)
        } {
            return false;
        }
        let bucket = if k == "vt" {
            "egBody"
        } else if hub {
            "egHub"
        } else {
            "eg"
        };
        self.put_gated(bucket, ws, framed("eg", &w), now)
    }

    /// `sendRaidTowns(h, text)`: the raided towns' list to the hub, in RAID_TOWNS_CHUNK pieces.
    pub fn send_raid_towns(&mut self, h: &Value, text: &str, now: f64) -> bool {
        if !rooms::is_social_room(&self.here()) || text.is_empty() {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        let units: Vec<u16> = text.encode_utf16().collect();
        let chunk = 12 * 1024;
        let cuts = utf16_cuts(&units, chunk);
        let n = cuts.len() - 1;
        let mut pieces = Vec::new();
        for i in 0..n {
            let c = String::from_utf16_lossy(&units[cuts[i]..cuts[i + 1]]);
            let d = events::valid_raid_towns_in(&json!({"h": h, "n": n, "i": i, "c": c}));
            if d.is_null() {
                return false;
            }
            pieces.push(stringify(&json!({"t": "raidtowns", "data": d})));
        }
        for p in pieces {
            self.raw_send(ws, p, now);
        }
        self.stats.sent += n as u64;
        true
    }

    /// `sendGrant(ask)`: an ask of my cell's grant authority, while its law is on.
    pub fn send_grant(&mut self, ask: &Value, now: f64) -> bool {
        if self.grant_mode.as_deref().is_none_or(|m| m == "off")
            || !rooms::streams_foes(&self.here())
        {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        let Some(a) = laws::valid_grant_ask(ask) else {
            return false;
        };
        self.put_gated("grant", ws, framed("grant", &a), now)
    }

    /// `sendOverworld(k, payload)`: the overworld's ledger words in my cell - answers what went.
    pub fn send_overworld(&mut self, k: &str, payload: &Value, now: f64) -> Vec<Value> {
        let room = self.cover.clone().unwrap_or_else(|| self.here());
        let Some(list) = payload.as_array() else {
            return Vec::new();
        };
        if !self.ok("ow") || !rooms::is_cell_room(&self.here()) || self.open_ws().is_none() {
            return Vec::new();
        }
        let ids = L::OW_WORD_IDS_MAX as usize;
        let rows = L::OW_WORD_ROWS_MAX as usize;
        let pick = |f: &dyn Fn(&Value) -> bool, max: usize| -> Vec<Value> {
            list.iter().filter(|v| f(v)).take(max).cloned().collect()
        };
        let bay = |r: &Value| laws::bay_map_pixel(r.get(0), r.get(1));
        let w = match k {
            "sp" => events::valid_ow_in(
                &json!({"k": k, "ids": pick(&|id| laws::ow_id_in_cell(id, &room), ids)}),
            ),
            "dg" => {
                let world = self.ok("owWorld");
                events::valid_ow_in(
                    &json!({"k": k, "rows": pick(&|r| laws::ow_row_sane(r) && laws::ow_row_in_cell(r, &room) && (world || bay(r)), rows)}),
                )
            }
            "gr" if self.ok("owGrave") => {
                let world = self.ok("worldPixels");
                events::valid_ow_in(
                    &json!({"k": k, "rows": pick(&|r| laws::ow_row_in_cell(r, &room) && (world || bay(r)), rows)}),
                )
            }
            _ => Value::Null,
        };
        let Some(w) = law(w) else {
            return Vec::new();
        };
        let grave = w.get("k").and_then(Value::as_str) == Some("gr");
        let Some(b) = self.gated("ow", now) else {
            return Vec::new();
        };
        let gb = if grave {
            self.gated("owGrave", now)
        } else {
            None
        };
        if grave && gb.is_none() {
            return Vec::new();
        }
        let Some(ws) = self.ws else {
            return Vec::new();
        };
        self.put(ws, framed("ow", &w), now);
        self.spend("ow", b);
        if let Some(gb) = gb {
            self.spend("owGrave", gb);
        }
        let key = if w.get("k").and_then(Value::as_str) == Some("sp") {
            "ids"
        } else {
            "rows"
        };
        w.get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    }

    /// `sendGateSpent(day)`: a gate's receipt spent, to the hub.
    pub fn send_gate_spent(&mut self, day: &Value, now: f64) -> bool {
        let Some(g) = law(events::valid_gate_in(&json!({"k": "spent", "d": day}))) else {
            return false;
        };
        if self.acct.is_none() || !self.ok("gateSpent") || !rooms::is_social_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        self.put_gated("gate", ws, framed("gate", &g), now)
    }

    /// `sendGateSite(day, px, py, place)`: where a day's gate stands, to the hub once a socket and day.
    pub fn send_gate_site(
        &mut self,
        day: &Value,
        px: &Value,
        py: &Value,
        place: &Value,
        now: f64,
    ) -> bool {
        if self.gate_site_said.0 != self.ws {
            self.gate_site_said = (self.ws, Vec::new());
        }
        if self.gate_site_said.1.contains(day) {
            return true;
        }
        let g = events::valid_gate_in(
            &json!({"k": "site", "d": day, "px": px, "py": py, "pl": laws::gate_place_wire(Some(place))}),
        );
        if g.is_null() {
            self.gate_site_said.1.push(day.clone());
            return false;
        }
        if laws::gate_lane_wire(number(Some(day))) != 0.0 && !self.ok("gateLanes") {
            return false;
        }
        if self.acct.is_none() || !self.ok("gateSite") || !rooms::is_social_room(&self.here()) {
            return false;
        }
        let Some(ws) = self.open_ws() else {
            return false;
        };
        if !self.put_gated("gate", ws, framed("gate", &g), now) {
            return false;
        }
        if self.gate_site_said.1.len() >= 64 {
            self.gate_site_said.1.clear();
        }
        self.gate_site_said.1.push(day.clone());
        true
    }

    /// `sendAct(data)`: an act in a world room (a door, a lever).
    pub fn send_act(&mut self, data: &Value, now: f64) -> bool {
        if !obj(data) || !rooms::is_world_room(&self.here()) || !self.welcomed() {
            return false;
        }
        let Some(b) = self.gated("act", now) else {
            return false;
        };
        let s = stringify(&json!({"t": "act", "data": data}));
        if s_len(&s) > L::MAX_FRAME_BYTES as usize {
            return false;
        }
        let Some(ws) = self.ws else {
            return false;
        };
        self.raw_send(ws, s, now);
        self.spend("act", b);
        self.stats.sent += 1;
        true
    }

    /// `askGsPass()`: my room's pass for the game server, asked again.
    pub fn ask_gs_pass(&mut self, now: f64) -> bool {
        let room = self.here();
        self.ok("gp")
            && (rooms::is_world_room(&room) || rooms::is_cell_room(&room))
            && self.send(&json!({"t": "gp"}), now)
    }
}

/// Where `units` is cut into pieces of at most `chunk`: never between a surrogate pair, which would turn into two
/// replacement marks once each piece is a string of its own.
fn utf16_cuts(units: &[u16], chunk: usize) -> Vec<usize> {
    let mut cuts = vec![0usize];
    while let Some(&at) = cuts.last().filter(|&&at| at < units.len()) {
        let mut end = (at + chunk.max(2)).min(units.len());
        if end < units.len() && (0xD800..0xDC00).contains(&units[end - 1]) {
            end -= 1;
        }
        cuts.push(end);
    }
    cuts
}

#[cfg(test)]
mod cut_tests {
    use super::utf16_cuts;

    #[test]
    fn a_pair_is_never_cut() {
        let u: Vec<u16> = "ab\u{1F600}cd".encode_utf16().collect();
        assert_eq!(utf16_cuts(&u, 3), vec![0, 2, 5, 6]);
        assert_eq!(utf16_cuts(&u, 2), vec![0, 2, 4, 6]);
        assert_eq!(utf16_cuts(&[], 4), vec![0]);
    }
}
