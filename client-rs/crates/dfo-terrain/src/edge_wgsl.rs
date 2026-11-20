//! The terrain tile program's coast and bed chunks as WGSL: src/render/groundEdgeGlsl.js (the ground's two-kind blend
//! and Deep Waters' coast cut, the WGSL twin of [`crate::groundedge`]) and src/render/waterBedGlsl.js (the silt under
//! clear water, [`crate::bed`]'s face). Each is built from this crate's own tables, as the JS builds its GLSL from the
//! law's, so the GPU and the CPU read one table.
//!
//! A chunk, not a program: it goes after dfo-render's `ROAD_EDGE_WGSL` (its `re_noise`, `re_cell` and `re_decode`), in
//! a program that declares `t_tile_arr: texture_2d_array<f32>` with `s_tile`, `TILE_ROT` / `TILE_TRANS`, and the
//! frame's switches as functions: `ground_edge_switch() -> f32` (uGroundEdge), `water_bed_switch() -> f32` (uWaterBed),
//! `bed_mask(i: u32) -> vec4<u32>` (uBedMask) and `snow_layers() -> u32` (uSnowArr.x).
// shortcut: the terrain programs (renderer.js TERRAIN_FS, the lane's EL_TERRAIN_FS) are not ported, so no program
// includes these chunks yet; naga validates them (tests/portd_edge_wgsl.rs). Splice them in with those programs.

use crate::deepwaters::cap::CLIP_SENTINEL;
use crate::groundedge::{
    ground_kind_table, pack_ground_kinds, COAST_CUT_LINE, COAST_CUT_WANDER, GROUND_EDGE_SALT, GROUND_EDGE_SOFT,
    GROUND_EDGE_WANDER,
};
use crate::water::PUDDLE_RECORDS;

/// The silt: the dirt record's colour times this, under the water (waterBedGlsl.js BED_SILT).
pub const BED_SILT: [f64; 3] = [0.62, 0.6, 0.52];
/// The tileset's dirt record: the bed's texel.
pub const BED_RECORD: u32 = 1;
/// SHORE-SILT: the fringe's wet mud, the silt's grey times this, taken at WET_MUD_SHARE.
pub const WET_MUD: f64 = 0.62;
pub const WET_MUD_SHARE: f64 = 0.8;

/// `ge_wander(p)`: the ground's wander at a pixel-local point, 0 with the switch off (groundWanderGlsl).
pub fn ground_wander_wgsl() -> String {
    let terms: Vec<String> = GROUND_EDGE_WANDER
        .iter()
        .enumerate()
        .map(|(k, (cells, amp))| {
            format!("{amp:?} * (2.0 * re_noise(p, {cells}, {}u) - 1.0)", GROUND_EDGE_SALT + k as u32)
        })
        .collect();
    format!(
        "fn ge_wander(q: vec2<f32>) -> f32 {{
  if (ground_edge_switch() <= 0.0) {{ return 0.0; }}
  let p = max(q, vec2<f32>(0.0));   // the lattice's index is never negative
  return {};
}}",
        terms.join(" + ")
    )
}

/// `GE_KINDS` (the table packed) and `ge_entry(d)`, 0 for no transition (groundKindsGlsl).
pub fn ground_kinds_wgsl() -> String {
    let words: Vec<String> = pack_ground_kinds(ground_kind_table()).iter().map(|w| format!("{w}u")).collect();
    format!(
        "const GE_KINDS: array<u32, 128> = array<u32, 128>({});
fn ge_entry(d: u32) -> u32 {{ return (GE_KINDS[d >> 1u] >> ((d & 1u) * 16u)) & 65535u; }}",
        words.join(", ")
    )
}

