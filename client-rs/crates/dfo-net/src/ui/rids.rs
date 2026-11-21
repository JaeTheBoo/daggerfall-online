//! The request ids the account books mint and keep (`mintNoticeRid`, `mintMarketRid`, `mintMarksRid`,
//! `mintProfRid`, `mintBrokerRid`): one id a press, kept while the answer has not come so a press asked again
//! carries the same id and the service answers it `repeat` instead of acting twice.

use serde_json::Value;
use std::collections::HashMap;

/// Which book's id: its first letter (`n` notice, `k` market, `m` Marks and seats, `p` professions, `b` Broker).
pub type RidKind = char;

/// A request id: `kind` and fifteen of base 36, each `byte % 36` (every book's mint).
pub fn mint_rid(kind: RidKind, bytes: &[u8; 15]) -> String {
    let mut s = String::with_capacity(16);
    s.push(kind);
    s.extend(bytes.iter().map(|b| char::from_digit(u32::from(b % 36), 36).unwrap_or('0')));
    s
}

/// Whether the book of `kind` keeps an act's id after this answer, for the press asked again:
/// - `n` src/net/noticeBook.js `RETRY`: `offline`, `server`.
/// - `k` src/net/marketBook.js `kept`: `RETRY` (`offline`, `server`, `rate`) and `WAIT` (`no-session`, `auth`).
/// - `p` src/net/profBook.js `keptAnswer`: `RETRY` (`offline`, `server`, `rate`, `maintenance`) and `WAIT` (`no-session`,
///   `auth`, `elsewhere`).
/// - `m` src/net/townSeatBook.js (tribute, fort, gift): any answer not ok with no error, or `offline`, `server`, `timeout`.
/// - `b` and any other: never kept (src/systems/sigil/sigilBroker.js mints a fresh id a sale).
pub fn keeps(kind: RidKind, ok: bool, error: Option<&str>) -> bool {
    let has = |list: &[&str]| error.is_some_and(|e| list.contains(&e));
    match kind {
        'n' => !ok && has(&["offline", "server"]),
        'k' => has(&["offline", "server", "rate", "no-session", "auth"]),
        'p' => has(&["offline", "server", "rate", "maintenance", "no-session", "auth", "elsewhere"]),
        'm' => !ok && (error.is_none() || has(&["offline", "server", "timeout"])),
        _ => false,
    }
}

/// One kept id: the act's words, the id, when it was minted, and the request body kept with it (a market buy's).
#[derive(Debug, Clone)]
struct Kept {
    words: String,
    id: String,
    at: f64,
    body: Option<Value>,
}

/// The ids kept, by the book's key for the act (`pin:<map>`, `buy|<listing>`, the Tribute's one slot ...).
#[derive(Debug, Default)]
pub struct RidKeep {
    kept: HashMap<String, Kept>,
    /// Fixed bytes for tests; None draws from the system's randomness, as crypto.getRandomValues.
    pub fixed: Option<[u8; 15]>,
    /// Tests only: the system's randomness fails.
    #[cfg(test)]
    no_random: bool,
}

impl RidKeep {
    /// The id for the act `key` with `words` (the request's own fields): the kept one while the words are the same,
    /// else a new one, kept (noticeBook `once`, townSeatBook's `tributeAsk`). None when no id can be drawn.
    pub fn once(&mut self, kind: RidKind, key: &str, words: &str) -> Option<String> {
        if let Some(k) = self.kept.get(key).filter(|k| k.words == words) {
            return Some(k.id.clone());
        }
        self.keep(kind, key, words, 0.0, None)
    }

    /// src/net/marketBook.js `idFor(key)`: the kept id while it is younger than `max_ms` at `now` (`MARKET_ID_MS`), else a
    /// new one, kept from `now`.
    pub fn once_within(&mut self, kind: RidKind, key: &str, now: f64, max_ms: f64) -> Option<String> {
        if let Some(k) = self.kept.get(key).filter(|k| now - k.at <= max_ms) {
            return Some(k.id.clone());
        }
        self.keep(kind, key, "", now, None)
    }

    /// A kept act's whole request: the body kept under `key` with its id, asked again as it was (src/net/marketBook.js buy's
    /// `was.body`), else `make(id)` with a new id, kept with it.
    pub fn kept_body(&mut self, kind: RidKind, key: &str, make: impl FnOnce(&str) -> Value) -> Option<Value> {
        if let Some(body) = self.kept.get(key).and_then(|k| k.body.clone()) {
            return Some(body);
        }
        let id = self.fresh(kind)?;
        let body = make(&id);
        self.kept.insert(key.to_string(), Kept { words: String::new(), id, at: 0.0, body: Some(body.clone()) });
        Some(body)
    }

