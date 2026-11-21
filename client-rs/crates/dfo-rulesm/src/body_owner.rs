//! The owner's half of a foe's body claims: src/scenes/bodyLootHost.js `createBodyLoot`'s owner (`ownState`,
//! `addPlace`, `settleOwn`'s takes, `ownerPeek`, `askBudget`, `ownerClaims`, `sayVerdicts`), as
//! src/scenes/exteriorFoes.js wires it into the encounters' pool (`body.applyHit`, `body.update`). A dead foe of mine is
//! one list: its shareable pieces are places a peer claims, judged on receipt, first come, my own takes first. A NEW
//! claim is judged only for the body it names (its generation), from a peer I see within reach; a claim I already
//! judged is answered again from the verdict ledger, one frame in flight at a time.
//!
//! The other halves are ported elsewhere: the wire (digest, frames, verdict ledger) is dfo-loot `body_loot`, the
//! claimer's ledger dfo-loot `claims`, the room's claim law dfo-rulesi `room_claims`, the reader's view dfo-app
//! `hosts::dungeon::body_loot`, and a body the game server holds dfo-loot `server_bodies`. The list a window shows
//! (`composeOwn`) and the owner's own window are the host's.
//!
//! CLIENT-DECIDES: src/scenes/bodyLootHost.js:231 `ownerClaims`: the body's owner (a client) grants every peer's take.

use std::collections::VecDeque;

use dfo_loot::body_loot::{
    answer_frame, digest_word, page_of_records, valid_claims, valid_peek, verdict_frame, DigestWord, Verdict,
    VerdictLedger, BODY_ASKS_PER_S, BODY_PEEK_REACH, GRANT_FRAME_MAX,
};
use dfo_rulese::scenes::room_loot::RoomTerms;
use dfo_rulesi::room_claims::{judge_room_claim, RoomState};
use serde_json::{json, Value};

/// src/systems/roomLoot.js `ROOM_BASE_MAX`: the most places a body has.
pub const ROOM_BASE_MAX: usize = 255;
/// bodyLootHost.js `FLIGHT_STALE_MS`: a verdict frame in flight this long is taken to be gone, and a re-ask answered.
pub const FLIGHT_STALE_MS: f64 = 3000.0;

/// One of my dead bodies' state (`ownState`): its places in pile order, their counts as minted, their records, and
/// the room's state of its takes.
#[derive(Clone, Debug)]
pub struct OwnBody {
    /// The foe's number in my stream.
    pub seq: f64,
    /// Its generation: a body is (owner, seq, generation).
    pub bg: f64,
    full: Vec<Option<f64>>,
    records: Vec<Option<Value>>,
    rs: RoomState,
}

impl OwnBody {
    /// `addPlace(st, piece)`: a piece laid as a new place (`full` its whole stack, `record` its shareable record):
    /// its place, or `None` when it never rides or the places are spent (it is then the owner's own).
    pub fn add_place(&mut self, full: Option<f64>, record: Option<Value>) -> Option<usize> {
        let record = record.filter(|_| self.full.len() < ROOM_BASE_MAX)?;
        self.full.push(full);
        self.records.push(Some(record));
        Some(self.full.len() - 1)
    }

    /// The places the body has had.
    pub fn base_len(&self) -> usize {
        self.full.len()
    }

    /// Whether place `p` is gone.
    pub fn gone(&self, p: usize) -> bool {
        self.rs.taken.contains(&(p as f64))
    }

    /// The places not gone, in order: the head of the list a window shows.
    pub fn present(&self) -> Vec<usize> {
        (0..self.full.len()).filter(|&p| !self.gone(p)).collect()
    }

    /// `presentCount(st)`.
    pub fn present_count(&self) -> usize {
        self.present().len().min(255)
    }

    /// What place `p` still holds: a drawn-down stack's count, else its count as minted, else one.
    pub fn count_of(&self, p: usize) -> f64 {
        let pf = p as f64;
        self.rs.counts.iter().find(|(q, _)| *q == pf).map(|(_, n)| *n).unwrap_or_else(|| {
            self.full.get(p).copied().flatten().filter(|n| n.is_finite() && n.fract() == 0.0).unwrap_or(1.0)
        })
    }

    /// `digestOf(st)`: the word of the body's takes.
    pub fn digest(&self) -> DigestWord {
        let counts: Vec<(i64, f64)> = self.rs.counts.iter().map(|&(p, n)| (p as i64, n)).collect();
        digest_word(self.bg, self.full.len() as f64, &self.rs.taken, &counts)
    }
}

/// What a peer's word came to.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    /// Not a word of mine (`applyHit` answers false).
    NotMine,
    /// Heard, and nothing said back.
    Silent,
    /// Heard, and this frame said back to the peer through the hit queue.
    Frame(Value),
}

