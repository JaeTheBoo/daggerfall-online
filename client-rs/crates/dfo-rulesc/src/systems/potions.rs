//! `src/systems/potions.js`: brewing at a cauldron. A recipe by its key (the realm's own rows over DFU's twenty), the
//! spell bundle a potion casts, what a cauldron of ingredients mixes, the recipes a player knows, and the ingredients
//! spent or still missing.
//!
//! The recipes and their keys are dfo-magic alchemy's. Left out: `isIngredient` (item templates, the host's).

use dfo_magic::alchemy::{potion_key_from_cauldron, potion_recipe_key, recipes, Recipe};
use serde_json::{json, Map, Value};

pub const CAULDRON_CAPACITY: usize = 8;

/// The blank settings a potion's effect starts from (`BLANK_EFFECT_SETTINGS`), every one 1.
const BLANK_EFFECT_SETTINGS: [&str; 11] = [
    "durationBase",
    "durationMod",
    "durationPerLevel",
    "chanceBase",
    "chanceMod",
    "chancePerLevel",
    "magnitudeBaseLow",
    "magnitudeBaseHigh",
    "magnitudeLevelBase",
    "magnitudeLevelHigh",
    "magnitudePerLevel",
];

/// The recipe book: DFU's recipes with the realm's rows over them.
#[derive(Clone, Debug, Default)]
pub struct Potions {
    overrides: Vec<(i32, Recipe)>,
}

impl Potions {
    /// Lay the realm's rows over DFU's (`overridePotionRecipes`); a later row for the same key wins.
    pub fn override_recipes(&mut self, rows: Vec<Recipe>) {
        self.overrides.clear();
        for r in rows {
            let key = potion_recipe_key(&r.ingredients);
            match self.overrides.iter_mut().find(|o| o.0 == key) {
                Some(o) => o.1 = r,
                None => self.overrides.push((key, r)),
            }
        }
    }

    /// A recipe by key (`potionRecipeByKey`).
    pub fn recipe_by_key(&self, key: i32) -> Option<&Recipe> {
        if let Some(o) = self.overrides.iter().find(|o| o.0 == key) {
            return Some(&o.1);
        }
        recipes().iter().rev().find(|r| potion_recipe_key(&r.ingredients) == key)
    }

    /// The spell a potion casts (`potionBundle`): on the caster, its effect and its secondaries, each with the
    /// recipe's settings over the blank ones.
    pub fn potion_bundle(&self, key: i32) -> Option<Value> {
        let recipe = self.recipe_by_key(key)?;
        let entry = |id: &str| {
            let mut slot = Map::new();
            let pair = id.split_once(',').and_then(|(a, b)| {
                let ok = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
                (ok(a) && ok(b)).then(|| (crate::js::string_to_number(a), crate::js::string_to_number(b)))
            });
            match pair {
                Some((t, s)) => {
                    slot.insert("type".into(), crate::js::number(t));
                    slot.insert("subType".into(), crate::js::number(s));
                }
                None => {
                    slot.insert("type".into(), json!(-1));
                    slot.insert("subType".into(), json!(-1));
                    slot.insert("key".into(), json!(id));
                }
            }
            for k in BLANK_EFFECT_SETTINGS {
                slot.insert(k.into(), json!(1));
            }
            for (k, v) in &recipe.settings {
                slot.insert(k.clone(), crate::js::number(*v));
            }
            Value::Object(slot)
        };
        let effects: Vec<Value> = std::iter::once(recipe.effect.as_str())
            .chain(recipe.secondary.iter().map(String::as_str))
            .map(entry)
            .collect();
        Some(
            json!({ "name": recipe.display_name, "rangeType": 0, "element": 4, "bundleType": "potion", "effects": effects }),
        )
    }

    /// What a cauldron mixes (`mixCauldron`): the recipe and its key, or None (a failed brew).
    pub fn mix_cauldron(&self, templates: &[f64]) -> Option<(i32, &Recipe)> {
        let key = potion_key_from_cauldron(templates);
        self.recipe_by_key(key).map(|r| (key, r))
    }

    /// The recipes a player knows, by name (`knownRecipes`); unknown keys dropped.
    pub fn known_recipes(&self, keys: &[i32]) -> Vec<&Recipe> {
        let mut seen = Vec::new();
        for k in keys {
            if !seen.contains(k) {
                seen.push(*k);
            }
        }
        let mut out: Vec<&Recipe> = seen.iter().filter_map(|k| self.recipe_by_key(*k)).collect();
        out.sort_by(|a, b| {
            let (x, y) = (a.display_name.encode_utf16(), b.display_name.encode_utf16());
            x.cmp(y)
        });
        out
    }
}

/// DFU's recipes' keys, in order (`potionRecipeKeys`).
pub fn potion_recipe_keys() -> Vec<i32> {
    let mut out = Vec::new();
    for r in recipes() {
        let k = potion_recipe_key(&r.ingredients);
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// Whether a cauldron takes another ingredient (`cauldronAccepts`).
pub fn cauldron_accepts(len: usize) -> bool {
    len < CAULDRON_CAPACITY
}

/// Spend a cauldron's ingredients (`consumeCauldron`): each from the pack, else the wagon. Err(at) where one ran out.
pub fn consume_cauldron(
    cauldron: &[(f64, Value)],
    take_from_pack: &mut dyn FnMut(f64, &Value) -> bool,
    take_from_wagon: &mut dyn FnMut(f64, &Value) -> bool,
) -> Result<(), usize> {
    for (i, (t, g)) in cauldron.iter().enumerate() {
        if take_from_pack(*t, g) || take_from_wagon(*t, g) {
            continue;
        }
        return Err(i);
    }
    Ok(())
}

/// A recipe's ingredients found among those at hand, and those missing (`gatherRecipe`).
pub fn gather_recipe(ingredients: &[f64], available: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let mut pool = available.to_vec();
    let (mut found, mut missing) = (Vec::new(), Vec::new());
    for &id in ingredients {
        match pool.iter().position(|p| *p == id) {
            Some(at) => {
                pool.remove(at);
                found.push(id);
            }
            None => missing.push(id),
        }
    }
    (found, missing)
}
