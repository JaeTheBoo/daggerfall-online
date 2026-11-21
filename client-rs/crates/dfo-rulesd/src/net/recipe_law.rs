//! The recipes' table and the recipe rules the temper, master and product laws read (src/net/recipeLaw.js). The table is
//! `recipes.json`, RECIPES as the JS writes it (`conformance/rulesd/net_recipes.mjs` holds the two equal); a recipe is
//! read as the JS reads it, a loose JSON object. The rest of src/net/recipeLaw.js (the acts, the dishes, the jeweller's points)
//! is ported by dfo-sysa, dfo-magic and dfo-trades; craftXp is dfo-magic's.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;

pub use dfo_magic::alchemy::craft_xp;

/// The highest quality, a Masterwork (`MASTERWORK`).
pub const MASTERWORK: i64 = 4;
/// The longest maker's name a record carries (`MAKER_MAX`).
pub const MAKER_MAX: usize = 32;
/// DFU's ten clothing dyes a garment may be sewn in (`GARMENT_DYES`).
pub const GARMENT_DYES: [i64; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
/// The jeweller's hands a jewel's record may carry (`JEWEL_HAND_GOLDSMITH`, `JEWEL_HAND_GEMCUTTER`).
pub const JEWEL_HAND_GOLDSMITH: f64 = 1.0;
pub const JEWEL_HAND_GEMCUTTER: f64 = 2.0;
/// Silver, the first of the jeweller's metals (`JEWEL_METALS[0].key`).
const SILVER: &str = "metal:silver";

/// One quality's effect on a made piece (`QUALITY_EFFECTS`): its condition and weight shares, and the tier it mints at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QualityEffect {
    pub condition: f64,
    pub weight: f64,
    pub rarity: Option<&'static str>,
}
/// `QUALITY_EFFECTS`, Crude to Masterwork.
pub const QUALITY_EFFECTS: [QualityEffect; 5] = [
    QualityEffect { condition: 0.75, weight: 1.0, rarity: None },
    QualityEffect { condition: 1.0, weight: 1.0, rarity: None },
    QualityEffect { condition: 1.15, weight: 0.95, rarity: None },
    QualityEffect { condition: 1.3, weight: 0.9, rarity: Some("magic") },
    QualityEffect { condition: 1.3, weight: 0.9, rarity: Some("rare") },
];

struct Table {
    list: Vec<Value>,
    by_id: HashMap<String, usize>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let list: Vec<Value> = serde_json::from_str(include_str!("recipes.json")).unwrap_or_default();
        let mut by_id = HashMap::new();
        for (i, r) in list.iter().enumerate() {
            if let Some(id) = r.get("id").and_then(Value::as_str) {
                by_id.entry(id.to_string()).or_insert(i);
            }
        }
        Table { list, by_id }
    })
}

/// `RECIPES`: every recipe, in the JS's order.
pub fn recipes() -> &'static [Value] {
    &table().list
}

/// `recipeById(id)`: None for an id no recipe has, or one that is not a string.
pub fn recipe_by_id(id: Option<&Value>) -> Option<&'static Value> {
    let t = table();
    id?.as_str().and_then(|s| t.by_id.get(s)).map(|&i| &t.list[i])
}

/// A recipe's string field.
pub fn s<'a>(r: &'a Value, k: &str) -> Option<&'a str> {
    r.get(k).and_then(Value::as_str)
}

/// `takesQuality(r)`: every piece but a kit, arrows, a siege work and a dish.
pub fn takes_quality(r: &Value) -> bool {
    !matches!(s(r, "kind"), Some("kit" | "arrows" | "siege" | "dish"))
}

/// `rollsQuality(r)`: every piece that takes a quality, and a Repair Kit.
pub fn rolls_quality(r: &Value) -> bool {
    takes_quality(r) || s(r, "kind") == Some("kit")
}

/// A JS integer (`Number.isInteger`).
pub fn is_integer(v: &Value) -> bool {
    v.as_f64().is_some_and(|x| x.is_finite() && x.trunc() == x)
}

/// `dyeOk(r, dye)`: none asked, or one of the ten on a garment that takes a dye.
pub fn dye_ok(r: Option<&Value>, dye: Option<&Value>) -> bool {
    let Some(dye) = dye.filter(|d| !d.is_null()) else { return true };
    let Some(r) = r else { return false };
    s(r, "kind") == Some("garment")
        && r.get("dyes") == Some(&Value::Bool(true))
        && is_integer(dye)
        && GARMENT_DYES.iter().any(|&d| dye.as_f64() == Some(d as f64))
}

/// `jewelHandOk(r, f)`: a Goldsmith's on a Silver piece, a Gemcutter's on a gemmed one.
pub fn jewel_hand_ok(r: &Value, f: Option<&Value>) -> bool {
    let f = f.and_then(Value::as_f64);
    let gem = dfo_rulesc::js::truthy(r.get("gem"));
    s(r, "kind") == Some("jewel")
        && ((f == Some(JEWEL_HAND_GOLDSMITH) && s(r, "metal") == Some(SILVER))
            || (f == Some(JEWEL_HAND_GEMCUTTER) && gem))
}
