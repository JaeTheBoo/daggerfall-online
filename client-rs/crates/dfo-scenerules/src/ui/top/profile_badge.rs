//! The character badge's line (`src/ui/profileBadge.js`).

use serde_json::Value;

use crate::js::{number_to_string, truthy, value_to_string};

/// `characterLine(save)`: "Name · level N", or "No character yet".
pub fn character_line(save: &Value) -> String {
    if !truthy(Some(save)) {
        return "No character yet".into();
    }
    let name = save.get("name").filter(|v| truthy(Some(v))).map_or("Unnamed".into(), value_to_string);
    match save.get("level").and_then(Value::as_f64).filter(|x| x.is_finite()) {
        Some(lv) => format!("{name} \u{b7} level {}", number_to_string(lv)),
        None => name,
    }
}
