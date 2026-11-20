//! The item maker's ladder as the window shows it, from `src/systems/enchanting.js` (DFU DaggerfallItemMakerWindow):
//! an item's enchantment power, the points and gold the chosen rows cost, and the two decisions (open a picker,
//! enchant). The rows' costs are the enchantment catalogue's (src/systems/enchantmentCatalogue.js), a crafted jewel's points the
//! jeweller's (src/net/recipeLaw.js); a home decides the enchant. An item is read as the JS reads it, a loose JSON object.

use dfo_sheet::js;
use dfo_sheet::jsval::value_to_js_string;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

/// The rows a list holds before the picker buttons refuse (SetEnchantments' maxEnchantments).
pub const MAX_ENCHANTMENTS: usize = 10;
/// GetTotalGoldCost's scale.
pub const GOLD_PER_ENCHANTMENT_POINT: f64 = 10.0;

pub const NOT_ENOUGH_GOLD_TO_ENCHANT: &str = "You do not have the gold to properly pay the enchanter.";
pub const BEYOND_ITEM_LIMIT: &str = "You cannot enchant this item beyond its limit.";
pub const ITEM_ENCHANTED: &str = "The item has been enchanted.";
pub const ITEM_MUST_BE_SELECTED: &str = "An item must be selected to be enchanted.";
pub const NO_ENCHANTMENTS_PREPARED: &str = "You have not prepared enchantments for this item.";
pub const CANNOT_ENCHANT_MORE_POWERS: &str = "You cannot enchant this item with any more powers.";
pub const NO_MORE_SIDE_EFFECTS: &str = "No further side-effects may be enchanted in this item.";
pub const AETHERIC_TAKES_NO_ENCHANTMENT: &str = "An Aetheric piece takes no enchantment.";
pub const SOUL_GONE: &str = "That soul is no longer in your pack.";

/// `weaponEnchantmentMultiplier(material)`: Steel's 0 for a material the switch does not name.
pub fn weapon_enchantment_multiplier(material: f64) -> f64 {
    match material {
        0.0 => -0.25,
        2.0 | 6.0 => 0.75,
        3.0 | 5.0 => 0.25,
        4.0 => 0.5,
        7.0 => 1.0,
        8.0 => 1.5,
        9.0 => 2.0,
        _ => 0.0,
    }
}

/// `armorEnchantmentMultiplier(material)`: the base set (Leather, Chain, Chain2, Steel) and anything unnamed 0.
pub fn armor_enchantment_multiplier(material: f64) -> f64 {
    match material {
        512.0 => -0.25,
        514.0 | 518.0 => 0.75,
        515.0 | 517.0 => 0.25,
        516.0 => 0.5,
        519.0 => 1.0,
        520.0 => 1.5,
        521.0 => 2.0,
        _ => 0.0,
    }
}

/// `itemEnchantmentPower`'s last step: base points plus the material's share, floored, for a weapon or armour.
/// `group` is the item's ItemGroups name. [`item_enchantment_power_of`] finds the base and an RRI class's own rule.
pub fn item_enchantment_power(base_power: f64, group: &str, material: f64) -> f64 {
    let m = match group {
        "Weapons" => weapon_enchantment_multiplier(material),
        "Armor" => armor_enchantment_multiplier(material),
        _ => 0.0,
    };
    base_power + (base_power * m).floor()
}

/// One chosen row as the maker's lists hold it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// The catalogue's point cost; None reads 0.
    pub enchant_cost: Option<f64>,
    /// A forced row (one a chosen row dragged in) has a parent.
    pub forced: bool,
    /// A Soul Bound row's soul.
    pub soul: Option<String>,
}

/// `enchantmentListCost`: the rows' points, forced rows left out unless `count_forced`.
pub fn enchantment_list_cost(list: &[Row], count_forced: bool) -> f64 {
    list.iter().filter(|r| count_forced || !r.forced).fold(0.0, |s, r| s + r.enchant_cost.unwrap_or(0.0))
}

/// `totalEnchantmentCost`: both lists' points, forced rows left out.
pub fn total_enchantment_cost(powers: &[Row], sides: &[Row]) -> f64 {
    enchantment_list_cost(powers, false) + enchantment_list_cost(sides, false)
}

