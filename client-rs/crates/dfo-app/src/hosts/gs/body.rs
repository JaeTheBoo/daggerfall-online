//! The bodies of foes the game server holds (src/scenes/gsBodyHost.js `createGsBodies`): a held foe that fell here
//! takes the server's list, shut until both the room's word of it (`enc:N`) and its list (the loot lane's base) are
//! here at one generation. A record that says the foe stands, past BODY_LIVES_AFTER_MS, lets the body go; a body set
//! aside in the cell behind is `away`.

use std::collections::{HashMap, VecDeque};

use dfo_net::gs_hosts::loot::LootLane;
use serde_json::Value;

/// How long after a foe fell here a record that says it stands is believed, ms.
pub const BODY_LIVES_AFTER_MS: f64 = 750.0;
/// The most words of bodies not laid out yet that are kept; the oldest goes first.
pub const BODY_WORDS_KEPT: usize = 64;

/// `isBodyKey`: a container's name is a held foe's body, `enc:` and its number.
pub fn is_body_key(k: &str) -> bool {
    k.strip_prefix("enc:").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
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
    /// Its pieces, once filled.
    pub pieces: Vec<Value>,
}

/// The held foes' bodies, by the pool's key.
#[derive(Default)]
pub struct Bodies {
    /// The server's number of each held foe, from its hold word.
    numbers: HashMap<u64, u64>,
    bodies: HashMap<u64, Body>,
    words: VecDeque<(String, Value)>,
}

fn generation(v: &Value) -> Option<f64> {
    v.get("g").and_then(Value::as_f64)
}

impl Bodies {
    /// The server holds pool foe `key` as `i`.
    pub fn held(&mut self, key: u64, i: &Value) {
        if let Some(i) = i.as_u64() {
            self.numbers.insert(key, i);
        }
    }

    fn fill(body: &mut Body, words: &VecDeque<(String, Value)>, lane: Option<&LootLane>) {
        let Some((_, word)) = words.iter().find(|(k, _)| *k == body.canon) else { return };
        let Some(base) = lane.and_then(|l| l.bases.get(&body.canon)) else { return };
        if body.filled || generation(word) != Some(base.g) {
            return;
        }
        (body.word, body.pieces, body.filled, body.shut) = (Some(word.clone()), base.items.clone(), true, false);
    }

    /// `fell`: held foe `key` lies dead here; its body is shut until the server's list comes. Answers whether the
    /// body is the server's.
    pub fn fell(&mut self, key: u64, now: f64, lane: Option<&LootLane>) -> bool {
        let Some(i) = self.numbers.get(&key) else { return false };
        if lane.is_none() {
            return false;
        }
        let canon = format!("enc:{i}");
        let body = self.bodies.entry(key).or_insert_with(|| Body {
            canon,
            at: now,
            filled: false,
            shut: true,
            away: false,
            word: None,
            pieces: Vec::new(),
        });
        Self::fill(body, &self.words, lane);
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

    /// `loot`: one `loot` frame's words of bodies kept, and each body filled whose word and list now meet.
    // shortcut: the claims on a body (ledger, settle, compose, the takes' verdicts) wait for the pack and the body's
    // window in dfo-app; only the list as the server rolled it is shown.
    pub fn loot(&mut self, frame: &Value, lane: Option<&LootLane>) {
        for w in frame.get("l").and_then(Value::as_array).into_iter().flatten() {
            let Some(k) = w.get("k").and_then(Value::as_str).filter(|k| is_body_key(k)) else { continue };
            self.words.retain(|(o, _)| o != k);
            self.words.push_back((k.to_owned(), w.clone()));
            while self.words.len() > BODY_WORDS_KEPT {
                self.words.pop_front();
            }
            for b in self.bodies.values_mut().filter(|b| b.filled && b.canon == k) {
                if generation(w) == b.word.as_ref().and_then(generation) {
                    b.word = Some(w.clone());
                }
            }
        }
        for b in self.bodies.values_mut() {
            Self::fill(b, &self.words, lane);
        }
    }

    /// The body of pool foe `key`, while the server's list is on it or waited for.
    // shortcut: no body window or corpse mark reads it yet in dfo-app; the pool's body draw reads it once it stands.
    #[allow(dead_code)]
    pub fn of(&self, key: u64) -> Option<&Body> {
        self.bodies.get(&key)
    }

    /// `stop`: the socket closed or left the room; no list is that room's any more.
    pub fn stop(&mut self) {
        self.bodies.clear();
        self.words.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_net::gs_hosts::loot::LootHost;
    use serde_json::json;

    #[test]
    fn a_body_is_shut_until_its_word_and_list_meet_and_a_standing_record_lets_it_go() {
        assert!(is_body_key("enc:12") && !is_body_key("enc:") && !is_body_key("loot:1"));
        let mut host = LootHost::new();
        host.welcome(Some(&json!("d")), false);
        let frame = json!({ "t": "loot", "s": [["enc:9", 2, [], "x"]], "l": [{ "k": "enc:9", "g": 2 }] });
        host.apply(&frame, &dfo_wire::gs::room::TrustItems);
        let mut b = Bodies::default();
        b.held(4, &json!(9));
        assert!(!b.fell(5, 0.0, host.lane()), "not held");
        assert!(b.fell(4, 0.0, host.lane()));
        assert!(b.of(4).unwrap().shut);
        b.loot(&frame, host.lane());
        assert!(b.of(4).is_some_and(|b| b.filled && !b.shut));
        b.held(6, &json!(10));
        b.fell(6, 0.0, host.lane());
        b.lives(6, 100.0);
        assert!(b.of(6).is_some(), "within the grace");
        b.lives(6, BODY_LIVES_AFTER_MS);
        assert!(b.of(6).is_none());
    }
}
