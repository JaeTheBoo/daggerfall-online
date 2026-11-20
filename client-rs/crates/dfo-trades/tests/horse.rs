//! The horse group against the JS: horse care and wagon upkeep, the wagons' paint, seats, riders, watch and mend, the
//! horse's look, the mod's law, the follow and hitch steering, the cart's grounding, the trailing pose and the wire.
#![allow(clippy::float_cmp)]

mod common;

use dfo_trades::horse::cart::{
    box_triangles, solve_two_wheel_pose, usable_bounds, DeployedWagonVisual, StationaryHorseVisual, WheelParts,
    CAPSULE_BOX_SKIN,
};
use dfo_trades::horse::follow::{self as fol, Bogie, FollowVisual, HorseFollowController, Phys, WagonPose};
use dfo_trades::horse::law::{self, Hit, V3};
use dfo_trades::horse::pose_cache::{DeploymentPose, TrailingPoseCache};
use dfo_trades::horse::{coats, quat, wire};
use dfo_trades::upkeep::runtime::{
    horse_where_of, horses_born, ActOpts, Doors, Frame, ListId, Out, StableView, Upkeep,
};
use dfo_trades::upkeep::{self, steed, HorseCareRules};
use dfo_trades::wagon::riders::{PeerRide, RiderDeps, WagonRiders};
use dfo_trades::wagon::seats::{self, RideBook, Seat};
use dfo_trades::wagon::{looks, mend, warden};
use serde::Serialize;
use serde_json::{json, Value};

// ---- the fixture's numbers and equality ----

