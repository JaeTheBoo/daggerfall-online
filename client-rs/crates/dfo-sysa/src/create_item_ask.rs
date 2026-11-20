//! `src/systems/createItemAsk.js`: a Create Item's piece picked where the server holds it. The pick is told to the game
//! server as a deed and the home mints the piece; elsewhere the page mints it as it always did.

use serde_json::Value;

/// `conjureServed()`: the home lays served pieces, a deed door is open and the cast went to a game server.
pub fn conjure_served(home_lays_served: bool, deed_served: bool, served_casts: bool) -> bool {
    home_lays_served && deed_served && served_casts
}

/// What a pick of row `i` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConjurePick {
    /// Told to the game server as the deed `{ k: 'ci', x: i }`; the page mints nothing.
    Deed(i64),
    /// The page mints the piece itself (`grantCreatedItem`).
    Mint(i64),
}

/// `conjurePicked(entity, i)`'s decision.
pub fn conjure_picked(served: bool, i: i64) -> ConjurePick {
    if served {
        ConjurePick::Deed(i)
    } else {
        ConjurePick::Mint(i)
    }
}

/// `conjuredLine(made)`: "Arrow (12) conjured."; the count only above one.
pub fn conjured_line(name: &str, stack_count: f64) -> String {
    if stack_count > 1.0 {
        format!("{name} ({}) conjured.", crate::js::num_str(stack_count))
    } else {
        format!("{name} conjured.")
    }
}

/// `conjureTold(f, entity)`: the home's word on a piece it conjured. Answers the line to say when the piece `f.u` is in
/// `items`, or `None` (the JS answers false and says nothing).
pub fn conjure_told(f: &Value, items: &[Value]) -> Option<String> {
    if f.get("w").and_then(Value::as_str) != Some("conj") {
        return None;
    }
    let uid = f.get("u").and_then(Value::as_str)?;
    let made = items.iter().find(|it| it.get("uid").and_then(Value::as_str) == Some(uid))?;
    let name = crate::js::js_string(made.get("name").unwrap_or(&Value::Null));
    let n = made.get("stackCount").and_then(Value::as_f64).unwrap_or(f64::NAN);
    Some(conjured_line(&name, n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn told() {
        let items = [json!({ "uid": "a", "name": "Arrow", "stackCount": 3 })];
        assert_eq!(conjure_told(&json!({ "w": "conj", "u": "a" }), &items).as_deref(), Some("Arrow (3) conjured."));
        assert_eq!(conjure_told(&json!({ "w": "conj", "u": "b" }), &items), None);
        assert_eq!(conjure_told(&json!({ "w": "x", "u": "a" }), &items), None);
        assert_eq!(conjure_picked(conjure_served(true, true, true), 4), ConjurePick::Deed(4));
    }
}
