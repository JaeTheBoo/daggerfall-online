//! The gate's face kit's pieces against the JS's builders (conformance/assets/gatework.mjs): the cage, its door and
//! their walls, the summoning circle and its layout, the Deadlands' islands, shards and matrices, hash for hash. The
//! arena's plan is read back from the fixture. Skips without the fixture.

use dfo_scene::gate::cage::{
    build_cage_door, build_cage_model, cage_door_wall, cage_walls, Walls, CAGE_FOOT, CAGE_FOOT_UNDER, CAGE_SILL,
};
use dfo_scene::gate::deadlands::{self as d, DeadArena};
use dfo_scene::gate::rite::{build_rite_model, RiteLayout};
use dfo_scene::makers::meshkit::Model;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn hash<T: Copy, const N: usize>(v: &[T], le: impl Fn(T) -> [u8; N]) -> String {
    fnv(&v.iter().flat_map(|&x| le(x)).collect::<Vec<u8>>())
}
fn f64s(v: &[f64]) -> Value {
    Value::from(hash(v, f64::to_le_bytes))
}
fn model(m: &Model) -> Value {
    json!({
        "positions": hash(&m.positions, f32::to_le_bytes),
        "normals": hash(&m.normals, f32::to_le_bytes),
        "uvs": hash(&m.uvs, f32::to_le_bytes),
        "indices": hash(&m.indices, u32::to_le_bytes),
        "subMeshes": m.sub_meshes.iter().map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count])).collect::<Vec<_>>(),
    })
}
fn walls(w: &Walls) -> Value {
    json!({ "positions": hash(&w.positions, f32::to_le_bytes), "indices": hash(&w.indices, u16::to_le_bytes) })
}

/// The JS's made-up slope, a non-finite answer past x 3.
fn slope(x: f64, z: f64) -> f64 {
    0.05 * x - 0.03 * z + if x > 3.0 { f64::INFINITY } else { 0.0 }
}

#[test]
fn the_gatework_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/gatework.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("gatework: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    assert_eq!(model(&build_cage_model(CAGE_FOOT)), fx["cage"]);
    assert_eq!(model(&build_cage_model(CAGE_FOOT_UNDER)), fx["cageLow"]);
    assert_eq!(model(&build_cage_door(CAGE_SILL)), fx["door"]);
    assert_eq!(model(&build_cage_door(5.0)), fx["doorHigh"]);
    assert_eq!(walls(&cage_walls()), fx["walls"]);
    assert_eq!(walls(&cage_door_wall()), fx["doorWall"]);

    assert_eq!(model(&build_rite_model(0.7, &slope, true, true)), fx["rite"]);
    assert_eq!(model(&build_rite_model(-2.1, &|_, _| 0.0, true, false)), fx["riteFlatStone"]);
    let l = RiteLayout::new(0.7);
    let mut v: Vec<f64> = l.braziers.concat();
    v.extend(l.altar);
    v.extend(l.casket);
    v.extend(l.tents.concat());
    v.extend(l.fire);
    v.extend(l.summoner);
    v.extend(l.ring(7).concat());
    assert_eq!(f64s(&v), fx["riteLayout"]);

    let arena: DeadArena = serde_json::from_value(fx["arena"].clone()).expect("the arena's plan");
    let isl: Vec<f64> = d::deadlands_islands(&arena)
        .iter()
        .flat_map(|i| {
            let mut v = vec![i.x, i.z, i.r, i.mound];
            for s in &i.spires {
                v.extend(s.base);
                v.push(s.w);
                v.extend(s.tip);
            }
            v
        })
        .collect();
    assert_eq!(f64s(&isl), fx["islands"]);
    assert_eq!(model(&d::build_deadlands_land(&arena)), fx["land"]);
    let shards = d::deadlands_shards(&arena);
    let sh: Vec<f64> = shards
        .iter()
        .flat_map(|s| [s.x, s.y, s.z, s.size, s.tilt, s.bob, s.bob_turns, s.spin_turns, s.phase])
        .collect();
    assert_eq!(f64s(&sh), fx["shards"]);
    assert_eq!(model(&d::build_shard_model()), fx["shard"]);
    let arena = &arena;
    let m: Vec<f32> = shards
        .iter()
        .flat_map(|s| [0.0, 1234.5, -77.0].into_iter().flat_map(move |t| d::shard_matrix(arena, s, t)))
        .collect();
    assert_eq!(Value::from(hash(&m, f32::to_le_bytes)), fx["matrices"]);
}
