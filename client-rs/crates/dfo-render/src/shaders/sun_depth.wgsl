// Port of src/render/shadowPass.js's sun replay: the mesh VS + DEPTH_FS / DEPTH_CUT_FS and the flats' bb VS +
// DEPTH_BB_FS, into one cascade layer. The cascade's matrix is the JS's (GL clip depth), mapped to wgpu's 0..1 here.
// Each flat stands as the card it is drawn as (the frame's camera basis), cut where its picture is under half.
// The build (sun_shadow.rs) appends the mesh's or the flat's vertex stage, each with its own block at group 3.
struct Cascade { vp: mat4x4<f32> };
@group(1) @binding(0) var<uniform> cascade: Cascade;
@group(2) @binding(0) var t_tex: texture_2d<f32>;
@group(2) @binding(1) var t_emission: texture_2d<f32>;
@group(2) @binding(2) var s_tex: sampler;

struct DepthOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
};

fn to_clip(world: vec3<f32>) -> vec4<f32> {
  let p = cascade.vp * vec4<f32>(world, 1.0);
  return vec4<f32>(p.x, p.y, 0.5 * p.z + 0.5 * p.w, p.w);
}

@fragment
fn fs_main(i: DepthOut) {
  if (textureSample(t_tex, s_tex, i.uv).a < 0.5) { discard; }
}
