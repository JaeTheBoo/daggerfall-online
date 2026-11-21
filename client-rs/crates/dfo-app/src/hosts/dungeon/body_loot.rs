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
    // shortcut: read by the body's plaque once the corpse window draws (hosts/windows/corpse.rs).
    #[allow(dead_code)]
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
    }
}
