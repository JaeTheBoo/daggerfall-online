//! Holds `dfo_actors::formats::world_data` to the JS world-data rules: replays every case
//! `conformance/actors/formats_world.mjs` recorded (canonical JSON, patches, record rows, a pack's rebuilds).

mod common;

use common::{load, Value};
use dfo_actors::formats::world_data::{self, ClassicSource, WorldDataPack};
use serde_json::json;

/// Numbers compared as numbers, all else exactly.
fn deep(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| deep(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, p)| y.get(k).is_some_and(|q| deep(p, q)))
        }
        _ => a == b,
    }
}

fn answer(r: Result<Value, String>) -> Value {
    match r {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "err": e }),
    }
}

/// The fixture's built classic blocks and locations.
struct Fixture<'a> {
    classic: &'a [Value],
    locations: &'a [Value],
}

impl ClassicSource for Fixture<'_> {
    fn block_name(&self, index: f64) -> Option<String> {
        self.classic
            .iter()
            .find(|b| b["index"].as_f64() == Some(index))
            .and_then(|b| b["name"].as_str().map(str::to_string))
    }
    fn block_json(&self, index: f64) -> Option<Value> {
        self.classic
            .iter()
            .find(|b| b["index"].as_f64() == Some(index))
            .map(|b| b["json"].clone())
            .filter(|j| !j.is_null())
    }
    fn location(&self, region: &Value, index: &Value) -> Option<(String, Value)> {
        self.locations
            .iter()
            .find(|l| l["region"] == *region && l["index"] == *index)
            .map(|l| (l["name"].as_str().unwrap().to_string(), l["json"].clone()))
    }
}

#[test]
fn world_data_matches_js() {
    let cases = load("formats_world");
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for (i, c) in cases.iter().enumerate() {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        *counts.entry(f.to_string()).or_default() += 1;
        let got = match f {
            "canonical" => Value::from(world_data::canonical_json(&a["v"])),
            "jsonAt" => {
                let path = a["path"].as_array().unwrap();
                world_data::json_at(&a["v"], path).cloned().unwrap_or(json!({ "undefined": true }))
            }
            "patch" => {
                let srcs = a["srcs"].clone();
                let resolve = |r: &Value| {
                    world_data::json_at(&srcs, r["path"].as_array().map_or(&[][..], Vec::as_slice)).cloned()
                };
                let resolve: Option<world_data::Resolve> = if srcs.is_null() { None } else { Some(&resolve) };
                answer(world_data::patch_json(&a["base"], a["ops"].as_array().unwrap(), resolve))
            }
            "row" => world_data::record_from_row(a["k"].as_str().unwrap(), &a["row"]).unwrap(),
            "runLength" => {
                let xs: Vec<f64> = a["a"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
                json!(world_data::run_length(&xs))
            }
            "pack" => {
                let src = Fixture {
                    classic: a["classic"].as_array().unwrap(),
                    locations: a["locations"].as_array().unwrap(),
                };
                let mut pack = WorldDataPack::open(&a["pack"]).unwrap();
                let rebuilt: Vec<Value> = a["order"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|n| {
                        let name = n.as_str().unwrap();
                        let r = answer(pack.rebuild(&src, name));
                        json!({ "name": name, "r": r, "kept": pack.is_kept(name) })
                    })
                    .collect();
                let names = ["b0.json", "b1.json", "nope"];
                let sha: Vec<Value> = if r["sha"].as_array().unwrap().is_empty() {
                    vec![]
                } else {
                    names.iter().map(|n| pack.sha256_of(n).unwrap_or(Value::Null)).collect()
                };
                let base: Vec<Value> = if r["base"].as_array().unwrap().is_empty() {
                    vec![]
                } else {
                    ["b1.json", "nope"].iter().map(|n| pack.base_of(n).unwrap_or(Value::Null)).collect()
                };
                json!({ "names": pack.names(), "vendor": pack.vendor, "mod": pack.module, "rebuilt": rebuilt,
                        "sha": sha, "base": base })
            }
            "packOpen" => answer(WorldDataPack::open(&a["pack"]).map(|_| Value::from("opened"))),
            _ => panic!("unknown case {f}"),
        };
        // pack file names come back in the map's order: compare them as a set
        let (mut got, mut want) = (got, r.clone());
        if f == "pack" {
            for v in [&mut got, &mut want] {
                v["names"].as_array_mut().unwrap().sort_by(|x, y| x.as_str().cmp(&y.as_str()));
            }
        }
        assert!(deep(&got, &want), "case {i} {f}\n got  {got}\n want {want}");
    }
    for (f, k) in [("patch", 150), ("row", 20), ("pack", 2), ("canonical", 10)] {
        assert!(counts.get(f).copied().unwrap_or(0) >= k, "too few {f} cases: {counts:?}");
    }
}

#[test]
fn a_file_based_on_itself_is_refused() {
    let pack = json!({ "format": world_data::PACK_FORMAT, "vendor": "v",
                       "files": { "a.json": ["s", ["f", "b.json"], []], "b.json": ["s", ["f", "a.json"], []] } });
    let src = Fixture { classic: &[], locations: &[] };
    let err = WorldDataPack::open(&pack).unwrap().rebuild(&src, "a.json").unwrap_err();
    assert!(err.contains("based on itself"), "{err}");
}
