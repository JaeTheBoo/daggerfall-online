//! What a piece's power does between players, against the JS: conformance/fixtures/rulesc/combat_pvp_gear.json.

mod common;
mod netkit;

use dfo_rulesc::combat::pvp_gear::{BlowRead, FoeSight, GearWorn, PvpGear, PVP_GEAR_ATTACK, PVP_GEAR_GUARD};
use serde_json::{json, Value};

fn script(ops: &[Value]) -> Value {
    let mut g = PvpGear::default();
    let outs: Vec<Value> = ops
        .iter()
        .map(|op| {
            let now = common::f(&op[1]);
            let worn: Vec<GearWorn> = op[2]
                .as_array()
                .into_iter()
                .flatten()
                .map(|w| GearWorn { power: w[0].clone(), weapon: w[1] == true, striking: w[2] == true })
                .collect();
            let r = &op[3];
            let sight = |s: &Value| FoeSight { h: s["h"].as_f64(), fighting: s["fighting"] == true };
            let foe = r["foe"].as_str().map(|f| (f, sight(&r["sight"])));
            let read = BlowRead {
                line_pct: common::f(&r["line"]),
                bare_or_wraps: r["bare"] == true,
                health_share: common::f(&r["share"]),
                night: r["night"] == true,
                foe,
            };
            match op[0].as_str() {
                Some("pct") => common::num(g.blow_pct(&worn, &read, now)),
                Some("flat") => common::num(PvpGear::blow_flat(&worn, foe.and_then(|(_, s)| s.h))),
                Some("landed") => {
                    g.landed(&worn, now, foe.map(|(f, _)| f));
                    Value::Null
                }
                Some("struck") => {
                    g.struck(&worn, now);
                    Value::Null
                }
                Some("kept") => common::num(g.kept(&worn, read.health_share, now)),
                _ => json!(g.guard_with_gear(&[10.0, 33.0, 0.0, 57.0], &worn, read.health_share, now)),
            }
        })
        .collect();
    json!(outs)
}

#[test]
fn pvp_gear() {
    common::check("combat_pvp_gear.json", 80, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!({ "attack": PVP_GEAR_ATTACK, "guard": PVP_GEAR_GUARD }),
            "gearScript" => script(args[0].as_array().map_or(&[][..], Vec::as_slice)),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
