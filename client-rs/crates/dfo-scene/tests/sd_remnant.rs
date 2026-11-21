//! The Hour's Remnant, its pictures, the Works and the islands' hang against conformance/assets/sd_remnant.mjs: every
//! picture by record, the brass grade and its GLSL, every body and part, the back-dial, hand, lamps, hearts and gear,
//! the train, layGear's options, the islands' plans, roots, chains and far set, and every matrix.

mod sdcommon;

use dfo_scene::sd::brass_sky::{sd_brass_glsl, sd_brass_grade};
use dfo_scene::sd::island as isl;
use dfo_scene::sd::realm_art::{realm_art, Art};
use dfo_scene::sd::remnant as rem;
use dfo_scene::sd::remnant_art::{remnant_art, remnant_look_art, tell_lit, tell_region, BlowColors, Metal};
use dfo_scene::sd::works as w;
use dfo_scene::sd::{Faces, V3};
use sdcommon::{f64s, fixture, model, picture, same};
use serde_json::{json, Value};

/// src/scenes/superDungeon/sdRemnantBlows.js SD_BLOW_COLOR.
const BLOWS: BlowColors = BlowColors {
    stomp: [1.0, 0.7, 0.26],
    hand: [1.0, 0.86, 0.5],
    volley: [1.0, 0.52, 0.26],
    pulse: [0.45, 1.0, 0.6],
    reset: [0.6, 1.0, 0.82],
    end: [1.0, 0.32, 0.26],
};
const ENDINGS: [Option<&str>; 4] = [None, Some("wayrest"), Some("blades"), Some("nowhere")];
const METALS: [Metal; 3] = [Metal::Brass, Metal::Gold, Metal::Silver];

fn art(list: &[(u32, Art)]) -> Value {
    json!(list
        .iter()
        .map(|(rec, a)| json!([
            rec,
            picture(a.albedo.width, a.albedo.height, &a.albedo.colors),
            picture(a.emission.width, a.emission.height, &a.emission.colors)
        ]))
        .collect::<Vec<_>>())
}

fn mat(m: [f32; 16]) -> Value {
    json!(f64s(&m.map(|v| v as f64)))
}

/// sd_remnant.mjs layGearSampler, call for call.
fn lay_gear_sampler() -> Vec<Value> {
    let at = |u: f64, wv: f64, y: f64| -> V3 { [u * 0.9 + 3.0, y + 1.0, wv * 1.1 - 2.0] };
    let mut out = Vec::new();
    let mut a = w::GearOpts::new(5.0, 24, &at);
    let mut f = Faces::new();
    w::lay_gear(&mut f, 7, &a);
    out.push(model(&f.pack()));
    a = w::GearOpts::new(3.0, 12, &at);
    a.under = true;
    a.phase = 0.4;
    a.uv_m = 3.0;
    let mut f = Faces::new();
    w::lay_gear(&mut f, 7, &a);
    out.push(model(&f.pack()));
    a = w::GearOpts::new(2.0, 10, &at);
    a.spokes = false;
    a.tip_v = [0.3, 0.4];
    a.shape = w::GearShape { h: 0.5, rim: 0.3, ..w::SD_WORKS_TOOTH };
    let mut f = Faces::new();
    w::lay_gear(&mut f, 7, &a);
    out.push(model(&f.pack()));
    out
}

