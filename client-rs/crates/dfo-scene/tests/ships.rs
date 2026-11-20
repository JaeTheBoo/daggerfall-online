//! The ships' parts against the JS's builders (conformance/assets/ships.mjs): each geometry's vertex and index
//! buffers, sub-meshes and box hash for hash. Skips without the fixture.

use dfo_scene::ships::bench::{self, Geometry, MeshBench, PrismOpts};
use dfo_scene::ships::rig::{self, Mast};
use dfo_scene::ships::{carrack, galleon};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

/// The fixture's row of a geometry; `slots` false for a collider (the JS's carries none).
fn row(g: &Option<Geometry>, slots: bool) -> Value {
    let Some(g) = g else { return Value::Null };
    let m = &g.model;
    let subs: Vec<Value> = m
        .sub_meshes
        .iter()
        .map(|s| {
            if slots {
                json!([s.start_index, s.primitive_count, s.tex[0], s.tex[1]])
            } else {
                json!([s.start_index, s.primitive_count])
            }
        })
        .collect();
    let aabb: Vec<f64> = g.center.iter().chain(&g.extent).copied().collect();
    json!({
        "vertexCount": m.positions.len() / 3,
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": fnv(&m.indices.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()),
        "subMeshes": subs,
        "aabb": f64s(&aabb),
    })
}
fn geo(g: &Option<Geometry>) -> Value {
    row(g, true)
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/ships.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn same(fx: &Value, path: &str, got: Value) {
    let want = fx.pointer(path).unwrap_or_else(|| panic!("fixture has no {path}"));
    assert_eq!(&got, want, "{path}");
}

fn one(f: impl FnOnce(&mut MeshBench)) -> Value {
    let mut b = MeshBench::new(7);
    f(&mut b);
    geo(&b.finish())
}

#[test]
fn the_bench_matches_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("ships: no fixture, skipped");
        return;
    };
    same(&fx, "/bench/box", one(|b| bench::box_(b, 3, [0.5, -1.25, 2.0], [1.5, 0.25, 0.75], &tiled([2.0, 1.5]))));
    same(
        &fx,
        "/bench/boxSkipAxes",
        one(|b| {
            let axes = [bench::norm([1.0, 0.0, 1.0]), [0.0, 1.0, 0.0], bench::norm([-1.0, 0.0, 1.0])];
            let o = bench::BoxOpts { axes, tile: [0.0, 1.0], skip: &[2, 5], uv_face: None };
            bench::box_(b, 4, [0.0, 1.0, 0.0], [0.4, 0.3, 0.2], &o)
        }),
    );
    same(
        &fx,
        "/bench/prismFlat",
        one(|b| {
            let o = PrismOpts { cap_rec: Some(9), u_round: 3.0, tile_v: 0.7, twist: 0.4, ..PrismOpts::default() };
            bench::prism(b, 2, [0.0; 3], [0.3, 2.0, -0.4], 0.2, 0.1, 6, o)
        }),
    );
    same(
        &fx,
        "/bench/prismSmoothY",
        one(|b| bench::prism(b, 2, [1.0, 0.0, 1.0], [1.0, 3.0, 1.0], 0.25, 0.0, 8, PrismOpts::smooth())),
    );
    same(
        &fx,
        "/bench/rope",
        one(|b| bench::rope(b, 10, &bench::sagging([0.0, 5.0, 0.0], [4.0, 6.0, 3.0], 0.4, 6), 0.03)),
    );
    same(&fx, "/bench/empty", one(|_| {}));
    let poly = [[0.0, 0.0, 0.0], [1.0, 0.2, 0.0], [1.3, 1.0, 0.5], [0.0, 1.0, 0.1]];
    same(&fx, "/newell", json!(f64s(&bench::newell(&poly))));
}

fn tiled(tile: [f64; 2]) -> bench::BoxOpts<'static> {
    bench::BoxOpts { tile, ..bench::BoxOpts::default() }
}

