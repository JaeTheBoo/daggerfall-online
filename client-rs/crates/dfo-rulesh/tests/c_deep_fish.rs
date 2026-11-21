//! deepWatersFish.js createDeepWatersFish, deepWatersEncounters.js's spawners, pulse and guards, and passiveFish.js's
//! swim against the JS (conformance/dfo-rulesh/c_deep_fish.mjs): the Rust replays the JS world's taped calls and
//! rolls.
mod common;

use std::cell::RefCell;

use common::tape::{rolls_counted, v3, Tape};
use common::{check, f, num};
use dfo_rulesh::deep_fish::{
    clamp_max_live_fish, try_spawn_treasure_guards, DeepFish, DeepHost, DeepWorld, EnemySettings, FishSettings,
    GuardAsk,
};
use dfo_rulesh::fish_swim::{FishFrame, FishWorld};
use dfo_rulesh::transients::Transients;
use dfo_worldrules::fish::{species_of_template, Column, Species, WaterColumns};
use dfo_worldrules::underwater::enemies::View;
use serde_json::{json, Value};

fn n3(p: [f64; 3]) -> Value {
    json!([num(p[0]), num(p[1]), num(p[2])])
}

struct World<'a> {
    tape: &'a Tape,
    entry: RefCell<Option<String>>,
}

impl WaterColumns for World<'_> {
    fn column(&self, x: f64, z: f64) -> Option<Column> {
        let c = self.tape.call("column", json!([num(x), num(z)]));
        *self.entry.borrow_mut() = c["entry"].as_str().map(str::to_string);
        (!c.is_null()).then(|| Column {
            ocean_y: f(&c["oceanY"]),
            seafloor_y: f(&c["seafloorY"]),
            depth: f(&c["depth"]),
        })
    }
    fn rendered_seafloor_y(&self, _c: &Column, x: f64, z: f64) -> f64 {
        f(&self.tape.call("rendered", json!([num(x), num(z)])))
    }
}

impl FishWorld for World<'_> {
    fn raycast(&self, o: [f64; 3], d: [f64; 3], m: f64) -> Option<[f64; 3]> {
        let h = self.tape.call("raycast", json!([n3(o), n3(d), num(m)]));
        (!h.is_null()).then(|| v3(&h["normal"]))
    }
}

impl DeepWorld for World<'_> {
    type Entry = String;
    fn column_entry(&self, _x: f64, _z: f64) -> Option<String> {
        self.entry.borrow().clone()
    }
}

struct Host<'a>(&'a Tape);

impl Transients<u64> for Host<'_> {
    fn destroyed(&self, o: &u64) -> bool {
        self.0.call("destroyed", json!([o])).as_bool().unwrap()
    }
    fn position(&self, o: &u64) -> [f64; 3] {
        v3(&self.0.call("position", json!([o])))
    }
    fn destroy(&mut self, o: &u64) {
        self.0.call("destroy", json!([o]));
    }
}

fn species(v: &Value) -> &'static Species {
    species_of_template(f(v)).unwrap()
}

impl DeepHost<String> for Host<'_> {
    type Foe = u64;
    fn fish_settings(&mut self) -> FishSettings {
        let s = self.0.call("settings", json!([]));
        FishSettings { frequency: f(&s["frequency"]), max_live: f(&s["maxLive"]), water_depth: f(&s["waterDepth"]) }
    }
    fn enemy_settings(&mut self) -> EnemySettings {
        let s = self.0.call("enemySettings", json!([]));
        EnemySettings {
            on: s["on"].as_bool().unwrap(),
            frequency: f(&s["frequency"]),
            max_live: f(&s["maxLive"]),
            water_depth: f(&s["waterDepth"]),
        }
    }
    fn can_run_heavy(&mut self) -> bool {
        self.0.call("canRunHeavy", json!([])).as_bool().unwrap()
    }
    fn exterior_water_context(&mut self) -> bool {
        self.0.call("exteriorWaterContext", json!([])).as_bool().unwrap()
    }
    fn player_position(&mut self) -> Option<[f64; 3]> {
        let p = self.0.call("playerPosition", json!([]));
        (!p.is_null()).then(|| v3(&p))
    }
    fn loaded_pixels(&mut self) -> Vec<String> {
        let v = self.0.call("loadedPixels", json!([]));
        v.as_array().unwrap().iter().map(|e| e.as_str().unwrap().to_string()).collect()
    }
    fn is_water_pixel(&mut self, e: &String) -> bool {
        self.0.call("isWaterPixel", json!([e])).as_bool().unwrap()
    }
    fn pixel_origin(&mut self, e: &String) -> [f64; 3] {
        v3(&self.0.call("pixelOrigin", json!([e])))
    }
    fn key_of(&mut self, e: &String) -> String {
        self.0.call("keyOf", json!([e])).as_str().unwrap().to_string()
    }
    fn climate_index_of(&mut self, e: Option<&String>) -> Option<f64> {
        let c = self.0.call("climateIndexOf", json!([e]));
        (!c.is_null()).then(|| f(&c))
    }
    fn picture_loaded(&mut self, s: &'static Species) -> bool {
        self.0.call("loaded", json!([num(s.template_index)])).as_bool().unwrap()
    }
    fn spawnable(&mut self) -> Vec<&'static Species> {
        self.0.call("spawnable", json!([])).as_array().unwrap().iter().map(species).collect()
    }
    fn make_item(&mut self, s: &'static Species) -> bool {
        !self.0.call("makeItem", json!([num(s.template_index)])).is_null()
    }
    fn update_inventory_state(&mut self) {
        self.0.call("updateInventoryState", json!([]));
    }
    fn has_enemies(&mut self) -> bool {
        true
    }
    fn enemy_attempts(&mut self) -> f64 {
        f(&self.0.call("attempts", json!([])))
    }
    fn spawn_enemy(&mut self, pos: [f64; 3], kind: f64) -> Option<u64> {
        self.0.call("spawnEnemy", json!([n3(pos), num(kind)])).as_u64()
    }
    fn hide_foe(&mut self, o: &u64) {
        self.0.call("hide", json!([o]));
    }
    fn fish_caught(&mut self) {}
}

