//! src/systems/playerDeath.js: the cries and the death's sequence, against the JS.

mod common;
mod netkit;

use dfo_rulesd::systems::player_death::{
    death_camera_target, player_death_sound, race_gender_pain3_sound, PlayerDeathSequence,
};
use netkit::{b, f, st};
use serde_json::json;

#[test]
fn player_death() {
    common::check("sys_player_death.json", 100, |name, args| match name {
        "pain3" => json!(race_gender_pain3_sound(f(args, 0), st(args, 1))),
        "deathSound" => json!(player_death_sound(f(args, 0), st(args, 1), b(args, 2))),
        "cameraTarget" => common::num(death_camera_target(f(args, 0))),
        "sequence" => {
            let race = args[2].as_f64().map(|r| (r, st(args, 3)));
            let mut d = PlayerDeathSequence::new(f(args, 0), f(args, 1), race, b(args, 4));
            let mut resets = 0;
            let mut frames = Vec::new();
            for dt in args[5].as_array().unwrap() {
                if d.tick(common::f(dt)) {
                    resets += 1;
                }
                frames.push(json!([
                    common::num(d.current_camera_height),
                    common::num(d.elapsed),
                    d.reset,
                    common::num(d.drop()),
                    common::num(d.fade()),
                    resets
                ]));
            }
            json!({ "sound": d.death_sound, "frames": frames })
        }
        _ => panic!("unknown case {name}"),
    });
}