#[test]
fn the_galleons_parts_match_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("ships: no fixture, skipped");
        return;
    };
    let half = [1.071, 0.08, 1.4];
    let shut = galleon::hatch_cover_geometry(half, 0.0);
    let drop = galleon::hatch_hinge_drop(shut.as_ref().unwrap(), 0.12, 0.002, galleon::HATCH_OPEN_DEG);
    same(&fx, "/galleon/hatchCover", geo(&shut));
    same(&fx, "/galleon/hatchDrop", json!(f64s(&[drop])));
    same(&fx, "/galleon/hatchCoverDropped", geo(&galleon::hatch_cover_geometry(half, drop)));
    let door = galleon::door_leaf_geometry(1.5, 2.5, galleon::DOOR_THICK);
    same(&fx, "/galleon/doorLeaf", geo(&door));
    same(&fx, "/galleon/doorLeafThin", geo(&galleon::door_leaf_geometry(1.2, 2.2, 0.05)));
    let mut lids = Vec::new();
    for (i, fit) in galleon::LID_FIT.iter().enumerate() {
        for s in [1.0, -1.0] {
            let l = galleon::lid_geometry(s, fit);
            lids.push(json!({
                "port": i, "s": s as i32, "xh": f64s(&[l.xh]),
                "geometry": geo(&l.geometry), "collider": geo(&l.collider),
            }));
        }
    }
    same(&fx, "/galleon/lids", Value::Array(lids));
    let gun = galleon::gun_geometry();
    same(&fx, "/galleon/gun", geo(&gun));
    same(&fx, "/galleon/gunCollider", row(&Some(bench::collider_of(gun.as_ref().unwrap())), false));
    let chaser = galleon::chaser_geometry(galleon::GUN_CHASER_Y - galleon::measured::MAIN_DECK_Y);
    same(&fx, "/galleon/chaser", geo(&chaser));
    same(&fx, "/galleon/wheel", geo(&galleon::wheel_geometry(galleon::HELM_WHEEL_R)));
    same(&fx, "/galleon/helmPedestal", geo(&galleon::helm_pedestal_geometry()));
    same(&fx, "/galleon/stoveFlue", geo(&galleon::stove_flue_geometry([0.1, 2.5, -8.0], 1.3)));
    let companion = |c: galleon::Companion| json!({ "geometry": geo(&c.geometry), "numbers": f64s(&[c.bottom_z, c.steps, c.rise, c.run]) });
    let m = galleon::measured::HATCH_AFT[1];
    same(&fx, "/galleon/companionAft", companion(galleon::companion_default(m, -1.0)));
    same(&fx, "/galleon/companionFore", companion(galleon::companion_default(galleon::measured::HATCH_FORE[1], -1.0)));
    same(&fx, "/galleon/companionSteep", companion(galleon::companion_geometry(2.0, 1.0, 0.6, 60.0, 0.9)));
    same(&fx, "/galleon/ladderStarboard", geo(&galleon::rope_ladder_geometry(1.0)));
    same(&fx, "/galleon/ladderPort", geo(&galleon::rope_ladder_geometry(-1.0)));
    let mirrored = bench::mirrored_x(door.as_ref().unwrap());
    same(&fx, "/carrack/doorMirrored", geo(&Some(mirrored)));
}

#[test]
fn the_carracks_parts_match_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("ships: no fixture, skipped");
        return;
    };
    let platforms: Vec<Value> = carrack::measured::PORT_Z
        .iter()
        .flat_map(|&z| [1.0, -1.0].map(|s| geo(&carrack::platform_geometry(s, z))))
        .collect();
    same(&fx, "/carrack/platforms", Value::Array(platforms));
    same(&fx, "/carrack/ladderStarboard", geo(&carrack::rope_ladder_geometry(1.0)));
    same(&fx, "/carrack/ladderPort", geo(&carrack::rope_ladder_geometry(-1.0)));
}

#[test]
fn the_galleons_still_rig_matches_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("ships: no fixture, skipped");
        return;
    };
    let yards: Vec<Value> = rig::SQUARE_SAILS.iter().map(|s| geo(&rig::square_yard(s))).collect();
    same(&fx, "/rig/yards", Value::Array(yards));
    same(&fx, "/rig/boatYard", geo(&rig::yard_geometry(6.0, 0.4, [0.0, 2.0, 0.0], [0.09, 0.05], false)));
    same(&fx, "/rig/gaff", geo(&rig::gaff_spars_geometry(&rig::MAIN_GAFF, rig::masts::MAIN_R)));
    let st = rig::standing_rigging_geometry();
    same(&fx, "/rig/mainShrouds", geo(&st.main_shrouds));
    same(&fx, "/rig/foreShrouds", geo(&st.fore_shrouds));
    same(&fx, "/rig/stays", geo(&st.stays));
    same(&fx, "/rig/backstays", geo(&st.backstays));
    same(&fx, "/rig/flagstaff", geo(&st.flagstaff));
    same(&fx, "/rig/ratlines", json!(rig::ratline_lines(&rig::shroud_lines()).len()));
    assert_eq!(rig::mast_radius(Mast::Main, rig::masts::MAST_FOOT_Y), rig::masts::MAIN_FOOT_R);
}
