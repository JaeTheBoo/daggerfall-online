// Port of src/render/renderer.js's screenQuad program (_ensureScreenQuadProgram vs + fs): a picture or a solid
// colour on a pixel rect of the screen - the first-person weapon and hands, the damage flash, the fade. The rect is
// turned into NDC on the CPU (fx.rs); the texture's rows are bottom-up in the store, so the CPU hands v already
// flipped. Kept: the classic cut (alpha < 0.5 discards, the picture's alpha forced to 1, times the colour) and the
// solid's blended alpha. Not ported: the rotation (the town map's) and the opt-in soft-alpha arm (the title logo).
@group(1) @binding(0) var t_tex: texture_2d<f32>;
@group(1) @binding(2) var s_tex: sampler;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(@location(0) ndc: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>) -> VsOut {
  var o: VsOut;
  o.pos = vec4<f32>(ndc, 0.0, 1.0);
  o.uv = uv;
  o.color = color;
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  // Level 0: the JS's screen pictures have no mips. A solid binds plain white.
  let t = textureSampleLevel(t_tex, s_tex, i.uv, 0.0);
  if (t.a < 0.5) { discard; }
  return vec4<f32>(t.rgb, 1.0) * i.color;
}
