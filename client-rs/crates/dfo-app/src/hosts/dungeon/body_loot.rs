//! A peer's foe's body, the reader's side (src/scenes/bodyLootHost.js `createBodyLoot`: `hear`, `update`'s peek): the
//! owner's takes digest heard off its foes frame (`bw`), the records this reader holds of each place, the body's state
//! (legacy, unreadable, unborn, born) and, for an unborn body within reach, a peek for the places it lacks every
//! PEEK_RETRY_MS. The wire's law is dfo-loot's `body_loot`. The owner's half (its places, claims and verdicts) and the
//! reader's claims wait on the encounter pool's port (src/scenes/exteriorFoes.js), which owns the bodies.

use std::collections::HashMap;

use dfo_items::law::NoArena;
use dfo_loot::body_loot::{
    body_state_of, merge_digest, peek_frame, places_lacking, read_record, valid_digest, valid_digest_entry,
    valid_records, BodyState, Digest, PeerRules, Record, BODY_PEEK_REACH, PEEK_PLACES_MAX, PEEK_RETRY_MS,
};
use dfo_wire::relay::limits::CELL_FRAME_RECORDS_MAX;
use serde_json::Value;

type V3 = [f64; 3];

/// src/scenes/bodyLootHost.js READERS_MAX: the bodies a reader keeps.
const READERS_MAX: usize = 512;

struct Reader {
    k: Option<String>,
    digest: Digest,
    items: Vec<Option<Record>>,
    peek_at: Option<f64>,
    heard: u64,
}

/// The reader's view of every peer's body it heard of.
#[derive(Default)]
pub struct BodyLoot {
    readers: HashMap<(String, i64), Reader>,
    heard: u64,
}

impl BodyLoot {
    /// `hear(from, k, entries)`: the owner's digests; another generation under the same number is another body.
    pub fn hear(&mut self, from: &str, k: Option<&str>, entries: &[Value]) {
        for e in entries.iter().take(CELL_FRAME_RECORDS_MAX as usize) {
            let Some((i, d)) = valid_digest_entry(e) else { continue };
            let key = (from.to_owned(), i as i64);
            if self.readers.get(&key).is_some_and(|r| r.digest.g != d.g) {
                self.readers.remove(&key);
            }
            self.heard += 1;
            let heard = self.heard;
            let r = self.readers.entry(key).or_insert_with(|| Reader {
                k: None,
                digest: d.clone(),
                items: Vec::new(),
                peek_at: None,
                heard,
            });
            merge_digest(&mut r.digest, &d);
            if let Some(k) = k {
                r.k = Some(k.to_owned());
            }
        }
        while self.readers.len() > READERS_MAX {
            let Some(old) = self.readers.iter().min_by_key(|(_, r)| r.heard).map(|(k, _)| k.clone()) else { break };
            self.readers.remove(&old);
        }
    }

    /// `readerAnswer(from, data)`: a relay hit frame that answers this reader's peek (`bw` the digest, `br` the
    /// records), read as this build reads a piece. Answers whether it landed.
    // shortcut: no realm lock reaches the reader; a realm-locked record reads as a piece until it does.
    pub fn answer_frame(&mut self, from: &str, data: &Value) -> bool {
        let seq = data.get("i").and_then(Value::as_f64).map_or(0, |i| i as i32 as i64);
        let Some(r) = self.readers.get_mut(&(from.to_owned(), seq)) else { return false };
        if r.peek_at.is_none() {
            return false;
        }
        let (Some(dg), Some(recs)) = (data.get("bw").and_then(valid_digest), data.get("br").and_then(valid_records))
        else {
            return false;
        };
        if dg.g != r.digest.g {
            return false;
        }
        merge_digest(&mut r.digest, &dg);
        let unlocked = |_: &dfo_items::Item| false;
        let peer = PeerRules { rules: crate::itemart::rules(), realm_locked: &unlocked };
        let mut read = Vec::new();
        for (p, rec) in recs {
            if (p as f64) >= r.digest.l || r.items.get(p).is_some_and(Option::is_some) {
                continue;
            }
            read.push((p, read_record(&rec, &peer, &NoArena)));
        }
        self.answer(from, seq, read);
        if let Some(r) = self.readers.get_mut(&(from.to_owned(), seq)) {
            r.peek_at = None;
        }
        true
    }

    /// A peek's answer: the records read for their places.
    pub fn answer(&mut self, from: &str, seq: i64, records: Vec<(usize, Record)>) {
        let Some(r) = self.readers.get_mut(&(from.to_owned(), seq)) else { return };
        for (p, rec) in records {
            if r.items.len() <= p {
                r.items.resize_with(p + 1, || None);
            }
            r.items[p] = Some(rec);
        }
    }

