// Port of src/render/renderer.js PARTICLE_VS + PARTICLE_FS (MAC-Q, osgParticle's quad): a camera-facing quad of
// half-extent `size` on the view's x and y axes (the rows of the model-view rotation; the model is the identity, as
// drawWorldParticleEffects draws), times the particle's colour with its alpha, cut at uAlphaCut. Unlit by
// construction. DEPARTURE: untextured (uUseTex 0); an effect's picture is not bound.
struct Particles {
  misc: vec4<f32>,   // x = uAlphaCut
};
@group(1) @binding(0) var<uniform> pt: Particles;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(
  @location(0) center: vec3<f32>,
  @location(1) corner: vec2<f32>,
  @location(2) uv: vec2<f32>,
  @location(3) color: vec4<f32>,
  @location(4) size: f32,
) -> VsOut {
  let mv = frame.view;
  let right = normalize(vec3<f32>(mv[0][0], mv[1][0], mv[2][0]));
  let up = normalize(vec3<f32>(mv[0][1], mv[1][1], mv[2][1]));
  let p = center + (right * corner.x + up * corner.y) * size;
  var o: VsOut;
  o.uv = uv;
  o.color = color;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let c = i.color;
  if (pt.misc.x > 0.0 && c.a < pt.misc.x) { discard; }
  return c;
}
