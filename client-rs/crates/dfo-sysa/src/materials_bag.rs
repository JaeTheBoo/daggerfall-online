//! The Materials Bag (`src/systems/materialsBag.js`): which pieces are a material and which, how many the bag, the
//! pack and the wagon hold, how many more fit, the service's units minted into the bag then the pack, a deposit's
//! take and its undo, and the bag's own rules.
//!
//! The character's lists are a [`Carried`]; its most carry (`entityMaxEncumbrance`) is the host's and handed in.

use std::collections::HashMap;

use dfo_items::inventory::{can_hold_amount, is_enchanted, is_summoned, PATRON_COUNTER_MARK};
use dfo_items::{Item, ItemRules};
use dfo_trades::professions::ground::CARRIED_MAX;
use dfo_trades::professions::items::{mint_material_item, withdraw_into_pack};
use dfo_trades::professions::materials::{
    loose_only_keys, material, mined_keys, plant_group_templates, withdrawable, FOOD_KEYS, PLANT_GROUPS,
};
use serde_json::{Map, Value};

/// `BAG_KG_LIMIT` (src/net/bagLaw.js): what the bag may weigh.
pub const BAG_KG_LIMIT: f64 = 300.0;
/// `BAG_WORDS.onlyMaterials`.
pub const ONLY_MATERIALS_TEXT: &str = "Only crafting materials go in the Materials Bag.";
/// `DEPOSIT_ORDERS`' names (src/net/bagLaw.js).
pub const DEPOSIT_ORDERS: [&str; 3] = ["all", "spend", "work"];

/// `isBagItem` (src/net/bagLaw.js): the Materials Bag.
pub fn is_bag_item(it: &Item) -> bool {
    it.template_index() == Some(600.0) && it.str("group") == Some("UselessItems2")
}
/// `hasBag(items)`.
pub fn has_bag(items: &[Item]) -> bool {
    items.iter().any(is_bag_item)
}
/// `depositOrderOk(o)`.
pub fn deposit_order_ok(o: Option<&str>) -> bool {
    o.is_some_and(|o| DEPOSIT_ORDERS.contains(&o))
}
/// `counterPiece(it)`: a piece an NPC counter sold online, never the service's unit.
pub fn counter_piece(it: &Item) -> bool {
    it.is_true(PATRON_COUNTER_MARK)
}

/// A character's carried lists.
#[derive(Clone, Debug, Default)]
pub struct Carried {
    pub items: Vec<Item>,
    pub bag_items: Vec<Item>,
    pub wagon_items: Vec<Item>,
    /// `bagTakes`: a deposit's stamp to `{ material, qty, order? }`; made on its first take.
    pub bag_takes: Option<Map<String, Value>>,
    pub gold_pieces: f64,
}

/// `bagMayLeave(entity)`: a bag leaves the pack only empty.
pub fn bag_may_leave(c: &Carried) -> bool {
    c.bag_items.is_empty()
}

/// `materialKeys()`: every key a material is kept under that the law registers.
pub fn material_keys() -> Vec<String> {
    let herbs = PLANT_GROUPS.iter().flat_map(|(g, _)| plant_group_templates(g).iter().map(move |t| format!("{g}:{t}")));
    herbs
        .chain(FOOD_KEYS.iter().map(|k| k.to_string()))
        .chain(mined_keys().into_iter().map(String::from))
        .chain(loose_only_keys().into_iter().map(String::from))
        .filter(|k| material(k).is_some())
        .collect()
}

fn item_key(it: &Item) -> String {
    let part = |k: &str| match it.get(k) {
        None => "undefined".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => crate::js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Null) => "null".to_string(),
        Some(v) => v.to_string(),
    };
    format!("{}|{}", part("group"), part("templateIndex"))
}

/// The bag's rules with the map from a minted piece to its material (`byItem`), built once.
pub struct MaterialsBag<'a> {
    pub rules: &'a ItemRules,
    by_item: HashMap<String, String>,
}

/// Where a deposit's units came from, for its undo.
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub role: &'static str,
    pub item: Item,
    pub count: f64,
    pub whole: bool,
}

