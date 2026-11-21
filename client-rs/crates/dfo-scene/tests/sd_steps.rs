//! The Unmoored Steps and the Rift (`dfo_scene::sd::{steps, steps_art, rift, rift_art}`) against
//! conformance/assets/sd_steps.mjs: every mesh, collider list, edge list, picture and number, array for array.

mod sdcommon;

use dfo_scene::sd::rift as r;
use dfo_scene::sd::rift_art::sd_rift_art;
use dfo_scene::sd::steps as m;
use dfo_scene::sd::steps_art::{self as a, Art, BeatOpts};
use dfo_scene::sd::steps_law::sd_course;
use sdcommon::{f64s, fixture, model, picture, same};
use serde_json::{json, Value};

fn art(x: &Art) -> Value {
    json!({
        "albedo": picture(x.albedo.width, x.albedo.height, &x.albedo.colors),
        "emission": picture(x.emission.width, x.emission.height, &x.emission.colors),
    })
}

fn flat(v: &[[f64; 3]]) -> Vec<f64> {
    v.iter().flatten().copied().collect()
}

#[test]
fn steps_meshes_match_js() {
    let Some(want) = fixture("sd_steps") else { return };
    let course = sd_course();
    let steps: Vec<Value> = m::SD_STEP_KINDS.iter().map(|&k| model(&m::build_step_model(k))).collect();
    same("steps", &json!(steps), &want["steps"]);
    let dis: Vec<Value> = m::SD_BEAT_DISSOLVE_KEEP.iter().map(|&k| model(&m::build_beat_dissolve(k))).collect();
    same("dissolve", &json!(dis), &want["dissolve"]);
    let tris: Vec<Value> = m::SD_STEP_KINDS
        .iter()
        .map(|&k| {
            let (p, i) = m::step_tris(k);
            json!([f64s(&p.iter().map(|&v| v as f64).collect::<Vec<_>>()), i])
        })
        .collect();
    same("tris", &json!(tris), &want["tris"]);
    let edges: Vec<Value> = m::SD_STEP_KINDS
        .iter()
        .map(|&k| json!(f64s(&m::step_edges(k).iter().flat_map(|e| flat(e)).collect::<Vec<_>>())))
        .collect();
    same("edges", &json!(edges), &want["edges"]);
    same("pendulum", &json!([model(&m::build_pendulum(true)), model(&m::build_pendulum(false))]), &want["pendulum"]);
    let pa: Vec<f64> = [-40.0, -3.0, -0.5, 0.0, 1.25, 2.0, 30.0].map(m::pendulum_angle).to_vec();
    same("pendulumAngle", &json!(f64s(&pa)), &want["pendulumAngle"]);
    let chunks: Vec<Value> = [4, 2]
        .iter()
        .map(|&n| {
            json!(m::build_crumble_chunks(n)
                .iter()
                .map(|c| {
                    let mut v = model(&c.model);
                    v["at"] = json!(f64s(&c.at));
                    v["poly"] = json!(f64s(&c.poly.iter().flatten().copied().collect::<Vec<_>>()));
                    v
                })
                .collect::<Vec<_>>())
        })
        .collect();
    same("chunks", &json!(chunks), &want["chunks"]);
    same("grit", &json!([model(&m::build_grit_model(0x5d95)), model(&m::build_grit_model(7))]), &want["grit"]);
    same("waystone", &model(&m::build_waystone_model()), &want["waystone"]);
    same("waystones", &json!(f64s(&flat(&m::sd_waystones_of(&course)))), &want["waystones"]);
    same("vaneAt", &json!(f64s(&m::sd_vane_at(&course))), &want["vaneAt"]);
    let endings = [
        None,
        Some("daggerfall"),
        Some("sentinel"),
        Some("wayrest"),
        Some("orsinium"),
        Some("underking"),
        Some("blades"),
        Some("nobody"),
    ];
    let vane: Vec<Value> = endings.iter().map(|&e| model(&m::build_vane_model(e))).collect();
    same("vane", &json!(vane), &want["vane"]);
    let yaw: Vec<f64> = (0..120).map(|k| m::vane_yaw_at(k as f64 * 0.173 - 7.0)).collect();
    same("vaneYaw", &json!(f64s(&yaw)), &want["vaneYaw"]);
    same("checks", &model(&m::build_checks_model(&course)), &want["checks"]);
    let cf: Vec<f64> = m::check_floor_tris(&course).iter().map(|&v| v as f64).collect();
    same("checkFloor", &json!(f64s(&cf)), &want["checkFloor"]);
    same("breath", &model(&m::build_breath_model(&course)), &want["breath"]);
    same("course", &json!(course.end), &want["course"]);
}

