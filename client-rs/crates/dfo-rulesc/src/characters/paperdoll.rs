//! The paperdoll's order (`src/characters/paperdoll/paperdoll.js` `paperdollOrder`): pieces drawn by their draw
//! order. `EQUIP_SLOTS` and `getTemplate` are dfo-items'.

use serde_json::Value;

/// `paperdollOrder`: a copy sorted by `drawOrder`, a stable sort.
// shortcut: a piece with no number for its order sorts last; the JS's NaN comparison leaves it wherever its sort
// puts it. Every piece the paperdoll draws carries one.
pub fn paperdoll_order(items: &[Value]) -> Vec<Value> {
    let mut out = items.to_vec();
    let at = |v: &Value| {
        let x = crate::js::to_number(v.get("drawOrder"));
        if x.is_nan() {
            f64::INFINITY
        } else {
            x
        }
    };
    dfo_js::sort_by(&mut out, |a, b| (at(a).partial_cmp(&at(b)).unwrap_or(std::cmp::Ordering::Equal)) as i8 as f64);
    out
}