#[test]
fn deep_fish() {
    check("c_deep_fish.json", 2, |name, args| {
        assert_eq!(name, "run");
        let tape = Tape::new(&args[0]);
        let (mut roll, used, n) = rolls_counted(&args[1]);
        let w = World { tape: &tape, entry: RefCell::new(None) };
        let mut h = Host(&tape);
        let mut deep: DeepFish<u64> = DeepFish::new();
        let mut frames = Vec::new();
        while tape.left() > 0 {
            let (op, a) = tape.call_any();
            match op.as_str() {
                "take" => deep.set_loot_items(a[0].as_str().unwrap(), 0),
                "failed" => deep.enemy_failed(&a[0].as_u64().unwrap()),
                "offset" => deep.offset_all(v3(&a[0])),
                "reset" => deep.reset(&mut h),
                "dropPending" => deep.drop_pending_foes(),
                "pump" => {
                    let fr = FishFrame {
                        time: f(&a[0]),
                        dt: f(&a[1]),
                        frame: f(&a[2]),
                        player_pos: v3(&a[3]),
                        visible_distance: f(&a[4]),
                    };
                    deep.pump(&mut h, &w, &fr, &mut roll);
                    frames.push(json!({
                        "live": num(deep.fish_live_count()), "pending": deep.fish_pending_count(),
                        "destroys": deep.pending_destroy_count(), "foes": num(deep.foe_live_count()),
                        "foesPending": deep.foe_pending_count(),
                        "fish": deep.fishes.iter().map(|o| json!([o.key, n3(o.fish.position), o.fish.visible, o.active,
                            num(o.size.0), num(o.size.1)])).collect::<Vec<_>>(),
                    }));
                }
                other => panic!("a step starts with {other}"),
            }
        }
        assert_eq!(used.get(), n, "the Rust drew fewer rolls than the JS");
        Value::Array(frames)
    });
}

#[test]
fn guards() {
    check("c_guards.json", 20, |name, args| {
        if name == "clampMaxLiveFish" {
            return num(clamp_max_live_fish(f(&args[0])));
        }
        let o = &args[0];
        let tape = Tape::new(&args[1]);
        let (mut roll, used, n) = rolls_counted(&args[2]);
        let w = World { tape: &tape, entry: RefCell::new(None) };
        let vp = |p: [f64; 3]| v3(&tape.call("viewport", json!([n3(p)])));
        let view = (!o["view"].is_null()).then(|| View {
            forward: v3(&o["view"]["forward"]),
            viewport: &vp,
            reveal_distance: f(&o["view"]["revealDistance"]),
        });
        let s = &o["settings"];
        let ask = GuardAsk {
            centre: v3(&o["centre"]),
            on: s["on"].as_bool().unwrap(),
            frequency: f(&s["frequency"]),
            water_depth: f(&s["waterDepth"]),
            can_run_heavy: o["canRunHeavy"].as_bool().unwrap(),
            player_pos: (!o["playerPos"].is_null()).then(|| v3(&o["playerPos"])),
            vision: f(&o["vision"]),
            view,
        };
        let got = try_spawn_treasure_guards(&w, &ask, &mut roll, &mut |p, kind, team, entry| {
            tape.call("spawnGuard", json!([n3(p), num(kind), team, entry])).as_bool().unwrap()
        });
        assert_eq!(used.get(), n, "rolls");
        assert_eq!(tape.left(), 0, "calls left");
        num(got)
    });
}
