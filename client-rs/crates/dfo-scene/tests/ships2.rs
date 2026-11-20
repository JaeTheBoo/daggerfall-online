//! Matches conformance/assets/ships2.mjs: the large boat's rig and model parts and the carrack's rig parts, vertex for
//! vertex, against src/world/ships/largeBoatRig.js, carrackRig.js and largeBoatModel.js. Skips without the fixture.
use std::path::PathBuf;

use dfo_scene::ships::bench::{Geometry, V3};
use dfo_scene::ships::large_boat_rig::{self as lb, Pose, SailKind};
use dfo_scene::ships::{carrack_rig as cr, large_boat_model as lm};
use serde_json::{json, Value};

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
fn pts(v: &[V3]) -> String {
    f64s(&v.iter().flatten().copied().collect::<Vec<_>>())
}
fn geo(g: &Option<Geometry>) -> Value {
    let Some(g) = g else { return Value::Null };
    let m = &g.model;
    let subs: Vec<Value> =
        m.sub_meshes.iter().map(|s| json!([s.start_index, s.primitive_count, s.tex[0], s.tex[1]])).collect();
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
fn close(want: &Value, got: f64, what: &str) {
    let w = want.as_f64().unwrap();
    assert!((w - got).abs() <= 1e-12 * w.abs().max(1.0), "{what}: want {w} got {got}");
}
fn close3(want: &Value, got: V3, what: &str) {
    for i in 0..3 {
        close(&want[i], got[i], what);
    }
}

#[test]
fn the_large_boat_and_carrack_parts_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/ships2.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("ships2: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let l = &fx["largeBoat"];
    let s = |k| lb::stay_line(k);
    use lb::StayKind::*;
    assert_eq!(l["stays"], pts(&[s(Fore).head, s(Fore).foot, s(Top).head, s(Top).foot, s(Bob).head, s(Bob).foot]));
    assert_eq!(l["topmast"], geo(&lb::topmast_geometry()));
    assert_eq!(l["mastRadius"], f64s(&[0.9, 3.0, 6.3, 6.5, 9.0].map(lb::mast_radius)));
    for (v, plan) in lb::PLANS.iter().enumerate() {
        let w = &l["plans"][v];
        assert_eq!(w["stays"], geo(&lb::stays_geometry(lb::plan_stays(plan))), "plan {v} stays");
        let head = lb::gaff_halyard_head(plan);
        assert_eq!(w["halyard"], json!(head), "plan {v} halyard");
        for (k, sail) in plan.sails.iter().enumerate() {
            let ws = &w["sails"][k];
            assert_eq!(ws["key"], lb::sail_key(v, sail.name), "plan {v} sail {k}");
            match &sail.kind {
                SailKind::Gaff(g) => assert_eq!(ws["spars"], geo(&lb::gaff_spars_geometry(g, head)), "plan {v} spars"),
                SailKind::Stay(st) => {
                    let c = lb::staysail_corners(st);
                    assert_eq!(ws["corners"], pts(&[c.tack, c.clew, c.head]), "plan {v} corners");
                }
                SailKind::GaffTopsail { under, head_y } => {
                    let poses: Vec<String> = [Pose::Port, Pose::Starboard, Pose::Center, Pose::Stowed]
                        .iter()
                        .map(|&p| pts(&lb::gaff_topsail_pose(under, *head_y, p)))
                        .collect();
                    assert_eq!(ws["poses"], json!(poses), "plan {v} topsail");
                }
                SailKind::Square(q) => assert_eq!(ws["yard"], geo(&lb::square_yard_geometry(q)), "plan {v} yard"),
                SailKind::Lateen(_) => {}
            }
        }
    }
    let c = &fx["carrack"];
    for (i, sq) in cr::SQUARE_SAILS.iter().enumerate() {
        assert_eq!(c["yards"][i]["yard"], geo(&cr::square_yard_geometry(sq)), "{}", sq.key);
        close3(&c["yards"][i]["pivot"], cr::boom_pivot(sq), sq.key);
    }
    assert_eq!(c["mizzenRadius"], f64s(&[2.0, 10.0, 19.0].map(|y| cr::mast_radius(cr::Mast::Mizzen, y))));
    assert_eq!(c["under"], pts(&[cr::bowsprit_under(0.3), cr::bowsprit_under_at(27.0)]));
    let g = cr::standing_rigging_geometry();
    assert_eq!(c["rigging"]["main"], geo(&g.main_shrouds));
    assert_eq!(c["rigging"]["fore"], geo(&g.fore_shrouds));
    assert_eq!(c["rigging"]["stays"], geo(&g.stays));
    assert_eq!(c["rigging"]["flagstaff"], geo(&g.flagstaff));
    let sh: Vec<V3> = cr::shroud_lines().iter().flat_map(|l| [l.head, l.foot, l.deadeye, l.plate]).collect();
    assert_eq!(c["shrouds"], pts(&sh));
    assert_eq!(c["rungs"], cr::ratline_lines().len());
    let m = &fx["model"];
    close(&m["rake"], lm::post_rake_deg(), "rake");
    close3(&m["tillerEnd"], lm::tiller_end(), "tiller");
    close3(&m["inverse"], lm::to_post_inverse([0.1, 2.0, -0.3]), "inverse");
    close3(&m["helm"], lm::HELM_STAND, "helm");
    let (side, bow) = lm::batteries();
    for (i, b) in side.iter().enumerate() {
        close3(&m["batteries"]["broadside"][i], *b, "broadside");
    }
    close3(&m["batteries"]["bow"][0], bow[0], "bow");
    assert_eq!(m["rudder"], geo(&lm::rudder_geometry()));
    assert_eq!(m["step"], geo(&lm::helm_step_geometry()));
    assert_eq!(m["swivel"], geo(&lm::swivel_geometry()));
}