/// What the host reads for a word naming one of its bodies (`h.ownBody(data.i)`, `served`, `bodyPos`,
/// `peerCandidate`).
#[derive(Debug)]
pub struct Word<'a> {
    /// The body named is mine, dead, and has its things (`f && f.corpse && f.entity`).
    pub found: bool,
    /// Its state, minted (`ownState`); `None` for a body not found or served.
    pub body: Option<&'a mut OwnBody>,
    /// The foe named is one whose list is the game server's: no word of a peer's is judged here.
    pub served: bool,
    /// Where the body lies.
    pub at: Option<[f64; 3]>,
    /// Where the peer stands, when the hunt sees it.
    pub asker: Option<[f64; 3]>,
    /// The room this pool's frames are keyed to (`net.room()`), when the word names none.
    pub room: Option<&'a str>,
}

#[derive(Clone, Copy, Debug)]
struct Bucket {
    tokens: f64,
    at: f64,
}

/// src/net/wire.js `tokenGate(bucket, now, rate)` (cap = rate). dfo-net's `gate::token_gate` is the same law; that
/// crate is the whole net client, too heavy a dependency for a rule crate.
fn token_gate(b: Option<Bucket>, now: f64, rate: f64) -> (Bucket, bool) {
    let b = b.unwrap_or(Bucket { tokens: rate, at: now });
    let refill = ((now - b.at) / 1000.0) * rate;
    let tokens = dfo_motor::jsmath::min(rate, b.tokens + dfo_motor::jsmath::max(0.0, refill));
    if tokens < 1.0 {
        return (Bucket { tokens, at: now }, false);
    }
    (Bucket { tokens: tokens - 1.0, at: now }, true)
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    dfo_motor::jsmath::hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}

fn is_integer(v: &Value) -> bool {
    v.as_f64().is_some_and(|x| x.is_finite() && x.fract() == 0.0)
}

/// The owner's side of the pool: its bodies' generations, its own takes' ids, the verdict ledger, each peer's answer
/// budget and the verdict frames in flight.
#[derive(Debug)]
pub struct BodyOwner {
    generation: f64,
    own_n: u64,
    verdicts: VerdictLedger,
    asks: Vec<(String, Bucket)>,
    /// Each verdict frame in the hit queue: the claims it answers, by id and the verdict's time.
    flights: VecDeque<Vec<(String, f64)>>,
    /// How far a peer may stand from the body and take from it, and the pose's slack.
    take_range: f64,
    leap_slack: f64,
}

impl BodyOwner {
    /// A pool's owner. `generation_base` is a fresh number below `GENERATION_SPACE` (bodyLootHost.js
    /// `generationBase`, a CSPRNG's), so a reloaded page never mints a generation its earlier one did.
    pub fn new(generation_base: f64, take_range: f64, leap_slack: f64) -> Self {
        BodyOwner {
            generation: generation_base,
            own_n: 0,
            verdicts: VerdictLedger::default(),
            asks: Vec::new(),
            flights: VecDeque::new(),
            take_range,
            leap_slack,
        }
    }

    /// `ownState(f)`'s mint: the body's pieces in pile order, each its whole stack (`stackCount` where an integer)
    /// and its shareable record (`None`: it never rides, the owner's own).
    pub fn mint(&mut self, seq: f64, pieces: &[(Option<f64>, Option<Value>)]) -> OwnBody {
        self.generation += 1.0;
        let terms = RoomTerms { g: self.generation, lv: 1.0, n: Some(1.0), tm: 0.0, h: None };
        let mut st = OwnBody { seq, bg: self.generation, full: vec![], records: vec![], rs: RoomState::new(terms) };
        for (full, record) in pieces {
            st.add_place(*full, record.clone());
        }
        st
    }

    /// `settleOwn`'s take: the owner took `k` of place `p` through its own window. Judged where it stands: what a
    /// peer was granted first is not the owner's. Answers the count granted; the host lifts the rest back out of the
    /// pack and, at nought, says `ROOM_TAKEN_TEXT`. The JS judges it at the body's next word; nothing else judges in
    /// between, so judging it at once answers alike.
    ///
    /// CLIENT-DECIDES: src/scenes/bodyLootHost.js:150 (`settleOwn`).
    pub fn own_take(&mut self, st: &mut OwnBody, p: usize, k: f64) -> f64 {
        self.own_n += 1;
        let id = format!("own:{}:{}", dfo_js::num_str(st.bg), self.own_n);
        let len = st.full.len();
        judge_room_claim(&mut st.rs, len, &st.full, &json!({ "id": id, "p": p, "n": k }), &|_| true)
    }

    /// `askBudget(from)`: the owner's answers to one peer, frames a second; over it silence.
    fn ask_budget(&mut self, from: &str, now: f64) -> bool {
        let at = self.asks.iter().position(|(f, _)| f == from);
        let (b, pass) = token_gate(at.map(|i| self.asks[i].1), now, BODY_ASKS_PER_S);
        match at {
            Some(i) => self.asks[i].1 = b,
            None => self.asks.push((from.into(), b)),
        }
        pass
    }

