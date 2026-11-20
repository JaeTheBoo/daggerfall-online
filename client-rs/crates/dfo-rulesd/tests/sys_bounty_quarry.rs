//! src/systems/bounty/bountyQuarry.js landWildOf against the JS: conformance/fixtures/rulesd/sys_bounty_quarry.json.

mod common;

use dfo_rulesd::systems::bounty::bounty_quarry::{land_wild_of, Wild};
use serde_json::{json, Value};

struct Host(Value);

impl Wild for Host {
    fn tables(&self, index: i64) -> Vec<Vec<i64>> {
        serde_json::from_value(self.0["tables"][index.to_string()].clone()).unwrap_or_default()
    }
    fn aquatic(&self, id: i64) -> bool {
        self.0["aquatic"].as_array().unwrap().iter().any(|v| v.as_i64() == Some(id))
    }
    fn level(&self, id: i64) -> Option<f64> {
        self.0["levels"].get(id.to_string()).and_then(Value::as_f64)
    }
}

#[test]
fn bounty_quarry() {
    let host = Host(common::cases("sys_bounty_quarry.json")[0][2].clone());
    common::check("sys_bounty_quarry.json", 100, |name, args| match name {
        "host" => host.0.clone(),
        "landWildOf" => {
            let fauna =
                args[1].as_array().map(|b| [b[0].as_i64().unwrap(), b[1].as_i64().unwrap(), b[2].as_i64().unwrap()]);
            json!(land_wild_of(&host, args[0].as_f64().unwrap(), fauna)
                .into_iter()
                .map(|(id, l)| json!([id, l]))
                .collect::<Vec<_>>())
        }
        _ => Value::String(format!("unported {name}")),
    });
}
