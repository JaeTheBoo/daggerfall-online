//! The professions' work tab words (`src/ui/workTab.js`): where a seat's writ is delivered and how long a writ has
//! left. `commissionPieceText` waits on a port of src/net/recipeLaw.js RECIPES (no crate holds the recipes' names yet).

use serde_json::json;

use crate::js::t;

/// `seatWritPlace(x, { cap })`: the place a seat writ's goods go: the Siege Camp at the seat, or its stockpile.
/// `name` is the seat's name ('' for none), `camp` whether the writ feeds the camp.
pub fn seat_writ_place(name: &str, camp: bool, cap: bool) -> String {
    if camp {
        if name.is_empty() {
            return if cap {
                t("prof.work.seat.campNoneCap", "The Siege Camp at the seat", &json!({}))
            } else {
                t("prof.work.seat.campNone", "the Siege Camp at the seat", &json!({}))
            };
        }
        let args = json!({ "name": name });
        return if cap {
            t("prof.work.seat.campCap", "The Siege Camp at {name}", &args)
        } else {
            t("prof.work.seat.camp", "the Siege Camp at {name}", &args)
        };
    }
    if name.is_empty() {
        return if cap {
            t("prof.work.seat.stockpileNoneCap", "The seat's stockpile", &json!({}))
        } else {
            t("prof.work.seat.stockpileNone", "the seat's stockpile", &json!({}))
        };
    }
    let shown = if cap && name.starts_with('t') { format!("T{}", &name[1..]) } else { name.to_string() };
    let ends_in_s = if name.ends_with(['s', 'S']) { "yes" } else { "no" };
    t(
        "prof.work.seat.stockpile",
        "{name}{endsInS, select, yes {''} other {''s}} stockpile",
        &json!({ "name": shown, "endsInS": ends_in_s }),
    )
}

/// `writLeftText(atS, nowS)`: "ended", "N days left", "N hours left" or "under an hour left" (also for an
/// unknown now). `at_s` is `Number(atS)`; NaN reads as 0.
pub fn writ_left_text(at_s: f64, now_s: f64) -> String {
    let at = if at_s.is_nan() { 0.0 } else { at_s };
    let s = at - now_s;
    if s <= 0.0 {
        return t("prof.work.left.ended", "ended", &json!({}));
    }
    if s >= 86400.0 {
        return t(
            "prof.work.left.days",
            "{n, plural, one {{n, number} day left} other {{n, number} days left}}",
            &json!({ "n": (s / 86400.0).floor() }),
        );
    }
    if s >= 3600.0 {
        return t(
            "prof.work.left.hours",
            "{n, plural, one {{n, number} hour left} other {{n, number} hours left}}",
            &json!({ "n": (s / 3600.0).floor() }),
        );
    }
    t("prof.work.left.underHour", "under an hour left", &json!({}))
}