#[test]
fn remnant_and_hang_match_js() {
    let Some(want) = fixture("sd_remnant") else { return };
    same("realmArt", &art(&realm_art()), &want["realmArt"]);

    let mut grades = Vec::new();
    for rgb in [[0.1, 0.2, 0.3], [0.9, 0.85, 0.7], [0.5, 0.5, 0.5], [0.0, 0.0, 0.0], [1.2, 1.0, 1.0]] {
        for wv in [0.0, 0.3, 1.0, 1.5, -1.0, f64::NAN] {
            grades.extend(sd_brass_grade(rgb, wv));
        }
    }
    same("grades", &json!(f64s(&grades)), &want["grades"]);
    same("glsl", &json!(sd_brass_glsl()), &want["glsl"]);
    same("remnantArt", &art(&remnant_art()), &want["remnantArt"]);
    same("lookArt", &art(&remnant_look_art(&BLOWS)), &want["lookArt"]);

    let mut tells = Vec::new();
    for key in ["sole", "fist", "blade", "rib"] {
        let r = tell_region(key);
        for heat in 0..3 {
            for k in 0..64 {
                tells.push(tell_lit(key, heat, (k % 64) as f64, ((k * 7) % 32) as f64, r[2], r[3]));
            }
        }
    }
    same("tells", &json!(tells), &want["tells"]);

    let bodies: Vec<Value> =
        METALS.iter().flat_map(|&m| ENDINGS.map(|e| model(&rem::build_remnant_model(m, e)))).collect();
    same("bodies", &json!(bodies), &want["bodies"]);
    let parts: Vec<Value> = [(Metal::Brass, None), (Metal::Silver, Some("sentinel"))]
        .iter()
        .map(|&(m, e)| json!(rem::build_remnant_parts(m, e).iter().map(model).collect::<Vec<_>>()))
        .collect();
    same("parts", &json!(parts), &want["parts"]);
    let dials: Vec<Value> = METALS.iter().map(|&m| model(&rem::build_back_dial_model(m))).collect();
    same("dials", &json!(dials), &want["dials"]);
    same("hand", &model(&rem::build_dial_hand_model()), &want["hand"]);
    same("lamps", &model(&rem::build_rib_lamps_model()), &want["lamps"]);
    let at: Vec<f64> = (0..8).flat_map(rem::rib_lamp_at).collect();
    same("lampsAt", &json!(f64s(&at)), &want["lampsAt"]);
    same("torn", &json!(ENDINGS.map(|e| model(&rem::build_torn_heart_model(e)))), &want["torn"]);
    same("gear", &model(&rem::build_gear_model()), &want["gear"]);
    same("hearts", &json!(ENDINGS.map(|e| model(&rem::build_heart_model(e)))), &want["hearts"]);
    same(
        "remnantMatrix",
        &json!([
            mat(rem::remnant_matrix(1.0, 2.0, 3.0, 0.7, 1.0)),
            mat(rem::remnant_matrix(-4.0, 0.0, 9.5, -2.2, rem::remnant_scale(true)))
        ]),
        &want["remnantMatrix"],
    );

    let train = w::sd_works();
    let nums: Vec<f64> = train
        .iter()
        .flat_map(|g| {
            let mut v = vec![g.teeth as f64, g.r, g.x, g.y, g.z, g.w, g.phase, g.lite as u8 as f64];
            v.extend(g.at);
            v
        })
        .collect();
    same("works", &json!(f64s(&nums)), &want["works"]);
    same(
        "worksGears",
        &json!(train.iter().map(|g| model(&w::build_works_gear(g))).collect::<Vec<_>>()),
        &want["worksGears"],
    );
    let now = [[0.0, 0.0, 0.0], [3.25, 0.03, 1.2], [17.9, -0.02, -4.0]];
    let wm: Vec<Value> = train.iter().flat_map(|g| now.map(|n| mat(w::works_matrix(g, &n)))).collect();
    same("worksMatrix", &json!(wm), &want["worksMatrix"]);
    same("layGear", &json!(lay_gear_sampler()), &want["layGear"]);

    let islands = isl::sd_hang_islands();
    let nums: Vec<f64> = islands
        .iter()
        .flat_map(|i| [i.x, i.z, i.y, i.r, i.seed as f64, i.spires as f64, i.chains as f64, i.gears as f64])
        .collect();
    same("islands", &json!(f64s(&nums)), &want["islands"]);
    let mut plans = Vec::new();
    for lite in [false, true] {
        for i in &islands {
            let p = isl::hang_plan(i, lite);
            let mut v = vec![p.foot, p.rb, p.l0, p.seed as f64];
            v.extend(p.spires.iter().flat_map(|s| [s.x, s.z, s.big_r, s.len, s.bend_a, s.bend]));
            v.extend(p.anchors.iter().flatten());
            v.extend(p.gears.iter().flat_map(|g| [g.spire as f64, g.t, g.a, g.r, g.teeth as f64]));
            plans.push(json!(v));
        }
    }
    same("plans", &json!(plans), &want["plans"]);
    let hang: Vec<Value> = [false, true]
        .iter()
        .flat_map(|&lite| isl::SD_HANG_STAGES.map(|s| model(&isl::build_hang_model(s, lite, &islands))))
        .collect();
    same("hang", &json!(hang), &want["hang"]);
    let mut chains = Vec::new();
    for lite in [false, true] {
        for i in &islands {
            let (m, axle) = isl::build_chain_model(i, lite);
            let ax: Vec<f64> = axle.p.iter().chain(&axle.d).copied().collect();
            let ms: Vec<Value> = now.iter().map(|n| mat(isl::chain_matrix(&axle, n))).collect();
            chains.push(json!({ "model": model(&m), "axle": f64s(&ax), "m": ms }));
        }
    }
    same("chains", &json!(chains), &want["chains"]);
    let sw: Vec<f64> = [0.0, 0.1, 0.25, 1.0, 1.5, 2.75, 9.99, -0.3].map(isl::chain_swing).to_vec();
    same("swing", &json!(f64s(&sw)), &want["swing"]);
    same("far", &model(&isl::build_far_islands_model()), &want["far"]);
    same("farMatrix", &json!(now.map(|n| mat(isl::far_islands_matrix(&n)))), &want["farMatrix"]);
}
