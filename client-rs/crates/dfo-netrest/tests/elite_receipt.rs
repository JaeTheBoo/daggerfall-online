//! THE BREACH'S RECEIPT held to the JS: every case of `conformance/fixtures/netrest/elite_receipt.json`.

mod common;
use common::{check, f, num, tagged};

use dfo_netrest::elite::receipt::{self as r, CallSite};
use serde_json::{json, Value};

/// The claims as the JS held them: a tagged -0 back to a number.
fn untag(v: &Value) -> Value {
    match v {
        Value::Array(a) => a.iter().map(untag).collect(),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => tagged(v).map_or_else(|| v.clone(), |x| json!(x)),
    }
}

#[test]
fn receipt_matches_js() {
    check("elite_receipt.json", 900, |name, a| match name {
        "valid" => json!(r::eg_receipt_valid(&untag(&a[0]))),
        "read" => r::read_eg_receipt(a[0].as_str().unwrap()).unwrap_or(Value::Null),
        "tag" => {
            let subs: Vec<&str> = a[0].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
            let (n, t) = r::eg_company_tag(&subs);
            json!([n, t])
        }
        "co" => json!(r::eg_company_valid(&a[0])),
        "measures" => json!(r::eg_measures_valid(&a[0])),
        "call" => {
            let s = &a[5];
            let site = CallSite { px: f(&s[0]), py: f(&s[1]), x: f(&s[2]), y: f(&s[3]), z: f(&s[4]), yaw: f(&s[5]) };
            let ew = (!a[4].is_null()).then(|| f(&a[4]));
            json!(r::eg_call_bytes(
                a[0].as_str().unwrap(),
                a[1].as_str().unwrap(),
                a[2].as_str().unwrap(),
                f(&a[3]),
                ew,
                &site
            ))
        }
        "consts" => json!([
            r::EG_RECEIPT_V,
            num(r::EG_RECEIPT_TTL_S),
            r::EG_RECEIPT_MAX,
            r::EG_RECEIPT_KINDS,
            r::EG_END_WHYS,
            r::EG_RECEIPT_TRIMS,
            r::EG_RECEIPT_LIST_MAX,
            r::EG_RECEIPT_RELS_MAX,
            num(r::EG_ANNALS_BITS_MAX),
            num(r::EG_SHARE_WHOLE),
            r::EG_MEASURES,
            num(r::EG_MEASURE_MAX),
            r::EG_CO_TAG_HEX
        ]),
        _ => panic!("unknown case {name}"),
    });
}
