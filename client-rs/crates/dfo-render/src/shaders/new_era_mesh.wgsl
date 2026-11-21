// Port of src/render/newEraPass.js NEWERA_MESH_VS + NEWERA_MESH_FS: the gunship and its bombs, lit by the frame's sun
// and ambient, a propeller's disc a dithered blur of four blades.
struct Model {
  m: mat4x4<f32>,   // uModel
};
@group(2) @binding(0) var<uniform> model: Model;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) n: vec3<f32>,
  @location(2) c: vec3<f32>,
  @location(3) uv: vec2<f32>,
};

@vertex
fn vs_main(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) c: vec3<f32>, @location(3) uv: vec2<f32>) -> VsOut {
  var o: VsOut;
  let w = model.m * vec4<f32>(p, 1.0);
  o.world = w.xyz;
  o.n = normalize(mat3x3<f32>(model.m[0].xyz, model.m[1].xyz, model.m[2].xyz) * n);
  o.c = c;
  o.uv = uv;
  o.pos = frame.proj * frame.view * w;
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  var col = i.c;
  if (i.uv.x < 5.0) {
    let r = length(i.uv);
    if (r > 1.0) { discard; }
    let blade = pow(abs(cos(2.0 * (atan2(i.uv.y, i.uv.x) - ne.misc.z * 9.0))), 12.0);
    let cover = (0.16 + 0.5 * blade) * (1.0 - 0.3 * r);
    if (rh(dot(i.pos.xy, vec2<f32>(12.9898, 78.233))) > cover) { discard; }
    col = GUN;
  }
  let n = normalize(i.n);
  var lit = frame.ambient.xyz + vec3<f32>(0.18) + frame.light_dir.w * max(dot(n, frame.light_dir.xyz), 0.0);
  lit *= mix(0.72, 1.0, smoothstep(-0.6, 0.3, n.y));
  return vec4<f32>(mix(frame.fog_color.xyz, col * lit, max(fog_factor_at(i.world), 0.55)), 1.0);
}
