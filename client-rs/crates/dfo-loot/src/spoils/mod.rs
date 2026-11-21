//! Every world event's spoils with their item pieces: gate, Elite, Super Dungeon, raid, staff event, dragon, ketch,
//! starfall, delve and serpent.
//!
//! Each spoils is rolled from a receipt's seed on mulberry32 (`src/systems/wind/wind.js seededRng`) with the game's own makers: the
//! generator (`Gen`) mints the bases, the ladder (`Ladder`) grades them and runs its passes. `kit` holds the mints the
//! events share (the set pieces, the Gilded pieces, the bosses' cards and gems, the guns, the Starfall Glass).
//! dfo-events holds each event's gold, keys and words; these modules add the pieces.
// `!(x < y)` keeps the JS's NaN behaviour.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod delve;
pub mod dragon;
pub mod elite;
pub mod gate;
pub mod ketch;
pub mod kit;
pub mod raid;
pub mod serpent;
pub mod staff;
pub mod starfall;
pub mod super_dungeon;

use dfo_items::Item;
use dfo_travel::weather::SeededRng;
use serde_json::{Map, Value};

use crate::generate::Gen;
use crate::rarity::affix::RollOpts;
use crate::rarity::Ladder;
use crate::shared::{js, round};
use crate::tables::RANDOM_TREASURE_ICONS;

/// The makers a spoils mints with: the generator (its item rules too) and the ladder.
#[derive(Clone, Copy)]
pub struct Mint<'a> {
    pub gen: &'a Gen,
    pub ladder: &'a Ladder<'a>,
}

/// One graded piece and the tier it glows at.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub item: Item,
    pub tier: String,
}

impl Piece {
    /// A piece glowing at its own `rarity` (a set piece, a Gilded piece, a lord's arm).
    pub fn own(item: Item) -> Self {
        let tier = item.str("rarity").unwrap_or("").to_string();
        Piece { item, tier }
    }
}

/// What one entry of a spoils list carries.
#[derive(Clone, Debug, PartialEq)]
pub enum Loot {
    Item(Item),
    Gold(f64),
}

/// One entry of a spoils list as the floor throws it: an item or gold, its glow and, where the event dresses it, the
/// treasure flat it lies in.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub loot: Loot,
    pub tier: String,
    pub record: Option<i64>,
}

impl Entry {
    /// An item entry.
    pub fn item(item: Item, tier: &str) -> Self {
        Entry { loot: Loot::Item(item), tier: tier.into(), record: None }
    }
    /// A gold entry (always Common).
    pub fn gold(gold: f64) -> Self {
        Entry { loot: Loot::Gold(gold), tier: "common".into(), record: None }
    }
    /// The entry with its treasure flat.
    pub fn at(mut self, record: i64) -> Self {
        self.record = Some(record);
        self
    }
    /// The entry as the JS writes it: `{ kind, item | gold, tier, record? }`.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        match &self.loot {
            Loot::Item(it) => {
                m.insert("kind".into(), "item".into());
                m.insert("item".into(), it.to_value());
            }
            Loot::Gold(g) => {
                m.insert("kind".into(), "gold".into());
                m.insert("gold".into(), js::number(*g));
            }
        }
        m.insert("tier".into(), Value::String(self.tier.clone()));
        if let Some(r) = self.record {
            m.insert("record".into(), Value::from(r));
        }
        Value::Object(m)
    }
}

/// The lists' JSON.
pub fn list_value(list: &[Entry]) -> Value {
    Value::Array(list.iter().map(Entry::to_value).collect())
}

/// `seededRng(seed >>> 0)`: the receipt seed's own dice.
pub fn seeded_rng(seed: f64) -> impl FnMut() -> f64 {
    let mut r = SeededRng::new(js::to_uint32(seed));
    move || r.next_f64()
}

/// `Math.max(1, Math.floor(Number(level) || 1))`: the level a spoils is rolled at.
pub fn level_of(level: f64) -> f64 {
    let n = if level.is_nan() || level == 0.0 { 1.0 } else { level };
    js::max(1.0, n.floor())
}

/// `Math.round(perLevel * lv * (0.8 + 0.4 * rolls()))`: a spoils' gold before any share.
pub fn gold_of(per_level: f64, lv: f64, rolls: &mut dyn FnMut() -> f64) -> f64 {
    round(per_level * lv * (0.8 + 0.4 * rolls()))
}

/// The treasure flats a list is dressed in, off a seed's own stream.
pub struct Flats(SeededRng);

impl Flats {
    /// The flats of a stream seeded already folded to 32 bits (the caller salts it).
    pub fn new(seed: u32) -> Self {
        Flats(SeededRng::new(seed))
    }
    /// The next flat.
    pub fn flat(&mut self) -> i64 {
        let n = RANDOM_TREASURE_ICONS.len();
        RANDOM_TREASURE_ICONS[((self.0.next_f64() * n as f64).floor() as usize).min(n - 1)]
    }
}

impl Mint<'_> {
    /// `graded(item, tier, rolls)`: a piece laddered to its tier and known; a Legendary with no record for its kind
    /// falls to Rare, so the tier is read back off the item.
    pub fn graded(&self, mut item: Item, tier: &str, rolls: &mut dyn FnMut() -> f64) -> Piece {
        self.apply(&mut item, tier, rolls);
        item.set("isIdentified", Value::Bool(true));
        let tier = item.str("rarity").unwrap_or(tier).to_string();
        Piece { item, tier }
    }

    /// `applyRarity(item, tier, rolls)` with the ladder's defaults.
    pub fn apply(&self, item: &mut Item, tier: &str, rolls: &mut dyn FnMut() -> f64) {
        self.ladder.apply_rarity(item, tier, rolls, None, None, None, RollOpts::default());
    }

    /// `mintCondition(setItemFields(item))`.
    pub fn minted(&self, item: &Item) -> Item {
        let mut it = self.gen.set_item_fields(item);
        self.gen.rules.mint_condition(&mut it);
        it
    }

    /// `lastPass(items, rolls)` at the ladder's switch.
    pub fn last_pass(&self, items: &mut [Item], rolls: &mut dyn FnMut() -> f64) {
        self.ladder.last_pass(items, rolls, self.ladder.on);
    }

    /// `socketPass(items)` then `weaponSocketPass(items)`.
    pub fn sockets(&self, items: &mut [Item], rolls: &mut dyn FnMut() -> f64) {
        self.ladder.socket_pass(items, rolls);
        self.ladder.weapon_socket_pass(items, rolls);
    }
}

/// Runs `f` over the pieces' items, in their order.
pub fn over_items<R>(pieces: &mut [Piece], f: impl FnOnce(&mut [Item]) -> R) -> R {
    let mut items: Vec<Item> = pieces.iter_mut().map(|p| std::mem::take(&mut p.item)).collect();
    let out = f(&mut items);
    for (p, it) in pieces.iter_mut().zip(items) {
        p.item = it;
    }
    out
}

/// An item of the given fields.
pub(crate) fn item_of(pairs: &[(&str, Value)]) -> Item {
    let mut m = Map::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), v.clone());
    }
    Item(m)
}

/// A JS number as a field.
pub(crate) fn n(x: f64) -> Value {
    js::number(x)
}