/// `mintCarried`'s count: how many went in the bag, in the pack, and found no room.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Minted {
    pub bag: f64,
    pub pack: f64,
    pub left: f64,
}

impl<'a> MaterialsBag<'a> {
    /// The rules, and the map built by minting each material both ways a food mints, so it is the mint's inverse.
    /// `cc_default` is what an unnamed switch mints by (`survivalOn()`).
    pub fn new(rules: &'a ItemRules, cc_default: bool) -> Self {
        let mut by_item = HashMap::new();
        for key in material_keys() {
            if !withdrawable(&key) {
                continue;
            }
            let ccs: &[bool] = if key.starts_with("food:") { &[true, false] } else { &[cc_default] };
            for &cc in ccs {
                if let Some(it) = mint_material_item(rules, &key, cc) {
                    by_item.entry(item_key(&it)).or_insert_with(|| key.clone());
                }
            }
        }
        MaterialsBag { rules, by_item }
    }

    /// `materialKeyOfItem(item)`: never a quest's, a summoned, a worn, an enchanted or a rotting piece.
    pub fn material_key_of_item(&self, it: &Item) -> Option<&str> {
        let worn = it.get("equipSlot").is_some_and(|v| !v.is_null());
        let rotting = it.num("foodStage").unwrap_or(0.0) > 0.0;
        if it.truthy("questItem") || is_summoned(it) || worn || is_enchanted(it) || rotting {
            return None;
        }
        self.by_item.get(&item_key(it)).map(String::as_str)
    }
    /// `isMaterialItem(item)`.
    pub fn is_material_item(&self, it: &Item) -> bool {
        self.material_key_of_item(it).is_some()
    }

    fn lists(c: &Carried) -> [&[Item]; 3] {
        [&c.items, &c.bag_items, &c.wagon_items]
    }

    /// `heldOf(entity, key, { counter })`: the units the pack, bag and wagon hold; `counter` false leaves a counter's.
    pub fn held_of(&self, c: &Carried, key: &str, counter: bool) -> f64 {
        Self::lists(c)
            .iter()
            .flat_map(|l| l.iter())
            .filter(|it| self.material_key_of_item(it) == Some(key) && (counter || !counter_piece(it)))
            .map(|it| it.num("stackCount").unwrap_or(1.0))
            .fold(0.0, |a, b| a + b)
    }

