//! deepWatersLoot.js createUnderwaterLoot against the JS (conformance/dfo-rulesh/b_deep_loot.mjs): the pulse replays
//! the JS host's taped calls and rolls.
mod common;

use common::tape::{opt_v3, rolls_counted, v3, Tape};
use common::{check, f, num};
use dfo_rulesh::deep_loot::{LootColumn, LootHost, LootSettings, RubblePlacement, UnderwaterLoot};
use dfo_rulesh::transients::Transients;
use serde_json::{json, Value};

struct Host<'a>(&'a Tape);

fn n3(p: [f64; 3]) -> Value {
    json!([num(p[0]), num(p[1]), num(p[2])])
}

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

impl LootHost for Host<'_> {
    type Entry = String;
    type Obj = u64;
    fn settings(&mut self) -> LootSettings {
        let s = self.0.call("settings", json!([]));
        LootSettings {
            rate: f(&s["rate"]),
            max_live: f(&s["maxLive"]),
            cluster_rate: f(&s["clusterRate"]),
            max_clusters: f(&s["maxClusters"]),
            cove: s["cove"].as_bool().unwrap(),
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
        opt_v3(&self.0.call("playerPosition", json!([])))
    }
    fn column(&mut self, x: f64, z: f64) -> Option<LootColumn<String>> {
        let c = self.0.call("column", json!([num(x), num(z)]));
        (!c.is_null()).then(|| LootColumn {
            depth: f(&c["depth"]),
            ocean_y: f(&c["oceanY"]),
            rendered_seafloor_y: f(&c["renderedSeafloorY"]),
            entry: c["entry"].as_str().map(str::to_string),
        })
    }
    fn has_nearby_column(&mut self, x: f64, z: f64, near: f64, far: f64, dirs: f64, min_depth: f64) -> bool {
        let a = json!([num(x), num(z), num(near), num(far), num(dirs), num(min_depth)]);
        self.0.call("hasNearbyColumn", a).as_bool().unwrap()
    }
    fn in_or_above_deep_water(&mut self, minimum_depth: f64) -> bool {
        self.0.call("inOrAboveDeepWater", json!([num(minimum_depth)])).as_bool().unwrap()
    }
    fn view(&mut self) -> Option<([f64; 3], f64)> {
        let v = self.0.call("view", json!([]));
        (!v.is_null()).then(|| (v3(&v["forward"]), f(&v["revealDistance"])))
    }
    fn viewport(&self, p: [f64; 3]) -> [f64; 3] {
        v3(&self.0.call("viewport", json!([n3(p)])))
    }
    fn player_forward(&mut self) -> Option<[f64; 3]> {
        opt_v3(&self.0.call("playerForward", json!([])))
    }
    fn vision(&mut self) -> f64 {
        f(&self.0.call("vision", json!([])))
    }
    fn pixel_origin(&mut self, e: &String) -> [f64; 3] {
        v3(&self.0.call("pixelOrigin", json!([e])))
    }
    fn spawn_container(&mut self, pos: [f64; 3], record: f64, entry: &String) -> Option<u64> {
        self.0.call("spawnContainer", json!([n3(pos), num(record), entry])).as_u64()
    }
    fn fill_item(&mut self, pile: &u64, kind: &'static str) {
        let item = self.0.call("makeItem", json!([kind]));
        if !item.is_null() {
            self.0.call("add", json!([pile, item]));
        }
    }
    fn spawn_rubble(&mut self, entry: &String, placements: &[RubblePlacement]) -> Option<(f64, Option<u64>)> {
        let ps: Vec<Value> = placements
            .iter()
            .map(|p| json!({ "archive": num(p.archive), "record": num(p.record), "local": n3(p.local) }))
            .collect();
        let a = self.0.call("spawnRubble", json!([entry, ps]));
        (!a.is_null()).then(|| (f(&a["count"]), a["anchor"].as_u64()))
    }
    fn spawn_guards(&mut self, centre: [f64; 3]) -> f64 {
        f(&self.0.call("spawnGuards", json!([n3(centre)])))
    }
}

fn run(file: &str) {
    check(file, 3, |name, args| {
        assert_eq!(name, "run");
        let tape = Tape::new(&args[0]);
        let (mut roll, used, n) = rolls_counted(&args[1]);
        let mut loot: UnderwaterLoot<u64> = UnderwaterLoot::new();
        let mut frames = Vec::new();
        let mut h = Host(&tape);
        while tape.left() > 0 {
            let step = tape.call_any();
            match step.0.as_str() {
                "pump" => loot.pump(&mut h, f(&step.1[0]), &mut roll),
                "reset" => loot.reset(&mut h),
                other => panic!("a frame starts with {other}"),
            }
            frames.push(json!({
                "tracked": loot.tracked.count(), "wrecks": loot.cluster_count(), "cells": loot.cell_count(),
                "nextPulse": num(loot.next_pulse()),
            }));
        }
        assert_eq!(used.get(), n, "the Rust drew fewer rolls than the JS");
        Value::Array(frames)
    });
}

#[test]
fn deep_loot_0() {
    run("b_deep_loot_0.json");
}

#[test]
fn deep_loot_1() {
    run("b_deep_loot_1.json");
}
