//! The Item Maker's pickers (src/systems/enchantmentCatalogue.js): the settings a row is made of, a bound soul's forced rows, the
//! exclusions, the primary list and the secondary choice, a pick with its room check, and a row's removal. The costs,
//! the soul sets and the window's flags are dfo-items' (`LawData`); the names a secondary list prints and sorts by are
//! the caller's (`enchantmentParams(type)`: the skill, soul and spell names in the player's language).

use dfo_items::js;
use dfo_items::lawdata::{CostRow, LawData};
use serde_json::{json, Value};

/// `PARAM_NONE`: a single-cost effect's one param.
pub const PARAM_NONE: f64 = -1.0;

/// `enchantmentTypes()`: ENCHANTMENT_COSTS' keys, in the JS table's order (the pickers list them so).
pub const ENCHANTMENT_TYPES: [&str; 24] = [
    "BadReactionsFrom",
    "BadRepWith",
    "ExtraSpellPts",
    "GoodRepWith",
    "HealthLeech",
    "ImprovesTalents",
    "IncreasedWeightAllowance",
    "ItemDeteriorates",
    "LowDamageVs",
    "PotentVs",
    "RegensHealth",
    "SoulBound",
    "UserTakesDamage",
    "VampiricEffect",
    "AbsorbsSpells",
    "ExtraWeight",
    "FeatherWeight",
    "RepairsObjects",
    "StrengthensArmor",
    "WeakensArmor",
    "EnhancesSkill",
    "CastWhenUsed",
    "CastWhenHeld",
    "CastWhenStrikes",
];

/// `NO_ROOM_IN_ITEM`.
pub const NO_ROOM_IN_ITEM: &str = "There is no room in the item for these enchantments.";

/// `ITEM_MAKER_FLAGS` the pickers read.
const ALLOW_MULTIPLE_PRIMARY: &str = "AllowMultiplePrimaryInstances";
const ALLOW_MULTIPLE_SECONDARY: &str = "AllowMultipleSecondaryInstances";
const ALPHA_SORT_SECONDARY: &str = "AlphaSortSecondaryList";
const WEAPON_ONLY: &str = "WeaponOnly";

/// The reputation pair's `allParam` (ENCHANTMENT_EXCLUSIONS): "All".
const ALL_PARAM: f64 = 5.0;

fn row(kind: &str) -> Option<&'static CostRow> {
    LawData::get().enchant_costs.get(kind)
}

/// `allCosts(row)`: every cost an effect can charge.
fn all_costs(kind: &str) -> Vec<Option<f64>> {
    match row(kind) {
        None => Vec::new(),
        Some(r) => match (&r.costs, &r.spells) {
            (Some(c), _) => c.iter().map(|x| Some(*x)).collect(),
            (None, Some(s)) => s.iter().map(|(_, c)| Some(*c)).collect(),
            _ => vec![r.cost],
        },
    }
}

/// `isSideEffect(type)`: every cost at most 0 and one below.
pub fn is_side_effect(kind: &str) -> bool {
    let c = all_costs(kind);
    !c.is_empty() && c.iter().all(|x| x.is_some_and(|x| x <= 0.0)) && c.iter().any(|x| x.is_some_and(|x| x < 0.0))
}

/// `isPower(type)`: every cost at least 0 and one above.
pub fn is_power(kind: &str) -> bool {
    let c = all_costs(kind);
    !c.is_empty() && c.iter().all(|x| x.is_some_and(|x| x >= 0.0)) && c.iter().any(|x| x.is_some_and(|x| x > 0.0))
}

/// `enchantmentParamValues(type)`: every param an effect mints, in mint order.
pub fn enchantment_param_values(kind: &str) -> Vec<f64> {
    let Some(r) = row(kind) else { return Vec::new() };
    if let Some(c) = &r.costs {
        return (0..c.len()).map(|i| i as f64).collect();
    }
    if let Some(s) = &r.spells {
        return s.iter().map(|(id, _)| *id).collect();
    }
    if let Some(d) = r.domain {
        return (0..d.max(0.0) as usize).map(|i| i as f64).collect();
    }
    vec![PARAM_NONE]
}

/// `enchantmentKey(type, param)`.
pub fn enchantment_key(kind: &str, param: f64) -> String {
    format!("{kind}:{}", dfo_js::num_str(param))
}