/// `totalGoldCost`: the powers alone, forced rows in, times ten.
pub fn total_gold_cost(powers: &[Row]) -> f64 {
    enchantment_list_cost(powers, true) * GOLD_PER_ENCHANTMENT_POINT
}

/// `openPickerDecision`: None to open the picker, else the refusal line.
pub fn open_picker_decision(
    selecting_powers: bool,
    has_item: bool,
    powers: usize,
    sides: usize,
) -> Option<&'static str> {
    if !has_item {
        return Some(ITEM_MUST_BE_SELECTED);
    }
    if powers + sides == MAX_ENCHANTMENTS {
        return Some(if selecting_powers { CANNOT_ENCHANT_MORE_POWERS } else { NO_MORE_SIDE_EFFECTS });
    }
    None
}

/// The item maker's answer to Enchant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Enchant {
    NoItem,
    /// An Aetheric piece.
    Refused,
    NoEnchantments,
    /// A Soul Bound row names a soul the pack no longer holds.
    SoulGone,
    NoGold {
        gold_cost: f64,
    },
    OverLimit {
        cost: f64,
        power: f64,
    },
    Enchant {
        gold_cost: f64,
        cost: f64,
        power: f64,
    },
}

impl Enchant {
    /// The line the maker says.
    pub fn text(&self) -> &'static str {
        match self {
            Enchant::NoItem => ITEM_MUST_BE_SELECTED,
            Enchant::Refused => AETHERIC_TAKES_NO_ENCHANTMENT,
            Enchant::NoEnchantments => NO_ENCHANTMENTS_PREPARED,
            Enchant::SoulGone => SOUL_GONE,
            Enchant::NoGold { .. } => NOT_ENOUGH_GOLD_TO_ENCHANT,
            Enchant::OverLimit { .. } => BEYOND_ITEM_LIMIT,
            Enchant::Enchant { .. } => ITEM_ENCHANTED,
        }
    }
}

/// The item the maker holds, as the ladder reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MakerItem {
    /// An Aetheric piece (the maker refuses it).
    pub aetheric: bool,
    /// [`item_enchantment_power`].
    pub power: f64,
    /// The points its kept rows already cost (a crafted jewel's, a Rare's, a Gilded's).
    pub kept_cost: f64,
}

/// `enchantDecision`, in DFU's order: the item, the maker's refusal, nothing prepared, a soul gone, the gold (with
/// the enchanter's share off, alchemy.rs enchant_gold), then the item's power. `souls` the filled gems the pack holds,
/// when the caller checks them.
pub fn enchant_decision(
    item: Option<MakerItem>,
    powers: &[Row],
    sides: &[Row],
    gold: f64,
    discount_pct: f64,
    souls: Option<&[String]>,
) -> Enchant {
    let Some(item) = item else { return Enchant::NoItem };
    if item.aetheric {
        return Enchant::Refused;
    }
    if powers.is_empty() && sides.is_empty() {
        return Enchant::NoEnchantments;
    }
    if let Some(held) = souls {
        if powers.iter().chain(sides).any(|r| r.soul.as_ref().is_some_and(|s| !held.contains(s))) {
            return Enchant::SoulGone;
        }
    }
    let cost = total_enchantment_cost(powers, sides) + item.kept_cost;
    let gold_cost = crate::alchemy::enchant_gold(total_gold_cost(powers), discount_pct);
    if gold < gold_cost {
        return Enchant::NoGold { gold_cost };
    }
    if item.power < cost {
        return Enchant::OverLimit { cost, power: item.power };
    }
    Enchant::Enchant { gold_cost, cost, power: item.power }
}

impl MakerItem {
    /// The item as the ladder reads it: Aetheric, its power, and its kept rows' points (`ladder_on` is lootRarityOn).
    pub fn of(item: &Value, templates: &Templates, ladder_on: bool) -> MakerItem {
        MakerItem {
            aetheric: item.get("rarity").and_then(Value::as_str) == Some("aetheric"),
            power: item_enchantment_power_of(item, templates),
            kept_cost: kept_cost(item, ladder_on).unwrap_or(0.0),
        }
    }
}

// ─── the tables (data/enchanting-data.json, written by conformance/magic.fixture.mjs) ───

