//! An Ocean Hole's abyss's loot (`src/systems/loot/abyssLoot.js`, with There's a Hole in the Bottom of the Ocean's
//! AddBonusMagicLoot and UpgradeLoot from `src/world/oceanHoles.js`): a pile or a body rolled in the abyss gains the
//! bonus magic items its key's MI column gives, then every plain piece goes up one material. The game server rolls a
//! room's list with the same upgrade.

use dfo_items::armor::clamp_armor_variant;
use dfo_items::Item;
use serde_json::Value;

use crate::generate::{dice100, Gen, Who};

/// `nextArmorMaterial(current)`: leather to chain, chain to iron plate, each plate one metal up to Daedric.
pub fn next_armor_material(current: f64) -> f64 {
    match current as i64 {
        _ if current.fract() != 0.0 => current,
        0 => 256.0,
        256 | 259 => 512.0,
        512..=520 => current + 1.0,
        _ => current,
    }
}

/// `addBonusMagicLoot(chance, items, create, rolls)`: while a Dice100 roll under the chance succeeds, one more magic
/// item at the back, the chance halved in single precision. Answers the count added.
pub fn add_bonus_magic_loot(
    chance: f64,
    items: &mut Vec<Item>,
    create: &mut dyn FnMut(&mut dyn FnMut() -> f64) -> Option<Item>,
    r: &mut dyn FnMut() -> f64,
) -> usize {
    if chance <= 0.0 {
        return 0;
    }
    let mut num = 0;
    let mut c = chance as f32;
    while dice100(f64::from(c).trunc(), r()) {
        if let Some(it) = create(r) {
            items.push(it);
            num += 1;
        }
        c *= 0.5;
    }
    num
}

/// `isEnchanted(item)`: it carries enchantments or custom ones.
pub fn is_enchanted(item: &Item) -> bool {
    let len = |k: &str| match item.get(k) {
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    };
    len("enchantments") || len("customEnchantments")
}

impl Gen {
    /// `armorOfMaterial(templateIndex, material, variant)`: CreateArmor's fresh piece at a material, its variant kept.
    pub fn armor_of_material(&self, template_index: f64, material: f64, variant: Option<f64>) -> Item {
        let mut it = Item::default();
        it.set("group", "Armor".into());
        it.set_num("templateIndex", template_index);
        it.set_num("material", material);
        if let Some(v) = variant {
            it.set_num("variant", v);
        }
        let mut it = self.set_item_fields(&it);
        self.rules.mint_condition(&mut it);
        it
    }

    /// `upgradeLoot(items, ...)`: every plain piece (no mod class, no quest item, no artifact) one material up. An
    /// enchanted piece keeps its name, value, condition and flags.
    pub fn upgrade_loot(&self, items: &mut [Item]) {
        for item in items.iter_mut() {
            if self.rules.rri.class(item.template_index()).is_some()
                || item.truthy("questItem")
                || item.truthy("artifact")
            {
                continue;
            }
            let enchanted = is_enchanted(item);
            let kept: Vec<(&str, Option<Value>)> =
                ["name", "value", "currentCondition", "maxCondition", "flags", "isIdentified"]
                    .into_iter()
                    .map(|k| (k, item.0.get(k).cloned()))
                    .collect();
            let ti = item.template_index().unwrap_or(f64::NAN);
            let material = item.num("material").unwrap_or(0.0);
            let fresh = if item.in_group("Weapons") {
                let m = material.clamp(0.0, 9.0);
                (m < 9.0).then(|| self.weapon_of_material(ti as i64, m + 1.0))
            } else if item.in_group("Armor") {
                let next = next_armor_material(material);
                (next != material).then(|| {
                    let v = clamp_armor_variant(ti, material, item.num("variant").unwrap_or(0.0));
                    self.armor_of_material(ti, next, Some(v))
                })
            } else {
                None
            };
            let Some(fresh) = fresh else { continue };
            for (k, v) in fresh.0 {
                item.set(&k, v);
            }
            item.set_num("flags", 0.0);
            item.set_num("stackCount", 1.0);
            item.0.remove("isIdentified");
            if enchanted {
                for (k, v) in kept {
                    match v {
                        Some(v) => item.set(k, v),
                        None => {
                            item.0.remove(k);
                        }
                    }
                }
            } else {
                item.0.remove("foundCondition");
                item.0.remove("selfMended");
            }
        }
    }

    /// `upgradeAbyssLoot(key, items, worn, rolls, roller)`: the bonus magic items off the key's MI (at the roller's
    /// level and gender), then the upgrade over the list and the worn pieces.
    pub fn upgrade_abyss_loot(
        &self,
        key: &str,
        items: &mut Vec<Item>,
        worn: &mut [Item],
        r: &mut dyn FnMut() -> f64,
        roller: Who,
    ) {
        let chance = self.loot_matrix(key).MI;
        add_bonus_magic_loot(
            chance,
            items,
            &mut |r| {
                let it = self.create_regular_magic_item(roller.level, roller.female, r, -1).ok()?;
                let mut it = self.set_item_fields(&it);
                self.rules.mint_condition(&mut it);
                Some(it)
            },
            r,
        );
        self.upgrade_loot(items);
        self.upgrade_loot(worn);
    }
}