    /// `stateOf`: what the reader makes of a body, None for a body never heard of.
    pub fn state(&self, from: &str, seq: i64) -> Option<BodyState> {
        self.readers.get(&(from.to_owned(), seq)).map(|r| body_state_of(Some(&r.digest), &r.items))
    }

    /// `update(playerFeet)`'s reader half: a peek for each unborn body within BODY_PEEK_REACH, at most every
    /// PEEK_RETRY_MS. `body_at(owner, seq)` is where the puppet's body lies (None: no body). Answers the frames.
    pub fn update(&mut self, now: f64, feet: Option<V3>, body_at: &dyn Fn(&str, i64) -> Option<V3>) -> Vec<Value> {
        let mut out = Vec::new();
        let Some(feet) = feet else { return out };
        for ((owner, seq), r) in &mut self.readers {
            if body_state_of(Some(&r.digest), &r.items) != BodyState::Unborn {
                continue;
            }
            let Some(at) = body_at(owner, *seq) else { continue };
            let d = ((at[0] - feet[0]).powi(2) + (at[1] - feet[1]).powi(2) + (at[2] - feet[2]).powi(2)).sqrt();
            if d > BODY_PEEK_REACH || r.peek_at.is_some_and(|t| now - t < PEEK_RETRY_MS) {
                continue;
            }
            let places = places_lacking(&r.digest, &r.items, PEEK_PLACES_MAX);
            if !places.is_empty() {
                r.peek_at = Some(now);
                out.push(peek_frame(owner, r.k.as_deref(), *seq as f64, &places));
            }
        }
        out
    }

    /// The pieces the reader holds of a peer's body, in place order, for its plaque: each place not gone whose record
    /// reads as a piece (a hidden or unreadable one is not shown).
    pub fn rows(&self, from: &str, seq: i64) -> Vec<Value> {
        let Some(r) = self.readers.get(&(from.to_owned(), seq)) else { return Vec::new() };
        r.items
            .iter()
            .enumerate()
            .filter(|(p, _)| !dfo_loot::body_loot::place_gone(&r.digest, *p))
            .filter_map(|(_, rec)| match rec {
                Some(Record::Piece(it)) => Some(Value::Object(it.0.clone())),
                _ => None,
            })
            .collect()
    }

    /// The body's window opened: an unborn body is peeked on the next update, past its retry.
    pub fn peek_now(&mut self, from: &str, seq: i64) {
        if let Some(r) = self.readers.get_mut(&(from.to_owned(), seq)) {
            r.peek_at = None;
        }
    }

    /// `clearAll`: a room change; every puppet is the old cell's.
    pub fn clear(&mut self) {
        self.readers.clear();
    }
}

/// src/scenes/exteriorFoes.js CORPSE_TAKE_RANGE: CORPSE_ACTIVATION_DISTANCE (3.75) + PUPPET_LEAP_SLACK.
pub const CORPSE_TAKE_RANGE: f64 = 3.75 + PUPPET_LEAP_SLACK;
/// src/scenes/exteriorFoes.js PUPPET_LEAP_SLACK.
pub const PUPPET_LEAP_SLACK: f64 = 2.0;

/// The owner's half (bodyLootHost.js `ownerPeek`, `ownerClaims` through dfo-rulesm `BodyOwner`): the bodies of foes
/// this page owns, minted as they fall, and a peer's peek or claim on one answered on the hit lane.
// shortcut: the Rust client owns no foes yet (the game server holds them, GS_REACH), so nothing mints a body here;
// a peer's word answers NotMine until an owned pool calls `mint`.
pub struct OwnBodies {
    owner: dfo_rulesm::body_owner::BodyOwner,
    bodies: HashMap<i64, (dfo_rulesm::body_owner::OwnBody, [f64; 3])>,
}

impl Default for OwnBodies {
    fn default() -> Self {
        // generationBase: a fresh number below GENERATION_SPACE so a reloaded page mints no earlier generation
        let base = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())
            % dfo_loot::body_loot::GENERATION_SPACE as u128) as f64;
        OwnBodies {
            owner: dfo_rulesm::body_owner::BodyOwner::new(base, CORPSE_TAKE_RANGE, PUPPET_LEAP_SLACK),
            bodies: HashMap::new(),
        }
    }
}

impl OwnBodies {
    /// `ownState(f)`: a dead foe of mine (`seq`) lying at `at`, its pieces (whole stack, shareable record).
    #[allow(dead_code)]
    pub fn mint(&mut self, seq: i64, at: [f64; 3], pieces: &[(Option<f64>, Option<Value>)]) {
        let st = self.owner.mint(seq as f64, pieces);
        self.bodies.insert(seq, (st, at));
    }

