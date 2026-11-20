// Port of src/render/eliteGates/egMistPass.js EG_MIST_VS + EG_MIST_FS: a sheet of drifting mist, value noise on the
// shared clock posterized through the pixel law, fogged as the world is, premultiplied over what lies under it.
// Departure: the JS draws a sheet a call (its rect, height, alpha and round as uniforms); here a sheet is an instance.
struct Mist {
  color: vec4<f32>,   // uColor
  clock: vec4<f32>,   // x = uTime (seconds % 600), y = uSteps
};
@group(1) @binding(0) var<uniform> mist: Mist;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world_pos: vec3<f32>,
  @location(1) q: vec2<f32>,
  @location(2) @interpolate(flat) sheet: vec2<f32>,   // its alpha, its round
};

@vertex
fn vs_main(@location(0) a_q: vec2<f32>, @location(1) rect: vec4<f32>, @location(2) s: vec4<f32>) -> VsOut {
  var o: VsOut;
  o.q = a_q;
  o.world_pos = vec3<f32>(mix(rect.x, rect.z, a_q.x), s.x, mix(rect.y, rect.w, a_q.y));
  o.sheet = s.yz;
  o.pos = eg_vp() * vec4<f32>(o.world_pos, 1.0);
  return o;
}

fn h21(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vn(p: vec2<f32>) -> f32 {
  let i = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h21(i), h21(i + vec2<f32>(1.0, 0.0)), f.x), mix(h21(i + vec2<f32>(0.0, 1.0)), h21(i + vec2<f32>(1.0, 1.0)), f.x), f.y);
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let t = mist.clock.x;
  let p = i.world_pos.xz * 0.35 + vec2<f32>(t * 0.11, t * 0.07);
  let n = 0.6 * vn(p) + 0.3 * vn(p * 2.3 - t * 0.05) + 0.1 * vn(p * 5.1);
  var rim: f32;
  if (i.sheet.y > 0.5) {
    rim = 1.0 - smoothstep(0.72, 1.0, length(i.q * 2.0 - 1.0));
  } else {
    rim = smoothstep(0.0, 0.08, i.q.x) * smoothstep(0.0, 0.08, 1.0 - i.q.x) * smoothstep(0.0, 0.06, i.q.y) * smoothstep(0.0, 0.06, 1.0 - i.q.y);
  }
  let a = i.sheet.x * rim * (0.62 + 0.3 * n);
  if (a <= 0.004) { discard; }
  let c = sd_pixel(mist.color.rgb * (0.75 + 0.35 * n), floor(i.pos.xy), mist.clock.y) * fog_factor_at(i.world_pos);
  return vec4<f32>(c * a, a);
}
