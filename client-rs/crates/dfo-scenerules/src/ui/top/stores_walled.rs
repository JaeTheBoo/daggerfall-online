//! The Stores' walled units (`src/ui/storesWalled.js`): which materials a listing in a currency, or the guild's
//! Stores, may not take, said.

use dfo_actors::poi::text::format_number;
use serde_json::{json, Value};

use crate::js::{t, to_int32, to_number, truthy};

/// `WALLED_SAID`: the most materials said by name.
pub const WALLED_SAID: usize = 8;

/// `walledUnits(s, currency)`: a material's units a listing in `currency` may not take (the other currency's bought
/// units and the loose ones, `src/net/bagLaw.js LOOSE_ORIGIN`).
pub fn walled_units(s: &Value, currency: &str) -> f64 {
    if !truthy(Some(s)) {
        return 0.0;
    }
    // `x | 0`: ToNumber (a string read as JS reads it), then ToInt32
    let i = |k: &str| to_int32(to_number(s.get(k)));
    let other = if currency == "gold" { i("bought") } else { i("gold") };
    f64::from(other) + f64::from(i("loose"))
}

/// `walledText(stores, whose, nameOf)`: the line naming what may not go, '' when nothing is walled. `stores` is the
/// professions' book's rows (each with its `material`), `whose` one of gold, silver (any other) or guild.
pub fn walled_text(stores: &[Value], whose: &str, name_of: &dyn Fn(&str) -> String) -> String {
    let currency = if whose == "gold" { "gold" } else { "marks" };
    let rows: Vec<(String, f64)> = stores
        .iter()
        .map(|s| (s.get("material").map_or("undefined".into(), crate::js::value_to_string), walled_units(s, currency)))
        .filter(|(_, n)| *n > 0.0)
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let shown = rows
        .iter()
        .take(WALLED_SAID)
        .map(|(k, n)| format!("{} ({})", name_of(k), format_number(*n)))
        .collect::<Vec<_>>();
    let shown = shown.join(", ");
    let list = if rows.len() > WALLED_SAID {
        t(
            "market.list.walledMore",
            "{list} and {n, number} more",
            &json!({ "list": shown, "n": rows.len() - WALLED_SAID }),
        )
    } else {
        shown
    };
    let args = json!({ "list": list });
    match whose {
        "guild" => t(
            "market.list.walledGuild",
            "Not for the guild Stores: {list}. The guild takes only what you gathered or bought with silver. Goods bought with gold or from your pack stay in your own Stores.",
            &args,
        ),
        "gold" => t(
            "market.list.walledGold",
            "Not for a gold sale: {list}. Goods bought with silver sell only for silver, and goods from your pack, or made from them, only go to crafting stations.",
            &args,
        ),
        _ => t(
            "market.list.walledSilver",
            "Not for a silver sale: {list}. Goods bought with gold sell only for gold, and goods from your pack, or made from them, only go to crafting stations.",
            &args,
        ),
    }
}
