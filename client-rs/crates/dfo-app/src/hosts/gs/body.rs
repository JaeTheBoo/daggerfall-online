//! The bodies of foes the game server holds (src/scenes/gsBodyHost.js `createGsBodies`): a held foe that fell here
//! takes the server's list, shut until both the room's word of it (`enc:N`) and its list (the loot lane's base) are
//! here at one generation. A record that says the foe stands, past BODY_LIVES_AFTER_MS, lets the body go; a body set
//! aside in the cell behind is `away`.
//!
//! The list shown is the room's places not gone at their counts left, then this player's bonus, each less this
//! player's claims in flight (`composeRoomView`). A piece taken off it is claimed of the server through dfo-loot's
//! claimer's ledger and is out of the hands until the verdict; the takes are read by identity against what the list
//! held (dfo-scenerules `room_settle_moves`, `listMovesSince`).

use std::collections::{HashMap, VecDeque};

use dfo_items::inventory::is_gold_pieces;
use dfo_items::Item;
use dfo_loot::claims::{ClaimHands, ClaimLedger, ClaimRef};
use dfo_net::gs_hosts::loot::{LootBase, LootLane};
use dfo_scenerules::scenes::top::room_loot_host::{room_lapsed_text, room_settle_moves, Settle};
use serde_json::{json, Map, Value};

use super::GsOut;

/// How long after a foe fell here a record that says it stands is believed, ms.
pub const BODY_LIVES_AFTER_MS: f64 = 750.0;
/// The most words of bodies not laid out yet that are kept; the oldest goes first.
pub const BODY_WORDS_KEPT: usize = 64;

/// `isBodyKey`: a container's name is a held foe's body, `enc:` and its number.
pub fn is_body_key(k: &str) -> bool {
    k.strip_prefix("enc:").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// src/systems/roomLoot.js `pieceCount`: a piece's stack, or one.
fn piece_count(it: &Value) -> f64 {
    match it.get("stackCount").and_then(Value::as_f64) {
        Some(n) if n > 0.0 && n.fract() == 0.0 => n,
        _ => 1.0,
    }
}

/// src/systems/loot/serverBodies.js `isQuestPiece`: what a body's quest put on it, no part of the server's list.
fn is_quest_piece(it: &Value) -> bool {
    it.get("questItem") == Some(&json!(true))
        || it.get("questClone") == Some(&json!(true))
        || it.get("questKey").is_some_and(Value::is_string)
}

/// Where a shown piece stands in the server's list: a base place, a stored piece's id, or a place of the bonus.
#[derive(Clone, Debug, PartialEq)]
enum At {
    P(usize),
    Sp(String),
    Bp(usize),
}

/// This player's own bonus for the body: its signature, its pieces, and the count left of each place.
#[derive(Clone, Debug, PartialEq)]
struct Bonus {
    h: Option<String>,
    pieces: Vec<Value>,
    left: HashMap<usize, f64>,
}

/// One body as the page shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// Its container's name, `enc:N`.
    pub canon: String,
    at: f64,
    /// The server's list is on it (its pieces as the lane's base rolled them).
    pub filled: bool,
    /// No one may search it yet.
    pub shut: bool,
    /// It lies in the cell behind (`_gsAway`).
    pub away: bool,
    /// The room's word on it.
    pub word: Option<Value>,
    base: Option<LootBase>,
    bonus: Option<Bonus>,
    /// The pieces shown, once filled.
    pub list: Vec<Value>,
    /// Each shown piece's place in `seen` (None: laid in since the compose).
    ids: Vec<Option<usize>>,
    /// The shared pieces the last compose showed: where each stands, its count then, and the piece.
    seen: Vec<(At, f64, Value)>,
    /// A window is open over it: nothing is composed under it.
    open: bool,
    dirty: bool,
}

/// What a claim carries for its verdict: the body's container and where in its list the take stood.
fn meta_of(at: &At, frame: Value) -> Map<String, Value> {
    let mut m = Map::new();
    match at {
        At::P(p) => m.insert("p".into(), json!(p)),
        At::Sp(s) => m.insert("sp".into(), json!(s)),
        At::Bp(b) => m.insert("bp".into(), json!(b)),
    };
    m.insert("frame".into(), frame);
    m
}

