// Port of src/render/shipFlagPass.js FLAG_VS + FLAG_FS: a ship's flag at her masthead, a sheet of quads nailed at its
// hoist (u 0) and streaming downwind along the fly (u 1). A travelling wave runs from the hoist to the fly, its throw
// growing toward the free edge and with the wind; in a light air the fly bends down toward the staff along an arc, its
// length kept. The normal is the wave's own slope, so the folds catch the sun. Opaque: the shape's cut is discarded,
// both faces draw, a fading ship's share of fragments is cut by the ordered dither. Lit by the frame's ambient, sun and
// moon, fogged as the ground is. Not ported: the Deep Waters fog and the jungle haze (fog.wgsl leaves them out too).
struct Flag {
  top: vec4<f32>,     // uTop, w = uPhase
  fly: vec4<f32>,     // uFly (flat, unit), w = uDissolveCut
  params: vec4<f32>,  // x = uTime (bannerClock), y = uWind 0..1, zw = uSize (fly, hoist)
};
@group(1) @binding(0) var t_tex: texture_2d<f32>;
@group(1) @binding(1) var s_tex: sampler;
@group(2) @binding(0) var<uniform> flag: Flag;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) world_pos: vec3<f32>,
  @location(2) normal: vec3<f32>,
};

const TAU: f32 = 6.283185307179586;

@vertex
fn vs_main(@location(0) a_uv: vec2<f32>) -> VsOut {
  var o: VsOut;
  let u = a_uv.x;
  let v = a_uv.y;
  let size = flag.params.zw;
  let wind = flag.params.y;
  let fly = flag.fly.xyz;
  let up = vec3<f32>(0.0, 1.0, 0.0);
  let side = normalize(cross(up, fly));
  // The arc keeps the cloth's length: it never stretches as it droops.
  let bend = FLAG_SLACK_BEND * (1.0 - wind);
  var reach = u * size.x;
  var droop = 0.0;
  if (bend > 1e-3) {
    reach = sin(bend * u) / bend * size.x;
    droop = (1.0 - cos(bend * u)) / bend * size.x;
  }
  let w = TAU * (flag.params.x * FLAG_WAVE_HZ - u * FLAG_WAVES) + flag.top.w;
  let amp = (0.04 + 0.12 * wind) * size.y;
  let throw_u = u * (0.35 + 0.65 * u);
  let lateral = amp * throw_u * sin(w + v * 0.8);
  // The sheet turns as a whole about her side, so a row below the top edge follows the fly in and is never sheared.
  let turn = bend * u;
  let down = -(sin(turn) * fly + cos(turn) * up);
  let p = flag.top.xyz + fly * reach - up * droop + down * v * size.y + side * lateral;
  let d_lat = amp * ((0.35 + 1.3 * u) * sin(w + v * 0.8) - throw_u * TAU * FLAG_WAVES * cos(w + v * 0.8))
    / max(size.x, 0.1);
  o.normal = normalize(side - fly * d_lat);
  o.uv = a_uv;
  o.world_pos = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

// bayer4 by its bits (orderedDither.js BAYER_GLSL), as world.wgsl has it.
fn bayer4(p: vec2<f32>) -> f32 {
  let x = u32(p.x) & 3u;
  let y = u32(p.y) & 3u;
  let z = x ^ y;
  return f32(((z & 1u) << 3u) | ((y & 1u) << 2u) | (z & 2u) | ((y >> 1u) & 1u)) / 16.0;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  var t = textureSample(t_tex, s_tex, i.uv);
  if (t.a < 0.5) { discard; }   // the shape's cut
  // A fading ship keeps her share of her cloth as of her hull. wgpu's rows run from the top, GL's from the bottom: the
  // same share is cut, the pattern mirrored.
  let cut = flag.fly.w;
  if (cut > 0.0 && bayer4(i.pos.xy) + 0.03125 >= 1.0 - cut) { discard; }
  let rgb = t.rgb / t.a;   // uploaded premultiplied, so its mips do not bleed the cut's colour
  let n = normalize(i.normal);
  let face = abs(dot(n, normalize(frame.light_dir.xyz)));
  let moon = abs(dot(n, normalize(frame.moon_dir.xyz)));
  let lit = rgb * min(vec3<f32>(1.0), frame.ambient.xyz
    + frame.sun_color.xyz * frame.light_dir.w * (0.3 + 0.7 * face)
    + frame.moon_color.xyz * frame.moon_dir.w * (0.3 + 0.7 * moon));
  return vec4<f32>(mix(frame.fog_color.xyz, lit, fog_factor_at(i.world_pos)), 1.0);
}
