//! src/scenes/fishHost.js fishKind (looseNodesOf, answered) against the JS (conformance/dfo-rulesq/b_fish.mjs), with
//! src/systems/hunt/gatheredLog.js noteGathered as dfo-trades keeps it.
mod common;

use common::{check, f, mulberry32};
use dfo_rulesq::fish_cast::{trophy_line, CastAsk, FishCast, LooseCast, CAST_REACH_M};
use dfo_trades::hunt::trophies::GatheredLog;
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn run(seed: u64, ops: &[Value]) -> Value {
    let mut draws = mulberry32(seed as u32);
    let mut kind = FishCast::new();
    let mut log = GatheredLog::default();
    let mut taken: Vec<String> = Vec::new();
    let mut counting: Vec<String> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for op in ops {
        if op[0] == "loose" {
            let a = &op[1];
            if a["take"] == true {
                if let Some(k) = keys.last() {
                    taken.push(k.clone());
                }
            }
            if a["count"] == true {
                if let Some(k) = keys.last() {
                    counting.push(k.clone());
                }
            }
            let opt = |v: &Value| (!v.is_null()).then(|| v.clone());
            let ask = CastAsk {
                dungeon: a["dungeon"] == true,
                busy: a["busy"] == true,
                has_net: a["net"] == "net",
                in_water: a["water"] == true,
                acting: false,
                water_at: a.get("waterAt").map(|v| opt(v).map(|b| b == true)),
                water_y: a.get("waterY").map(|v| opt(v).map(|y| if y == "nan" { f64::NAN } else { f(&y) })),
                eye_pos: v3(&a["eye"]["pos"]),
                eye_dir: v3(&a["eye"]["dir"]),
                pixel: (!a["pixel"].is_null()).then(|| (f(&a["pixel"]["x"]), f(&a["pixel"]["y"]))),
                day: f(&a["day"]),
            };
            let n = kind.loose_node(
                &ask,
                &|k| taken.iter().any(|t| t == k),
                &|k| counting.iter().any(|t| t == k),
                &mut draws,
            );
            if let Some(LooseCast { key, .. }) = &n {
                if !keys.contains(key) {
                    keys.push(key.clone());
                }
            }
            out.push(json!(n
                .map(|c| vec![json!([c.key, c.at, LooseCast::LIFT, CAST_REACH_M, LooseCast::YIELDS])])
                .unwrap_or_default()));
        } else {
            let d = &op[1];
            let climate = op[2].as_f64();
            let took = op[3] == true;
            let at = |x: f64, y: f64| {
                let known = [(7.0, 9.0), (100.0, 200.0), (101.0, 200.0), (-5.0, 1300.0)];
                if known.contains(&(x, y)) {
                    climate
                } else {
                    None
                }
            };
            let a = kind.answered(d["node"].as_str(), d["trophy"] == true, &at, 1_763_700_000_000.0);
            let mut toasts = Vec::new();
            if let Some((t, day)) = a.gathered {
                log.note("fish", t, day);
            }
            if let Some(s) = a.trophy.filter(|_| took) {
                toasts.push(trophy_line(s));
            }
            out.push(json!([toasts, [[a.act, 1]], log.of("fish")]));
        }
    }
    Value::Array(out)
}

#[test]
fn b_fish() {
    check("b_fish.json", 100, |name, args| {
        assert_eq!(name, "script");
        run(args[0].as_u64().unwrap(), args[1].as_array().unwrap())
    });
}