/// One catalogue row (ENCHANTMENT_COSTS): a cost a param, a cost a spell id, one cost over a domain, or one cost.
#[derive(Debug, Default, Deserialize)]
struct CatalogueRow {
    costs: Option<Vec<f64>>,
    spells: Option<Vec<(f64, f64)>>,
    cost: Option<f64>,
    domain: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    costs: BTreeMap<String, CatalogueRow>,
    /// ENCHANTMENT_TYPES: the key of each classic type number.
    types: BTreeMap<String, f64>,
    /// RARE_FLAVOURS: a Rare's flavour rows by item group, as (type, param).
    rare_flavours: BTreeMap<String, Vec<(f64, f64)>>,
    /// ITEM_TEMPLATES' enchantment points, by index (the list's position).
    template_points: Vec<(f64, Option<f64>)>,
    /// JEWELCRAFTING_RECIPES as (id, templateIndex, metal key, gem key); a cloth or wood piece has no metal.
    jewels: Vec<(String, f64, Option<String>, Option<String>)>,
    /// JEWEL_METALS as (key, points); the first is Silver, the second Gold.
    metals: Vec<(String, f64)>,
    gem_pct: BTreeMap<String, f64>,
    gemcutter_points: f64,
    /// The RRI armour classes' template indices (customItemClass with an enchantmentPower).
    rri_armor: Vec<f64>,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("../data/enchanting-data.json")).unwrap_or_default())
}

/// A JS property key: `String(v)`, `undefined` for a missing value.
fn prop_key(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".to_string(), value_to_js_string)
}

/// `a === b` for JSON values; `None` is `undefined`. An object or array is never another's.
fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::Array(_) | Value::Object(_)), _) => false,
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

fn rows_of(item: &Value) -> &[Value] {
    item.get("enchantments").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

// ─── the catalogue ───

/// `defaultParam(type)`: the first param a catalogue row mints (-1 for a single row), None for no row.
pub fn default_param(key: &str) -> Option<f64> {
    let row = data().costs.get(key)?;
    if let Some(c) = &row.costs {
        return (!c.is_empty()).then_some(0.0);
    }
    if let Some(s) = &row.spells {
        return s.first().map(|(id, _)| *id);
    }
    if let Some(d) = row.domain {
        return (d >= 1.0).then_some(0.0);
    }
    Some(-1.0)
}

/// `enchantmentCost(type, param)`: a row's point cost, None where the catalogue cannot cost it. `param` None is
/// `undefined` (the row's default).
pub fn enchantment_cost(key: &str, param: Option<&Value>) -> Option<f64> {
    let row = data().costs.get(key)?;
    // every arm reads a number: a string, null or bool param costs nothing
    let p = match param {
        None => default_param(key)?,
        Some(v) => v.as_f64()?,
    };
    let whole = p.is_finite() && p.fract() == 0.0 && p >= 0.0;
    if let Some(c) = &row.costs {
        return if whole { c.get(p as usize).copied() } else { None };
    }
    if let Some(s) = &row.spells {
        return s.iter().find(|(id, _)| *id == p).map(|(_, c)| *c);
    }
    if let Some(d) = row.domain {
        return if whole && p < d { row.cost } else { None };
    }
    if p == -1.0 {
        row.cost
    } else {
        None
    }
}

/// `TYPE_KEY[e.type] ?? e.type` as a catalogue key: a classic type number's name, else the type itself.
fn row_key(e: &Value) -> String {
    let k = prop_key(e.get("type"));
    data().types.iter().find(|(_, v)| js::number_to_string(**v) == k).map_or(k, |(name, _)| name.clone())
}

/// `enchantmentRowCost(e)`: what a row costs the item maker, None where the catalogue cannot cost it.
pub fn enchantment_row_cost(e: &Value) -> Option<f64> {
    enchantment_cost(&row_key(e), e.get("param"))
}

/// `makerLaid`: a row the item maker laid carries its `enchantCost`.
fn maker_laid(e: &Value) -> bool {
    e.get("enchantCost").is_some()
}

// ─── the templates and a crafted jewel's points ───

/// The item templates' enchantment points as `templateByIndex` reads them: the game's overrides first, then
/// ITEM_TEMPLATES (embedded), then the port's own registered templates. A template with no points is `None`.
#[derive(Clone, Debug, Default)]
pub struct Templates {
    pub overrides: HashMap<i64, Option<f64>>,
    pub customs: HashMap<i64, Option<f64>>,
    /// RRI's new armour is on (rriModule newArmor): its classes lay their own power rule.
    pub rri_armor: bool,
}

impl Templates {
    /// `templateByIndex(i)?.enchantmentPoints ?? 0`.
    pub fn points(&self, index: f64) -> f64 {
        if !(index.is_finite() && index.fract() == 0.0) {
            return 0.0;
        }
        let i = index as i64;
        let base = || usize::try_from(i).ok().and_then(|u| data().template_points.get(u)).map(|(_, p)| *p);
        self.overrides.get(&i).copied().or_else(base).or_else(|| self.customs.get(&i).copied()).flatten().unwrap_or(0.0)
    }
}

/// A jeweller's recipe: its template, metal and gem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jewel<'a> {
    pub id: &'a str,
    pub template_index: f64,
    pub metal: Option<&'a str>,
    pub gem: Option<&'a str>,
}

