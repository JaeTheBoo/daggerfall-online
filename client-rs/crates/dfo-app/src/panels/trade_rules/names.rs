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

/// itemInfo.js `itemLongName(item)` of a pack piece (its save record).
pub fn piece_name(it: &serde_json::Value) -> String {
    match dfo_items::Item::from_value(it) {
        Some(i) => crate::itemart::rules().item_long_name(&i, Default::default()),
        None => it.get("name").and_then(serde_json::Value::as_str).unwrap_or("a crafted piece").to_string(),
    }
}

/// src/scenes/marketPiecesHost.js `marketPieceName(piece)`: a listed piece's record (`{ recipe, quality, seed, maker,
/// provenance, ... }`) minted (smithItems.js mintPiece) and named (itemLongName), kept by its provenance id; 'a crafted
/// piece' with no provenance or a recipe this client does not mint.
pub fn minted_piece_name(piece: &serde_json::Value) -> String {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local! {
        static NAMES: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    }
    let Some(prov) = piece.get("provenance").filter(|p| p.as_str().is_some_and(|s| !s.is_empty())) else {
        return "a crafted piece".into();
    };
    let key = prov.as_str().unwrap_or_default().to_string();
    if let Some(n) = NAMES.with(|m| m.borrow().get(&key).cloned()) {
        return n;
    }
    let n = with_smith(|smith| smith.mint_piece(&dfo_rulesd::systems::smith_mint::Made::of(piece), prov)).map_or_else(
        || "a crafted piece".to_string(),
        |it| crate::itemart::rules().item_long_name(&it, Default::default()),
    );
    NAMES.with(|m| m.borrow_mut().insert(key, n.clone()));
    n
}

/// The anvil's mint (smithItems.js) over the catalogue, read once.
fn with_smith<T>(f: impl FnOnce(&dfo_rulesd::systems::smith_mint::Smith) -> T) -> T {
    use std::sync::OnceLock;
    static GEN: OnceLock<dfo_loot::generate::Gen> = OnceLock::new();
    let gen = GEN.get_or_init(|| dfo_loot::generate::Gen::new(crate::itemart::rules().clone()));
    let mut ladder = dfo_loot::rarity::Ladder::new(&gen.rules);
    ladder.hooks.recipe = Some(dfo_rulesd::systems::smith_mint::recipe_hook());
    f(&dfo_rulesd::systems::smith_mint::Smith { gen, ladder: &ladder })
}

/// smithItems.js `mintMarketPiece(piece)`: a market record (bought, collected, or back off a listing) minted from its
/// record as the anvil mints it, at its wear. None with no provenance or a recipe this client does not mint.
pub fn mint_market_piece(piece: &serde_json::Value) -> Option<dfo_items::Item> {
    with_smith(|smith| smith.mint_market_piece(piece))
}

/// smithItems.js `mintPieces(data)`: every piece of a craft's answer, minted at the version its own record names (a
/// Master's lines with it).
pub fn mint_pieces(data: &serde_json::Value) -> Vec<dfo_items::Item> {
    use dfo_rulesd::net::product_record::{master_lines_of, mint_version_of};
    use dfo_rulesd::systems::smith_mint::Made;
    let null = serde_json::Value::Null;
    let pieces = data.get("pieces").and_then(serde_json::Value::as_array).cloned().unwrap_or_default();
    with_smith(|smith| {
        pieces
            .iter()
            .filter_map(|p| {
                let rec = p.get("record").unwrap_or(&null);
                let mut d = data.clone();
                d["version"] = mint_version_of(rec);
                d["lines"] = master_lines_of(rec).unwrap_or(serde_json::Value::Null);
                smith.mint_piece(&Made::of(&d), p.get("provenance").unwrap_or(&null))
            })
            .collect()
    })
}

/// alchemyItems.js `brewItems(data)`: a brew's answer as potions, each a bottle loot.js `createPotion` makes.
pub fn brew_pieces(data: &serde_json::Value) -> Vec<dfo_items::Item> {
    with_smith(|smith| {
        dfo_sysa::alchemy_items::brew_items(data, |k| {
            serde_json::Value::Object(smith.gen.create_potion(f64::from(k)).0)
        })
        .into_iter()
        .filter_map(|v| match v {
            serde_json::Value::Object(m) => Some(dfo_items::Item(m)),
            _ => None,
        })
        .collect()
    })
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
