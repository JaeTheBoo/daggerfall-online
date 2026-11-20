//! The halo (the neighbouring cells held beside my own), a node's cover, and the rehello's socket swap
//! (online.js `setHalo`, `_openHalo`, `coversCell`, `rehello`, `_promote`).

use super::{Effect, RelaySession, SockId, Status, BACKOFF_MAX_MS, BACKOFF_MIN_MS};
use crate::js::{self, int32, number, stringify};
use crate::rooms;
use crate::smooth::{in_range, HaloPosed};
use dfo_wire::relay::limits as L;
use indexmap::IndexMap;
use serde_json::{json, Value};

/// `HALO_WAIT_MS`: the longest a cell crossing waits for its halo's socket to open.
pub const HALO_WAIT_MS: f64 = 8000.0;
/// `REHELLO_GAP_MS`: the least time between two rounds of rehellos.
pub const REHELLO_GAP_MS: f64 = 3000.0;
/// `CELL_LEVEL_MAX`: the coarsest node a socket may cover.
pub const CELL_LEVEL_MAX: i64 = 4;

/// The flags a socket's welcome says for that socket alone, which go with it when a crossing swaps a halo in.
pub const SOCKET_FLAGS: [&str; 21] = [
    "raid",
    "rite",
    "serpent",
    "sd",
    "eg",
    "ww5",
    "foeInventory",
    "star",
    "sev",
    "raidWorld",
    "seaPvp",
    "dragon",
    "dragonBody",
    "wild",
    "wildStreets",
    "wildCollect",
    "boss",
    "look",
    "ow",
    "owGrave",
    "owWorld",
];

/// A halo socket's state, as the JS spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaloStatus {
    /// Opening, or minting its token.
    Connecting,
    /// Hello said.
    Open,
    /// Dropped, waiting for its retry.
    Closed,
    /// Refused for good.
    Terminal,
}

impl HaloStatus {
    /// The JS word.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connecting => "connecting",
            Self::Open => "open",
            Self::Closed => "closed",
            Self::Terminal => "terminal",
        }
    }
}

/// One halo room's socket (`_halo`'s entry).
#[derive(Debug, Clone, PartialEq)]
pub struct Halo {
    /// Its socket, while it has one.
    pub ws: Option<SockId>,
    /// Its state.
    pub status: HaloStatus,
    /// When it is opened again.
    pub retry_at: Option<f64>,
    /// The backoff its next retry spreads over.
    pub backoff: f64,
    /// When it was opened (or stepped down from my cell).
    pub since: f64,
    /// When an open halo dropped, for the page's wave.
    pub drop_at: Option<f64>,
    /// Its retry waits on a token.
    pub token_retry: bool,
    /// The layer its welcome said.
    pub ly: i64,
    /// The node its socket covers (the welcome's `cells`).
    pub cover: Option<String>,
    /// Its game server pass, for the crossing that makes it mine.
    pub gs_pass: Option<(String, String)>,
    /// What its welcome said this socket's relay knows ([`SOCKET_FLAGS`]).
    pub oks: IndexMap<&'static str, bool>,
}

impl Halo {
    fn new(ws: Option<SockId>, status: HaloStatus, backoff: f64, since: f64) -> Self {
        Self {
            ws,
            status,
            retry_at: None,
            backoff,
            since,
            drop_at: None,
            token_retry: false,
            ly: 0,
            cover: None,
            gs_pass: None,
            oks: IndexMap::new(),
        }
    }
}

/// A rehello's replacement socket (`_swap`'s entry).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swap {
    /// The new socket.
    pub ws: SockId,
    /// The socket it replaces.
    pub old: SockId,
    /// When it was opened.
    pub since: f64,
}

// ── cellTree.js ────────────────────────────────────────────────────

