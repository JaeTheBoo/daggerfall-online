//! The travel map's Motherlode marks (`src/ui/lodeMapMark.js`): a ring on each sensed lode's pixel with its words.

use serde_json::{json, Value};

use crate::js::{is_safe_integer, t};

/// `BOUNTY_RING_R` (src/ui/bounty/bountyMapMark.js): the ring's radius, in map pixels.
pub const BOUNTY_RING_R: f64 = 1.5;

/// `lodeNameText(ore)`.
pub fn lode_name_text(ore: &str) -> String {
    t("prof.lode.name", "{ore} Motherlode", &json!({ "ore": ore }))
}

/// `lodeRisesText(ore, when)`.
pub fn lode_rises_text(ore: &str, when: &str) -> String {
    t("prof.lode.rises", "{ore} Motherlode, {when}", &json!({ "ore": ore, "when": when }))
}

/// `lodeLabel(l, nowS, { oreName, clock })`: the lode's name, with when it rises while it has not yet. `ore_name`
/// names a material; `clock` says a time (None: no clock).
pub fn lode_label(
    l: &Value,
    now_s: f64,
    ore_name: &dyn Fn(&Value) -> String,
    clock: Option<&dyn Fn(f64) -> String>,
) -> String {
    let ore = ore_name(l.get("material").unwrap_or(&Value::Null));
    let opens = l.get("opensAt").and_then(Value::as_f64).filter(|x| x.is_finite());
    match (clock, opens) {
        (Some(clock), Some(at)) if now_s < at => lode_rises_text(&ore, &clock(at)),
        _ => lode_name_text(&ore),
    }
}

/// A map ring: its centre (map pixels, world-wide) and radius, and its label.
#[derive(Debug, Clone, PartialEq)]
pub struct Ring {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub label: String,
}

/// `lodeMapMarks(lodes, nowS, opts)`: a ring per lode with a whole pixel, the rest skipped.
pub fn lode_map_marks(
    lodes: &[Value],
    now_s: f64,
    ore_name: &dyn Fn(&Value) -> String,
    clock: Option<&dyn Fn(f64) -> String>,
) -> Vec<Ring> {
    let whole = |v: Option<&Value>| v.and_then(Value::as_f64).filter(|x| is_safe_integer(*x));
    lodes
        .iter()
        .filter_map(|l| {
            let (x, y) = (whole(l.get("x"))?, whole(l.get("y"))?);
            Some(Ring { cx: x + 0.5, cy: y + 0.5, r: BOUNTY_RING_R, label: lode_label(l, now_s, ore_name, clock) })
        })
        .collect()
}
