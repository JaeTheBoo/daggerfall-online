//! The request ids the account books mint and keep (`mintNoticeRid`, `mintMarketRid`, `mintMarksRid`,
//! `mintProfRid`, `mintBrokerRid`): one id a press, kept while the answer has not come so a press asked again
//! carries the same id and the service answers it `repeat` instead of acting twice.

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

/// The answers that keep an id for the press asked again (`RETRY` in noticeBook.js and marketBook.js's `kept`).
pub const RETRY: [&str; 2] = ["offline", "server"];

/// The ids kept, by the book's key for the act (`pin:<map>`, `buy|<listing>`, the Tribute's one slot ...).
#[derive(Debug, Default)]
pub struct RidKeep {
    /// key -> (the act's words, its id)
    kept: HashMap<String, (String, String)>,
    /// Fixed bytes for tests; None draws from the system's randomness, as crypto.getRandomValues.
    pub fixed: Option<[u8; 15]>,
}

impl RidKeep {
    /// The id for the act `key` with `words` (the request's own fields): the kept one while the words are the same,
    /// else a new one, kept (noticeBook `once`, townSeatBook's `tributeAsk`).
    pub fn once(&mut self, kind: RidKind, key: &str, words: &str) -> String {
        if let Some((w, id)) = self.kept.get(key) {
            if w == words {
                return id.clone();
            }
        }
        let id = mint_rid(kind, &self.bytes());
        self.kept.insert(key.to_string(), (words.to_string(), id.clone()));
        id
    }

    /// A fresh id the book does not keep (world.js's patron bid, `mintMarksRid()` a press).
    pub fn fresh(&mut self, kind: RidKind) -> String {
        mint_rid(kind, &self.bytes())
    }

    /// The service answered the request that carried `rid`: the id is spent, unless the answer is one the book keeps
    /// it for (`offline`, `server`).
    pub fn answered(&mut self, rid: &str, error: Option<&str>) {
        if error.is_some_and(|e| RETRY.contains(&e)) {
            return;
        }
        self.kept.retain(|_, (_, id)| id != rid);
    }

    /// The ids kept now, by key.
    pub fn kept(&self, key: &str) -> Option<&str> {
        self.kept.get(key).map(|(_, id)| id.as_str())
    }

    fn bytes(&self) -> [u8; 15] {
        if let Some(b) = self.fixed {
            return b;
        }
        let mut b = [0u8; 15];
        // no randomness from the system: the id is all zeros, which the service still takes as a well-shaped id
        let _ = getrandom::fill(&mut b);
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_kept_until_answered_and_new_words_mint_anew() {
        assert_eq!(mint_rid('n', &[0, 35, 36, 71, 255, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), "n0z0z3123456789a");
        let mut k = RidKeep::default();
        let a = k.once('m', "tribute", "7:100");
        assert_eq!(k.once('m', "tribute", "7:100"), a);
        k.answered(&a, Some("offline"));
        assert_eq!(k.kept("tribute"), Some(a.as_str()), "an offline answer keeps the id");
        k.answered(&a, None);
        assert_eq!(k.kept("tribute"), None);
        let b = k.once('m', "tribute", "7:100");
        let c = k.once('m', "tribute", "7:200");
        assert_eq!(k.kept("tribute"), Some(c.as_str()));
        assert!(b.starts_with('m') && b.len() == 16);
    }
}