fn cell_of_room(key: &str) -> Option<(i64, i64)> {
    if !rooms::is_cell_room(key) {
        return None;
    }
    let (x, y) = key.get(6..)?.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn coarse(key: &str) -> Option<(i64, i64, i64)> {
    let rest = key.strip_prefix("cell:")?;
    let (l, xy) = rest.split_once(':')?;
    let (x, y) = xy.split_once(',')?;
    let digits = |s: &str| {
        let d = s.strip_prefix('-').unwrap_or(s);
        (1..=3).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit())
    };
    if l.len() != 1 || !(b'1'..=b'4').contains(&l.as_bytes()[0]) || !digits(x) || !digits(y) {
        return None;
    }
    Some((l.parse().ok()?, x.parse().ok()?, y.parse().ok()?))
}

/// `isCoarseNode`: a `cell:L:x,y` node above a single cell.
pub fn is_coarse_node(key: &str) -> bool {
    coarse(key).is_some()
}

fn node_key(level: i64, nx: i64, ny: i64) -> String {
    if level == 0 {
        format!("world:{nx},{ny}")
    } else {
        format!("cell:{level}:{nx},{ny}")
    }
}

fn parse_node(key: &str) -> Option<(i64, i64, i64)> {
    cell_of_room(key)
        .map(|(x, y)| (0, x, y))
        .or_else(|| coarse(key))
}

/// `coversCell(cover, key)`: is `key` the cover itself, or a cell its node holds?
pub fn covers_cell(cover: &str, key: &str) -> bool {
    if key == cover {
        return true;
    }
    let (Some((l, _, _)), Some((cx, cy))) = (coarse(cover), cell_of_room(key)) else {
        return false;
    };
    let size = 1i64 << l;
    node_key(l, cx.div_euclid(size), cy.div_euclid(size)) == cover
}

/// `nodeOfCells(cells)`: the node a welcome's `[x0, y0, x1, y1]` names, or None.
pub fn node_of_cells(cells: Option<&Value>) -> Option<String> {
    let a = cells?.as_array()?;
    if a.len() != 4 || !a.iter().all(|v| js::is_integer(Some(v))) {
        return None;
    }
    let n: Vec<f64> = a.iter().map(|v| number(Some(v))).collect();
    let size = n[2] - n[0];
    let level = size.log2();
    if n[3] - n[1] != size
        || level.fract() != 0.0
        || !level.is_finite()
        || !(0.0..=CELL_LEVEL_MAX as f64).contains(&level)
        || n[0] % size != 0.0
        || n[1] % size != 0.0
    {
        return None;
    }
    let key = node_key(level as i64, (n[0] / size) as i64, (n[1] / size) as i64);
    parse_node(&key).map(|_| key)
}

/// `encodeURIComponent`.
pub fn encode_uri_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// `inRoom(key)` over the session's parts, for a caller holding a peer mutably.
pub(super) fn in_room_parts(
    key: &str,
    me: &Option<String>,
    ws: Option<SockId>,
    status: Status,
    halo: &IndexMap<String, Halo>,
    cover: &Option<String>,
) -> bool {
    let mine = Some(key) == me.as_deref()
        || (ws.is_some() && cover.as_deref().is_some_and(|c| covers_cell(c, key)));
    !key.is_empty()
        && ((Some(key) == me.as_deref() && ws.is_some())
            || halo.get(key).is_some_and(|h| h.status == HaloStatus::Open)
            || (status == Status::Open && mine))
}

impl RelaySession {
    /// `setHalo(rooms)`: the neighbouring cells to hold besides my own. A room wanted and not held is opened; a room
    /// held and not wanted is left.
    pub fn set_halo(&mut self, want: &[String], now: f64) {
        let mine_cell = self.room.as_deref().is_some_and(rooms::is_cell_room) && !self.terminal;
        let mut keep: Vec<String> = Vec::new();
        if mine_cell {
            for r in want {
                let covered = self
                    .halo
                    .iter()
                    .any(|(k, h)| k != r && h.cover.as_deref().is_some_and(|c| covers_cell(c, r)));
                if rooms::is_cell_room(r) && !self.mine(r) && !covered && !keep.contains(r) {
                    keep.push(r.clone());
                }
            }
        }
        for room in self.halo.keys().cloned().collect::<Vec<_>>() {
            if keep.contains(&room) {
                continue;
            }
            if let Some(h) = self.halo.shift_remove(&room) {
                self.close_sock(h.ws, "leaving");
            }
            self.forget_room(&room);
        }
        for room in keep {
            if !self.halo.contains_key(&room) {
                self.open_halo(&room, BACKOFF_MIN_MS, now);
            }
        }
    }

