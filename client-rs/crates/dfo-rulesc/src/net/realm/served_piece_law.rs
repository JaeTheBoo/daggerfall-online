//! The pieces a served room made (`src/net/realm/servedPieceLaw.js`): a soul trapped, an item conjured, pieces
//! identified, as the game server tells them; and the made pieces laid in the character.

use serde_json::Value;

use crate::net::v::{is_safe, n, rec, s};

/// `SERVED_PIECE_KINDS`.
pub const SERVED_PIECE_KINDS: [&str; 3] = ["soul", "conj", "idfy"];
/// `IDENTIFY_PIECES_MOST`.
pub const IDENTIFY_PIECES_MOST: usize = 256;
/// `SOUL_KIND_MAX`.
pub const SOUL_KIND_MAX: f64 = 1023.0;
/// `CREATE_ITEM_ROWS.length` (src/systems/createItemRows.js).
// shortcut: the count is copied from dfo-sysa's CREATE_ITEM_ROWS (29), pinned by the fixture's edge cases; depend on
// dfo-sysa if another of its tables is needed here.
const CREATE_ITEM_ROWS: f64 = 29.0;

fn whole(v: Option<&Value>) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= 0.0)
}

fn uid_ok(u: &str) -> bool {
    u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// No two of a list the same (`new Set(u).size === u.length`).
fn distinct(a: &[Value]) -> bool {
    a.iter().enumerate().all(|(i, x)| !a[..i].contains(x))
}

/// `servedPieceValid`.
pub fn served_piece_valid(ev: Option<&Value>) -> bool {
    let Some(ev) = ev.filter(|e| e.is_object() || e.is_array()) else { return false };
    match s(ev.get("k")) {
        Some("soul") => {
            whole(ev.get("t"))
                && n(ev.get("t")).is_some_and(|t| t <= SOUL_KIND_MAX)
                && matches!(n(ev.get("ok")), Some(x) if x == 0.0 || x == 1.0)
        }
        Some("conj") => {
            whole(ev.get("x")) && n(ev.get("x")).is_some_and(|x| x < CREATE_ITEM_ROWS) && whole(ev.get("r"))
        }
        Some("idfy") => {
            let Some(u) = ev.get("u").and_then(Value::as_array) else { return false };
            let uids = (1..=IDENTIFY_PIECES_MOST).contains(&u.len())
                && distinct(u)
                && u.iter().all(|x| x.as_str().is_some_and(uid_ok));
            uids && ev
                .get("y")
                .and_then(Value::as_array)
                .is_some_and(|y| y.iter().all(|x| u.contains(x)) && distinct(y))
        }
        _ => false,
    }
}

/// `servedPiecesAdded`: the made pieces of a change (`m`) laid in `target`'s pack, each id once; answers how many.
pub fn served_pieces_added(target: &mut Value, ch: Option<&Value>) -> usize {
    let Some(m) = ch.and_then(|c| c.get("m")).and_then(Value::as_array) else { return 0 };
    let Some(t) = target.as_object_mut() else { return 0 };
    if !t.get("items").is_some_and(Value::is_array) {
        t.insert("items".into(), Value::Array(Vec::new()));
    }
    let Some(items) = t.get_mut("items").and_then(Value::as_array_mut) else { return 0 };
    let mut added = 0;
    for it in m {
        let Some(uid) = rec(Some(it)).and_then(|o| s(o.get("uid"))).filter(|u| uid_ok(u)) else { continue };
        if items.iter().any(|x| x.get("uid").and_then(Value::as_str) == Some(uid)) {
            continue;
        }
        items.push(it.clone());
        added += 1;
    }
    added
}
