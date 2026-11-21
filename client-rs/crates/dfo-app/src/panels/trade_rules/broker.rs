//! The Sigil Broker's day's stock (src/systems/sigil/sigilBroker.js brokerStock, setArmour, setWeapon): six wares
//! the same for every player that day, minted off the day's seed with the loot crate's mint (dfo-loot's `Gen`,
//! `Ladder::apply_rarity`, `mint_aetheric`). The shown piece only: a sale mints again on its own side.

use dfo_items::{Item, ItemRules, Rri};
use dfo_loot::generate::Gen;
use dfo_loot::rarity::affix::RollOpts;
use dfo_loot::rarity::Ladder;
use dfo_loot::spoils::kit::{mint_aetheric, SpoilsData};
use dfo_loot::spoils::{seeded_rng, Mint};
use dfo_tail::sigil::broker::{BROKER_ARMOR_PLACES, BROKER_LEGENDARY_IN, BROKER_SHIELDS, BROKER_WEAPONS};
use serde_json::{json, Value};

/// sigilBroker.js BROKER_SALT ("SIGL").
const BROKER_SALT: f64 = 1_397_311_308.0;
/// BROKER_ARMOR_MATERIALS (armorMaterials.js ARMOR_MATERIAL Dwarven..Daedric).
const ARMOR_MATERIALS: [f64; 6] = [516.0, 517.0, 518.0, 519.0, 520.0, 521.0];
/// BROKER_WEAPON_MATERIALS (weapons.js WEAPON_MATERIALS Dwarven..Daedric).
const WEAPON_MATERIALS: [f64; 6] = [4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
/// sigil.js SIGIL_BANDS.rare.
const RARE_BAND: (f64, f64) = (4.0, 8.0);
/// BROKER_PRICES: rare, legendary, weapon, regalia.
const PRICES: (f64, f64, f64, f64) = (4.0, 6.0, 6.0, 12.0);

/// One ware: `{ id, day, slot, kind, set, price, item }`.
#[derive(Debug, Clone, PartialEq)]
pub struct Ware {
    pub id: String,
    pub day: f64,
    pub slot: usize,
    pub kind: &'static str,
    pub set: String,
    pub price: f64,
    pub item: Item,
}

impl Ware {
    /// The offer as brokerOfferState reads it.
    pub fn offer(&self) -> Value {
        json!({ "id": self.id, "day": self.day, "price": self.price })
    }
}

fn pick<T: Copy>(list: &[T], rolls: &mut dyn FnMut() -> f64) -> T {
    list[((rolls() * list.len() as f64).floor() as usize).min(list.len() - 1)]
}

/// sigilSets.js WORLD_SET_IDS: the sets not the Aetheric's, in order.
pub fn world_set_ids() -> Vec<String> {
    dfo_items::sigils::SigilData::get().sets.iter().filter(|s| !s.aetheric).map(|s| s.id.clone()).collect()
}

/// sigilBroker.js brokerStock(day).
pub fn broker_stock(day: f64) -> Vec<Ware> {
    let d = day.trunc();
    let seed = dfo_events::gate::law::gate_hash(&[(d as i64 as u32) as f64, BROKER_SALT]);
    let mut rolls = seeded_rng(seed as f64);
    let rules = ItemRules::new(Rri::default());
    let gen = Gen::new(rules.clone());
    let ladder = Ladder::new(&rules);
    let m = Mint { gen: &gen, ladder: &ladder };
    let mut out: Vec<Ware> = Vec::new();
    let mut offer = |kind: &'static str, set: &str, price: f64, mut item: Item| {
        // SS4/SS5: every ware is bound and carries its price
        item.set("bound", Value::Bool(true));
        item.set("stonesPaid", json!(price));
        let slot = out.len();
        out.push(Ware { id: format!("{d}:{slot}"), day: d, slot, kind, set: set.to_string(), price, item });
    };
    let sets = world_set_ids();
    for set in &sets {
        // setArmour
        let place = pick(&BROKER_ARMOR_PLACES, &mut rolls);
        let ti = match place {
            Some(t) => t,
            None => pick(&BROKER_SHIELDS, &mut rolls),
        };
        let mat = pick(&ARMOR_MATERIALS, &mut rolls);
        let mut item = Item::new("Armor", ti);
        item.set("material", json!(mat));
        item.set("flags", json!(0));
        let mut item = m.minted(&item);
        let base: Vec<_> = ladder.legendaries_for(&item);
        let legendary = rolls() * BROKER_LEGENDARY_IN < 1.0 && !base.is_empty();
        let tier = if legendary { "legendary" } else { "rare" };
        ladder.apply_rarity(
            &mut item,
            tier,
            &mut rolls,
            legendary.then_some(&base[..]),
            None,
            None,
            RollOpts::default(),
        );
        item.set("isIdentified", Value::Bool(true));
        item.set("sigil", json!({ "set": set, "party": 1, "xp": 0 }));
        offer("armour", set, if legendary { PRICES.1 } else { PRICES.0 }, item);
    }
    if !sets.is_empty() {
        let wset = sets[((rolls() * sets.len() as f64).floor() as usize).min(sets.len() - 1)].clone();
        // setWeapon
        let ti = pick(&BROKER_WEAPONS, &mut rolls);
        let mat = pick(&WEAPON_MATERIALS, &mut rolls);
        let mut item = gen.create_weapon(ti, mat, &mut rolls);
        ladder.apply_rarity(&mut item, "rare", &mut rolls, None, None, None, RollOpts::default());
        item.set("isIdentified", Value::Bool(true));
        let power = RARE_BAND.0 + (rolls() * (RARE_BAND.1 + 1.0 - RARE_BAND.0)).floor();
        item.set("sigil", json!({ "power": power, "set": wset, "party": 1, "xp": 0 }));
        offer("weapon", &wset, PRICES.2, item);
    }
    let regalia = &SpoilsData::get().regalia;
    if !regalia.is_empty() {
        let r = &regalia[((rolls() * regalia.len() as f64).floor() as usize).min(regalia.len() - 1)];
        offer("regalia", "ruhn", PRICES.3, mint_aetheric(m, r, 1.0));
    }
    out
}

