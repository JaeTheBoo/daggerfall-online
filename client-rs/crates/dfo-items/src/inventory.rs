//! The pack (`src/systems/inventory.js`, `stolenGoods.js`, `item/foundMark.js`, `item/itemKnown.js`): what stacks
//! with what, weights and the carry limit's arithmetic, gold, and finding a piece in a list.

use serde_json::Value;

use crate::armor::{is_plate, plate_metal, ARMOR_LEATHER};
use crate::item::Item;
use crate::js;
use crate::weapons::{
    w, weight_for_material, PELLET_TEMPLATE, PISTOLET_TEMPLATE, THUNDERLOCK_TEMPLATE,
};
use crate::ItemRules;

/// Gold pieces' template.
pub const GOLD_TEMPLATE: i64 = 276;
/// A letter of credit's template.
pub const LETTER_OF_CREDIT_TEMPLATE: i64 = 275;
/// The arrow's template.
pub const ARROW_TEMPLATE: i64 = w::ARROW;
/// Lamp oil's template.
pub const OIL_TEMPLATE: i64 = 252;
/// A potion's bottle.
pub const GLASS_BOTTLE_TEMPLATE: i64 = 83;
/// What one gold piece weighs.
pub const GOLD_PIECE_WEIGHT_KG: f64 = 0.0025;

/// The marks a counter writes on a piece (`net/patronLaw.js`): kept when stacks merge.
pub const PATRON_COUNTER_MARK: &str = "counterBought";
pub const COUNTER_PAID_MARK: &str = "counterPaid";
pub const COUNTER_VALUE_MARK: &str = "counterValue";

/// `GS_VIT_ITEMS` (`src/net/gsItemUses.js`): the templates whose use the game server hears of (the rest's tonic and
/// candle, the forage foods, the Welkynd stone), as it keeps the vitals they move.
pub const GS_VIT_ITEMS: [i64; 8] = [1703, 1704, 1605, 1608, 1609, 1610, 1611, 573];

/// Whether a use of `item` is told to the game server (`itemUsed`).
pub fn use_told_to_game_server(item: &Item) -> bool {
    GS_VIT_ITEMS.iter().any(|&t| item.is_template(t))
}

/// `isEnchanted(item)`: it carries a power or a custom one.
pub fn is_enchanted(item: &Item) -> bool {
    let len = |v: Option<&Value>| match v {
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Object(m)) => js::truthy(m.get("length")),
        _ => false,
    };
    len(item.get("enchantments")) || len(item.get("customEnchantments"))
}

/// `itemIsIdentified(item)`: a plain piece always, an enchanted one once identified.
pub fn item_is_identified(item: &Item) -> bool {
    !is_enchanted(item) || item.is_true("isIdentified")
}

/// `isGoldPieces(item)`.
pub fn is_gold_pieces(item: &Item) -> bool {
    item.is("Currency", GOLD_TEMPLATE)
}

/// `isSummoned(item)`: a conjured piece with a time to vanish.
pub fn is_summoned(item: &Item) -> bool {
    match item.get("timeForItemToDisappear") {
        None | Some(Value::Null) => false,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(_) => true,
    }
}

/// `isStolen(item)`.
pub fn is_stolen(item: &Item) -> bool {
    item.is_true("stolen")
}

/// `isFoundMarked(item)`: the piece carries the condition it was found at.
pub fn is_found_marked(item: &Item) -> bool {
    item.is_integer("foundCondition")
}

/// `sameFoundMark(a, b)`: two books stack only at the same found mark.
pub fn same_found_mark(a: &Item, b: &Item) -> bool {
    let zero = Value::from(0);
    !a.in_group("Books")
        || (!is_found_marked(a) && !is_found_marked(b))
        || (js::strict_eq(a.get("foundCondition"), b.get("foundCondition"))
            && js::strict_eq(a.get("currentCondition"), b.get("currentCondition"))
            && js::strict_eq(
                Some(js::nullish_or(a.get("selfMended"), &zero)),
                Some(js::nullish_or(b.get("selfMended"), &zero)),
            ))
}

/// `leatherWeight(kg)`: leather armour weighs half, in whole quarter kilograms.
pub fn leather_weight(kg: f64) -> f64 {
    ((kg * 4.0).trunc() / 2.0).trunc() / 4.0
}

/// `weightInGPUnits(kg)`: a weight in gold pieces' units, rounded.
pub fn weight_in_gp_units(kg: f64) -> f64 {
    js::round(kg * 400.0)
}

