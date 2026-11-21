//! Coin a sea fight's prize gave (src/systems/prizeOrigin.js), claimed as the kind `prize`. No server sees the sea
//! fight, so this coin is the page's word. The JS marks the coin's object; here the caller names it by a key.

use serde_json::Value;
use std::collections::HashSet;
use std::hash::Hash;

/// The claim kind of a prize's coin.
pub const PRIZE_COIN_KIND: &str = "prize";

/// The coin stacks a prize handed.
#[derive(Clone, Debug)]
pub struct PrizeBook<K> {
    prizes: HashSet<K>,
}

impl<K> Default for PrizeBook<K> {
    fn default() -> Self {
        PrizeBook { prizes: HashSet::new() }
    }
}

impl<K: Eq + Hash> PrizeBook<K> {
    /// `prizeMarked(items)`: each gold stack among `items` (group `Currency`) marked as a prize's.
    pub fn prize_marked<'a>(&mut self, items: impl IntoIterator<Item = (K, &'a Value)>) {
        for (k, it) in items {
            if it.get("group").and_then(Value::as_str) == Some("Currency") {
                self.prizes.insert(k);
            }
        }
    }
    /// `prizeCoinOf(it)`: the claim kind of coin taken off `it`, or None.
    pub fn prize_coin_of(&self, it: &K) -> Option<&'static str> {
        self.prizes.contains(it).then_some(PRIZE_COIN_KIND)
    }
}
