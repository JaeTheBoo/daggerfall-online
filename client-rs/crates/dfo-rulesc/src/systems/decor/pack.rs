//! The owner's own things' doors (`src/systems/decor/decorPack.js`), their pure part: where one lives while it stands
//! nowhere (`decorHome`), which of a room's own things its restored pieces no longer stand (`returnUnstood`), and the
//! line said when they come back.
//!
//! Left out: `decorPackTake` and `decorPackGive` move records in the live pack through src/systems/item/itemTransfer.js `applyTransfer`
//! and src/systems/inventory.js `addItem`, which the host keeps until src/systems/item/itemTransfer.js is ported.

use std::collections::HashSet;

use dfo_tail::decor::furnish::{is_furnishing, own_back_lines};
use serde_json::Value;

use crate::js::number_to_string;

/// `decorHome(item)`'s list: the furnisher's deliveries for a piece of furniture, else the pack.
pub fn decor_home_list(item: Option<&Value>) -> &'static str {
    if is_furnishing(item) {
        "furnishings"
    } else {
        "items"
    }
}

/// `returnUnstood`'s pick: the room's own ids that no restored piece stands, in the room's order.
pub fn unstood_ids<'a>(own_ids: &'a [String], pieces: &[Value]) -> Vec<&'a str> {
    // the JS's Set holds the ids as they are: only a string id matches an own id
    let standing: HashSet<&str> = pieces.iter().filter_map(|p| p.get("id").and_then(Value::as_str)).collect();
    own_ids.iter().map(String::as_str).filter(|id| !standing.contains(*id)).collect()
}

/// `returnUnstood`'s line for the things that came back (the pack's, then the furniture's); empty for none.
pub fn unstood_back_line(back: &[Value]) -> String {
    if back.is_empty() {
        return String::new();
    }
    own_back_lines(back, &|n| {
        if n == 1.0 {
            "One of your things was no longer here and went back to your pack.".into()
        } else {
            format!("{} of your things were no longer here and went back to your pack.", number_to_string(n))
        }
    })
}