    /// marketBook.js and writBook.js `holdsPiece`: a kept act's request names the piece `provenance` (a listing or a
    /// fulfilment not yet answered).
    pub fn holds_piece(&self, provenance: &str) -> bool {
        self.kept
            .values()
            .any(|k| k.body.as_ref().and_then(|b| b.get("provenance")).and_then(Value::as_str) == Some(provenance))
    }

    /// A fresh id the book does not keep (src/scenes/world.js's patron bid, `mintMarksRid()` a press). None when no id can be
    /// drawn.
    pub fn fresh(&mut self, kind: RidKind) -> Option<String> {
        Some(mint_rid(kind, &self.bytes()?))
    }

    fn keep(&mut self, kind: RidKind, key: &str, words: &str, at: f64, body: Option<Value>) -> Option<String> {
        let id = self.fresh(kind)?;
        self.kept.insert(key.to_string(), Kept { words: words.to_string(), id: id.clone(), at, body });
        Some(id)
    }

    /// The service answered the request that carried `rid` (`ok`, and its `error` if any): the id is spent, unless its
    /// book keeps it for that answer ([`keeps`], the book read off the id's first letter).
    pub fn answered(&mut self, rid: &str, ok: bool, error: Option<&str>) {
        let kind = rid.chars().next().unwrap_or(' ');
        if keeps(kind, ok, error) {
            return;
        }
        self.kept.retain(|_, k| k.id != rid);
    }

    /// The id kept now under `key`.
    pub fn kept(&self, key: &str) -> Option<&str> {
        self.kept.get(key).map(|k| k.id.as_str())
    }

    #[cfg(test)]
    fn no_random(&self) -> bool {
        self.no_random
    }

    #[cfg(not(test))]
    fn no_random(&self) -> bool {
        false
    }

    fn bytes(&self) -> Option<[u8; 15]> {
        if let Some(b) = self.fixed {
            return Some(b);
        }
        let mut b = [0u8; 15];
        if self.no_random() {
            return None;
        }
        // no randomness from the system: no id, so the press asks nothing (the JS's crypto would throw)
        getrandom::fill(&mut b).ok()?;
        Some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_kept_until_answered_and_new_words_mint_anew() {
        assert_eq!(mint_rid('n', &[0, 35, 36, 71, 255, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), "n0z0z3123456789a");
        let mut k = RidKeep::default();
        let a = k.once('m', "tribute", "7:100").unwrap();
        assert_eq!(k.once('m', "tribute", "7:100").unwrap(), a);
        k.answered(&a, false, Some("offline"));
        assert_eq!(k.kept("tribute"), Some(a.as_str()), "an offline answer keeps the id");
        k.answered(&a, false, None);
        assert_eq!(k.kept("tribute"), Some(a.as_str()), "a seat's refusal with no error keeps it too");
        k.answered(&a, true, None);
        assert_eq!(k.kept("tribute"), None);
        let b = k.once('m', "tribute", "7:100").unwrap();
        let c = k.once('m', "tribute", "7:200").unwrap();
        assert_eq!(k.kept("tribute"), Some(c.as_str()));
        assert!(b.starts_with('m') && b.len() == 16);
    }

    #[test]
    fn each_book_keeps_its_own_answers() {
        assert!(
            keeps('k', false, Some("rate")) && keeps('k', false, Some("auth")) && keeps('k', false, Some("no-session"))
        );
        assert!(!keeps('k', false, None) && !keeps('k', false, Some("timeout")) && !keeps('n', false, Some("rate")));
        assert!(keeps('p', false, Some("maintenance")) && keeps('p', false, Some("elsewhere")));
        assert!(keeps('m', false, Some("timeout")) && keeps('m', false, None) && !keeps('m', false, Some("rate")));
        assert!(!keeps('n', false, None) && !keeps('b', false, Some("offline")));
    }

    #[test]
    fn no_randomness_mints_no_id() {
        let mut k = RidKeep { no_random: true, ..RidKeep::default() };
        assert_eq!(k.once('k', "a", ""), None);
        assert_eq!(k.fresh('b'), None);
        assert_eq!(k.kept_body('k', "buy", |_| Value::Null), None);
        assert_eq!(k.kept("a"), None);
    }

    #[test]
    fn a_market_id_runs_out_after_its_time() {
        let mut k = RidKeep::default();
        let a = k.once_within('k', "c|bid", 1000.0, 600_000.0).unwrap();
        assert_eq!(k.once_within('k', "c|bid", 601_000.0, 600_000.0).unwrap(), a);
        assert_ne!(k.once_within('k', "c|bid", 601_001.0, 600_000.0).unwrap(), a);
    }

    #[test]
    fn a_kept_act_holds_the_piece_its_request_names() {
        let mut k = RidKeep { fixed: Some([1; 15]), ..RidKeep::default() };
        assert!(!k.holds_piece("p1"));
        k.kept_body('k', "list|p1", |rid| serde_json::json!({ "rid": rid, "provenance": "p1" }));
        assert!(k.holds_piece("p1") && !k.holds_piece("p2"));
    }
}
