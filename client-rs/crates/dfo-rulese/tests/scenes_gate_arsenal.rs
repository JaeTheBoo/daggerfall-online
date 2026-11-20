//! src/scenes/gate/gateArsenal.js createGateArsenal against the JS: conformance/fixtures/rulese/scenes_gate_arsenal.json.

mod common;

use dfo_events::gate::brain::{fight_profile, AtkWord};
use dfo_rulese::scenes::gate_arsenal::{ArsenalDeps, ArsenalHit, ArsenalState, GateArsenal};
use serde_json::{json, Map, Value};

struct Deps {
    me: Option<String>,
    others: Vec<[f64; 2]>,
    watching: bool,
}
impl ArsenalDeps for Deps {
    fn me(&self) -> Option<String> {
        self.me.clone()
    }
    fn place_of(&self, id: &str) -> Option<[f64; 2]> {
        match id {
            "p1" => Some([3.0, 4.0]),
            "p2" => Some([-6.0, 2.0]),
            "p3" => Some([30.0, 30.0]),
            _ => None,
        }
    }
    fn name_of(&self, id: &str) -> Option<String> {
        match id {
            "p1" => Some("Ann".into()),
            "p2" => Some(String::new()),
            "p3" => Some("Silas".into()),
            _ => None,
        }
    }
    fn others(&self) -> Vec<[f64; 2]> {
        self.others.clone()
    }
    fn watching(&self) -> bool {
        self.watching
    }
}

fn p2(v: &Value) -> [f64; 2] {
    [common::f(&v[0]), common::f(&v[1])]
}
fn atk_word(v: &Value) -> AtkWord {
    let g = |k: &str| v.get(k).map_or(f64::NAN, common::f);
    AtkWord {
        i: g("i"),
        a: g("a"),
        at: g("at"),
        x: g("x"),
        z: g("z"),
        yw: g("yw"),
        tg: v["tg"].as_array().map_or(vec![], |a| a.iter().map(p2).collect()),
        pk: v
            .get("pk")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()),
    }
}
fn state(v: &Value) -> Option<ArsenalState> {
    if v.is_null() {
        return None;
    }
    Some(ArsenalState {
        atk: (!v["atk"].is_null()).then(|| atk_word(&v["atk"])),
        phase: common::f(&v["phase"]),
        fell: v["fell"].as_bool().unwrap_or(false),
        wrath_set: !v["wrath"].is_null(),
    })
}
fn mine(v: &Value) -> Option<[f64; 2]> {
    (!v.is_null()).then(|| p2(v))
}
fn hits(h: &[ArsenalHit], stung: bool) -> Value {
    let mut out: Vec<Value> = Vec::new();
    if stung {
        out.push(json!(["sting"]));
    }
    for x in h {
        out.push(match x {
            ArsenalHit::Land(b) => json!(["land", common::num(b.pct), common::num(b.base), b.name, b.el, b.saved]),
            ArsenalHit::Pull(v) => json!(["pull", common::num(v[0]), common::num(v[1])]),
        });
    }
    Value::Array(out)
}

#[test]
fn arsenal_runs() {
    common::check("scenes_gate_arsenal.json", 300, |_name, a| {
        let d = Deps {
            me: a[0].as_str().map(String::from),
            others: a[1].as_array().unwrap().iter().map(p2).collect(),
            watching: a[2].as_bool().unwrap(),
        };
        let md: Option<Vec<&str>> = a[3].as_array().map(|m| m.iter().map(|x| x.as_str().unwrap()).collect());
        let p = fight_profile(md.as_deref());
        let mut ars = GateArsenal::new(18.0);
        let mut steps = Vec::new();
        for st in a[4].as_array().unwrap() {
            let kind = st[0].as_str().unwrap();
            if kind == "reset" {
                ars.reset();
                steps.push(Value::Null);
                continue;
            }
            let s = state(&st[1]);
            let (now, m, yaw) = (common::f(&st[2]), mine(&st[3]), common::f(&st[4]));
            if kind == "judge" {
                let standing = st[5].as_bool().unwrap();
                let h = ars.judge(&d, s.as_ref(), now, &p, m, yaw, standing);
                steps.push(json!([hits(&h, false), common::num(ars.blind_at())]));
            } else {
                let (o, stung) = ars.order(&d, s.as_ref(), now, &p, m, yaw);
                let ov = o.map_or(Value::Null, |o| {
                    let mut m = Map::new();
                    m.insert("name".into(), json!(o.name));
                    m.insert("t".into(), common::num(o.t));
                    m.insert("now".into(), json!(o.now));
                    m.insert("color".into(), json!(o.color));
                    m.insert("order".into(), json!(o.order));
                    m.insert(
                        "dir".into(),
                        o.dir.map_or(Value::Null, |d| json!([common::num(d[0]), common::num(d[1])])),
                    );
                    if let Some(f) = o.free {
                        m.insert("free".into(), json!(f));
                    }
                    Value::Object(m)
                });
                steps.push(json!([ov, hits(&[], stung)]));
            }
        }
        Value::Array(steps)
    });
}
