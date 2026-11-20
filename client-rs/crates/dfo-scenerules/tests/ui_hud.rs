//! The HUD's rules against the JS: conformance/fixtures/scenerules/ui_hud.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::ui::hud::hud_flicker::{player_condition, FlickerFrame, HudFlickerController};
use dfo_scenerules::ui::hud::hud_foe_target::{foe_bar_health, FoeMark, FoeTargetClock};
use dfo_scenerules::ui::hud::hud_renown::renown_hud_view;
use serde_json::{json, Value};

fn foe(id: u64) -> FoeMark {
    FoeMark {
        id,
        has_entity: id != 6,
        bout_chained: match id {
            4 => Some(false),
            5 => Some(true),
            _ => None,
        },
        dead: false,
        duel: id == 3,
    }
}

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn ui_hud_matches_js() {
    check("ui_hud.json", 35, |name, a| {
        match name {
        "playerCondition" => json!(player_condition(f(&a[0]), f(&a[1])).word()),
        "flicker" => {
            let mut rolls = a[0].as_array().unwrap().iter().map(f);
            let mut ctl = HudFlickerController::default();
            let mut roll = || rolls.next().expect("the Rust drew more rolls than the JS");
            let out = Value::Array(
                a[1].as_array()
                    .unwrap()
                    .iter()
                    .map(|fr| {
                        let frame = FlickerFrame {
                            health: f(&fr["health"]),
                            max_health: f(&fr["maxHealth"]),
                            health_lost: f(&fr["healthLost"]),
                            dt: f(&fr["dt"]),
                            enabled: fr["enabled"].as_bool().unwrap(),
                            fade_in_progress: fr["fadeInProgress"].as_bool().unwrap(),
                            parent_alpha: f(&fr["parentAlpha"]),
                        };
                        json!(ctl.next_cycle(frame, &mut roll).map(|c| c.map(num)))
                    })
                    .collect::<Vec<_>>(),
            );
            assert!(rolls.next().is_none(), "the JS drew rolls the Rust did not");
            out
        }
        "renownHudView" => json!(renown_hud_view(f(&a[0]), f(&a[1]), f(&a[2]))
            .map(|v| json!({ "level": num(v.level), "bar": v.bar, "frac": num(v.frac), "ghost": num(v.ghost), "text": v.text }))),
        "foeClock" => {
            let mut foes: Vec<FoeMark> = (1..=6).map(foe).collect();
            let mut clock = FoeTargetClock::default();
            let mut seen = Vec::new();
            for s in a[0].as_array().unwrap() {
                let (op, x) = (s[0].as_str().unwrap(), f(&s[1]));
                let i = (x as usize).wrapping_sub(1);
                match op {
                    "threat" => clock.mark_threat(&foes[i].clone()),
                    "struck" => clock.mark_struck(&foes[i].clone(), true),
                    "struckOther" => clock.mark_struck(&foes[i].clone(), false),
                    "tick" => clock.tick(x),
                    "die" => {
                        foes[i].dead = true;
                        if let Some(h) = clock.foe.as_mut().filter(|h| h.id == foes[i].id) {
                            h.dead = true;
                        }
                    }
                    _ => clock.clear(),
                }
                let held = clock.foe.as_ref().filter(|h| !h.dead);
                seen.push(json!([held.map(|h| h.id), held.map(|_| num(clock.fade()))]));
            }
            Value::Array(seen)
        }
        "foeBarHealth" => {
            json!(foe_bar_health(a[0].as_bool().unwrap(), opt(&a[1]), opt(&a[2]), opt(&a[3])).map(|(h, m)| [num(h), num(m)]))
        }
        _ => panic!("unknown case {name}"),
    }
    });
}
