//! src/systems/wild/wildRemainsWaypoint.js: the stored marks and mines read back and written, against the JS.

mod common;
mod netkit;

use dfo_rulesd::systems::wild::remains_waypoint::*;
use netkit::f;
use serde_json::{json, Value};

/// A fixture's tagged number as JSON.stringify writes it (null).
fn untag(v: &Value) -> Value {
    match v {
        Value::String(_) if common::tagged(v).is_some() => Value::Null,
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => v.clone(),
    }
}

#[test]
fn wild_remains() {
    common::check("sys_wild_remains.json", 150, |name, args| match name {
        "markValid" => json!(read_mark(args[0].as_str(), None).is_some()),
        "keepMine" => json!(mine_text(Some(&untag(&args[0])), args[1].as_str())),
        "keptMine" => json!(kept_mine(args[0].as_str(), f(args, 1), args[2].as_str())),
        "forgetMine" => json!(forget_mine(args[0].as_str(), &args[1])),
        _ => panic!("unknown case {name}"),
    });
}