/// The player's hands as the ledger moves a piece through them. The piece a window took is in hand already (the
/// lift finds all of it); a grant's piece goes on `given` for the pack, with the server's id.
struct Hands<'a> {
    out: &'a mut GsOut,
    /// The id the next claim takes (minted before the take, so its frame can name it).
    id: Option<String>,
    uid: Option<String>,
}

impl ClaimHands for Hands<'_> {
    fn lift(&mut self, _item: &Item, n: f64) -> f64 {
        n
    }
    fn give(&mut self, item: &Item, n: f64, _from: Option<&str>) {
        let mut piece = Value::Object(item.0.clone());
        if let Some(uid) = self.uid.take().filter(|_| !is_gold_pieces(item)) {
            piece["uid"] = json!(uid);
        }
        self.out.given.push((piece, n));
    }
    fn say(&mut self, line: &str) {
        self.out.lines.push(line.to_owned());
    }
    fn new_id(&mut self) -> String {
        self.id.take().unwrap_or_default()
    }
}

/// The held foes' bodies, by the pool's key.
#[derive(Default)]
pub struct Bodies {
    /// The server's number of each held foe, from its hold word.
    numbers: HashMap<u64, u64>,
    bodies: HashMap<u64, Body>,
    words: VecDeque<(String, Value)>,
    ledger: ClaimLedger,
    /// This player's relay id, which names its claims.
    pub self_id: Option<String>,
    stamp: String,
    claim_n: u64,
}

fn generation(v: &Value) -> Option<f64> {
    v.get("g").and_then(Value::as_f64)
}

/// `composeRoomView` over the server's word, then this player's bonus, each less the claims in flight.
fn compose(body: &mut Body, ledger: &ClaimLedger, lane: Option<&LootLane>) {
    let (Some(w), Some(base)) = (body.word.as_ref(), body.base.as_ref()) else { return };
    if !body.filled || body.open {
        return;
    }
    let pending = ledger.pending(&body.canon);
    let pend_place = |i: usize| pending.places.iter().find(|(p, _)| *p == i as f64).map_or(0.0, |e| e.1);
    let pend_stored = |id: &str| pending.stored.iter().find(|(s, _)| s == id).map_or(0.0, |e| e.1);
    let nums = |k: &str| w.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let taken: Vec<f64> = nums("x").iter().filter_map(Value::as_f64).collect();
    let counts: Vec<(f64, f64)> =
        nums("c").iter().filter_map(|c| Some((c.get(0)?.as_f64()?, c.get(1)?.as_f64()?))).collect();
    let (mut list, mut seen) = (Vec::new(), Vec::new());
    for (i, it) in base.items.iter().enumerate() {
        if taken.contains(&(i as f64)) {
            continue;
        }
        let full = base.full.get(i).copied().flatten();
        let had = counts.iter().find(|(p, _)| *p == i as f64).map(|e| e.1).or(full).unwrap_or(1.0);
        let left = had - pend_place(i);
        if left <= 0.0 {
            continue;
        }
        let mut piece = it.clone();
        if let Some(full) = full {
            piece["stackCount"] = json!(left.min(full));
        }
        seen.push((At::P(i), piece_count(&piece), piece.clone()));
        list.push(piece);
    }
    let stored = nums("s");
    let ids = w.get("si").and_then(Value::as_array);
    for (i, it) in stored.iter().enumerate() {
        let id = ids.and_then(|s| s.get(i)).and_then(Value::as_str).map_or_else(|| format!("s:{i}"), str::to_owned);
        let left = piece_count(it) - pend_stored(&id);
        if left <= 0.0 || !it.is_object() {
            continue;
        }
        let mut piece = it.clone();
        piece["stackCount"] = json!(left);
        seen.push((At::Sp(id), left, piece.clone()));
        list.push(piece);
    }
    if body.bonus.is_none() {
        body.bonus =
            lane.and_then(|l| l.bonus.get(&body.canon)).filter(|r| Some(r.g) == generation(w)).map(|r| Bonus {
                h: r.h.clone(),
                pieces: r.pieces.clone(),
                left: r.pieces.iter().enumerate().map(|(bp, p)| (bp, piece_count(p))).collect(),
            });
    }
    for (bp, piece) in body.bonus.iter().flat_map(|b| b.pieces.iter().enumerate()) {
        let own = body.bonus.as_ref().expect("bonus");
        let left = own.left.get(&bp).copied().unwrap_or(0.0) - pend_stored(&format!("b{bp}"));
        if left <= 0.0 {
            continue;
        }
        let mut piece = piece.clone();
        if piece.get("stackCount").and_then(Value::as_f64).is_some_and(|n| n.fract() == 0.0) {
            piece["stackCount"] = json!(left);
        }
        seen.push((At::Bp(bp), piece_count(&piece), piece.clone()));
        list.push(piece);
    }
    // what the body's quest put on it stays, a piece of the page's own
    let quests: Vec<Value> = body.list.drain(..).filter(is_quest_piece).collect();
    body.ids = (0..list.len()).map(Some).chain(quests.iter().map(|_| None)).collect();
    body.list = list;
    body.list.extend(quests);
    body.seen = seen;
    body.dirty = false;
    // a body pressed while it was empty was shut; a piece the server laid back on it opens it again
    if !body.list.is_empty() {
        body.shut = false;
    }
}

