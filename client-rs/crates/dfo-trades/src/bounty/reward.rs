//! The purse's words and a bounty in the quest log (`src/systems/bounty/bountyReward.js`, `src/systems/bounty/bountyJournal.js`).
//!
//! CLIENT-DECIDES: `mintBountyItem` (src/systems/bounty/bountyReward.js:29) rolls the piece on the page where no home holds the rules;
//! it is not ported here (no loot generator in Rust): the home's `spoil` answer carries the piece, and the server
//! should be the only one that mints it.

use dfo_items::{rarity::rarity_of, Item};
use serde::Serialize;
use serde_json::Value;

use super::js;

/// The quest-log id prefix a bounty wears.
pub const BOUNTY_QUEST_PREFIX: &str = "bounty:";

/// `isBountyQuestId(id)`.
pub fn is_bounty_quest_id(id: &Value) -> bool {
    id.as_str().is_some_and(|s| s.starts_with(BOUNTY_QUEST_PREFIX))
}

/// The bounty's own id under its quest-log id.
pub fn bare_bounty_id(id: &str) -> &str {
    id.strip_prefix(BOUNTY_QUEST_PREFIX).unwrap_or(id)
}

fn word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `bountyItemName(item)`: "an Iron Longsword", "a pair of Elven Boots".
pub fn bounty_item_name(name: Option<&str>) -> String {
    let n = name.unwrap_or("trinket").trim();
    for w in ["Boots", "Greaves", "Gauntlets"] {
        if let Some(head) = n.strip_suffix(w) {
            if !head.chars().next_back().is_some_and(word_char) {
                return format!("a pair of {n}");
            }
        }
    }
    let an = n.chars().next().is_some_and(|c| "aeiouAEIOU".contains(c));
    format!("{} {n}", if an { "an" } else { "a" })
}

/// src/systems/loot/lootRarity.js `RARITIES`: each tier's label and colour.
pub const RARITIES: [(&str, &str, &str); 7] = [
    ("common", "Common", "#e9e4d9"),
    ("magic", "Magic", "#6f9ee8"),
    ("rare", "Rare", "#e4c34f"),
    ("legendary", "Legendary", "#e07a2e"),
    ("aetheric", "Aetheric", "#bfe8ff"),
    ("artifact", "Artifact", "#b57bee"),
    ("gilded", "Gilded", "#ff3b4a"),
];

/// The notice's reward rows (`bountyRewardRows`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RewardRows {
    pub gold: String,
    pub item: String,
    pub tier: String,
    pub colour: String,
    pub condition: String,
}

/// `bountyRewardRows(gold, item)`: the gold, and the piece with its tier's word and colour and its condition.
pub fn bounty_reward_rows(gold: f64, item: &Value) -> RewardRows {
    let tier = Item::from_value(item).map_or_else(|| "common".to_string(), |i| rarity_of(&i));
    let r = RARITIES.iter().find(|r| r.0 == tier).unwrap_or(&RARITIES[0]);
    let n = |k: &str| match item.get(k) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => js::number_of_str(s),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        _ => 0.0,
    };
    let or0 = |x: f64| if x.is_nan() { 0.0 } else { x };
    let max = or0(n("maxCondition"));
    let condition = if max > 0.0 {
        format!("{}% condition", js::num_str(js::round(100.0 * or0(n("currentCondition")) / max)))
    } else {
        String::new()
    };
    let name = match item.get("name") {
        None | Some(Value::Null) => String::new(),
        v => js::string_of(v),
    };
    RewardRows {
        gold: format!("{} gold pieces", js::num_str(gold)),
        item: name.trim().into(),
        tier: if tier == "common" { "Common".into() } else { r.1.into() },
        colour: r.2.into(),
        condition,
    }
}
