//! The Spell Maker's catalogue readers and the spellbook's effect texts (`src/systems/spell/spellEffects.js`): the
//! group and subgroup pickers' lists, the registry lookup, DFU's effect key for a classic pair, the TEXT.RSC records
//! the spellbook and the settings editor show, the port's own effects' boxes, and the settings a spellbook entry
//! carries. The catalogue itself (SPELL_MAKER_EFFECTS, with PORTED_KEYS as its `ported` column) is dfo-magic
//! `maker::maker_effects`. The names are read in English: the localized tables are the drawing track's text layer.

use serde_json::Value;

use dfo_arena::arena::js::locale_cmp;
use dfo_js::{num_str, to_int32};
use dfo_magic::maker::{maker_effects, MakerEffect};

/// `STAT_SUBGROUPS`: the eight attributes in the classic subType order (Personality before Speed).
pub const STAT_SUBGROUPS: [&str; 8] =
    ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"];

/// `PORTED_KEYS`: the keys the effects engine acts on (the catalogue's `ported` rows).
pub fn ported_keys() -> Vec<&'static str> {
    maker_effects().iter().filter(|e| e.ported).map(|e| e.key.as_str()).collect()
}

/// `spellMakerGroups()`: the craftable rows' group names, once each, in JS's default sort.
pub fn spell_maker_groups() -> Vec<&'static str> {
    let mut out: Vec<&str> = Vec::new();
    for e in maker_effects().iter().filter(|e| e.craftable) {
        if !out.contains(&e.group.as_str()) {
            out.push(&e.group);
        }
    }
    out.sort_by(|a, b| dfo_js::utf16_cmp(a, b));
    out
}

/// `spellMakerSubgroups(group)`: the group's craftable rows, sorted by subgroup (`localeCompare`, stable).
pub fn spell_maker_subgroups(group: &str) -> Vec<&'static MakerEffect> {
    let mut out: Vec<&MakerEffect> = maker_effects().iter().filter(|e| e.group == group && e.craftable).collect();
    out.sort_by(|a, b| locale_cmp(&a.subgroup, &b.subgroup));
    out
}

/// `effectByKey(key)`: the registry row (craftable or not), or None.
pub fn effect_by_key(key: &str) -> Option<&'static MakerEffect> {
    maker_effects().iter().find(|e| e.key == key)
}

/// `dfuEffectKeyOf(type, subType)`: DFU's registry key, the English group without spaces, then `-Subgroup`.
/// A missing number reads as 0 (`?? 0`); both fold to a byte, so -1 is 255.
pub fn dfu_effect_key_of(kind: Option<f64>, sub_type: Option<f64>) -> Option<String> {
    let b = |x: Option<f64>| i64::from(to_int32(x.unwrap_or(0.0)) & 0xff);
    let (t, s) = (b(kind), b(sub_type));
    let row = maker_effects().iter().find(|e| (e.kind & 0xff) == t && (e.sub_type & 0xff) == s)?;
    let g = row.group.replace(' ', "");
    Some(if row.subgroup.is_empty() { g } else { format!("{g}-{}", row.subgroup.replace(' ', "")) })
}

/// `SPELLBOOK_DESCRIPTION_IDS`: the TEXT.RSC record of each effect's spellbook box, by classic key.
pub const SPELLBOOK_DESCRIPTION_IDS: &[(&str, u32)] = &[
    ("0,255", 1202),
    ("1,0", 1204),
    ("1,1", 1205),
    ("1,2", 1206),
    ("2,255", 1207),
    ("3,0", 1209),
    ("3,1", 1210),
    ("3,2", 1211),
    ("4,0", 1212),
    ("4,1", 1213),
    ("4,2", 1214),
    ("5,255", 1215),
    ("6,0", 1216),
    ("6,1", 1217),
    ("6,2", 1218),
    ("7,0", 1219),
    ("7,1", 1220),
    ("7,2", 1221),
    ("7,3", 1222),
    ("7,4", 1223),
    ("7,5", 1225),
    ("7,6", 1224),
    ("7,7", 1226),
    ("8,0", 1227),
    ("8,1", 1228),
    ("8,2", 1229),
    ("8,3", 1230),
    ("8,4", 1231),
    ("9,0", 1232),
    ("9,1", 1233),
    ("9,2", 1234),
    ("9,3", 1235),
    ("9,4", 1236),
    ("9,5", 1237),
    ("9,6", 1238),
    ("9,7", 1239),
    ("10,0", 1240),
    ("10,1", 1241),
    ("10,2", 1242),
    ("10,3", 1243),
    ("10,4", 1244),
    ("10,5", 1245),
    ("10,6", 1246),
    ("10,7", 1247),
    ("10,8", 1248),
    ("10,9", 1249),
    ("11,0", 1250),
    ("11,1", 1251),
    ("11,2", 1252),
    ("11,3", 1253),
    ("11,4", 1254),
    ("11,5", 1255),
    ("11,6", 1256),
    ("11,7", 1257),
    ("11,8", 1258),
    ("11,9", 1259),
    ("12,255", 1303),
    ("13,0", 1260),
    ("13,1", 1261),
    ("14,255", 1262),
    ("15,255", 1263),
    ("16,255", 1264),
    ("17,255", 1265),
    ("18,255", 1266),
    ("19,255", 1267),
    ("20,255", 1268),
    ("21,255", 1269),
    ("22,255", 1270),
    ("23,0", 1271),
    ("23,1", 1272),
    ("24,0", 1273),
    ("24,1", 1274),
    ("25,255", 1275),
    ("26,255", 1276),
    ("27,255", 1277),
    ("28,255", 1278),
    ("29,255", 1279),
    ("30,255", 1282),
    ("31,255", 1283),
    ("33,0", 1285),
    ("33,1", 1286),
    ("33,2", 1287),
    ("33,3", 1288),
    ("34,255", 1289),
    ("35,255", 1290),
    ("39,0", 1296),
    ("39,1", 1297),
    ("39,2", 1298),
    ("40,255", 1299),
    ("43,255", 1302),
    ("44,255", 1305),
];

