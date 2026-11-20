// Port of src/render/skyRenderer.js SKY_VS + SKY_FS: the classic sky panorama behind the world, a full-screen
// triangle at the far plane. The panorama is the caller's (SKY??.DAT) or the JS's fallback gradient
// (buildFallbackSkyPanorama). Not ported yet: the event's dread grade, the brass air and the jungle haze.
struct Sky {
  clear: vec4<f32>,   // uClear (the panorama's fill colour above the strip), w = uFogMix
  view: vec4<f32>,    // x uYaw, y uPitch, z uTanHalfFov, w uAspect
  span: vec4<f32>,    // x uVSpan: the elevation the strip covers, radians
};
@group(1) @binding(0) var t_sky: texture_2d<f32>;
@group(1) @binding(1) var s_sky: sampler;
@group(1) @binding(2) var<uniform> sky: Sky;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
  // One triangle over the screen (the JS draws a quad of two); at the far plane, so LessEqual passes only the clear.
  let p = vec2<f32>(f32((vi << 1u) & 2u) * 2.0 - 1.0, f32(vi & 2u) * 2.0 - 1.0);
  var o: VsOut;
  o.ndc = p;
  o.pos = vec4<f32>(p, 1.0, 1.0);
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  // The view ray, rotated by pitch (about x) then yaw (about y): fwd = (sin yaw cos pitch, sin pitch, cos yaw cos pitch).
  let ray = normalize(vec3<f32>(i.ndc.x * sky.view.z * sky.view.w, i.ndc.y * sky.view.z, 1.0));
  let cp = cos(sky.view.y);
  let sp = sin(sky.view.y);
  let r1 = vec3<f32>(ray.x, ray.y * cp + ray.z * sp, -ray.y * sp + ray.z * cp);
  let cy = cos(sky.view.x);
  let sy = sin(sky.view.x);
  let dir = vec3<f32>(r1.x * cy + r1.z * sy, r1.y, -r1.x * sy + r1.z * cy);
  let azimuth = atan2(dir.x, dir.z);
  let elevation = asin(clamp(dir.y, -1.0, 1.0));
  let u = fract(azimuth / 6.28318530718);
  let v = elevation / sky.span.x;
  // Sampled before the branch: textureSample needs uniform control flow.
  let strip = textureSample(t_sky, s_sky, vec2<f32>(u, clamp(v, 0.0, 1.0))).rgb;
  let color = select(strip, sky.clear.xyz, v > 1.0);
  return vec4<f32>(mix(color, frame.fog_color.xyz, sky.clear.w), 1.0);
}
