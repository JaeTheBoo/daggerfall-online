//! spawn_into against a node run of src/systems/comeSailAway/comeSailAwayBoat.js spawnBoat over the mod's own prefabs. The pins hold only the
//! built trees' names, positions and counts; the ARENA2 sizes and bounds are made-up closures on both sides.

use dfo_hosts::sea::pool::{BoatKind, BoatPool};
use dfo_hosts::sea::spawn::{boat_asset_needs, default_dir, set_boat_variant, spawn_into, Boat, ModPrefabs, SpawnCtx};
use serde_json::Value;

const PINS: &str = include_str!("boat_spawn_pins.json");

fn billboard_size(a: i64, r: i64) -> Option<[f64; 2]> {
    Some([0.5 + a as f64 / 1000.0, 1.0 + r as f64 / 10.0])
}

fn model_bounds(m: i64) -> Option<([f64; 3], [f64; 3])> {
    Some(([-1.0, 0.0, -2.0], [1.0, if m == 41000 { 0.5 } else { 1.5 }, 2.0]))
}

fn prefabs() -> Option<ModPrefabs> {
    let dir = default_dir();
    if !dir.join("prefabs.json").exists() {
        eprintln!("skip: no {}", dir.display());
        return None;
    }
    Some(ModPrefabs::load(&dir).expect("mod prefabs load"))
}

