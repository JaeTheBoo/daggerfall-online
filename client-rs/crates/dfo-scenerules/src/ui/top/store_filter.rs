//! The store's filter (`src/ui/storeFilter.js`): which items a wagon, storage, bag or container shows for a category,
//! a rarity, a metal and a typed search, and the menus' rows with their counts. Pure; the menus' drawing is the
//! drawing thread's.

use dfo_items::item::Item;
use dfo_loot::rarity::{rarity, rarity_of, RARITY_ORDER};
use serde_json::Value;

use super::pack_pages::{page_of, PACK_PAGES};
use crate::js::{slice_units, t, trim};

/// What the filter reads off the host's state: `isMaterialItem` (the materials bag's table), `itemSaysMaterial`
/// (the namer's), and the row's name (`nameOf`).
pub struct StoreTests<'a> {
    pub is_material: &'a dyn Fn(&Value) -> bool,
    pub says_material: &'a dyn Fn(&Value) -> bool,
    pub name_of: &'a dyn Fn(&Value) -> String,
}

/// `STORE_FILTER_KINDS`: the stores that carry the filter.
pub const STORE_FILTER_KINDS: [&str; 4] = ["wagon", "storage", "bag", "container"];

/// `STORE_FILTERS`: all, materials, then the pack's pages.
pub fn store_filters() -> Vec<(&'static str, &'static str)> {
    [("all", "All"), ("materials", "Materials")].into_iter().chain(PACK_PAGES).collect()
}

/// `MATERIAL_ORDER`: the metals the menu lists.
pub const MATERIAL_ORDER: [&str; 12] = [
    "Leather",
    "Chain",
    "Iron",
    "Steel",
    "Silver",
    "Elven",
    "Dwarven",
    "Mithril",
    "Adamantium",
    "Ebony",
    "Orcish",
    "Daedric",
];

/// A filter's choices (`freshStoreFilter` opens on all of them and no query).
#[derive(Debug, Clone, PartialEq)]
pub struct StoreFilter {
    pub cat: String,
    pub rarity: String,
    pub material: String,
    pub query: String,
}

/// `storeFilterAccepts(it, cat)`: an unknown id answers everything.
pub fn store_filter_accepts(it: &Value, cat: &str, tests: &StoreTests) -> bool {
    if cat == "all" || !store_filters().iter().any(|(id, _)| *id == cat) {
        return true;
    }
    if cat == "materials" {
        return (tests.is_material)(it);
    }
    page_of(it) == cat
}

fn rarity_id(it: &Value) -> String {
    rarity_of(&Item::from_value(it).unwrap_or_else(|| Item(Default::default())))
}

/// `storeRarityAccepts(it, rarity)`: an unknown tier answers everything.
pub fn store_rarity_accepts(it: &Value, tier: &str) -> bool {
    !RARITY_ORDER.contains(&tier) || rarity_id(it) == tier
}

/// `storeQuery(q)`: trimmed, lower-cased, at most 40 UTF-16 units.
pub fn store_query(q: &str) -> String {
    slice_units(&trim(q).to_lowercase(), 40)
}

/// `storeMaterialOf(it)`: the metal a row is filtered by, '' when its card says none.
pub fn store_material_of(it: &Value, tests: &StoreTests) -> &'static str {
    if !(tests.says_material)(it) {
        return "";
    }
    let Some(item) = Item::from_value(it) else { return "" };
    let name = dfo_items::info::material_name(&item);
    if MATERIAL_ORDER.contains(&name) {
        name
    } else {
        ""
    }
}

/// `storeMaterialAccepts(it, material)`: an unknown metal answers everything.
pub fn store_material_accepts(it: &Value, material: &str, tests: &StoreTests) -> bool {
    !MATERIAL_ORDER.contains(&material) || store_material_of(it, tests) == material
}

/// `filterStore(items, filter, nameOf)`: the items the filter shows, in the store's order.
pub fn filter_store<'v>(items: &'v [Value], f: &StoreFilter, tests: &StoreTests) -> Vec<&'v Value> {
    let q = store_query(&f.query);
    items
        .iter()
        .filter(|it| {
            store_filter_accepts(it, &f.cat, tests)
                && store_rarity_accepts(it, &f.rarity)
                && store_material_accepts(it, &f.material, tests)
                && (q.is_empty() || (tests.name_of)(it).to_lowercase().contains(&q))
        })
        .collect()
}

/// A menu row: its id, its word and how many items answer it.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuRow {
    pub id: String,
    pub label: String,
    pub count: usize,
}

fn row(id: &str, label: &str, count: usize) -> MenuRow {
    MenuRow { id: id.into(), label: label.into(), count }
}

/// `storeFilterOptions(items, chosen)`: All, then each category that has an item or is chosen.
pub fn store_filter_options(items: &[Value], chosen: &str, tests: &StoreTests) -> Vec<MenuRow> {
    store_filters()
        .into_iter()
        .filter_map(|(id, label)| {
            let count = if id == "all" {
                items.len()
            } else {
                items.iter().filter(|it| store_filter_accepts(it, id, tests)).count()
            };
            (id == "all" || count > 0 || id == chosen).then(|| row(id, label, count))
        })
        .collect()
}

/// `storeRarityOptions(items, chosen)`: Rarity (all), then each tier held or chosen.
pub fn store_rarity_options(items: &[Value], chosen: &str) -> Vec<MenuRow> {
    let ids: Vec<String> = items.iter().map(rarity_id).collect();
    let mut out = vec![row("all", &t("inventory.store.rarityMenu", "Rarity", &Value::Null), items.len())];
    for id in RARITY_ORDER {
        let count = ids.iter().filter(|x| *x == id).count();
        if count > 0 || id == chosen {
            out.push(row(id, rarity(id).map_or("", |r| r.label), count));
        }
    }
    out
}

/// `metalLabel(id)` (src/systems/item/itemInfo.js) in English: a material's word.
pub fn metal_label(id: &str) -> String {
    id.to_string()
}

/// `storeMaterialOptions(items, chosen)`: Material (all), then each metal held or chosen.
pub fn store_material_options(items: &[Value], chosen: &str, tests: &StoreTests) -> Vec<MenuRow> {
    let ids: Vec<&str> = items.iter().map(|it| store_material_of(it, tests)).collect();
    let mut out = vec![row("all", &t("inventory.store.materialMenu", "Material", &Value::Null), items.len())];
    for id in MATERIAL_ORDER {
        let count = ids.iter().filter(|x| **x == id).count();
        if count > 0 || id == chosen {
            out.push(row(id, &metal_label(id), count));
        }
    }
    out
}
