//! `src/systems/smithItems.js`, the repair kits and the craft's words: which pieces a kit mends and in what order, a
//! kit used (a quarter of the piece's condition, a field kit's 15%, never past its ceiling), the kit's answer, the
//! field kit's loot roll, and what a craft says it made.
//!
//! Left out, waiting on JS no crate ports yet: the mint (`mintPiece`, `garmentItem`, `jewelItem`, `asMinted`,
//! `pieceOfRecipe`), the temper and the Reforge (`temperItem`, `reforgeItem`) - they read `recipeLaw.js` RECIPES,
//! `temperLaw.js`, `productRecord.js` and `masterLaw.js`. A found piece's mark (`foundMark.js` creditOwnMend) and the
//! mend's told line are the host's (`credit`); an item's long name is dfo-items' (`name`).

use std::cmp::Ordering;

use dfo_items::item::Item;
use dfo_items::value::{condition_percentage, condition_share, mend_order};
use dfo_motor::jsmath::{ceil, floor, min};
use serde_json::{json, Value};

/// `recipeLaw.js` REPAIR_KIT_TEMPLATE.
pub const REPAIR_KIT_TEMPLATE: f64 = 692.0;
/// `inventory.js` ARROW_TEMPLATE.
pub const ARROW_TEMPLATE: f64 = 131.0;
/// `recipeLaw.js` ARMOR_CHAIN, ARMOR_PLATE: an armour's material is its kind's bits plus its metal.
pub const ARMOR_CHAIN: f64 = 256.0;
pub const ARMOR_PLATE: f64 = 512.0;
pub const KIT_REPAIR: f64 = 0.25;
pub const FIELD_KIT_REPAIR: f64 = 0.15;
pub const KIT_CEILING: f64 = 0.75;
pub const KIT_CEILING_HIGH: f64 = 0.9;
pub const KIT_HIGH_QUALITY: f64 = 3.0;
pub const MASTERWORK: f64 = 4.0;
pub const QUALITY_NAMES: [&str; 5] = ["Crude", "Standard", "Fine", "Superior", "Masterwork"];
const METALS: [&str; 10] =
    ["Iron", "Steel", "Silver", "Elven", "Dwarven", "Mithril", "Adamantium", "Ebony", "Orcish", "Daedric"];
pub const FIELD_KIT_PILE_CHANCE: f64 = 6.0;
pub const FIELD_KIT_ENEMY_CHANCE: f64 = 3.0;

pub const KIT_CEILING_TEXT: &str = "A kit mends nothing past three quarters. A smith can do the rest.";
pub const KIT_CEILING_HIGH_TEXT: &str = "Even a Superior kit mends nothing past nine tenths. A smith can do the rest.";
pub const MEND_WHICH_TEXT: &str = "Mend which?";
pub const TEMPER_MOVED_TEXT: &str = "That piece has changed. Look again.";
pub const CRAFT_KEPT_TEXT: &str =
    "The anvil rang, but the realm has not answered yet. Your work is kept and will be made when it does.";
pub const BENCH_KEPT_TEXT: &str =
    "The shavings fell, but the realm has not answered yet. Your work is kept and will be made when it does.";
pub const LOOM_KEPT_TEXT: &str =
    "The last stitch was pulled, but the realm has not answered yet. Your work is kept and will be made when it does.";
pub const MASON_KEPT_TEXT: &str =
    "The last chip fell, but the realm has not answered yet. Your work is kept and will be made when it does.";
pub const COOK_KEPT_TEXT: &str =
    "The last pan came off the fire, but the realm has not answered yet. Your dish is kept and will be made when it does.";
pub const JEWEL_KEPT_TEXT: &str =
    "The last facet caught the light, but the realm has not answered yet. Your piece is kept and will be made when it does.";

fn n(it: &Item, k: &str) -> Option<f64> {
    it.get(k).and_then(Value::as_f64)
}
fn int(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite() && x.fract() == 0.0)
}
fn group(it: &Item) -> Option<&str> {
    it.get("group").and_then(Value::as_str)
}
fn is_field_kit(kit: &Item) -> bool {
    kit.get("fieldKit") == Some(&Value::Bool(true))
}

/// The metal a kit mends: `None` a field kit's any; else its own (a NaN metal mends nothing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KitMetal {
    Any,
    Metal(f64),
}

