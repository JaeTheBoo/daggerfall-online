//! A vendored mod's own switches (`src/systems/modSettings.js`, its rules, not the Mods pane): the declarations, the
//! value kinds and their coercion, the store's one-time migrations, the online lane's reads, and DFU presets.
//!
//! The declarations are `data/mod_settings.json`, written from the JS's `MOD_SETTINGS` (every field but the
//! `description`, which is the Mods pane's player text); `conformance/realm/settings.mjs` holds the copy equal to the JS.
//! The JS keeps answers per key for speed; this store reads through every time (the same answers).

use crate::js::{round, to_number};
use crate::online::lane;
use dfo_motor::jsmath::{max as jmax, min as jmin};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

/// `src/systems/modSettings.js STORE_KEY`: the store's one storage key.
pub const STORE_KEY: &str = "dfjs-mod-settings";

/// Every vendored mod with switches (`MOD_SETTINGS`): `{ vendor: { title, author, keys: { key: def } } }`.
pub fn mod_settings() -> &'static Map<String, Value> {
    static T: OnceLock<Map<String, Value>> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../../data/mod_settings.json")).unwrap_or_default())
}

/// `src/systems/modSettings.js declaredKey`: a key's declaration, own keys only.
pub fn declared_key(vendor: &str, key: &str) -> Option<&'static Value> {
    mod_settings().get(vendor)?.get("keys")?.get(key)
}

/// `src/systems/modSettings.js KEY_MIGRATIONS`: a stored value exactly `was` is let go, once.
pub const KEY_MIGRATIONS: [(&str, &str, &str); 3] = [
    ("handheld-torches", "Handling.ToggleLightInput", "F"),
    ("horse-cart-and-cargo", "Hotkeys.QuickMountDismount", "F7"),
    ("horse-cart-and-cargo", "Hotkeys.SummonTransport", "F10"),
];
/// `src/systems/modSettings.js SWITCH_RESETS`: a stored value without its stamp is let go, once.
pub const SWITCH_RESETS: [(&str, &str, &str); 4] = [
    ("diverse-weapons", "WeaponWidgetPreset", "WeaponWidgetPreset@DISC20"),
    ("pcaao", "equipmentDamageEnhanced", "equipmentDamageEnhanced@WEAR-VANILLA"),
    ("pcaao", "fadingEnchantedItems", "fadingEnchantedItems@WEAR-VANILLA"),
    ("roleplay-realism", "equipDamage", "equipDamage@WEAR-VANILLA"),
];
/// `src/systems/modSettings.js RETIRED_KEYS`: a key taken off the pane; its stored value is let go.
pub const RETIRED_KEYS: [(&str, &str); 1] = [("roleplay-realism", "fightersTeachHandToHand")];

fn num_field(def: &Value, k: &str) -> Option<f64> {
    def.get(k).and_then(Value::as_f64)
}

/// `src/systems/modSettings.js isIntKey`: a slider of whole numbers (min and max, not float).
pub fn is_int_key(def: &Value) -> bool {
    num_field(def, "min").is_some() && num_field(def, "max").is_some() && !crate::js::truthy(def.get("float"))
}
/// `src/systems/modSettings.js isFloatKey`.
pub fn is_float_key(def: &Value) -> bool {
    def.get("float") == Some(&Value::Bool(true)) && num_field(def, "min").is_some() && num_field(def, "max").is_some()
}
/// `src/systems/modSettings.js isChoiceKey`: the value is an index into `options`.
pub fn is_choice_key(def: &Value) -> bool {
    def.get("options").is_some_and(Value::is_array)
}
/// `src/systems/modSettings.js isTextKey`: a key name.
pub fn is_text_key(def: &Value) -> bool {
    def.get("text") == Some(&Value::Bool(true))
}
/// `src/systems/modSettings.js isTupleKey`: a pair of ints or floats.
pub fn is_tuple_key(def: &Value) -> bool {
    matches!(def.get("tuple").and_then(Value::as_str), Some("int" | "float"))
}
/// `src/systems/modSettings.js isColorKey`: an `#rrggbbaa` string.
pub fn is_color_key(def: &Value) -> bool {
    def.get("color") == Some(&Value::Bool(true))
}

/// `src/systems/modSettings.js colorKeyRgba`: a colour in either spelling (or four numbers) as `[r, g, b, a]` 0..255.
pub fn color_key_rgba(value: &Value) -> Option<[u8; 4]> {
    if let Some(a) = value.as_array() {
        if a.len() == 4 {
            let n: Vec<f64> = a.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
            if n.len() == 4 {
                return Some([0, 1, 2, 3].map(|i| n[i].trunc().clamp(0.0, 255.0) as u8));
            }
        }
    }
    let s = value.as_str()?.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let s = s.strip_prefix('#').unwrap_or(s);
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let doubled = |s: &str| s.chars().flat_map(|c| [c, c]).collect::<String>();
    let full = match s.len() {
        3 => doubled(s) + "ff",
        4 => doubled(s),
        6 => format!("{s}ff"),
        8 => s.to_string(),
        _ => return None,
    };
    let byte = |i: usize| u8::from_str_radix(&full[i..i + 2], 16).unwrap_or(0);
    Some([byte(0), byte(2), byte(4), byte(6)])
}

