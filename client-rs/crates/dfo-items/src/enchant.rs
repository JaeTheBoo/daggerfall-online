//! The item maker's catalogue as the item law reads it (`src/systems/enchantmentCatalogue.js`, `src/systems/enchanting.js`):
//! what a row costs, a bound soul's forced rows, the window's flags and exclusions, and the power a piece holds.

use serde_json::Value;

use crate::item::Item;
use crate::js;
use crate::lawdata::{JewelRecipe, LawData};
use crate::rri::ClassKind;
use crate::ItemRules;

/// `enchantmentCost(type, param)`: the catalogue's cost of a row at a param, or `None` for a param it never mints.
pub fn enchantment_cost(key: &str, param: Option<&Value>) -> Option<f64> {
    let row = LawData::get().enchant_costs.get(key)?;
    let p = match param {
        Some(p) => p.as_f64(),
        None => Some(default_param(key)),
    };
    let int = |p: f64| p.is_finite() && p.fract() == 0.0;
    if let Some(costs) = &row.costs {
        let p = p.filter(|&p| int(p) && p >= 0.0)?;
        return costs
            .get(p as usize)
            .copied()
            .filter(|_| p < costs.len() as f64);
    }
    if let Some(spells) = &row.spells {
        return spells
            .iter()
            .find(|(id, _)| Some(*id) == p)
            .map(|(_, c)| *c);
    }
    if let Some(domain) = row.domain {
        return p
            .filter(|&p| int(p) && p >= 0.0 && p < domain)
            .and(row.cost);
    }
    (p == Some(-1.0)).then_some(row.cost).flatten()
}

/// `defaultParam(type)`: the first param a row mints.
fn default_param(key: &str) -> f64 {
    match LawData::get().enchant_costs.get(key) {
        Some(r) if r.costs.is_some() || r.domain.is_some() => 0.0,
        Some(r) => r
            .spells
            .as_ref()
            .and_then(|s| s.first())
            .map_or(-1.0, |(id, _)| *id),
        None => f64::NAN,
    }
}

/// `forcedEnchantments('SoulBound', soul)`: a bound soul's forced rows the catalogue costs, as `key:param`.
pub fn soul_forced(soul: f64) -> Option<Vec<String>> {
    let set = LawData::get()
        .soul_forced
        .get(&js::number_to_string(soul))?;
    Some(
        set.iter()
            .filter(|c| enchantment_cost(&c.kind, Some(&js::number(c.param))).is_some())
            .map(|c| format!("{}:{}", c.kind, js::number_to_string(c.param)))
            .collect(),
    )
}

/// `hasItemMakerFlag(type, flag)`.
pub fn has_maker_flag(key: &str, flag: &str) -> bool {
    let d = LawData::get();
    let f = d.maker_flags.get(flag).copied().unwrap_or(0);
    d.maker_effect_flags.get(key).copied().unwrap_or(0) & f != 0
}

/// `craftedJewelRecipe(item)`: a crafted piece of jewellery's recipe - the service's provenance, a jeweller's record of
/// the very template it is.
pub fn crafted_jewel_recipe(item: &Item) -> Option<&'static JewelRecipe> {
    let prov = item.get("provenance").filter(|v| !v.is_null());
    let prov_ok = match prov {
        None => false,
        p => js::is_hex16(p),
    };
    if !item.in_group("Jewellery") || !prov_ok {
        return None;
    }
    let id = item.str("recipe")?;
    LawData::get()
        .jewel_recipes
        .iter()
        .find(|r| r.id == id)
        .filter(|r| item.get("templateIndex").and_then(Value::as_f64) == Some(r.template_index))
}

/// `property[key] ?? 0` of a material multiplier table, the key read as a property key.
fn mult(table: &std::collections::HashMap<String, f64>, v: Option<&Value>) -> f64 {
    table.get(&js::template_string(v)).copied().unwrap_or(0.0)
}

impl ItemRules {
    /// `craftedJewelPoints(item)`: a crafted jewel's own points, never past what its recipe and hand mint.
    fn crafted_jewel_points(&self, item: &Item) -> Option<f64> {
        let r = crafted_jewel_recipe(item)?;
        let ep = item.num("enchantmentPoints")?;
        if !(ep.is_finite()
            && ep.fract() == 0.0
            && ep.abs() <= 9_007_199_254_740_991.0
            && ep >= 0.0)
        {
            return None;
        }
        let tpl = self
            .book
            .by_index(r.template_index)
            .and_then(|t| t.enchantment_points)
            .unwrap_or(0.0);
        let d = LawData::get();
        let hand = item.get("hand").and_then(Value::as_f64);
        let pct = if hand == Some(d.jewel_hands[0]) {
            r.pct[1]
        } else if hand == Some(d.jewel_hands[1]) {
            r.pct[2]
        } else {
            r.pct[0]
        };
        let tpl = if tpl.is_nan() { 0.0 } else { tpl.max(0.0) };
        Some(ep.min((tpl * (100.0 + pct) / 100.0).floor()))
    }

    /// `itemEnchantmentPower(item, lawTemplate)`: the base points (a crafted jewel's own, else its template's) and the
    /// make's share - a Roleplay & Realism armour class's by its own make while its module is on.
    pub fn item_enchantment_power(&self, item: &Item) -> f64 {
        let d = LawData::get();
        let t = item
            .get("templateIndex")
            .and_then(Value::as_f64)
            .filter(|t| t.fract() == 0.0);
        let base = self
            .crafted_jewel_points(item)
            .or_else(|| self.book.law(t).and_then(|r| r.enchantment_points))
            .unwrap_or(0.0);
        let material = item.get("material");
        let m = match self.rri.class(item.template_index()).map(|c| c.kind) {
            Some(ClassKind::Chain | ClassKind::Light) => {
                let raw = match material {
                    None | Some(Value::Null) => Some(Value::from(0)),
                    v => v.cloned(),
                };
                mult(&d.armor_enchant_mult, raw.as_ref())
            }
            _ if item.in_group("Weapons") => mult(&d.weapon_enchant_mult, material),
            _ if item.in_group("Armor") => mult(&d.armor_enchant_mult, material),
            _ => 0.0,
        };
        base + (base * m).floor()
    }
}
