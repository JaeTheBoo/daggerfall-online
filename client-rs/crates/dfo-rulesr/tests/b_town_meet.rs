//! townMeet.js against the JS (conformance/dfo-rulesr/b_town_meet.mjs).
mod common;

use common::{check, f, fnv_f32, num, samples_of, shape_of};
use serde_json::{json, Map, Value};

use dfo_rulesr::town_meet::{
    apply_town_meets, meet_lift_at, town_meet_of, MeetAt, MeetGround, MeetsKept, TownAbout, TownMeet, MEET_SIDES,
};

fn meet_json(m: &Option<TownMeet>) -> Value {
    let Some(m) = m else { return Value::Null };
    let mut edges = Map::new();
    for (i, s) in MEET_SIDES.iter().enumerate() {
        edges.insert(
            s.to_string(),
            m.edges[i].as_ref().map_or(Value::Null, |e| json!({ "R": fnv_f32(&e.r), "E": fnv_f32(&e.e) })),
        );
    }
    json!({ "target": num(f64::from(m.target)), "edges": edges })
}

fn town(v: &Value) -> Vec<u8> {
    shape_of(f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3]))
}

#[test]
fn town_meets_match_the_js() {
    let mut kept = MeetsKept::default();
    check("b_town_meet.json", 200, |name, a| match name {
        "townMeetOf" => {
            let t = &a[0];
            let c = samples_of(f(&t["seed"]) as u32, f(&t["px"]) as i32, f(&t["py"]) as i32, f(&t["lo"]), f(&t["amp"]));
            let shape = town(&t["town"]);
            let s: Vec<f32> =
                c.iter().enumerate().map(|(i, &v)| (f64::from(v) + ((i % 7) as f64 - 3.0) * 0.0004) as f32).collect();
            json!({ "plain": meet_json(&town_meet_of(&c, &shape, &c)), "shaped": meet_json(&town_meet_of(&s, &shape, &c)) })
        }
        "applyTownMeets" => {
            let (seed, px, py, lo, amp) = (f(&a[0]) as u32, f(&a[1]) as i32, f(&a[2]) as i32, f(&a[3]), f(&a[4]));
            let read: Vec<(i32, i32, Option<TownMeet>)> = a[5]
                .as_array()
                .unwrap()
                .iter()
                .map(|q| {
                    let (qx, qy) = (f(&q["px"]) as i32, f(&q["py"]) as i32);
                    let c = samples_of(seed, qx, qy, lo, amp);
                    (qx, qy, town_meet_of(&c, &town(&q["town"]), &c))
                })
                .collect();
            let meets: Vec<MeetAt> = read.iter().map(|(x, y, m)| MeetAt { px: *x, py: *y, meet: m.as_ref() }).collect();
            let mut s = samples_of(seed, px, py, lo, amp);
            let n = apply_town_meets(&mut s, px, py, &meets);
            let lifts: Vec<Value> = [
                [-1.0, 64.0, 0.01],
                [129.0, 0.0, 0.0],
                [64.0, -1.0, 0.2],
                [0.0, 129.0, -0.01],
                [64.0, 64.0, 0.004],
                [3.5, 120.25, 0.02],
            ]
            .iter()
            .map(|[x, y, v]| num(f64::from(meet_lift_at(px, py, &meets, *x, *y, *v))))
            .collect();
            json!({ "n": n, "S": fnv_f32(&s), "lifts": lifts })
        }
        "townMeetsAbout" => {
            let s = &a[0];
            let (px, py) = (f(&s["px"]) as i32, f(&s["py"]) as i32);
            let shapes: Vec<(i32, i32, Option<Vec<u8>>)> = s["about"]
                .as_array()
                .unwrap()
                .iter()
                .map(|q| (f(&q["px"]) as i32, f(&q["py"]) as i32, (!q["town"].is_null()).then(|| town(&q["town"]))))
                .collect();
            let about: Vec<TownAbout> =
                shapes.iter().map(|(x, y, sh)| TownAbout { px: *x, py: *y, shape: sh.as_deref() }).collect();
            let woods = [7u32, 8][f(&s["w"]) as usize];
            let lf = (!s["lf"].is_null()).then(|| {
                let v = f(&s["lf"]) as u64;
                [v, 1, 2, 3, 4, 5, v + 1]
            });
            let shaped = lf.is_some();
            let own =
                (s["own"] == true).then(|| (samples_of(31, px, py, 0.02, 0.1), samples_of(32, px, py, 0.02, 0.1)));
            let mut reads: Vec<Value> = Vec::new();
            let mut read = |qx: i32, qy: i32| {
                reads.push(json!([woods, qx, qy, u8::from(shaped)]));
                let plain = samples_of(woods, qx, qy, 0.01, 0.12);
                if shaped {
                    let s: Vec<f32> = plain
                        .iter()
                        .enumerate()
                        .map(|(i, &v)| (f64::from(v) + (i % 5) as f64 * 0.0005) as f32)
                        .collect();
                    (s, plain)
                } else {
                    (plain.clone(), plain)
                }
            };
            let out = kept.about(
                &about,
                &MeetGround { woods: u64::from(woods), lf },
                shaped,
                px,
                py,
                own.as_ref().map(|(s, c)| (&s[..], &c[..])),
                &mut read,
            );
            let out: Vec<Value> = out
                .iter()
                .map(
                    |m| json!({ "px": m.px, "py": m.py, "plain": meet_json(&m.plain), "shaped": meet_json(&m.shaped) }),
                )
                .collect();
            json!({ "out": out, "reads": reads })
        }
        _ => panic!("unknown case {name}"),
    });
}