    /// My own take off place `p`: what it took.
    #[allow(dead_code)]
    pub fn own_take(&mut self, seq: i64, p: usize, k: f64) -> f64 {
        let Some((st, _)) = self.bodies.get_mut(&seq) else { return 0.0 };
        self.owner.own_take(st, p, k)
    }

    /// A peer's hit frame naming a body (`bp` a peek, `bq` claims): the frame said back, if any. `asker` where the
    /// peer stands; `room` this pool's room key.
    pub fn heard(
        &mut self,
        from: &str,
        data: &Value,
        asker: Option<[f64; 3]>,
        room: Option<&str>,
        now: f64,
    ) -> Option<Value> {
        use dfo_rulesm::body_owner::{Heard, Word};
        let seq = data.get("i").and_then(Value::as_f64).map(|i| i as i64)?;
        let found = self.bodies.get_mut(&seq);
        let at = found.as_ref().map(|b| b.1);
        let w = Word { found: found.is_some(), body: found.map(|b| &mut b.0), served: false, at, asker, room };
        let heard = if data.get("bq").is_some() {
            self.owner.claims(from, data, w, now)
        } else if data.get("bp").is_some() {
            self.owner.peek(from, data, w, now)
        } else {
            return None;
        };
        match heard {
            Heard::Frame(f) => Some(f),
            Heard::NotMine | Heard::Silent => None,
        }
    }

    /// The oldest verdict frame left on the hit lane.
    pub fn frame_settled(&mut self) {
        self.owner.frame_settled();
    }

    /// A room change: the old cell's bodies go.
    pub fn clear(&mut self) {
        self.bodies.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_loot::body_loot::{digest_entry, digest_word};

    #[test]
    fn an_unborn_body_in_reach_is_peeked_once_a_retry() {
        let mut b = BodyLoot::default();
        let w = digest_word(5.0, 3.0, &[1.0], &[]);
        b.hear("peer", Some("cell:1"), &[digest_entry(7.0, &w)]);
        assert_eq!(b.state("peer", 7), Some(BodyState::Unborn));
        let at = |_: &str, _: i64| Some([1.0, 0.0, 0.0]);
        let sent = b.update(0.0, Some([0.0; 3]), &at);
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0]["bp"], serde_json::json!([0, 2]), "the taken place is not asked");
        assert!(b.update(1000.0, Some([0.0; 3]), &at).is_empty(), "within the retry");
        assert!(b.update(2000.0, Some([20.0, 0.0, 0.0]), &at).is_empty(), "out of reach");
        b.answer("peer", 7, vec![(0, Record::Hidden), (2, Record::Hidden)]);
        assert_eq!(b.state("peer", 7), Some(BodyState::Born));
        assert!(b.update(3000.0, Some([0.0; 3]), &at).is_empty());
        let next = digest_word(6.0, 1.0, &[], &[]);
        b.hear("peer", None, &[digest_entry(7.0, &next)]);
        assert_eq!(b.state("peer", 7), Some(BodyState::Unborn), "another generation is another body");
    }

    #[test]
    fn the_owner_answers_a_peek_on_a_body_of_mine_only() {
        let mut o = OwnBodies::default();
        let peek = serde_json::json!({ "i": 3, "k": "cell:1", "bp": [0] });
        assert_eq!(o.heard("peer", &peek, Some([0.0; 3]), None, 0.0), None, "no body of mine");
        o.mint(3, [0.0; 3], &[(Some(1.0), Some(serde_json::json!({ "name": "Gold" })))]);
        let f = o.heard("peer", &peek, Some([1.0, 0.0, 0.0]), None, 0.0).expect("an answer");
        assert!(f.get("br").is_some_and(Value::is_array), "{f}");
    }

    #[test]
    fn a_hit_frame_with_records_answers_the_peek() {
        use dfo_loot::body_loot::answer_frame;
        let mut b = BodyLoot::default();
        let w = digest_word(5.0, 1.0, &[], &[]);
        b.hear("peer", Some("cell:1"), &[digest_entry(7.0, &w)]);
        let frame = answer_frame("me", Some("cell:1"), 7.0, &w, &[(0, serde_json::json!({"junk": true}))]);
        assert!(!b.answer_frame("peer", &frame), "no peek asked yet");
        let at = |_: &str, _: i64| Some([0.0; 3]);
        assert_eq!(b.update(0.0, Some([0.0; 3]), &at).len(), 1);
        assert!(b.answer_frame("peer", &frame));
        assert_ne!(b.state("peer", 7), Some(BodyState::Unborn));
        assert!(b.rows("peer", 7).is_empty(), "an unreadable record is not shown");
    }
}
