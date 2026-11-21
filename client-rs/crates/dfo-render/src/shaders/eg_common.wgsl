// What the Elite Gates' passes share (src/render/orderedDither.js BAYER_GLSL and SD_PIXEL_GLSL, and the fog floor of
// src/world/eliteGates/egLook.js EG_FOG_FLOOR as the line and light shaders read it). Appended after frame.wgsl and
// fog.wgsl, before a pass's own body.

// uVP: the frame's projection over its view.
fn eg_vp() -> mat4x4<f32> {
  return frame.proj * frame.view;
}

// GLSL's mod: the remainder toward minus infinity (WGSL's % truncates).
fn eg_mod(a: f32, b: f32) -> f32 {
  return a - b * floor(a / b);
}

// bayer4: the 4x4 ordered dither by its bits (z = x ^ y; high to low: z's low bit, y's low bit, z's high bit, y's high
// bit). The cell is the screen's pixel; wgpu counts rows from the top where GL counts them from the bottom, so the
// pattern's rows run the other way (the same sixteen levels).
fn bayer4(p: vec2<f32>) -> f32 {
  let x = i32(eg_mod(p.x, 4.0));
  let y = i32(eg_mod(p.y, 4.0));
  let z = x ^ y;
  return f32(((z & 1) << 3u) | ((y & 1) << 2u) | (z & 2) | ((y >> 1u) & 1)) / 16.0;
}

// sdPixel: a colour's brightness (its brightest channel) posterized to `steps` levels through the dither at `cell`.
fn sd_pixel(c: vec3<f32>, cell: vec2<f32>, steps: f32) -> vec3<f32> {
  let l = max(max(c.r, c.g), c.b);
  if (l <= 1e-5) { return vec3<f32>(0.0); }
  let q = floor(l * steps + bayer4(cell) + 0.03125) / steps;
  return c * (q / l);
}

// THE FOG FLOOR: the visibility a Spire signal keeps at its distance from the eye (ff: floor, within, ease).
fn eg_fog_kept(world_pos: vec3<f32>, ff: vec3<f32>) -> f32 {
  let d = distance(world_pos, frame.cam_pos.xyz);
  return ff.x * (1.0 - smoothstep(ff.y, ff.y + ff.z, d));
}