/// The claim's frame: the container's terms as the server minted them, and the one claim.
fn frame_of(body: &Body, id: &str, at: &At, n: f64) -> Value {
    let w = body.word.as_ref().expect("a filled body has its word");
    let tm = w.get("tm").cloned().unwrap_or(Value::Null);
    let mut claim = json!({ "id": id, "n": n, "tm": tm });
    let mut word =
        json!({ "k": body.canon, "g": w.get("g"), "lv": w.get("lv"), "tm": tm, "h": body.base.as_ref().map(|b| &b.h) });
    if let Some(n) = w.get("n").and_then(Value::as_f64).filter(|n| *n > 1.0) {
        word["n"] = json!(n);
    }
    match at {
        At::Bp(bp) => {
            claim["bp"] = json!(bp);
            if let Some(h) = body.bonus.as_ref().and_then(|b| b.h.as_ref()) {
                claim["bh"] = json!(h);
            }
            word["bq"] = json!([claim]);
        }
        At::P(p) => {
            claim["p"] = json!(p);
            word["q"] = json!([claim]);
        }
        At::Sp(sp) => {
            claim["sp"] = json!(sp);
            word["q"] = json!([claim]);
        }
    }
    json!({ "t": "claim", "w": word })
}

impl Bodies {
    /// The server holds pool foe `key` as `i`.
    pub fn held(&mut self, key: u64, i: &Value) {
        if let Some(i) = i.as_u64() {
            self.numbers.insert(key, i);
        }
    }

    fn fill(body: &mut Body, words: &VecDeque<(String, Value)>, ledger: &ClaimLedger, lane: Option<&LootLane>) {
        let Some((_, word)) = words.iter().find(|(k, _)| *k == body.canon) else { return };
        let Some(base) = lane.and_then(|l| l.bases.get(&body.canon)) else { return };
        if body.filled || generation(word) != Some(base.g) {
            return;
        }
        (body.word, body.base, body.filled, body.shut) = (Some(word.clone()), Some(base.clone()), true, false);
        compose(body, ledger, lane);
    }

    /// src/systems/roomLoot.js `roomClaimId`: the claimer, the page's stamp and its count.
    fn next_id(&mut self) -> String {
        self.claim_n += 1;
        format!("{}:{}:{}", self.self_id.as_deref().unwrap_or("self"), self.stamp, self.claim_n)
    }

    /// `fell`: held foe `key` lies dead here; its body is shut until the server's list comes. Answers whether the
    /// body is the server's.
    pub fn fell(&mut self, key: u64, now: f64, lane: Option<&LootLane>) -> bool {
        let Some(i) = self.numbers.get(&key) else { return false };
        if lane.is_none() {
            return false;
        }
        if self.stamp.is_empty() {
            // src/net/wire.js mintSharedStamp: the clock at the first body, so two pages' claim ids differ
            self.stamp = format!("{:x}-{:08x}", now.to_bits() >> 12, (now * 7919.0) as u64 & 0xffff_ffff);
        }
        let canon = format!("enc:{i}");
        let body = self.bodies.entry(key).or_insert_with(|| Body {
            canon,
            at: now,
            filled: false,
            shut: true,
            away: false,
            word: None,
            base: None,
            bonus: None,
            list: Vec::new(),
            ids: Vec::new(),
            seen: Vec::new(),
            open: false,
            dirty: false,
        });
        Self::fill(body, &self.words, &self.ledger, lane);
        true
    }