    pub(super) fn close_sock(&mut self, ws: Option<SockId>, reason: &str) {
        if let Some(sock) = ws {
            self.effects.push(Effect::Close {
                sock,
                code: 1000,
                reason: reason.into(),
            });
        }
    }

    /// `_endHalo()`: every halo ended.
    pub(super) fn end_halo(&mut self) {
        for (room, h) in std::mem::take(&mut self.halo) {
            self.close_sock(h.ws, "leaving");
            self.forget_room(&room);
        }
    }

    /// `haloRooms()`: the halo rooms held now.
    pub fn halo_rooms(&self) -> Vec<String> {
        self.halo.keys().cloned().collect()
    }

    /// One halo room's socket, if held.
    pub fn halo(&self, room: &str) -> Option<&Halo> {
        self.halo.get(room)
    }

    /// `_haloWait(room)`: a crossing into `room` waits while its halo's socket is still opening (HALO_WAIT_MS at most).
    pub(super) fn halo_wait(&self, room: &str, now: f64) -> bool {
        self.halo.get(room).is_some_and(|h| {
            h.ws.is_some()
                && h.status == HaloStatus::Connecting
                && self.ws.is_some()
                && self.status == Status::Open
                && rooms::is_cell_room(room)
                && self.room.as_deref().is_some_and(rooms::is_cell_room)
                && now - h.since < HALO_WAIT_MS
        })
    }

    /// `inRoom(key)`: do I hold a socket in this room - my own cell, a halo's, or a cell my socket covers?
    pub fn in_room(&self, key: &str) -> bool {
        in_room_parts(
            key,
            &self.room,
            self.ws,
            self.status,
            &self.halo,
            &self.cover,
        )
    }

    /// `crossesNow(key)`: may a crossing into `key` be joined with no hold?
    pub fn crosses_now(&self, key: &str, now: f64) -> bool {
        self.in_room(key) || self.halo_wait(key, now)
    }

    /// `coverOf(room)`: what the socket of my room `room` covers - its node, or the room itself.
    pub fn cover_of(&self, room: &str) -> String {
        let c = if Some(room) == self.room.as_deref() {
            self.cover.clone()
        } else {
            self.halo.get(room).and_then(|h| h.cover.clone())
        };
        c.unwrap_or_else(|| room.to_string())
    }

    /// The node my own socket covers (the welcome's `cells`), if coarser than my cell.
    pub fn cover(&self) -> Option<&str> {
        self.cover.as_deref()
    }

    /// `_mine(cell)`: my room, or a cell my socket's node holds.
    pub(super) fn mine(&self, cell: &str) -> bool {
        Some(cell) == self.room.as_deref()
            || (self.ws.is_some() && self.cover.as_deref().is_some_and(|c| covers_cell(c, cell)))
    }

    /// `_haloFor(cell)`: the halo whose socket stands for `cell`.
    pub fn halo_for(&self, cell: &str) -> Option<&Halo> {
        self.halo.get(cell).or_else(|| {
            self.halo
                .values()
                .find(|h| h.cover.as_deref().is_some_and(|c| covers_cell(c, cell)))
        })
    }

    pub(super) fn new_sock(&mut self, room: &str, url: String) -> SockId {
        let sock = self.next_sock;
        self.next_sock += 1;
        self.made_room.insert(sock, room.to_string());
        self.effects.push(Effect::Open { sock, url });
        sock
    }

    /// `_openHalo(room, backoff)`.
    pub(super) fn open_halo(&mut self, room: &str, backoff: f64, now: f64) {
        let Some(url) = self.url.clone() else {
            return;
        };
        let of = match &self.room {
            Some(me) if rooms::is_cell_room(me) => {
                let mut l = vec![me.clone()];
                l.extend(self.halo.keys().filter(|k| *k != room).cloned());
                l.truncate(L::HALO_OF_MAX as usize);
                format!(
                    "?{}={}",
                    L::HALO_OF_PARAM,
                    encode_uri_component(&l.join(";"))
                )
            }
            _ => String::new(),
        };
        let sock = self.new_sock(room, format!("{url}/room/{room}{of}"));
        self.halo.insert(
            room.to_string(),
            Halo::new(Some(sock), HaloStatus::Connecting, backoff, now),
        );
    }

