//! The gate's rules against the JS: conformance/fixtures/wrules/gate.json (src/world/gate/gateClearance.js, src/world/gate/gateSpew.js).

mod common;

use common::{check, f, num};
use dfo_worldrules::gate::clearance::{
    box_near_gate, gate_clear_for, gate_clear_set, gate_site_check, point_near_gate, reach_near_gate, rite_local_of,
    BuiltPixel, Clear, GateClearSweep, GateLedger, GateSite, Placed, Reach,
};
use dfo_worldrules::gate::spew::{
    floor_ray_at, fly_spew, keep_launch, rest_of, spew_launches, spew_piece, step_spew, Keep, Launch, RayHit,
};
use serde_json::{json, Value};

fn site(v: &Value) -> Option<GateSite> {
    if v.is_null() {
        return None;
    }
    Some(GateSite {
        day: f(&v["day"]),
        px: f(&v["px"]),
        py: f(&v["py"]),
        spot: v["spot"].as_array().map(|a| a.iter().map(f).collect()),
    })
}
fn placed(v: &Value, id: &str) -> Vec<Placed> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|p| Placed {
                    id: p[id].as_str().unwrap().to_string(),
                    px: f(&p["px"]),
                    py: f(&p["py"]),
                    x: f(&p["x"]),
                    z: f(&p["z"]),
                })
                .collect()
        })
        .unwrap_or_default()
}
fn clear_of(spec: &Value) -> Option<Clear> {
    let gate = gate_clear_for(site(&spec["gate"]).as_ref());
    gate_clear_set(
        gate.as_ref(),
        &placed(&spec["arches"], "b"),
        &placed(&spec["stars"], "s"),
        &placed(&spec["fissures"], "f"),
    )
}
fn launch_of(v: &Value) -> Launch {
    Launch { at: f(&v["at"]), dir: v3(&v["dir"]), speed: f(&v["speed"]) }
}
fn launch_json(l: &Launch) -> Value {
    json!({ "at": num(l.at), "dir": l.dir.map(num), "speed": num(l.speed) })
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
/// The fixture's ray: a floor at `floor` and a wall at x = `wall` facing -x (`bare`: no normal).
fn ray_of(spec: &Value) -> impl FnMut([f64; 3], [f64; 3], f64) -> Option<RayHit> + '_ {
    move |from, dir, len| {
        let a = floor_ray_at(f(&spec["floor"]), from, dir, len);
        let mut b = None;
        if !spec["wall"].is_null() && dir[0] > 0.0 {
            let d = (f(&spec["wall"]) - from[0]) / dir[0];
            if d >= 0.0 && d <= len {
                let normal = (!spec["bare"].as_bool().unwrap_or(false)).then_some([-1.0, 0.0, 0.0]);
                b = Some(RayHit { dist: d, normal });
            }
        }
        match (a, b) {
            (Some(a), Some(b)) => Some(if a.dist <= b.dist { a } else { b }),
            (a, b) => a.or(b),
        }
    }
}

