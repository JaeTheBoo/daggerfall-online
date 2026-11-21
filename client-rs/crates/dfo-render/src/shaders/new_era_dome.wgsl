// Port of src/render/newEraPass.js NEWERA_DOME_VS + NEWERA_DOME_FS: each shock's dome, a unit half-sphere scaled to
// its radius at ground zero, lit at its rim and shimmering, blended.
struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) centre: vec3<f32>,
  @location(2) alpha: f32,
};

@vertex
fn vs_main(@location(0) p: vec3<f32>, @location(1) a: vec4<f32>, @location(2) b: vec4<f32>) -> VsOut {
  var o: VsOut;
  o.centre = a.xyz;
  o.world = a.xyz + p * a.w;
  o.alpha = b.x;
  o.pos = frame.proj * frame.view * vec4<f32>(o.world, 1.0);
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let n = normalize(i.world - i.centre);
  let rim = 1.0 - abs(dot(n, normalize(frame.cam_pos.xyz - i.world)));
  let t = ne.misc.z;
  let shimmer = 0.6 + 0.4 * vn(vec2<f32>(atan2(n.z, n.x) * 9.0 + t * 0.7, n.y * 14.0 - t));
  let a = i.alpha * pow(rim, 3.0) * shimmer;
  if (a <= 0.003) { discard; }
  return vec4<f32>(mix(WHITE, FIRE1, 0.25), a);
}