/// groundEdgeGlsl: the wander and the table, `ground_mix` (a transition's two kinds and the second's share), `ge_base`
/// (a kind's base record, unturned, at the coordinate's own gradient) and `coast_cut` (the clip variant's: true where
/// the fragment is cut, else a kept point of a clipped tile handed the nearest kept tile's byte, mirrored). `decode` is
/// the lane's decode (`re_decode` for the classic program).
pub fn ground_edge_wgsl(decode: &str) -> String {
    let s = GROUND_EDGE_SOFT;
    format!(
        "{wander}
{kinds}
struct GeMix {{ on: bool, a: u32, b: u32, s: f32 }}
fn ground_mix(d: u32, f: vec2<f32>, p: vec2<f32>) -> GeMix {{
  var o = GeMix(false, 0u, 0u, 0.0);
  if (ground_edge_switch() <= 0.0) {{ return o; }}
  let e = ge_entry(d);
  if (e == 0u) {{ return o; }}
  o.a = (e >> 1u) & 3u; o.b = (e >> 3u) & 3u;
  let m = (e >> 5u) & 15u;
  let c = mix(mix(f32(m & 1u), f32((m >> 1u) & 1u), f.x), mix(f32((m >> 2u) & 1u), f32((m >> 3u) & 1u), f.x), f.y);
  o.s = smoothstep({lo:?}, {hi:?}, c + ge_wander(p));
  o.on = true;
  return o;
}}
fn ge_base(k: u32, f: vec2<f32>, dux: vec2<f32>, duy: vec2<f32>) -> vec3<f32> {{
  return {decode}(textureSampleGrad(t_tile_arr, s_tile, f, i32(k), dux, duy).rgb);
}}
fn ge_mirror(x: f32) -> f32 {{ return select(select(x, 2.0 - x, x > 1.0), -x, x < 0.0); }}
fn coast_cut(p: vec2<f32>, data: ptr<function, u32>, layer: ptr<function, i32>, t: ptr<function, i32>,
    tile_uv: ptr<function, vec2<f32>>, tuv: ptr<function, vec2<f32>>, gx: ptr<function, vec2<f32>>,
    gy: ptr<function, vec2<f32>>) -> bool {{
  if (*data != {clip}u) {{ return false; }}   // a cell the mod kept is never cut
  let c = clamp(vec2<i32>(floor(p)), vec2<i32>(0), vec2<i32>(127));
  let fr = p - vec2<f32>(c);
  let sg = vec2<i32>(select(1, -1, fr.x < 0.5), select(1, -1, fr.y < 0.5));
  let cb = c + vec2<i32>(sg.x, 0);
  let cc = c + vec2<i32>(0, sg.y);
  let cd = c + sg;
  let db = re_cell(cb);
  let dc = re_cell(cc);
  let dd = re_cell(cd);
  let kb = db == {clip}u;
  let kc = dc == {clip}u;
  let kd = dd == {clip}u;
  if (kb && kc && kd) {{ return true; }}
  // the dual square about the nearest tile corner k: q runs 0..1 from the cells' centres west and south of it
  let k = floor(p + 0.5);
  let q = p - (k - 0.5);
  let wxa = select(1.0 - q.x, q.x, f32(c.x) == k.x);
  let wxb = select(1.0 - q.x, q.x, f32(cb.x) == k.x);
  let wya = select(1.0 - q.y, q.y, f32(c.y) == k.y);
  let wyc = select(1.0 - q.y, q.y, f32(cc.y) == k.y);
  let lin = wxa * wya + select(0.0, wxb * wya, kb) + select(0.0, wxa * wyc, kc) + select(0.0, wxb * wyc, kd);
  if (lin + {cw:?} * ge_wander(p) > {line:?}) {{ return true; }}
  // kept: the nearest kept cell across this corner - its x or y neighbour (the nearer edge first), else the diagonal
  let u = min(fr.x, 1.0 - fr.x);
  let v = min(fr.y, 1.0 - fr.y);
  var n = cd;
  var dn = dd;
  if (u <= v) {{
    if (!kb) {{ n = cb; dn = db; }} else if (!kc) {{ n = cc; dn = dc; }}
  }} else {{
    if (!kc) {{ n = cc; dn = dc; }} else if (!kb) {{ n = cb; dn = db; }}
  }}
  // the coordinate's own gradient, back from the cut byte's turn (TILE_ROT is orthonormal), turned by the kept cell's
  let back = transpose(TILE_ROT[*t]);
  let dux = back * *gx;
  let duy = back * *gy;
  *data = dn; *layer = i32(dn >> 2u); *t = i32(dn & 3u);
  let d = p - vec2<f32>(n);
  let l = vec2<f32>(ge_mirror(d.x), ge_mirror(d.y));
  *tile_uv = l; *tuv = TILE_ROT[*t] * l + TILE_TRANS[*t]; *gx = TILE_ROT[*t] * dux; *gy = TILE_ROT[*t] * duy;
  return false;
}}
",
        wander = ground_wander_wgsl(),
        kinds = ground_kinds_wgsl(),
        lo = 0.5 - s,
        hi = 0.5 + s,
        clip = CLIP_SENTINEL,
        cw = COAST_CUT_WANDER,
        line = COAST_CUT_LINE,
    )
}

