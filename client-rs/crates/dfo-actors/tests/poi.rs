//! Holds `dfo_actors::poi` to the JS POI laws: replays every case `conformance/actors/poi.mjs` recorded (documents
//! as their changes from a base, seeded streams included) and compares each answer, numbers bit for bit.

mod common;

use common::{load, n, same, Value};
use dfo_actors::poi::{diff, image, law, pack};

/// The JS answer and the Rust's equal: numbers bit for bit (the fixture's strings for -0 and the rest), objects by key.
fn deep(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Number(_), _) | (_, Value::Number(_)) => match (num(got), num(want)) {
            (Some(x), Some(y)) => same(x, y),
            _ => false,
        },
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| deep(x, y)),
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, x)| b.get(k).is_some_and(|y| deep(x, y)))
        }
        _ => got == want,
    }
}

/// A number, or one of the fixture's strings for the numbers JSON cannot hold.
fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(_) => Some(n(v)),
        Value::String(s) if ["NaN", "Inf", "-Inf", "-0"].contains(&s.as_str()) => Some(n(v)),
        _ => None,
    }
}

fn assert_deep(what: &str, got: &Value, want: &Value) {
    assert!(deep(got, want), "{what}\n got  {got}\n want {want}");
}

/// Applies a case's changes to its base: `[path, value]` sets, `[path]` deletes.
fn rebuild(bases: &Value, r: &Value) -> Value {
    let mut doc = bases[r["base"].as_str().unwrap()].clone();
    for op in r["d"].as_array().unwrap() {
        let path = op[0].as_array().unwrap();
        let Some((last, walk)) = path.split_last() else {
            doc = op[1].clone();
            continue;
        };
        let mut o = &mut doc;
        for k in walk {
            o = match k {
                Value::Number(i) => &mut o[i.as_u64().unwrap() as usize],
                _ => &mut o[k.as_str().unwrap()],
            };
        }
        match (op.get(1), last) {
            (Some(v), Value::Number(i)) => o[i.as_u64().unwrap() as usize] = v.clone(),
            (Some(v), _) => o[last.as_str().unwrap()] = v.clone(),
            (None, _) => {
                o.as_object_mut().unwrap().remove(last.as_str().unwrap());
            }
        }
    }
    doc
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn problems(ps: &[law::PoiProblem]) -> Value {
    Value::Array(ps.iter().map(law::PoiProblem::to_json).collect())
}

#[test]
fn poi_matches_js() {
    let cases = load("poi");
    let bases = cases.iter().find(|c| c["f"] == "bases").expect("bases case")["r"].clone();
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for (i, c) in cases.iter().enumerate() {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        let what = format!("case {i} {f} {a}");
        *counts.entry(f.to_string()).or_default() += 1;
        match f {
            "bases" => {}
            "pixelKey" => {
                let got = law::poi_pixel_key(n(&a["px"]), n(&a["py"]));
                assert!(same(got, n(r)), "{what}: got {got}");
            }
            "pixelOk" => {
                let v: Value = serde_json::from_str(a["v"].as_str().unwrap()).unwrap();
                assert_eq!(Value::Bool(law::poi_pixel_ok(Some(&v))), *r, "{what}");
            }
            "mint" => {
                let b: Vec<u8> = a["b"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
                let b: [u8; 6] = b.try_into().unwrap();
                assert_eq!(law::mint_poi_id(b), r[0], "{what}");
                assert_eq!(law::mint_shelf_id(b), r[1], "{what}");
            }
            "unitQuat" => {
                let q: Value = serde_json::from_str(a["q"].as_str().unwrap()).unwrap();
                let got = law::unit_quat(Some(&q)).map_or(Value::Null, |q| q.iter().map(|x| common::enc(*x)).collect());
                assert_deep(&what, &got, r);
            }
            "angle" => {
                let q = |v: &Value| -> [f64; 4] { std::array::from_fn(|k| n(&v[k])) };
                let got = diff::quat_angle_deg(q(&a["a"]), q(&a["b"]));
                assert!(same(got, n(r)), "{what}: got {got}");
            }
            "doc" | "shelf" => {
                let doc = rebuild(&bases, a);
                assert_deep(&what, &problems(&law::poi_doc_problems(&doc, f == "shelf")), r);
            }
            "assets" => {
                let doc = rebuild(&bases, a);
                let meta = a["meta"].clone();
                let meta_of = |v: Option<&Value>| match v {
                    Some(Value::String(s)) => meta.get(s).filter(|m| !m.is_null()).cloned(),
                    _ => None,
                };
                let got = law::poi_asset_problems(&doc, meta_of);
                if r["problems"].get("throws").is_none() {
                    assert_deep(&format!("{what} problems"), &problems(&got), &r["problems"]);
                }
                if r["of"].get("throws").is_none() {
                    let of = law::poi_assets_of(&doc);
                    assert_eq!(serde_json::json!({ "meshes": of.meshes, "textures": of.textures }), r["of"], "{what}");
                }
                // a pixel axis that is a string: the JS concatenates, the Rust reads NaN
                if r["id"].is_number() {
                    assert!(same(law::poi_pixel_id(&doc), n(&r["id"])), "{what} id");
                }
            }
            "diff" => {
                let b = (!a["b"].is_null()).then(|| rebuild(&bases, &a["b"]));
                let af = (!a["a"].is_null()).then(|| rebuild(&bases, &a["a"]));
                let got = diff::poi_diff(b.as_ref(), af.as_ref());
                if r.get("throws").is_none() {
                    assert_deep(&what, &Value::Array(got.iter().map(diff::PoiChange::to_json).collect()), r);
                }
            }
            "image" => {
                let bytes = match a["big"].as_u64() {
                    Some(len) => vec![0u8; len as usize],
                    None => unhex(a["hex"].as_str().unwrap()),
                };
                let got = match image::poi_image_meta_of(&bytes) {
                    Ok(m) => serde_json::json!({
                        "format": m.format.word(), "w": m.w, "h": m.h, "type": m.format.media_type()
                    }),
                    Err(e) => serde_json::json!({ "error": e }),
                };
                assert_deep(&what, &got, r);
            }
            "assetName" => {
                let got = pack::pack_asset_name(a["sha"].as_str().unwrap(), &unhex(a["hex"].as_str().unwrap()));
                assert_eq!(got, *r, "{what}");
            }
            "pack" => {
                let docs =
                    |k: &str| -> Vec<Value> { a[k].as_array().unwrap().iter().map(|d| rebuild(&bases, d)).collect() };
                let got = pack::pack_refusal(&docs("pois"), &docs("shelf")).map_or(Value::Null, |r| r.to_json());
                assert_deep(&what, &got, r);
            }
            "packMany" => {
                let nulls = |k: &str| vec![Value::Null; a[k].as_u64().unwrap() as usize];
                let got = pack::pack_refusal(&nulls("pois"), &nulls("shelf")).map_or(Value::Null, |r| r.to_json());
                assert_deep(&what, &got, r);
            }
            "packRoot" => {
                let names: Vec<&str> = a["names"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
                assert_eq!(pack::pack_root(&names).map_or(Value::Null, Value::from), *r, "{what}");
            }
            _ => panic!("unknown case {f}"),
        }
    }
    for (f, k) in
        [("doc", 500), ("diff", 150), ("assets", 50), ("pixelKey", 250), ("image", 150), ("pack", 9), ("packRoot", 12)]
    {
        assert!(counts.get(f).copied().unwrap_or(0) >= k, "too few {f} cases: {counts:?}");
    }
}

#[test]
fn law_basics() {
    // past the Bay: no id shared with the Bay's map or another pixel
    assert_eq!(law::poi_pixel_key(999.0, 499.0), 499_999.0);
    assert_ne!(law::poi_pixel_key(-1.0, 0.0), law::poi_pixel_key(999.0, -1.0));
    assert!(law::poi_pixel_ok(Some(&Value::from(-8191))));
    assert!(!law::poi_pixel_ok(Some(&Value::from(8192))));
    assert_eq!(law::poi_doc_problems(&Value::Null, false)[0].code, "not-object");
    assert_eq!(law::problem_line(&law::poi_doc_problems(&Value::Null, false)[0]), "doc: not-object");
    assert!(law::default_material()["uv"]["scale"][1] == 1);
}
