//! Worth and condition (`src/systems/item/itemTemplates.js`, `foundMark.js`): an item's base value, its condition
//! as a share and a percentage, a fresh mint's condition and the mend order.

use std::cmp::Ordering;

use crate::armor::{is_plate, plate_metal, ARMOR_CHAIN};
use crate::item::Item;
use crate::weapons::{
    ladder, w, CONDITION_MULTIPLIERS, PELLET_TEMPLATE, VALUE_MULTIPLIERS, WEAPON_CONDITION_POOL,
};
use crate::ItemRules;

/// `materialValue(basePrice, material)`: `basePrice * 3 * valueMultiplier`, an unknown material at 1.
pub fn material_value(base_price: f64, material: Option<f64>) -> f64 {
    base_price * 3.0 * ladder(&VALUE_MULTIPLIERS, material).unwrap_or(1.0)
}

/// `conditionPercentage(item)`: `100 * current / max`, whole, or 100 with no maximum.
pub fn condition_percentage(item: &Item) -> f64 {
    let max = item.num_or("maxCondition", 0.0);
    if max > 0.0 {
        (100.0 * item.num_or("currentCondition", 0.0) / max).trunc()
    } else {
        100.0
    }
}

/// `conditionShare(item)`: current over max (NaN where either is absent, a `null` read as 0).
pub fn condition_share(item: &Item) -> f64 {
    item.arith("currentCondition") / item.arith("maxCondition")
}

/// `mendOrder(a, b)` as the JS comparator's number: worn pieces first, then the lowest share of condition.
pub fn mend_order(a: &Item, b: &Item) -> f64 {
    let worn = |i: &Item| if i.has("equipSlot") { 1.0 } else { 0.0 };
    let d = worn(b) - worn(a);
    if d != 0.0 {
        d
    } else {
        condition_share(a) - condition_share(b)
    }
}

/// `mendOrder` for a sort: a NaN compares equal, as `Array.prototype.sort` keeps such a pair's order.
pub fn mend_ordering(a: &Item, b: &Item) -> Ordering {
    mend_order(a, b)
        .partial_cmp(&0.0)
        .unwrap_or(Ordering::Equal)
}

/// `MEND_SALE_SHARE`: the part of a player's own mending a found piece's sale counts.
pub const MEND_SALE_SHARE: f64 = 1.0 / 3.0;

/// `foundSalePercentage(item)`: a found piece sells at its found condition plus a third of what its owner mended.
pub fn found_sale_percentage(item: &Item) -> f64 {
    let current = item.num_or("currentCondition", 0.0);
    if !item.is_integer("foundCondition") {
        return condition_percentage(item);
    }
    let found = item.num_or("foundCondition", 0.0);
    // !(found < current): a NaN on either side reads as not less
    if found.partial_cmp(&current) != Some(Ordering::Less) {
        return condition_percentage(item);
    }
    let mended = if item.is_integer("selfMended") {
        item.num_or("selfMended", 0.0)
    } else {
        0.0
    };
    let own = mended.min(current - found);
    let mut probe = Item::default();
    probe.set_num("currentCondition", found + (own * MEND_SALE_SHARE).trunc());
    if let Some(v) = item.get("maxCondition") {
        probe.set("maxCondition", v.clone());
    }
    condition_percentage(&probe)
}

const WORLD_TEXTURE_GROUPS: [&str; 3] = ["UselessItems1", "ReligiousItems", "MiscItems"];

impl ItemRules {
    /// `isAmmunition(item)`: the Arrow and the Dwemer Pellet.
    pub fn is_ammunition(&self, item: &Item) -> bool {
        item.is_template(w::ARROW) || item.is_template(PELLET_TEMPLATE)
    }

    /// `itemBaseValue(item)`: weapons and plate at the material's ladder, chain doubled, ammunition and everything
    /// else at the template's price; 1 for an unknown template.
    pub fn item_base_value(&self, item: &Item) -> f64 {
        let Some(t) = self.book.of(item.template_index()) else {
            return 1.0;
        };
        if item.in_group("Weapons") && self.is_ammunition(item) {
            return t.base_price;
        }
        if item.in_group("Weapons") {
            return material_value(t.base_price, Some(item.num_or("material", 0.0)));
        }
        if item.in_group("Armor") {
            let m = item.num_or("material", 0.0);
            if m == ARMOR_CHAIN as f64 {
                return t.base_price * 2.0;
            }
            if is_plate(m) {
                return material_value(t.base_price, plate_metal(m));
            }
        }
        t.base_price
    }

    /// `itemValueOf(item)`: the item's own value where it is a finite number, else its base value.
    pub fn item_value_of(&self, item: &Item) -> f64 {
        match item.num("value") {
            Some(v) if v.is_finite() => v,
            _ => self.item_base_value(item),
        }
    }

    /// `mintCondition(item)`: a fresh mint's condition, in place, where the item has no maximum yet.
    pub fn mint_condition(&self, item: &mut Item) {
        if item.has("maxCondition") {
            return;
        }
        let t = self.book.of(item.template_index());
        let mut max = match t {
            Some(_) if item.in_group("Weapons") && !self.is_ammunition(item) => {
                WEAPON_CONDITION_POOL
            }
            Some(t) => t.hit_points,
            None => 0.0,
        };
        if item.has("material") && max > 0.0 {
            let mat = item.num("material");
            if item.in_group("Weapons") {
                max = (max * ladder(&CONDITION_MULTIPLIERS, mat).unwrap_or(4.0) / 4.0).trunc();
            } else if item.in_group("Armor") && mat.is_some_and(is_plate) {
                let metal = mat.and_then(plate_metal);
                max = (max * ladder(&CONDITION_MULTIPLIERS, metal).unwrap_or(4.0) / 4.0).trunc();
            }
        }
        item.set_num("maxCondition", max);
        item.set_num("currentCondition", max);
    }

    /// `usesWorldTexture(item)`: whether the pack draws the world sprite.
    pub fn uses_world_texture(&self, item: &Item) -> bool {
        let t = self.book.of(item.template_index());
        if t.is_some_and(|t| t.custom == Some(true)) {
            return true;
        }
        if item
            .group()
            .is_some_and(|g| WORLD_TEXTURE_GROUPS.contains(&g))
        {
            return true;
        }
        if t.is_some_and(|t| t.ingredient()) {
            return true;
        }
        item.is("Weapons", w::ARROW)
    }
}
