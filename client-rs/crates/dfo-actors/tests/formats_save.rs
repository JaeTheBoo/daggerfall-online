//! Holds `dfo_actors::formats::{save_vars, save_tree, save_games}` to the JS classic save readers: replays every case
//! `conformance/actors/formats_save.mjs` recorded (seeded and built files, cut short and broken).

mod common;

use common::{load, rng, Value};
use dfo_actors::formats::save_tree::{self, Parsed, SaveTree};
use dfo_actors::formats::{save_games, save_vars};
use serde_json::json;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn fnv1a(b: &[u8]) -> u32 {
    b.iter().fold(0x811c_9dc5u32, |h, &x| (h ^ u32::from(x)).wrapping_mul(0x0100_0193))
}

fn sum(b: &[u8]) -> Value {
    if b.len() <= 64 {
        json!({ "hex": b.iter().map(|x| format!("{x:02x}")).collect::<String>() })
    } else {
        json!({ "n": b.len(), "fnv": fnv1a(b) })
    }
}

/// The fixture's seeded file: `n` bytes of the stream, then each patch written over them.
fn vars_bytes(spec: &Value) -> Vec<u8> {
    let mut r = rng(spec["seed"].as_i64().unwrap() as i32);
    let n = spec["n"].as_u64().unwrap() as usize;
    let mut b: Vec<u8> = (0..n).map(|_| (r() * 256.0).floor() as u8).collect();
    for p in spec["patch"].as_array().unwrap() {
        let o = p[0].as_u64().unwrap() as usize;
        for (k, x) in p[1].as_array().unwrap().iter().enumerate() {
            if o + k < n {
                b[o + k] = x.as_u64().unwrap() as u8;
            }
        }
    }
    b
}

fn parsed(p: &Option<Parsed>) -> Value {
    match p {
        None => Value::Null,
        Some(Parsed::Item(d)) => serde_json::to_value(d).unwrap(),
        Some(Parsed::GuildMembership(d)) => serde_json::to_value(d).unwrap(),
        Some(Parsed::DiseaseOrPoison(d)) => {
            let mut m = serde_json::Map::new();
            m.insert("id".into(), d.id.into());
            for (k, v) in save_tree::DISEASE_FIELDS.iter().zip(&d.fields) {
                m.insert((*k).into(), (*v).into());
            }
            Value::Object(m)
        }
        Some(Parsed::Unknown(b)) => json!({ "unknown": b }),
    }
}

fn tree_json(t: &SaveTree) -> Value {
    let h = &t.header;
    let first = t.root_children.first().copied();
    json!({
        "header": { "rawData": h.raw_data, "version": h.version, "position": h.position, "mapId": h.map_id,
                    "environment": h.environment },
        "buildings": t.building_records,
        "records": t.records.iter().map(|r| json!({
            "type": r.record_type, "pos": r.stream_position, "len": r.stream_length, "failed": r.failed_record,
            "root": r.record_root, "data": sum(&r.record_data), "parsed": parsed(&r.parsed), "parent": r.parent,
            "children": r.children,
        })).collect::<Vec<_>>(),
        "rootChildren": t.root_children,
        "dup": t.duplicate_keys_found,
        "items": t.find_records(save_tree::RECORD_ITEM, None),
        "containers": t.find_records(save_tree::RECORD_CONTAINER, None),
        "underFirst": first.map_or(vec![], |f| t.find_records(save_tree::RECORD_CONTAINER, Some(f))),
        "firstUnder": first,
        "itemsInContainers": t.filter_by_parent_type(&t.find_records(save_tree::RECORD_ITEM, None), save_tree::RECORD_CONTAINER),
    })
}

/// Numbers compared as numbers (serde writes `1` where the fixture may hold `1.0`), all else exactly.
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

#[test]
fn save_readers_match_js() {
    let cases = load("formats_save");
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for (i, c) in cases.iter().enumerate() {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        *counts.entry(f.to_string()).or_default() += 1;
        let got = match f {
            "saveVars" => match save_vars::read_save_vars(&vars_bytes(a)) {
                Ok(v) => {
                    let mut j = serde_json::to_value(&v).unwrap();
                    if r["regionData"] == "skip" {
                        j["regionData"] = "skip".into();
                    }
                    j
                }
                Err(_) => json!({ "err": "RangeError" }),
            },
            "saveTree" => match SaveTree::read(&unhex(a["hex"].as_str().unwrap())) {
                Ok(t) => tree_json(&t),
                Err(e) if e == save_tree::OUT_OF_RANGE => json!({ "err": "range" }),
                Err(e) => json!({ "err": e }),
            },
            "mapSave" => {
                let recs: Vec<(String, Vec<u8>)> = a["recs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| (x[0].as_str().unwrap().to_string(), unhex(x[1].as_str().unwrap())))
                    .collect();
                let counts: Vec<f64> = a["counts"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
                let record = |name: &str| recs.iter().find(|(n, _)| n == name).map(|(_, b)| b.as_slice());
                serde_json::to_value(save_games::read_map_save_discovery(record, &counts)).unwrap()
            }
            _ => panic!("unknown case {f}"),
        };
        assert!(deep(&got, r), "case {i} {f}\n got  {got}\n want {r}");
    }
    for (f, k) in [("saveVars", 20), ("saveTree", 60), ("mapSave", 8)] {
        assert!(counts.get(f).copied().unwrap_or(0) >= k, "too few {f} cases: {counts:?}");
    }
}

#[test]
fn a_parent_loop_is_walked_once() {
    // header, no buildings, one item record whose parent is itself, then a stop
    let mut b = vec![0x26, 0x01, 0, 0];
    b.extend([0u8; 15]);
    b.extend(0i32.to_le_bytes());
    b.extend((71i32 + 107).to_le_bytes());
    let mut rec = vec![0u8; 71 + 107];
    rec[0] = save_tree::RECORD_ITEM;
    rec[31] = 5;
    rec[39] = 5;
    b.extend(rec);
    b.extend([0u8; 4]);
    let t = SaveTree::read(&b).unwrap();
    assert_eq!(t.records[0].parent, Some(0));
    assert!(t.root_children.is_empty());
    assert_eq!(t.find_records(save_tree::RECORD_ITEM, Some(0)), vec![0]);
}
