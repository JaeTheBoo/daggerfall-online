//! The floating numbers over a struck foe (`src/ui/hitNumbers.js`): which word or number an attack's result shows,
//! and a heal's. Drawing them (the rise, the scatter) is the drawing thread's.

use serde_json::Value;

use crate::js::{max, number_to_string, round, to_number, truthy};

/// A number to float: its kind (the style), its text, and a tag under it.
#[derive(Clone, Debug, PartialEq)]
pub struct HitNumber {
    pub kind: &'static str,
    pub text: String,
    pub tag: Option<&'static str>,
}

fn plain(kind: &'static str, text: impl Into<String>) -> HitNumber {
    HitNumber { kind, text: text.into(), tag: None }
}

/// `numberFor(r)`: an attack result's number (`ineffective`, `hit`, `target.warded`, `target.wardText`,
/// `target.landsByWord`, `damage`, `backstab`, `critical`); None where it shows none.
pub fn number_for(r: &Value) -> Option<HitNumber> {
    if !truthy(Some(r)) {
        return None;
    }
    let on = |k: &str| truthy(r.get(k));
    if on("ineffective") {
        return Some(plain("ineffective", "Ineffective"));
    }
    if !on("hit") {
        return Some(plain("miss", "Miss"));
    }
    let target = r.get("target");
    let t_on = |k: &str| truthy(target.and_then(|t| t.get(k)));
    if t_on("warded") {
        let word = target.and_then(|t| t.get("wardText")).filter(|w| truthy(Some(w)));
        return Some(plain("warded", word.map_or("Warded".into(), crate::js::value_to_string)));
    }
    if t_on("landsByWord") {
        return None;
    }
    let dmg_raw = r.get("damage").filter(|d| truthy(Some(d)));
    let dmg = max(0.0, round(dmg_raw.map_or(0.0, |d| to_number(Some(d)))));
    if dmg == 0.0 {
        return Some(plain("absorbed", "0"));
    }
    let text = number_to_string(dmg);
    if on("backstab") {
        return Some(HitNumber { kind: "crit", text, tag: Some("Backstab") });
    }
    Some(plain(if on("critical") { "crit" } else { "hit" }, text))
}

/// `healNumberFor(prev, now)`: a rise in health as "+n", None where it did not rise by a whole point.
pub fn heal_number_for(prev: Option<f64>, now: f64) -> Option<HitNumber> {
    let a = prev?;
    if !a.is_finite() || !now.is_finite() {
        return None;
    }
    let n = round(now - a);
    (n > 0.0).then(|| plain("heal", format!("+{}", number_to_string(n))))
}