/// One enchantment as the item maker lists it (`enchantmentSettings`): `parent` is the key of the row that dragged it in,
/// or the number 0 for a chosen one.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub kind: String,
    pub param: f64,
    pub enchant_cost: f64,
    pub parent: Value,
    pub key: String,
}

impl Settings {
    /// The JS record: `{ type, param, enchantCost, parentEnchantment, key }`.
    pub fn to_value(&self) -> Value {
        json!({ "type": self.kind, "param": js::number(self.param), "enchantCost": js::number(self.enchant_cost),
                "parentEnchantment": self.parent, "key": self.key })
    }

    /// A row as the JS reads it from a list: its `type`, `param`, `key` and `parentEnchantment`.
    pub fn of(v: &Value) -> Settings {
        Settings {
            kind: v.get("type").and_then(Value::as_str).unwrap_or("").into(),
            param: v.get("param").and_then(Value::as_f64).unwrap_or(f64::NAN),
            enchant_cost: v.get("enchantCost").and_then(Value::as_f64).unwrap_or(f64::NAN),
            parent: v.get("parentEnchantment").cloned().unwrap_or(Value::Null),
            key: v.get("key").and_then(Value::as_str).unwrap_or("").into(),
        }
    }
}

/// `enchantmentSettings(type, param, { parent })`: `None` for a param the effect never mints; `param` `None` is the
/// effect's first.
pub fn enchantment_settings(kind: &str, param: Option<f64>, parent: Value) -> Option<Settings> {
    let cost = dfo_items::enchant::enchantment_cost(kind, param.map(js::number).as_ref())?;
    let p = param.or_else(|| enchantment_param_values(kind).first().copied()).unwrap_or(f64::NAN);
    Some(Settings { kind: kind.into(), param: p, enchant_cost: cost, parent, key: enchantment_key(kind, p) })
}

fn chosen(kind: &str, param: f64) -> Option<Settings> {
    enchantment_settings(kind, Some(param), json!(0))
}

/// `forcedEnchantments(type, param)`: a bound soul's forced rows, split by their cost (above 0 a power), each marked
/// with the soul's key; `None` for anything but a soul with a set.
pub fn forced_enchantments(kind: &str, param: f64) -> Option<(Vec<Settings>, Vec<Settings>)> {
    if kind != "SoulBound" {
        return None;
    }
    let set = LawData::get().soul_forced.get(&dfo_js::num_str(param))?;
    let parent = Value::from(enchantment_key(kind, param));
    let (mut powers, mut sides) = (Vec::new(), Vec::new());
    for c in set {
        if let Some(s) = enchantment_settings(&c.kind, Some(c.param), parent.clone()) {
            if s.enchant_cost > 0.0 {
                powers.push(s)
            } else {
                sides.push(s)
            }
        }
    }
    Some((powers, sides))
}

/// `pickEnchantment`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// `{ kind: 'noRoom', text }`.
    NoRoom,
    /// `{ kind: 'add', settings, powers, sideEffects }`: the row and its forced children.
    Add { settings: Settings, powers: Vec<Settings>, sides: Vec<Settings> },
}

/// `pickEnchantment(type, param, { powers, sideEffects })`: the row, with a bound soul's room checked; `None` for a
/// param the effect never mints.
pub fn pick_enchantment(kind: &str, param: f64, powers: &[Settings], sides: &[Settings]) -> Option<Pick> {
    let settings = chosen(kind, param)?;
    let forced = forced_enchantments(kind, param);
    if let Some((p, s)) = &forced {
        if powers.len() + sides.len() + p.len() + s.len() + 1 > 10 {
            return Some(Pick::NoRoom);
        }
    }
    let (powers, sides) = forced.unwrap_or_default();
    Some(Pick::Add { settings, powers, sides })
}

/// `removeEnchantment(list, key, parent)`: the row out, and a chosen row's forced children with it.
pub fn remove_enchantment(list: &[Settings], key: &str, parent: &Value) -> Vec<Settings> {
    let zero = json!(0);
    let parent_of = |e: &Settings| if e.parent.is_null() { zero.clone() } else { e.parent.clone() };
    let chosen_row = js::strict_eq(Some(parent), Some(&zero));
    list.iter()
        .filter(|e| {
            !(e.key == key && js::strict_eq(Some(&parent_of(e)), Some(parent)))
                && (!chosen_row || e.parent.as_str() != Some(key))
        })
        .cloned()
        .collect()
}