    /// A halo's socket closed (the halo arm of `onclose`).
    pub(super) fn halo_closed(
        &mut self,
        sock: SockId,
        room: &str,
        code: i64,
        reason: &str,
        now: f64,
    ) {
        self.forget_room(room);
        if self.closed_by_us {
            self.halo.shift_remove(room);
            return;
        }
        let no_token = code == L::CLOSE_POLICY
            && super::token_retryable(self.tokenless.get(&sock).map(String::as_str));
        if code == L::CLOSE_POLICY && reason == "banned" {
            self.halo.shift_remove(room);
            self.bar(now);
            return;
        }
        let repartition = BACKOFF_MIN_MS
            + if code == L::CLOSE_REPARTITION {
                self.rand() * super::REPARTITION_SPAN_MS
            } else {
                0.0
            };
        let Some(h) = self.halo.get_mut(room) else {
            return;
        };
        if code == L::CLOSE_SAME_ROOM || code == L::CLOSE_REPARTITION {
            h.ws = None;
            h.status = HaloStatus::Closed;
            h.drop_at = None;
            h.retry_at = Some(if code == L::CLOSE_SAME_ROOM {
                now + HALO_WAIT_MS
            } else {
                now + repartition
            });
            return;
        }
        self.token_unread(sock, room, code, reason);
        let Some(h) = self.halo.get_mut(room) else {
            return;
        };
        if code == L::CLOSE_REPLACED || (code == L::CLOSE_POLICY && !no_token) {
            h.ws = None;
            h.status = HaloStatus::Terminal;
            h.retry_at = None;
            return;
        }
        let was_open = h.status == HaloStatus::Open;
        h.ws = None;
        h.status = HaloStatus::Closed;
        let drop_at = if was_open && code != L::CLOSE_BUSY && !no_token {
            let wave = self.wave.clone();
            let mut w = wave.lock().unwrap_or_else(|e| e.into_inner());
            Some(w.dropped(now, &mut *self.rand))
        } else {
            None
        };
        let r = self.rand();
        let Some(h) = self.halo.get_mut(room) else {
            return;
        };
        h.drop_at = drop_at;
        if code == L::CLOSE_BUSY || no_token {
            h.backoff = h.backoff.max(BACKOFF_MAX_MS / 2.0);
        }
        h.retry_at =
            Some(now + BACKOFF_MIN_MS + r * BACKOFF_MIN_MS.max(h.backoff - BACKOFF_MIN_MS));
        h.backoff = BACKOFF_MAX_MS.min(h.backoff * 2.0);
        let at = h.retry_at;
        if no_token {
            let at = self.after_mint_hold(at, now);
            if let Some(h) = self.halo.get_mut(room) {
                h.retry_at = at;
            }
        }
        if let Some(h) = self.halo.get_mut(room) {
            h.token_retry = no_token;
        }
    }

