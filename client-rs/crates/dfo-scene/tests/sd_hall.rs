//! The Orrery's hall (`dfo_scene::sd::{hall, hall_art, sky_art, orrery, pillar}`) against conformance/assets/sd_hall.mjs:
//! every mesh, matrix, posed banner and picture, hash for hash.

mod sdcommon;

use dfo_scene::mesh::ModelMesh;
use dfo_scene::sd::hall::{self as h, SD_BANNER_VERTS, SD_LIT_RECORD};
use dfo_scene::sd::hall_art::hall_art;
use dfo_scene::sd::orrery as o;
use dfo_scene::sd::pillar::{pillar_visual, sd_lanterns, sd_pillar_dials, PillarRecs};
use dfo_scene::sd::sky_art::sd_sky_signs;
use dfo_scene::sd::Faces;
use sdcommon::{f32s, f64s, fixture, fnv, model, picture, same};
use serde_json::{json, Value};

const HOURS: [f64; 8] = [0.0, 1.0, 2.5, 6.0, 11.75, 12.0, 13.3, -2.0];
const AGES: [f64; 6] = [-1.0, 0.0, 0.5, 1.5, 3.0, 5.0];
const FRAYS: [(f64, usize, bool); 9] = [
    (0.0, 48, false),
    (5.0, 48, false),
    (39.0, 48, false),
    (40.0, 48, false),
    (48.0, 48, false),
    (60.0, 48, false),
    (3.7, 36, false),
    (0.0, 36, false),
    (0.0, 48, true),
];
const LITS: [f64; 5] = [0.0, 1.0, 2.5, 6.0, 9.0];
const SLOTS: [u32; 5] = [0, 1, 7, 12345, 4000000000];
const POSES: [[f64; 4]; 5] = [
    [3.0, 0.0, -1.0, -1.0],
    [6.1, 0.8, 0.3, -1.0],
    [100.13, 0.9, -1.0, 0.5],
    [7.0, 0.2, 0.9, 2.0],
    [0.1, 0.76, 0.79, f64::INFINITY],
];

fn opt(m: Option<ModelMesh>) -> Value {
    m.map_or(Value::Null, |m| model(&m))
}

fn mats(ms: impl IntoIterator<Item = [f32; 16]>) -> Value {
    json!(f32s(&ms.into_iter().flatten().collect::<Vec<f32>>()))
}

#[test]
fn hall_art_matches_js() {
    let Some(want) = fixture("sd_hall") else { return };
    let (w, ht, data) = sd_sky_signs();
    same("sky", &json!({ "width": w, "height": ht, "data": fnv(&data) }), &want["sky"]);
    let art: Vec<Value> = hall_art()
        .iter()
        .map(|(rec, a)| {
            json!([
                rec,
                picture(a.albedo.width, a.albedo.height, &a.albedo.colors),
                picture(a.emission.width, a.emission.height, &a.emission.colors)
            ])
        })
        .collect();
    for (k, a) in art.iter().enumerate() {
        same(&format!("art {k}"), a, &want["art"][k]);
    }
    same("art", &json!(art), &want["art"]);
}

#[test]
fn hall_meshes_match_js() {
    let Some(want) = fixture("sd_hall") else { return };
    same("hall", &model(&h::build_hall_model()), &want["hall"]);
    for i in 0..6 {
        same(&format!("stone {i}"), &model(&h::build_stone_model(i)), &want["stones"][i]);
        same(&format!("bezel {i}"), &model(&h::build_bezel_model(i)), &want["bezels"][i]);
    }
    same("hand", &model(&h::build_hand_model()), &want["hand"]);
    same("gear", &model(&h::build_crown_gear_model()), &want["gear"]);
    same("banner", &model(&h::build_banner_model()), &want["banner"]);
    for (k, age) in AGES.iter().enumerate() {
        let (mut pos, mut nrm) = (vec![0f32; SD_BANNER_VERTS * 3], vec![0f32; SD_BANNER_VERTS * 3]);
        h::banner_pose(*age, &mut pos, &mut nrm);
        same(&format!("banner pose {age}"), &json!([f32s(&pos), f32s(&nrm)]), &want["banners"][k]);
    }
    let mut lit: Vec<Value> = LITS.iter().map(|&n| opt(h::build_lit_model(n, SD_LIT_RECORD))).collect();
    lit.push(opt(h::build_lit_model(3.0, 17)));
    same("lit", &json!(lit), &want["lit"]);
    for (k, &(n, c, blaze)) in FRAYS.iter().enumerate() {
        same(&format!("fray {k}"), &opt(h::build_fray_model(n, c, blaze)), &want["fray"][k]);
    }
    same("band", &model(&h::build_band_model()), &want["band"]);
    same("bridge", &model(&h::build_bridge_model()), &want["bridge"]);
    for (k, j) in [0, 5, 11].into_iter().enumerate() {
        same(&format!("plate {j}"), &model(&h::build_bridge_plate_model(j)), &want["plates"][k]);
    }
}

