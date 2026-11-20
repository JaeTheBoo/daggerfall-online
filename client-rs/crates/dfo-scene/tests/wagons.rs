//! The wagons against the JS (conformance/assets/wagons.mjs): every picture src/world/wagonArt.js paints, built and for each
//! paint, and each of Mac's three wagons as src/world/wagonModels.js builds it - statics, wheels, bogie, boxes and the icon's
//! model - hash for hash, with src/world/shipKit.js's matrix helpers. Skips without the fixture.

use dfo_scene::makers::meshkit::Model;
use dfo_scene::makers::paint::Picture;
use dfo_scene::ships::bench::Geometry;
use dfo_scene::wagons::art::{is_glass_record, wagon_art, wagon_look_art, LOOK_RECORD_STRIDE};
use dfo_scene::wagons::kit::{invert_rigid, yaw};
use dfo_scene::wagons::model::{
    bake, caravan_side_u, cart_level, cart_rest_pitch_deg, wagon_frame, wagon_geometry, wagon_icon_model,
};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn pic((rec, p): &(u32, Picture)) -> Value {
    json!([rec, p.width, p.height, fnv(&p.rgba)])
}
fn model(m: &Model, bbox: Option<String>) -> Value {
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": fnv(&m.indices.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()),
        "subMeshes": m.sub_meshes.iter().map(|s| json!([s.tex[1], s.start_index, s.primitive_count])).collect::<Vec<_>>(),
        "box": bbox,
    })
}
fn geo(g: &Geometry) -> Value {
    model(&g.model, Some(f64s(&[g.center, g.extent].concat())))
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/wagons.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("wagons: no fixture, skipped");
        return None;
    };
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

/// LOOKS in wagons.mjs: each list's choices, in order (choice i + 1 each).
const LOOKS: [(&str, &[&str]); 6] = [
    ("cart", &["red", "blue", "green", "black", "white", "ochre", "oxblood", "whitewash", "oak"]),
    ("openWagon", &["red", "blue", "green", "ochre", "black", "cream"]),
    ("caravan", &["red", "blue", "green", "black", "white", "ochre", "oxblood", "whitewash", "nope"]),
    ("walls", &["green", "oak", "oxblood", "ochre", "blue", "white"]),
    ("floor", &["pine", "oak", "dark", "redRug", "blueRug", "checker"]),
    ("ceiling", &["boards", "oak", "night", "whitewash", "red", "nope"]),
];

#[test]
fn pictures_match_the_js() {
    let Some(fx) = fixture() else { return };
    let built: Vec<Value> = wagon_art().iter().map(pic).collect();
    assert_eq!(Value::from(built), fx["built"], "built");
    for (list, names) in LOOKS {
        for (i, name) in names.iter().enumerate() {
            let got: Vec<Value> = wagon_look_art(list, i as u32 + 1, name).iter().map(pic).collect();
            assert_eq!(Value::from(got), fx["looks"][list][i], "{list} {name}");
        }
    }
}

#[test]
fn wagons_match_the_js() {
    let Some(fx) = fixture() else { return };
    for kind in ["cart", "openWagon", "caravan"] {
        let want = &fx["wagons"][kind];
        let g = wagon_geometry(&bake(kind).unwrap()).unwrap();
        assert_eq!(geo(&g.statics), want["statics"], "{kind} statics");
        let wheels: Vec<Value> = g
            .wheels
            .iter()
            .map(|w| {
                json!({ "role": w.role, "geometry": geo(&w.geometry), "at": f64s(&[w.pivot[0], w.pivot[1], w.pivot[2], w.radius]) })
            })
            .collect();
        assert_eq!(Value::from(wheels), want["wheels"], "{kind} wheels");
        assert_eq!(json!(f64s(&[g.wheel_radius])), want["wheelRadius"], "{kind} wheelRadius");
        let bogie = g.bogie.as_ref().map(|b| {
            json!({
                "geometry": geo(&b.geometry),
                "at": f64s(&[b.kingpin[0], b.kingpin[1], b.kingpin[2], b.wheelbase, b.steer_limit]),
                "reach": f64s(&[b.reach.0, b.reach.1].concat()),
            })
        });
        assert_eq!(json!(bogie), want["bogie"], "{kind} bogie");
        assert_eq!(json!(g.shell.map(|s| f64s(&[s.0, s.1].concat()))), want["shell"], "{kind} shell");
        let f = wagon_frame(&g);
        assert_eq!(json!(f64s(&[f.bounds.0, f.bounds.1].concat())), want["bounds"], "{kind} bounds");
        assert_eq!(json!(f64s(&f.axle_pivot)), want["axlePivot"], "{kind} axlePivot");
        assert_eq!(json!(f64s(&[f.hitch_pitch])), want["hitchPitch"], "{kind} hitchPitch");
        assert_eq!(model(&wagon_icon_model(&g), None), want["icon"], "{kind} icon");
    }
}

#[test]
fn kit_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let k = &fx["kit"];
    assert_eq!(json!(f64s(&[yaw(37.0), yaw(-200.0)].concat())), k["yaw"]);
    let m: [f32; 16] = [0.36, 0.48, -0.8, 0.0, -0.8, 0.6, 0.0, 0.0, 0.48, 0.64, 0.6, 0.0, 3.0, -2.0, 7.5, 1.0];
    assert_eq!(json!(f32s(&invert_rigid(&m))), k["invertRigid"]);
    assert_eq!(json!(f64s(&[cart_rest_pitch_deg()])), k["cartRestPitch"]);
    let u = [caravan_side_u([1.36, 2.0, 1.7], [1.0, 0.0, 0.0]), caravan_side_u([-1.36, 2.0, 4.4], [-1.0, 0.0, 0.0])];
    assert_eq!(json!(f64s(&u)), k["caravanSideU"]);
    assert_eq!(json!(f64s(&cart_level([0.3, 1.2, 2.0], 0.5445))), k["cartLevel"]);
}

#[test]
fn wagons_are_whole() {
    for kind in ["cart", "openWagon", "caravan"] {
        let g = wagon_geometry(&bake(kind).unwrap()).unwrap();
        let mut models = vec![g.statics.model.clone(), wagon_icon_model(&g)];
        models.extend(g.wheels.iter().map(|w| w.geometry.model.clone()));
        for m in models {
            let n = (m.positions.len() / 3) as u32;
            assert!(m.indices.iter().all(|&i| i < n));
            let tris: u32 = m.sub_meshes.iter().map(|s| s.primitive_count).sum();
            assert_eq!(tris as usize * 3, m.indices.len());
        }
        // a four-wheeler turns its front pair on a kingpin; the cart has none
        assert_eq!(g.bogie.is_some(), kind != "cart");
        assert_eq!(g.wheels.len(), if kind == "cart" { 2 } else { 4 });
    }
    assert!(is_glass_record(11 + LOOK_RECORD_STRIDE * 3) && !is_glass_record(13));
    assert_eq!(wagon_art().len(), 21);
}