    /// `away`: the body lies in the cell behind.
    pub fn away(&mut self, key: u64) {
        if let Some(b) = self.bodies.get_mut(&key) {
            b.away = true;
        }
    }

    /// `lives`: the server's record says `key` stands; past the grace the body is let go.
    pub fn lives(&mut self, key: u64, now: f64) {
        if self.bodies.get(&key).is_some_and(|b| !b.filled && now - b.at >= BODY_LIVES_AFTER_MS) {
            self.bodies.remove(&key);
        }
    }

    /// `forget`: the foe left its pool.
    pub fn forget(&mut self, key: u64) {
        self.bodies.remove(&key);
        self.numbers.remove(&key);
    }

    /// `settle`: what the list shows since it was composed. A piece gone or fallen in count is a take, claimed of
    /// the server; a piece laid in, or onto a stack, goes back to the hands it came from.
    fn settle(&mut self, key: u64, now: f64, out: &mut GsOut) {
        let Some(mut body) = self.bodies.remove(&key) else { return };
        let was: Vec<f64> = body.seen.iter().map(|s| s.1).collect();
        let here: Vec<(Option<usize>, f64, bool)> =
            body.list.iter().zip(&body.ids).map(|(p, id)| (*id, piece_count(p), is_quest_piece(p))).collect();
        let mut takes = Vec::new();
        for m in room_settle_moves(&was, &here) {
            match m {
                Settle::PutOnto { seen, n } => {
                    let row = body.ids.iter().position(|id| *id == Some(seen)).expect("a grown piece is shown");
                    let piece = &mut body.list[row];
                    piece["stackCount"] = json!(piece_count(piece) - n);
                    let mut back = piece.clone();
                    back["stackCount"] = json!(n);
                    out.given.push((back, n));
                }
                Settle::Take { seen, k } => {
                    body.seen[seen].1 -= k;
                    takes.push((seen, k));
                }
                Settle::PutNew { list } => out.given.push((body.list[list].clone(), piece_count(&body.list[list]))),
            }
        }
        // a piece laid in is no piece of the server's: it went back to the pack above
        let keep: Vec<bool> =
            body.ids.iter().zip(&body.list).map(|(id, p)| id.is_some() || is_quest_piece(p)).collect();
        let (mut a, mut b) = (keep.iter(), keep.iter());
        body.list.retain(|_| *a.next().expect("one flag a row"));
        body.ids.retain(|_| *b.next().expect("one flag a row"));
        body.dirty |= !takes.is_empty();
        for (seen, n) in takes {
            let (at, _, piece) = body.seen[seen].clone();
            let at_ref = match &at {
                At::P(p) => ClaimRef::Place(*p as f64),
                At::Sp(s) => ClaimRef::Stored(s.clone()),
                At::Bp(b) => ClaimRef::Stored(format!("b{b}")),
            };
            let id = self.next_id();
            let frame = frame_of(&body, &id, &at, n);
            let mut hands = Hands { out, id: Some(id), uid: None };
            let item = Item::from_value(&piece).unwrap_or_default();
            self.ledger.take(&mut hands, &body.canon, at_ref, item, n, meta_of(&at, frame.clone()), now);
            out.up.push(frame);
        }
        self.bodies.insert(key, body);
    }

    /// The body read and written again: the player's takes first, then the list, and neither under an open window.
    fn read(&mut self, key: u64, now: f64, lane: Option<&LootLane>, out: &mut GsOut) {
        if !self.bodies.get(&key).is_some_and(|b| b.filled && !b.open) {
            return;
        }
        self.settle(key, now, out);
        if let Some(b) = self.bodies.get_mut(&key).filter(|b| b.dirty) {
            compose(b, &self.ledger, lane);
        }
    }

