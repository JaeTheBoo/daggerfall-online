//! Tempering and reforging with Essence (src/net/temperLaw.js): which recipe tempers a piece, what a temper spends and
//! pays, why one is refused, and what a reforge's Essence costs. The service tempers; the page shows these.

use serde_json::Value;

use super::recipe_law::{self as rl, is_integer, recipes, s, MASTERWORK, QUALITY_EFFECTS};

/// The highest quality a temper reaches: Superior (`TEMPER_TOP`).
pub const TEMPER_TOP: i64 = 3;
/// The kinds a temper takes (`TEMPER_KINDS`).
pub const TEMPER_KINDS: [&str; 6] = ["weapon", "plate", "shield", "chain", "leather", "garment"];
/// The tiers law 7 keeps from the crafter (`TEMPER_SHUT`).
pub const TEMPER_SHUT: [&str; 4] = ["legendary", "aetheric", "artifact", "gilded"];
/// The Enchanting rank a Reforge with Essence asks (`REFORGE_RANK`).
pub const REFORGE_RANK: f64 = 50.0;
/// Leather and chain armour materials (src/net/recipeLaw.js `ARMOR_LEATHER`, `ARMOR_CHAIN`).
const ARMOR_LEATHER: f64 = 0.0;
const ARMOR_CHAIN: i64 = 0x0100;

/// `temperableRecipe(r)`.
pub fn temperable_recipe(r: Option<&Value>) -> bool {
    r.and_then(|r| s(r, "kind")).is_some_and(|k| TEMPER_KINDS.contains(&k))
}

/// `pieceQuality(item)`: its own where whole, else Standard (1).
pub fn piece_quality(item: &Value) -> f64 {
    match item.get("quality") {
        Some(q) if is_integer(q) => q.as_f64().unwrap_or(1.0),
        _ => 1.0,
    }
}

fn num_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    dfo_rulesc::js::strict_eq(a, b)
}

/// `temperRecipeOf(item)`: its own recipe, else the one that makes its template in its material.
pub fn temper_recipe_of(item: &Value) -> Option<&'static Value> {
    if item.is_null() {
        return None;
    }
    if let Some(Value::String(_)) = item.get("recipe") {
        return rl::recipe_by_id(item.get("recipe")).filter(|r| temperable_recipe(Some(r)));
    }
    let t = item.get("templateIndex");
    let zero = Value::from(0);
    let m = match item.get("material") {
        None | Some(Value::Null) => &zero,
        Some(v) => v,
    };
    let find = |f: &dyn Fn(&Value) -> bool| recipes().iter().find(|r| f(r));
    let kind = |r: &Value, k: &str| s(r, "kind") == Some(k);
    match item.get("group").and_then(Value::as_str) {
        Some("Weapons") => {
            find(&|r| kind(r, "weapon") && num_eq(r.get("templateIndex"), t) && num_eq(r.get("material"), Some(m)))
        }
        Some("Armor") => {
            let mf = m.as_f64();
            if mf == Some(ARMOR_LEATHER) {
                find(&|r| {
                    kind(r, "leather") && num_eq(r.get("templateIndex"), t) && s(r, "leather") == Some("leather:cured")
                })
            } else if dfo_rulesc::js::to_int32(dfo_rulesc::js::to_number(Some(m))) & 0xff00 == ARMOR_CHAIN as i32 {
                find(&|r| kind(r, "chain") && num_eq(r.get("templateIndex"), t))
            } else {
                find(&|r| {
                    (kind(r, "plate") || kind(r, "shield"))
                        && num_eq(r.get("templateIndex"), t)
                        && num_eq(r.get("material"), Some(m))
                })
            }
        }
        Some("MensClothing" | "WomensClothing") => {
            find(&|r| kind(r, "garment") && num_eq(r.get("templateIndex"), t) && s(r, "cloth") == Some("cloth:linen"))
        }
        _ => None,
    }
}

/// `temperCost(r)`: half the recipe's main input, rounded up, as (key, units).
pub fn temper_cost(r: &Value) -> Option<(String, f64)> {
    let i = r.get("inputs")?.get(0)?;
    Some((s(i, "key")?.to_string(), (i.get("n")?.as_f64()? / 2.0).ceil()))
}

/// `temperXp(r, rank)`: the craft's XP at the recipe's tier.
pub fn temper_xp(r: &Value, rank: f64) -> f64 {
    rl::craft_xp(dfo_rulesc::js::to_number(r.get("tier")), rank)
}

/// `temperFrom(q)`: Crude, Standard or Fine.
pub fn temper_from(q: &Value) -> bool {
    is_integer(q) && q.as_f64().is_some_and(|q| q >= 0.0 && q < TEMPER_TOP as f64)
}

/// `temperRefusal(item)`: 'not', 'sigil', 'rarity', 'masterwork', 'top', or None.
pub fn temper_refusal(item: &Value) -> Option<&'static str> {
    if temper_recipe_of(item).is_none() {
        return Some("not");
    }
    if item.get("sigil").is_some_and(|v| !v.is_null()) {
        return Some("sigil");
    }
    let rarity = item.get("rarity").and_then(Value::as_str);
    if rarity.is_some_and(|r| TEMPER_SHUT.contains(&r)) || dfo_rulesc::js::truthy(item.get("artifact")) {
        return Some("rarity");
    }
    let q = piece_quality(item);
    if q == MASTERWORK as f64 {
        Some("masterwork")
    } else if q >= TEMPER_TOP as f64 {
        Some("top")
    } else {
        None
    }
}

/// `temperStep(q)`: the next quality's condition and weight over its own; None past Superior or off the table.
pub fn temper_step(q: f64) -> Option<(f64, f64)> {
    if !(q >= 0.0) || q.trunc() != q {
        return None;
    }
    let (from, to) = (QUALITY_EFFECTS.get(q as usize)?, QUALITY_EFFECTS.get(q as usize + 1)?);
    Some((to.condition / from.condition, to.weight / from.weight))
}

/// `reforgeEssence(tier, count)`: the tier's first price doubled a reforge taken; None for any other tier or count.
pub fn reforge_essence(tier: Option<&str>, count: &Value) -> Option<f64> {
    let base = match tier {
        Some("magic") => 2.0,
        Some("rare") => 5.0,
        _ => return None,
    };
    let c = count.as_f64().filter(|c| c.trunc() == *c && c.abs() <= 9007199254740991.0)?;
    (0.0..=dfo_loot::rarity::mint::REFORGES_MAX).contains(&c).then(|| base * 2f64.powf(c))
}
