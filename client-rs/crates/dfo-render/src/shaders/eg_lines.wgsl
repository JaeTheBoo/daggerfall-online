// Port of src/render/eliteGates/egLinePass.js EG_LINE_VS + EG_LINE_FS: every segment a screen-width quad placed in the
// vertex stage from its two ends (square caps, cut at the near side when an end is behind the eye), pulled a hair
// toward the eye; THE EDGE LINE gold, a track dashed, a streamer white and throbbing, the trail faint and wide. Every
// line keeps THE FOG FLOOR within its metres, mixed toward the frame's fog colour.
struct Lines {
  view: vec4<f32>,    // xy = uViewport (px), z = uWidth (px), w = uTime (seconds % 60)
  gold: vec4<f32>,    // uGold
  white: vec4<f32>,   // uWhite
  ff: vec4<f32>,      // uFogFloor: floor, within, ease
};
@group(1) @binding(0) var<uniform> lines: Lines;

const KIND_TRACK: i32 = 1;
const KIND_STREAMER: i32 = 2;
const KIND_TRAIL: i32 = 3;
const TRACK_PERIOD: f32 = EG_TRACK_PERIOD;   // two dashes (on and off)
const TRAIL_WIDTH: f32 = EG_TRAIL_WIDTH;
const TRAIL_ALPHA: f32 = EG_TRAIL_ALPHA;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world_pos: vec3<f32>,
  @location(1) along: f32,
  @location(2) @interpolate(flat) kind: i32,
  @location(3) alpha: f32,
};

@vertex
fn vs_main(@location(0) a_a: vec3<f32>, @location(1) a_b: vec3<f32>, @location(2) a_m: vec4<f32>) -> VsOut {
  var o: VsOut;
  let vp = eg_vp();
  var wa = a_a;
  var wb = a_b;
  var ca = vp * vec4<f32>(wa, 1.0);
  var cb = vp * vec4<f32>(wb, 1.0);
  let len = length(wb - wa);
  o.kind = i32(a_m.z + 0.5);
  o.alpha = a_m.w;
  o.along = 0.0;
  o.world_pos = wa;
  let e = 0.01;   // an end behind the eye: the segment cut at the near side
  if ((ca.w < e && cb.w < e) || a_m.w <= 0.0) {
    o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    return o;
  }
  var ka = 0.0;
  var kb = 1.0;
  if (ca.w < e) {
    ka = (e - ca.w) / (cb.w - ca.w); ca = mix(ca, cb, ka); wa = mix(a_a, a_b, ka);
  } else if (cb.w < e) {
    kb = 1.0 - (e - cb.w) / (ca.w - cb.w); cb = mix(ca, cb, kb); wb = mix(a_a, a_b, kb);
  }
  let h = lines.view.xy * 0.5;
  let sa = ca.xy / ca.w * h;
  let sb = cb.xy / cb.w * h;
  var d = sb - sa;
  let l = length(d);
  if (l > 1e-4) { d = d / l; } else { d = vec2<f32>(1.0, 0.0); }
  let n = vec2<f32>(-d.y, d.x);
  let far = a_m.y > 0.5;
  var c = ca;
  if (far) { c = cb; }
  var w = lines.view.z;
  if (o.kind == KIND_STREAMER) { w = w * 0.75; } else if (o.kind == KIND_TRAIL) { w = w * TRAIL_WIDTH; }
  var sgn = -1.0;
  if (far) { sgn = 1.0; }
  let off = (n * a_m.x + d * sgn) * (w * 0.5) / h * c.w;   // square caps: the corners meet
  c = vec4<f32>(c.xy + off, c.z - 0.0004 * c.w, c.w);       // a hair toward the eye
  o.pos = c;
  if (far) { o.world_pos = wb; o.along = kb * len; } else { o.world_pos = wa; o.along = ka * len; }
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  var c = lines.gold.rgb;
  var a = 1.0;
  if (i.kind == KIND_TRACK) {
    if (fract(i.along / TRACK_PERIOD) > 0.5) { discard; }
    c = lines.gold.rgb * 0.85;
  } else if (i.kind == KIND_STREAMER) {
    c = lines.white.rgb;
    a = i.alpha * (0.75 + 0.25 * cos(6.283185307179586 * 2.0 * lines.view.w));
  } else if (i.kind == KIND_TRAIL) {
    a = TRAIL_ALPHA;
  }
  let f = max(fog_factor_at(i.world_pos), eg_fog_kept(i.world_pos, lines.ff.xyz));
  return vec4<f32>(mix(frame.fog_color.rgb, c, f) * a, a);
}
