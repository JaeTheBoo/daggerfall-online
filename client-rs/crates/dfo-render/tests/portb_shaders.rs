//! The WGSL chunks with no pipeline of their own yet (wet, ecotone, the classic look's rewrite) parse and validate
//! with naga as wgpu would take them, and their dials match the JS (conformance/fixtures/portb-render/dials.json).
use dfo_render::classic_shadow_lane::classic_look;
use dfo_render::ecotone::*;
use dfo_render::wet::*;
use serde_json::Value;

fn validate(src: &str) -> naga::Module {
    let module = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{e:?}"));
    module
}

fn has_fn(m: &naga::Module, name: &str) -> bool {
    m.functions.iter().any(|(_, f)| f.name.as_deref() == Some(name))
}

#[test]
fn wet_chunk_validates() {
    // the including program's own: the lane's fresnel and the snow cover's noise
    let host = "fn wet_fresnel(v: f32) -> f32 { return v; }\nfn snow_noise(lt: vec2<f32>, cell: i32, salt: u32) -> f32 { return lt.x + f32(cell) + f32(salt); }\n";
    let m = validate(&format!("{host}{}", wet_wgsl()));
    for f in [
        "wet_ripple",
        "wet_albedo",
        "wet_wall",
        "wet_gloss",
        "wet_gloss_ground",
        "wet_normal",
        "wet_sun_glint",
        "roof_runoff",
        "wet_sky",
        "wet_ground",
    ] {
        assert!(has_fn(&m, f), "{f}");
    }
}

#[test]
fn ecotone_chunk_validates_with_and_without_a_decode() {
    let m = validate(&ecotone_wgsl("", 1, 0));
    assert!(has_fn(&m, "eco_weights") && has_fn(&m, "ecotone"));
    validate(&format!(
        "fn el_decode(c: vec3<f32>) -> vec3<f32> {{ return c * c; }}\n{}",
        ecotone_wgsl("el_decode", 3, 4)
    ));
}

#[test]
fn classic_look_rewrites_a_lane() {
    let lane = r#"
fn el_decode(c: vec3<f32>) -> vec3<f32> { return pow(c, vec3<f32>(2.2)); }
fn el_encode(c: vec3<f32>) -> vec3<f32> { return pow(c, vec3<f32>(1.0 / 2.2)); }
fn el_tonemap_rgb(c: vec3<f32>) -> vec3<f32> { let x = c / (c + vec3<f32>(1.0)); { let y = x; } return x; }
fn el_attenuation(d: f32, range: f32) -> f32 { return 1.0 / (1.0 + d * d); }
fn el_adapt() -> f32 { return 0.7; }
fn el_spec_lobe(x: f32) -> f32 { return x * x; }
fn light(c: vec3<f32>, d: f32) -> vec3<f32> { return el_encode(el_tonemap_rgb(el_decode(c) * el_attenuation(d, 8.0) * el_adapt() + el_spec_lobe(d))); }
"#;
    let out = classic_look(lane).unwrap();
    validate(&out);
    assert!(out.contains("fn el_adapt() -> f32 {\n  return 1.0;\n}"));
    assert!(!out.contains("pow("));
    // the far ring has no highlight: the optional override is skipped, the rest still apply
    let ring = lane.replace("fn el_spec_lobe(x: f32) -> f32 { return x * x; }", "").replace(" + el_spec_lobe(d)", "");
    validate(&classic_look(&ring).unwrap());
}

#[test]
fn dials_match_the_js() {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portb-render/dials.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("skipped: no dials fixture (node conformance/portb-render.fixture.mjs)");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let w = &fx["wet"];
    let n = |k: &str| w[k].as_f64().unwrap();
    let ours = [
        ("WET_DARK", WET_DARK),
        ("WET_WALL_DARK", WET_WALL_DARK),
        ("PUDDLE_DARK", PUDDLE_DARK),
        ("PUDDLE_GLOSS", PUDDLE_GLOSS),
        ("PUDDLE_GLINT", PUDDLE_GLINT),
        ("PUDDLE_WIN_GLINT", PUDDLE_WIN_GLINT),
        ("PUDDLE_STRETCH", PUDDLE_STRETCH),
        ("WIN_GLINT_LOD0", WIN_GLINT_LOD0),
        ("WIN_GLINT_LOD1", WIN_GLINT_LOD1),
        ("WIN_GLINT_NEAR_M", WIN_GLINT_NEAR_M),
        ("WIN_GLINT_FAR_M", WIN_GLINT_FAR_M),
        ("WIN_GLINT_FADE_M", WIN_GLINT_FADE_M),
        ("WET_SKY_AMBIENT", WET_SKY_AMBIENT),
        ("WET_SHEEN", WET_SHEEN),
        ("WET_SHEEN_SOIL", WET_SHEEN_SOIL),
        ("WET_SHEEN_ROAD", WET_SHEEN_ROAD),
        ("PUDDLE_SHEEN_SOIL", PUDDLE_SHEEN_SOIL),
        ("PUDDLE_EDGE", PUDDLE_EDGE),
        ("PUDDLE_SALT", PUDDLE_SALT as f64),
        ("PUDDLE_SPREAD", PUDDLE_SPREAD),
        ("RIPPLE_CELL_M", RIPPLE_CELL_M),
        ("RIPPLE_RATE", RIPPLE_RATE),
        ("RIPPLE_NEAR_M", RIPPLE_NEAR_M),
        ("RIPPLE_WIDTH", RIPPLE_WIDTH),
        ("RIPPLE_SLOPE", RIPPLE_SLOPE),
        ("RIPPLE_GROW0", RIPPLE_GROW0),
        ("RIPPLE_GROW1", RIPPLE_GROW1),
        ("WET_SKY_MAX", WET_SKY_MAX),
    ];
    for (k, v) in ours {
        assert_eq!(v, n(k), "{k}");
    }
    assert_eq!(ours.len() + 1, w.as_object().unwrap().len(), "a JS dial is missing here");
    assert_eq!(
        PUDDLE_FLAT.to_vec(),
        vec![w["PUDDLE_FLAT"][0].as_f64().unwrap(), w["PUDDLE_FLAT"][1].as_f64().unwrap()]
    );
    let e = &fx["ecotone"];
    let g = |v: &Value| v.as_f64().unwrap();
    assert_eq!(ECOTONE_BAND, g(&e["band"]));
    for i in 0..2 {
        assert_eq!((ECOTONE_WARP[i].0 as f64, ECOTONE_WARP[i].1), (g(&e["warp"][i]["cell"]), g(&e["warp"][i]["amp"])));
        assert_eq!(
            (ECOTONE_PATCH[i].0 as f64, ECOTONE_PATCH[i].1),
            (g(&e["patch"][i]["cell"]), g(&e["patch"][i]["weight"]))
        );
    }
    assert_eq!(ECOTONE_STRETCH, g(&e["stretch"]));
    assert_eq!(ECOTONE_EDGE, g(&e["edge"]));
    assert_eq!(ECOTONE_ROW0 as f64, g(&e["row0"]));
    assert_eq!((ECOTONE_SALT_X as f64, ECOTONE_SALT_Z as f64), (g(&e["saltX"]), g(&e["saltZ"])));
    assert_eq!(ECOTONE_REACH, g(&fx["reach"]));
    assert_eq!(ECO_UNITS.map(|u| u as f64).to_vec(), fx["units"].as_array().unwrap().iter().map(g).collect::<Vec<_>>());
}
