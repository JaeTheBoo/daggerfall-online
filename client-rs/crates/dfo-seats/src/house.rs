//! A house name online (`src/net/houseLaw.js`): the line drawn under a name and the house the service signs off a
//! family's record. The wire's half (`readHouse`, the names' law) is `dfo_wire::relay::law::peers::read_house`.

use dfo_wire::relay::law::peers::read_house;
use serde_json::{json, Map, Value};

use crate::js::{max, min, safe_int};

pub const HOUSE_NAME_MAX: usize = 24;
pub const HOUSE_GIVEN_MAX: usize = 20;
pub const HOUSE_GEN_MAX: f64 = 20.0;
/// `BLOODLINE_MARK`: a Bloodline's small skull.
pub const BLOODLINE_MARK: &str = "☠";

/// `houseNameOk`: a house's name as the wire carries it.
pub fn house_name_ok(v: &Value) -> bool {
    !read_house(&json!({ "hn": v })).is_null()
}
/// `houseGivenOk`: a member's given name as the wire carries it.
pub fn house_given_ok(v: &Value) -> bool {
    !read_house(&json!({ "hn": "A", "hc": v })).is_null()
}
/// `houseClaimOk`: the claims' own law - `hn` absent and the rest with it; present, each of the rest of its shape.
pub fn house_claim_ok(c: &Value) -> bool {
    let get = |k: &str| c.as_object().and_then(|o| o.get(k));
    let Some(hn) = get("hn") else { return get("hc").is_none() && get("hb").is_none() && get("hg").is_none() };
    if !house_name_ok(hn) {
        return false;
    }
    if get("hc").is_some_and(|hc| !house_given_ok(hc)) {
        return false;
    }
    if get("hb").is_some_and(|hb| hb.as_f64() != Some(1.0)) {
        return false;
    }
    if let Some(hg) = get("hg") {
        if !safe_int(Some(hg)).is_some_and(|g| (2.0..=HOUSE_GEN_MAX).contains(&g)) {
            return false;
        }
    }
    true
}

const ROMAN: [(f64, &str); 5] = [(10.0, "X"), (9.0, "IX"), (5.0, "V"), (4.0, "IV"), (1.0, "I")];
/// `romanOf`: a generation's numeral, 1-20.
pub fn roman_of(n: f64) -> String {
    let mut left = max(1.0, min(HOUSE_GEN_MAX, n.floor()));
    let mut out = String::new();
    for (v, s) in ROMAN {
        while left >= v {
            out.push_str(s);
            left -= v;
        }
    }
    out
}

/// `houseLine`: the line drawn under a name - "☠ Ysolde II of House Hlaalu"; a seat's house ("of Sentinel") reads as
/// itself. `h` a house as `read_house` answers it.
pub fn house_line(h: &Value) -> Option<String> {
    let o = h.as_object()?;
    let hn = o.get("hn")?;
    if !house_name_ok(hn) {
        return None;
    }
    let hn = hn.as_str()?;
    let truthy = |k: &str| dfo_items::js::truthy(o.get(k));
    let who = if truthy("hc") {
        let hc = dfo_items::js::template_string(o.get("hc"));
        let gen =
            if truthy("hg") { format!(" {}", roman_of(dfo_items::js::to_number(o.get("hg")))) } else { String::new() };
        format!("{hc}{gen} ")
    } else {
        String::new()
    };
    let house = if hn.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("of ")) {
        hn.to_string()
    } else {
        format!("of House {hn}")
    };
    let bloodline = o.get("hb").and_then(Value::as_f64) == Some(1.0);
    Some(format!("{}{who}{house}", if bloodline { format!("{BLOODLINE_MARK} ") } else { String::new() }))
}

/// `String(v ?? '').trim()`.
fn trimmed(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(x) => dfo_items::js::trim(&dfo_items::js::value_to_string(x)).to_string(),
    }
}

/// `houseOfRecord`: the house of a line's member - what the service signs - off the family's record (`people`,
/// `surname`, `model`) and the member's id; None when it cannot be said.
pub fn house_of_record(record: &Value, person_id: &Value) -> Option<Value> {
    let empty = Vec::new();
    let people = record.get("people").and_then(Value::as_array).unwrap_or(&empty);
    let id_of = |x: &Value| x.as_object().and_then(|o| o.get("id")).cloned();
    let p = people.iter().find(|x| dfo_items::js::strict_eq(id_of(x).as_ref(), Some(person_id)))?;
    let hn = trimmed(record.get("surname"));
    if !house_name_ok(&json!(hn)) {
        return None;
    }
    let given = trimmed(p.get("given"));
    let pid = id_of(p);
    let before = people
        .iter()
        .filter(|x| {
            x.is_object()
                && dfo_items::js::lt(id_of(x).as_ref(), pid.as_ref())
                && x.get("kind").filter(|k| !k.is_null()).is_none_or(|k| k == "member")
                && trimmed(x.get("given")) == given
        })
        .count() as f64;
    let given_ok = house_given_ok(&json!(given));
    let mut h = Map::new();
    h.insert("hn".into(), json!(hn));
    if given_ok {
        h.insert("hc".into(), json!(given));
    }
    if record.get("model").and_then(Value::as_str) == Some("bloodline") {
        h.insert("hb".into(), json!(1));
    }
    if before > 0.0 && given_ok {
        h.insert("hg".into(), dfo_items::js::number(min(HOUSE_GEN_MAX, before + 1.0)));
    }
    let h = Value::Object(h);
    house_claim_ok(&h).then_some(h)
}
