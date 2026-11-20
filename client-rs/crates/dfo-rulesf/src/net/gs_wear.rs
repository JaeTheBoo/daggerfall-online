//! What other players of the room wear, as the game server tells it (`src/net/gsWear.js` readGsKit), with each row
//! held to src/net/wire.js validLookItem (dfo-wire `relay::law::core::valid_look_item`). `readGsWear`, `readGsWorn` and the
//! refusal's words are dfo-net `gs_hosts::wear` and dfo-wire `gs::read`.
//!
//! Left out: `kitOf` lays the server's own copy of a character into rows (game-server/src/seatWear.js).

use serde_json::Value;

use dfo_wire::relay::law::core::valid_look_item;

/// `GS_KITS_MAX`: the kits one frame may carry.
pub const GS_KITS_MAX: usize = 64;
/// src/net/wire.js `MAX_LOOK_ITEMS`: the rows one kit may carry.
pub const MAX_LOOK_ITEMS: usize = 27;

/// One player's kit: their id and their rows, or None when the server holds none for them.
pub type Kit = (String, Option<Vec<Value>>);

/// src/net/wire.js `whoIdOf({ id })`: `/^[A-Za-z0-9_-]{4,40}$/`.
fn who_id(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    ((4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
        .then(|| s.to_string())
}

/// `readGsKit(frame)`: each player's rows, a row the look law refuses dropped; None for a frame out of shape.
pub fn read_gs_kit(frame: &Value) -> Option<Vec<Kit>> {
    let list = frame.get("k")?.as_array()?;
    if list.is_empty() || list.len() > GS_KITS_MAX {
        return None;
    }
    let mut out = Vec::new();
    for e in list {
        let e = e.as_array().filter(|e| e.len() == 2)?;
        let id = who_id(&e[0])?;
        if e[1].is_null() {
            out.push((id, None));
            continue;
        }
        let rows = e[1].as_array().filter(|r| r.len() <= MAX_LOOK_ITEMS)?;
        let rows = rows.iter().map(valid_look_item).filter(|r| !r.is_null() && r != &Value::Bool(false)).collect();
        out.push((id, Some(rows)));
    }
    Some(out)
}
