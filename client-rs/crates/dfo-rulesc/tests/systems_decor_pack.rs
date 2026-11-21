//! The owner's own things' doors against the JS: conformance/fixtures/rulesc/systems_decor_pack.json.

mod common;
mod netkit;

use dfo_rulesc::systems::decor::pack as p;
use serde_json::{json, Value};

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[][..], Vec::as_slice)
}

#[test]
fn decor_pack() {
    common::check("systems_decor_pack.json", 40, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "decorHome" => json!(p::decor_home_list(netkit::a(args, 0))),
            "returnUnstood" => {
                let ids: Vec<String> = list(&args[0]).iter().filter_map(|v| v.as_str().map(String::from)).collect();
                json!(p::unstood_ids(&ids, list(&args[1])))
            }
            "unstoodBackLine" => json!(p::unstood_back_line(list(&args[0]))),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
