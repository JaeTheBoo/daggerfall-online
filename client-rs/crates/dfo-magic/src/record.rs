//! Spell records as plain structs, from `src/systems/spell/standardSpells.js` and the record shape every magic rule
//! reads (a classic SPELLS.STD record, which a made spell also is: `src/systems/spell/spellMaker.js` buildCustomSpell).
//!
//! The file readers (SPELLS.STD, MAGIC.DEF) are dfo-assets'; the app hands their records in through [`SpellFiles`].
//! Every number is an `f64`, as in the JS: a made spell or a mod's record can carry values a file byte cannot.

use serde::Serialize;
use serde_json::Value;

/// One classic effect slot (EffectRecordData). `kind` -1 is the file's "no effect".
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellEffect {
    #[serde(rename = "type")]
    pub kind: f64,
    pub sub_type: f64,
    pub duration_base: f64,
    pub duration_mod: f64,
    pub duration_per_level: f64,
    pub chance_base: f64,
    pub chance_mod: f64,
    pub chance_per_level: f64,
    pub magnitude_base_low: f64,
    pub magnitude_base_high: f64,
    pub magnitude_level_base: f64,
    pub magnitude_level_high: f64,
    pub magnitude_per_level: f64,
}

/// The record fields past `type` and `subType`, in the wire's order (src/net/gsWire.js SPELL_EFFECT_KEYS).
pub const SETTING_KEYS: [&str; 11] = [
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

impl SpellEffect {
    /// An empty slot: type and subtype -1, every setting 0 (src/systems/spell/spellMaker.js emptyEffect).
    pub fn empty() -> SpellEffect {
        SpellEffect { kind: -1.0, sub_type: -1.0, ..SpellEffect::default() }
    }

    /// The setting named by one of [`SETTING_KEYS`].
    pub fn setting(&self, key: &str) -> Option<f64> {
        Some(match key {
            "durationBase" => self.duration_base,
            "durationMod" => self.duration_mod,
            "durationPerLevel" => self.duration_per_level,
            "chanceBase" => self.chance_base,
            "chanceMod" => self.chance_mod,
            "chancePerLevel" => self.chance_per_level,
            "magnitudeBaseLow" => self.magnitude_base_low,
            "magnitudeBaseHigh" => self.magnitude_base_high,
            "magnitudeLevelBase" => self.magnitude_level_base,
            "magnitudeLevelHigh" => self.magnitude_level_high,
            "magnitudePerLevel" => self.magnitude_per_level,
            _ => return None,
        })
    }

    /// Sets the setting named by one of [`SETTING_KEYS`]; an unknown name changes nothing.
    pub fn set_setting(&mut self, key: &str, v: f64) {
        let slot = match key {
            "durationBase" => &mut self.duration_base,
            "durationMod" => &mut self.duration_mod,
            "durationPerLevel" => &mut self.duration_per_level,
            "chanceBase" => &mut self.chance_base,
            "chanceMod" => &mut self.chance_mod,
            "chancePerLevel" => &mut self.chance_per_level,
            "magnitudeBaseLow" => &mut self.magnitude_base_low,
            "magnitudeBaseHigh" => &mut self.magnitude_base_high,
            "magnitudeLevelBase" => &mut self.magnitude_level_base,
            "magnitudeLevelHigh" => &mut self.magnitude_level_high,
            "magnitudePerLevel" => &mut self.magnitude_per_level,
            _ => return,
        };
        *slot = v;
    }

    /// Whether the slot holds an effect (`type >= 0`).
    pub fn real(&self) -> bool {
        self.kind >= 0.0
    }

    /// Reads an effect from JSON, every missing or non-number field NaN (the JS reads `undefined` there).
    pub fn from_value(v: &Value) -> SpellEffect {
        let mut e = SpellEffect { kind: num(v.get("type")), sub_type: num(v.get("subType")), ..SpellEffect::default() };
        for k in SETTING_KEYS {
            e.set_setting(k, num(v.get(k)));
        }
        e
    }
}

/// A spell record: SpellRecordData's fields under the port's names, and the port's own marks.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellRecord {
    pub effects: Vec<SpellEffect>,
    pub element: f64,
    pub range_type: f64,
    pub cost: f64,
    pub name: String,
    pub icon: f64,
    pub index: f64,
    /// A mod's index that is no number (a string, null, an object), kept raw as the JS keeps it; `index` is then NaN.
    #[serde(skip)]
    pub index_raw: Option<Value>,
    /// The arcane path a signature spell carries (src/systems/arcanePaths.js isSignatureSpell).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// A spell the maker made.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub custom: bool,
    /// A granted record whose cost is fixed at the floor (a clan spell, the lycanthrope's morph).
    #[serde(skip)]
    pub minimum_casting_cost: bool,
    /// The PvP bar's own price, when it sets one.
    #[serde(skip)]
    pub pvp_kit_cost: Option<f64>,
}