    /// `tick`'s halo arm: each halo's retry, and a socket that never opened given up past BACKOFF_MAX_MS.
    pub(super) fn tick_halo_retries(&mut self, now: f64) {
        for room in self.halo.keys().cloned().collect::<Vec<_>>() {
            let Some(h) = self.halo.get(&room).cloned() else {
                continue;
            };
            let mut retry_at = h.retry_at;
            if h.token_retry
                && h.ws.is_none()
                && retry_at.is_some_and(|r| now < r)
                && self.minter.as_mut().is_some_and(|m| m.holds(&room))
            {
                retry_at = Some(now);
                if let Some(e) = self.halo.get_mut(&room) {
                    e.retry_at = retry_at;
                }
            }
            if h.ws.is_none()
                && retry_at.is_some_and(|r| now >= r)
                && !self.closed_by_us
                && !self.terminal
            {
                let hold = h.drop_at.and_then(|d| {
                    self.wave
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .hold_until(Some(d), now)
                });
                if let Some(e) = self.halo.get_mut(&room) {
                    e.drop_at = None;
                }
                if let Some(at) = hold {
                    if let Some(e) = self.halo.get_mut(&room) {
                        e.retry_at = Some(at);
                    }
                    continue;
                }
                self.halo.shift_remove(&room);
                self.stats.reconnects += 1;
                self.open_halo(&room, h.backoff, now);
                continue;
            }
            if h.ws.is_some()
                && h.status == HaloStatus::Connecting
                && now - h.since > BACKOFF_MAX_MS
            {
                let r = self.rand();
                if let Some(e) = self.halo.get_mut(&room) {
                    e.ws = None;
                    e.status = HaloStatus::Closed;
                    e.retry_at = Some(
                        now + BACKOFF_MIN_MS + r * BACKOFF_MIN_MS.max(e.backoff - BACKOFF_MIN_MS),
                    );
                    e.backoff = BACKOFF_MAX_MS.min(e.backoff * 2.0);
                }
                self.close_sock(h.ws, "timeout");
            }
        }
    }

    /// `tick`'s halo pings: each open halo on its own clock, or when its line is deaf.
    pub(super) fn tick_halo_pings(&mut self, now: f64) {
        let ping = L::PING_MS as f64;
        let open: Vec<(SockId, f64)> = self
            .halo
            .values()
            .filter(|h| h.status == HaloStatus::Open)
            .filter_map(|h| h.ws.map(|w| (w, h.since)))
            .collect();
        for (ws, since) in open {
            let pinged = self
                .halo_pinged
                .get(&ws)
                .copied()
                .unwrap_or(f64::NEG_INFINITY)
                .max(self.last_ping_at);
            let heard = self.ear.get(&ws).map_or(f64::NEG_INFINITY, |e| e.heard);
            let deaf = now - heard >= ping && now - pinged >= ping;
            let posed = self.halo_posed.get(&ws).map_or(f64::NEG_INFINITY, |p| p.at);
            if !deaf && now - posed.max(pinged).max(since) < ping {
                continue;
            }
            self.asked_on(ws, now);
            self.raw_send(ws, "{\"t\":\"ping\"}".into(), now);
            self.halo_pinged.insert(ws, now);
        }
    }

    /// `_haloAlone(room, pose)`: does this halo room report a player in range whom my own cell does not?
    pub(super) fn halo_alone(&self, room: &str, pose: &Value) -> bool {
        let Some(there) = self.rooms.get(room).filter(|s| !s.is_empty()) else {
            return false;
        };
        let mine = self.room.as_ref().and_then(|r| self.rooms.get(r));
        there.iter().any(|id| {
            if mine.is_some_and(|m| m.contains(id)) {
                return false;
            }
            self.peers.get(id).is_some_and(|p| {
                let at = if p.play.shown.is_null() {
                    &p.pose
                } else {
                    &p.play.shown
                };
                !at.is_null() && in_range(room, Some(pose), Some(at))
            })
        })
    }

    /// Does the last pose halo socket `ws` heard stand where `pose` does (the JS's `===` on `x` and `z`)?
    pub(super) fn halo_stands(&self, ws: SockId, pose: &Value) -> bool {
        match (self.halo_posed.get(&ws), self.halo_posed_xz.get(&ws)) {
            (Some(last), Some((x, z))) => super::stands_at(x.as_ref(), z.as_ref(), last.mv, pose),
            _ => false,
        }
    }

    pub(super) fn halo_posed_now(&mut self, ws: SockId, out: &Value, now: f64) {
        self.halo_posed_xz
            .insert(ws, (out.get("x").cloned(), out.get("z").cloned()));
        self.halo_posed.insert(
            ws,
            HaloPosed {
                x: number(out.get("x")),
                z: number(out.get("z")),
                mv: int32(out.get("mv")),
                at: now,
            },
        );
    }