/// `src/systems/modSettings.js colorKeyHex`: `#rrggbbaa`, lower case.
pub fn color_key_hex(value: &Value) -> Option<String> {
    color_key_rgba(value).map(|c| format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3]))
}

fn n(x: f64) -> Value {
    crate::js::num(x)
}

/// `src/systems/modSettings.js coerce`: a value read as its declaration's kind; an unreadable one is the default.
pub fn coerce(def: &Value, v: &Value) -> Value {
    let default = def.get("default").cloned().unwrap_or(Value::Null);
    let thousandth = |x: f64| round(x * 1000.0) / 1000.0;
    if is_color_key(def) {
        return color_key_hex(v).map_or(default, Value::String);
    }
    if is_text_key(def) {
        let t = v.as_str().map(|s| s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')).unwrap_or("");
        return if t.is_empty() { default } else { Value::String(t.into()) };
    }
    if is_tuple_key(def) {
        let Some(a) = v.as_array().filter(|a| a.len() == 2) else { return default };
        let int = def["tuple"] == "int";
        let pair: Vec<f64> =
            a.iter().map(|x| to_number(Some(x))).map(|x| if int { x.trunc() } else { thousandth(x) }).collect();
        return if pair.iter().all(|x| x.is_finite()) {
            Value::Array(pair.into_iter().map(n).collect())
        } else {
            default
        };
    }
    if is_choice_key(def) {
        let x = to_number(Some(v)).trunc();
        let len = def["options"].as_array().map_or(0, Vec::len) as f64;
        return if x.is_finite() { n(jmax(0.0, jmin(len - 1.0, x))) } else { default };
    }
    let (min, max) = (num_field(def, "min").unwrap_or(0.0), num_field(def, "max").unwrap_or(0.0));
    if is_float_key(def) {
        let f = to_number(Some(v));
        return if f.is_finite() { n(jmax(min, jmin(max, thousandth(f)))) } else { default };
    }
    if !is_int_key(def) {
        return Value::Bool(crate::js::truthy(Some(v)));
    }
    let x = to_number(Some(v)).trunc();
    if x.is_finite() {
        n(jmax(min, jmin(max, x)))
    } else {
        default
    }
}

/// `src/systems/modSettings.js migrate`: the store's one-time repairs (an unvendored mod's entry, a retired key, a key moved off a
/// spent binding, a switch whose default moved). Answers whether anything changed.
pub fn migrate(m: &mut Map<String, Value>) -> bool {
    let mut changed = false;
    let before = m.len();
    m.retain(|vendor, _| mod_settings().contains_key(vendor));
    changed |= m.len() != before;
    for (vendor, key) in RETIRED_KEYS {
        if let Some(held) = m.get_mut(vendor).and_then(Value::as_object_mut) {
            changed |= held.shift_remove(key).is_some();
        }
    }
    for (vendor, key, was) in KEY_MIGRATIONS {
        if let Some(held) = m.get_mut(vendor).and_then(Value::as_object_mut) {
            if held.get(key).and_then(Value::as_str) == Some(was) {
                held.shift_remove(key);
                changed = true;
            }
        }
    }
    for (vendor, key, stamp) in SWITCH_RESETS {
        if let Some(held) = m.get_mut(vendor).and_then(Value::as_object_mut) {
            if held.contains_key(key) && held.get(stamp) != Some(&Value::Bool(true)) {
                held.shift_remove(key);
                changed = true;
            }
        }
    }
    changed
}

/// The page's state the mod reads depend on: whether it is online, and how deep a room's base roll is (`asTheRoom`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// The JS record's `online`.
    pub online: bool,
    /// The JS record's `roomRoll`.
    pub room_roll: u32,
}

/// `src/systems/modSettings.js onlineModSetting`: the value a key reads online when the room owns it, else none.
pub fn online_mod_setting(vendor: &str, key: &str, page: Page) -> Option<Value> {
    if let Some(v) = lane::online_forced_mod_setting(vendor, key, page.online) {
        return Some(v.clone());
    }
    let def = declared_key(vendor, key)?;
    lane::online_whole_mod_key(vendor, key, page.online, page.room_roll > 0, false)
        .then(|| def.get("default").cloned().unwrap_or(Value::Null))
}

/// The switches' store (the player's saved values) and the read path over it.
#[derive(Clone, Debug, Default)]
pub struct ModStore {
    /// vendor -> key -> the stored value (and a reset's stamp).
    pub memory: Map<String, Value>,
    /// `modSettingsGeneration`: moves on every write.
    pub generation: u64,
    /// `latchModLoaded`'s answers.
    pub loaded_for_game: HashMap<String, bool>,
}

