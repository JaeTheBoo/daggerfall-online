//! `src/systems/acquireWatch.js`: which arrivals in a pack raise the find banner. Each tiered piece is marked
//! `acquired` the first frame it is seen; a frame that is not a priming one (a new character, new items list, or
//! chargen not done) announces the newly marked pieces of Rare or better. Iliac cards are counted by card, so a card
//! moved between lists or stacked is not news. The banner's tiers themselves are `dfo-ui-social::loot_banner`'s.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

/// `ACQUIRED_FIELD`.
pub const ACQUIRED_FIELD: &str = "acquired";
/// The tiers by rank (`src/systems/loot/lootRarity.js` RARITIES).
pub const RARITY_RANKS: [&str; 7] = ["common", "magic", "rare", "legendary", "aetheric", "artifact", "gilded"];
const TIERED_GROUPS: [&str; 5] = ["Weapons", "Armor", "Jewellery", "MensClothing", "WomensClothing"];

/// `tierRank(tier)`: -1 for none.
pub fn tier_rank(tier: Option<&str>) -> i64 {
    tier.and_then(|t| RARITY_RANKS.iter().position(|r| *r == t)).map_or(-1, |i| i as i64)
}
/// `tierAnnounces(tier)`: Rare or better.
pub fn tier_announces(tier: Option<&str>) -> bool {
    tier_rank(tier) >= 2
}
/// `tierIsBig(tier)`: Aetheric or better.
pub fn tier_is_big(tier: Option<&str>) -> bool {
    tier_rank(tier) >= 4
}

/// What the watch asks of the item rules.
pub trait ItemRules {
    /// `src/systems/iliac/iliacItems.js` isIliacCard.
    fn is_card(&self, item: &Value) -> bool;
    /// `src/systems/item/itemTemplates.js` isAmmunition.
    fn is_ammunition(&self, item: &Value) -> bool;
    /// `acquiredTier(item)`: a card's tier from its card, else `rarityAttr` (None for common).
    fn tier(&self, item: &Value) -> Option<String>;
}

/// `markable(item)`.
pub fn markable(item: &Value, rules: &dyn ItemRules) -> bool {
    if !item.is_object() {
        return false;
    }
    if rules.is_card(item) || item.get("artifact") == Some(&Value::Bool(true)) {
        return true;
    }
    let g = item.get("group").and_then(Value::as_str).unwrap_or("");
    TIERED_GROUPS.contains(&g) && !(g == "Weapons" && rules.is_ammunition(item))
}

/// `isAcquired(item)`.
pub fn is_acquired(item: &Value) -> bool {
    item.get(ACQUIRED_FIELD) == Some(&Value::Bool(true))
}

fn count_of(item: &Value) -> f64 {
    crate::js::int_of(item.get("stackCount")).filter(|n| *n > 0.0).unwrap_or(1.0)
}

/// One find to announce: which list and place the item is at, how many, its tier.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrival {
    pub list: usize,
    pub index: usize,
    pub count: f64,
    pub tier: String,
}

/// A held piece: the host's handle for one item object (the JS keys its sets by the object).
pub type ItemKey = u64;

/// `createAcquireWatch()`.
#[derive(Debug, Clone, Default)]
pub struct AcquireWatch {
    last: Option<(u64, u64, bool)>,
    totals: HashMap<String, f64>,
    held: HashSet<ItemKey>,
    never: HashSet<ItemKey>,
}

impl AcquireWatch {
    /// `observe(entity)`: `entity_key` and `items_key` name the entity and its `items` array (a new one primes);
    /// `lists` are its items, wagon items and bag items, each piece with its handle.
    pub fn observe(
        &mut self,
        entity_key: u64,
        items_key: u64,
        chargen_done: bool,
        lists: &mut [Vec<(ItemKey, &mut Value)>],
        rules: &dyn ItemRules,
    ) -> Vec<Arrival> {
        let prime = self.last != Some((entity_key, items_key, true)) || !chargen_done;
        self.last = Some((entity_key, items_key, chargen_done));
        let mut arrivals = Vec::new();
        let mut now_totals: Vec<(String, f64)> = Vec::new();
        let mut moved_in: HashMap<String, f64> = HashMap::new();
        let mut face: HashMap<String, (usize, usize)> = HashMap::new();
        let mut now_held = HashSet::new();
        for (li, list) in lists.iter_mut().enumerate() {
            for (ii, (key, item)) in list.iter_mut().enumerate() {
                if !item.is_object() || self.never.contains(key) {
                    continue;
                }
                if !markable(item, rules) {
                    self.never.insert(*key);
                    continue;
                }
                if rules.is_card(item) {
                    let id = item.get("card").and_then(Value::as_str).unwrap_or("").to_string();
                    let n = count_of(item);
                    match now_totals.iter_mut().find(|(k, _)| *k == id) {
                        Some(t) => t.1 += n,
                        None => now_totals.push((id.clone(), n)),
                    }
                    if !self.held.contains(key) && is_acquired(item) {
                        *moved_in.entry(id.clone()).or_default() += n;
                    }
                    if !face.contains_key(&id) || !is_acquired(item) {
                        face.insert(id, (li, ii));
                    }
                    now_held.insert(*key);
                    item[ACQUIRED_FIELD] = Value::Bool(true);
                    continue;
                }
                if is_acquired(item) {
                    continue;
                }
                item[ACQUIRED_FIELD] = Value::Bool(true);
                if prime {
                    continue;
                }
                let tier = rules.tier(item);
                if tier_announces(tier.as_deref()) {
                    arrivals.push(Arrival {
                        list: li,
                        index: ii,
                        count: count_of(item),
                        tier: tier.unwrap_or_default(),
                    });
                }
            }
        }
        if !prime {
            for (id, total) in &now_totals {
                let rose =
                    total - self.totals.get(id).copied().unwrap_or(0.0) - moved_in.get(id).copied().unwrap_or(0.0);
                if rose <= 0.0 {
                    continue;
                }
                let Some(&(li, ii)) = face.get(id) else { continue };
                let tier = rules.tier(lists[li][ii].1);
                if tier_announces(tier.as_deref()) {
                    arrivals.push(Arrival { list: li, index: ii, count: rose, tier: tier.unwrap_or_default() });
                }
            }
        }
        self.totals = now_totals.into_iter().collect();
        self.held = now_held;
        arrivals
    }
    /// `reset()`: the next observe primes. The pieces never to watch stay known.
    pub fn reset(&mut self) {
        self.last = None;
        self.totals.clear();
        self.held.clear();
    }
}
