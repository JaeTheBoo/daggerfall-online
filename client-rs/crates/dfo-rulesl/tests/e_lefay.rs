//! src/world/lefayMonument.js's words, towns and spots against the JS (conformance/dfo-rulesl/e_lefay.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesl::lefay::{
    carve_lefay, count_line, disc_cells, is_lefay_town, is_stewart_slice, lefay_spot, lefay_spot_of, north_entrance,
    stewart_at, stewart_spot, MonumentText, Nav, Spot, LEFAY_EPITHET, LEFAY_KEY, LEFAY_ROWS, LEFAY_TEXT, LEFAY_YEARS,
    STEWART_KEY, STEWART_TEXT,
};

fn text(t: &MonumentText) -> Value {
    json!({ "title": t.title, "subs": t.subs, "plaque": t.plaque, "read": t.read, "laid": t.laid, "steal": t.steal })
}
fn spot(s: Option<Spot>) -> Value {
    s.map_or(Value::Null, |s| json!({ "gx": s.gx, "gy": s.gy, "x": num(s.x), "z": num(s.z) }))
}

#[test]
fn e_lefay() {
    check("e_lefay.json", 40, |name, a| match name {
        "text" if a[0] == "lefay" => {
            let mut v = text(&LEFAY_TEXT);
            v["years"] = json!(LEFAY_YEARS);
            v["epithet"] = json!(LEFAY_EPITHET);
            v
        }
        "text" => text(&STEWART_TEXT),
        "rows" => json!(LEFAY_ROWS),
        "keys" => json!([LEFAY_KEY, STEWART_KEY]),
        "count" => json!(count_line(f(&a[0]))),
        "isLefayTown" => json!(is_lefay_town(f(&a[0]) as i64, a[1].as_str().unwrap())),
        "isStewartSlice" => json!(is_stewart_slice(a[0].as_str(), f(&a[1]))),
        "stewartSpot" => spot(Some(stewart_spot())),
        "stewartAt" => json!(stewart_at().map(num)),
        "discCells" => json!(disc_cells(f(&a[0]))),
        "grid" => {
            let mut nav = Nav {
                width: f(&a[0]) as i64,
                height: f(&a[1]) as i64,
                grid: a[2].as_str().unwrap().chars().map(|c| (c.to_digit(16).unwrap() as u8) << 4).collect(),
            };
            let from = (!a[3].is_null()).then(|| (f(&a[3]["gx"]) as i64, f(&a[3]["gy"]) as i64));
            let entrance = north_entrance(&nav)
                .map_or(Value::Null, |[x, z]| json!({ "x": num(x), "z": num(z), "nx": 0, "nz": -1 }));
            let at = lefay_spot(&nav, from);
            let of = lefay_spot_of(&nav);
            let carved = of.map_or(0, |s| carve_lefay(&mut nav, &s));
            json!({ "entrance": entrance, "spot": spot(at), "spotOf": spot(of), "carved": carved })
        }
        _ => panic!("unknown case {name}"),
    });
}