/// `canHoldAmount(units, unitKg, capacityKg, loadKg)`: how many of a kind fit under a carry limit.
pub fn can_hold_amount(units: f64, unit_kg: f64, capacity_kg: f64, load_kg: f64) -> f64 {
    let round_unit = weight_in_gp_units(unit_kg);
    if round_unit > 0.0 {
        let room =
            ((weight_in_gp_units(capacity_kg) - weight_in_gp_units(load_kg)) / round_unit).trunc();
        // Math.min: a NaN wins
        if room.is_nan() || units.is_nan() {
            return f64::NAN;
        }
        return units.min(room);
    }
    units
}

/// `ammoTemplateFor(weapon)`: what a gun spends; `None` for a bow's arrows.
pub fn ammo_template_for(weapon: &Item) -> Option<i64> {
    (weapon.is_template(THUNDERLOCK_TEMPLATE) || weapon.is_template(PISTOLET_TEMPLATE))
        .then_some(PELLET_TEMPLATE)
}

/// `ammoCountFor(list, weapon)`: the rounds a ranged weapon has in the pack.
pub fn ammo_count_for(list: &[Item], weapon: &Item) -> f64 {
    let t = ammo_template_for(weapon).unwrap_or(ARROW_TEMPLATE);
    list.iter()
        .filter(|it| it.is_template(t))
        .map(|it| it.num_or("stackCount", 1.0).max(0.0))
        .sum()
}

/// `getItem`'s choices.
#[derive(Clone, Copy, Debug)]
pub struct GetItem {
    pub allow_enchanted: bool,
    pub allow_quest: bool,
    pub priority_to_conjured: bool,
}

impl Default for GetItem {
    fn default() -> Self {
        GetItem {
            allow_enchanted: true,
            allow_quest: true,
            priority_to_conjured: false,
        }
    }
}

/// `getItem(list, group, templateIndex, opts)`: the index of the piece a use takes, a conjured one first if asked.
pub fn get_item(list: &[Item], group: &str, template_index: i64, opts: GetItem) -> Option<usize> {
    let mut selected: Option<usize> = None;
    for (i, item) in list.iter().enumerate() {
        if !item.is(group, template_index) {
            continue;
        }
        if !opts.allow_enchanted && is_enchanted(item) {
            continue;
        }
        if !opts.allow_quest && item.truthy("questItem") {
            continue;
        }
        if !opts.priority_to_conjured {
            return Some(i);
        }
        if is_summoned(item) {
            let replace = match selected.map(|s| &list[s]) {
                None => true,
                Some(sel) if !is_summoned(sel) => true,
                Some(sel) => {
                    sel.num_or_nan("timeForItemToDisappear")
                        > item.num_or_nan("timeForItemToDisappear")
                }
            };
            if replace {
                selected = Some(i);
            }
        } else if selected.is_none() {
            selected = Some(i);
        }
    }
    selected
}

impl ItemRules {
    fn stack_gate(&self, item: &Item) -> Option<bool> {
        if is_summoned(item) && !item.is("Weapons", ARROW_TEMPLATE) {
            return Some(false);
        }
        if item.has("equipSlot") || is_enchanted(item) || item.truthy("questItem") {
            return Some(false);
        }
        None
    }

    /// `isStackable(item)`: whether the piece's kind stacks, and it is free to.
    pub fn is_stackable(&self, item: &Item) -> bool {
        if let Some(v) = self.stack_gate(item) {
            return v;
        }
        if self.rri.stacks(item) {
            return true;
        }
        let t = self.book.of(item.template_index());
        if t.is_some_and(|t| t.ingredient() || t.stacks()) {
            return true;
        }
        item.is("UselessItems1", GLASS_BOTTLE_TEMPLATE)
            || item.in_group("Books")
            || item.in_group("Currency")
            || item.is("Weapons", ARROW_TEMPLATE)
            || item.is("UselessItems2", OIL_TEMPLATE)
    }

    /// `stackOpen(item)`: nothing about the piece keeps it from a stack (worn, enchanted, a quest's, conjured).
    pub fn stack_open(&self, item: &Item) -> bool {
        self.stack_gate(item).is_none()
    }

    /// `stacksWith(a, b)`: two pieces that would merge into one stack.
    pub fn stacks_with(&self, a: &Item, b: &Item) -> bool {
        let zero = Value::from(0);
        let null = Value::Null;
        let same = |k: &str, d: &Value| {
            js::strict_eq(
                Some(js::nullish_or(a.get(k), d)),
                Some(js::nullish_or(b.get(k), d)),
            )
        };
        self.is_stackable(a)
            && self.is_stackable(b)
            && js::strict_eq(a.get("group"), b.get("group"))
            && js::strict_eq(a.get("templateIndex"), b.get("templateIndex"))
            && same("material", &zero)
            && same("message", &zero)
            && same("potionRecipeKey", &zero)
            && same("potent", &zero)
            && same("timeForItemToDisappear", &zero)
            && a.is_true("locked") == b.is_true("locked")
            && same("card", &null)
            && is_stolen(a) == is_stolen(b)
            && same_found_mark(a, b)
    }