    /// `_haloCurrent(ws)`: a word for a referee down a halo brings that halo my latest pose first.
    pub fn halo_current(&mut self, ws: SockId, now: f64) {
        let Some(pose) = self.pose.clone() else {
            return;
        };
        if Some(ws) == self.ws || !self.welcomed.contains(&ws) {
            return;
        }
        if self.halo_stands(ws, &pose) {
            return;
        }
        let mut out = pose;
        if let Value::Object(m) = &mut out {
            m.insert("ts".into(), js::num(self.stamp_ts(now)));
        }
        self.raw_send(ws, stringify(&json!({"t": "pose", "p": out})), now);
        self.stats.sent += 1;
        self.halo_posed_now(ws, &out, now);
    }

    /// `_renameRoom(from, to)`: a crossing my socket covers files the room's records under the new name.
    pub(super) fn rename_room(&mut self, from: &str, to: &str) {
        if from == to {
            return;
        }
        if let Some(v) = self.rooms.remove(from) {
            self.rooms.insert(to.to_string(), v);
        }
        if let Some(v) = self.in_chat.remove(from) {
            self.in_chat.insert(to.to_string(), v);
        }
        if let Some(v) = self.in_law.remove(from) {
            self.in_law.insert(to.to_string(), v);
        }
        self.rename_heard(from, to);
        for p in self.peers.values_mut() {
            if p.play.src.as_deref() == Some(from) {
                p.play.src = Some(to.to_string());
            }
        }
        if self.layer_room.as_deref() == Some(from) {
            self.layer_room = Some(to.to_string());
        }
    }

    /// `join`'s crossing into a cell my socket's node covers: the same socket, renamed. Whether it crossed.
    pub(super) fn cross_covered(&mut self, room: &str, pose: &Option<Value>) -> bool {
        let here = self.room.clone().unwrap_or_default();
        let covered = self.ws.is_some()
            && self.status == Status::Open
            && rooms::is_cell_room(room)
            && rooms::is_cell_room(&here)
            && self.cover.as_deref().is_some_and(|c| covers_cell(c, room));
        if !covered {
            return false;
        }
        if let Some(stale) = self.halo.shift_remove(room) {
            self.close_sock(stale.ws, "leaving");
            self.forget_room(room);
        }
        self.rename_room(&here, room);
        self.room = Some(room.to_string());
        if pose.is_some() {
            self.pose = pose.clone();
        }
        true
    }

    /// `join`'s crossing into a cell held as an open halo: its socket PROMOTED, my cell's stepped down to a halo.
    pub(super) fn cross_promoted(&mut self, room: &str, pose: &Option<Value>, now: f64) -> bool {
        let here = self.room.clone().unwrap_or_default();
        let ok = self
            .halo
            .get(room)
            .is_some_and(|h| h.ws.is_some() && h.status == HaloStatus::Open)
            && self.ws.is_some()
            && rooms::is_cell_room(room)
            && rooms::is_cell_room(&here);
        if !ok {
            return false;
        }
        let Some(h) = self.halo.shift_remove(room) else {
            return false;
        };
        let mut old = Halo::new(
            self.ws,
            if self.status == Status::Open {
                HaloStatus::Open
            } else {
                HaloStatus::Connecting
            },
            BACKOFF_MIN_MS,
            now,
        );
        for k in SOCKET_FLAGS {
            old.oks.insert(k, self.ok(k));
            self.oks.insert(k, h.oks.get(k).copied().unwrap_or(false));
        }
        // the streets' word is not kept by the cell stepped down (the JS leaves it off the demoted entry)
        old.oks.shift_remove("wildStreets");
        old.gs_pass = self.gs_pass.take();
        old.ly = self.layer;
        old.cover = self.cover.take();
        self.halo.insert(here, old);
        self.layer = h.ly;
        self.layer_room = Some(room.to_string());
        self.ws = h.ws;
        self.status = match h.status {
            HaloStatus::Open => Status::Open,
            HaloStatus::Connecting => Status::Connecting,
            HaloStatus::Closed => Status::Closed,
            HaloStatus::Terminal => Status::Error,
        };
        self.error = None;
        self.retry_at = h.retry_at;
        self.backoff = h.backoff;
        self.drop_at = h.drop_at;
        self.token_retry = h.token_retry;
        self.gs_pass = h.gs_pass;
        self.cover = h.cover;
        if self.wild_zone == 1 {
            let (old_ws, old_open, old_wild) = self
                .halo
                .last()
                .map(|(_, o)| {
                    (
                        o.ws,
                        o.status == HaloStatus::Open,
                        o.oks.get("wild").copied().unwrap_or(false),
                    )
                })
                .unwrap_or((None, false, false));
            if let (Some(w), true, true) = (old_ws, old_open, old_wild) {
                self.say_zone(w, 0, false, false, now);
            }
            if let Some(w) = self.ws.filter(|w| {
                self.ok("wild") && self.status == Status::Open && self.welcomed.contains(w)
            }) {
                self.say_zone(w, 1, false, false, now);
                self.wild_zone_at = now;
            }
        }
        self.room = Some(room.to_string());
        if pose.is_some() {
            self.pose = pose.clone();
        }
        self.last_sent = None;
        self.last_sent_at = f64::NEG_INFINITY;
        self.set_host(None, now);
        true
    }

