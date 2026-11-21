//! src/scenes/huntHost.js createBodyStamps, bodiesHere and huntKind's rows and answered against the JS
//! (conformance/dfo-rulesq/e_hunt.mjs).
mod common;

use common::{check, f, mulberry32, num};
use dfo_arena::arena::ladder::enemy_display_name;
use dfo_rulesq::hunt_bodies::{bodies_here, hunt_rows, BodyStamps, HuntAnswers, PoolFoe, Pools, BODY_LIFT, BODY_REACH};
use dfo_trades::hunt::skin::{hunt_plan, Body, PlanInput};
use dfo_trades::hunt::trophies::trophy_line;
use serde_json::{json, Value};

#[test]
fn e_hunt() {
    check("e_hunt.json", 60, |name, args| {
        assert_eq!(name, "script");
        replay(args[0].as_u64().unwrap(), f(&args[1]), args[2].as_array().unwrap())
    });
}

fn replay(seed: u64, start: f64, ops: &[Value]) -> Value {
    let mut ids = mulberry32(seed as u32);
    let mut stamps = BodyStamps::new();
    let mut answers = [HuntAnswers::new(), HuntAnswers::new()];
    let mut now = start;
    let mut out = Vec::new();
    for op in ops {
        match op[0].as_str().unwrap() {
            "stamp" => {
                let mut fill = |b: &mut [u8; 6]| {
                    for x in b.iter_mut() {
                        *x = (ids() * 256.0).floor() as u8;
                    }
                };
                let s = stamps.stamp(op[1].as_u64().unwrap(), f(&op[2]), now, &mut fill);
                out.push(s.map_or(
                    Value::Null,
                    |s| json!({ "key": s.key, "foe": num(s.foe), "tier": num(s.tier), "hide": s.hide }),
                ));
            }
            "clock" => {
                now = f(&op[1]);
                out.push(Value::Null);
            }
            "here" => {
                let foes: Option<Vec<PoolFoe>> = op[3].as_array().map(|a| {
                    a.iter()
                        .map(|x| PoolFoe {
                            dead: x[0] == true,
                            corpse: x[1] == true,
                            entity: x[2].as_u64(),
                            at: x[3].as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]),
                            loot_key: x[4].as_str().map(str::to_string),
                        })
                        .collect()
                });
                let mut pools = Pools::default();
                match op[2].as_str().unwrap() {
                    "street" => pools.street = foes.as_deref(),
                    "dungeon" => pools.dungeon = foes.as_deref(),
                    _ => pools.interior = foes.as_deref(),
                }
                let bs = bodies_here(op[1].as_str().unwrap(), pools, &stamps, now);
                let mut row: Vec<Value> = bs
                    .iter()
                    .map(|b| {
                        json!([
                            b.stamp.key,
                            num(b.stamp.foe),
                            num(b.stamp.tier),
                            b.stamp.hide,
                            b.at,
                            BODY_LIFT,
                            BODY_REACH,
                            b.loot_key
                        ])
                    })
                    .collect();
                // each body's rows; the knife's plan is huntPlan (dfo-trades') at the script's rank, with nothing taken
                for b in &bs {
                    for open_loot in [false, true] {
                        let body = Body {
                            foe: b.stamp.foe as i64,
                            tier: b.stamp.tier as i64,
                            // the label shows only where the Stores are full, never in the script
                            hide_label: String::new(),
                            hide: b.stamp.hide.clone(),
                        };
                        let skin = hunt_plan(
                            &body,
                            &PlanInput { rank: 40.0, full_words: "Stores full", ..PlanInput::default() },
                        );
                        let name = enemy_display_name(b.stamp.foe as i64).unwrap_or("body");
                        let rows = hunt_rows(b, skin, open_loot, name);
                        let opened = rows.iter().find_map(|r| r.open.clone());
                        row.push(json!(rows
                            .iter()
                            .map(|r| json!([
                                r.id,
                                r.plan.verb,
                                r.plan.rest,
                                r.plan.ready,
                                r.plan.loot,
                                r.open.is_some()
                            ]))
                            .collect::<Vec<_>>()));
                        row.push(json!(opened));
                    }
                }
                out.push(Value::Array(row));
            }
            "start" => {
                // the knife starts wherever the script's world lets it (the JS answered true on every start)
                {
                    answers[1].started(op[1].as_str().unwrap(), f(&op[2]));
                }
                out.push(json!(true));
            }
            _ => {
                let k = op[1].as_u64().unwrap() as usize;
                let d = &op[2];
                let foe = answers[k].answered(d["node"].as_str(), d["trophy"] == true, d["material"].as_str(), k == 1);
                // the host's trophy door in the script takes an even foe
                let toasts: Vec<String> =
                    foe.filter(|f| f % 2.0 == 0.0).map(|f| trophy_line(f as i64)).into_iter().collect();
                out.push(json!(toasts));
            }
        }
    }
    Value::Array(out)
}