#[test]
fn gate_matches_js() {
    let all = common::cases("gate.json");
    let specs: Vec<Value> = all.iter().find(|c| c[0] == "specs").unwrap()[2].as_array().unwrap().clone();
    let clears: Vec<Option<Clear>> = specs.iter().map(clear_of).collect();
    let clear = |i: &Value| clears[i.as_u64().unwrap() as usize].as_ref();
    check("gate.json", 400, |name, a| match name {
        "specs" => all.iter().find(|c| c[0] == "specs").unwrap()[2].clone(),
        "gateClearFor" => match gate_clear_for(site(&a[0]).as_ref()) {
            None => Value::Null,
            Some(m) => {
                let Reach::Gate { day, rx, rz } = m.reach else { panic!("not a gate") };
                json!({ "key": m.key, "day": num(day), "px": num(m.px), "py": num(m.py), "x": num(m.x), "z": num(m.z),
                    "rx": num(rx), "rz": num(rz) })
            }
        },
        "riteLocalOf" => json!(rite_local_of(f(&a[0])).map(num)),
        "gateClearSet" => match clear(&a[0]) {
            None => Value::Null,
            Some(c) => json!({ "key": c.key(), "keys": c.members().iter().map(|m| m.key.clone()).collect::<Vec<_>>() }),
        },
        "boxNearGate" => {
            json!(box_near_gate(clear(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]), f(&a[5]), f(&a[6]), f(&a[7])))
        }
        "pointNearGate" => json!(point_near_gate(clear(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]), f(&a[5]))),
        "siteTest" => {
            let c = clear(&a[0]);
            let objs: Vec<[f64; 2]> = a[4].as_array().unwrap().iter().map(|o| [f(&o[0]), f(&o[1])]).collect();
            let rect = [f(&a[5][0]), f(&a[5][1])];
            let off = dfo_worldrules::gate::clearance::wod_site_off_gate(
                c,
                f(&a[1]),
                f(&a[2]),
                a[3].as_str(),
                &objs,
                rect,
                f(&a[6]),
            );
            let mut ledger = GateLedger::default();
            let ok = gate_site_check(c, f(&a[1]), f(&a[2]), &mut ledger, a[3].as_str(), &objs, rect, f(&a[6]));
            json!({ "off": off, "ok": ok, "ledger": { "refused": ledger.refused,
                "reach": ledger.reach.iter().map(|x| num(*x)).collect::<Vec<_>>() } })
        }
        "reachNearGate" => {
            let reach: Vec<f64> = a[0].as_array().unwrap().iter().map(f).collect();
            json!(reach_near_gate(&reach, clear(&a[1]), f(&a[2]), f(&a[3])))
        }
        "sweep" => {
            let mut built: Vec<BuiltPixel> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| BuiltPixel {
                    key: p["key"].as_str().unwrap().into(),
                    px: f(&p["px"]),
                    py: f(&p["py"]),
                    gate_clear_key: p["gateClearKey"].as_str().map(String::from),
                    gate_refused: p["gateRefused"].as_bool().unwrap(),
                    wod_reach: p["wodReach"].as_array().unwrap().iter().map(f).collect(),
                })
                .collect();
            let mut sweep = GateClearSweep::new();
            let mut out = Vec::new();
            for op in a[1].as_array().unwrap() {
                match op[0].as_str().unwrap() {
                    "pub" => sweep.published(op[1].as_str().unwrap(), op[2].as_str()),
                    "drop" => built.retain(|p| p.key != op[1].as_str().unwrap()),
                    _ => {
                        let c = clear_of(&op[1]);
                        let again = sweep.step(c.as_ref(), &mut built);
                        let (swept, due) = sweep.state();
                        out.push(json!({ "again": again,
                            "keys": built.iter().map(|p| p.gate_clear_key.clone()).collect::<Vec<_>>(),
                            "state": { "swept": swept, "due": due } }));
                    }
                }
            }
            json!(out)
        }
        "spewLaunches" => {
            let draws: Vec<f64> = a[0].as_array().unwrap().iter().map(f).collect();
            let mut it = draws.into_iter();
            let mut rolls = || it.next().unwrap_or(f64::NAN);
            let n = a[1].as_u64().unwrap() as usize;
            json!(spew_launches(&mut rolls, n, f(&a[2])).iter().map(launch_json).collect::<Vec<_>>())
        }
        "flySpew" => {
            let mut p = spew_piece(v3(&a[0]), &launch_of(&a[1]));
            let mut ray = ray_of(&a[2]);
            let trail: Vec<Value> = a[3]
                .as_array()
                .unwrap()
                .iter()
                .map(|dt| {
                    let what = fly_spew(&mut p, f(dt), &mut ray);
                    json!({ "what": what.word(), "pos": p.pos.map(num), "bounces": p.bounces,
                        "speed": num(p.speed_current), "t": num(p.t), "rest": p.rest })
                })
                .collect();
            json!(trail)
        }
        "stepSpew" => {
            let mut q = spew_piece(v3(&a[0]), &launch_of(&a[1]));
            let mut ray = ray_of(&a[2]);
            let steps: Vec<&str> = (0..40).map(|_| step_spew(&mut q, &mut ray).word()).collect();
            json!({ "steps": steps, "pos": q.pos.map(num), "dir": q.dir_start.map(num), "gravity": q.gravity.map(num) })
        }
        "restOf" => json!(rest_of(v3(&a[0]), &launch_of(&a[1]), f(&a[2])).map(num)),
        "keepLaunch" => {
            let keep = (!a[2].is_null()).then(|| Keep {
                centre: v3(&a[2]["centre"]),
                r: f(&a[2]["r"]),
                floor_y: f(&a[2]["floorY"]),
            });
            launch_json(&keep_launch(v3(&a[0]), &launch_of(&a[1]), keep.as_ref()))
        }
        _ => panic!("unknown case {name}"),
    });
}
