// Port of src/render/newEraPass.js NEWERA_SKY_VS + NEWERA_SKY_FS: the sky as it burns, each blast's glow round its
// way, and the cracks that open from NEWERA_SKY_CRACKS ways - one triangle at the far plane, blended over the sky.
struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
  var p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
  var o: VsOut;
  o.ndc = p[vi];
  o.pos = vec4<f32>(p[vi], 1.0, 1.0);
  return o;
}

fn h3(q: vec3<f32>) -> vec3<f32> {
  let p = vec3<f32>(dot(q, vec3<f32>(127.1, 311.7, 74.7)), dot(q, vec3<f32>(269.5, 183.3, 246.1)), dot(q, vec3<f32>(113.5, 271.9, 124.6)));
  return fract(sin(p) * 43758.5453);
}
// the gap between the nearest two cell points: small on a cell's edge, where the sky cracks
fn edge3(p: vec3<f32>) -> f32 {
  let i = floor(p); let f = fract(p);
  var d1 = 9.0; var d2 = 9.0;
  for (var z = -1; z <= 1; z++) {
    for (var y = -1; y <= 1; y++) {
      for (var x = -1; x <= 1; x++) {
        let g = vec3<f32>(f32(x), f32(y), f32(z));
        let d = length(g + h3(i + g) - f);
        if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) { d2 = d; }
      }
    }
  }
  return d2 - d1;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let rot = mat3x3<f32>(frame.view[0].xyz, frame.view[1].xyz, frame.view[2].xyz);
  let dir = normalize(transpose(rot) * vec3<f32>(i.ndc.x / frame.proj[0][0], i.ndc.y / frame.proj[1][1], -1.0));
  let e = clamp(dir.y, 0.0, 1.0);
  var col = mix(BURN, BURN * 0.45, pow(e, 0.6));
  var a = ne.misc.x * 0.55;
  for (var k = 0; k < GLOWS; k++) {
    let g = ne.glows[k].w;
    if (g <= 0.001) { continue; }
    let c = max(dot(dir, ne.glows[k].xyz), 0.0);
    let s = clamp(g * (pow(c, 24.0) + 0.35 * pow(c, 4.0)), 0.0, 1.0);
    let fire = mix(FIRE1, FIRE0, pow(c, 40.0));
    col = mix(col, fire, s / max(a + s, 0.001));
    a = max(a, s);
  }
  let crack = ne.misc.y;
  if (crack > 0.001) {
    var near = 9.0;
    for (var j = 0; j < CRACKS; j++) { near = min(near, acos(clamp(dot(dir, ne.ways[j].xyz), -1.0, 1.0))); }
    let reach = crack * 2.6;
    if (near < reach) {
      let p = dir * 2.6 + ne.offset.xyz + 0.05 * sin(dir.zxy * 23.0 + dir.yzx * 17.0);
      let d = edge3(p);
      let width = min(0.028, 0.004 + (reach - near) * 0.015);
      let core = 1.0 - smoothstep(width * 0.3, width, d);
      let rim = 1.0 - smoothstep(width, width * 2.4, d);
      col = mix(col, vec3<f32>(0.02), rim * (1.0 - core) * 0.85);
      col = mix(col, WHITE, core);
      a = max(a, max(core, rim * 0.7));
    }
  }
  if (a <= 0.002) { discard; }
  return vec4<f32>(col, a);
}
