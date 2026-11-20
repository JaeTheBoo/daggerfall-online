//! Holds `dfo_actors::poi::runtime` to the JS runtime's pure arithmetic: replays every case
//! `conformance/actors/poi_runtime.mjs` recorded and compares strings exactly and numbers bit for bit.

mod common;

use common::{check, load, n, Value};
use dfo_actors::poi::runtime as rt;

fn v3(v: &Value) -> [f64; 3] {
    std::array::from_fn(|i| n(&v[i]))
}

fn nums(what: &str, got: &[f64], want: &Value) {
    let w = want.as_array().unwrap();
    assert_eq!(got.len(), w.len(), "{what}: length");
    for (i, (g, w)) in got.iter().zip(w).enumerate() {
        check(&format!("{what}[{i}]"), *g, w);
    }
}

fn mat(what: &str, got: &rt::Mat4, want: &Value) {
    nums(what, &got.map(f64::from), want);
}

#[test]
fn runtime_matches_js() {
    let cases = load("poi_runtime");
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for (i, c) in cases.iter().enumerate() {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        *seen.entry(f.to_string()).or_default() += 1;
        match f {
            "look" => {
                let m = &a["m"];
                assert_eq!(rt::material_look(m), r["look"].as_str().unwrap(), "case {i} look {m}");
                assert_eq!(rt::emits(m), r["emits"].as_bool().unwrap(), "case {i} emits {m}");
                let s = rt::sampler_of(m);
                let got = serde_json::json!({ "wrapS": s.wrap_s, "wrapT": s.wrap_t, "filter": s.filter });
                assert_eq!(got, r["sampler"], "case {i} sampler {m}");
            }
            "book" => {
                let mut book = rt::TextureBook::default();
                let got: Vec<usize> =
                    a["looks"].as_array().unwrap().iter().map(|l| book.record_of(l.as_str().unwrap())).collect();
                let want: Vec<usize> =
                    r["records"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
                assert_eq!(got, want, "case {i} records");
                assert_eq!(book.size() as u64, r["size"].as_u64().unwrap());
            }
            "place" => {
                let pm = rt::place_matrix(&a["place"], n(&a["y"]));
                mat(&format!("case {i} place"), &pm, &r["m"]);
                check(&format!("case {i} det"), rt::det3(&pm), &r["det"]);
                let (lo, hi) = (v3(&a["box"]["min"]), v3(&a["box"]["max"]));
                for (k, (p, w)) in a["parts"].as_array().unwrap().iter().zip(r["parts"].as_array().unwrap()).enumerate()
                {
                    let what = format!("case {i} part {k}");
                    let m = rt::part_matrix(&pm, p);
                    mat(&what, &m, &w["m"]);
                    check(&what, rt::det3(&m), &w["det"]);
                    let (bmin, bmax) = rt::box_through(&m, lo, hi);
                    nums(&format!("{what} min"), &bmin, &w["box"]["min"]);
                    nums(&format!("{what} max"), &bmax, &w["box"]["max"]);
                }
                let lights = rt::lights_of(&a["doc"], &pm);
                let want = r["lights"].as_array().unwrap();
                assert_eq!(lights.len(), want.len(), "case {i} lights");
                for (k, (l, w)) in lights.iter().zip(want).enumerate() {
                    let what = format!("case {i} light {k}");
                    nums(&format!("{what} at"), &l.at, &w["at"]);
                    check(&format!("{what} range"), l.range, &w["range"]);
                    nums(&format!("{what} color"), &l.color, &w["color"]);
                    check(&format!("{what} intensity"), l.intensity, &w["intensity"]);
                    assert_eq!(l.flicker, w["flicker"], "{what} flicker");
                }
            }
            _ => panic!("unknown case {f}"),
        }
    }
    assert!(seen["look"] >= 80 && seen["place"] >= 80, "{seen:?}");
}
