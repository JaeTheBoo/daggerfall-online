//! The trader waypoint's map mark (`src/ui/vendor/vendorMapMark.js`): the host's one mark read inside the map's box,
//! its words bounded. Its ring's texels are the drawing thread's.

use serde_json::{json, Value};

use crate::js::{int_v, number, number_to_string, slice_units, str_or_empty};
use crate::ui::top::event_map_marks::MarkBox;

pub const VENDOR_LEGEND_TEXT: &str = "Trader waypoint";
pub const VENDOR_RING_R: f64 = 2.5;
const LABEL_MAX: usize = 48;

/// `readVendorMarkIn(fn, box)`: the mark, None where there is none or it lies outside the box.
pub fn read_vendor_mark_in(m: &Value, b: MarkBox) -> Option<Value> {
    if !m.is_object() {
        return None;
    }
    let (px, py) = (int_v(m.get("px"))?, int_v(m.get("py"))?);
    if px < b.x0 || py < b.y0 || px >= b.x0 + b.w || py >= b.y0 + b.h {
        return None;
    }
    let label = match m.get("label") {
        None | Some(Value::Null) => VENDOR_LEGEND_TEXT.to_string(),
        l => str_or_empty(l),
    };
    let label = slice_units(&label, LABEL_MAX);
    let town = slice_units(&str_or_empty(m.get("town")), LABEL_MAX);
    let c = |v: f64| number(v + 0.5);
    Some(json!({
        "key": format!("{},{}|{label}|{town}", number_to_string(px), number_to_string(py)),
        "px": number(px), "py": number(py), "x": c(px), "y": c(py), "cx": c(px), "cy": c(py),
        "r": VENDOR_RING_R, "label": label, "town": town,
    }))
}