/// The day's stock, minted once a day (the stock is the day's alone).
pub fn stock_of_day(day: f64) -> Vec<Ware> {
    static KEPT: std::sync::Mutex<Option<(f64, Vec<Ware>)>> = std::sync::Mutex::new(None);
    let mut k = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if k.as_ref().map(|(d, _)| *d) != Some(day) {
        *k = Some((day, broker_stock(day)));
    }
    k.as_ref().map(|(_, w)| w.clone()).unwrap_or_default()
}

/// brokerWindow.js offer card's set line: "Dagon's Set - Legendary".
pub fn set_line(w: &Ware) -> String {
    let set = dfo_items::sigils::set_by_id(&w.set).map_or_else(|| w.set.clone(), |s| s.name.clone());
    let tier = match w.item.get("rarity").and_then(Value::as_str) {
        Some("legendary") => "Legendary",
        Some("aetheric") => "Aetheric",
        _ => "Rare",
    };
    format!("{set} - {tier}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_days_stock_is_the_same_each_call_and_bound() {
        let a = broker_stock(20_000.0);
        let b = broker_stock(20_000.0);
        assert_eq!(a, b);
        assert_eq!(a.len(), world_set_ids().len() + 2);
        assert!(a.iter().all(|w| w.item.get("name").and_then(Value::as_str).is_some_and(|n| !n.is_empty())), "{a:?}");
        assert!(a.iter().all(|w| w.item.get("bound") == Some(&Value::Bool(true))));
        assert_eq!(a[0].id, "20000:0");
        assert!(a.iter().any(|w| w.kind == "weapon"));
    }
}
