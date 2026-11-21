// Port of src/render/bannerPass.js BANNER_VS + BANNER_FS: a guild's banner, a strip of quads hung from its top edge
// that swings out along its face and ripples on the weather's wind. Opaque: the swallowtail's cut is discarded, so it
// writes depth; both faces draw. Lit by the frame's ambient, sun and moon off its own face, fogged as the ground is.
// Not ported: the Deep Waters fog, the jungle haze and the travel focus (fog.wgsl leaves them out too). The picture
// samples through the texture store (nearest, mipped) where the JS uploads a premultiplied canvas with linear mips.
struct Banner {
  top: vec4<f32>,     // uTop, w = uPhase
  right: vec4<f32>,   // uRight
  out_: vec4<f32>,    // uOut
  params: vec4<f32>,  // x = uTime (bannerClock), y = uWind 0..1, zw = uSize (width, height)
};
@group(1) @binding(0) var t_tex: texture_2d<f32>;
@group(1) @binding(1) var t_emission: texture_2d<f32>;
@group(1) @binding(2) var s_tex: sampler;
@group(2) @binding(0) var<uniform> banner: Banner;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) world_pos: vec3<f32>,
};

const TAU: f32 = 6.283185307179586;

@vertex
fn vs_main(@location(0) a_uv: vec2<f32>) -> VsOut {
  var o: VsOut;
  let d = a_uv.y;
  let size = banner.params.zw;
  let t = banner.params.x;
  let wind = banner.params.y;
  let phase = banner.top.w;
  var p = banner.top.xyz + banner.right.xyz * (a_uv.x - 0.5) * size.x - vec3<f32>(0.0, d * size.y, 0.0);
  // Out along its face alone: a swing both ways would take the cloth's foot through the wall it hangs off.
  let swing = 0.5 + 0.5 * sin(t * TAU * BANNER_SWING_HZ + phase + d * 1.6);
  let ripple = 0.5 + 0.5 * sin(t * TAU * BANNER_RIPPLE_HZ + phase * 2.0 + a_uv.x * 5.0 + d * 3.0);
  p += banner.out_.xyz * d * d * size.y * (0.04 + 0.16 * wind) * swing;
  p += banner.out_.xyz * d * (0.015 + 0.05 * wind) * ripple;
  o.uv = a_uv;
  o.world_pos = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  // The store's rows run bottom-up (v = 0 the picture's foot); the cloth's v runs down from its top edge.
  let t = textureSample(t_tex, s_tex, vec2<f32>(i.uv.x, 1.0 - i.uv.y));
  if (t.a < 0.5) { discard; }   // the swallowtail's cut
  let o = normalize(banner.out_.xyz);
  let face = abs(dot(o, normalize(frame.light_dir.xyz)));
  let moon = abs(dot(o, normalize(frame.moon_dir.xyz)));
  let lit = t.rgb * min(vec3<f32>(1.0), frame.ambient.xyz
    + frame.sun_color.xyz * frame.light_dir.w * (0.35 + 0.65 * face)
    + frame.moon_color.xyz * frame.moon_dir.w * (0.35 + 0.65 * moon));
  return vec4<f32>(mix(frame.fog_color.xyz, lit, fog_factor_at(i.world_pos)), 1.0);
}