/// `isExclusiveTo(type, list, param)`: `param` `None` is the primary stage.
pub fn is_exclusive_to(kind: &str, list: &[Settings], param: Option<f64>) -> bool {
    let Some(rule) = LawData::get().exclusions.get(kind) else { return false };
    let all = matches!(kind, "GoodRepWith" | "BadRepWith");
    for e in list {
        if all && e.kind == kind {
            if e.param == ALL_PARAM {
                return true;
            }
            if param.is_some() && e.param != ALL_PARAM && param == Some(ALL_PARAM) {
                return true;
            }
        }
        if rule.pairs.contains(&e.kind) {
            return true;
        }
        if param.is_some() && rule.same_param.contains(&e.kind) && Some(e.param) == param {
            return true;
        }
    }
    false
}

/// A secondary picker's row: its param, its label and its settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub param: f64,
    pub label: String,
    pub settings: Option<Settings>,
}

/// `primaryPick`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Primary {
    /// `{ kind: 'add', settings }`: the one setting, added straight.
    Add(Option<Settings>),
    /// `{ kind: 'choose', options }`: the secondary picker's rows.
    Choose(Vec<Choice>),
}

/// The lists a pick is judged against: the powers and side effects so far, and the trapped souls (`None` asks not).
pub struct Lists<'a> {
    pub powers: &'a [Settings],
    pub sides: &'a [Settings],
    pub souls: Option<&'a [f64]>,
}

/// `primaryPick(type, { powers, sideEffects, selectingPowers, souls })`. `labels` is `enchantmentParams(type)`.
pub fn primary_pick(kind: &str, l: &Lists, selecting_powers: bool, labels: &[String]) -> Option<Primary> {
    let mut params: Vec<(f64, String)> = enchantment_param_values(kind)
        .into_iter()
        .enumerate()
        .map(|(i, p)| (p, labels.get(i).cloned().unwrap_or_else(|| dfo_js::num_str(p))))
        .collect();
    if kind == "SoulBound" {
        if let Some(souls) = l.souls {
            params.retain(|(p, _)| souls.contains(p));
        }
    }
    if params.is_empty() {
        return None;
    }
    if params.len() == 1 && kind != "SoulBound" {
        return Some(Primary::Add(chosen(kind, params[0].0)));
    }
    let own = if selecting_powers { l.powers } else { l.sides };
    let mut options: Vec<Choice> =
        params.into_iter().map(|(param, label)| Choice { param, settings: chosen(kind, param), label }).collect();
    if dfo_items::enchant::has_maker_flag(kind, ALPHA_SORT_SECONDARY) {
        options.sort_by(|a, b| dfo_js::utf16_cmp(&a.label, &b.label));
    }
    let many = dfo_items::enchant::has_maker_flag(kind, ALLOW_MULTIPLE_SECONDARY);
    options.retain(|o| {
        if !many && own.iter().any(|e| e.kind == kind && e.param == o.param) {
            return false;
        }
        !(is_exclusive_to(kind, l.powers, Some(o.param)) || is_exclusive_to(kind, l.sides, Some(o.param)))
    });
    Some(Primary::Choose(options))
}

/// `primaryPickerList(selectingPowers, { item, powers, sideEffects, souls })`: the effects the primary picker offers.
/// `weapon` is `item?.group === 'Weapons'`; `labels(type)` is `enchantmentParams(type)`.
pub fn primary_picker_list(
    selecting_powers: bool,
    weapon: bool,
    l: &Lists,
    labels: &dyn Fn(&str) -> Vec<String>,
) -> Vec<&'static str> {
    let own = if selecting_powers { l.powers } else { l.sides };
    ENCHANTMENT_TYPES
        .into_iter()
        .filter(|k| if selecting_powers { is_power(k) } else { is_side_effect(k) })
        .filter(|&kind| {
            if kind == "SoulBound" && l.souls.is_some_and(<[f64]>::is_empty) {
                return false;
            }
            if !dfo_items::enchant::has_maker_flag(kind, ALLOW_MULTIPLE_PRIMARY) && own.iter().any(|e| e.kind == kind) {
                return false;
            }
            if dfo_items::enchant::has_maker_flag(kind, WEAPON_ONLY) && !weapon {
                return false;
            }
            if is_exclusive_to(kind, l.powers, None) || is_exclusive_to(kind, l.sides, None) {
                return false;
            }
            !matches!(primary_pick(kind, l, selecting_powers, &labels(kind)), Some(Primary::Choose(o)) if o.is_empty())
        })
        .collect()
}
