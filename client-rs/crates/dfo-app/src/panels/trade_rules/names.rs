//! The catalogue's words the trade rows name things by (pkg-panels-trade): src/systems/professions/profItems.js
//! `materialLabel`/`materialCountLabel` (ported in dfo-trades professions::items) and src/net/recipeLaw.js
//! `RECIPES` names (dfo-rulesd net::recipe_law).

use dfo_trades::professions::items::{material_count_label, material_label};

// CLIENT-DECIDES: survival's food templates (`survivalOn()`) are read off; the market's foods are named as the
// catalogue's plain rows.
const CC_ON: bool = false;

/// profItems.js `materialLabel(key)`: the material's name, else the key.
pub fn material_name(key: &str) -> String {
    material_label(crate::itemart::rules(), key, CC_ON)
}

/// profItems.js `materialCountLabel(key, n)`.
pub fn material_count_name(key: &str, n: f64) -> String {
    material_count_label(crate::itemart::rules(), key, n, CC_ON)
}

/// recipeLaw.js `recipeById(id).name`, else the key.
pub fn recipe_name(id: &str) -> String {
    let v = serde_json::Value::String(id.to_string());
    dfo_rulesd::net::recipe_law::recipe_by_id(Some(&v))
        .and_then(|r| dfo_rulesd::net::recipe_law::s(r, "name"))
        .map_or_else(|| id.to_string(), str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_key_names_itself() {
        assert_eq!(material_name("no-such"), "no-such");
        assert_eq!(recipe_name("no-such"), "no-such");
    }
}