#[test]
fn steps_pictures_match_js() {
    let Some(want) = fixture("sd_steps") else { return };
    let c = a::crumble_cracks();
    let mut cr: Vec<f64> = c.at.to_vec();
    cr.extend(c.across.iter().flatten());
    cr.extend(c.along.iter().flatten());
    cr.extend(c.branches.iter().flatten().flatten());
    same("cracks", &json!(f64s(&cr)), &want["cracks"]);
    let cd: Vec<f64> = (0..50)
        .flat_map(|k| {
            let (p, q) = a::crack_distance(&c, k as f64 * 0.05 - 1.2, 1.1 - k as f64 * 0.045);
            [p, q]
        })
        .collect();
    same("crackDistance", &json!(f64s(&cd)), &want["crackDistance"]);
    let ha: Vec<f64> = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0], [-0.3, 0.2], [0.5, -0.7]]
        .iter()
        .map(|&[x, z]| a::hour_angle(x, z))
        .collect();
    same("hourAngle", &json!(f64s(&ha)), &want["hourAngle"]);
    let all: Vec<Value> = a::steps_art().iter().map(|(rec, x)| json!([rec, art(x)])).collect();
    same("stepsArt", &json!(all), &want["stepsArt"]);
    let warn = BeatOpts { warn: [250, 250, 250], dash: true };
    let dash = BeatOpts { dash: true, ..Default::default() };
    same(
        "beatWarn",
        &json!([art(&a::beat_art(10, false, 0x5d92, &warn)), art(&a::beat_art(3, true, 77, &dash))]),
        &want["beatWarn"],
    );
    same(
        "seeded",
        &json!([
            art(&a::drift_art(9)),
            art(&a::riser_art(10)),
            art(&a::crumble_art(2, 11)),
            art(&a::parts_art(false, 12))
        ]),
        &want["seeded"],
    );
    let rift: Vec<Value> = sd_rift_art().iter().map(|(rec, x)| json!([rec, art(x)])).collect();
    same("riftArt", &json!(rift), &want["riftArt"]);
}

#[test]
fn rift_meshes_match_js() {
    let Some(want) = fixture("sd_steps") else { return };
    for (i, size) in [3.2, 5.5].into_iter().enumerate() {
        let w = &want["rift"][i];
        same("centreY", &json!(r::rift_centre_y(size)), &w["centreY"]);
        same("gear", &model(&r::build_rift_gear(size)), &w["gear"]);
        same("ring", &model(&r::build_hour_ring(size)), &w["ring"]);
        let studs: Vec<Value> = [(24, 0), (10, 3), (0, 0), (20, 10)]
            .iter()
            .map(|&(l, e)| model(&r::build_rift_studs(size, l, e)))
            .collect();
        same("studs", &json!(studs), &w["studs"]);
        let iris: Vec<Value> =
            [0.0, 0.3, 0.75, 1.0, 1.4, -0.2].iter().map(|&ap| model(&r::iris_model(size, ap))).collect();
        same("iris", &json!(iris), &w["iris"]);
        let shards: Vec<Value> = (0..3).map(|k| model(&r::build_rift_shard(size, k))).collect();
        same("shards", &json!(shards), &w["shards"]);
        same(
            "static",
            &json!([model(&r::build_rift_static(size, None)), model(&r::build_rift_static(size, Some((302, 3))))]),
            &w["stat"],
        );
    }
    for (i, (w, h)) in [(2.2, 3.4), (1.6, 2.8)].into_iter().enumerate() {
        let want = &want["ret"][i];
        same("whole", &model(&r::build_return_model(w, h)), &want["whole"]);
        let parts: Vec<Value> = r::build_return_parts(w, h).iter().map(model).collect();
        same("parts", &json!(parts), &want["parts"]);
        same("spring", &json!(r::return_spring_at(w, h)), &want["spring"]);
        same("dial", &json!(f64s(&r::return_dial_at(h))), &want["dial"]);
    }
    same("hand", &model(&r::build_return_hand()), &want["hand"]);
    same("plate", &model(&r::build_return_plate()), &want["plate"]);
}