    /// A claim's verdict: what was granted goes to the hands under the server's id and spends its bonus place; a
    /// take refused says why; what was not granted shows on the body again while the room's word still has it.
    fn verdict(&mut self, id: &str, g: f64, lane: Option<&mut LootLane>, out: &mut GsOut) {
        let Some(c) = self.ledger.get(id).filter(|c| !c.done).cloned() else { return };
        let Some(body) = self.bodies.values_mut().find(|b| b.canon == c.container) else {
            let mut hands = Hands { out, id: None, uid: None };
            self.ledger.resolve(&mut hands, id, 0.0, None, true);
            return;
        };
        let granted = g.trunc().clamp(0.0, c.n);
        let bp = c.meta.get("bp").and_then(Value::as_u64).map(|b| b as usize);
        let mut uid = None;
        let mut why = None;
        if let Some(lane) = lane {
            if granted > 0.0 {
                uid = lane.uids.shift_remove(id);
            } else {
                if lane.whys.get(id).is_some_and(|w| w == "bonus") {
                    if let (Some(own), Some(bp)) = (body.bonus.as_mut(), bp) {
                        own.left.remove(&bp);
                    }
                }
                why = lane.refused_text(id);
            }
        }
        if let (true, Some(own), Some(bp)) = (granted > 0.0, body.bonus.as_mut(), bp) {
            let left = own.left.get(&bp).copied().unwrap_or(0.0) - granted;
            if left > 0.0 {
                own.left.insert(bp, left);
            } else {
                own.left.remove(&bp);
            }
        }
        body.dirty = true;
        if let Some(why) = why {
            out.lines.push(why.to_owned());
        }
        let mut hands = Hands { out, id: None, uid };
        self.ledger.resolve(&mut hands, id, granted, None, why.is_some());
    }

    /// `unborn`: the server holds no container for a claim's body: each take in flight on it is settled as not
    /// granted, and the body is let go.
    fn unborn(&mut self, id: &str, out: &mut GsOut) {
        let Some(canon) = self.ledger.get(id).filter(|c| !c.done).map(|c| c.container.clone()) else { return };
        let open: Vec<String> = self.ledger.open(Some(&canon)).iter().map(|c| c.id.clone()).collect();
        for o in open {
            self.verdict(&o, 0.0, None, out);
        }
        self.bodies.retain(|_, b| b.canon != canon);
    }

    /// `loot`: one `loot` frame's words of bodies kept, each verdict on a claim of this page's settled (and each the
    /// server has no body for), and each body read and written again.
    pub fn loot(&mut self, frame: &Value, mut lane: Option<&mut LootLane>, now: f64, out: &mut GsOut) {
        for w in frame.get("l").and_then(Value::as_array).into_iter().flatten() {
            let Some(k) = w.get("k").and_then(Value::as_str).filter(|k| is_body_key(k)) else { continue };
            self.words.retain(|(o, _)| o != k);
            self.words.push_back((k.to_owned(), w.clone()));
            while self.words.len() > BODY_WORDS_KEPT {
                self.words.pop_front();
            }
            for b in self.bodies.values_mut().filter(|b| b.filled && b.canon == k) {
                if generation(w) == b.word.as_ref().and_then(generation) {
                    (b.word, b.dirty) = (Some(w.clone()), true);
                }
            }
            for y in w.get("y").and_then(Value::as_array).into_iter().flatten() {
                if let (Some(id), Some(g)) = (y.get(0).and_then(Value::as_str), y.get(1)) {
                    self.verdict(id, g.as_f64().unwrap_or(0.0), lane.as_deref_mut(), out);
                }
            }
        }
        for n in frame.get("n").and_then(Value::as_array).into_iter().flatten() {
            if let (Some(id), Some("unborn")) = (n.get(0).and_then(Value::as_str), n.get(1).and_then(Value::as_str)) {
                self.unborn(id, out);
            }
        }
        let lane = lane.as_deref();
        let keys: Vec<u64> = self.bodies.keys().copied().collect();
        for key in keys {
            let b = self.bodies.get_mut(&key).expect("listed");
            if !b.filled {
                Self::fill(b, &self.words, &self.ledger, lane);
            } else if b.bonus.is_none()
                && lane.and_then(|l| l.bonus.get(&b.canon)).map(|r| r.g) == b.word.as_ref().and_then(generation)
            {
                b.dirty = true;
            }
            self.read(key, now, lane, out);
        }
    }

    /// `pump`: each report. A claim with no verdict in time shows on its body again, said once as a lapse, and is
    /// said again under its id; each body is read for the player's takes.
    pub fn pump(&mut self, now: f64, lane: Option<&LootLane>, out: &mut GsOut) {
        let due = self.ledger.due(now);
        for c in &due.lapsed {
            self.bodies.values_mut().filter(|b| b.canon == c.container).for_each(|b| b.dirty = true);
        }
        if !due.lapsed.is_empty() {
            out.lines.push(room_lapsed_text());
        }
        out.up.extend(due.resay.iter().filter_map(|c| c.meta.get("frame").cloned()));
        let keys: Vec<u64> = self.bodies.keys().copied().collect();
        for key in keys {
            self.read(key, now, lane, out);
        }
    }

