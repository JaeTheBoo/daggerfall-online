//! src/world/spawnGroundPlace.js spawnAt and groundLocationAt against the JS (conformance/dfo-rulesl/i_ground.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesl::ground_place::{ground_location_at, spawn_at, GroundPlace, SpawnWorld};

struct Reads<'a>(&'a Value, bool);
impl SpawnWorld for Reads<'_> {
    fn ether_sea(&self) -> bool {
        self.1
    }
    fn in_open_zone(&self, _: i32, _: i32) -> bool {
        self.0["zone"].as_bool().unwrap()
    }
    fn climate(&self, _: i32, _: i32) -> i32 {
        f(&self.0["climate"]) as i32
    }
    fn plateau_dry(&self, _: i32, _: i32) -> bool {
        self.0["dry"].as_bool().unwrap()
    }
    fn spawn_gone(&self, _: i32, _: i32) -> bool {
        self.0["gone"].as_bool().unwrap()
    }
    fn path_free(&self, _: i32, _: i32) -> Option<bool> {
        self.0["free"].as_bool()
    }
    fn place_at(&self, _: i32, _: i32) -> bool {
        self.0["place"].as_bool().unwrap()
    }
}

#[test]
fn i_ground() {
    check("i_ground.json", 300, |name, a| match name {
        "ground" => {
            let (px, py) = (f(&a[0]) as i32, f(&a[1]) as i32);
            let w = Reads(&a[2], a[3].as_bool().unwrap());
            let g = ground_location_at(&w, a[4].as_bool().unwrap(), px, py, a[5].as_bool().unwrap());
            json!({
                "spawnAt": spawn_at(&w, px, py, true),
                "ground": match g { GroundPlace::Stood => "stood", GroundPlace::Spawn => "spawn", GroundPlace::None => "none" },
            })
        }
        _ => panic!("unknown case {name}"),
    });
}