impl SpellRecord {
    /// Reads a record from JSON (the shape the JS keeps); missing numbers are NaN, a missing name empty.
    pub fn from_value(v: &Value) -> SpellRecord {
        SpellRecord {
            effects: v
                .get("effects")
                .and_then(Value::as_array)
                .map_or_else(Vec::new, |l| l.iter().map(SpellEffect::from_value).collect()),
            element: num(v.get("element")),
            range_type: num(v.get("rangeType")),
            cost: num(v.get("cost")),
            name: v.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
            icon: num(v.get("icon")),
            index: num(v.get("index")),
            index_raw: None,
            path: v.get("path").and_then(Value::as_str).map(str::to_string),
            custom: v.get("custom").and_then(Value::as_bool).unwrap_or(false),
            minimum_casting_cost: v.get("minimumCastingCost").is_some_and(truthy),
            pvp_kit_cost: v.get("pvpKitCost").and_then(Value::as_f64),
        }
    }

    /// `index === other` (JS strict equality), or SameValueZero (a `Map` key, NaN equal to NaN) when `svz`. An object
    /// or array index equals nothing: each mod item's is its own.
    fn index_matches(&self, index: f64, raw: Option<&Value>, svz: bool) -> bool {
        match (&self.index_raw, raw) {
            (None, None) => self.index == index || (svz && self.index.is_nan() && index.is_nan()),
            (Some(a), Some(b)) => !(a.is_object() || a.is_array()) && a == b,
            _ => false,
        }
    }

    /// The effects that do something (`type >= 0`).
    pub fn real_effects(&self) -> impl Iterator<Item = &SpellEffect> {
        self.effects.iter().filter(|e| e.real())
    }
}

/// One of a MAGIC.DEF item's ten enchantment slots (`kind` -1 for none; EnchantmentTypes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MagicItemEnchantment {
    pub kind: i8,
    pub param: i8,
}

/// A MAGIC.DEF record (src/formats/magicDef.js readMagicDef): a regular magic item or an artifact.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MagicItem {
    /// The record's byte offset in the file (the source's stream position).
    pub index: usize,
    pub name: String,
    /// 0 a regular magic item, 1 and 2 the artifact classes.
    pub kind: u8,
    pub group: u8,
    pub group_index: u8,
    pub enchantments: [MagicItemEnchantment; 10],
    pub uses: i16,
    pub value: i32,
    pub material: u8,
}

/// The game's spell files, read by dfo-assets and handed in by the app.
pub trait SpellFiles {
    /// SPELLS.STD's records in file order, with the reader's Free Action fix applied (src/formats/spellsStd.js readSpellsStd).
    fn spells_std(&self) -> Vec<SpellRecord>;
    /// MAGIC.DEF's records in file order.
    fn magic_def(&self) -> Vec<MagicItem> {
        Vec::new()
    }
}

/// A number field as the JS reads it: a number, else NaN. Strings "NaN", "Infinity", "-Infinity" and "-0" are the
/// fixtures' spelling of the numbers JSON cannot hold.
pub fn num(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => match s.as_str() {
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => f64::NAN,
        },
        _ => f64::NAN,
    }
}

