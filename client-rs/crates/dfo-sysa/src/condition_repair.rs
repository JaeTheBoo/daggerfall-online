//! `src/systems/conditionRepair.js`: a save's wearables mended on load. A wearable with no `maxCondition` was never
//! minted and is minted now; a weapon minted on its row's old pool moves to the one pool, its condition the same share.
//!
//! The client runs this on its own save at load (CLIENT-DECIDES in the report): the server would need to run the same
//! migration on the character it stores.

use crate::js::round;
use dfo_items::weapons::{ladder, w, CONDITION_MULTIPLIERS};
use dfo_items::{Item, ItemRules, TemplateBook};
use serde_json::Value;

/// `WEARABLE_GROUPS`: the groups an equip check reads condition for.
pub const WEARABLE_GROUPS: [&str; 5] = ["Weapons", "Armor", "MensClothing", "WomensClothing", "Jewellery"];
/// `QUESTIONS_DAGGER_WEAR`: Roleplay & Realism's kit wears the questions' dagger to a fifth.
pub const QUESTIONS_DAGGER_WEAR: f64 = 0.2;
/// `QUALITY_EFFECTS[q].condition` (src/net/recipeLaw.js): a made piece's condition by its quality.
const QUALITY_CONDITION: [f64; 5] = [0.75, 1.0, 1.15, 1.3, 1.3];
const STEEL: f64 = 1.0;

/// `isQuestionsDagger`: a dagger finer than steel.
pub fn is_questions_dagger(it: &Item) -> bool {
    it.in_group("Weapons") && it.is_template(w::DAGGER) && it.num("material").unwrap_or(0.0) > STEEL
}

/// `markFound` (src/systems/item/foundMark.js): the condition the piece was handed over at.
fn mark_found(it: &mut Item) {
    let cur = it.num("currentCondition");
    if let Some(c) = cur.filter(|c| c.is_finite()) {
        if it.num("maxCondition").unwrap_or(0.0) > 0.0 {
            let t = c.trunc();
            it.set_num("foundCondition", if t > 0.0 { t } else { 0.0 });
        }
    }
}

/// `scaleFoundMark` (src/systems/item/foundMark.js): the mark and the owner's mends moved to a new maximum by the same share.
fn scale_found_mark(it: &mut Item, old_max: f64, new_max: f64) {
    if !(old_max > 0.0) || old_max == new_max {
        return;
    }
    let share = |n: f64| round(n * new_max / old_max);
    for k in ["foundCondition", "selfMended"] {
        if let Some(n) = it.num(k).filter(|n| n.is_finite() && n.fract() == 0.0) {
            it.set_num(k, share(n));
        }
    }
}

/// The two template books the old mints read beside the live one: Daggerfall's rows and the mod's patch of them.
pub struct ConditionRepair {
    classic: TemplateBook,
    patched: TemplateBook,
}

impl Default for ConditionRepair {
    fn default() -> Self {
        ConditionRepair { classic: TemplateBook::embedded(false), patched: TemplateBook::embedded(true) }
    }
}

/// Whether a JSON value is a wearable record not yet minted.
fn unminted(v: &Value) -> bool {
    let Some(m) = v.as_object() else { return false };
    let max_absent = m.get("maxCondition").is_none_or(Value::is_null);
    let group = m.get("group").and_then(Value::as_str).unwrap_or("");
    max_absent && WEARABLE_GROUPS.contains(&group)
}

impl ConditionRepair {
    /// `repairUnmintedConditions`: mint every never-minted wearable in `items`; how many were minted.
    pub fn repair_unminted_conditions(&self, rules: &ItemRules, items: &mut [Value]) -> usize {
        let mut n = 0;
        for v in items.iter_mut().filter(|v| unminted(v)) {
            let Some(mut it) = Item::from_value(v) else { continue };
            let had_zero = it.get("currentCondition").and_then(Value::as_f64) == Some(0.0);
            rules.mint_condition(&mut it);
            let max = it.num("maxCondition").unwrap_or(f64::NAN);
            if it.in_group("Weapons") && it.is_template(w::ARROW) {
                it.set_num("currentCondition", 0.0);
            } else if had_zero && is_questions_dagger(&it) {
                it.set_num("currentCondition", (max * QUESTIONS_DAGGER_WEAR).trunc());
            }
            if had_zero && is_questions_dagger(&it) {
                mark_found(&mut it);
            }
            *v = it.to_value();
            n += 1;
        }
        n
    }

    /// `rowPools`: the pools a weapon of this template may have been minted on before the one pool.
    fn row_pools(&self, rules: &ItemRules, ti: Option<f64>) -> Vec<f64> {
        [self.classic.of(ti), rules.book.of(ti), self.patched.of(ti)]
            .into_iter()
            .flatten()
            .map(|t| t.hit_points)
            .collect()
    }

    /// `repoolWeapon`: move one weapon minted on its row's pool to the one pool; whether it moved.
    pub fn repool_weapon(&self, rules: &ItemRules, v: &mut Value) -> bool {
        let Some(mut it) = Item::from_value(v) else { return false };
        let finite_cur = it.get("currentCondition").and_then(Value::as_f64).is_some_and(f64::is_finite);
        if !it.in_group("Weapons")
            || it.truthy("magic")
            || it.truthy("artifact")
            || it.get("repairData").is_some_and(|r| !r.is_null())
            || !finite_cur
        {
            return false;
        }
        let ti = it.template_index();
        let mut fresh = Item::new("Weapons", 0);
        fresh.set("templateIndex", it.get("templateIndex").cloned().unwrap_or(Value::Null));
        rules.mint_condition(&mut fresh);
        let material = it.num("material");
        let made = it.num("quality").and_then(ladder5).map(|i| QUALITY_CONDITION[i]);
        let minted_on = |pool: f64| {
            let mult = ladder(&CONDITION_MULTIPLIERS, material).unwrap_or(4.0);
            let max = (pool * mult / 4.0).trunc();
            made.map_or(max, |m| round(max * m))
        };
        let max = it.num("maxCondition").unwrap_or(f64::NAN);
        let pool = minted_on(fresh.num("maxCondition").unwrap_or(f64::NAN));
        if pool == max || !self.row_pools(rules, ti).into_iter().any(|hp| minted_on(hp) == max) {
            return false;
        }
        let cur = it.num("currentCondition").unwrap_or(0.0);
        it.set_num("currentCondition", round(cur * pool / max));
        scale_found_mark(&mut it, max, pool);
        it.set_num("maxCondition", pool);
        *v = it.to_value();
        true
    }

    /// `repoolWeaponConditions`: every weapon in `items` moved to the one pool; how many moved.
    pub fn repool_weapon_conditions(&self, rules: &ItemRules, items: &mut [Value]) -> usize {
        items.iter_mut().map(|v| self.repool_weapon(rules, v)).filter(|m| *m).count()
    }
}

/// `QUALITY_EFFECTS[q]`'s index where it is a whole number in range.
fn ladder5(q: f64) -> Option<usize> {
    (q.fract() == 0.0 && (0.0..5.0).contains(&q)).then_some(q as usize)
}
