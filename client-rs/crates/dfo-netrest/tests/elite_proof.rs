//! THE ROUTE'S PROOFS held to the JS: every case of `conformance/fixtures/netrest/elite_proof.json`.

mod common;
use common::{check, f, num};

use dfo_netrest::elite::route::Compiled;
use dfo_netrest::elite::route_proof::{self as p, Leg, ROUTE_FAST, ROUTE_SPAN};
use serde_json::{json, Value};

fn p3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn n3(a: [f64; 3]) -> Value {
    json!([num(a[0]), num(a[1]), num(a[2])])
}
fn leg(g: &Leg) -> Value {
    json!({
        "i": g.i, "kind": g.kind, "road": g.road, "from": n3(g.from), "to": n3(g.to), "rise": num(g.rise),
        "plan": num(g.plan), "len": num(g.len), "climb": g.climb.clone().unwrap_or(Value::Null), "steps": g.steps,
        "z0": num(g.z0), "z1": num(g.z1),
    })
}

#[test]
fn route_proof_matches_js() {
    let mut specs: Vec<(Value, Compiled)> = Vec::new();
    check("elite_proof.json", 2600, |name, a| {
        if name == "spec" {
            specs.push((a[1].clone(), Compiled::of(&a[1])));
            return json!(specs.len() - 1);
        }
        let sp = |a: &[Value]| -> &(Value, Compiled) { &specs[a[0].as_u64().unwrap() as usize] };
        let legs = |a: &[Value]| {
            let (s, c) = sp(a);
            p::eg_route_legs(s, c, f(&a[1]))
        };
        match name {
            "consts" => json!([
                p::EG_ROUTE_PROOF_LAW,
                p::EG_CLIMB_MPS,
                p::EG_CLIMB_HANG_M,
                p::EG_CLIMB_START_S,
                p::EG_GRIP_S,
                p::EG_GRIP_REGEN_S,
                p::EG_GRIP_SLACK_S,
                p::EG_CLIMB_LEDGE_MIN_M,
                p::EG_FAST_CLIMB_X,
                p::EG_ROUTE_FALL_MAX_M,
                p::EG_ROUTE_STAIR_MAX,
                p::EG_STAIR_DOWN_X,
                p::EG_ROUTE_COURSE_SIDE_M,
                p::EG_ROUTE_COURSE_RISE_M,
                p::EG_ROUTE_CLIMB_NEAR_M,
                p::EG_ROUTE_CLIMB_Y_M,
                p::EG_FAST_RUN_MPS,
                p::EG_JUMP_G,
                ROUTE_SPAN.run
            ]),
            "mantle" => num(p::eg_mantle_s(f(&a[0]), f(&a[1]))),
            "pitches" => {
                if a[0].is_null() {
                    Value::Null
                } else {
                    json!(p::eg_climb_pitches(&a[0]).into_iter().map(num).collect::<Vec<_>>())
                }
            }
            "grip" => json!(p::eg_climb_grip(Some(&a[0]))),
            "wall" => num(p::eg_pitch_wall_s(f(&a[0]), f(&a[1]))),
            "routed" => {
                let (s, c) = sp(a);
                json!(p::eg_routed(s, c))
            }
            "roads" => {
                let (s, c) = sp(a);
                json!(p::eg_route_roads(s, c))
            }
            "legs" => Value::Array(legs(a).iter().map(leg).collect()),
            "refusal" => json!(p::eg_leg_refusal(&legs(a)[a[2].as_u64().unwrap() as usize])),
            "secs" => {
                let b = if a[3] == "span" { ROUTE_SPAN } else { ROUTE_FAST };
                num(p::eg_leg_seconds(&legs(a)[a[2].as_u64().unwrap() as usize], &b))
            }
            "owed" => num(p::eg_leg_grip_owed(&legs(a)[a[2].as_u64().unwrap() as usize])),
            "steps" => json!(p::eg_route_span_steps(&sp(a).0, p3(&a[1]), p3(&a[2]), f(&a[3]))),
            "climbof" => json!(p::eg_route_climb_of(&sp(a).0, &a[1], p3(&a[2]), p3(&a[3]))),
            _ => panic!("unknown case {name}"),
        }
    });
}
