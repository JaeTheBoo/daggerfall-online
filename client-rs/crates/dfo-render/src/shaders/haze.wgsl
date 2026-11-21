// Port of src/render/hazeGlsl.js HAZE_SKY_GLSL (hazeSkyMix, hazeSky): the jungle's haze over the sky, a full-screen
// triangle at the far plane blended over what the sky drew (mix(c, uHazeSky.rgb, hazeSkyMix(dir.y)) is SRC_ALPHA,
// ONE_MINUS_SRC_ALPHA with the mix as alpha), depth tested LEQUAL so only the sky's pixels take it.
// HAZE_LAW_GLSL's hazeAt is here too, for the passes that take it into their fog; this pass's world half is not drawn
// (it needs the depth the frame does not hand a host pass).
struct Haze {
  sky: vec4<f32>,      // uHazeSky: rgb the haze's colour, w its optical depth straight up (0 none)
  law0: vec4<f32>,     // uJungleHaze[0]
  law1: vec4<f32>,     // uJungleHaze[1]
};
@group(1) @binding(0) var<uniform> hz: Haze;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
  var p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
  var o: VsOut;
  o.ndc = p[vi];
  o.pos = vec4<f32>(p[vi], 1.0, 1.0);
  return o;
}

fn haze_mean(a: f32, b: f32) -> f32 {
  let lo = min(a, b); let hi = max(a, b);
  if (hi <= 0.0) { return 1.0; }
  let span = hi - lo;
  if (span < 1e-4) { return exp(-max(lo, 0.0)); }
  let lo0 = max(lo, 0.0);
  return ((lo0 - lo) + (exp(-lo0) - exp(-hi))) / span;
}
fn haze_at(world_pos: vec3<f32>, origin: vec3<f32>) -> f32 {
  if (hz.law1.x < 0.5) { return 1.0; }
  let run = length(world_pos - origin) - hz.law0.w;
  if (run <= 0.0) { return 1.0; }
  let k = hz.law0.z;
  return exp(-hz.law0.x * run * haze_mean((origin.y - hz.law0.y) * k, (world_pos.y - hz.law0.y) * k));
}
fn haze_sky_mix(y: f32) -> f32 {
  if (hz.sky.w <= 0.0) { return 0.0; }
  return 1.0 - exp(-hz.sky.w / max(y, 0.004));
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let rot = mat3x3<f32>(frame.view[0].xyz, frame.view[1].xyz, frame.view[2].xyz);
  let dir = normalize(transpose(rot) * vec3<f32>(i.ndc.x / frame.proj[0][0], i.ndc.y / frame.proj[1][1], -1.0));
  return vec4<f32>(hz.sky.rgb, haze_sky_mix(dir.y));
}