    /// `findExistingStack(list, item)`: the index of the stack a new piece would join.
    pub fn find_existing_stack(&self, list: &[Item], item: &Item) -> Option<usize> {
        list.iter().position(|held| self.stacks_with(held, item))
    }

    /// `addItem(list, item, position)`: the piece joins a stack it merges with, else goes in at the front or back.
    /// Answers the index of the piece or stack that holds it.
    pub fn add_item(&self, list: &mut Vec<Item>, item: Item, front: bool) -> usize {
        if let Some(i) = self.find_existing_stack(list, &item) {
            absorb_stack(&mut list[i], &item);
            return i;
        }
        if front {
            list.insert(0, item);
            0
        } else {
            list.push(item);
            list.len() - 1
        }
    }

    /// `unitWeightInKg(item)`: one piece's weight, its material's ladder and its water in it.
    pub fn unit_weight_kg(&self, item: &Item) -> f64 {
        let water = item.num("water").filter(|w| w.is_finite() && *w > 0.0);
        if let Some(kg) = item.num("weightInKg").filter(|x| x.is_finite()) {
            return kg + water.unwrap_or(0.0);
        }
        let mut base = self
            .book
            .of(item.template_index())
            .map_or(0.0, |t| t.base_weight);
        if let Some(w) = water {
            base += w;
        }
        if item.in_group("Weapons") && !self.is_ammunition(item) && item.has("material") {
            base = weight_for_material(base, item.num("material"));
        }
        if item.in_group("Armor") && item.has("material") {
            let m = item.num_or_nan("material");
            if m == ARMOR_LEATHER as f64 {
                base = leather_weight(base);
            } else if is_plate(m) {
                base = weight_for_material(base, plate_metal(m));
            }
        }
        base
    }

    /// `effectiveUnitWeightInKg(item)`: nothing for a template that weighs nothing to carry.
    pub fn effective_unit_weight_kg(&self, item: &Item) -> f64 {
        if self
            .book
            .of(item.template_index())
            .is_some_and(|t| t.has_no_encumbrance == Some(true))
        {
            return 0.0;
        }
        self.unit_weight_kg(item)
    }

    /// `itemWeight(item)`: the whole stack's weight.
    pub fn item_weight(&self, item: &Item) -> f64 {
        self.effective_unit_weight_kg(item) * item.num_or("stackCount", 1.0)
    }

    /// `totalWeight(list)`.
    pub fn total_weight(&self, list: &[Item]) -> f64 {
        list.iter().fold(0.0, |a, i| a + self.item_weight(i))
    }

    /// `carriedWeight(entity)`: the pack and the purse.
    pub fn carried_weight(&self, items: &[Item], gold_pieces: f64) -> f64 {
        self.total_weight(items) + gold_pieces * GOLD_PIECE_WEIGHT_KG
    }

    /// `pieceKg(item, n)`: what `n` of a piece weigh, gold at a gold piece's weight.
    pub fn piece_kg(&self, item: &Item, n: f64) -> f64 {
        let unit = if is_gold_pieces(item) {
            GOLD_PIECE_WEIGHT_KG
        } else {
            self.effective_unit_weight_kg(item)
        };
        // Math.max(0, n): a NaN count stays NaN
        (if n.is_nan() { n } else { 0f64.max(n) }) * unit
    }
}

/// `absorbStack(held, item)`: a stack takes another's count, and the counter's marks at their lowest.
pub fn absorb_stack(held: &mut Item, item: &Item) {
    let n = held.num_or("stackCount", 1.0) + item.num_or("stackCount", 1.0);
    held.set_num("stackCount", n);
    if item.is_true(PATRON_COUNTER_MARK) {
        held.set(PATRON_COUNTER_MARK, Value::Bool(true));
    }
    for k in [COUNTER_PAID_MARK, COUNTER_VALUE_MARK] {
        if item.is_integer(k) {
            let theirs = item.num_or(k, 0.0);
            let v = if held.is_integer(k) {
                held.num_or(k, 0.0).min(theirs)
            } else {
                theirs
            };
            held.set_num(k, v);
        }
    }
}
