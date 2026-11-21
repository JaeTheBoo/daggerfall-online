//! The roster's frames and the damage door, against the JS (conformance/dfo-rulesaa/d_roster.mjs): each case is a
//! street's whole script, run on one roster; the first op whose answer differs is the case's answer.
mod common;

use common::replay::{pool, shown, v3, Replay};
use common::{check, f, same};
use dfo_rulesaa::roster::{Blow, Frame, Target, Walk, Watch};
use dfo_rulesaa::spawn::{hunt_guard, spawn_city_guards, summon_defenders};
use serde_json::{json, Value};

fn run(w: &mut Watch, fov: f64, op: &Value) -> Value {
    let ev = op["trace"].as_array().unwrap();
    let mut host = Replay { ev, at: 0, fov };
    let (feet, fwd) = (v3(&op["feet"]), v3(&op["fwd"]));
    let people = || pool(&op["pool"]);
    let out = match op["kind"].as_str().unwrap() {
        "spawn" => {
            spawn_city_guards(w, &mut host, true, feet, fwd, &people(), None, None);
            Value::Null
        }
        "witness" => {
            if spawn_city_guards(w, &mut host, false, feet, fwd, &people(), None, None).is_some() {
                w.countdown_location = op["pixel"].as_str().map(String::from);
            }
            Value::Null
        }
        "summon" => {
            let threats: Vec<[f64; 3]> = op["threats"].as_array().unwrap().iter().map(v3).collect();
            summon_defenders(w, &mut host, Some(feet), fwd, &people(), &threats, None);
            Value::Null
        }
        "hunt" => {
            hunt_guard(w, &mut host, feet, fwd, f(&op["level"]));
            Value::Null
        }
        "set" => {
            let (s, g) = (&op["set"], &mut w.guards[f(&op["i"]) as usize]);
            g.leaving = s["leaving"] == true;
            g.fleeing = s["fleeing"] == true;
            g.flee_left = f(&s["fleeLeft"]);
            g.defender = s["defender"] == true;
            g.raid_bearer = s["bearer"] == true;
            g.hostile = s["hostile"] == true;
            g.ally = s["ally"] == true;
            g.feet = v3(&s["feet"]);
            g.target = match s["target"].as_str() {
                Some("player") => Target::Player,
                Some("foe") => Target::Foe { dead: false },
                Some("deadFoe") => Target::Foe { dead: true },
                _ => Target::None,
            };
            Value::Null
        }
        "frame" => {
            let crime = f(&op["crime"]) != 0.0;
            let st = w.begin_frame(&Frame {
                dt: f(&op["dt"]),
                crime,
                arrested: op["arrested"] == true,
                lycanthrope: false,
                surrender_shown: op["surrender"] == true,
                pixel: op["pixel"].as_str().map(String::from),
            });
            // the arrival begins inside the frame, before the watch is driven (the JS's first ring spot is then)
            if st.arrive {
                spawn_city_guards(w, &mut host, true, feet, [0.0, 0.0, 1.0], &[], None, None);
            }
            let yaw = op["viewYaw"].as_f64();
            for i in 0..w.guards.len() {
                if w.guards[i].dead || w.walk_off(i, feet, yaw) == Walk::Gone {
                    continue;
                }
                w.run_over(i);
            }
            w.prune();
            // FOE-SPACING pushes two watchmen apart as they step (dfo-actors `enemy::spacing`): their feet are the host's
            for (g, want) in w.guards.iter_mut().zip(op["after"].as_array().unwrap()) {
                g.feet = v3(&want["feet"]);
            }
            json!({ "surrender": op["surrender"] == true && !st.surrender_reset, "charged": if st.crime_clear { 0 } else { 3 },
                "slain": !st.crime_clear })
        }
        "door" => {
            let i = f(&op["i"]) as usize;
            let b = Blow {
                from_player: op["fromPlayer"] == true,
                peer: op["peer"] == true,
                raid_here: op["raid"] == true,
                hunter_mark: op["hunterMark"] == true,
            };
            let mut crime = f(&op["crime"]);
            let (mut hp, mut slain, mut killed_by, mut stripped, mut area) =
                (f(&op["hp0"]), false, Value::Null, false, 0);
            if let Some(s) = w.door(i, f(&op["dmg"]), b, crime != 0.0) {
                if let Some(t) = &s.turned {
                    if t.assault {
                        crime = 4.0;
                    }
                    area = usize::from(t.area_hostile);
                }
                if let Some(d) = s.damage {
                    hp -= d;
                    if hp <= 0.0 {
                        let death = w.fell(i, b);
                        if death.murder {
                            crime = 5.0;
                            slain = true;
                        }
                        killed_by = json!(["player", "peer", "other"][death.killed_by as usize]);
                        stripped = death.stripped && f(&op["items"]) > 0.0;
                    }
                }
            }
            json!({ "hp": hp, "crime": crime, "slain": slain, "killedBy": killed_by, "stripped": stripped, "area": area })
        }
        "frighten" => json!(w.frighten().len()),
        "dismiss" => json!(w.dismiss_defenders()),
        k => unreachable!("{k}"),
    };
    host.done();
    json!({ "out": out, "after": shown(w), "defenders": w.defender_count() })
}

#[test]
fn roster_matches_js() {
    check("d_roster.json", 25, |_, a| {
        let fov = f(&a[0]);
        let mut w = Watch::default();
        for (k, op) in a[1].as_array().unwrap().iter().enumerate() {
            let got = run(&mut w, fov, op);
            let want = json!({ "out": op.get("out").cloned().unwrap_or(Value::Null), "after": op["after"], "defenders": op["defenders"] });
            if !same(&got, &want) {
                return json!({ "op": k, "kind": op["kind"], "rust": got, "js": want });
            }
        }
        Value::Null
    });
}
