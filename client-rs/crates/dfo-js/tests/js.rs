//! Every dfo-js helper against Node's answers in `conformance/fixtures/js/cases.json` (`node conformance/run-all.mjs js`).

use dfo_js::*;
use serde_json::Value;

fn cases() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/js/cases.json");
    let text = std::fs::read_to_string(path).expect("run node conformance/run-all.mjs js first");
    serde_json::from_str(&text).expect("cases.json is JSON")
}

fn f(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("bits"), 16).expect("hex"))
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn list<'a>(c: &'a Value, k: &str) -> &'a Vec<Value> {
    c[k].as_array().expect(k)
}

#[test]
fn numbers() {
    let c = cases();
    for n in list(&c, "numbers") {
        let x = f(&n["x"]);
        assert_eq!(num_str(x), n["str"].as_str().unwrap(), "String({x:e})");
        assert!(same(round(x), f(&n["round"])), "Math.round({x:e})");
        assert_eq!(i64::from(to_int32(x)), n["i32"].as_i64().unwrap(), "{x:e} | 0");
        assert_eq!(u64::from(to_uint32(x)), n["u32"].as_u64().unwrap(), "{x:e} >>> 0");
    }
    for p in list(&c, "acos") {
        let x = f(&p[0]);
        assert!(same(jsmath::acos(x), f(&p[1])), "Math.acos({x:e})");
    }
    for p in list(&c, "two") {
        let (a, b) = (f(&p["a"]), f(&p["b"]));
        assert!(same(max(a, b), f(&p["max"])), "Math.max({a:e}, {b:e})");
        assert!(same(min(a, b), f(&p["min"])), "Math.min({a:e}, {b:e})");
        assert_eq!(i64::from(imul(a, b)), p["imul"].as_i64().unwrap(), "Math.imul({a:e}, {b:e})");
    }
    for h in list(&c, "hashes") {
        let ns: Vec<f64> = h["ns"].as_array().unwrap().iter().map(f).collect();
        assert_eq!(u64::from(hash32(&ns)), h["h"].as_u64().unwrap(), "hash32({ns:?})");
    }
}

#[test]
fn strings() {
    let c = cases();
    for t in list(&c, "text") {
        let s = t["s"].as_str().unwrap();
        assert_eq!(trim(s), t["trim"].as_str().unwrap(), "{s:?}.trim()");
        assert_eq!(trim_start(s), t["start"].as_str().unwrap(), "{s:?}.trimStart()");
        assert_eq!(trim_end(s), t["end"].as_str().unwrap(), "{s:?}.trimEnd()");
        assert_eq!(utf16_len(s) as u64, t["len"].as_u64().unwrap(), "{s:?}.length");
    }
    for o in list(&c, "order") {
        let (a, b) = (o[0].as_str().unwrap(), o[1].as_str().unwrap());
        assert_eq!(utf16_cmp(a, b) as i64, o[2].as_i64().unwrap(), "{a:?} < {b:?}");
    }
}

#[test]
fn sorts() {
    let c = cases();
    for s in list(&c, "sorts") {
        let keys: Vec<f64> = s["keys"].as_array().unwrap().iter().map(|k| k.as_f64().unwrap_or(f64::NAN)).collect();
        for (name, want) in s["outs"].as_object().unwrap() {
            let mut ids: Vec<usize> = (0..keys.len()).collect();
            let k = &keys;
            match name.as_str() {
                "sub" => sort_by(&mut ids, |&a, &b| k[a] - k[b]),
                "lt" => sort_by(&mut ids, |&a, &b| {
                    if k[a] < k[b] {
                        -1.0
                    } else if k[a] > k[b] {
                        1.0
                    } else {
                        0.0
                    }
                }),
                "never0" => sort_by(&mut ids, |&a, &b| if k[a] < k[b] { -1.0 } else { 1.0 }),
                "hash" => sort_by(&mut ids, |&a, &b| ((a * 31 + b * 17) % 7) as f64 - 3.0),
                "desc" => sort_by(&mut ids, |&a, &b| k[b] - k[a]),
                other => panic!("unknown comparator {other}"),
            }
            let want: Vec<usize> = want.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
            assert_eq!(ids, want, "{name} on {} keys", keys.len());
        }
    }
}

/// Random comparators that are no order at all, on many lengths: the sort ends, keeps every item, never panics.
#[test]
fn sort_never_panics() {
    let mut seed = 0x1234_5678u32;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    for n in (0..300).chain([511, 1024, 3000]) {
        let mut v: Vec<usize> = (0..n).collect();
        let salt = next();
        sort_by(&mut v, |&a, &b| match (a as u32 ^ b as u32 ^ salt) % 4 {
            0 => -1.0,
            1 => 1.0,
            2 => 0.0,
            _ => f64::NAN,
        });
        let mut back = v.clone();
        back.sort_unstable();
        assert_eq!(back, (0..n).collect::<Vec<_>>());
        sort_by(&mut v, |_, _| if next() % 2 == 0 { -1.0 } else { 1.0 });
    }
}