fn ctx(prefabs: &ModPrefabs) -> SpawnCtx<'_> {
    SpawnCtx {
        prefabs,
        player: ([1.0, 2.0, 3.0], [0.0, 0.3f64.sin(), 0.0, 0.3f64.cos()]),
        billboard_size: &billboard_size,
        model_bounds: &model_bounds,
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn close(label: &str, got: [f64; 3], want: &Value) {
    for i in 0..3 {
        assert!((got[i] - f(&want[i])).abs() < 1e-3, "{label}: {got:?} vs {want}");
    }
}

fn check(pin: &Value, pool: &BoatPool, boat: &Boat, key: &str) {
    let tree = &pool.tree;
    let walk = tree.walk(boat.game_object.unwrap());
    assert_eq!(walk.len() as u64, pin["count"].as_u64().unwrap(), "{key} count");
    for (i, &n) in walk.iter().enumerate() {
        let node = tree.node(n);
        let types: Vec<&str> = node.components.iter().map(|c| c["type"].as_str().unwrap_or("")).collect();
        let name = format!("{}|{}|{}", node.name, u8::from(node.active_self), types.join(","));
        assert_eq!(name, pin["names"][i].as_str().unwrap(), "{key} node {i}");
        close(&format!("{key} world {i} {}", node.name), tree.position(n), &pin["world"][i]);
    }
    for (i, n) in boat.nodes.iter().enumerate() {
        close(&format!("{key} nodes {i}"), tree.node(n.unwrap()).local_position, &pin["nodes"][i]);
    }
    let lens = [
        ("sails", boat.sails.len()),
        ("booms", boat.booms.len()),
        ("board", boat.board_triggers.len()),
        ("lights", boat.lights.len()),
        ("rudderEmitters", boat.rudder_emitters.len()),
        ("oars", boat.oar_particles.len()),
        ("variants", boat.variant_count(tree)),
    ];
    for (k, n) in lens {
        assert_eq!(n as u64, pin[k].as_u64().unwrap(), "{key} {k}");
    }
    let sq = [
        &boat.sails_square,
        &boat.sails_lateen,
        &boat.sails_gaff,
        &boat.sails_stay,
        &boat.sails_small,
        &boat.sails_large,
    ];
    for (i, s) in sq.iter().enumerate() {
        assert_eq!(s.len() as u64, pin["sq"][i].as_u64().unwrap(), "{key} sq {i}");
    }
    assert_eq!(boat.crewed, pin["crewed"].as_bool().unwrap(), "{key} crewed");
    assert_eq!(boat.packable, pin["packable"].as_bool().unwrap(), "{key} packable");
    let m = &boat.modifiers;
    let mods = [
        m.move_speed_oar,
        m.move_acceleration_oar,
        m.turn_speed_oar,
        m.turn_acceleration_oar,
        m.move_speed_sail,
        m.move_acceleration_sail,
        m.turn_speed_sail,
        m.turn_acceleration_sail,
        m.rudder,
        m.animation,
        m.cargo_threshold,
        m.audio_volume,
        m.audio_range,
        m.audio_spatial_blend,
    ];
    for (i, v) in mods.iter().enumerate() {
        assert!((v - f(&pin["mods"][i])).abs() < 1e-5, "{key} mod {i}: {v}");
    }
    let named = [
        boat.mesh_object,
        boat.fire_object,
        boat.bed_object,
        boat.drive_trigger,
        boat.drive_position,
        boat.cargo_trigger,
        boat.status_trigger,
        boat.position_trigger,
        boat.variant_trigger,
        boat.variant_object,
        boat.wake_object,
        boat.flag_object,
        boat.rudder_object,
        boat.active_object,
        boat.idle_object,
    ];
    for (i, n) in named.iter().enumerate() {
        assert_eq!(n.map(|n| tree.node(n).name.as_str()), pin["named"][i].as_str(), "{key} named {i}");
    }
    close(&format!("{key} offset"), boat.mesh_object_offset, &pin["offset"]);
    let audio = tree.node(boat.audio_slow.unwrap()).component("AudioSource").expect("slow audio source");
    assert!((f(&audio["minDistance"]) - f(&pin["audio"][0])).abs() < 1e-4, "{key} audio min {audio}");
    assert!((f(&audio["maxDistance"]) - f(&pin["audio"][1])).abs() < 1e-4, "{key} audio max {audio}");
    let pb = pool.boats().find(|(_, _, b)| b.root == boat.game_object.unwrap()).expect("in pool").2;
    assert_eq!(pb.lights.len(), boat.lights.len(), "{key} pool lanterns");
    assert_eq!(pb.mesh_object, boat.mesh_object, "{key} pool mesh");
}

#[test]
fn spawn_matches_js() {
    let Some(prefabs) = prefabs() else { return };
    let pins: Value = serde_json::from_str(PINS).unwrap();
    let ctx = ctx(&prefabs);
    let mut pool = BoatPool::new();
    for hull in 0..5i64 {
        for variant in if hull == 1 { vec![0, 3] } else { vec![0] } {
            let key = format!("{hull}_{variant}");
            let (_, mut boat) = spawn_into(&mut pool, BoatKind::Sea, hull, variant, None, &ctx).unwrap();
            check(&pins[&key], &pool, &boat, &key);
            if key == "1_0" {
                set_boat_variant(&mut pool.tree, &mut boat, 2, &ctx).unwrap();
                let want = &pins["1_0_set2"];
                assert_eq!(boat.sails.len() as u64, want["sails"].as_u64().unwrap());
                assert_eq!(boat.booms.len() as u64, want["booms"].as_u64().unwrap());
                let kids = &pool.tree.node(boat.variant_object.unwrap()).children;
                let active: Vec<u64> = kids.iter().map(|&c| u64::from(pool.tree.node(c).active_self)).collect();
                let want_active: Vec<u64> =
                    want["active"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
                assert_eq!(active, want_active);
            }
        }
    }
}

#[test]
fn asset_needs_match_js() {
    let Some(prefabs) = prefabs() else { return };
    let pins: Value = serde_json::from_str(PINS).unwrap();
    for hull in 0..5i64 {
        let (flats, models) = boat_asset_needs(&prefabs, hull);
        let want = &pins[&format!("needs_{hull}")];
        let wf: Vec<(i64, i64)> = want["flats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p[0].as_i64().unwrap(), p[1].as_i64().unwrap()))
            .collect();
        let wm: Vec<i64> = want["models"].as_array().unwrap().iter().map(|m| m.as_i64().unwrap()).collect();
        assert_eq!(flats, wf, "needs_{hull} flats");
        assert_eq!(models, wm, "needs_{hull} models");
    }
}
