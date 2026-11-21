//! A Stores material as the pack holds it (`src/systems/professions/profItems.js`): the item a withdrawal mints, its
//! name and its counted name; and what `src/systems/professions/profTemplates.js` adds past the template rows dfo-items already holds - the
//! knife's shelf and the dishes as food.

use serde_json::Value;

use dfo_items::naming::NameOpts;
use dfo_items::{Item, ItemRules};
use dfo_travel::forage_loot::{fish_template, fruit_template, ft, FORAGING_GROUP};
use dfo_travel::js::is_safe_integer;
use dfo_travel::survival::{food_of_template, register_foods, template as cc, Food, SURVIVAL_GROUP};

use super::law::SKINNING_KNIFE;
use super::materials::{material, mined_material};

/// `PROF_ITEM_GROUP`: the ores', ingots', stone's and the trade's other rows' group.
pub const PROF_ITEM_GROUP: &str = "UselessItems2";

/// `foodTemplate`: the template a food key withdraws as, Climates & Calories on or off.
pub fn food_template(key: &str, cc_on: bool) -> Option<i64> {
    Some(match key {
        "food:apple" => fruit_template("Apple", cc_on),
        "food:orange" => fruit_template("Orange", cc_on),
        "food:mushroom" => ft::MUSHROOM,
        "food:egg" => ft::EGG,
        "food:meat" => cc::RAW_MEAT,
        "food:fish" => fish_template(cc_on),
        _ => return None,
    })
}

/// `setItemFields` + `mintCondition` for one plain piece of a group's template.
fn mint(rules: &ItemRules, group: &str, t: i64) -> Item {
    let mut it = Item::new(group, t);
    for k in ["material", "flags", "variant", "message"] {
        it.set_num(k, 0.0);
    }
    it.set_num("stackCount", 1.0);
    if let Some(name) = rules.book.by_index(t as f64).and_then(|r| r.name.clone()) {
        it.set("name", Value::from(name));
    }
    let value = rules.item_value_of(&it);
    it.set_num("value", value);
    rules.mint_condition(&mut it);
    it
}

/// `createForagingItem`: Foraging's own range in its group, anything else as a survival item (a custom row only).
fn foraging_item(rules: &ItemRules, t: i64) -> Option<Item> {
    if (ft::WOOD_AXE..=ft::EGG).contains(&t) {
        return Some(mint(rules, FORAGING_GROUP, t));
    }
    rules.book.by_index(t as f64).filter(|r| r.custom == Some(true))?;
    Some(mint(rules, SURVIVAL_GROUP, t))
}

/// `mintMaterialItem`: one item of a material as DFU (or Foraging) mints it, or None for a key the Stores never hold.
pub fn mint_material_item(rules: &ItemRules, key: &str, cc_on: bool) -> Option<Item> {
    let m = material(key)?;
    let t = m.template_index;
    if m.family == "herbs" || m.group.is_some() {
        return Some(mint(rules, m.group.unwrap_or_default(), t.unwrap_or_default()));
    }
    if m.family == "food" {
        return foraging_item(rules, food_template(key, cc_on)?);
    }
    let t = t?;
    rules.book.by_index(t as f64)?;
    Some(mint(rules, PROF_ITEM_GROUP, t))
}

/// `materialLabel`: a material's name as the Stores tab and the toasts say it.
pub fn material_label(rules: &ItemRules, key: &str, cc_on: bool) -> String {
    let Some(m) = material(key) else { return key.into() };
    let named = |t: i64| rules.book.by_index(t as f64).and_then(|r| r.name.clone());
    match m.family {
        "herbs" => {
            let it = Item::new(m.group.unwrap_or_default(), m.template_index.unwrap_or_default());
            rules.item_name_parts(&it, NameOpts::default()).name
        }
        "food" => food_template(key, cc_on).and_then(named).unwrap_or_else(|| key.into()),
        _ => m
            .template_index
            .and_then(named)
            .or_else(|| mined_material(key).and_then(|r| r.name.clone()))
            .unwrap_or_else(|| key.into()),
    }
}

