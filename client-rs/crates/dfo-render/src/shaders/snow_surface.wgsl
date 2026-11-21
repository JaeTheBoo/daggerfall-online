// The snow's surface (src/render/snowfallGlsl.js SNOW_VS/SNOW_FS as snowfallSurface.js draws a tier), reduced: a tier's
// mesh already risen by the runtime, its coverage a vertex's own, discarded under 0.005 coverage, the mod's white
// lit by the ground's light (the sun's Lambert over the ambient, as the mod lights its snow), fogged.
// DEPARTURE: no masks (dynamic, static, context, far) and no albedo picture: the tracks, the edge fades and the
// compression darkening are not drawn; a path's 3% darkening rides the coverage's w.
struct Snow {
  tint: vec4<f32>,   // rgb the albedo's mean, w unused
};
@group(1) @binding(0) var<uniform> sn: Snow;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) cover: vec2<f32>,
};

@vertex
fn vs_main(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) cover: vec2<f32>) -> VsOut {
  var o: VsOut;
  o.world = p;
  o.normal = n;
  o.cover = cover;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  if (i.cover.x < 0.005) { discard; }
  let n = normalize(i.normal);
  let sun = max(dot(n, normalize(frame.light_dir.xyz)), 0.0) * frame.light_dir.w;
  let moon = max(dot(n, normalize(frame.moon_dir.xyz)), 0.0) * frame.moon_dir.w;
  let albedo = sn.tint.rgb * (1.0 - 0.03 * i.cover.y);
  let lit = albedo * (frame.ambient.rgb + frame.sun_color.rgb * sun + frame.moon_color.rgb * moon);
  return vec4<f32>(mix(frame.fog_color.rgb, lit, fog_factor_at(i.world)), 1.0);
}
