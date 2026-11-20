//! The line a player reads when the home takes pieces back out of the pack (src/systems/packRefusals.js): the first
//! piece by its name, how many more went with it, and why. Saying the line is the host's (`hudText`).

use crate::js::{safe_int_v, trim};
use serde_json::Value;

/// `REFUSED_WHY[no]`: why the home refused a piece; a reason not named reads as `source`.
pub fn refused_why(no: &str) -> &'static str {
    match no {
        "law" => "The game does not make a piece like it.",
        "gold" => "You did not have the gold it costs.",
        "gone" => "It had already left your pack.",
        "changed" => "It changed after you put it down.",
        "wait" => "Its owner never let it go.",
        "kept" => "It comes back when the quest step that gives it is done.",
        _ => "The server does not know where it came from.",
    }
}

/// A piece's name: `long_name` (src/systems/item/itemInfo.js itemLongName, the caller's), trimmed, else its own `name`, else "a piece".
pub fn name_of(it: &Value, long_name: &dyn Fn(&Value) -> Option<String>) -> String {
    if let Some(n) = long_name(it) {
        let t = trim(&n);
        if !t.is_empty() {
            return t.to_string();
        }
    }
    match it.get("name").and_then(Value::as_str) {
        Some(n) if !trim(n).is_empty() => n.to_string(),
        _ => "a piece".into(),
    }
}

fn gone(list: &[Value]) -> Vec<&Value> {
    list.iter().filter(|r| safe_int_v(r.get("n")).is_some_and(|n| n > 0.0)).collect()
}

fn what(r: &Value, long_name: &dyn Fn(&Value) -> Option<String>) -> String {
    let n = r["n"].as_f64().unwrap_or(0.0);
    let name = name_of(r.get("it").unwrap_or(&Value::Null), long_name);
    if n > 1.0 {
        format!("{name} ({})", crate::js::number_to_string(n))
    } else {
        name
    }
}

fn and_more(more: usize) -> String {
    match more {
        0 => String::new(),
        1 => " and one more piece".into(),
        m => format!(" and {m} more pieces"),
    }
}

/// `refusedLine(refused)`: `[{ it, n, no }]` as one line, or "" for none.
pub fn refused_line(refused: &[Value], long_name: &dyn Fn(&Value) -> Option<String>) -> String {
    let g = gone(refused);
    let Some(first) = g.first() else { return String::new() };
    let why = refused_why(first.get("no").and_then(Value::as_str).unwrap_or(""));
    format!("The server took back {}{}. {why}", what(first, long_name), and_more(g.len() - 1))
}

/// `unsoldLine(back)`: `[{ it, n }]` sold pieces no counter took, back in the pack, or "" for none.
pub fn unsold_line(back: &[Value], long_name: &dyn Fn(&Value) -> Option<String>) -> String {
    let k = gone(back);
    let Some(one) = k.first() else { return String::new() };
    let more = k.len() - 1;
    let it_is = if more == 0 && one["n"].as_f64() == Some(1.0) { "It is" } else { "They are" };
    format!("The counter could not buy {}{}. {it_is} back in your pack.", what(one, long_name), and_more(more))
}
