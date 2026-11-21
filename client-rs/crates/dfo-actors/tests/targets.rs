//! Holds `dfo_actors::enemy::targets` to src/characters/enemy/enemyTargets.js: replays conformance/actors/targets.mjs.

mod common;
use common::*;
use dfo_actors::enemy::targets::*;

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| n(v))
}

fn v3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| [n(&v[0]), n(&v[1]), n(&v[2])])
}

fn s(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(x) => Some(x.to_string()),
        _ => None,
    }
}

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

fn bout(v: &Value) -> Option<Bout> {
    (!v.is_null()).then(|| Bout {
        id: s(&v["id"]).unwrap(),
        side: n(&v["side"]),
        out: b(&v["out"]),
        hold: b(&v["hold"]),
    })
}

fn entity(v: &Value) -> Option<TeamEntity> {
    (!v.is_null()).then(|| TeamEntity {
        team: s(&v["team"]),
        mobile_team: s(&v["mobileTeam"]),
        suppress_infighting: b(&v["suppressInfighting"]),
        camp_id: s(&v["campId"]),
        is_class: b(&v["isClass"]),
        spells: v["spells"].as_u64().unwrap_or(0) as usize,
        bout: bout(&v["bout"]),
    })
}

fn foe_ai(v: &Value) -> FoeAi {
    FoeAi {
        is_hostile: b(&v["isHostile"]),
        target: match v["target"].as_str().unwrap_or("nobody") {
            "player" => TargetOf::Player,
            "companion" => TargetOf::Companion,
            "chooser" => TargetOf::Chooser,
            "other" => TargetOf::Other,
            _ => TargetOf::Nobody,
        },
        feet: v3(&v["feet"]),
        height: opt(&v["height"]),
        centre_offset: opt(&v["centreOffset"]),
        would_be_spawned: b(&v["wouldBeSpawned"]),
    }
}

#[test]
fn target_chain_matches_js() {
    let mut picked = 0;
    for c in load("targets") {
        let (spec, sees, r) = (&c["a"][0], &c["a"][1], &c["r"]);
        let m = &spec["me"];
        let me = Chooser {
            entity: entity(&m["entity"]),
            ai: foe_ai(&m["ai"]),
            companion: b(&m["companion"]),
            is_quest_foe: b(&m["isQuestFoe"]),
            quest_attackable: b(&m["questAttackable"]),
            caster: b(&m["caster"]),
            ranged: b(&m["ranged"]),
            star_site: s(&m["starSite"]),
            star_turned: b(&m["starTurned"]),
            raid_key: s(&m["raidKey"]),
            raid_turned: b(&m["raidTurned"]),
        };
        let list: Vec<Candidate> = spec["list"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| match c["kind"].as_str().unwrap() {
                "local" => Candidate::new(Who::LocalPlayer),
                "self" => {
                    Candidate { is_self: true, ..Candidate::new(Who::Foe { entity: None, ai: FoeAi::default() }) }
                }
                "peer" => Candidate::new(Who::Peer {
                    feet: v3(&c["feet"]),
                    height: opt(&c["height"]),
                    bout: bout(&c["bout"]),
                }),
                _ => {
                    let f = &c["flags"];
                    Candidate {
                        yielded: b(&f["yielded"]),
                        executing: b(&f["executing"]),
                        sparing: b(&f["sparing"]),
                        leaving: b(&f["leaving"]),
                        civilian: b(&f["civilian"]),
                        star_ward: b(&f["starWard"]),
                        site: s(&f["site"]),
                        raid_goal: s(&f["raidGoal"]),
                        companion: b(&f["companion"]),
                        is_quest_foe: b(&f["isQuestFoe"]),
                        quest_attackable: b(&f["questAttackable"]),
                        ..Candidate::new(Who::Foe { entity: entity(&c["entity"]), ai: foe_ai(&c["ai"]) })
                    }
                }
            })
            .collect();
        let o = &spec["opts"];
        let opts = TargetOpts {
            no_target_mode: b(&o["noTargetMode"]),
            drop_local: b(&o["dropLocal"]),
            infighting: b(&o["infighting"]),
            player_height: n(&o["playerHeight"]),
            player_bout: bout(&o["playerBout"]),
        };
        let mut see =
            |i: usize, _: [f64; 3], _: f64, _: f64| sees[i].as_bool().expect("sight asked where the JS asked none");
        let got = get_targets(&me, &list, v3(&spec["playerFeet"]), &opts, &mut see);
        assert_eq!(got.target, r["target"].as_u64().map(|t| t as usize), "target {spec}");
        assert_eq!(got.in_sight, b(&r["inSight"]), "inSight {spec}");
        check("distance", got.distance, &r["distance"]);
        assert_eq!(got.saw_secondary, b(&r["sawSecondary"]), "sawSecondary {spec}");
        picked += got.target.is_some() as usize;
    }
    assert!(picked > 100);
}

#[test]
fn aims_match_js() {
    for c in load("aims") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "bout" => assert_eq!(bout_gate(bout(&a[0]).as_ref(), bout(&a[1]).as_ref()), r.as_bool(), "bout {a}"),
            "atk" => assert_eq!(bump_atk_count(n(&a[0]), b(&a[1])) as f64, n(r), "atk {a}"),
            "priority" => check("priority", target_priority(b(&a[0]), b(&a[1]), n(&a[2])), r),
            "team" => assert_eq!(static_team_of(n(&a[0]) as i64), r.as_str().unwrap(), "team {a}"),
            "teams" => assert_eq!(
                MOBILE_TEAMS.to_vec(),
                r.as_array().unwrap().iter().map(|t| t.as_str().unwrap()).collect::<Vec<_>>()
            ),
            "wire" => {
                let t = match a[0].as_str().unwrap() {
                    "local" => Recipient::LocalPlayer,
                    "peer" => Recipient::Peer("p9"),
                    "foe" => Recipient::Foe,
                    _ => Recipient::Nobody,
                };
                assert_eq!(wire_recipient(t), r.as_str().unwrap());
            }
            "aim" => {
                let (feet, h, co, yaw, aim) = (v3(&a[0]), opt(&a[1]), opt(&a[2]), opt(&a[3]), v3(&a[4]));
                let cmp = |what: &str, got: Option<[f64; 3]>, want: &Value| match got {
                    None => assert!(want.is_null(), "{what}: none, JS {want}"),
                    Some(g) => (0..3).for_each(|k| check(what, g[k], &want[k])),
                };
                let tp = enemy_transform_point(feet, h, co);
                cmp("transform", tp, &r["transform"]);
                cmp("foeAim", tp, &r["foeAim"]);
                cmp("origin", enemy_arrow_origin(feet, h, co, yaw), &r["origin"]);
                cmp("playerAim", player_aim_point(v3(&a[7]), n(&a[8])), &r["playerAim"]);
                cmp("arrow", arrow_aim_direction(tp, aim, b(&a[5]), b(&a[6])), &r["arrow"]);
                cmp("missile", feet.zip(aim).map(|(f, t)| missile_aim_direction(f, t)), &r["missile"]);
                cmp("same", feet.map(|f| missile_aim_direction(f, f)), &r["same"]);
            }
            _ => panic!("unknown case {f}"),
        }
    }
}
