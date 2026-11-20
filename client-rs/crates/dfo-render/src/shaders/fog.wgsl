// Port of src/render/fogGlsl.js FOG_GLSL: weatherFogAt / fogFactorAt.
// Not ported yet: the travel view's focus (uFocus, the camera stands in), the jungle haze (hazeGlsl.js, a factor of
// 1 here) and the Deep Waters distance fog (dwWaterFog, off here).
fn fog_factor_at(world_pos: vec3<f32>) -> f32 {
  let mode = i32(frame.fog.x + 0.5);
  if (mode == 0) { return 1.0; }
  let d = length(world_pos - frame.cam_pos.xyz);
  if (mode == 1) {
    return clamp((frame.fog.z - d) / max(frame.fog.z - frame.fog.y, 1e-4), 0.0, 1.0);
  }
  if (mode == 3) { let f = frame.fog_color.w * d; return exp(-f * f); }
  return exp(-frame.fog_color.w * d);
}