    /// `heldKeysOf(entity)`: every material held, once, in the order first met.
    pub fn held_keys_of(&self, c: &Carried) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        for it in Self::lists(c).iter().flat_map(|l| l.iter()) {
            if let Some(k) = self.material_key_of_item(it) {
                if !keys.iter().any(|x| x == k) {
                    keys.push(k.into());
                }
            }
        }
        keys
    }

    /// `unitKgOf(key)`: one unit's weight as the pack weighs it.
    pub fn unit_kg_of(&self, key: &str, cc: bool) -> f64 {
        mint_material_item(self.rules, key, cc).map_or(0.0, |it| self.rules.effective_unit_weight_kg(&it))
    }

    /// `bagWeight(entity)`.
    pub fn bag_weight(&self, c: &Carried) -> f64 {
        self.rules.total_weight(&c.bag_items)
    }

    fn carried(&self, c: &Carried) -> f64 {
        self.rules.carried_weight(&c.items, c.gold_pieces)
    }

    /// `roomFor(entity, key)`: the units that fit in the bag (while the pack holds one) and then the pack.
    pub fn room_for(&self, c: &Carried, key: &str, max_kg: f64, cc: bool) -> f64 {
        let kg = self.unit_kg_of(key, cc);
        let max = crate::js::jsmath::max;
        let in_bag = if has_bag(&c.items) {
            max(0.0, can_hold_amount(CARRIED_MAX, kg, BAG_KG_LIMIT, self.bag_weight(c)))
        } else {
            0.0
        };
        let in_pack = max(0.0, can_hold_amount(CARRIED_MAX, kg, max_kg, self.carried(c)));
        crate::js::jsmath::min(CARRIED_MAX, in_bag + in_pack)
    }

    /// `mintCarried(entity, key, n, opts)`: `n` units into the bag while it has room, then the pack.
    #[allow(clippy::too_many_arguments)]
    pub fn mint_carried(
        &self,
        c: &mut Carried,
        key: &str,
        n: f64,
        max_kg: f64,
        cc: bool,
        slow_rot: bool,
        no_rot: bool,
    ) -> Minted {
        let mut out = Minted::default();
        if !crate::js::is_safe_integer(n) || n < 1.0 {
            return out;
        }
        if !withdrawable(key) {
            out.left = n;
            return out;
        }
        let kg = self.unit_kg_of(key, cc);
        let mut i = 0.0;
        while i < n {
            let Some(mut item) = mint_material_item(self.rules, key, cc) else {
                out.left += n - i;
                break;
            };
            if slow_rot {
                item.set("slowRot", Value::Bool(true));
            }
            if no_rot && key.starts_with("food:") {
                item.set("noRot", Value::Bool(true));
            }
            if has_bag(&c.items) && can_hold_amount(1.0, kg, BAG_KG_LIMIT, self.bag_weight(c)) >= 1.0 {
                self.rules.add_item(&mut c.bag_items, item, false);
                out.bag += 1.0;
            } else if can_hold_amount(1.0, kg, max_kg, self.carried(c)) >= 1.0 {
                self.rules.add_item(&mut c.items, item, false);
                out.pack += 1.0;
            } else {
                out.left += 1.0;
            }
            i += 1.0;
        }
        out
    }

    /// `giveCarried(entity, key, n, opts)`: every unit minted, what finds no room into the pack past its weight.
    /// Answers (bag, pack, over).
    #[allow(clippy::too_many_arguments)]
    pub fn give_carried(
        &self,
        c: &mut Carried,
        key: &str,
        n: f64,
        max_kg: f64,
        cc: bool,
        slow_rot: bool,
        no_rot: bool,
    ) -> (f64, f64, f64) {
        let got = self.mint_carried(c, key, n, max_kg, cc, slow_rot, no_rot);
        let over = if got.left > 0.0 && withdrawable(key) {
            withdraw_into_pack(self.rules, &mut c.items, key, got.left, cc, slow_rot, no_rot)
        } else {
            0.0
        };
        (got.bag, got.pack, over)
    }

    /// `takeCarried(entity, key, n, stamp, order, { counter })`: `n` units out of the bag, then the pack, then the
    /// wagon, each list from its end; a counter's pieces only when `counter`, and after the rest. Answers the units
    /// taken and the moves [`MaterialsBag::put_back`] undoes. A stamp writes the take into `bagTakes`.
    pub fn take_carried(
        &self,
        c: &mut Carried,
        key: &str,
        n: f64,
        stamp: Option<&str>,
        order: Option<&str>,
        counter: bool,
    ) -> (f64, Vec<Move>) {
        let mut moves = Vec::new();
        let mut left = crate::js::jsmath::max(0.0, f64::from(crate::js::to_int32(n)));
        let marks: &[bool] = if counter { &[false, true] } else { &[false] };
        for &marked in marks {
            for role in ["bag", "items", "wagon"] {
                let mut i = Self::list_len(c, role);
                while i > 0 && left > 0.0 {
                    i -= 1;
                    let list = Self::list_mut(c, role);
                    let it = &list[i];
                    if self.material_key_of_item(it) != Some(key) || counter_piece(it) != marked {
                        continue;
                    }
                    let count = it.num("stackCount").unwrap_or(1.0);
                    let take = crate::js::jsmath::min(left, count);
                    if take == count {
                        let item = list.remove(i);
                        moves.push(Move { role, item, count, whole: true });
                    } else {
                        list[i].set_num("stackCount", count - take);
                        moves.push(Move { role, item: list[i].clone(), count: take, whole: false });
                    }
                    left -= take;
                }
            }
        }
        let taken = moves.iter().fold(0.0, |a, m| a + m.count);
        if let Some(s) = stamp.filter(|s| !s.is_empty() && taken > 0.0) {
            let mut row = Map::new();
            row.insert("material".into(), Value::from(key));
            row.insert("qty".into(), Value::from(taken));
            if deposit_order_ok(order) {
                row.insert("order".into(), Value::from(order));
            }
            c.bag_takes.get_or_insert_with(Map::new).insert(s.into(), Value::Object(row));
        }
        (taken, moves)
    }

    /// `takeCarried`'s `back()`: each move put back by its list's role as read now (the bag's only while the pack
    /// still holds one); a split stack whose rest has gone comes back as a record of its own.
    pub fn put_back(&self, c: &mut Carried, moves: Vec<Move>, stamp: Option<&str>) {
        for m in moves.into_iter().rev() {
            let role = if m.role == "bag" && !has_bag(&c.items) { "items" } else { m.role };
            // The split piece is only ever in the list it was taken from, unchanged since but for this undo.
            let same_list = role == m.role;
            let list = Self::list_mut(c, role);
            if m.whole {
                self.rules.add_item(list, m.item, false);
            } else if let Some(at) = list.iter().rposition(|x| same_list && *x == m.item) {
                let n = list[at].num("stackCount").unwrap_or(1.0) + m.count;
                list[at].set_num("stackCount", n);
            } else {
                let mut it = m.item;
                it.set_num("stackCount", m.count);
                self.rules.add_item(list, it, false);
            }
        }
        if let (Some(s), Some(t)) = (stamp.filter(|s| !s.is_empty()), c.bag_takes.as_mut()) {
            t.remove(s);
        }
    }

    /// `bagStoreRefusal(item)`: only a material goes in the bag; None lets the wagon's ladder decide.
    pub fn bag_store_refusal(&self, it: &Item) -> Option<(&'static str, &'static str)> {
        (!self.is_material_item(it)).then_some(("bagOnlyMaterials", ONLY_MATERIALS_TEXT))
    }

    /// `emptyBagIntoPack(entity)`: what is no material first, then the rest, each as much as the pack's weight takes.
    /// Answers (moved, left) in units.
    pub fn empty_bag_into_pack(&self, c: &mut Carried, max_kg: f64) -> (f64, f64) {
        let (mut moved, mut left) = (0.0, 0.0);
        if c.bag_items.is_empty() {
            return (moved, left);
        }
        // A stable sort: the pieces that are no material first, each group in the bag's order.
        let mut order: Vec<Item> = c.bag_items.clone();
        order.sort_by_key(|it| self.is_material_item(it));
        for it in order {
            let count = it.num("stackCount").unwrap_or(1.0);
            let kg = self.rules.effective_unit_weight_kg(&it);
            let fit = if kg > 0.0 {
                let room = can_hold_amount(count, kg, max_kg, self.carried(c));
                crate::js::jsmath::max(0.0, crate::js::jsmath::min(count, room))
            } else {
                count
            };
            if fit >= count {
                if let Some(at) = c.bag_items.iter().position(|x| *x == it) {
                    c.bag_items.remove(at);
                }
                self.rules.add_item(&mut c.items, it, false);
            } else if fit > 0.0 {
                if let Some(at) = c.bag_items.iter().position(|x| *x == it) {
                    c.bag_items[at].set_num("stackCount", count - fit);
                }
                let mut part = it;
                part.set_num("stackCount", fit);
                self.rules.add_item(&mut c.items, part, false);
            }
            moved += fit;
            left += count - fit;
        }
        (moved, left)
    }

    fn list_len(c: &Carried, role: &str) -> usize {
        match role {
            "bag" => c.bag_items.len(),
            "wagon" => c.wagon_items.len(),
            _ => c.items.len(),
        }
    }
    fn list_mut<'c>(c: &'c mut Carried, role: &str) -> &'c mut Vec<Item> {
        match role {
            "bag" => &mut c.bag_items,
            "wagon" => &mut c.wagon_items,
            _ => &mut c.items,
        }
    }
}

/// `bagTakesOf(entity)`: the deposits' stamps the save holds.
pub fn bag_takes_of(v: &Value) -> Value {
    match v.get("bagTakes") {
        Some(t @ Value::Object(_)) => t.clone(),
        Some(t @ Value::Array(_)) => t.clone(),
        _ => Value::Object(Map::new()),
    }
}
