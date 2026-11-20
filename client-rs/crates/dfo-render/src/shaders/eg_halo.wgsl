// Port of src/render/superDungeon/sdHalo.js SD_HALO_VS + SD_HALO_FS: camera-facing quads added onto the frame, their
// falloff posterized to four steps through the ordered dither, fogged as the world is.
struct Halo {
  gain: vec4<f32>,   // x = uGain
};
@group(1) @binding(0) var<uniform> halo: Halo;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>,
  @location(1) color: vec3<f32>,
  @location(2) world_pos: vec3<f32>,
};

@vertex
fn vs_main(
  @location(0) at: vec3<f32>,
  @location(1) corner: vec2<f32>,
  @location(2) size: f32,
  @location(3) color: vec3<f32>,
) -> VsOut {
  var o: VsOut;
  var c = frame.view * vec4<f32>(at, 1.0);
  c = vec4<f32>(c.xy + corner * size, c.zw);
  o.q = corner;
  o.color = color;
  o.world_pos = at;
  o.pos = frame.proj * c;
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let r = length(i.q);
  if (r >= 1.0) { discard; }
  var k = (1.0 - r) * (1.0 - r);
  k = floor(k * 4.0 + bayer4(i.pos.xy) * 0.85) / 4.0;   // four steps, dithered at their edges
  return vec4<f32>(i.color * k * halo.gain.x * fog_factor_at(i.world_pos), 1.0);
}