fn metal_of(kit: &Item) -> KitMetal {
    if is_field_kit(kit) {
        KitMetal::Any
    } else {
        KitMetal::Metal(n(kit, "kitMetal").unwrap_or(f64::NAN))
    }
}

/// `kitReach(kit)`: a Superior or Masterwork kit's nine tenths, any other's three quarters.
pub fn kit_reach(kit: Option<&Item>) -> f64 {
    if int(kit.and_then(|k| n(k, "quality"))).is_some_and(|q| q >= KIT_HIGH_QUALITY) {
        KIT_CEILING_HIGH
    } else {
        KIT_CEILING
    }
}

/// `kitMends(m, item)`: a weapon of the metal, a plate piece of it, Steel's chain too; a field kit any weapon or
/// armour; never an arrow.
pub fn kit_mends(m: KitMetal, item: Option<&Item>) -> bool {
    let Some(it) = item else { return false };
    if n(it, "templateIndex") == Some(ARROW_TEMPLATE) {
        return false;
    }
    let max_ok = crate::js::gt(it.get("maxCondition"), Some(&json!(0)));
    match m {
        KitMetal::Any => max_ok && matches!(group(it), Some("Weapons" | "Armor")),
        KitMetal::Metal(m) => {
            if int(Some(m)).is_none() || !max_ok {
                return false;
            }
            let mat = n(it, "material");
            match group(it) {
                Some("Weapons") => mat == Some(m),
                Some("Armor") => mat == Some(ARMOR_PLATE + m) || (m == 1.0 && mat == Some(ARMOR_CHAIN)),
                _ => false,
            }
        }
    }
}

/// `kitCeiling(it, kit)`: the condition no kit mends the piece past.
pub fn kit_ceiling(it: &Item, kit: Option<&Item>) -> f64 {
    floor(it.arith("maxCondition") * kit_reach(kit))
}

/// `kitGives(it, kit)`: whether the kit has more than a hundredth of the piece's condition to give it.
pub fn kit_gives(it: &Item, kit: Option<&Item>) -> bool {
    kit_ceiling(it, kit) - it.arith("currentCondition") > floor(it.arith("maxCondition") / 100.0)
}

fn is_kit(kit: &Item) -> bool {
    n(kit, "templateIndex") == Some(REPAIR_KIT_TEMPLATE)
}

/// `repairKitTargets(kit, items)`: the indices of the pieces in `items` the kit could mend (`kit_at` the kit's own
/// place there, never a target), worn first, then the lowest share of condition.
pub fn repair_kit_targets(kit: &Item, kit_at: Option<usize>, items: &[Item]) -> Vec<usize> {
    if !is_kit(kit) {
        return Vec::new();
    }
    let m = metal_of(kit);
    let mut out: Vec<usize> = (0..items.len())
        .filter(|&i| Some(i) != kit_at && kit_mends(m, Some(&items[i])) && kit_gives(&items[i], Some(kit)))
        .collect();
    out.sort_by(|&a, &b| mend_order(&items[a], &items[b]).partial_cmp(&0.0).unwrap_or(Ordering::Equal));
    out
}

/// A kit's mend (`item` the piece's index in its list before the kit was taken out): the piece's share and the card's percentages before and after.
#[derive(Debug, Clone, PartialEq)]
pub struct Mended {
    pub item: usize,
    pub before: f64,
    pub after: f64,
    pub from: f64,
    pub to: f64,
}

/// `useRepairKit(kit, items, { target, pack })`: the aimed piece of `pack` (or the first target) mended, the kit at
/// `kit_at` taken out of `items`; None (the kit kept) when nothing wants mending or the aim is no target. `pack`
/// None is `items` itself.
pub fn use_repair_kit(
    kit: &Item,
    items: &mut Vec<Item>,
    kit_at: Option<usize>,
    target: Option<usize>,
    pack: Option<&mut Vec<Item>>,
    credit: &mut dyn FnMut(&mut Item, f64),
) -> Option<Mended> {
    let same = pack.is_none();
    let mut own_pack;
    let pack: &mut Vec<Item> = match pack {
        Some(p) => p,
        None => {
            own_pack = std::mem::take(items);
            &mut own_pack
        }
    };
    let want = repair_kit_targets(kit, if same { kit_at } else { None }, pack);
    let pick = match target {
        None => want.first().copied(),
        Some(t) => want.contains(&t).then_some(t),
    };
    let result = pick.map(|i| {
        let it = &mut pack[i];
        let (before, from, was) = (condition_share(it), condition_percentage(it), it.arith("currentCondition"));
        let share = if is_field_kit(kit) { FIELD_KIT_REPAIR } else { KIT_REPAIR };
        let now = min(kit_ceiling(it, Some(kit)), was + ceil(it.arith("maxCondition") * share));
        it.0.insert("currentCondition".into(), crate::js::number(now));
        credit(it, was);
        Mended { item: i, before, after: condition_share(it), from, to: condition_percentage(it) }
    });
    if same {
        *items = std::mem::take(pack);
    }
    if result.is_some() {
        if let Some(i) = kit_at.filter(|&i| i < items.len()) {
            items.remove(i);
        }
    }
    result
}