impl ModStore {
    /// `src/systems/modSettings.js load`: the stored text (`None`: no storage), migrated. Answers the store and whether the
    /// migration changed it (the JS then writes it back: `to_text`).
    pub fn load(raw: Option<&str>) -> (ModStore, bool) {
        let mut memory = match raw.filter(|r| !r.is_empty()).map(serde_json::from_str::<Value>) {
            Some(Ok(Value::Object(m))) => m,
            _ => Map::new(),
        };
        let changed = migrate(&mut memory);
        (ModStore { memory, ..Default::default() }, changed)
    }

    /// The text `save()` writes.
    pub fn to_text(&self) -> String {
        crate::js::stringify(&Value::Object(self.memory.clone()))
    }

    /// `src/systems/modSettings.js modSetting`: the room's value online where it owns the key, else the stored value coerced,
    /// else the declared default. An undeclared key is the JS's throw.
    pub fn get(&self, vendor: &str, key: &str, page: Page) -> Result<Value, String> {
        let def =
            declared_key(vendor, key).ok_or_else(|| format!("modSetting: {vendor}/{key} is not a declared switch"))?;
        if let Some(forced) = online_mod_setting(vendor, key, page) {
            return Ok(forced);
        }
        Ok(match self.memory.get(vendor).and_then(|h| h.get(key)) {
            None => def.get("default").cloned().unwrap_or(Value::Null),
            Some(v) => coerce(def, v),
        })
    }

    /// `src/systems/modSettings.js modSettingIfDeclared`: none for a mod or key the port has not vendored.
    pub fn get_if_declared(&self, vendor: &str, key: &str, page: Page) -> Option<Value> {
        declared_key(vendor, key).and_then(|_| self.get(vendor, key, page).ok())
    }

    /// `src/systems/modSettings.js storedModSetting`: the raw saved value, none when never touched.
    pub fn stored(&self, vendor: &str, key: &str) -> Option<Value> {
        declared_key(vendor, key)?;
        self.memory.get(vendor)?.get(key).cloned()
    }

    /// `src/systems/modSettings.js modSettingsOf`: every key of one mod, resolved, in declaration order.
    pub fn settings_of(&self, vendor: &str, page: Page) -> Result<Map<String, Value>, String> {
        let keys = mod_settings()
            .get(vendor)
            .and_then(|v| v.get("keys"))
            .and_then(Value::as_object)
            .ok_or_else(|| format!("modSettingsOf: {vendor} is not a vendored mod with switches"))?;
        keys.keys().map(|k| self.get(vendor, k, page).map(|v| (k.clone(), v))).collect()
    }

    /// `src/systems/modSettings.js setModSetting`: stores the coerced value (and a reset's stamp) and answers it. The caller saves
    /// `to_text()`.
    pub fn set(&mut self, vendor: &str, key: &str, value: &Value) -> Result<Value, String> {
        let def = declared_key(vendor, key)
            .ok_or_else(|| format!("setModSetting: {vendor}/{key} is not a declared switch"))?;
        let v = coerce(def, value);
        let held = self.memory.entry(vendor).or_insert_with(|| Value::Object(Map::new()));
        if !held.is_object() {
            *held = Value::Object(Map::new());
        }
        if let Some(h) = held.as_object_mut() {
            h.insert(key.into(), v.clone());
            for (rv, rk, stamp) in SWITCH_RESETS {
                if rv == vendor && rk == key {
                    h.insert(stamp.into(), Value::Bool(true));
                }
            }
        }
        self.generation += 1;
        Ok(v)
    }

    /// `src/systems/modSettings.js latchModLoaded`.
    pub fn latch_loaded(&mut self, vendor: &str, on: bool) -> bool {
        self.loaded_for_game.insert(vendor.into(), on);
        on
    }

    /// `src/systems/modSettings.js modLatchedOn`: none for a vendor no host latched.
    pub fn latched_on(&self, vendor: &str) -> Option<bool> {
        self.loaded_for_game.get(vendor).copied()
    }
}

/// `src/systems/modSettings.js flattenModPreset`: a DFU preset (`{ Section: { Key: "string" } }`) as this store's `Section.Key`
/// map, each value coerced by its declaration ("True"/"False" read as booleans), undeclared keys dropped.
pub fn flatten_mod_preset(vendor: &str, values: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    let (Some(keys), Some(sections)) =
        (mod_settings().get(vendor).and_then(|v| v.get("keys")).and_then(Value::as_object), values.as_object())
    else {
        return out;
    };
    for (section, entries) in sections {
        let Some(entries) = entries.as_object() else { continue };
        for (key, raw) in entries {
            let name = format!("{section}.{key}");
            let Some(def) = keys.get(&name) else { continue };
            let v = match raw.as_str().map(|s| s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')) {
                Some(t) if t.eq_ignore_ascii_case("true") => Value::Bool(true),
                Some(t) if t.eq_ignore_ascii_case("false") => Value::Bool(false),
                _ => raw.clone(),
            };
            out.insert(name, coerce(def, &v));
        }
    }
    out
}