/// `spellBookDescriptionId(key)`.
pub fn spell_book_description_id(key: &str) -> Option<u32> {
    SPELLBOOK_DESCRIPTION_IDS.iter().find(|(k, _)| *k == key).map(|(_, id)| *id)
}

/// `SPELLMAKER_DESCRIPTION_OFFSET`: the settings editor's record is the spellbook's plus this.
pub const SPELLMAKER_DESCRIPTION_OFFSET: u32 = 300;

/// `spellMakerDescriptionId(key)`: the spellbook's record plus 300, except Drain Personality and Drain Speed, whose
/// spell-maker records keep plain ascending order.
pub fn spell_maker_description_id(key: &str) -> Option<u32> {
    match key {
        "7,5" => Some(1524),
        "7,6" => Some(1525),
        _ => spell_book_description_id(key).map(|id| id + SPELLMAKER_DESCRIPTION_OFFSET),
    }
}

/// `PORT_EFFECT_DESCRIPTIONS`: the port's own effects' boxes, which no TEXT.RSC record names.
pub const PORT_EFFECT_DESCRIPTIONS: &[(&str, &[&str])] = &[
    (
        "45,255",
        &[
            "Resurrect",
            "Calls a fallen party member back from death.",
            "Cast by touch at their body; they rise where",
            "they fell, with 30% of their health.",
        ],
    ),
    (
        "46,255",
        &[
            "Shared Cartography",
            "While it lasts, the parts of a dungeon you",
            "map are drawn on your party's maps too,",
            "for those in the same dungeon.",
        ],
    ),
];

/// `portEffectDescription(key)`.
pub fn port_effect_description(key: &str) -> Option<&'static [&'static str]> {
    PORT_EFFECT_DESCRIPTIONS.iter().find(|(k, _)| *k == key).map(|(_, d)| *d)
}

/// The eleven settings' names, in DFU's EffectSettings order (the JS object's key order).
pub const SETTING_NAMES: [&str; 11] = [
    "durationBase",
    "durationPlus",
    "durationPerLevel",
    "chanceBase",
    "chancePlus",
    "chancePerLevel",
    "magnitudeBaseMin",
    "magnitudeBaseMax",
    "magnitudePlusMin",
    "magnitudePlusMax",
    "magnitudePerLevel",
];

/// `${v}` as JS prints a field of the record: a number, or `undefined` when missing.
fn key_part(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => "[object Object]".into(),
    }
}

/// `classicEffectSettings(e)`: DFU's defaults (all 1), then each component the effect supports copied off the classic
/// record (`?? 0`), its per-level divisor at least 1. The answer is in `SETTING_NAMES` order. The record's numbers
/// are read as numbers; a missing one is 0.
pub fn classic_effect_settings(e: Option<&Value>) -> [f64; 11] {
    let mut s = [1.0; 11];
    let Some(e) = e.filter(|v| !v.is_null()) else { return s };
    let sub = to_int32(e.get("subType").and_then(Value::as_f64).unwrap_or(0.0)) & 0xff;
    let Some(t) = effect_by_key(&format!("{},{sub}", key_part(e.get("type")))) else { return s };
    let n = |k: &str| e.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let per = |k: &str| dfo_js::max(n(k), 1.0);
    if t.duration {
        s[0..3].copy_from_slice(&[n("durationBase"), n("durationMod"), per("durationPerLevel")]);
    }
    if t.chance {
        s[3..6].copy_from_slice(&[n("chanceBase"), n("chanceMod"), per("chancePerLevel")]);
    }
    if t.magnitude {
        s[6..11].copy_from_slice(&[
            n("magnitudeBaseLow"),
            n("magnitudeBaseHigh"),
            n("magnitudeLevelBase"),
            n("magnitudeLevelHigh"),
            per("magnitudePerLevel"),
        ]);
    }
    s
}

/// `effectMacroSource(e)`: each setting as `String(v)`, the rows the spellbook's description records print.
pub fn effect_macro_source(e: Option<&Value>) -> Vec<(&'static str, String)> {
    SETTING_NAMES.iter().zip(classic_effect_settings(e)).map(|(k, v)| (*k, num_str(v))).collect()
}