/// `kitCeilingText(kit)`: the refusal the kit's own reach says.
pub fn kit_ceiling_text(kit: Option<&Item>) -> &'static str {
    if kit_reach(kit) == KIT_CEILING {
        KIT_CEILING_TEXT
    } else {
        KIT_CEILING_HIGH_TEXT
    }
}

/// `kitMetalName(kit)`: the kit's metal's word.
pub fn kit_metal_name(kit: Option<&Item>) -> &'static str {
    kit.and_then(|k| n(k, "kitMetal"))
        .filter(|m| m.fract() == 0.0 && *m >= 0.0)
        .and_then(|m| METALS.get(m as usize).copied())
        .unwrap_or("its metal")
}

/// `kitHeldBack`: the pieces of the kit's metal held back at its ceiling (worn below whole, nothing to give).
fn kit_held_back(kit: &Item, kit_at: Option<usize>, items: &[Item]) -> usize {
    if !is_kit(kit) {
        return 0;
    }
    let m = metal_of(kit);
    (0..items.len())
        .filter(|&i| {
            let it = &items[i];
            Some(i) != kit_at
                && kit_mends(m, Some(it))
                && crate::js::lt(it.get("currentCondition"), it.get("maxCondition"))
                && !kit_gives(it, Some(kit))
        })
        .count()
}

/// `mendTargetLabel(it)`: "Iron Longsword 42% (worn)".
pub fn mend_target_label(it: &Item, name: &dyn Fn(&Item) -> String) -> String {
    let worn = if it.get("equipSlot").is_some_and(|v| !v.is_null()) { " (worn)" } else { "" };
    format!("{} {}%{worn}", name(it), crate::js::number_to_string(condition_percentage(it)))
}

