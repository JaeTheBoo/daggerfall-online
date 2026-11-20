//! The day's sea vaults against the JS: conformance/fixtures/rulesc/b_sea_vaults.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::sea::vaults as v;
use serde_json::{json, Value};
use std::collections::HashMap;

#[test]
fn sea_vaults() {
    let mut ruins: HashMap<(i32, i32), v::Ruin> = HashMap::new();
    common::check("b_sea_vaults.json", 17, |name, a| match name {
        "vaultWaters" => {
            let (x0, x1, y0, y1) = v::vault_waters(a[0].as_str().unwrap()).unwrap();
            json!({ "x0": num(x0), "x1": num(x1), "y0": num(y0), "y1": num(y1) })
        }
        "ruins" => {
            // The JS's isles, handed in as the host would.
            let list: Vec<Value> = common::cases("b_sea_vaults.json")
                .into_iter()
                .find(|c| c[0] == "ruins")
                .and_then(|c| c[2].as_array().cloned())
                .unwrap();
            for r in &list {
                let at = (r[0].as_i64().unwrap() as i32, r[1].as_i64().unwrap() as i32);
                ruins.insert(at, v::Ruin { px: f(&r[2]), py: f(&r[3]), name: r[4].as_str().unwrap().into() });
            }
            Value::Array(list)
        }
        "seaVaultPicks" => {
            let picks = v::sea_vault_picks(f(&a[0]), &|cx, cy| ruins.get(&(cx, cy)).cloned());
            let out: Vec<Value> = picks
                .iter()
                .map(|p| {
                    json!({ "key": p.key, "cx": p.cx, "cy": p.cy, "x": num(p.x), "y": num(p.y),
                        "band": p.band, "ring": p.ring, "name": p.name })
                })
                .collect();
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
