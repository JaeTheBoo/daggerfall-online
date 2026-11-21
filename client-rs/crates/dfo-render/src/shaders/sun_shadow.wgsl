// Port of src/render/shadowPass.js SHADOW_GLSL's sun half (sunCascadeTap, sunShadowTap, sunShadowAt,
// sunShadowSoftAt): the receiver the world and flat programs read the sun map through. Group 3. The lantern cube maps
// are not ported. wgpu's texture rows run from the top, GL's from the bottom: v is 1 - y.
struct SunShadow {
  vp: array<mat4x4<f32>, 3>,   // uSunVP: GL clip depth, as the JS's
  params: vec4<f32>,           // uSunShadowParams: xyz the cascades' radii, w 1 = on
  texel: vec4<f32>,            // uSunTexel: xyz the cascades' texel, metres
  origin: vec4<f32>,           // uSunOrigin: xyz the point the cascades stand about
};
@group(3) @binding(0) var sun_map: texture_depth_2d_array;
@group(3) @binding(1) var sun_cmp: sampler_comparison;
@group(3) @binding(2) var<uniform> sun: SunShadow;

const SUN_SIZE: f32 = SUN_SIZE_F;
const SUN_BIAS: f32 = SUN_BIAS_F;

fn sun_tap(uv: vec2<f32>, c: i32, r: f32) -> f32 {
  return textureSampleCompareLevel(sun_map, sun_cmp, uv, c, r);
}

// Cascade c's lookup at wp; `soft` a flat (the kernel at every distance, kept off its own card by its height h).
fn sun_cascade_tap(c: i32, wp: vec3<f32>, n: vec3<f32>, soft: bool, h: f32) -> f32 {
  let texel = sun.texel[c];
  let vp = sun.vp[c];
  let lp = vp * vec4<f32>(wp + n * texel * 1.5, 1.0);
  let p = lp.xyz / lp.w * 0.5 + 0.5;
  if (p.x < 0.0 || p.x > 1.0 || p.y < 0.0 || p.y > 1.0 || p.z > 1.0) { return 1.0; }
  var r = p.z - SUN_BIAS;
  if (soft && h > 0.0) {
    let zr = vec3<f32>(vp[0][2], vp[1][2], vp[2][2]);
    let zl = length(zr);
    let to_sun = -zr / max(zl, 1e-6);
    let sin_e = max(to_sun.y, 0.0);
    r -= min(SUN_REACH_F * texel * sin_e / max(length(to_sun.xz), 1e-3), max(h - 0.5, 0.0) * sin_e) * 0.5 * zl;
  }
  let uv = vec2<f32>(p.x, 1.0 - p.y);
  if (!soft && c >= SUN_PCF_I) { return sun_tap(uv, c, r); }
  // The 3x3 kernel in four bilinear taps, the same weights (PERF-EXT5).
  let st = uv * SUN_SIZE - 0.5;
  let b = floor(st);
  let f = st - b;
  let wa = 2.0 - f;
  let wb = 1.0 + f;
  let ta = (b - 0.5 + 1.0 / wa) / SUN_SIZE;
  let tb = (b + 1.5 + f / wb) / SUN_SIZE;
  let lit = wa.x * wa.y * sun_tap(vec2<f32>(ta.x, ta.y), c, r) + wb.x * wa.y * sun_tap(vec2<f32>(tb.x, ta.y), c, r)
    + wa.x * wb.y * sun_tap(vec2<f32>(ta.x, tb.y), c, r) + wb.x * wb.y * sun_tap(vec2<f32>(tb.x, tb.y), c, r);
  return lit / 9.0;
}

// The cascades hand over in a band, and the last one fades to lit by distance (LA-SHADOW2).
fn sun_shadow_tap(wp: vec3<f32>, n: vec3<f32>, soft: bool, h: f32) -> f32 {
  if (sun.params.w <= 0.0) { return 1.0; }
  let d = length(wp - sun.origin.xyz);
  var c = 2;
  if (d < sun.params.x * 0.9) { c = 0; } else if (d < sun.params.y * 0.9) { c = 1; }
  let rad = sun.params[c];
  let t = smoothstep(rad * SUN_BAND_LO_F, rad * 0.9, d);
  if (c == 2) {
    if (t >= 1.0) { return 1.0; }
    return mix(sun_cascade_tap(2, wp, n, soft, h), 1.0, t);
  }
  let lit = sun_cascade_tap(c, wp, n, soft, h);
  if (t > 0.0) { return mix(lit, sun_cascade_tap(c + 1, wp, n, soft, h), t); }
  return lit;
}

fn sun_shadow_at(wp: vec3<f32>, n: vec3<f32>) -> f32 { return sun_shadow_tap(wp, n, false, 0.0); }
fn sun_shadow_soft_at(wp: vec3<f32>, n: vec3<f32>, h: f32) -> f32 { return sun_shadow_tap(wp, n, true, h); }
