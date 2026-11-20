//! dfo_terrain::edge_wgsl (src/render/groundEdgeGlsl.js, src/render/waterBedGlsl.js as WGSL): the chunks parse and
//! validate with naga after dfo-render's road edge chunk, in a harness that declares what a terrain program
//! declares, and they carry the JS's tables and dials (conformance/portd-world/edgeglsl.mjs) term for term.

use dfo_render::road_edge::ROAD_EDGE_WGSL;
use dfo_terrain::deepwaters::cap::CLIP_SENTINEL;
use dfo_terrain::edge_wgsl::*;
use dfo_terrain::groundedge::*;
use dfo_terrain::water::PUDDLE_RECORDS;
use serde_json::{json, Value};

const HARNESS: &str = r#"
@group(0) @binding(0) var t_tilemap: texture_2d<u32>;
@group(0) @binding(1) var t_tile_arr: texture_2d_array<f32>;
@group(0) @binding(2) var s_tile: sampler;
const TILE_ROT: array<mat2x2<f32>, 4> = array<mat2x2<f32>, 4>(
  mat2x2<f32>(1.0, 0.0, 0.0, 1.0), mat2x2<f32>(0.0, -1.0, 1.0, 0.0), mat2x2<f32>(-1.0, 0.0, 0.0, -1.0), mat2x2<f32>(0.0, 1.0, -1.0, 0.0));
const TILE_TRANS: array<vec2<f32>, 4> = array<vec2<f32>, 4>(vec2<f32>(0.0, 0.0), vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 1.0), vec2<f32>(1.0, 0.0));
fn road_edge_switch() -> f32 { return 1.0; }
fn ground_edge_switch() -> f32 { return 1.0; }
fn water_bed_switch() -> f32 { return 1.0; }
fn bed_mask(i: u32) -> vec4<u32> { return vec4<u32>(i); }
fn snow_layers() -> u32 { return 0u; }
fn el_decode(c: vec3<f32>) -> vec3<f32> { return c * c; }
"#;

fn fs(decode: &str) -> String {
    format!(
        "@fragment fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {{
  let unwrapped = pos.xy / 4.0;
  var data = re_cell(vec2<i32>(floor(unwrapped)));
  var layer = i32(data >> 2u);
  var t = i32(data & 3u);
  var tile_uv = fract(unwrapped);
  var tuv = tile_uv;
  var gx = dpdx(tuv);
  var gy = dpdy(tuv);
  if (coast_cut(unwrapped, &data, &layer, &t, &tile_uv, &tuv, &gx, &gy)) {{ discard; }}
  var tex = {decode}(textureSampleGrad(t_tile_arr, s_tile, tuv, layer, gx, gy).rgb);
  let g = ground_mix(data, tile_uv, unwrapped);
  let ge = g.on;
  if (ge) {{ tex = mix(ge_base(g.a, tile_uv, gx, gy), ge_base(g.b, tile_uv, gx, gy), g.s); }}
  let snow_c = 0.0;
  {mix}
  return vec4<f32>(tex, 1.0);
}}",
        mix = water_bed_mix(decode)
    )
}

fn validate(decode: &str) {
    let src = [ROAD_EDGE_WGSL, HARNESS, &ground_edge_wgsl(decode), &water_bed_wgsl(), &fs(decode)].join("\n");
    let module = naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{e:?}"));
}

#[test]
fn chunks_validate_with_both_decodes() {
    validate("re_decode");
    validate("el_decode");
}

fn js() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portd-world/edgeglsl.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        panic!("{path} missing: run node conformance/run-all.mjs portd-world");
    };
    serde_json::from_str(&text).unwrap()
}

#[test]
fn the_law_matches_js() {
    let js = js();
    assert_eq!(js["kinds"], json!(pack_ground_kinds(ground_kind_table()).to_vec()));
    assert_eq!(js["soft"], json!(GROUND_EDGE_SOFT));
    assert_eq!(js["wander"], json!(GROUND_EDGE_WANDER.iter().map(|&(c, a)| json!([c, a])).collect::<Vec<_>>()));
    assert_eq!(js["salt"], json!(GROUND_EDGE_SALT));
    assert_eq!(js["coastLine"], json!(COAST_CUT_LINE));
    assert_eq!(js["coastWander"], json!(COAST_CUT_WANDER));
    assert_eq!(js["clip"], json!(CLIP_SENTINEL));
    assert_eq!(js["puddles"], json!(PUDDLE_RECORDS.to_vec()));
    assert_eq!(js["silt"], json!(BED_SILT));
    assert_eq!(js["bedRecord"], json!(BED_RECORD));
    assert_eq!(js["wetMud"], json!([WET_MUD, WET_MUD_SHARE]));
}

/// The numbers of a text in order (a literal's digits, dots and exponent), so the GLSL's and the WGSL's terms can be
/// laid side by side.
fn numbers(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut prev = ' ';
    for ch in s.chars() {
        let starts = ch.is_ascii_digit() && !(prev.is_ascii_alphanumeric() || prev == '_');
        if starts || (!cur.is_empty() && (ch.is_ascii_digit() || ch == '.' || ch == 'e')) {
            cur.push(ch);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        prev = ch;
    }
    out
}
fn between<'a>(s: &'a str, from: &str, to: &str) -> &'a str {
    let a = s.find(from).unwrap_or_else(|| panic!("no {from}")) + from.len();
    &s[a..a + s[a..].find(to).unwrap()]
}

#[test]
fn the_wgsl_carries_the_glsls_terms() {
    let js = js();
    let (glsl, ours) = (js["groundGlsl"].as_str().unwrap(), ground_edge_wgsl("el_decode"));
    // the packed table, the wander's terms, the blend's rim, the cut's line and wander
    assert_eq!(numbers(between(glsl, "uint[128](", ")")), numbers(between(&ours, "array<u32, 128>(", ")")));
    assert_eq!(numbers(between(glsl, "return ", ";\n}")), numbers(between(&ours, "return ", ";\n}")));
    assert_eq!(numbers(between(glsl, "s = smoothstep(", ", c")), numbers(between(&ours, "o.s = smoothstep(", ", c")));
    assert_eq!(numbers(between(glsl, "if (lin + ", ") return")), numbers(between(&ours, "if (lin + ", ") {")));
    assert_eq!(numbers(between(glsl, "if (data != ", "u)")), numbers(between(&ours, "if (*data != ", "u)")));
    // the bed: the puddles, the mask's shares, the silt and the wet mud
    let (bed, ours_bed) = (js["bedGlsl"].as_str().unwrap(), water_bed_wgsl());
    assert_eq!(
        numbers(between(bed, "uint rec = data >> 2u;", "return")),
        numbers(between(&ours_bed, "let rec = data >> 2u;", "{ return"))
    );
    let (mix, ours_mix) = (js["bedMix"].as_str().unwrap(), water_bed_mix("re_decode"));
    assert_eq!(numbers(between(mix, "* vec3(", ");")), numbers(between(&ours_mix, "* vec3<f32>(", ");")));
    assert_eq!(numbers(between(mix, "0.114))) * ", ";")), numbers(between(&ours_mix, "0.114))) * ", ";")));
}