    // shortcut: window, take and pending are the body window's doors (hosts/windows/corpse.rs, a stub so far), which
    // reaches the body by hosts::combat::foes `loot_targets`; drop the allows once it calls them.
    #[allow(dead_code)]
    /// The window over pool foe `key`'s body opened (`opened`) or closed (`closed`: its takes are read now).
    pub fn window(&mut self, key: u64, open: bool, now: f64, lane: Option<&LootLane>, out: &mut GsOut) {
        let Some(b) = self.bodies.get_mut(&key) else { return };
        b.open = open;
        if !open {
            b.dirty = true;
            self.read(key, now, lane, out);
        }
    }

    /// A take off row `row` of the body's list, `n` of it (a window's, or the quick door's): the row falls by that
    /// much, or goes. The window reads it as it closes; with none open it is read at once.
    #[allow(dead_code)]
    pub fn take(&mut self, key: u64, row: usize, n: f64, now: f64, lane: Option<&LootLane>, out: &mut GsOut) {
        let Some(b) = self.bodies.get_mut(&key).filter(|b| b.filled && row < b.list.len()) else { return };
        let left = piece_count(&b.list[row]) - n;
        if left > 0.0 {
            b.list[row]["stackCount"] = json!(left);
        } else {
            b.list.remove(row);
            b.ids.remove(row);
        }
        if !b.open {
            self.read(key, now, lane, out);
        }
    }

    /// The body of pool foe `key`, while the server's list is on it or waited for.
    pub fn of(&self, key: u64) -> Option<&Body> {
        self.bodies.get(&key)
    }

    /// How many claims wait for their verdict.
    #[allow(dead_code)]
    pub fn pending(&self) -> usize {
        self.ledger.open(None).len()
    }

