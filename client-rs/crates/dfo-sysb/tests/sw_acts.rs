//! The s..w acts against the JS: conformance/fixtures/sysb/sw_acts.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::sw::served_spell::{clear_served_lingering, land_served, round_served, set_served_lingering, Sinks};
use dfo_sysb::sw::silver_finds::{Container, SilverFinds};
use dfo_sysb::sw::stitch_act::StitchAct;

fn id() -> Value {
    json!("#id")
}

fn calls(s: &Sinks) -> Value {
    let mut out = Vec::new();
    if let Some(n) = s.hurt {
        out.push(json!(["hurt", num(n)]));
    }
    if let Some(n) = s.magicka {
        out.push(json!(["m", num(n)]));
    }
    if let Some(n) = s.fatigue {
        out.push(json!(["f", num(n)]));
    }
    out.extend(s.say.iter().map(|t| json!(["say", t])));
    Value::Array(out)
}

fn container(v: &Value) -> Container {
    match v {
        Value::String(s) => Container::Key(s.clone()),
        o => {
            let id = f(&o["o"]) as u64;
            Container::Object { id, no_find: id == 3 }
        }
    }
}

fn silver(steps: &[Value], rolls: &[Value]) -> Value {
    let mut s = SilverFinds::default();
    let mut ri = 0;
    let mut roll = || {
        let r = f(&rolls[ri % rolls.len()]);
        ri += 1;
        r
    };
    let out: Vec<Value> = steps
        .iter()
        .map(|st| match st[0].as_str().unwrap() {
            "finder" => {
                s.set_finder(st[1] == Value::Bool(true));
                Value::Null
            }
            "set" => json!(s.finder_set()),
            _ => json!(s.find_at(st[1].as_str().unwrap(), &container(&st[2]), &mut roll)),
        })
        .collect();
    Value::Array(out)
}

fn stitch(band: f64, gentle: bool, script: &[Value]) -> Value {
    let mut act = StitchAct::new(band, gentle);
    let mut out = Vec::new();
    for st in script {
        match st[0].as_str().unwrap() {
            "t" => act.tick(f(&st[1])),
            "s" => out.push(act.stitch(f(&st[1])).map_or(Value::Null, Value::Bool)),
            _ => act.cancel(),
        }
        out.push(json!([num(act.beat()), act.on_beat()]));
    }
    let r = act.report();
    out.push(json!({ "stitches": r.stitches, "hits": r.hits, "clean": r.clean }));
    Value::Array(out)
}

#[test]
fn sw_acts_matches_js() {
    check("sw_acts.json", 220, |name, a| match name {
        "setServedLingering" => {
            let mut t = a[0].clone();
            let r = set_served_lingering(&mut t, &a[1], &a[2], &mut id);
            json!([r, t])
        }
        "clearServedLingering" => {
            let mut t = a[0].clone();
            json!([clear_served_lingering(&mut t), t])
        }
        "landServed" => {
            let mut t = a[0].clone();
            let spell = json!({ "name": "Bolt", "index": 1, "icon": 2, "element": "fire" });
            let (r, s) = land_served(&a[1], &spell, &mut t, &mut id);
            json!([r, t, calls(&s)])
        }
        "roundServed" => {
            let mut t = a[0].clone();
            let (r, s) = round_served(&a[1], &mut t, &mut id);
            json!([r, t, calls(&s)])
        }
        "silverFinds" => silver(a[0].as_array().unwrap(), a[1].as_array().unwrap()),
        "silverFindsRollover" => {
            let mut s = SilverFinds::default();
            s.set_finder(true);
            for i in 0..=4097 {
                s.find_at("pile", &Container::Key(format!("k{i}")), &mut || 0.5);
            }
            let mut z = || 0.0;
            json!([
                s.find_at("pile", &Container::Key("k0".into()), &mut z),
                s.find_at("pile", &Container::Key("k1".into()), &mut z),
                s.find_at("pile", &Container::Key("k4097".into()), &mut z)
            ])
        }
        "stitchAct" => stitch(f(&a[0]), a[1] == Value::Bool(true), a[2].as_array().unwrap()),
        _ => panic!("unknown case {name}"),
    });
}
