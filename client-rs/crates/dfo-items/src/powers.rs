//! An enchanted item's powers as its card lists them (`src/systems/item/itemPowers.js` magicPowersLines), in
//! English. The names a line reads come from `PowerNames`: the catalogue's by default (`data/powers.json`, written by
//! the conformance fixture from `src/systems/enchantmentCatalogue.js` and `skills.js`).

use serde::Deserialize;
use serde_json::Value;

use crate::item::Item;
use crate::js;

/// The catalogue's names, as the conformance fixture writes them.
pub const POWERS_JSON: &str = include_str!("../data/powers.json");

/// `ENCHANTMENT_TYPES` the lines branch on.
pub mod kind {
    pub const NONE: i64 = -1;
    pub const CAST_WHEN_USED: i64 = 0;
    pub const CAST_WHEN_HELD: i64 = 1;
    pub const CAST_WHEN_STRIKES: i64 = 2;
    pub const EXTRA_SPELL_PTS: i64 = 3;
    pub const POTENT_VS: i64 = 4;
    pub const REGENS_HEALTH: i64 = 5;
    pub const VAMPIRIC_EFFECT: i64 = 6;
    pub const INCREASED_WEIGHT_ALLOWANCE: i64 = 7;
    pub const ENHANCES_SKILL: i64 = 10;
    pub const IMPROVES_TALENTS: i64 = 13;
    pub const GOOD_REP_WITH: i64 = 14;
    pub const SOUL_BOUND: i64 = 15;
    pub const ITEM_DETERIORATES: i64 = 16;
    pub const USER_TAKES_DAMAGE: i64 = 17;
    pub const LOW_DAMAGE_VS: i64 = 20;
    pub const HEALTH_LEECH: i64 = 21;
    pub const BAD_REACTIONS_FROM: i64 = 22;
    pub const BAD_REP_WITH: i64 = 25;
}

/// `itemPowers()`: each power's words, by type.
pub const ITEM_POWERS: [&str; 26] = [
    "Cast when used:",
    "Cast when held:",
    "Cast when strikes:",
    "Extra spell pts",
    "Potent vs",
    "Regens health",
    "Vampiric effect",
    "Increased weight allowance",
    "Repairs objects",
    "Absorbs spells",
    "Enhances skill",
    "Feather weight",
    "Strengthens armor",
    "Improves talents",
    "Good rep with",
    "Soul bound",
    "Item deteriorates",
    "User takes damage",
    "Vision problems",
    "Walking problems",
    "Low damage vs",
    "Health leech",
    "Bad reactions from",
    "Extra weight",
    "Weakens armor",
    "Bad rep with",
];

/// `POWERS_UNKNOWN_TEXT`.
pub const POWERS_UNKNOWN_TEXT: &str = "Powers unknown.";
/// `ARTIFACT_POWERS_TEXT_BASE`: an artifact's lines are this text record plus its index.
pub const ARTIFACT_POWERS_TEXT_BASE: i64 = 8700;

const ENEMY_GROUPS: &[&str] = &["undead", "Daedra", "humanoids", "animals"];
const REP_GROUPS: &[&str] = &[
    "Commoners",
    "Merchants",
    "Scholars",
    "Nobility",
    "Underworld",
    "All",
];

/// `PARAM_LISTS`: the words a power's param picks, for the powers that take one from a list.
fn param_list(t: i64) -> Option<&'static [&'static str]> {
    use kind::*;
    Some(match t {
        EXTRA_SPELL_PTS => &[
            "during Winter",
            "during Spring",
            "during Summer",
            "during Fall",
            "during Full Moon",
            "during Half Moon",
            "during New Moon",
            "near undead",
            "near daedra",
            "near humanoids",
            "near animals",
        ],
        POTENT_VS | LOW_DAMAGE_VS => ENEMY_GROUPS,
        REGENS_HEALTH => &["all the time", "in sunlight", "in darkness"],
        VAMPIRIC_EFFECT => &["at range", "when strikes"],
        INCREASED_WEIGHT_ALLOWANCE => &["25% additional", "50% additional"],
        IMPROVES_TALENTS => &["hearing", "athleticism", "adrenaline rush"],
        GOOD_REP_WITH | BAD_REP_WITH => REP_GROUPS,
        ITEM_DETERIORATES => &["all the time", "in sunlight", "in holy places"],
        USER_TAKES_DAMAGE => &["in sunlight", "in holy places"],
        HEALTH_LEECH => &["whenever used", "unless used daily", "unless used weekly"],
        BAD_REACTIONS_FROM => &["humanoids", "animals", "Daedra"],
        _ => return None,
    })
}

