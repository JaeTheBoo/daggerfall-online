// Port of src/render/newEraPass.js NEWERA_GROUND_VS + NEWERA_GROUND_FS: a grid laid on the ground round the traveller,
// cut to the cracks that spread from where they were first seen - a crack along every cell edge, white at its core.
// DEPARTURE: no polygon offset (polygonOffset(-1, -4)); the host lifts the grid 0.25 m as the JS does and the depth
// test is LEQUAL.
struct Ground {
  a: vec4<f32>,   // xy = uAnchor, zw = uOrigin
  b: vec4<f32>,   // x = uCrack, y = uReach, z = uCell
};
@group(2) @binding(0) var<uniform> gr: Ground;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world: vec3<f32>,
};

@vertex
fn vs_main(@location(0) p: vec3<f32>) -> VsOut {
  var o: VsOut;
  o.world = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

fn h2(p: vec2<f32>) -> vec2<f32> {
  return fract(sin(vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)))) * 43758.5453);
}
fn edge2(p: vec2<f32>) -> f32 {
  let n = floor(p); let f = fract(p);
  var mg = vec2<f32>(0.0); var mr = vec2<f32>(0.0);
  var md = 8.0;
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let g = vec2<f32>(f32(i), f32(j));
      let r = g + h2(n + g) - f;
      let d = dot(r, r);
      if (d < md) { md = d; mr = r; mg = g; }
    }
  }
  md = 8.0;
  for (var j = -2; j <= 2; j++) {
    for (var i = -2; i <= 2; i++) {
      let g = mg + vec2<f32>(f32(i), f32(j));
      let r = g + h2(n + g) - f;
      if (dot(mr - r, mr - r) > 0.00001) { md = min(md, dot(0.5 * (mr + r), normalize(r - mr))); }
    }
  }
  return md;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let crack = gr.b.x; let reach = gr.b.y; let cell = gr.b.z;
  let w = i.world.xz + gr.a.xy;
  let dist = length(i.world.xz - gr.a.zw);
  let front = crack * reach * 1.15 - dist + (vn(w * 0.05) - 0.5) * 30.0;
  if (front <= 0.0) { discard; }
  let warp = vec2<f32>(vn(w * 0.15), vn(w * 0.15 + 31.7)) - 0.5;
  let d = edge2((w + warp * 6.0) / cell) * cell;
  let width = min(0.5, 0.06 + front * 0.004) * smoothstep(0.0, 0.35, crack);
  let core = 1.0 - smoothstep(width * 0.35, width, d);
  let rim = 1.0 - smoothstep(width, width * 2.2, d);
  let a = max(core, rim * 0.8) * (1.0 - smoothstep(reach * 0.85, reach, dist));
  if (a <= 0.01) { discard; }
  let col = mix(vec3<f32>(0.05, 0.04, 0.03) * ne.misc.w, WHITE, core);
  return vec4<f32>(mix(frame.fog_color.rgb, col, max(fog_factor_at(i.world), core * 0.8)), a);
}