/// Names counted as mass: "30 Iron", "2 Resin", "3 Raw Meat".
const PLURAL_SAME: &[&str] = &[
    "Twigs",
    "Green Leaves",
    "Root Tendrils",
    "Green Berries",
    "Red Berries",
    "Yellow Berries",
    "Red Flowers",
    "Yellow Flowers",
    "Ginkgo Leaves",
    "Bamboo",
    "Clover",
    "Aloe",
    "Mercury",
    "Tin",
    "Brass",
    "Lodestone",
    "Sulphur",
    "Lead",
    "Iron",
    "Copper",
    "Silver",
    "Gold",
    "Platinum",
    "Moonstone Ore",
    "Dwarven Scrap",
    "Mithril Ore",
    "Adamantium Ore",
    "Ebony Ore",
    "Orichalcum Ore",
    "Rough Stone",
    "Cut Stone",
    "Charcoal",
    "Resin",
    "Heartwood",
    "Cured Leather",
    "Jade",
    "Turquoise",
    "Malachite",
    "Amber",
    "Bat Leather",
    "Spider Silk",
    "Scorpion Chitin",
    "Slaughterfish Scales",
    "Harpy Feathers",
    "Hardened Leather",
    "Standard-bearer's Silk",
    "Mudcrab Chitin",
    "Spider's Venom",
    "Dragon's Scales",
    "Raw Meat",
    "Raw Fish",
    "Fish",
    "Mortar",
    "Werewolf's Blood",
    "Fairy Dragon's Scales",
    "Ectoplasm",
    "Troll's Blood",
    "Snake Venom",
    "Mummy Wrappings",
    "Saint's Hair",
    "Pure Water",
    "Rain Water",
    "Orc's Blood",
    "Elixir Vitae",
    "Nectar",
    "Ichor",
    "Ivory",
    "Arcane Essence",
];
/// English's few irregulars the materials carry.
const PLURAL_OF: [(&str, &str); 5] = [
    ("Cactus", "Cacti"),
    ("Pine Branch", "Pine Branches"),
    ("Ruby", "Rubies"),
    ("Big Tooth", "Big Teeth"),
    ("Small Tooth", "Small Teeth"),
];

/// `materialCountLabel`: "Red Roses (northern)", the plural for a count with the group's word kept at the end.
pub fn material_count_label(rules: &ItemRules, key: &str, n: f64, cc_on: bool) -> String {
    let full = material_label(rules, key, cc_on);
    if n == 1.0 {
        return full;
    }
    let (base, tail) = [" (northern)", " (southern)"]
        .iter()
        .find_map(|t| full.strip_suffix(t).map(|b| (b, *t)))
        .unwrap_or((full.as_str(), ""));
    let plural = match PLURAL_OF.iter().find(|p| p.0 == base) {
        Some(p) => p.1.to_string(),
        None if PLURAL_SAME.contains(&base) => base.to_string(),
        None => format!("{base}s"),
    };
    format!("{plural}{tail}")
}

/// `withdrawIntoPack`: `n` items of the material added at the pack's back, a stackable one joining its stack. Answers
/// how many were added. `slow_rot` marks a Butcher's meat; `no_rot` a Provisioner's food.
pub fn withdraw_into_pack(
    rules: &ItemRules,
    items: &mut Vec<Item>,
    key: &str,
    n: f64,
    cc_on: bool,
    slow_rot: bool,
    no_rot: bool,
) -> f64 {
    if !is_safe_integer(n) || n < 1.0 {
        return 0.0;
    }
    let mut added = 0.0;
    while added < n {
        let Some(mut item) = mint_material_item(rules, key, cc_on) else { break };
        if slow_rot {
            item.set("slowRot", Value::Bool(true));
        }
        if no_rot && key.starts_with("food:") {
            item.set("noRot", Value::Bool(true));
        }
        rules.add_item(items, item, false);
        added += 1.0;
    }
    added
}

/// `knifeCustomItemsForGroup`: the Skinning Knife on a miscellany shelf, online only.
pub fn knife_custom_items_for_group(group: &str, online: bool) -> Vec<i64> {
    if group == PROF_ITEM_GROUP && online {
        vec![SKINNING_KNIFE.template_index]
    } else {
        Vec::new()
    }
}

/// `DISH_FOODS` with `DISHES`' names and templates: each dish and the C&C food it stands on.
pub const DISHES: [(&str, i64, &str, i64); 4] = [
    ("stew", 685, "Hunter's Stew", cc::MEAT),
    ("supper", 686, "Fisherman's Supper", cc::COOKED_FISH),
    ("tart", 687, "Orchard Tart", cc::BREAD),
    ("feast", 688, "Feast of the Hearth", cc::MEAT),
];
/// `DISH_FOOD_ROWS`: each dish as food - its C&C food's satiety, keeping and stale word under its own name.
pub fn dish_food_rows() -> Vec<(i64, Food)> {
    DISHES
        .iter()
        .filter_map(|&(_, t, name, food)| food_of_template(food).map(|f| (t, Food { name: name.into(), ..f })))
        .collect()
}
/// `registerFoods(DISH_FOOD_ROWS)`: the dishes eaten, spoiled and named as food.
pub fn register_dish_foods() {
    register_foods(dish_food_rows());
}