    // ── the rehello ───────────────────────────────────────────────

    /// `rehello()`: my badge changed - each open socket says hello again through a new socket. Whether one is owed.
    pub fn rehello(&mut self, now: f64) -> bool {
        if self.terminal || self.closed_by_us || self.url.is_none() {
            return false;
        }
        self.rehello_want = true;
        self.flush_rehello(now);
        true
    }

    pub(super) fn flush_rehello(&mut self, now: f64) {
        for (room, s) in self.swap.clone() {
            if now - s.since > BACKOFF_MAX_MS {
                self.swap.shift_remove(&room);
                self.rehello_want = true;
                self.close_sock(Some(s.ws), "leaving");
            }
        }
        if !self.rehello_want || self.terminal || self.closed_by_us {
            return;
        }
        if now - self.rehello_at < REHELLO_GAP_MS || !self.swap.is_empty() {
            return;
        }
        let mut open: Vec<(String, SockId)> = Vec::new();
        if let (Some(ws), Some(room)) = (self.ws, &self.room) {
            // `this.room` must be truthy: a room named "" is none
            if self.status == Status::Open && !room.is_empty() {
                open.push((room.clone(), ws));
            }
        }
        for (room, h) in &self.halo {
            if let (Some(ws), HaloStatus::Open) = (h.ws, h.status) {
                open.push((room.clone(), ws));
            }
        }
        self.rehello_want = false;
        if open.is_empty() {
            return;
        }
        self.rehello_at = now;
        let Some(url) = self.url.clone() else {
            return;
        };
        for (room, old) in open {
            let ly = if Some(&room) == self.room.as_ref() {
                if self.room == self.layer_room && self.layer > 0 {
                    self.layer
                } else {
                    self.layer_hint
                }
            } else {
                self.halo.get(&room).map_or(0, |h| h.ly)
            };
            let q = if rooms::is_layered(&room) && ly > 0 {
                format!("?ly={ly}")
            } else {
                String::new()
            };
            let ws = self.new_sock(&room, format!("{url}/room/{room}{q}"));
            self.swap.insert(
                room,
                Swap {
                    ws,
                    old,
                    since: now,
                },
            );
        }
    }

    /// The rehello's replacements still opening, by room.
    pub fn swaps(&self) -> impl Iterator<Item = (&str, &Swap)> {
        self.swap.iter().map(|(r, s)| (r.as_str(), s))
    }

    /// `_swapRoom(ws)`: the room a replacing socket opens for.
    pub(super) fn swap_room(&self, ws: SockId) -> Option<String> {
        self.swap
            .iter()
            .find(|(_, s)| s.ws == ws)
            .map(|(r, _)| r.clone())
    }

