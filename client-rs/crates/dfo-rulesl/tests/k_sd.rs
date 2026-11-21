//! src/scenes/superDungeon/sdRemnantBlows.js sdTelegraphShapes, sdPoolShapes and src/scenes/superDungeon/sdArenaRead.js
//! sdGroundModel against the JS (conformance/dfo-rulesl/k_sd.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::super_dungeon::remnant::SdAtk;
use dfo_events::super_dungeon::strike::SdBrassPool;
use dfo_hosts::events::gate_telegraph::TelegraphShape;
use dfo_hosts::halls::sd_arena_read::Peril;
use dfo_rulesl::sd_shapes::{sd_ground_model, sd_pool_shapes, sd_telegraph_shapes};

fn shape(s: &TelegraphShape) -> Value {
    let pt = |p: &[f64; 2]| json!([num(p[0]), num(p[1])]);
    json!({
        "kind": s.kind, "origin": pt(&s.origin), "yaw": num(s.yaw), "r": num(s.r), "halfArc": num(s.half_arc),
        "body": s.body, "end": pt(&s.end), "halfW": num(s.half_w), "r0": num(s.r0), "r1": num(s.r1),
        "points": s.points.iter().map(pt).collect::<Vec<_>>(), "n": s.n, "t": num(s.t), "flash": s.flash,
        "alpha": num(s.alpha), "color": s.color, "edge": s.edge, "court": s.court, "style": s.style,
        "since": num(s.since), "span": num(s.span), "after": num(s.after), "runS": s.run_s, "pool": s.pool,
    })
}
fn shapes(v: Vec<TelegraphShape>) -> Value {
    v.iter().map(shape).collect()
}

#[test]
fn k_sd() {
    check("k_sd.json", 500, |name, a| match name {
        "telegraph" => {
            let atk: Option<SdAtk> = serde_json::from_value(a[0].clone()).unwrap();
            shapes(sd_telegraph_shapes(atk.as_ref(), f(&a[1]), f(&a[2]), f(&a[3])))
        }
        "pools" => {
            let pools: Vec<SdBrassPool> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| SdBrassPool {
                    x: f(&p["x"]),
                    z: f(&p["z"]),
                    r: f(&p["r"]),
                    from: f(&p["from"]),
                    until: f(&p["until"]),
                    pct: f(&p["pct"]),
                    base: f(&p["base"]),
                    el: p["el"].as_str().map(str::to_string),
                })
                .collect();
            shapes(sd_pool_shapes(&pools, f(&a[1])))
        }
        "ground" => {
            let p = &a[3];
            // the peril's name is one of the blows' ('static in sd_peril_at's answer)
            let name: &'static str = Box::leak(p["name"].as_str().unwrap_or("").to_string().into_boxed_str());
            let peril = (!p.is_null()).then(|| Peril {
                name,
                t: f(&p["t"]),
                now: p["now"].as_bool().unwrap(),
                color: [f(&p["color"][0]), f(&p["color"][1]), f(&p["color"][2])],
                arrow: p["arrow"].as_f64(),
                way: None,
                jump: p["jump"].as_bool().unwrap(),
            });
            match sd_ground_model(a[0].as_bool().unwrap(), a[1].as_str(), f(&a[2]), peril.as_ref()) {
                None => Value::Null,
                Some(m) => json!({
                    "edge": num(m.edge),
                    "rgb": format!("{}, {}, {}", m.rgb[0], m.rgb[1], m.rgb[2]),
                    "warn": m.warn, "arrow": m.arrow.map(num), "blind": num(m.blind),
                }),
            }
        }
        _ => panic!("{name}"),
    });
}
