// Port of src/render/rocketPass.js ROCKET_MOUND_VS + ROCKET_MOUND_FS: the mounds, instanced half-ellipsoids rising
// out of the ground, swelling with their jets, lit by the frame's sun and ambient, fogged, depth written.
// a_a: x, the ground, z, radius; a_b: height, seed, its surges' rate, -.
struct Mound {
  params: vec4<f32>,  // x = uRise, y = uJet (0..1), z = uTime
};
@group(1) @binding(0) var<uniform> u: Mound;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world_pos: vec3<f32>,
  @location(1) n: vec3<f32>,
  @location(2) local: vec3<f32>,
  @location(3) seed: f32,
};

@vertex
fn vs_main(@location(0) a_p: vec3<f32>, @location(1) a_a: vec4<f32>, @location(2) a_b: vec4<f32>) -> VsOut {
  var o: VsOut;
  let r = a_a.w;
  let h = a_b.x;
  let swell = 1.0 + 0.07 * u.params.y * (0.5 + 0.5 * sin(u.params.z * a_b.z * 6.2832 + a_b.y * 40.0));
  let p = vec3<f32>(a_p.x * r * swell, a_p.y * h * swell - (1.0 - u.params.x) * (h + 0.4), a_p.z * r * swell);
  o.world_pos = a_a.xyz + p;
  o.n = normalize(vec3<f32>(a_p.x / r, max(a_p.y, 0.0) / h, a_p.z / r));
  o.local = a_p;
  o.seed = a_b.y;
  o.pos = frame.proj * frame.view * vec4<f32>(o.world_pos, 1.0);
  return o;
}

fn rh(n: f32) -> f32 { return fract(sin(n) * 43758.5453); }

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let a = atan2(in.local.z, in.local.x);
  let y = in.local.y + 0.06 * sin(a * 7.0 + in.seed * 30.0);
  var col = mix(ROCKET_MOUND, ROCKET_MOUND_TOP, smoothstep(0.5, 0.8, y));
  col = mix(col, ROCKET_POOP_DARK, smoothstep(0.86, 0.97, in.local.y));   // the vent it shoots from
  col *= 0.85 + 0.3 * rh(floor(a * 9.0) + floor(y * 8.0) * 13.0 + in.seed);   // clods
  let n = normalize(in.n);
  let lit = frame.ambient.xyz + frame.light_dir.w * max(dot(n, frame.light_dir.xyz), 0.0);
  return vec4<f32>(mix(frame.fog_color.xyz, col * lit, fog_factor_at(in.world_pos)), 1.0);
}
