//! The Firmament, DFO Online's star tree: the sky itself (`tree`), its law (`law`), the tree in force on this page
//! (`live`), what the stars do to a fight and a life (`powers`), and this device's book of the account service's
//! answers (`book`). Each item names the JS function it ports. The account service owns the tree and the purses; the
//! client draws, predicts and asks.

// `!(x > 0)` is the JS's own test: NaN fails it, as it must
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod book;
pub mod law;
pub mod live;
pub mod powers;
pub mod tree;

/// A set of channel values in the order they were first written, as a JS object keeps its string keys: a star's
/// stats, a sky's sums, its capped channels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats(pub Vec<(String, f64)>);

impl Stats {
    /// An empty set.
    pub fn new() -> Self {
        Self(Vec::new())
    }

    /// `stats[key]`, or `None` where the key is absent.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }

    /// `stats[key] ?? 0`.
    pub fn or0(&self, key: &str) -> f64 {
        self.get(key).unwrap_or(0.0)
    }

    /// `stats[key] = v`: in place where the key stands, else at the end.
    pub fn set(&mut self, key: &str, v: f64) {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = v,
            None => self.0.push((key.to_string(), v)),
        }
    }

    /// `stats[key] = (stats[key] ?? 0) + v`.
    pub fn add(&mut self, key: &str, v: f64) {
        let was = self.or0(key);
        self.set(key, was + v);
    }

    /// Whether no channel is set.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The channels in order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> {
        self.0.iter().map(|(k, v)| (k.as_str(), *v))
    }
}

/// An allocation: the birthsign's start (`None` for no sign chosen) and the stars bought.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    /// The start's key, e.g. `wr.start`.
    pub start: Option<String>,
    /// The stars' keys.
    pub keys: Vec<String>,
}

impl Tree {
    /// A tree from a start and keys.
    pub fn new(start: Option<&str>, keys: &[&str]) -> Self {
        Self { start: start.map(str::to_string), keys: keys.iter().map(|k| k.to_string()).collect() }
    }
}