    /// `stop`: the socket closed or left the room. The takes made are claimed first; then no claim in flight is
    /// answered there, and no list is that room's any more.
    pub fn stop(&mut self, now: f64, out: &mut GsOut) {
        let keys: Vec<u64> = self.bodies.iter().filter(|(_, b)| b.filled && !b.open).map(|(k, _)| *k).collect();
        for key in keys {
            self.settle(key, now, out);
        }
        self.ledger.clear();
        self.bodies.clear();
        self.words.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_net::gs_hosts::loot::LootHost;

    fn lane_with(frame: &Value) -> LootHost {
        let mut host = LootHost::new();
        host.welcome(Some(&json!("d")), false);
        host.apply(frame, &dfo_wire::gs::room::TrustItems);
        host
    }

    #[test]
    fn a_body_is_shut_until_its_word_and_list_meet_and_a_standing_record_lets_it_go() {
        assert!(is_body_key("enc:12") && !is_body_key("enc:") && !is_body_key("loot:1"));
        let frame = json!({ "t": "loot", "s": [["enc:9", 2, [], "x"]], "l": [{ "k": "enc:9", "g": 2 }] });
        let mut host = lane_with(&frame);
        let mut b = Bodies::default();
        let mut out = GsOut::default();
        b.held(4, &json!(9));
        assert!(!b.fell(5, 0.0, host.lane()), "not held");
        assert!(b.fell(4, 0.0, host.lane()));
        assert!(b.of(4).unwrap().shut);
        b.loot(&frame, host.lane_mut(), 0.0, &mut out);
        assert!(b.of(4).is_some_and(|b| b.filled && !b.shut));
        b.held(6, &json!(10));
        b.fell(6, 0.0, host.lane());
        b.lives(6, 100.0);
        assert!(b.of(6).is_some(), "within the grace");
        b.lives(6, BODY_LIVES_AFTER_MS);
        assert!(b.of(6).is_none());
    }

    fn sword() -> Value {
        json!({ "group": "Weapons", "templateIndex": 1 })
    }

    fn arrows(n: u32) -> Value {
        json!({ "group": "Weapons", "templateIndex": 4, "stackCount": n })
    }

    /// A body filled with a sword and 10 arrows at generation 2.
    fn filled() -> (LootHost, Bodies, Value) {
        let frame = json!({ "t": "loot", "s": [["enc:9", 2, [sword(), arrows(10)], "x"]], "l": [{ "k": "enc:9", "g": 2, "lv": 3, "tm": 7 }] });
        let mut host = lane_with(&frame);
        let mut b = Bodies { self_id: Some("me".into()), ..Default::default() };
        b.held(4, &json!(9));
        b.fell(4, 100.0, host.lane());
        b.loot(&frame, host.lane_mut(), 100.0, &mut GsOut::default());
        (host, b, frame)
    }

    #[test]
    fn a_take_is_claimed_out_of_the_list_and_a_grant_gives_it_under_the_servers_id() {
        let (mut host, mut b, _) = filled();
        assert_eq!(b.of(4).unwrap().list.len(), 2, "{:?}", b.of(4).unwrap().list);
        let mut out = GsOut::default();
        b.take(4, 1, 4.0, 200.0, host.lane(), &mut out);
        let claim = &out.up[0];
        assert_eq!(claim["t"], "claim");
        assert_eq!(claim["w"]["k"], "enc:9");
        assert_eq!(claim["w"]["q"][0]["p"], 1);
        assert_eq!(claim["w"]["q"][0]["n"], 4.0);
        let id = claim["w"]["q"][0]["id"].as_str().unwrap().to_owned();
        assert!(id.starts_with("me:"), "{id}");
        assert_eq!(b.pending(), 1);
        assert_eq!(b.of(4).unwrap().list[1]["stackCount"], 6.0, "the claim is read as taken");
        host.lane_mut().unwrap().uids.insert(id.clone(), "u77".into());
        let word = json!({ "t": "loot", "l": [{ "k": "enc:9", "g": 2, "c": [[1, 6]], "y": [[id, 4]] }] });
        let mut out = GsOut::default();
        b.loot(&word, host.lane_mut(), 300.0, &mut out);
        assert_eq!(out.given.len(), 1);
        assert_eq!((out.given[0].0["uid"].as_str(), out.given[0].1), (Some("u77"), 4.0));
        assert_eq!(b.pending(), 0);
        assert_eq!(b.of(4).unwrap().list[1]["stackCount"], 6.0, "the room's word now has it");
    }

    #[test]
    fn a_refused_take_shows_again_and_an_unanswered_one_is_said_again_then_lapses() {
        let (host, mut b, _) = filled();
        let mut out = GsOut::default();
        b.take(4, 0, 1.0, 200.0, host.lane(), &mut out);
        assert_eq!(b.of(4).unwrap().list.len(), 1);
        let mut out = GsOut::default();
        b.pump(1300.0, host.lane(), &mut out);
        assert_eq!(out.up.len(), 1, "said again under its id");
        assert_eq!(out.up[0]["w"]["q"][0]["p"], 0);
        let mut out = GsOut::default();
        b.pump(4300.0, host.lane(), &mut out);
        assert_eq!(out.lines, vec![room_lapsed_text()]);
        assert_eq!(b.of(4).unwrap().list.len(), 2, "the lapsed piece shows again");
        let id = format!("me:{}:1", b.stamp);
        let mut out = GsOut::default();
        let mut host = host;
        b.loot(
            &json!({ "t": "loot", "l": [{ "k": "enc:9", "g": 2, "y": [[id, 0]] }] }),
            host.lane_mut(),
            4400.0,
            &mut out,
        );
        assert_eq!(out.lines, vec!["Someone took that first.".to_string()]);
        assert!(out.given.is_empty());
    }

    #[test]
    fn a_piece_laid_on_the_body_goes_back_and_an_unborn_body_is_let_go() {
        let (mut host, mut b, _) = filled();
        b.bodies.get_mut(&4).unwrap().list.push(sword());
        b.bodies.get_mut(&4).unwrap().ids.push(None);
        let mut out = GsOut::default();
        b.window(4, false, 200.0, host.lane(), &mut out);
        assert_eq!(out.given, vec![(sword(), 1.0)]);
        assert_eq!(b.of(4).unwrap().list.len(), 2);
        let mut out = GsOut::default();
        b.take(4, 0, 1.0, 300.0, host.lane(), &mut out);
        let id = out.up[0]["w"]["q"][0]["id"].clone();
        let mut out = GsOut::default();
        b.loot(&json!({ "t": "loot", "n": [[id, "unborn"]] }), host.lane_mut(), 400.0, &mut out);
        assert!(b.of(4).is_none() && b.pending() == 0);
    }
}
