//! The catalog of Iliac Hand (`src/net/iliac/iliacCards.js`) and each card's words in English
//! (`src/systems/iliac/iliacCardWords.js`). The data is the JS's, written to `data/iliac.json`; the realm fixture holds it
//! equal to the JS catalog, so a change there fails a test until the file is copied over.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One effect record of a card's text (`src/net/iliac/iliacHand.js` header, THE EFFECT LANGUAGE).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fx {
    /// When: `reveal`, `ongoing` or `end`.
    pub on: String,
    /// What: one of `ILIAC_VERBS`.
    #[serde(rename = "do")]
    pub verb: String,
    /// To whom: one of `ILIAC_TARGETS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// How much (`fx.n ?? 1` where it is read).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<f64>,
    /// A tag filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// A cost filter `[lo, hi]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<Vec<f64>>,
    /// `weakest` or `strongest`: one card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<String>,
    /// The card a summon makes or a transform turns into.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<String>,
    /// A discount's card kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

impl Fx {
    /// `fx.n ?? 1`.
    pub fn n_or_1(&self) -> f64 {
        self.n.unwrap_or(1.0)
    }
}

/// A card or a holding (`src/net/iliac/iliacCards.js`, A CARD).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    /// The catalog id.
    pub id: String,
    /// Daggerfall's own name.
    pub name: String,
    /// `unit`, `spell`, `prince` or `location`.
    pub kind: String,
    /// Its magicka cost.
    pub cost: i64,
    /// Its power (0 for a spell or a holding).
    pub power: i64,
    /// One of `ILIAC_TIERS`.
    pub tier: String,
    /// Its tags, from `ILIAC_TAGS`.
    pub tags: Vec<String>,
    /// The picture the face painter draws.
    pub emblem: String,
    /// Its text as effect records.
    pub fx: Vec<Fx>,
}

/// The catalog as the JS exports it.
#[derive(Debug, Deserialize)]
pub struct Catalog {
    /// `ILIAC_TIERS`.
    pub tiers: Vec<String>,
    /// `ILIAC_TAGS`.
    pub tags: Vec<String>,
    /// `CARD_EMBLEMS`.
    pub emblems: Vec<String>,
    /// `ILIAC_CARDS`.
    pub cards: Vec<Card>,
    /// `ILIAC_LOCATIONS`.
    pub locations: Vec<Card>,
    /// `STARTER_DECK`.
    pub starter: Vec<String>,
    /// `src/systems/iliac/iliacCardWords.js` WORDS in English: `id -> [rules, flavor]`, in the catalog's order.
    pub words: serde_json::Map<String, Value>,
}

/// The catalog, read once.
pub fn catalog() -> &'static Catalog {
    static CAT: OnceLock<Catalog> = OnceLock::new();
    CAT.get_or_init(|| serde_json::from_str(include_str!("../../data/iliac.json")).expect("data/iliac.json"))
}

/// `src/net/iliac/iliacCards.js ILIAC_TIERS`.
pub fn iliac_tiers() -> &'static [String] {
    &catalog().tiers
}

/// `src/net/iliac/iliacCards.js ILIAC_TAGS`.
pub fn iliac_tags() -> &'static [String] {
    &catalog().tags
}

/// `src/net/iliac/iliacCards.js CARD_EMBLEMS`.
pub fn card_emblems() -> &'static [String] {
    &catalog().emblems
}

/// `src/net/iliac/iliacCards.js ILIAC_CARDS`.
pub fn iliac_cards() -> &'static [Card] {
    &catalog().cards
}

/// `src/net/iliac/iliacCards.js ILIAC_LOCATIONS`.
pub fn iliac_locations() -> &'static [Card] {
    &catalog().locations
}

/// `src/net/iliac/iliacCards.js STARTER_DECK`.
pub fn starter_deck() -> &'static [String] {
    &catalog().starter
}

/// `src/net/iliac/iliacCards.js cardById`: the card or holding an id names.
pub fn card_by_id(id: &str) -> Option<&'static Card> {
    let c = catalog();
    c.cards.iter().chain(&c.locations).find(|x| x.id == id)
}

/// `cardById` on a loose value: only a string names a card.
pub fn card_by_value(v: Option<&Value>) -> Option<&'static Card> {
    v.and_then(Value::as_str).and_then(card_by_id)
}

/// The rank of a tier in `ILIAC_TIERS` (`indexOf`, -1 for none).
pub fn tier_rank(tier: &str) -> i64 {
    iliac_tiers().iter().position(|t| t == tier).map_or(-1, |i| i as i64)
}

/// `src/systems/iliac/iliacCardWords.js CARD_WORD_IDS`.
pub fn card_word_ids() -> Vec<&'static str> {
    catalog().words.keys().map(String::as_str).collect()
}

fn word(card: &Value, i: usize) -> String {
    card.get("id")
        .and_then(Value::as_str)
        .and_then(|id| catalog().words.get(id))
        .and_then(|w| w.get(i))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// `src/systems/iliac/iliacCardWords.js cardRules`: a card's rules in English, `''` for a card the set does not hold.
pub fn card_rules(card: &Value) -> String {
    word(card, 0)
}

/// `src/systems/iliac/iliacCardWords.js cardFlavor`: a card's flavor in English, `''` for a card the set does not hold.
pub fn card_flavor(card: &Value) -> String {
    word(card, 1)
}
