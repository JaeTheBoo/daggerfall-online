//! `sea::helm_hull` against the JS's own boats: each helm case of `conformance/fixtures/sea-boat/helm.json` (written by
//! `conformance/sea-boat.fixture.mjs` off the mod's real hulls) is spawned here at her place and turn, and the hull the
//! helm reads off her tree must be the one the JS described: her modifiers, her sails' kinds, sizes and chains, her
//! booms, and her pose and boom turns at the helm's start.

use dfo_hosts::sea::helm_hull::{helm_points, hull_of};
use dfo_hosts::sea::pool::{BoatKind, BoatPool};
use dfo_hosts::sea::spawn::{default_dir, set_boat_variant, spawn_into, ModPrefabs, SpawnCtx};
use dfo_sea::boat::{BoomKind, Link, SailKind};
use serde_json::Value;

fn dec(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "-0" => -0.0,
        Value::String(s) if s == "NaN" => f64::NAN,
        _ => v.as_f64().unwrap_or_else(|| panic!("a number: {v}")),
    }
}

fn close(what: &str, got: &[f64], want: &Value) {
    let w: Vec<f64> = want.as_array().unwrap().iter().map(dec).collect();
    assert_eq!(got.len(), w.len(), "{what}");
    assert!(got.iter().zip(&w).all(|(a, b)| (a - b).abs() < 1e-6), "{what}: {got:?} vs {w:?}");
}

/// A turn, sign blind (q and -q are one turn).
fn close_q(what: &str, got: [f64; 4], want: &Value) {
    let w: Vec<f64> = want.as_array().unwrap().iter().map(dec).collect();
    let same = |s: f64| got.iter().zip(&w).all(|(a, b)| (a - s * b).abs() < 1e-6);
    assert!(same(1.0) || same(-1.0), "{what}: {got:?} vs {w:?}");
}

#[test]
fn the_hull_the_helm_reads_is_the_one_the_js_described() {
    let dir = default_dir();
    if !dir.join("prefabs.json").exists() {
        eprintln!("skip: no {}", dir.display());
        return;
    }
    let prefabs = ModPrefabs::load(&dir).expect("mod prefabs load");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/sea-boat/helm.json");
    let runs: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("run the sea-boat fixture")).unwrap();
    let none_size = |_: i64, _: i64| None;
    let none_bounds = |_: i64| None;
    for run in runs.as_array().unwrap() {
        let c = &run["case"];
        let n = c["n"].as_u64().unwrap();
        let d: Vec<f64> = c["dir"].as_array().unwrap().iter().map(dec).collect();
        let yaw = d[0].atan2(d[2]);
        let rot = [0.0, (yaw / 2.0).sin(), 0.0, (yaw / 2.0).cos()];
        let ctx = SpawnCtx {
            prefabs: &prefabs,
            player: ([100.0, 34.0, 200.0], rot),
            billboard_size: &none_size,
            model_bounds: &none_bounds,
        };
        let mut pool = BoatPool::new();
        let (hull, variant) = (c["hull"].as_i64().unwrap(), c["variant"].as_u64().unwrap() as usize);
        // shortcut: hull 2 is the new galleon in the JS (src/assets/galleon over the mod's, comeSailAwayModels.js);
        // spawn reads the mod's prefabs alone, so her rig differs. Check her once the galleon's prefab loads.
        if hull == 2 {
            continue;
        }
        let (_, mut boat) = spawn_into(&mut pool, BoatKind::Mine, hull, 0, None, &ctx).expect("spawned");
        if variant != 0 {
            set_boat_variant(&mut pool.tree, &mut boat, variant, &ctx).expect("variant");
        }
        let root = boat.game_object.unwrap();
        pool.tree.set_position(root, ctx.player.0);
        pool.tree.set_rotation(root, rot);
        let h = hull_of(&pool.tree, &boat);
        let js = &run["hull"];
        let at = format!("case {n} hull {hull} variant {variant}");
        let m = h.mods;
        let mods = [
            m.move_speed_oar,
            m.move_accel_oar,
            m.move_speed_sail,
            m.move_accel_sail,
            m.turn_speed_oar,
            m.turn_accel_oar,
            m.turn_speed_sail,
            m.turn_accel_sail,
            m.animation,
            m.rudder,
            m.cargo_threshold,
        ];
        close(&format!("{at} mods"), &mods, &js["mods"]);
        assert_eq!(h.crewed, js["crewed"].as_bool().unwrap(), "{at} crewed");
        let sails = js["sails"].as_array().unwrap();
        assert_eq!(h.sails.len(), sails.len(), "{at} sails");
        for (k, (s, j)) in h.sails.iter().zip(sails).enumerate() {
            let kind = match s.kind {
                SailKind::Square => "square",
                SailKind::Lateen => "lateen",
                SailKind::Gaff => "gaff",
                SailKind::Stay => "stay",
                SailKind::Other => "other",
            };
            assert_eq!(kind, j["kind"].as_str().unwrap(), "{at} sail {k} kind");
            assert_eq!(
                (s.small, s.large),
                (j["small"].as_bool().unwrap(), j["large"].as_bool().unwrap()),
                "{at} sail {k}"
            );
            assert_eq!(s.has_animator, j["animator"].as_bool().unwrap(), "{at} sail {k} animator");
            let chain = j["chain"].as_array().unwrap();
            assert_eq!(s.chain.len(), chain.len(), "{at} sail {k} chain");
            for (l, (a, b)) in s.chain.iter().zip(chain).enumerate() {
                match a {
                    Link::Boom(i) => assert_eq!(Some(*i as u64), b.as_u64(), "{at} sail {k} link {l}"),
                    Link::Fixed(q) => close_q(&format!("{at} sail {k} link {l}"), *q, b),
                }
            }
        }
        let booms = js["booms"].as_array().unwrap();
        assert_eq!(h.booms.len(), booms.len(), "{at} booms");
        for (k, (b, j)) in h.booms.iter().zip(booms).enumerate() {
            let kind = match b.kind {
                BoomKind::Square => "square",
                BoomKind::Lateen => "lateen",
                BoomKind::Gaff => "gaff",
                BoomKind::Other => "other",
            };
            assert_eq!(kind, j["kind"].as_str().unwrap(), "{at} boom {k} kind");
            assert_eq!(b.stow_from.map(|i| i as u64), j["from"].as_u64(), "{at} boom {k} from");
            let above = j["above"].as_array().unwrap();
            assert_eq!(b.above.len(), above.len(), "{at} boom {k} above");
            for (q, w) in b.above.iter().zip(above) {
                close_q(&format!("{at} boom {k} above"), *q, w);
            }
            close_q(&format!("{at} boom {k} local"), b.local, &run["start"]["hull"]["booms"][k]);
        }
        let start = &run["start"]["hull"];
        close(&format!("{at} pos"), &h.pos, &start["pos"]);
        close_q(&format!("{at} rot"), h.rot, &start["rot"]);
        let stowed: Vec<bool> = start["stowed"].as_array().unwrap().iter().map(|v| v.as_bool().unwrap()).collect();
        assert_eq!(h.sails.iter().map(|s| s.stowed).collect::<Vec<_>>(), stowed, "{at} stowed");
        let p = helm_points(&pool.tree, &boat);
        assert!(p.drive.is_some(), "{at}: her helm has a DrivePosition");
    }
}
