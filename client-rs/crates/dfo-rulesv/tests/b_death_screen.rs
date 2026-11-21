//! ui/deathScreen.js's sequence and keys against the JS (conformance/rulesv/b_death_screen.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesv::death_screen::*;

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn death_screen() {
    check("b_death_screen.json", 500, |name, a| match name {
        "fallCurve" => {
            let (drop, look) = fall_curve(f(&a[0]));
            json!({ "drop": num(drop), "look": num(look) })
        }
        "riseHint" => json!(rise_hint(a[0].as_str().unwrap_or(""))),
        "screen" => {
            let o = &a[0];
            let enhanced = o["enhanced"] == true;
            let mut now = 1_000_000.0;
            let mut s = DeathScreen::new(&DeathInit {
                eye_height: opt(&o["eye"]),
                capsule_height: opt(&o["capsule"]),
                hint: o["hint"].as_str().unwrap(),
                online: o["online"] == true,
                rises: o["rises"] == true,
                enhanced,
                penalty: o["penalty"] == true,
                casual: false,
                purse: f(&o["gold"]),
                race: Some((1.0, "male")),
                voices: true,
                wall_ms: now,
            });
            // the zone's death as wildDeath() keeps it: served clamped to the hold
            let wild = (!o["wild"].is_null()).then(|| f(&o["wild"]["served"]).clamp(0.0, WILD_DEATH_HOLD_S));
            let mut pitch = f(&a[1]);
            let mut steps = Vec::new();
            for op in a[2].as_array().unwrap() {
                let r = match op[0].as_str().unwrap() {
                    "tick" => {
                        now += f(&op[2]);
                        s.tick(f(&op[1]), now, wild)
                    }
                    "tilt" => {
                        s.tilt_view(&mut pitch);
                        Reset::default()
                    }
                    "enter" => s.confirm(wild),
                    _ => Reset { fired: false, pitch: s.restore_view() },
                };
                if let Some(p) = r.pitch {
                    pitch = p;
                }
                steps.push(json!({
                    "drop": num(s.drop()),
                    "fade": num(s.sequence.fade()),
                    "elapsed": num(s.sequence.elapsed),
                    "reset": s.sequence.reset,
                    "clock": num(s.clock),
                    "canRise": s.can_rise(wild),
                    "respawnIn": s.respawn_in(wild).map(num),
                    "hold": s.online.then(|| num(s.hold_seconds(wild))),
                    "hint": s.hint_line(wild),
                    "pitch": num(pitch),
                    "goldLoss": num(s.gold_loss_figure),
                }));
            }
            json!({ "enhanced": enhanced, "steps": steps })
        }
        other => panic!("unknown case {other}"),
    });
}
