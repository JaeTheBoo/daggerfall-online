//! The family law's leaves: Casual (`src/systems/legacy/casual.js`), the house's name in a sentence (`src/systems/legacy/houseName.js`), a person's
//! portrait (`src/systems/legacy/facePose.js`), the settings resolved (`src/systems/legacy/settings.js`), and the house-name law a union reads
//! (`src/net/houseLaw.js` `houseNameOk` and `readHouse`, restated: `dfo-wire` holds the relay's copy and is no
//! dependency of this crate).

use super::family::MODEL_BLOODLINE;
use super::family::MODEL_ENDURING;
use super::jsv::{self, g, Obj, Value};
use serde_json::json;

/// The chargen answer of a character who founds no house: online, Casual.
pub const NO_LINEAGE: &str = "none";

/// `isCasual(entity)`.
pub fn is_casual(entity: Option<&Value>) -> bool {
    jsv::str_of(g(entity, "legacyChoice")) == Some(NO_LINEAGE)
}

/// `houseWord(surname)`: a house's name where a sentence says "the house of ..." (a seat's house by its seat).
pub fn house_word(surname: Option<&Value>) -> String {
    let t = jsv::s(surname);
    let t = jsv::trim(&t);
    let b = t.as_bytes();
    if b.len() >= 2 && b[..2].eq_ignore_ascii_case(b"of") {
        let rest = &t[2..];
        let ws = rest.len() - rest.trim_start_matches(dfo_items::js::is_js_space).len();
        if ws > 0 {
            return rest[ws..].to_string();
        }
    }
    t.to_string()
}

/// `facePose(p, { currentId })`: the pose the party HUD's face loader draws a person in.
pub fn face_pose(p: &Value, current_id: Option<&Value>) -> Value {
    let mut out = Obj::new();
    for k in ["race", "gender", "face"] {
        if let Some(v) = g(Some(p), k) {
            out.insert(k.into(), v.clone());
        }
    }
    let kind = jsv::str_of(g(Some(p), "kind"));
    if kind == Some("member") && !jsv::nullish(current_id) && !jsv::strict_eq(g(Some(p), "id"), current_id) {
        out.insert("kin".into(), json!(true));
    }
    let rf = g(Some(p), "residentFace");
    if kind == Some("resident") && jsv::is_int(rf) && jsv::n(rf) >= 0.0 {
        out.insert("common".into(), rf.cloned().unwrap_or(Value::Null));
        if jsv::truthy(g(Some(p), "residentId")) {
            out.insert("resident".into(), json!(jsv::s_raw(g(Some(p), "residentId"))));
        }
    }
    Value::Object(out)
}

/// Arkay's toll, as a share of the lifespan, by the "Legacy.Toll" choice (Light, Standard, Heavy).
pub const TOLL_SHARES: [f64; 3] = [0.04, 0.06, 0.1];

/// `legacySettings()` from the mod's dials as `modSetting` reads them (`dial(key)`): every dial resolved into what
/// the family law's `settings` arguments take.
pub fn legacy_settings(dial: &dyn Fn(&str) -> Value) -> Value {
    let d = |k: &str| jsv::i(Some(&dial(k)));
    let toll = jsv::clamp(d("Legacy.Toll") as f64, 0.0, (TOLL_SHARES.len() - 1) as f64) as usize;
    json!({
        "descendants": d("Family.Descendants"),
        "maxSiblings": d("Family.Max Siblings"),
        "siblingChance": d("Family.Siblings Probability"),
        "model": if d("Legacy.Model") == 1 { MODEL_BLOODLINE } else { MODEL_ENDURING },
        "tollShare": TOLL_SHARES[toll],
        "heirloomChance": jsv::num(d("Legacy.Heirloom Chance") as f64 / 100.0),
        "familyInWorld": jsv::truthy(Some(&dial("Legacy.Family In World"))),
    })
}

/// `legacyOn()`: whether Project Legacy is on, by its "Enabled" dial.
pub fn legacy_on(dial: &dyn Fn(&str) -> Value) -> bool {
    jsv::truthy(Some(&dial("Enabled")))
}

/// The longest house name, and the longest given name, the wire carries.
pub const HOUSE_NAME_MAX: usize = 24;
pub const HOUSE_GIVEN_MAX: usize = 20;
/// The highest generation numeral.
pub const HOUSE_GEN_MAX: f64 = 20.0;

fn name_ok(v: Option<&Value>, max: usize) -> bool {
    let Some(x) = jsv::str_of(v) else { return false };
    let n = jsv::len(x);
    if n == 0 || n > max {
        return false;
    }
    let mut cs = x.chars();
    let first_ok = cs.next().is_some_and(char::is_alphabetic);
    first_ok
        && x.chars().all(|c| c.is_alphabetic() || matches!(c, '\'' | '-' | ' '))
        && !x.contains("  ")
        && !x.ends_with([' ', '\'', '-'])
}

/// `houseNameOk(s)`: a house name the wire carries.
pub fn house_name_ok(v: Option<&Value>) -> bool {
    name_ok(v, HOUSE_NAME_MAX)
}

/// `houseGivenOk(s)`.
pub fn house_given_ok(v: Option<&Value>) -> bool {
    name_ok(v, HOUSE_GIVEN_MAX)
}

/// `houseClaimOk(c)`: the house claims' law.
pub fn house_claim_ok(c: Option<&Value>) -> bool {
    let f = |k: &str| g(c, k);
    if f("hn").is_none() {
        return f("hc").is_none() && f("hb").is_none() && f("hg").is_none();
    }
    if !house_name_ok(f("hn")) {
        return false;
    }
    if f("hc").is_some() && !house_given_ok(f("hc")) {
        return false;
    }
    if f("hb").is_some() && !jsv::strict_eq(f("hb"), Some(&json!(1))) {
        return false;
    }
    if f("hg").is_some() {
        let hg = f("hg");
        if !(jsv::is_safe(hg) && jsv::n(hg) >= 2.0 && jsv::n(hg) <= HOUSE_GEN_MAX) {
            return false;
        }
    }
    true
}

/// `readHouse(row)`: a row's house - `{ hn, hc?, hb?, hg? }` - or null.
pub fn read_house(row: Option<&Value>) -> Value {
    if !jsv::truthy(row) || jsv::nullish(g(row, "hn")) {
        return Value::Null;
    }
    let mut h = Obj::new();
    for k in ["hn", "hc", "hb", "hg"] {
        if let Some(v) = g(row, k) {
            h.insert(k.into(), v.clone());
        }
    }
    let h = Value::Object(h);
    if house_claim_ok(Some(&h)) {
        h
    } else {
        Value::Null
    }
}
