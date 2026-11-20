//! Picking a pocket (`src/net/realm/pocketLaw.js`): the frame a pick asks with, the chance, the roll and the answer the
//! page reads back.

use serde_json::{json, Value};

use crate::js::{max, min};
use crate::net::v::{is_safe, len16, rec, s, undef, whole};

/// `POCKET_NOTHING`: the chance in a hundred a lifted pocket holds nothing.
pub const POCKET_NOTHING: f64 = 33.0;
/// `FOE_LEVEL_MAX` (src/net/wire.js).
const FOE_LEVEL_MAX: f64 = 100.0;

/// `MARK`: `/^[\w:.,|-]{1,96}$/`.
fn mark_ok(m: &str) -> bool {
    (1..=96).contains(&len16(m)) && m.bytes().all(|b| b.is_ascii_alphanumeric() || b"_:.,|-".contains(&b))
}

/// `pocketFrameOk`.
pub fn pocket_frame_ok(m: Option<&Value>) -> bool {
    let Some(o) = rec(m) else { return false };
    s(o.get("m")).is_some_and(mark_ok) && (undef(o.get("lv")) || whole(o.get("lv"), 1.0, FOE_LEVEL_MAX))
}

/// `pocketChance`: `pp` moved five a level the picker stands over the mark, held to 5..95.
pub fn pocket_chance(pp: f64, level: f64, lv: Option<f64>) -> f64 {
    max(5.0, min(95.0, pp + lv.map_or(0.0, |lv| 5.0 * (level - lv))))
}

/// `pocketRolled`: `{ ok, g }` over three rolls in [0, 1).
pub fn pocket_rolled(pp: f64, level: f64, lv: Option<f64>, rolls: &mut dyn FnMut() -> f64) -> Value {
    if (rolls() * 100.0).floor() >= pocket_chance(pp, level, lv) {
        return json!({ "ok": false, "g": 0 });
    }
    if (rolls() * 100.0).floor() < POCKET_NOTHING {
        return json!({ "ok": true, "g": 0 });
    }
    json!({ "ok": true, "g": (rolls() * 6.0).floor() + 1.0 })
}

/// `readPocketAnswer`: the relay's `pocketed` answer, or None.
pub fn read_pocket_answer(f: Option<&Value>) -> Option<Value> {
    let f = f.filter(|f| f.is_object() || f.is_array())?;
    if s(f.get("t")) != Some("pocketed") || !is_safe(f.get("q")) {
        return None;
    }
    let q = f["q"].clone();
    if f.get("ok") == Some(&Value::Bool(true))
        && f.get("got").is_some_and(Value::is_boolean)
        && whole(f.get("g"), 0.0, 6.0)
    {
        return Some(json!({ "q": q, "ok": true, "got": f["got"], "g": f["g"] }));
    }
    let why = s(f.get("why")).unwrap_or("refused");
    Some(json!({ "q": q, "ok": false, "why": why }))
}