/// `repairKitUse`'s answer.
#[derive(Debug, Clone, PartialEq)]
pub enum KitUse {
    /// More than one piece to choose from (or one, with others held back): the chooser's targets and their rows.
    Choose { targets: Vec<usize>, title: &'static str, labels: Vec<String> },
    /// The kit's line; `refused` when it was kept.
    Said { text: String, refused: bool },
}

/// `repairKitUse(item, collection, { target, chooseTarget, localItems })`: a kit used from the pack. `local` the
/// player's own pack when the kit lives elsewhere (None: `items`).
#[allow(clippy::too_many_arguments)]
pub fn repair_kit_use(
    kit: &Item,
    items: &mut Vec<Item>,
    kit_at: Option<usize>,
    target: Option<usize>,
    choose_target: bool,
    mut local: Option<&mut Vec<Item>>,
    name: &dyn Fn(&Item) -> String,
    credit: &mut dyn FnMut(&mut Item, f64),
) -> KitUse {
    let pack_kit_at = if local.is_some() { None } else { kit_at };
    if choose_target && target.is_none() {
        let pack: &[Item] = local.as_deref().map_or(items.as_slice(), |l| l.as_slice());
        let targets = repair_kit_targets(kit, pack_kit_at, pack);
        if targets.len() > 1 || (targets.len() == 1 && kit_held_back(kit, pack_kit_at, pack) > 0) {
            let labels = targets.iter().map(|&i| mend_target_label(&pack[i], name)).collect();
            return KitUse::Choose { targets, title: MEND_WHICH_TEXT, labels };
        }
    }
    let done = use_repair_kit(kit, items, kit_at, target, local.as_deref_mut(), credit);
    let pack: &[Item] = local.as_deref().map_or(items.as_slice(), |l| l.as_slice());
    let Some(done) = done else {
        // the kit kept: still at its place in `items`
        let held = kit_held_back(kit, pack_kit_at, pack) > 0;
        let text = if held {
            kit_ceiling_text(Some(kit)).to_string()
        } else if is_field_kit(kit) {
            "Nothing here wants mending.".into()
        } else {
            format!("Nothing of {} here wants mending.", kit_metal_name(Some(kit)))
        };
        return KitUse::Said { text, refused: true };
    };
    let it = &pack[if local.is_none() && kit_at.is_some_and(|k| k < done.item) { done.item - 1 } else { done.item }];
    let long = name(it);
    let named = it.get("maker").and_then(Value::as_str).is_some_and(|m| long.starts_with(&format!("{m}'s ")));
    let num = crate::js::number_to_string;
    KitUse::Said {
        text: format!(
            "{} is mended: {}% to {}%.",
            if named { long } else { format!("The {long}") },
            num(done.from),
            num(done.to)
        ),
        refused: false,
    }
}

/// `mintFieldRepairKit`'s own fields over the minted Repair Kit row: its name, the field mark, its worth.
pub fn field_kit_fields(item: &mut Item) {
    item.0.insert("name".into(), json!("Field Repair Kit"));
    item.0.insert("fieldKit".into(), json!(true));
    item.0.insert("value".into(), json!(15));
}

/// `maybeAddFieldKit(items, pct, rolls)`: one roll of `pct` percent; on a hit a field kit (`mint`) into `items`.
pub fn maybe_add_field_kit(
    items: &mut Vec<Item>,
    pct: f64,
    rolls: &mut dyn FnMut() -> f64,
    mint: &dyn Fn() -> Item,
) -> bool {
    if !(rolls() * 100.0 < pct) {
        return false;
    }
    items.push(mint());
    true
}

fn vowel(s: &str) -> bool {
    s.starts_with(['A', 'E', 'I', 'O', 'U'])
}

/// `craftedText(pieces)`: what a craft says it made. `is_dish` the fire's dishes (cookItems.js).
pub fn crafted_text(pieces: &[Item], name: &dyn Fn(&Item) -> String) -> String {
    let Some(it) = pieces.first() else { return "You made nothing.".into() };
    let iname = it.get("name").map(crate::js::value_to_string).unwrap_or_else(|| "undefined".into());
    if dfo_sysa::cook_items::is_dish(&Value::Object(it.0.clone())) {
        return if pieces.len() > 1 {
            format!("You cooked {} servings of {iname}", pieces.len())
        } else {
            format!("You cooked {} {iname}", if vowel(&iname) { "an" } else { "a" })
        };
    }
    let stack = it.get("stackCount").filter(|v| !v.is_null());
    if crate::js::gt(Some(stack.unwrap_or(&json!(1))), Some(&json!(1))) {
        return format!("You made {} {}s", crate::js::value_to_string(stack.unwrap_or(&json!(1))), name(it));
    }
    let long = name(it);
    let maker = it.get("maker").and_then(Value::as_str).filter(|m| !m.is_empty());
    let marked =
        maker.is_some() && (n(it, "quality") == Some(MASTERWORK) || it.get("marked") == Some(&Value::Bool(true)));
    let word = match int(n(it, "quality")) {
        Some(q) if !marked => {
            let w = if q >= 0.0 { QUALITY_NAMES.get(q as usize).copied() } else { None };
            format!("{} ", w.unwrap_or("undefined"))
        }
        _ => String::new(),
    };
    let one = if marked {
        long.clone()
    } else {
        let lead = if word.is_empty() { &long } else { &word };
        format!("{} {word}{long}", if vowel(lead) { "an" } else { "a" })
    };
    if group(it) == Some("Furniture") {
        return format!("You made {one}. It waits in your things until you place it in a room");
    }
    if pieces.len() > 1 {
        format!("You made {} {long}s", pieces.len())
    } else {
        format!("You made {one}")
    }
}

/// `storedText(name, count)`: a siege work's kits go to the Stores.
pub fn stored_text(name: &str, count: f64) -> String {
    if count > 1.0 {
        format!("You made {} {name}s. They wait in your Stores", crate::js::number_to_string(count))
    } else {
        format!("You made a {name}. It waits in your Stores")
    }
}
