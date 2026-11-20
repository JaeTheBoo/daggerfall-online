//! The span and Arkay's toll (`src/systems/legacy/age.js`): the Enduring model's ages, elders and the years a death
//! takes.

use super::jsv::{self, g, Value};
use serde_json::json;

/// A Daggerfall year in minutes: twelve months of thirty days.
pub const YEAR_MINUTES: f64 = 12.0 * 30.0 * 1440.0;

/// The span by race, in years (an unknown race reads as the Breton's).
pub const SPANS: [(&str, f64); 8] = [
    ("Breton", 90.0),
    ("Nord", 90.0),
    ("Redguard", 80.0),
    ("Khajiit", 85.0),
    ("Argonian", 85.0),
    ("WoodElf", 150.0),
    ("DarkElf", 180.0),
    ("HighElf", 200.0),
];

/// The share of the span a member is born at, and the share an elder is from.
pub const START_SHARE: f64 = 0.25;
pub const ELDER_SHARE: f64 = 0.75;

/// `spanOf(race)`.
pub fn span_of(race: Option<&Value>) -> f64 {
    let key = race.and_then(Value::as_str).unwrap_or("");
    SPANS.iter().find(|s| s.0 == key).map_or(90.0, |s| s.1)
}

/// `startAgeOf(race)`: the age a member is born at.
pub fn start_age_of(race: Option<&Value>) -> f64 {
    jsv::round(span_of(race) * START_SHARE)
}

/// `tollYears(race, share)`: the years one death takes, never less than one.
pub fn toll_years(race: Option<&Value>, share: f64) -> f64 {
    jsv::max(1.0, jsv::round(span_of(race) * share))
}

/// `ageOf(person, lived)`: a person's age in whole years. `lived` `None` reads the person's own `lived`.
pub fn age_of(person: Option<&Value>, lived: Option<&Value>) -> f64 {
    let own = g(person, "lived").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0));
    let lived = match lived {
        None => own,
        Some(v) => v.clone(),
    };
    let start = if jsv::is_fin(g(person, "startAge")) {
        jsv::n(g(person, "startAge"))
    } else {
        start_age_of(g(person, "race"))
    };
    start
        + jsv::max(0.0, jsv::i(g(person, "toll")) as f64)
        + (jsv::max(0.0, jsv::n0(Some(&lived))) / YEAR_MINUTES).floor()
}

/// `isElder(person, lived)`.
pub fn is_elder(person: Option<&Value>, lived: Option<&Value>) -> bool {
    age_of(person, lived) >= jsv::round(span_of(g(person, "race")) * ELDER_SHARE)
}

/// `isSpent(person, lived)`: the span is spent, and the next death is the last.
pub fn is_spent(person: Option<&Value>, lived: Option<&Value>) -> bool {
    age_of(person, lived) >= span_of(g(person, "race"))
}

/// `payToll(person, share, lived, { ageless })`: an Enduring death. Answers `{ final, years, age, spent }` (and
/// `ageless` for the cursed); a toll taken is added to `person.toll`.
pub fn pay_toll(person: &mut Value, share: f64, lived: Option<&Value>, ageless: bool) -> Value {
    if ageless {
        return json!({ "final": false, "years": 0, "age": jsv::num(age_of(Some(person), lived)), "spent": false, "ageless": true });
    }
    if is_spent(Some(person), lived) {
        return json!({ "final": true, "years": 0, "age": jsv::num(age_of(Some(person), lived)), "spent": true });
    }
    let years = toll_years(g(Some(person), "race"), share);
    let toll = jsv::i(g(Some(person), "toll")) as f64 + years;
    jsv::set(person, "toll", jsv::num(toll));
    json!({
        "final": false,
        "years": jsv::num(years),
        "age": jsv::num(age_of(Some(person), lived)),
        "spent": is_spent(Some(person), lived),
    })
}

/// `tollLine(name, paid)`: the line the rise says about the toll.
pub fn toll_line(name: &str, paid: &Value) -> String {
    if jsv::truthy(g(Some(paid), "ageless")) {
        return format!("The curse in {name}'s blood keeps Arkay at bay. No years are taken.");
    }
    let years = g(Some(paid), "years");
    let one = jsv::strict_eq(years, Some(&json!(1)));
    let y = format!("{} {}", jsv::s_raw(years), if one { "year" } else { "years" });
    let age = jsv::s_raw(g(Some(paid), "age"));
    if jsv::truthy(g(Some(paid), "spent")) {
        return format!("Arkay takes {y} for the road back. {name} is {age}, and Arkay will not grant another.");
    }
    format!("Arkay takes {y} for the road back. {name} is {age}.")
}