    fn room_k<'a>(data: &'a Value, room: Option<&'a str>) -> Option<&'a str> {
        data.get("k").and_then(Value::as_str).or(room)
    }

    /// `ownerPeek(from, data)`: the records of the places the reader lacks, as many as fit a frame, with the digest.
    pub fn peek(&mut self, from: &str, data: &Value, w: Word, now: f64) -> Heard {
        if !w.found {
            return Heard::NotMine;
        }
        let Some(st) = w.body.filter(|_| !w.served) else { return Heard::Silent };
        let Some(places) = valid_peek(&data["bp"]) else { return Heard::Silent };
        let (Some(asker), Some(at)) = (w.asker, w.at) else { return Heard::Silent };
        if dist(asker, at) > BODY_PEEK_REACH + 2.0 * self.leap_slack {
            return Heard::Silent;
        }
        if !self.ask_budget(from, now) {
            return Heard::Silent;
        }
        let want: Vec<usize> = places.into_iter().filter(|&p| p < st.full.len() && !st.gone(p)).collect();
        let page = page_of_records(&want, &st.records, GRANT_FRAME_MAX - 1024);
        Heard::Frame(answer_frame(from, Self::room_k(data, w.room), st.seq, &st.digest(), &page))
    }

    /// `ownerClaims(from, data)`: a peer's claims on a body of mine, judged on receipt.
    ///
    /// CLIENT-DECIDES: src/scenes/bodyLootHost.js:231 (`ownerClaims`).
    pub fn claims(&mut self, from: &str, data: &Value, w: Word, now: f64) -> Heard {
        let Some(claims) = valid_claims(&data["bq"], from) else { return Heard::NotMine };
        if !is_integer(&data["i"]) {
            return Heard::NotMine;
        }
        if w.served {
            return Heard::Silent;
        }
        let mut body = w.body.filter(|_| w.found);
        let rejudged = claims.iter().any(|c| self.verdicts.get(&c.id, now).is_some_and(|v| v.to == from));
        if body.is_none() && !rejudged {
            return Heard::NotMine;
        }
        if w.asker.is_none() && !rejudged {
            return Heard::Silent;
        }
        if !self.ask_budget(from, now) {
            return Heard::Silent;
        }
        let reach = match (&body, w.at, w.asker) {
            (Some(_), Some(at), Some(asker)) => dist(asker, at) <= self.take_range,
            _ => false,
        };
        let named = body.as_ref().is_some_and(|st| data["g"].as_f64() == Some(st.bg));
        let mut out: Vec<(String, f64)> = Vec::new();
        for c in &claims {
            if let Some(known) = self.verdicts.get(&c.id, now) {
                if known.to == from && !(known.in_flight > 0.0 && now - known.flight_at < FLIGHT_STALE_MS) {
                    out.push((c.id.clone(), known.g));
                }
                continue;
            }
            let Some(st) = body.as_deref_mut().filter(|_| reach && named) else { continue };
            let len = st.full.len();
            let g = judge_room_claim(&mut st.rs, len, &st.full, &json!({ "id": c.id, "p": c.p, "n": c.n }), &|_| true);
            let v = Verdict {
                to: from.into(),
                i: st.seq,
                bg: st.bg,
                p: c.p as f64,
                g,
                at: now,
                in_flight: 0.0,
                flight_at: 0.0,
            };
            self.verdicts.set(&c.id, v, now);
            out.push((c.id.clone(), g));
        }
        if out.is_empty() {
            return Heard::Silent;
        }
        // sayVerdicts: the frame's verdicts count one more frame in flight until its fate comes
        let mut flight = Vec::new();
        for (id, _) in &out {
            if let Some(e) = self.verdicts.get(id, now) {
                e.in_flight += 1.0;
                e.flight_at = now;
                flight.push((id.clone(), e.at));
            }
        }
        self.flights.push_back(flight);
        let digest = body.as_deref().map(OwnBody::digest);
        let i = data["i"].as_f64().unwrap_or(f64::NAN);
        Heard::Frame(verdict_frame(from, Self::room_k(data, w.room), i, digest.as_ref(), &out))
    }

    /// The oldest verdict frame in flight was sent or dropped (its fate): its verdicts count one frame fewer in
    /// flight. A fate never voids a verdict.
    pub fn frame_settled(&mut self) {
        let Some(flight) = self.flights.pop_front() else { return };
        for (id, at) in flight {
            // the entry the frame counted, unless a later judgment of the same id replaced it
            if let Some(e) = self.verdicts.get(&id, f64::NEG_INFINITY).filter(|e| e.at == at) {
                if e.in_flight > 0.0 {
                    e.in_flight -= 1.0;
                }
            }
        }
    }

    /// The verdict frames still in flight.
    pub fn frames_in_flight(&self) -> usize {
        self.flights.len()
    }
}
