//! Whether a piece answers a commission (`src/net/writLaw.js` `commissionFilledBy`): the market's pieces host
//! (`src/scenes/marketPiecesHost.js`) asks it of each piece a player could hand in.

use dfo_items::js::{ge, strict_eq, truthy};
use serde_json::Value;

/// `commissionFilledBy(c, piece)`: the recipe the commission asks (`===`), and at least the quality it asks, where it
/// asks one (`c.quality == null` asks none).
pub fn commission_filled_by(c: &Value, piece: Option<&Value>) -> bool {
    let Some(piece) = piece.filter(|p| truthy(Some(p))) else { return false };
    let asked = c.get("quality").filter(|q| !q.is_null());
    strict_eq(piece.get("recipe"), c.get("recipe"))
        && asked.is_none_or(|q| {
            let pq = piece.get("quality");
            pq.and_then(Value::as_f64).is_some_and(|x| x.fract() == 0.0) && ge(pq, Some(q))
        })
}
