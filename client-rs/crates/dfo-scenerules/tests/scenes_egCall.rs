//! The Elite Breach's call against the JS: conformance/fixtures/scenerules/scenes_egCall.json.

mod common;

use common::{check, f, num, same};
use dfo_scenerules::scenes::elite_gates::eg_call::{eg_call_prompt_model, EgCallPortal};
use dfo_scenerules::scenes::top::portal_gates::{PortalStep, PortalWorld};
use dfo_sysb::nr::portal_stone::Probe;
use serde_json::{json, Value};

/// The JS defaults (frames as they are, no ground probe) and an event's gate everywhere: the call's portal ignores it.
struct World;
impl PortalWorld for World {
    fn to_scene(&self, p: [f64; 3]) -> [f64; 3] {
        p
    }
    fn to_wire(&self, p: [f64; 3]) -> [f64; 3] {
        p
    }
    fn dest_of(&self, _: f64, _: f64) -> Option<Value> {
        None
    }
    fn ground_at(&self, _: [f64; 3]) -> Option<f64> {
        None
    }
    fn off_ground(&self, _: [f64; 3]) -> bool {
        true
    }
}

fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}

fn scenario(ops: &[Value]) {
    let mut p = EgCallPortal::default();
    let mut now = 1000.0;
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        let got = match a[0].as_str().unwrap() {
            "now" => {
                now = f(&a[1]);
                Value::Null
            }
            "open" => {
                let (wall, ground) = (a[3].as_f64(), a[4].as_f64());
                let wall_p = move |_: [f64; 3], _: [f64; 3], _: f64| wall;
                let ground_p = move |_: [f64; 3], _: [f64; 3], _: f64| ground;
                let w: Option<Probe> = if a[3].is_null() { None } else { Some(&wall_p) };
                let g: Option<Probe> = if a[4].is_null() { None } else { Some(&ground_p) };
                match p.open(&World, now, v3(&a[1]).unwrap(), f(&a[2]), g, w) {
                    Ok(at) => json!({ "at": at.map(num) }),
                    Err(why) => json!({ "refused": why }),
                }
            }
            "standing" => json!(p.standing(now)),
            "clear" => {
                p.clear();
                Value::Null
            }
            "gates" => {
                json!(p.pool.gates.iter().map(|g| json!([g.native.map(num), g.dest, g.until])).collect::<Vec<_>>())
            }
            "tick" => {
                let hold = a[2].as_str().map(String::from);
                match p.tick(&World, now, v3(&a[1]), || hold) {
                    PortalStep::None => Value::Null,
                    PortalStep::Entered(_) => json!(["entered"]),
                    PortalStep::Refused(h, _) => json!(["refused", h]),
                }
            }
            k => panic!("unknown op {k}"),
        };
        assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
}

#[test]
fn scenes_eg_call_matches_js() {
    check("scenes_egCall.json", 280, |name, a| match name {
        "prompt" => {
            let b = |v: &Value| v == &json!(true);
            let co = if a[0].is_null() || a[0] == json!("nope") { None } else { Some(&a[0]) };
            json!(eg_call_prompt_model(
                co,
                f(&a[1]),
                a[2].as_str(),
                f(&a[3]),
                b(&a[4]),
                b(&a[5]),
                b(&a[6]),
                b(&a[7]),
                f(&a[8])
            )
            .map(|m| json!({ "text": m.text, "answerable": m.answerable, "left": num(m.left) })))
        }
        "portalScenario" => {
            scenario(a[0].as_array().unwrap());
            Value::Null
        }
        k => panic!("unknown case {k}"),
    });
}
