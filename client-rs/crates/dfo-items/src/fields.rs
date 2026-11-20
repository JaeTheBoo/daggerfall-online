//! The item record's declared fields (`src/systems/item/itemFields.js` ITEM_FIELDS): each field's kind and bounds, and
//! `validItemField`, which the wire and the law ask of every declared field a record carries.

use serde_json::Value;

use crate::js;
use crate::lawdata::LawData;
use crate::marks::{valid_appearance_field, valid_sigil};
use crate::rarity::{field, is_int, valid_affix};

/// What `validItemField` makes of a field.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldCheck {
    /// The value as it stands (an undeclared field, an absent or `null` one, or one of its kind).
    Keep,
    /// A string past the bound, cut to it.
    Cut(String),
    /// Not the field's kind (`undefined`).
    Invalid,
}

/// Whether a field is declared (`isDeclaredItemField`).
pub fn is_declared(name: &str) -> bool {
    LawData::get().fields.contains_key(name)
}

/// `Number.isSafeInteger(v)`.
fn safe_int(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64)
        .is_some_and(|x| x.is_finite() && x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
}

/// `validEnchantment(e)`: an object with a whole `type` and `param`.
pub fn valid_enchantment(e: &Value) -> bool {
    e.is_object() && is_int(field(Some(e), "type")) && is_int(field(Some(e), "param"))
}

/// The array fields' element checks.
fn element_ok(name: &str, v: &Value) -> bool {
    let d = LawData::get();
    match name {
        "enchantments" | "customEnchantments" => valid_enchantment(v),
        "affixes" => valid_affix(Some(v)),
        "sockets" => v
            .as_str()
            .is_some_and(|s| d.socket_values.iter().any(|x| x == s)),
        "decks" => {
            let Value::Object(m) = v else { return false };
            let name_ok = m
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|s| js::utf16_len(s) <= 40);
            let cards_ok = match m.get("cards") {
                Some(Value::Array(c)) => {
                    c.len() <= 40
                        && c.iter().all(|c| {
                            c.as_str().is_some_and(|s| {
                                let n = js::utf16_len(s);
                                n > 0 && n <= 40
                            })
                        })
                }
                _ => false,
            };
            name_ok && cards_ok
        }
        "socketBought" => match v {
            Value::Array(p) if p.len() == 2 => {
                let first =
                    safe_int(p.first()) && p[0].as_f64().is_some_and(|x| (0.0..8.0).contains(&x));
                let second = p[1].is_null()
                    || (safe_int(p.get(1)) && p[1].as_f64().is_some_and(|x| x >= 0.0));
                first && second
            }
            _ => false,
        },
        _ => false,
    }
}

/// The object fields' checks (the object is a plain one, not an array).
fn object_ok(name: &str, v: &Value) -> bool {
    let o = Some(v);
    match name {
        "repairData" => {
            let key = field(o, "buildingKey");
            (key.is_some_and(Value::is_string) || is_int(key))
                && is_int(field(o, "timeStarted"))
                && is_int(field(o, "repairTime"))
        }
        "questSymbol" => field(o, "name").is_some_and(Value::is_string),
        "cursed" => valid_enchantment(v),
        "sigil" => valid_sigil(o),
        "wagonLook" => v.as_object().is_some_and(|m| {
            m.iter().all(|(k, x)| {
                matches!(k.as_str(), "o" | "w" | "f" | "c")
                    && is_int(Some(x))
                    && x.as_f64().is_some_and(|x| (0.0..6.0).contains(&x))
            })
        }),
        "appearance" => valid_appearance_field(o),
        _ => false,
    }
}

/// `validItemField(name, v)`.
pub fn valid_item_field(name: &str, v: &Value) -> FieldCheck {
    let Some(d) = LawData::get().fields.get(name) else {
        return FieldCheck::Keep;
    };
    if v.is_null() {
        return FieldCheck::Keep;
    }
    let ok = match d.kind.as_str() {
        "int" => {
            is_int(Some(v))
                && v.as_f64()
                    .is_some_and(|x| d.min.is_none_or(|m| x >= m) && d.max.is_none_or(|m| x <= m))
        }
        "number" => v
            .as_f64()
            .is_some_and(|x| x.is_finite() && d.min.is_none_or(|m| x >= m)),
        "bool" => v.is_boolean(),
        "string" => {
            let Some(s) = v.as_str() else {
                return FieldCheck::Invalid;
            };
            let max = d.max.unwrap_or(f64::INFINITY);
            if js::utf16_len(s) as f64 > max {
                // shortcut: a cut through a surrogate pair keeps the lone high half in JS; a Rust String cannot, so it reads U+FFFD
                let units: Vec<u16> = s.encode_utf16().take(max as usize).collect();
                return FieldCheck::Cut(String::from_utf16_lossy(&units));
            }
            true
        }
        "enum" => d
            .values
            .as_ref()
            .is_some_and(|vals| vals.iter().any(|x| js::strict_eq(Some(x), Some(v)))),
        "array" => match v {
            Value::Array(a) => a.iter().all(|e| element_ok(name, e)),
            _ => false,
        },
        "object" => v.is_object() && object_ok(name, v),
        _ => false,
    };
    if ok {
        FieldCheck::Keep
    } else {
        FieldCheck::Invalid
    }
}