/// A jeweller's recipe by id (src/net/recipeLaw.js recipeById, for its jewels).
pub fn jewel_by_id(id: &str) -> Option<Jewel<'static>> {
    data().jewels.iter().find(|j| j.0 == id).map(|(id, t, m, g)| Jewel {
        id,
        template_index: *t,
        metal: m.as_deref(),
        gem: g.as_deref(),
    })
}

/// A Goldsmith's Silver piece counts as Gold; a Gemcutter's gem adds more (JEWEL_HAND_GOLDSMITH, _GEMCUTTER).
pub const JEWEL_HAND_GOLDSMITH: f64 = 1.0;
pub const JEWEL_HAND_GEMCUTTER: f64 = 2.0;

/// `jewelPointsPct(r, hand)`: the percent a piece adds over its template's - its metal's and its gem's.
pub fn jewel_points_pct(r: Jewel, hand: Option<f64>) -> f64 {
    let d = data();
    let silver = d.metals.first().is_some_and(|m| Some(m.0.as_str()) == r.metal);
    let metal = if hand == Some(JEWEL_HAND_GOLDSMITH) && silver {
        d.metals.get(1).map_or(0.0, |m| m.1)
    } else {
        d.metals.iter().find(|m| Some(m.0.as_str()) == r.metal).map_or(0.0, |m| m.1)
    };
    let gem = r.gem.map_or(0.0, |g| {
        d.gem_pct.get(g).copied().unwrap_or(0.0)
            + if hand == Some(JEWEL_HAND_GEMCUTTER) { d.gemcutter_points } else { 0.0 }
    });
    metal + gem
}

/// `jewelPoints(r, templatePoints, hand)`: the template's points and the piece's share, floored.
pub fn jewel_points(r: Jewel, template_points: f64, hand: Option<f64>) -> f64 {
    let tpl = if template_points.is_nan() { 0.0 } else { template_points };
    (js::max(0.0, tpl) * (100.0 + jewel_points_pct(r, hand)) / 100.0).floor()
}

/// `craftedJewelRecipe(item)`: a crafted piece of jewellery's recipe (the service's 16-hex provenance, a jeweller's
/// recipe of the very template it is), None for every other item.
pub fn crafted_jewel_recipe(item: &Value) -> Option<Jewel<'static>> {
    if item.get("group").and_then(Value::as_str) != Some("Jewellery") {
        return None;
    }
    let prov = item.get("provenance").filter(|v| !v.is_null()).map_or_else(String::new, value_to_js_string);
    if !(prov.len() == 16 && prov.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))) {
        return None;
    }
    let r = jewel_by_id(item.get("recipe")?.as_str()?)?;
    (item.get("templateIndex").and_then(Value::as_f64) == Some(r.template_index)).then_some(r)
}

/// `item.hand ?? null` as the jeweller's law reads it (only a number can be a hand).
fn hand_of(item: &Value) -> Option<f64> {
    item.get("hand").and_then(Value::as_f64)
}