pub(crate) fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `Number.isInteger(v)`.
fn integer(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite() && x.fract() == 0.0)
}

/// src/systems/spell/standardSpells.js effectOf: each field a whole number from the item, else 0.
fn effect_of(item: &Value) -> SpellEffect {
    let mut e = SpellEffect {
        kind: integer(item.get("type")).unwrap_or(0.0),
        sub_type: integer(item.get("subType")).unwrap_or(0.0),
        ..SpellEffect::default()
    };
    for k in SETTING_KEYS {
        e.set_setting(k, integer(item.get(k)).unwrap_or(0.0));
    }
    e
}

/// A live JSON number as the JS reads it: a number, else NaN (no fixture spellings).
pub fn live_num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// A record field a mod sets: a number, else NaN.
fn field(item: &Value, key: &str) -> Option<f64> {
    item.get(key).map(|v| live_num(Some(v)))
}

/// `spellRecordFromJson(item, base)`: one mod item laid onto a copy of `base`, or onto SpellRecordData's defaults.
pub fn spell_record_from_json(item: &Value, base: Option<&SpellRecord>) -> SpellRecord {
    let mut r = base.cloned().unwrap_or_else(|| SpellRecord {
        effects: vec![SpellEffect::default(); 3],
        element: -1.0,
        range_type: -1.0,
        cost: -1.0,
        name: String::new(),
        icon: -1.0,
        index: -1.0,
        ..SpellRecord::default()
    });
    if let Some(v) = item.get("spellName") {
        r.name = dfo_sheet::jsval::value_to_js_string(v);
    }
    if let Some(v) = field(item, "element") {
        r.element = v;
    }
    if let Some(v) = field(item, "rangeType") {
        r.range_type = v;
    }
    if let Some(v) = field(item, "cost") {
        r.cost = v;
    }
    if let Some(v) = item.get("index") {
        r.index = live_num(Some(v));
        r.index_raw = if v.is_number() { None } else { Some(v.clone()) };
    }
    if let Some(v) = field(item, "icon") {
        r.icon = v;
    }
    if let Some(list) = item.get("effects").and_then(Value::as_array) {
        r.effects = list.iter().map(effect_of).collect();
    }
    r
}

/// `mergeSpellRecords`: each mod's items, in the order the mods registered, laid onto the record with the same index or
/// added after the rest. An item that is no object (a number, a string, null) is skipped.
pub fn merge_spell_records(records: &mut Vec<SpellRecord>, assets: &[Vec<Value>]) {
    for items in assets {
        for item in items {
            if !(item.is_object() || item.is_array()) {
                continue;
            }
            let Some(index) = item.get("index") else {
                records.push(spell_record_from_json(item, None));
                continue;
            };
            let raw = (!index.is_number()).then_some(index);
            match records.iter().position(|r| r.index_matches(live_num(Some(index)), raw, false)) {
                Some(at) => records[at] = spell_record_from_json(item, Some(&records[at])),
                None => records.push(spell_record_from_json(item, None)),
            }
        }
    }
}

/// `spellsByIndexMap`: the index -> record dictionary, the FIRST record of an index kept.
pub fn spells_by_index(records: &[SpellRecord]) -> Vec<&SpellRecord> {
    let mut out: Vec<&SpellRecord> = Vec::new();
    for r in records {
        if !out.iter().any(|o| o.index_matches(r.index, r.index_raw.as_ref(), true)) {
            out.push(r);
        }
    }
    out
}

/// `standardSpellsByIndex`: SPELLS.STD from the files, the mods' records merged in, then the dictionary.
pub fn standard_spells(files: &dyn SpellFiles, assets: &[Vec<Value>]) -> Vec<SpellRecord> {
    let mut records = files.spells_std();
    merge_spell_records(&mut records, assets);
    spells_by_index(&records).into_iter().cloned().collect()
}
