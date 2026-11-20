//! Walk mode (`src/player/walkMode.js`): one binding turns DFU's slow walk on and off, and a Run press turns it off.
//! The hosts hand the motor `sneak: held(keys, 'Sneak') || walkModeOn()`, so the latch reaches the game server only
//! as the motor frame's sneak bit (`MoveKeys::sneak`, set by `Input::take_tick`); no message of its own goes out.

/// `WALK_MODE_ACTION`: the binding's action name.
pub const WALK_MODE_ACTION: &str = "WalkMode";

/// The flag (`_on`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WalkMode {
    pub on: bool,
}

impl WalkMode {
    /// One key press's actions (`bindWalkMode`'s keydown: no repeat, no window up). Answers the latch after it.
    pub fn press(&mut self, actions: &[&str]) -> bool {
        if actions.contains(&WALK_MODE_ACTION) {
            self.on = !self.on;
        } else if actions.contains(&"Run") && self.on {
            self.on = false;
        }
        self.on
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::{Intent, MoveKeys, WorldSource};
    use dfo_net::intent::NetWorld;
    use dfo_wire::gs::pure::encode_frame;
    use serde_json::Value;

    #[test]
    fn toggles_and_run_turns_it_off() {
        let mut w = WalkMode::default();
        assert!(!w.press(&["Run"]), "run with walk off changes nothing");
        assert!(w.press(&[WALK_MODE_ACTION]));
        assert!(!w.press(&["Run"]));
        w.press(&[WALK_MODE_ACTION]);
        assert!(!w.press(&[WALK_MODE_ACTION]));
    }

    /// conformance/walk.fixture.mjs: the JS's walkMode.js and encodeFrame against this latch, dfo-net's MoveKeys law
    /// and dfo-wire's encode_frame, frame by frame.
    #[test]
    fn the_walk_latch_sends_the_js_frames_sneak_bit() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/walk/walk.json");
        let fx: Value =
            serde_json::from_str(&std::fs::read_to_string(path).expect("node conformance/walk.fixture.mjs"))
                .expect("json");
        let (dt, pitch) = (fx["dt"].as_f64().unwrap(), fx["pitch"].as_f64().unwrap());
        let mut walk = WalkMode::default();
        let mut world = NetWorld::new();
        for (i, c) in fx["cases"].as_array().unwrap().iter().enumerate() {
            let names = |k: &str| c[k].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect::<Vec<_>>();
            let (press, held) = (names("press"), names("held"));
            if !press.is_empty() {
                walk.press(&press);
            }
            assert_eq!(walk.on, c["walk"].as_bool().unwrap(), "step {i}: the latch");
            let h = |a: &str| held.contains(&a);
            let keys = MoveKeys {
                forward: h("MoveForwards"),
                back: h("MoveBackwards"),
                left: h("MoveLeft"),
                right: h("MoveRight"),
                up: h("FloatUp"),
                down: h("FloatDown"),
                run: h("Run"),
                sneak: h("Sneak") || walk.on,
            };
            world.tick(dt, &[Intent::Move(keys)]);
            let frame = encode_frame(dt, &world.motor_input(), 0.25 * i as f64, pitch);
            let js: Vec<f64> = c["frame"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            assert_eq!(frame.to_vec(), js, "step {i}: the frame on the wire");
        }
    }
}