/// `craftedJewelPoints(item)`: a crafted jewel's own points, never past what its recipe could mint.
pub fn crafted_jewel_points(item: &Value, templates: &Templates) -> Option<f64> {
    let r = crafted_jewel_recipe(item)?;
    let ep = item.get("enchantmentPoints").and_then(Value::as_f64).filter(|x| js::is_safe_integer(*x) && *x >= 0.0)?;
    Some(js::min(ep, jewel_points(r, templates.points(r.template_index), hand_of(item))))
}

/// `itemEnchantmentPower(item)`: the base points (a crafted jewel's own, else its template's), then an RRI armour
/// class's rule (its material, Leather (0) when unset) or the weapon and armour multipliers.
pub fn item_enchantment_power_of(item: &Value, templates: &Templates) -> f64 {
    let ti = crate::record::live_num(item.get("templateIndex"));
    let base = crafted_jewel_points(item, templates).unwrap_or_else(|| templates.points(ti));
    let material = item.get("material").filter(|v| !v.is_null());
    if templates.rri_armor && data().rri_armor.contains(&ti) {
        let m = material.map_or(0.0, |v| crate::record::live_num(Some(v)));
        return base + (base * armor_enchantment_multiplier(m)).floor();
    }
    let group = item.get("group").and_then(Value::as_str).unwrap_or_default();
    item_enchantment_power(base, group, crate::record::live_num(material))
}

// ─── the rows a piece keeps ───

/// `rareKeeps(item)`: an identified Rare the maker takes with its ladder's rows - its group's flavour first, and a
/// curse's own drawback after it. `ladder_on` is lootRarityOn.
pub fn rare_keeps(item: &Value, ladder_on: bool) -> bool {
    let is = |k: &str| item.get(k) == Some(&Value::Bool(true));
    if !ladder_on
        || item.get("rarity").and_then(Value::as_str) != Some("rare")
        || is("magic")
        || is("artifact")
        || !is("isIdentified")
    {
        return false;
    }
    let ladder: Vec<&Value> = rows_of(item).iter().filter(|e| !maker_laid(e)).collect();
    let Some((flavour, rest)) = ladder.split_first() else { return true };
    let d = data();
    let group = prop_key(item.get("group"));
    let flavours = d.rare_flavours.get(&group).or_else(|| d.rare_flavours.get("Jewellery"));
    let num_is = |v: Option<&Value>, x: f64| v.and_then(Value::as_f64) == Some(x);
    if crate::record::truthy(flavour)
        && !flavours
            .is_some_and(|l| l.iter().any(|(t, p)| num_is(flavour.get("type"), *t) && num_is(flavour.get("param"), *p)))
    {
        return false;
    }
    if rest.is_empty() {
        return true;
    }
    let Some(cursed) = item.get("cursed").filter(|c| c.is_object() || c.is_array()) else { return false };
    rest.len() == 1
        && strict_eq(rest[0].get("type"), cursed.get("type"))
        && strict_eq(rest[0].get("param"), cursed.get("param"))
}

/// `gildedKeeps(item)`: a Gilded piece whose rows are all the maker's own.
pub fn gilded_keeps(item: &Value, ladder_on: bool) -> bool {
    ladder_on && item.get("rarity").and_then(Value::as_str) == Some("gilded") && rows_of(item).iter().all(maker_laid)
}

/// The points `keptEnchantments(item)` counts (`enchantmentListCost` over it): None for a piece the maker refuses
/// (a Legendary, an enchanted piece no door takes, a row the catalogue cannot cost). A crafted jewel's rows cost as
/// the maker costs them; a Rare's ladder rows ride free; forced rows are left out.
pub fn kept_cost(item: &Value, ladder_on: bool) -> Option<f64> {
    if item.get("rarity").and_then(Value::as_str) == Some("legendary") {
        return None;
    }
    let list = rows_of(item);
    if list.is_empty() {
        return Some(0.0);
    }
    let jewel = crafted_jewel_recipe(item).is_some();
    if !jewel && !rare_keeps(item, ladder_on) && !gilded_keeps(item, ladder_on) {
        return None;
    }
    let mut sum = 0.0;
    for e in list {
        let cost = enchantment_row_cost(e)?;
        let forced = e.get("parentEnchantment").is_some_and(Value::is_string);
        if !forced {
            sum += if jewel || maker_laid(e) { cost } else { 0.0 };
        }
    }
    Some(sum)
}