#[test]
fn hall_places_match_js() {
    let Some(want) = fixture("sd_hall") else { return };
    same("hands", &mats((0..6).flat_map(|i| HOURS.map(|hr| h::hand_matrix(i, hr)))), &want["hands"]);
    same("gears", &mats((0..6).flat_map(|i| HOURS.map(|hr| h::crown_gear_matrix(i, hr)))), &want["gears"]);
    same("bandM", &mats([-0.5, 0.0, 0.3, 0.999, 1.0, 2.0].map(h::band_matrix)), &want["bandM"]);
    let plates = [0, 4, 11].into_iter().flat_map(|j| [-1.0, 0.0, 0.25, 0.7, 1.0].map(|k| h::plate_matrix(j, k)));
    same("plateM", &mats(plates), &want["plateM"]);
    same("solids", &json!(f32s(&h::hall_solid_tris())), &want["solids"]);
    same("floors", &json!(f32s(&h::hall_floor_tris())), &want["floors"]);
    let dials: Vec<f64> = (0..6).flat_map(h::dial_centre).collect();
    same("dials", &json!(f64s(&dials)), &want["dials"]);
    let mut strokes: Vec<f64> = ["XII", "I", "IV", "VIII", "IX", "XI"]
        .iter()
        .flat_map(|s| h::numeral_strokes(s, h::numerals::H))
        .flatten()
        .collect();
    strokes.extend(h::numeral_strokes("VII", 1.3).into_iter().flatten());
    same("strokes", &json!(f64s(&strokes)), &want["strokes"]);
}

#[test]
fn orrery_and_pillars_match_js() {
    let Some(want) = fixture("sd_hall") else { return };
    let hangs: Vec<Value> = SLOTS
        .iter()
        .map(|&s| json!(f64s(&o::ring_hang(s).iter().flat_map(|g| [g.tilt, g.axis, g.dir]).collect::<Vec<_>>())))
        .collect();
    same("hangs", &json!(hangs), &want["hangs"]);
    let poses: Vec<f64> = SLOTS[..2]
        .iter()
        .flat_map(|&s| {
            let hang = o::ring_hang(s);
            POSES.iter().flat_map(move |p| {
                let hang = hang.clone();
                (0..6).flat_map(move |k| o::ring_pose(k, &hang, p[0], p[1], p[2], p[3]))
            })
        })
        .collect();
    same("poses", &json!(f64s(&poses)), &want["poses"]);
    let hang = o::ring_hang(3);
    let ring_m = POSES.iter().flat_map(|p| {
        (0..6).map(|k| o::ring_matrix(k, &hang, o::ring_pose(k, &hang, p[0], p[1], p[2], p[3]))).collect::<Vec<_>>()
    });
    same("ringM", &mats(ring_m), &want["ringM"]);
    same("hubM", &mats([0.0, 0.5, -2.0, 10.0].map(o::hub_matrix)), &want["hubM"]);
    let mut rings: Vec<Value> = (0..6).map(|k| model(&o::build_orbit_ring(k, o::rings::SEGS))).collect();
    rings.push(model(&o::build_orbit_ring(2, 12)));
    same("rings", &json!(rings), &want["rings"]);
    same("hub", &model(&o::build_orrery_hub()), &want["hub"]);
    same("gem", &json!(o::gem_centre()), &want["gem"]);
    let mut f = Faces::new();
    for k in 0..4 {
        pillar_visual(&mut f, k, PillarRecs { stone: 56, brass: 1 });
    }
    same("pillars", &model(&f.pack()), &want["pillars"]);
    let dials: Vec<f64> = sd_pillar_dials()
        .iter()
        .flat_map(|d| {
            let mut v = vec![d.k as f64, d.j as f64];
            v.extend(d.at);
            v.extend(d.n);
            v.extend(d.right);
            v
        })
        .collect();
    same("pillarDials", &json!(f64s(&dials)), &want["pillarDials"]);
    same("lanterns", &json!(f64s(&sd_lanterns().concat())), &want["lanterns"]);
}