/// The names the lines read, which live in the player's data or the catalogue.
pub trait PowerNames {
    /// A spell's name from SPELLS.STD, where the registry holds it.
    fn spell(&self, _id: f64) -> Option<String> {
        None
    }
    /// `enchantmentParamName(key, param)`: a catalogue param's name for `CastWhenUsed`, `CastWhenHeld`,
    /// `CastWhenStrikes` or `SoulBound`, empty where it lists none.
    fn param(&self, key: &str, param: &Value) -> String;
    /// `SKILL_NAMES[id]`.
    fn skill(&self, id: &Value) -> Option<String>;
    /// An artifact's text record's rows (`lines(id)`), as written: a string, or a token with `text`.
    fn artifact_lines(&self, _record: i64) -> Vec<Value> {
        Vec::new()
    }
}

/// The catalogue's names, from `data/powers.json`.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Catalogue {
    params: serde_json::Map<String, Value>,
    skills: Vec<String>,
}

impl Catalogue {
    /// The embedded catalogue.
    pub fn embedded() -> Self {
        // The embedded names are the fixture's own output, parsed by a test on every build.
        serde_json::from_str(POWERS_JSON).expect("data/powers.json is the fixture's catalogue")
    }
}

impl PowerNames for Catalogue {
    fn param(&self, key: &str, param: &Value) -> String {
        let Some(rows) = self.params.get(key).and_then(Value::as_array) else {
            return String::new();
        };
        rows.iter()
            .find(|r| js::strict_eq(r.get(0), Some(param)))
            .and_then(|r| r.get(1))
            .and_then(Value::as_str)
            .unwrap_or("")
            .into()
    }
    fn skill(&self, id: &Value) -> Option<String> {
        let i = js::index_of(id.as_f64()?)?;
        self.skills.get(usize::try_from(i).ok()?).cloned()
    }
}

/// Reads a list entry `list[param]`.
fn at<'a>(list: &[&'a str], param: Option<&Value>) -> &'a str {
    param
        .and_then(Value::as_f64)
        .and_then(js::index_of)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| list.get(i).copied())
        .unwrap_or("")
}

fn cast_spell_name(names: &dyn PowerNames, param: Option<&Value>) -> String {
    let p = param.cloned().unwrap_or(Value::Null);
    if let Some(n) = p
        .as_f64()
        .and_then(|id| names.spell(id))
        .filter(|n| !n.is_empty())
    {
        return n;
    }
    ["CastWhenUsed", "CastWhenHeld", "CastWhenStrikes"]
        .iter()
        .map(|k| names.param(k, &p))
        .find(|n| !n.is_empty())
        .unwrap_or_default()
}

/// `magicPowersLines(item, { identified, lines })`: the card's lines of an item's powers.
pub fn magic_powers_lines(item: &Item, identified: bool, names: &dyn PowerNames) -> Vec<String> {
    if item.truthy("artifact") {
        let bits = item.num_or("artifactIndexBitfield", 0.0);
        if js::to_int32(bits) & 1 == 0 {
            return Vec::new();
        }
        let record = ARTIFACT_POWERS_TEXT_BASE
            + (js::to_int32(item.num_or_nan("artifactIndexBitfield")) >> 1) as i64;
        return names
            .artifact_lines(record)
            .iter()
            .map(|r| match r {
                Value::String(s) => s.clone(),
                Value::Object(m) => m
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                _ => String::new(),
            })
            .filter(|t| !t.is_empty())
            .collect();
    }
    if !identified {
        return vec![POWERS_UNKNOWN_TEXT.into()];
    }
    let mut out = Vec::new();
    let empty = Vec::new();
    let list = item
        .get("enchantments")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    for e in list {
        let Some(e) = e.as_object().filter(|_| js::truthy(Some(e))) else {
            break;
        };
        let ty = match e.get("type") {
            None | Some(Value::Null) => break,
            Some(v) => v,
        };
        let t = ty.as_f64().unwrap_or(f64::NAN);
        if t == kind::NONE as f64 || t == 65535.0 {
            break;
        }
        let ti = js::index_of(t);
        let word = ti
            .and_then(|i| usize::try_from(i).ok())
            .and_then(|i| ITEM_POWERS.get(i))
            .copied()
            .unwrap_or("");
        let first = format!("{word} ");
        let param = e.get("param");
        let plist = ti.and_then(param_list);
        let line = if ti == Some(kind::SOUL_BOUND) && !js::strict_eq(param, Some(&Value::from(-1)))
        {
            let released = if item.truthy("soulBoundReleased") {
                " (released)"
            } else {
                ""
            };
            format!(
                "{first}{}{released}",
                names.param("SoulBound", param.unwrap_or(&Value::Null))
            )
        } else if let Some(l) = plist {
            format!("{first}{}", at(l, param))
        } else if ti == Some(kind::ENHANCES_SKILL) {
            format!(
                "{first}{}",
                param.and_then(|p| names.skill(p)).unwrap_or_default()
            )
        } else if t <= kind::CAST_WHEN_STRIKES as f64 {
            let n = cast_spell_name(names, param);
            format!("{first}{}", if n.is_empty() { "ERROR".into() } else { n })
        } else {
            first
        };
        out.push(line.trim_end().to_string());
    }
    out
}