/// WATER_BED_GLSL: `bed_cover` answers the bed's share at a tile point and, of it, the fringe's (the art's water past
/// the sheet, drawn as wet mud). `tl` is the ground's own texel of the tile (its uv, its layer), `snow_c` the snow's
/// cover, `blended` a tile the ground drew as its two kinds (its line wanders as the sheet's, its art no fringe).
pub fn water_bed_wgsl() -> String {
    let puddles: Vec<String> = PUDDLE_RECORDS.iter().map(|r| format!("rec == {r}u")).collect();
    format!(
        "fn bed_cover(data: u32, f: vec2<f32>, p: vec2<f32>, tl: vec3<f32>, gx: vec2<f32>, gy: vec2<f32>, snow_c: f32,
    blended: bool) -> vec2<f32> {{
  if (water_bed_switch() < 0.5) {{ return vec2<f32>(0.0); }}
  let rec = data >> 2u;
  if ({puddles}) {{ return vec2<f32>(0.0); }}
  let v = bed_mask(data >> 5u);
  let j = (data >> 3u) & 3u;
  let word = select(select(select(v.w, v.z, j == 2u), v.y, j == 1u), v.x, j == 0u);
  let m = (word >> ((data & 7u) * 4u)) & 15u;
  if (m == 0u) {{ return vec2<f32>(0.0); }}
  let c = mix(mix(f32(m & 1u), f32((m >> 1u) & 1u), f.x), mix(f32((m >> 2u) & 1u), f32((m >> 3u) & 1u), f.x), f.y);
  let k = smoothstep(0.3, 0.7, c - select(0.0, ge_wander(p), blended));
  var art = 0.0;
  if (m != 15u && k < 1.0 && !blended) {{
    var a = textureSampleGrad(t_tile_arr, s_tile, tl.xy, i32(tl.z), gx, gy).a;
    if (snow_c > 0.0) {{
      a = mix(a, textureSampleGrad(t_tile_arr, s_tile, tl.xy, i32(tl.z) + i32(snow_layers()), gx, gy).a, snow_c);
    }}
    art = smoothstep(0.3, 0.7, a);
  }}
  return vec2<f32>(max(k, art), max(art - k, 0.0));
}}",
        puddles = puddles.join(" || ")
    )
}

/// waterBedMix: the call site's lines, the bed's texel mixed into `tex` (a `var`), `decode` wrapped round the
/// sample for the lane. The site names `data`, `tile_uv`, `unwrapped`, `tuv`, `layer`, `gx`, `gy`, `snow_c`, `ge`.
pub fn water_bed_mix(decode: &str) -> String {
    let silt: Vec<String> = BED_SILT.iter().map(|v| format!("{v:.2}")).collect();
    format!(
        "let bed_k = bed_cover(data, tile_uv, unwrapped, vec3<f32>(tuv, f32(layer)), gx, gy, snow_c, ge);
  if (bed_k.x > 0.0) {{   // under the water, a bed
    var silt = {decode}(textureSampleGrad(t_tile_arr, s_tile, tuv, {BED_RECORD}, gx, gy).rgb) * vec3<f32>({silt});
    // the fringe past the sheet is wet mud: darker, greyer
    silt = mix(silt, vec3<f32>(dot(silt, vec3<f32>(0.299, 0.587, 0.114))) * {WET_MUD:.2}, {WET_MUD_SHARE:.2} * bed_k.y);
    tex = mix(tex, silt, bed_k.x);
  }}",
        silt = silt.join(", ")
    )
}