    /// `_promote(ws, room)`: the replacement takes the old socket's place, its hello ready. Whether it did.
    pub(super) fn promote(&mut self, ws: SockId, room: &str) -> bool {
        let Some(s) = self.swap.get(room).copied().filter(|s| s.ws == ws) else {
            return false;
        };
        self.swap.shift_remove(room);
        let primary = Some(room) == self.room.as_deref();
        let (cur, open) = if primary {
            (self.ws, self.status == Status::Open)
        } else {
            self.halo
                .get(room)
                .map_or((None, false), |h| (h.ws, h.status == HaloStatus::Open))
        };
        if self.terminal || self.closed_by_us || cur.is_none() || cur != Some(s.old) || !open {
            self.close_sock(Some(ws), "leaving");
            return false;
        }
        if primary {
            self.ws = Some(ws);
            self.oks.insert("own", false);
        } else if let Some(h) = self.halo.get_mut(room) {
            h.ws = Some(ws);
        }
        self.retired.insert(ws, s.old);
        true
    }

    /// `_retire(ws)`: the socket a replacement took the place of, closed.
    pub(super) fn retire(&mut self, ws: Option<SockId>) {
        let Some(ws) = ws else {
            return;
        };
        if let Some(old) = self.retired.shift_remove(&ws) {
            self.close_sock(Some(old), "leaving");
        }
    }

    /// Every socket this session still answers for: the rest's records go (the JS keeps them in WeakMaps).
    pub(super) fn prune_socks(&mut self) {
        let mut live: Vec<SockId> = self.ws.into_iter().collect();
        live.extend(self.halo.values().filter_map(|h| h.ws));
        live.extend(self.swap.values().flat_map(|s| [s.ws, s.old]));
        live.extend(self.retired.iter().flat_map(|(a, b)| [*a, *b]));
        let keep = |s: &SockId| live.contains(s);
        self.welcomed.retain(keep);
        self.opened.retain(keep);
        self.status_at_error.retain(|s, _| keep(s));
        self.tokenless.retain(|s, _| keep(s));
        self.hello_tok.retain(|s, _| keep(s));
        self.ear.retain(|s, _| keep(s));
        self.rf_on.retain(|s, _| keep(s));
        self.made_room.retain(|s, _| keep(s));
        self.halo_posed.retain(|s, _| keep(s));
        self.halo_posed_xz.retain(|s, _| keep(s));
        self.halo_pinged.retain(|s, _| keep(s));
        self.lease_hand.retain(|s, _| keep(s));
        self.orders.rn_sock.retain(|s, _| keep(s));
        self.orders.gd_sock.retain(|s, _| keep(s));
    }

    /// The reason a refused hello's token goes back (`_tokenUnread`).
    pub(super) fn token_unread(&mut self, sock: SockId, room: &str, code: i64, reason: &str) {
        if code != L::CLOSE_BUSY || reason != L::BUSY_TOKEN_UNREAD {
            return;
        }
        if let Some(tok) = self.hello_tok.get(&sock).cloned() {
            if self.mints {
                self.effects.push(Effect::Unopened {
                    room: room.to_string(),
                    tok,
                });
            }
        }
    }

    pub(super) fn asked_on(&mut self, ws: SockId, now: f64) {
        let e = self.ear_of(ws);
        if e.asked.is_none() {
            e.asked = Some(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_node_and_its_cells() {
        assert!(covers_cell("cell:1:2,-2", "world:4,-3"));
        assert!(covers_cell("cell:1:2,-2", "world:5,-4"));
        assert!(!covers_cell("cell:1:2,-2", "world:6,-3"));
        assert!(covers_cell("world:4,-3", "world:4,-3"));
        assert!(!covers_cell("world:4,-3", "world:5,-3"));
        assert_eq!(
            node_of_cells(Some(&json!([4, -4, 6, -2]))),
            Some("cell:1:2,-2".into())
        );
        assert_eq!(node_of_cells(Some(&json!([4, -4, 7, -1]))), None);
        assert_eq!(node_of_cells(Some(&json!([5, -4, 7, -2]))), None);
        assert_eq!(
            node_of_cells(Some(&json!([4, 4, 5, 5]))),
            Some("world:4,4".into())
        );
        assert_eq!(encode_uri_component("world:1,-2;a"), "world%3A1%2C-2%3Ba");
    }
}
