// Port of src/render/farRing.js VS + FS for its landmarks (FarLandmark): a city's low-poly silhouette on the horizon,
// lit by the frame's ambient, sun and moon, its haze the world fog's own ramp held at RING_HAZE_HOLD so the silhouette
// reads through it. Drawn at the far plane (z = w, LessEqual, no depth written) farthest first, so it shows only
// where the streamed world drew nothing.
// Not ported: the ring's relief, sea, canopy, cloud shadow, the middle ring's ease, the summit hold and the rim's close
// into the sky (the ring's own ground, not a landmark's), the jungle haze and the lighting lane's program.
struct Landmark {
  origin: vec4<f32>,  // uOrigin: the landmark pixel's south-west corner in the scene; w = RING_HAZE_HOLD
};
@group(1) @binding(0) var<uniform> lm: Landmark;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) color: vec3<f32>,
  @location(2) world_pos: vec3<f32>,
};

@vertex
fn vs_main(@location(0) a_pos: vec3<f32>, @location(1) a_normal: vec3<f32>, @location(2) a_color: vec3<f32>) -> VsOut {
  var o: VsOut;
  let w = a_pos + lm.origin.xyz;
  o.normal = a_normal;
  o.color = a_color;
  o.world_pos = w;
  o.pos = frame.proj * frame.view * vec4<f32>(w, 1.0);
  // the JS's depthRange(1, 1): every point at the far plane, past the camera's own far too
  if (o.pos.w > 0.0) { o.pos.z = o.pos.w; }
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let n = normalize(i.normal);
  let diff = max(dot(n, frame.light_dir.xyz), 0.0);
  let mdiff = max(dot(n, frame.moon_dir.xyz), 0.0);
  let lit = i.color * (frame.ambient.xyz + frame.sun_color.xyz * (frame.light_dir.w * diff)
    + frame.moon_color.xyz * (frame.moon_dir.w * mdiff));
  let haze = min(1.0 - fog_factor_at(i.world_pos), lm.origin.w);
  return vec4<f32>(mix(lit, frame.fog_color.xyz, haze), 1.0);
}