fn tagged(v: &Value) -> Option<f64> {
    match v.as_str()?.strip_prefix("#num:")? {
        "NaN" => Some(f64::NAN),
        "Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        "-0" => Some(-0.0),
        _ => None,
    }
}
fn f(v: &Value) -> f64 {
    tagged(v).or_else(|| v.as_f64()).unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> V3 {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn opt3(v: &Value) -> Option<V3> {
    (!v.is_null()).then(|| v3(v))
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn j<T: Serialize>(x: T) -> Value {
    serde_json::to_value(x).unwrap()
}
/// JSON equality, numbers as numbers (tagged ones by value, -0 apart from 0); a Rust NaN or infinity serde wrote as
/// null matches the JS's tag.
fn same(a: &Value, b: &Value) -> bool {
    let n = |v: &Value| v.as_f64().or_else(|| tagged(v));
    match (n(a), n(b)) {
        (Some(x), Some(y)) => {
            return (x == y && x.is_sign_negative() == y.is_sign_negative()) || (x.is_nan() && y.is_nan())
        }
        (None, Some(y)) if a.is_null() && !y.is_finite() => return true,
        (Some(x), None) if b.is_null() && !x.is_finite() => return true,
        _ => {}
    }
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}
/// Every `[name, args, answer]` of a file through `run`; fails listing the first differences.
fn check(file: &str, min: usize, mut run: impl FnMut(&str, &[Value]) -> Value) -> usize {
    let all = common::fixture("horse", file);
    let all = all.as_array().unwrap();
    let mut failed = Vec::new();
    for c in all {
        let (name, args, want) = (s(&c[0]), c[1].as_array().unwrap(), &c[2]);
        let got = run(name, args);
        if !same(&got, want) && failed.len() < 20 {
            failed.push(format!("{name}({})\n  js:   {want}\n  rust: {got}", Value::Array(args.to_vec())));
        }
    }
    assert!(failed.is_empty(), "{file}: cases differ:\n{}", failed.join("\n"));
    assert!(all.len() >= min, "{file} shrank: {} cases", all.len());
    all.len()
}
fn eq(what: &str, want: &Value, got: &Value) {
    assert!(same(got, want), "{what}\n  js:   {want}\n  rust: {got}");
}
fn rules(r: &Value) -> HorseCareRules {
    upkeep::horse_care_rules_for_tier(s(r)).unwrap_or(upkeep::HORSE_CARE_HARD)
}
fn items(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

// ---- upkeep and steed ----

#[test]
fn upkeep_tiers_and_items() {
    check("upkeep.json", 40, |name, a| match name {
        "tierOfStored" | "wagonTierOfStored" => upkeep::tier_of_stored(&a[0]).into(),
        "isStored" => upkeep::is_stored_tier(&a[0]).into(),
        "storedOfTier" => upkeep::stored_of_tier(s(&a[0])).unwrap_or(Value::Null),
        "horseRules" => j(upkeep::horse_care_rules_for_tier(s(&a[0]))),
        "wagonRulesId" => j(upkeep::wagon_upkeep_rules_for_tier(s(&a[0])).map(|r| r.id)),
        "newItem" => upkeep::new_upkeep_item(f(&a[0]), f(&a[1])),
        "isItem" => {
            json!([upkeep::is_oats_item(&a[0]), upkeep::is_wagon_kit_item(&a[0]), upkeep::is_dwarven_oil_item(&a[0])])
        }
        _ => panic!("{name}"),
    });
}

#[test]
fn steed_care() {
    check("steed.json", 220, |name, a| match name {
        "bornStats" => j(steed::born_stats(f(&a[0]))),
        "bond" => json!([steed::bond_tier(f(&a[0])), steed::bond_bonus(f(&a[0]))]),
        "hunger" => json!([steed::hunger_of(&a[0], f(&a[1])), steed::bond_at(&a[0], f(&a[1]))]),
        "stats" => j(steed::steed_stats(&a[0], f(&a[1]), &rules(&a[2]))),
        "value" => j(steed::steed_value(steed::born_stats(f(&a[0])).as_ref())),
        "speedScale" => j(steed::steed_speed_scale(f(&a[0]), &rules(&a[1]))),
        "draft" => j(steed::team_draft_scale(f(&a[0]), f(&a[1]), &rules(&a[2]))),
        "breathRun" => {
            let st = steed::born_stats(f(&a[0]));
            let mut b = steed::Breath::default();
            let r = rules(&a[2]);
            (0..120)
                .map(|i| {
                    b = steed::step_breath(b, st.as_ref(), s(&a[1]), i < 60, i % 3 == 0, 0.5, &r);
                    json!([b.spent, b.winded, steed::breath_share(&b, st.as_ref()), steed::can_gallop(&b, s(&a[1]))])
                })
                .collect()
        }
        "feed" | "feedAgain" => {
            let mut its = items(
                &json!([{ "templateIndex": 1710, "stackCount": 2 }, { "templateIndex": 94, "horseSeed": 9, "horseFed": 2000, "horseBond": 30 }, { "templateIndex": 532 }, { "templateIndex": 94, "horseSeed": 11 }]),
            );
            let mut stores = items(&json!([{ "templateIndex": 1710 }]));
            let r = rules(&a[3]);
            let from = (s(&a[2]) == "stores").then_some(&mut stores);
            let res = steed::feed_horse(&mut its, 1, s(&a[0]), f(&a[1]), "Bucephalus", from, None, &r);
            if name == "feed" {
                return json!({ "res": res, "items": its, "stores": stores });
            }
            let again: Vec<_> = (0..3)
                .map(|_| {
                    let h = its.iter().position(coats::is_horse_item).unwrap_or(0);
                    steed::feed_horse(&mut its, h, "oats", f(&a[1]), "Your horse", None, None, &r)
                })
                .collect();
            json!({ "again": again, "items": its })
        }
        "tend" => {
            let mut its = items(
                &json!([{ "templateIndex": 94, "horseSeed": 3, "horseFed": 200, "horseBond": 200 }, { "templateIndex": 1710, "stackCount": 3 }, { "templateIndex": 94, "horseSeed": 4 }, { "templateIndex": 1710 }]),
            );
            let mut stores = items(&json!([{ "templateIndex": 1710, "stackCount": 2 }]));
            let since = (!a[3].is_null()).then(|| f(&a[3]));
            let res = steed::tend_horses(&mut its, f(&a[2]), since, s(&a[0]), &mut stores, &rules(&a[1]));
            json!({ "res": res, "items": its, "stores": stores })
        }
        "ride" => {
            let mut its = items(
                &json!([{ "templateIndex": 94, "horseSeed": 1 }, { "templateIndex": 1710 }, { "templateIndex": 94, "horseSeed": 2 }, { "templateIndex": 94, "horseSeed": 3 }]),
            );
            let res = steed::choose_ridden_horse(&mut its, f(&a[0]) as usize);
            json!({ "res": res, "items": its })
        }
        _ => panic!("{name}"),
    });
}

#[test]
fn upkeep_runtime_scenarios() {
    let fx = common::fixture("horse", "runtime.json");
    let mut steps_run = 0;
    for sc in fx["scenarios"].as_array().unwrap() {
        let plan = &sc["plan"];
        let care = upkeep::horse_care_rules_for_tier(s(&plan["care"]));
        let wcare = upkeep::wagon_upkeep_rules_for_tier(s(&plan["wagon"]));
        let mut pack = items(&json!([
            { "templateIndex": 94, "horseSeed": 21, "horseFed": 300, "horseBond": 120, "horseCoat": 2 },
            { "templateIndex": 1710, "stackCount": 2 },
            { "templateIndex": 93, "wagonKind": "openWagon", "currentCondition": 900, "maxCondition": 1400, "uid": "0123456789abcdef" },
            { "templateIndex": 94 },
            { "templateIndex": 532 },
            { "templateIndex": 1711 }
        ]));
        let mut stores = items(&json!([{ "templateIndex": 1710, "stackCount": 3 }, { "templateIndex": 1711 }]));
        let mut u = Upkeep::new();
        for (k, st) in sc["steps"].as_array().unwrap().iter().enumerate() {
            let (step, want) = (&st["step"], &st["out"]);
            let rands: Vec<f64> = want["rands"].as_array().unwrap().iter().map(f).collect();
            let mut next = rands.iter().copied();
            let mut rand = move || next.next().unwrap_or(0.5);
            let mut bags = Vec::new();
            let mut out = Out::default();
            let at = format!("plan {plan} step {k} {step}");
            let (res, got) = {
                let mut d = Doors {
                    items: &mut pack,
                    now: f(&st["clock"]),
                    horse_care: care,
                    wagon_upkeep: wcare,
                    where_: s(&plan["where"]),
                    stores: &mut stores,
                    dragon_keep: None,
                    bags: &mut bags,
                    dragon_aloft: false,
                    rand: &mut rand,
                    out: &mut out,
                };
                let res = if let Some(act) = step.get("act") {
                    let o = &act[2];
                    let opts = ActOpts {
                        near: o.get("near").and_then(Value::as_bool).unwrap_or(true),
                        stabled: o.get("stabled").and_then(Value::as_bool).unwrap_or(false),
                        wagon_near: o.get("wagonNear").and_then(Value::as_bool).unwrap_or(true),
                        who: "Your horse".into(),
                        from: (o.get("from").and_then(Value::as_str) == Some("stores")).then_some(ListId::Stores),
                        piece: None,
                    };
                    Some(j(u.act(&mut d, s(&act[0]), f(&act[1]), &opts)))
                } else if let Some(days) = step.get("journey") {
                    Some(j(u.journey(&mut d, f(days)).map(|w| json!([w.before.key, w.after.key]))))
                } else if step.get("thrown").is_some() {
                    Some(j(u.thrown(&mut d).map(|w| json!([w.before.key, w.after.key]))))
                } else {
                    let fr = &step["frame"];
                    let b = |k: &str, dflt: bool| fr.get(k).and_then(Value::as_bool).unwrap_or(dflt);
                    let n = |k: &str| fr.get(k).map_or(0.0, f);
                    let frame = Frame {
                        mode: fr.get("mode").and_then(Value::as_str).unwrap_or("Foot").into(),
                        galloping: b("galloping", false),
                        moving: b("moving", false),
                        metres: n("metres"),
                        road: b("road", true),
                        load: n("load"),
                        wagon_goes: b("wagonGoes", false),
                    };
                    u.tick(&mut d, f(&step["dt"]), &frame);
                    None
                };
                let got = json!({
                    "rideScale": [u.ride_scale(&d, "Horse", 0.0), u.ride_scale(&d, "Cart", 0.6), u.ride_scale(&d, "Foot", 0.0)],
                    "gallop": [u.gallop_gate(&d, "Horse", None), u.gallop_gate(&d, "Horse", Some(false)), u.gallop_gate(&d, "Cart", Some(true))],
                    "walks": [u.ride_walks(&d, "Horse", true), u.ride_walks(&d, "Horse", false)],
                    "pays": u.rider_pays_gallop(&d, "Horse"),
                    "bar": u.bar(&d, "Horse"),
                    "mend": [u.mend_price(&d, false), u.mend_price(&d, true)],
                    "model": u.model(&d, true, "Dobbin"),
                    "saddle": [u.saddle(&d, "Horse"), u.saddle(&d, "Cart")],
                });
                (res, got)
            };
            if let Some(r) = res {
                let w = &want["res"];
                match (w.get("before"), r.as_array()) {
                    (Some(b), Some(keys)) => eq(&at, &json!([b["key"], w["after"]["key"]]), &json!(keys)),
                    _ if w.is_null() => eq(&at, w, &r),
                    _ => eq(&at, &json!([w["ok"], w["text"]]), &json!([r["ok"], r["text"]])),
                }
            }
            eq(&format!("{at} said"), &want["said"], &j(&out.said));
            eq(&format!("{at} pack"), &want["pack"], &Value::Array(pack.clone()));
            eq(&format!("{at} stores"), &want["stores"], &Value::Array(stores.clone()));
            for key in ["rideScale", "gallop", "walks", "pays", "bar", "mend", "model", "saddle"] {
                eq(&format!("{at} {key}"), &want[key], &got[key]);
            }
            steps_run += 1;
        }
    }
    assert!(steps_run >= 200, "{steps_run} steps");
    for c in fx["where"].as_array().unwrap() {
        let v = &c[0];
        let view = (!v.is_null()).then(|| StableView {
            persistence: v["persistence"].as_bool().unwrap_or(false),
            has_horse: v["hasHorse"].as_bool().unwrap_or(false),
            transport: v["transport"].as_str().unwrap_or("").into(),
            horse_mode: v.get("horseMode").and_then(Value::as_i64).unwrap_or(-1),
            wagon_mode: v.get("wagonMode").and_then(Value::as_i64).unwrap_or(-1),
            horse_stabled: v["horseStabled"].as_bool().unwrap_or(false),
            horse_name: String::new(),
        });
        eq("horseWhereOf", &c[1], &json!(horse_where_of(view.as_ref())));
    }
    for c in fx["born"].as_array().unwrap() {
        let its = items(&c[0]);
        eq("horsesBorn", &c[1], &json!(horses_born(&its)));
    }
}

// ---- coats and law ----

#[test]
fn coats_conform() {
    check("coats.json", 30, |name, a| match name {
        "look" => {
            let l = coats::read_horse_look(&a[0]);
            json!({ "l": l, "code": coats::horse_look_code(&l), "desc": coats::describe_horse_look(&l) })
        }
        "code" => {
            let c = &a[0];
            let code = if let Some(x) = tagged(c) { json!(x) } else { c.clone() };
            json!({
                "of": coats::horse_look_of_code(code.as_f64().unwrap_or(f64::NAN)),
                "wire": coats::wire_horse_look(&code),
                "mounts": coats::HORSE_MOUNTS.iter().map(|m| coats::with_mount_look(&code, Some(m))).collect::<Vec<_>>(),
                "bad": coats::with_mount_look(&code, Some("nope")),
            })
        }
        "stranger" => j(coats::stranger_horse_look(s(&a[0]))),
        "birth" => {
            let mut its = items(&a[0]);
            let mut rolls = a[1].as_array().unwrap().iter().map(f);
            let n = coats::birth_horses(&mut its, &mut || rolls.next().unwrap_or(0.5));
            assert!(rolls.next().is_none(), "every roll used");
            json!({ "n": n, "items": its })
        }
        "restyle" => j(coats::restyled_horse(&a[0], s(&a[1]), &a[2])),
        "restyleRidden" => {
            let mut its =
                items(&json!([{ "templateIndex": 1 }, { "templateIndex": 94, "horseSeed": 12, "horseCoat": 1 }]));
            let (ok, text) = coats::restyle_ridden_horse(&mut its, s(&a[0]), &a[1]);
            json!({ "res": { "ok": ok, "text": text }, "items": its })
        }
        "ridden" => j(coats::ridden_horse_look(&items(&a[0]))),
        _ => panic!("{name}"),
    });
}

fn save_value(d: &law::SaveData) -> Value {
    j(d)
}

#[test]
fn law_conforms() {
    check("law.json", 250, |name, a| match name {
        "save" => law::normalize_save_data((!a[0].is_null()).then_some(&a[0]), f(&a[1]))
            .map_or(Value::Null, |d| save_value(&d)),
        "name" => {
            let n = &a[0];
            json!([
                law::normalize_horse_name(n),
                law::horse_target_label(n),
                law::format_horse_subject(n, true),
                law::format_horse_subject(n, false),
                law::format_horse_and_wagon_subject(n, true),
                law::format_horse_and_wagon_subject(n, false)
            ])
        }
        "nameInput" => law::resolve_horse_name_input(&a[0], &a[1]).into(),
        "persist" => {
            let (m, c, h) = (s(&a[0]), a[1] == true, a[2] == true);
            json!([
                j(law::resolve_persistence_disabled_state(m, c, h)),
                j(law::resolve_persistence_enabled_state(m, c, h))
            ])
        }
        "quick" => law::resolve_quick_mount_mode(f(&a[0]) as i64, a[1] == true, a[2] == true).into(),
        "activation" => {
            let (wm, hm, own) = (f(&a[0]) as i64, f(&a[1]) as i64, a[2] == true);
            json!([law::resolve_horse_activation(wm, hm, own, false), law::resolve_horse_activation(wm, hm, own, true)])
        }
        "rows" => j(law::hcc_action_rows(s(&a[0]), f(&a[1]) as i64, f(&a[2]) as i64, a[3] == true)),
        "frames" => {
            let (p, r) = (v3(&a[0]), f(&a[1]));
            json!([
                law::scene_to_world(p, [1.0, 0.0, 2.0], 1000.0, -2000.0, r),
                law::world_to_scene(p[0], p[2], 1000.0, -2000.0, [1.0, 0.0, 2.0], r),
                law::apply_local_offset_to_world(p[0], p[2], [0.6, 0.0, 0.8], 1.5, -2.0, r)
            ])
        }
        "cast" => j(law::cast_world_coordinate(f(&a[0]))),
        "angle" => {
            let (x, y) = (v3(&a[0]), v3(&a[1]));
            json!([
                law::angle_between(x, y),
                law::horizontal_forward(x),
                law::horizontal_right(x),
                law::normalize_heading(x)
            ])
        }
        "ground" => {
            let hits: Vec<Hit> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| Hit { point: v3(&h["point"]), distance: f(&h["distance"]), normal: None })
                .collect();
            law::pick_ground(&hits, f(&a[1]))
                .map_or(Value::Null, |h| json!({ "point": h.point, "distance": h.distance }))
        }
        _ => panic!("{name}"),
    });
}

// ---- follow, quat and the fake world ----

#[test]
fn follow_and_quat_conform() {
    let bogie = Bogie { wheelbase: 2.4, steer_limit: 35.0 };
    check("follow.json", 60, |name, a| match name {
        "speed" => j(fol::calculate_follow_speed(f(&a[0]), f(&a[1]), a[2] == true, f(&a[3]))),
        "observed" => j(fol::observed_player_speed(v3(&a[0]), v3(&a[1]), f(&a[2]), a[3] == true)),
        "accel" => j(fol::accelerated_follow_speed(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "jump" => j(fol::hitch_jump_reach(f(&a[0]))),
        "yaw" => json!([fol::yaw_between(v3(&a[0]), v3(&a[1])), fol::yawed(v3(&a[0]), 37.5)]),
        "hitchAxle" => {
            let (axle, dir) = fol::hitch_axle(v3(&a[0]), v3(&a[1]), f(&a[2]), v3(&a[3]));
            json!({ "axle": axle, "dir": dir })
        }
        "bogieAxle" => {
            let t = fol::bogie_axle(v3(&a[0]), opt3(&a[1]), v3(&a[2]), 7.1, &bogie, [0.0, 0.0, 1.0]);
            json!({ "axle": t.axle, "kingpin": t.kingpin, "dir": t.dir, "steer": t.steer })
        }
        "steerToward" => j(fol::steer_toward(v3(&a[0]), [0.0, 0.0, 1.0], v3(&a[1]), &bogie)),
        "clampSteer" => j(fol::clamp_steer(f(&a[0]), f(&a[1]))),
        "quat" => {
            let q = quat::look_rotation(v3(&a[0]), v3(&a[1]));
            let slerp: Vec<_> = [0.0, 0.25, 0.5, 1.0, 2.0].iter().map(|&t| quat::slerp(quat::IDENTITY, q, t)).collect();
            json!({ "q": q, "fwd": quat::forward(q), "rot": quat::rotate(q, [1.0, 2.0, 3.0]), "slerp": slerp })
        }
        _ => panic!("{name}"),
    });
}

/// The fixture's world: a plane y = 0.1x - 0.05z, a roof at 5 over [20, 30] squared, a post at (12, 12).
struct World {
    clock: f64,
    threats: Vec<V3>,
    n: V3,
}
impl World {
    fn new() -> Self {
        let n = [-0.1_f64, 1.0, 0.05];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        World { clock: 0.0, threats: Vec::new(), n: [n[0] / l, n[1] / l, n[2] / l] }
    }
}
impl Phys for World {
    fn now(&self) -> f64 {
        self.clock
    }
    fn raycast_all(&mut self, o: V3, _dir: V3, max: f64) -> Vec<Hit> {
        let mut hits = Vec::new();
        let g = 0.1 * o[0] - 0.05 * o[2];
        if o[1] - g >= 0.0 && o[1] - g <= max {
            hits.push(Hit { point: [o[0], g, o[2]], distance: o[1] - g, normal: Some(self.n) });
        }
        if (20.0..=30.0).contains(&o[0]) && (20.0..=30.0).contains(&o[2]) && o[1] - 5.0 >= 0.0 && o[1] - 5.0 <= max {
            hits.push(Hit { point: [o[0], 5.0, o[2]], distance: o[1] - 5.0, normal: Some([0.0, 1.0, 0.0]) });
        }
        hits
    }
    fn sphere_cast_clear(&mut self, o: V3, r: f64, dir: V3, dist: f64) -> bool {
        let (cx, cz) = (12.0 - o[0], 12.0 - o[2]);
        let t = 0.0_f64.max(dist.min(cx * dir[0] + cz * dir[2]));
        let (dx, dz) = (o[0] + dir[0] * t - 12.0, o[2] + dir[2] * t - 12.0);
        dx * dx + dz * dz > (2.0 + r) * (2.0 + r)
    }
    fn threats(&mut self) -> Vec<V3> {
        self.threats.clone()
    }
}
fn pose_value(w: &WagonPose) -> Value {
    json!({
        "position": w.position, "rotation": w.rotation, "active": w.active,
        "lastValidPosition": w.last_valid_position, "lastValidRotation": w.last_valid_rotation,
        "hasLastValid": w.has_last_valid,
    })
}
fn pose_of_js(w: &Value) -> Value {
    json!({
        "position": w["position"], "rotation": w["rotation"], "active": w["active"],
        "lastValidPosition": w["lastValidPosition"], "lastValidRotation": w["lastValidRotation"],
        "hasLastValid": w["hasLastValid"],
    })
}

#[test]
fn follow_controller_and_poses_over_the_world() {
    let fx = common::fixture("horse", "world.json");
    for run in fx["runs"].as_array().unwrap() {
        let (avoid, accel) = (run["avoid"] == true, run["accel"] == true);
        let mut phys = World::new();
        let mut visual = StationaryHorseVisual::new([0.0, 0.0, -3.0], [0.0, 0.0, 1.0], None, &mut phys, 0.0);
        let mut c = HorseFollowController::new();
        c.begin(&mut phys, visual.position, visual.forward, [0.0; 3], [0.0, 0.0, 1.0]);
        for (i, fr) in run["frames"].as_array().unwrap().iter().enumerate() {
            phys.clock = f(&fr["t"]);
            phys.threats = fr["th"].as_array().unwrap().iter().map(v3).collect();
            let ok = c.tick(
                &mut phys,
                Some((v3(&fr["player"]), v3(&fr["fwd"]))),
                Some(&mut visual as &mut dyn FollowVisual),
                3.0,
                avoid,
                accel,
                0.05,
            );
            let got = json!({
                "ok": ok, "pos": c.position, "heading": c.heading, "evading": c.combat_evading,
                "speed": c.actual_horizontal_speed, "recovered": c.recovered_this_tick,
                "visual": { "position": visual.position, "forward": visual.forward, "grounded": visual.grounded, "active": visual.active, "speed": visual.motion_speed },
            });
            let want = json!({
                "ok": fr["ok"], "pos": fr["pos"], "heading": fr["heading"], "evading": fr["evading"],
                "speed": fr["speed"], "recovered": fr["recovered"], "visual": fr["visual"],
            });
            eq(&format!("follow avoid={avoid} frame {i}"), &want, &got);
        }
    }
    for h in fx["hitched"].as_array().unwrap() {
        let bogie = (!h["bogie"].is_null())
            .then(|| Bogie { wheelbase: f(&h["bogie"]["wheelbase"]), steer_limit: f(&h["bogie"]["steerLimit"]) });
        let mut phys = World::new();
        let mut w = WagonPose::default();
        for (i, fr) in h["frames"].as_array().unwrap().iter().enumerate() {
            let seed_fwd = (i == 0).then_some([0.0, 0.0, 1.0]);
            w = fol::hitched_pose_step(
                &mut phys,
                &w,
                v3(&fr["hitch"]),
                v3(&fr["hf"]),
                7.1,
                1.0 / 30.0,
                opt3(&fr["seed"]),
                bogie.as_ref(),
                seed_fwd,
            );
            let js = &fr["w"];
            let mut want = pose_of_js(js);
            let mut got = pose_value(&w);
            for (k, v) in
                [("steer", json!(w.steer)), ("hitch", json!(w.hitch)), ("axle", json!(w.axle)), ("up", json!(w.up))]
            {
                want[k] = js.get(k).cloned().unwrap_or(Value::Null);
                got[k] = v;
            }
            eq(&format!("hitched bogie={} frame {i}", h["bogie"]), &want, &got);
        }
    }
    {
        let mut phys = World::new();
        let mut w = WagonPose::default();
        for (i, fr) in fx["grounded"].as_array().unwrap().iter().enumerate() {
            w = fol::grounded_pose_step(&mut phys, &w, v3(&fr["pp"]), v3(&fr["pf"]), 1.0 / 30.0);
            eq(&format!("grounded {i}"), &pose_of_js(&fr["w"]), &pose_value(&w));
        }
    }
    let parts =
        WheelParts { wheel_left_pivot: [-0.8, 0.5, 0.0], wheel_right_pivot: [0.8, 0.5, 0.0], wheel_radius: 0.5 };
    let pose = |p: Option<(V3, V3)>| {
        p.map_or(Value::Null, |(position, forward)| json!({ "position": position, "forward": forward }))
    };
    let mut phys = World::new();
    for v in fx["visuals"].as_array().unwrap() {
        let (pos, fwd) = (v3(&v["pos"]), v3(&v["fwd"]));
        let up = [pos[0], pos[1] + 60.0, pos[2]];
        let got = if v["kind"] == "wagon" {
            let mut w = DeployedWagonVisual::new(parts, pos, fwd, 300.0, 1000.0, &mut phys, 0.0);
            let before = json!({ "position": w.position, "rotation": w.rotation, "grounded": w.grounded, "tier": w.cargo_tier, "next": w.next_ground_retry_time, "pose": pose(w.try_get_grounded_pose()) });
            w.tick(&mut phys, up, fwd, 950.0, 1000.0, 0.5);
            let mid = json!({ "position": w.position, "grounded": w.grounded, "tier": w.cargo_tier });
            w.tick(&mut phys, up, fwd, 950.0, 1000.0, 1.5);
            json!({ "before": before, "mid": mid, "after": { "position": w.position, "rotation": w.rotation, "grounded": w.grounded, "pose": pose(w.try_get_grounded_pose()) } })
        } else {
            let mut h = StationaryHorseVisual::new(pos, fwd, None, &mut phys, 0.0);
            let before = json!({ "position": h.position, "grounded": h.grounded, "active": h.active, "pose": pose(h.try_get_grounded_pose()) });
            h.tick(&mut phys, [pos[0] + 0.001, pos[1], pos[2]], fwd, None, 0.2);
            let mid = json!({ "position": h.position, "grounded": h.grounded });
            h.tick(&mut phys, [pos[0], pos[1] + 70.0, pos[2]], fwd, Some("owner".into()), 2.0);
            json!({ "before": before, "mid": mid, "after": { "position": h.position, "grounded": h.grounded, "active": h.active, "pose": pose(h.try_get_grounded_pose()) } })
        };
        let want = json!({ "before": v["before"], "mid": v["mid"], "after": v["after"] });
        eq(&format!("visual {} {}", v["kind"], v["pos"]), &want, &got);
    }
    for c in fx["solves"].as_array().unwrap() {
        let a = &c[0];
        let got = solve_two_wheel_pose(v3(&a[0]), v3(&a[1]), v3(&a[2]), [0.0, 0.5, 0.0], 0.5)
            .map_or(Value::Null, |(position, rotation)| json!({ "position": position, "rotation": rotation }));
        eq("solveTwoWheelPose", &c[1], &got);
    }
}

// ---- box, pose cache, wire ----

#[test]
fn wire_box_and_pose_cache_conform() {
    check("wire.json", 40, |name, a| match name {
        "box" => {
            let (lo, hi) = usable_bounds(v3(&a[0]), v3(&a[1]));
            let (p, i) = box_triangles(lo, hi);
            json!({ "b": { "min": lo, "max": hi }, "positions": p.iter().map(|&x| f64::from(x)).collect::<Vec<_>>(), "indices": i.to_vec() })
        }
        "skin" => j(CAPSULE_BOX_SKIN),
        "poseCache" => {
            let mut pc = TrailingPoseCache::default();
            let behind = || DeploymentPose { wx: 990.0, wz: 1980.0, heading: [0.0, 0.0, 1.0] };
            let (mut seq, mut logs) = (Vec::new(), Vec::new());
            let mut dis = |pc: &TrailingPoseCache, now: f64| {
                let (p, w) = pc.dismount_pose(behind, [1000.0, 2000.0], 39.37, now);
                logs.extend(w);
                json!({ "wx": p.wx, "wz": p.wz, "heading": p.heading })
            };
            seq.push(dis(&pc, 0.0));
            pc.store([1500.0, 2500.0], [1.0, 0.0, 0.0], 0.0);
            seq.push(dis(&pc, 12.34));
            pc.store([1100.0, 2050.0], [0.0, 0.0, -1.0], 12.34);
            seq.push(dis(&pc, 12.34));
            pc.forget();
            let p = pc.capture_best_available_deployment_pose(behind);
            seq.push(json!({ "wx": p.wx, "wz": p.wz, "heading": p.heading }));
            json!({ "seq": seq, "logs": logs })
        }
        "wireRecord" => {
            let rec = wire::hcc_wire_record(&a[0], &|p| [p[0] * 39.37, p[1] * 39.37, p[2] * 39.37]);
            json!({ "rec": rec, "key": wire::hcc_record_key(rec.as_ref()) })
        }
        "validRecord" => j(wire::valid_hcc_record(&a[0])),
        "key" => wire::hcc_record_key(None).into(),
        "ease" => j(wire::ease_toward(opt3(&a[0]), v3(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
        "nameOnWire" => wire::hcc_horse_name_on_wire(&a[0]).into(),
        _ => panic!("{name}"),
    });
}

// ---- the wagons ----

fn seat_of(v: &Value) -> Seat {
    Seat { feet: v3(&v["feet"]), yaw: f(&v["yaw"]) }
}
fn word_value(w: Option<seats::RideWord>) -> Value {
    match w {
        None => Value::Null,
        Some(seats::RideWord::Ask(o)) => json!({ "ask": o }),
        Some(seats::RideWord::Seated(o, k)) => json!({ "seated": o, "seat": k }),
    }
}
fn usizes(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| f(x) as usize).collect()
}

#[test]
fn wagons_conform() {
    let grid = |gx: i64, gy: i64| {
        if (gx + gy) % 3 == 0 {
            15.0
        } else if gx % 2 != 0 {
            1.0
        } else {
            0.0
        }
    };
    let stamp_of = |v: &Value| warden::valid_warden_stamp(v);
    check("wagon.json", 170, |name, a| match name {
        "look" => {
            let r = looks::read_wagon_look(&a[0]);
            json!({ "r": r, "code": looks::wagon_look_code(&r), "built": looks::is_built_look(&r), "rows": looks::caravan_paint_rows(&a[0]) })
        }
        "lookOfCode" => j(looks::wagon_look_of_code(f(&a[0]))),
        "outside" => {
            let k = a[0].as_str();
            json!([looks::outside_looks_of(k), looks::outside_look_name(k, 2.0), looks::outside_look_name(k, 9.0)])
        }
        "inside" => json!([looks::inside_look_name(s(&a[0]), 3.0), looks::inside_look_name(s(&a[0]), -1.0)]),
        "painted" => j(looks::painted_wagon(&a[0], s(&a[1]), f(&a[2]))),
        "paintDriven" => {
            let mut its = items(&a[0]);
            let (ok, text) = looks::paint_driven_wagon(&mut its, s(&a[1]), f(&a[2]));
            json!({ "res": { "ok": ok, "text": text }, "items": its, "row": looks::outside_paint_row(&its) })
        }
        "getDown" => j(seats::get_down_point(&seat_of(&a[0]))),
        "peerId" => seats::valid_peer_id(&a[0]).into(),
        "rideWord" => word_value(seats::valid_ride_word(&a[0])),
        "rideWordOut" => {
            if a[0].is_null() {
                Value::Null
            } else {
                seats::ride_word(s(&a[0]["owner"]), a[0]["seat"].as_f64().map(|x| x as usize))
            }
        }
        "passengers" => {
            let raw = (a[0] != "#undef").then_some(&a[0]);
            j(seats::valid_passengers(raw))
        }
        "freeSeat" => j(seats::free_wagon_seat(f(&a[0]) as usize, &usizes(&a[1])).map_or(-1, |k| k as i64)),
        "companions" => j(seats::companion_seats(f(&a[0]) as usize, &usizes(&a[1]), f(&a[2]) as usize, a[3] == true)
            .into_iter()
            .map(|k| k.map_or(-1, |k| k as i64))
            .collect::<Vec<_>>()),
        "book" => {
            let mut b = RideBook::default();
            let fx = common::fixture("horse", "wagon.json");
            let steps = fx.as_array().unwrap().iter().find(|c| c[0] == "book").unwrap()[2].clone();
            let mut out = Vec::new();
            for st in steps.as_array().unwrap() {
                let sc = &st["s"];
                let r =
                    match s(&sc[0]) {
                        "hear" => j(b
                            .hear(s(&sc[1]), seats::valid_ride_word(&sc[2]).as_ref(), Some("me"), f(&sc[3]))
                            .map(|h| match h {
                                seats::Heard::Asked => "asked",
                                seats::Heard::Left => "left",
                            })),
                        "accept" => b.accept(s(&sc[1]), f(&sc[2]) as usize).into(),
                        "decline" => {
                            b.decline(s(&sc[1]), f(&sc[2]));
                            Value::Null
                        }
                        "lapse" => j(b.lapse(f(&sc[1]))),
                        "fit" => {
                            b.fit(f(&sc[1]) as usize);
                            Value::Null
                        }
                        _ => {
                            b.drop_rider(s(&sc[1]));
                            Value::Null
                        }
                    };
                let asks: Vec<_> =
                    b.asks().into_iter().map(|(rider, at)| json!({ "rider": rider, "at": at })).collect();
                let seat_of = |r: &str| b.seat_of(r);
                out.push(json!({ "s": sc, "r": r, "asks": asks, "passengers": b.passengers(), "seatOf": [seat_of("r1"), seat_of("r2"), seat_of("r4")] }));
            }
            Value::Array(out)
        }
        "wardenTown" => warden::is_warden_town(f(&a[0])).into(),
        "horseWith" => {
            let p = |v: &Value| (!v.is_null()).then(|| [f(&v[0]), f(&v[1])]);
            warden::horse_thrown_with(p(&a[0]), p(&a[1])).into()
        }
        "thrownText" => warden::thrown_text(s(&a[0])).into(),
        "road" => {
            let p = |v: &Value| [f(&v[0]), f(&v[1])];
            j(warden::footprint_road_share(&grid, 32.0, 32.0, 1.6, p(&a[0]), p(&a[1]), p(&a[2])))
        }
        "landings" => j(warden::landings_of([0.0, 0.0, 100.0, 100.0], [f(&a[1][0]), f(&a[1][1])], f(&a[2]))),
        "stray" => j(warden::stray_of([f(&a[0][0]), f(&a[0][1])])),
        "stamp" => {
            let p = |v: &Value| (v.is_array()).then(|| [f(&v[0]), f(&v[1])]);
            let tw = (!a[2].is_null()).then(|| f(&a[2]));
            j(warden::warden_stamp([f(&a[0][0]), f(&a[0][1])], f(&a[1]), tw, a[3] == true, p(&a[4])))
        }
        "validStamp" => {
            let st = stamp_of(&a[0]);
            match &st {
                None => json!({ "st": null, "word": null, "wordOther": null, "due": null }),
                Some(x) => json!({
                    "st": x,
                    "word": warden::warden_word_of(Some(x), [1.0, 2.0]),
                    "wordOther": warden::warden_word_of(Some(x), [1.0, 3.0]),
                    "due": [warden::offline_due(Some(x), [1.0, 2.0], 600004.0), warden::offline_due(Some(x), [1.0, 2.0], 600006.0)],
                }),
            }
        }
        "thrownRecord" => warden::thrown_record(&a[0]),
        "thrownTo" => {
            j(warden::thrown_to([f(&a[0][0]), f(&a[0][1])], [f(&a[1][0]), f(&a[1][1])], [f(&a[2][0]), f(&a[2][1])]))
        }
        "mendRule" => {
            let its = items(&json!([
                { "templateIndex": 93, "uid": "aaaaaaaaaaaaaaaa", "currentCondition": 1400, "maxCondition": 1400 },
                { "templateIndex": 93, "uid": "bbbbbbbbbbbbbbbb", "wagonKind": "caravan", "currentCondition": 300, "maxCondition": 1400 },
                { "templateIndex": 94, "uid": "cccccccccccccccc" }
            ]));
            let gold = f(&a[2]);
            match mend::wagon_mend_rule(&its, &a[0], f(&a[1]), gold, true) {
                Ok(pay) => json!({ "r": { "ok": true, "text": "" }, "gold": gold - pay }),
                Err(t) => json!({ "r": { "ok": false, "text": t }, "gold": gold }),
            }
        }
        _ => panic!("{name}"),
    });
}

#[test]
fn yard_mend_plans() {
    let w = json!({ "templateIndex": 93, "uid": "0123456789abcdef" });
    assert_eq!(mend::yard_mend(&w, 40.0, false), mend::YardMend::Local { price: 40.0 });
    assert_eq!(mend::yard_mend(&w, 40.0, true), mend::YardMend::Act { u: "0123456789abcdef".into(), g: 40.0 });
    assert_eq!(mend::yard_mend(&json!({ "uid": "XYZ" }), 40.0, true), mend::YardMend::Unheld);
    assert_eq!(mend::wagon_mend_rule(&[], &json!("x"), 1.0, 1.0, false), Err(mend::REFUSED_TEXT));
}

// ---- the riders ----

#[derive(Default)]
struct Room {
    clock: f64,
    rides: std::collections::HashMap<String, PeerRide>,
    seats: std::collections::HashMap<String, Seat>,
    traveling: bool,
    feet: V3,
    my_seats: usize,
    logs: Vec<Value>,
}
impl RiderDeps for Room {
    fn self_id(&self) -> Option<String> {
        Some("me".into())
    }
    fn name(&self, id: &str) -> String {
        if id == "anon" {
            String::new()
        } else {
            format!("N:{id}")
        }
    }
    fn now(&self) -> f64 {
        self.clock
    }
    fn say(&mut self, text: &str) {
        self.logs.push(json!(["say", text]));
    }
    fn changed(&mut self) {
        self.logs.push(json!(["changed"]));
    }
    fn peer_ride(&self, owner: &str) -> Option<PeerRide> {
        self.rides.get(owner).cloned()
    }
    fn peer_seat(&self, owner: &str, seat: usize) -> Option<Seat> {
        self.seats.get(&format!("{owner}:{seat}")).copied()
    }
    fn my_seat_count(&self) -> usize {
        self.my_seats
    }
    fn my_seat(&self, k: usize) -> Option<Seat> {
        Some(Seat { feet: [k as f64, 0.0, 0.0], yaw: 0.0 })
    }
    fn seat_drawn(&self, owner: &str, seat: usize) -> Option<(V3, f64)> {
        Some(if owner == "big" { ([seat as f64, 9.0, 9.0], 3.0) } else { ([0.0; 3], 1.0) })
    }
    fn pin(&mut self, feet: V3, yaw: f64) {
        self.logs.push(json!(["pin", feet, yaw]));
    }
    fn unpin(&mut self, at: Option<V3>) {
        self.logs.push(json!(["unpin", at]));
    }
    fn feet(&self) -> Option<V3> {
        Some(self.feet)
    }
    fn world(&self, p: V3) -> Option<V3> {
        Some([p[0] + 100.0, p[1], p[2] + 100.0])
    }
    fn jump_pressed(&mut self) -> bool {
        false
    }
    fn traveling(&self) -> bool {
        self.traveling
    }
    fn can_travel(&self) -> bool {
        true
    }
    fn travel(&mut self, to: [f64; 2], _owner: &str, owner_name: &str, _n: f64) {
        self.logs.push(json!(["travel", { "x": to[0], "y": to[1] }, owner_name]));
    }
    fn prompt_render(&mut self) {
        self.logs.push(json!(["render"]));
    }
    fn draw_at(&mut self, feet: Option<V3>, g: f64) {
        self.logs.push(json!(["drawAt", feet, g]));
    }
}

#[test]
fn riders_conform() {
    let fx = common::fixture("horse", "riders.json");
    let mut room = Room { my_seats: 4, ..Room::default() };
    let mut r = WagonRiders::new();
    let row = |rows: Vec<dfo_trades::wagon::riders::Row>| -> Value {
        rows.into_iter().map(|x| json!({ "id": x.id, "label": x.label })).collect()
    };
    for (i, st) in fx.as_array().unwrap().iter().enumerate() {
        let sc = &st["s"];
        room.logs.clear();
        let mut res = Value::Null;
        match s(&sc[0]) {
            "press" => res = r.press(&mut room, s(&sc[1]), s(&sc[2]), f(&sc[3])).into(),
            "ride" => {
                let v = &sc[2];
                if v.is_null() {
                    room.rides.remove(s(&sc[1]));
                } else {
                    let pass = seats::valid_passengers(Some(&v["passengers"])).unwrap_or_default();
                    let go = (!v["go"].is_null()).then(|| [f(&v["go"][0]), f(&v["go"][1]), f(&v["go"][2])]);
                    room.rides.insert(
                        s(&sc[1]).into(),
                        PeerRide {
                            model: v["model"].as_str().map(String::from),
                            passengers: pass,
                            declined: v["declined"].as_array().unwrap().iter().map(|x| s(x).to_string()).collect(),
                            go,
                            held: v["held"] == true,
                        },
                    );
                }
            }
            "seat" => {
                room.seats.insert(format!("{}:{}", s(&sc[1]), f(&sc[2])), seat_of(&sc[3]));
            }
            "frame" => r.frame(&mut room),
            "traveling" => room.traveling = sc[1] == true,
            "clock" => room.clock = f(&sc[1]),
            "feet" => room.feet = v3(&sc[1]),
            "hear" => r.hear(&mut room, s(&sc[1]), Some(&sc[2])),
            "accept" => r.accept(&mut room, s(&sc[1])),
            "decline" => r.decline(&mut room, s(&sc[1])),
            "announce" => res = r.announce(&room, [f(&sc[1]["x"]), f(&sc[1]["y"])]).into(),
            "sweep" => {
                let alive: Vec<String> = sc[1].as_array().unwrap().iter().map(|x| s(x).to_string()).collect();
                r.sweep(&mut room, &alive);
            }
            "mySeats" => room.my_seats = f(&sc[1]) as usize,
            "release" => res = r.release().into(),
            other => panic!("{other}"),
        }
        let got = json!({
            "res": res,
            "logs": room.logs,
            "word": r.word(),
            "seated": r.seated(),
            "seatedIn": r.seated_in().map(|(owner, seat)| json!({ "owner": owner, "seat": seat })),
            "passengers": r.passengers(),
            "go": r.go(),
            "declined": r.declined(),
            "asks": r.asks().into_iter().map(|(peer, at)| json!({ "peer": peer, "at": at })).collect::<Vec<_>>(),
            "acts": [row(r.acts("own", Some("openWagon"), false)), row(r.acts("big", Some("caravan"), false)), row(r.acts("own", Some("cart"), false)), row(r.acts("own", Some("openWagon"), true))],
            "riding": r.riding_with_me(),
            "companions": (0..4).map(|k| r.companion_seat(&room, k, true).map(|s| json!({ "feet": s.feet, "yaw": s.yaw }))).collect::<Vec<_>>(),
            "sits": r.sits_in(Some("me"), "r1", "", 0),
        });
        let mut want = st.clone();
        want.as_object_mut().unwrap().remove("s");
        eq(&format!("riders step {i} {sc}"), &want, &got);
    }
}

// ---- the runtime's own rules (closures inside the JS runtime, so checked here by hand) ----

#[test]
fn cart_rules_by_hand() {
    use dfo_trades::horse::cart::*;
    use dfo_trades::horse::law::{horse_mode, wagon_mode, SaveData};
    // the classic wagon keeps the mod's reaches; a longer one measures to its run
    assert_eq!(hitch_z(None), 3.1);
    assert_eq!(hitch_z(Some(-2.0)), 3.1);
    assert_eq!(deploy_setback(3.1), 2.5);
    assert_eq!(deploy_setback(7.7), 8.7);
    assert_eq!(hitch_setback(7.7), 7.7);
    assert_eq!(nearest_on_wagon(3.1, [0.0; 3], Some([0.0, 0.0, 1.0]), Some([0.0, 0.0, 9.0])), [0.0; 3]);
    assert_eq!(nearest_on_wagon(7.1, [0.0; 3], Some([0.0, 0.0, 2.0]), Some([1.0, 0.0, 9.0])), [0.0, 0.0, 7.1 - 3.1]);
    assert_eq!(nearest_on_wagon(7.1, [0.0; 3], Some([0.0, 0.0, 1.0]), Some([1.0, 0.0, -9.0])), [0.0; 3]);
    let (at, fwd) = pole_end(7.1, Some(2.4), 0.0, [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    assert_eq!((at, fwd), ([1.0, 0.0, 1.0], [0.0, 0.0, 1.0]));
    let (at, _) = pole_end(7.1, Some(2.4), 90.0, [0.0; 3], [0.0, 0.0, 1.0]);
    assert!((at[0] - 4.7).abs() < 1e-9 && (at[2] + 4.7).abs() < 1e-9, "{at:?}");
    // a capsule standing in the box, one beside it, one leaning on its face
    let m = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 10.0, 0.0, 10.0, 1.0];
    let b = ([-1.0, 0.0, -2.0], [1.0, 2.0, 2.0]);
    let c = |x: f64| Capsule { feet: [x, 0.0, 10.0], radius: None, height: None };
    assert!(one_in_box(&c(10.0), &m, b));
    assert!(!one_in_box(&c(13.0), &m, b));
    assert!(!one_in_box(&c(11.35), &m, b));
    assert!(capsule_in_box(None, &[c(13.0), c(10.5)], &m, b));
    // the watch's throw moves the parked wagon and the loose horse beside it
    let mut s = SaveData {
        mode: wagon_mode::DEPLOYED,
        world_x: 100.0,
        world_z: 200.0,
        horse_mode: horse_mode::LOOSE_STATIONARY,
        horse_world_x: 300.0,
        horse_world_z: 200.0,
        ..SaveData::default()
    };
    assert!(adopt_yeet(&mut s, true, [110.0, 190.0], [1110.0, 2190.0]));
    assert_eq!((s.world_x, s.world_z, s.horse_world_x, s.horse_world_z), (1100.0, 2200.0, 1300.0, 2200.0));
    assert!(!adopt_yeet(&mut s, true, [0.0, 0.0], [5.0, 5.0]));
    assert!(!adopt_yeet(&mut s, false, [1100.0, 2200.0], [5.0, 5.0]));
    let mut far = SaveData {
        mode: wagon_mode::DEPLOYED,
        horse_mode: horse_mode::LOOSE_STATIONARY,
        horse_world_x: 900.0,
        ..SaveData::default()
    };
    assert!(adopt_yeet(&mut far, true, [0.0, 0.0], [50.0, 0.0]));
    assert_eq!((far.world_x, far.horse_world_x), (50.0, 900.0));
    // a park drops a hitched horse's own pose
    let mut p = SaveData { horse_world_x: 9.0, horse_stabled: true, wagon_stabled: true, ..SaveData::default() };
    commit_deployment(&mut p, 5.0, 6.0, [3.0, 7.0, 4.0], horse_mode::HITCHED_TO_WAGON);
    assert_eq!(
        (p.mode, p.world_x, p.heading_x, p.heading_z, p.horse_world_x),
        (wagon_mode::DEPLOYED, 5.0, 0.6, 0.8, 0.0)
    );
    assert!(!p.horse_stabled && !p.wagon_stabled);
}

struct Town;
impl warden::WardenWorld for Town {
    fn town_at(&self, x: f64, _z: f64) -> warden::TownAt {
        if x < 0.0 {
            warden::TownAt::NotBuilt
        } else if x > 1000.0 {
            warden::TownAt::NoWatch
        } else {
            warden::TownAt::Town { town: 77.0, width: 20.0, height: 20.0, local: [x / 10.0, 5.0], origin: [0.0, 0.0] }
        }
    }
    fn weight_at(&self, _gx: i64, gy: i64) -> f64 {
        if gy < 5 {
            15.0
        } else {
            1.0
        }
    }
    fn to_scene(&self, w: [f64; 3]) -> [f64; 3] {
        [w[0] / 10.0, w[1], w[2] / 10.0]
    }
    fn to_wire(&self, s: [f64; 3]) -> [f64; 3] {
        [s[0] * 10.0, s[1], s[2] * 10.0]
    }
    fn map_pixel_of_wire(&self, x: f64, z: f64) -> [f64; 2] {
        [(x / 32768.0).floor(), (z / 32768.0).floor()]
    }
    fn cell_room_of_wire(&self, x: f64, _z: f64) -> String {
        format!("{}", (x / 100000.0).floor())
    }
}

#[test]
fn warden_book_by_hand() {
    use warden::{MyPark, WardenBook, Yeet};
    let park = MyPark { anchor: [50.0, 40.0], heading: [0.0, 1.0], bounds: Some([-1.0, 0.0, -1.0, 1.0, 2.0, 3.0]) };
    let s = WardenBook::stamp_at(&Town, &park, 1000.0).expect("a town under it");
    assert_eq!((s.tw, s.rd, s.at), (Some(77.0), true, 1000.0));
    assert!(s.ly.is_some());
    assert!(WardenBook::stamp_at(&Town, &MyPark { anchor: [-50.0, 0.0], ..park }, 0.0).is_none());
    let none = WardenBook::stamp_at(&Town, &MyPark { anchor: [20000.0, 0.0], ..park }, 5.0).unwrap();
    assert_eq!((none.tw, none.ly), (None, None));
    assert!(WardenBook::stamp_at(&Town, &MyPark { bounds: None, ..park }, 0.0).is_none());
    // offline, the road clock throws it once its ten minutes are up
    let mut b = WardenBook::default();
    assert!(b.tick(&Town, Some(&park), false, 1000.0).is_empty());
    assert!(b.tick(&Town, Some(&park), false, 600999.0).is_empty());
    assert_eq!(b.tick(&Town, Some(&park), false, 601000.0), vec![([50.0, 40.0], s.ly.unwrap())]);
    assert!(b.tick(&Town, Some(&park), true, 601000.0).is_empty(), "online the cell keeps the clock");
    // the cell's throws: mine kept once, another's refused
    let y = Yeet { at: 5.0, from: [1.0, 2.0], to: [3.0, 4.0] };
    assert!(b.on_park_yeet(y, Some("k1"), Some("k1")));
    assert!(!b.on_park_yeet(y, Some("k1"), Some("k1")));
    assert!(!b.on_park_yeet(Yeet { at: 6.0, ..y }, Some("k2"), Some("k1")));
    assert_eq!(b.tick(&Town, None, true, 0.0), vec![([1.0, 2.0], [3.0, 4.0])]);
    assert!(b.word([50.0, 40.0]).is_some());
    let saved = serde_json::to_value(b.get_save_data()).unwrap();
    let mut back = WardenBook::default();
    back.restore_save_data(&saved);
    assert_eq!(back.stamp, b.stamp);
}
