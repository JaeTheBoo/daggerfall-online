//! Boarding a ship against the JS: conformance/fixtures/rulesc/b_naval_boarding.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::naval::boarding as b;
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn p3(p: [f64; 3]) -> Value {
    json!([num(p[0]), num(p[1]), num(p[2])])
}

fn hull(v: &Value) -> i64 {
    v.as_i64().unwrap()
}

#[test]
fn naval_boarding() {
    common::check("b_naval_boarding.json", 160, |name, a| match name {
        "raidQuestOf" => json!(b::raid_quest_of(a[0].as_bool().unwrap())),
        "raidQuest" => {
            let t = &a[0];
            let trig = |n: &str| t.get(n).map(|v| v == &Value::Bool(true));
            json!([b::raid_quest_won(&trig), b::raid_quest_retreated(&trig)])
        }
        "crewTeamOf" => json!(b::crew_team_of(a[0].as_str())),
        "handsOf" => num(b::hands_of(f(&a[0]), a[1].as_bool().unwrap())),
        "repelPartyOf" => num(b::repel_party_of(f(&a[0]))),
        "haulBrake" => num(b::haul_brake(f(&a[0]), a[1].as_f64().unwrap_or(f64::INFINITY))),
        "boardingWon" => json!(b::boarding_won(a[0].as_bool().unwrap(), f(&a[1]), f(&a[2]))),
        "berthHull" => {
            let h = b::berth_hull(v3(&a[0]), f(&a[1]), hull(&a[2]));
            json!({ "pos": p3(h.pos), "yaw": num(h.yaw), "beam": num(h.beam),
                "halfWidth": h.half_width.map(num), "midZ": h.mid_z.map(num) })
        }
        "berthPose" => {
            let anchor = b::berth_hull(v3(&a[0]), f(&a[1]), hull(&a[2]));
            let ship = b::berth_hull(v3(&a[3]), f(&a[4]), hull(&a[5]));
            let lie = &a[6];
            let p = b::berth_pose(&anchor, &ship, lie.get("side").map(f), lie.get("same").and_then(Value::as_bool));
            json!({ "pos": p3(p.pos), "yaw": num(p.yaw), "side": num(p.side), "same": p.same })
        }
        "boarding" => {
            let anchor = b::Anchor { pos: v3(&a[0]), yaw: f(&a[1]), hull: hull(&a[2]) };
            let from = b::Pose { pos: v3(&a[3]), yaw: f(&a[4]) };
            let to = b::Pose { pos: v3(&a[6]), yaw: f(&a[7]) };
            let mut bd = b::Boarding::new("board", "s", from, to, hull(&a[5]));
            let mut frames = Vec::new();
            for fr in a[8].as_array().unwrap() {
                let dt = f(&fr[0]);
                let anc = (fr[1].as_i64() == Some(1)).then_some(&anchor);
                let at = bd.haul(to, anc, dt);
                let st = bd.step(dt);
                frames.push(json!([p3(at.pos), num(at.yaw), bd.arrived, st, bd.phase]));
            }
            match a[9].as_str().unwrap() {
                "win" => bd.win(),
                "abandon" => bd.abandon(),
                _ => bd.done(),
            }
            json!([frames, bd.phase, bd.outcome])
        }
        _ => panic!("unknown case {name}"),
    });
}
