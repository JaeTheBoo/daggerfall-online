//! The questlines layer's binding vocabulary (`src/systems/questlines/qlLaw.js` BINDING_KINDS, bindingSymbols,
//! QUESTLINES_PREF) and the questlines' own quest-table row (`src/systems/questlines/qlActions.js` QL_PLACE_ROWS).
//! The rest of src/systems/questlines/qlLaw.js is dfo-quest `questlines::law` and `questlines::state` (QL_STAMP, the state's reads and
//! writes); `startStamp` is `QlState::default()` while the switch is on, and `isStamped` is a quest holding a state.
//! src/systems/questlines/qlActions.js's six actions are dfo-quest `action` (QlAsk .. QlGone, ASK_AGAIN_TICKS).

use serde_json::Value;

use dfo_quest::questlines::law::sym_name;

/// `QUESTLINES_PREF`: the Features row's prefs key for the layer's switch.
pub const QUESTLINES_PREF: &str = "questlines";

/// `BINDING_KINDS`: the kinds a sheet's binding may name.
pub const BINDING_KINDS: [&str; 15] = [
    "started",
    "ended",
    "success",
    "task",
    "item",
    "clock",
    "clockDone",
    "step",
    "global",
    "foeDead",
    "act",
    "choice",
    "all",
    "any",
    "not",
];

/// `QL_PLACE_ROWS`: the questlines' own place rows of the quest tables (a mod's rows, each laid unless its key is).
pub const QL_PLACE_ROWS: [&str; 1] = ["templeArkay,        0, 14, 21"];

/// `String(v)` for the symbol a binding names.
fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => dfo_js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Array(a) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { js_string(x) }).collect::<Vec<_>>().join(",")
        }
        Value::Object(_) => "[object Object]".into(),
        Value::Null => "null".into(),
    }
}

/// `bindingSymbols(b)`: every symbol a binding names, as `(kind, name)`, depth first as the JS walks (`all`, `any`,
/// `not`, then the binding's own task, item, clock, clockDone and foeDead).
pub fn binding_symbols(b: &Value, out: &mut Vec<(String, String)>) {
    let Some(o) = b.as_object() else { return };
    for k in ["all", "any"] {
        if let Some(Value::Array(xs)) = o.get(k) {
            for x in xs {
                binding_symbols(x, out);
            }
        }
    }
    if let Some(n) = o.get("not").filter(|v| dfo_items::js::truthy(Some(v))) {
        binding_symbols(n, out);
    }
    for k in ["task", "item", "clock", "clockDone", "foeDead"] {
        if let Some(v) = o.get(k).filter(|v| !v.is_null()) {
            out.push((k.into(), sym_name(&js_string(v))));
        }
    }
}
