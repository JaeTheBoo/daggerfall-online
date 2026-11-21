// Port of src/render/fogGlsl.js FOG_GLSL: weatherFogAt / fogFactorAt.
// Not ported yet: the travel view's focus (uFocus, the camera stands in) and the Deep Waters distance fog
// (dwWaterFog, off here). The jungle's haze (hazeGlsl.js hazeAt) multiplies in, as fogFactorAt does.
// hazeGlsl.js hazeMean and hazeAt over frame.jungle_haze.
fn jungle_haze_mean(a: f32, b: f32) -> f32 {
  let lo = min(a, b); let hi = max(a, b);
  if (hi <= 0.0) { return 1.0; }
  let span = hi - lo;
  if (span < 1e-4) { return exp(-max(lo, 0.0)); }
  let lo0 = max(lo, 0.0);
  return ((lo0 - lo) + (exp(-lo0) - exp(-hi))) / span;
}
fn jungle_haze_at(world_pos: vec3<f32>, origin: vec3<f32>) -> f32 {
  let h0 = frame.jungle_haze[0];
  if (frame.jungle_haze[1].x < 0.5) { return 1.0; }
  let run = length(world_pos - origin) - h0.w;
  if (run <= 0.0) { return 1.0; }
  return exp(-h0.x * run * jungle_haze_mean((origin.y - h0.y) * h0.z, (world_pos.y - h0.y) * h0.z));
}
fn fog_factor_at(world_pos: vec3<f32>) -> f32 {
  return weather_fog_at(world_pos) * jungle_haze_at(world_pos, frame.cam_pos.xyz);
}
fn weather_fog_at(world_pos: vec3<f32>) -> f32 {
  let mode = i32(frame.fog.x + 0.5);
  if (mode == 0) { return 1.0; }
  let d = length(world_pos - frame.cam_pos.xyz);
  if (mode == 1) {
    return clamp((frame.fog.z - d) / max(frame.fog.z - frame.fog.y, 1e-4), 0.0, 1.0);
  }
  if (mode == 3) { let f = frame.fog_color.w * d; return exp(-f * f); }
  return exp(-frame.fog_color.w * d);
}
