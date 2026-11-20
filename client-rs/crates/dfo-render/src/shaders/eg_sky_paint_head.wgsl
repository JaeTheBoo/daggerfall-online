// Port of src/render/eliteGates/egSkyMap.js EG_SKY_PAINT_VS and paintHead(band): every painter's head - its band's
// haze law and colours (the band's air, world/eliteGates/egAtmos.js, written in when the painter is built),
// the noise (render/deadlands.js DEAD_NOISE_GLSL), the octahedral decode (render/superDungeon/sdSky.js SD_OCT_GLSL) and
// the drifts. Departure: the texel is the fragment's own (its position in the map), not the quadrant's uv, so the paint
// and the fetch index the same texel whatever way the target's rows run.
struct Paint {
  t: vec4<f32>,   // x = uTime: the sky's clock, wrapped to the period
};
@group(0) @binding(0) var<uniform> paint: Paint;

const PI: f32 = 3.141592653589793;
const TAU: f32 = 6.283185307179586;
const PERIOD: f32 = 720.0;
const MAP: f32 = 512.0;
const HAZE_UP: f32 = HAZE_UP_V;
const HAZE_DOWN: f32 = HAZE_DOWN_V;
const HAZE_FAR: f32 = HAZE_FAR_V;
const ZEN: vec3<f32> = SKY_ZENITH;
const HOR: vec3<f32> = SKY_HORIZON;
const DEEP: vec3<f32> = SKY_DEEP;
const GLOW: vec3<f32> = SKY_GLOW;

@vertex
fn vs_main(@location(0) a_pos: vec2<f32>) -> @builtin(position) vec4<f32> {
  return vec4<f32>(a_pos, 0.0, 1.0);
}

fn gmod(a: f32, b: f32) -> f32 { return a - b * floor(a / b); }
fn dhash(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
  p3 = p3 + dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
fn dnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(dhash(i), dhash(i + vec2<f32>(1.0, 0.0)), u.x), mix(dhash(i + vec2<f32>(0.0, 1.0)), dhash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
const DROT: mat2x2<f32> = mat2x2<f32>(0.8, -0.6, 0.6, 0.8);
fn dfbm(p_in: vec2<f32>, oct: i32) -> f32 {
  var p = p_in;
  var v = 0.0;
  var a = 0.5;
  for (var k = 0; k < 6; k++) {
    if (k >= oct) { break; }
    v += a * dnoise(p);
    p = DROT * p * 2.03 + 11.7;
    a *= 0.5;
  }
  return v;
}
fn oct_decode(uv: vec2<f32>) -> vec3<f32> {
  let f = uv * 2.0 - 1.0;
  var n = vec3<f32>(f.x, 1.0 - abs(f.x) - abs(f.y), f.y);
  let t = max(-n.y, 0.0);
  n.x += select(t, -t, n.x >= 0.0);
  n.z += select(t, -t, n.z >= 0.0);
  return normalize(n);
}
fn wrap_pi(a: f32) -> f32 { return gmod(a + PI, TAU) - PI; }
// k whole cycles a period, as an angle - every live drift is one
fn spin(k: f32) -> f32 { return TAU * k * paint.t.x / PERIOD; }
// a drift round a closed loop of radius r, k times a period: it comes home
fn orbit(k: f32, r: f32) -> vec2<f32> { let a = spin(k); return vec2<f32>(cos(a), sin(a)) * r; }
// THE ENDLESS FLOW: noise slid along dir by len a cycle, two layers half a cycle apart crossfaded - it never jumps
fn flow_noise(p: vec2<f32>, dir: vec2<f32>, len: f32, k: f32) -> f32 {
  let ph = fract(k * paint.t.x / PERIOD);
  let ph2 = fract(ph + 0.5);
  let a = dnoise(p + dir * ph * len);
  let b = dnoise(p + dir * ph2 * len + 31.7);
  return mix(b, a, 1.0 - abs(2.0 * ph - 1.0));
}
// THE HORIZON LAW: the share of the fog a ray at elevation e keeps - all of it on the line
fn haze_at(e: f32) -> f32 { if (e >= 0.0) { return exp(-e * HAZE_UP); } return exp(e * HAZE_DOWN); }
// a far landmark's: hazier than the sky's own glow at its elevation
fn haze_far(e: f32) -> f32 { return haze_at(e * HAZE_FAR); }
// where a ray meets a deck over the eye or a sea under it (its own units)
fn deck_at(d: vec3<f32>, lift: f32) -> vec2<f32> { return d.xz / (abs(d.y) + lift); }
// four hard steps (the fetch's pixel law dithers between them)
fn band4(k: f32) -> f32 { return floor(clamp(k, 0.0, 1.0) * 4.0 + 0.5) / 4.0; }
// the ash lid's thickness where a ray meets it (the Deadlands' and the Wellhead's)
fn lid_at(p: vec2<f32>) -> f32 {
  let w = vec2<f32>(dfbm(p * 0.45 + 3.1, 3), dfbm(p * 0.45 + 7.7, 3));
  return dfbm(p * 0.85 + w * 1.7, 5);
}

// every painter's foot: the texel's direction, and what it holds - the realm's colour behind the haze (kept in its
// square root) and the share of the fog in front of it
@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
  let cell = floor(pos.xy);
  let c = sky_at(oct_decode((cell + 0.5) / MAP), cell);
  return vec4<f32>(sqrt(max(c.rgb, vec3<f32>(0.0))), c.a);
}
