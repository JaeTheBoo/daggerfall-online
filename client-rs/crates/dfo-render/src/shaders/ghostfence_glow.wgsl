// Port of src/render/ghostfenceGlow.js FENCE_CURTAIN_VS/FS and FENCE_HALO_VS/FS, with the hiding and the haze they
// share with the volcano's fire (src/render/redMountainFire.js FIRE_GLSL HIDE, NOISE, HAZE; src/render/horizonHaze.js
// HORIZON_HAZE_GLSL, SUMMIT_HOLD_GLSL). One uniform block holds both programs' uniforms. `nearDrawn` reads the clip w
// as a varying (GL's 1 / gl_FragCoord.w). Light is added (ONE, ONE), alpha 0.

struct Glow {
  vp: mat4x4<f32>,
  origin: vec4<f32>,
  morph: vec4<f32>,       // the middle ring's ease: its band's start and end (m), z 1 to ease
  morph_from: vec4<f32>,
  eye: vec4<f32>,
  right: vec4<f32>,
  up: vec4<f32>,
  cone: vec4<f32>,        // the cone's centre (x, z), the land's level at it, w 1 to ask
  depth: vec4<f32>,       // the box the world's depth stands over
  fog_color: vec4<f32>,
  haze: vec4<f32>,        // the world fog's start and end, the ring's rim ramp's start and end
  hold: vec4<f32>,        // the ring's haze hold, its origin's height, the streamed grid's edge
  fog_law: vec4<f32>,     // a weather row's law and density
  haze_from: vec4<f32>,
  misc: vec4<f32>,        // the glow's phase 0..1, the frame's light, a pixel's angle, the far draw's split
  prof: array<vec4<f32>, 32>,
  crown: array<vec4<f32>, 16>,
};
@group(1) @binding(0) var<uniform> g: Glow;

fn foot_of(h: vec3<f32>, xz: vec2<f32>) -> f32 {
  if (h.z > 0.5 && g.morph.z > 0.5) {
    let d = abs(xz - g.morph_from.xz);
    return mix(h.x, h.y, smoothstep(g.morph.x, g.morph.y, max(d.x, d.y)));
  }
  return h.x;
}

fn night_of(light: f32) -> f32 { return 1.0 - 0.70000 * clamp(light, 0.0, 1.0); }

fn prof_at(i: i32) -> f32 { return g.prof[i / 4][i % 4]; }
fn crown_k(i: i32) -> f32 { return g.crown[i / 4][i % 4]; }

fn crown_at(v: vec2<f32>) -> f32 {
  let f = fract(atan2(v.y, v.x) / 6.283185307179586) * 64.0;
  let i = i32(floor(f));
  let j = (i + 1) % 64;
  return mix(crown_k(i), crown_k(j), fract(f));
}

fn cone_at(xz: vec2<f32>) -> f32 {
  let v = xz - g.cone.xy;
  let r = length(v);
  let f = sqrt(r / 97600.0) * 127.0;
  if (f >= 127.0) { return -1e9; }
  let i = i32(floor(f));
  let p = mix(prof_at(i), prof_at(min(i + 1, 127)), fract(f));
  var c = 1.0;
  if (r > 1.0) { c = crown_at(v); }
  if (r >= 2600.0) { return g.cone.z + p * c; }
  let s = (4500.0 - p) / 700.0;
  return g.cone.z + 4500.0 * c * (1.0 - s) + 3800.0 * s;
}

fn under(q: vec3<f32>, m: f32) -> bool { return q.y < cone_at(q.xz) - m; }

fn crest_at(p: vec3<f32>, t: f32, m: f32) -> f32 {
  return mix(g.eye.xyz, p, t).y - (g.cone.z + 4500.0 * crown_at(mix(g.eye.xz, p.xz, t) - g.cone.xy) - m);
}

fn hidden(p: vec3<f32>, margin: f32) -> bool {
  if (g.cone.w < 0.5 || (p.x > g.depth.x && p.x < g.depth.z && p.z > g.depth.y && p.z < g.depth.w)) { return false; }
  let eye = g.eye.xyz;
  let slack = max(0.0, cone_at(eye.xz) - eye.y);
  let o = eye.xz - g.cone.xy;
  let d = p.xz - eye.xz;
  let a = dot(d, d);
  let b = dot(o, d);
  let c0 = dot(o, o);
  if (a < 1.0) { return false; }
  let stop = 1.0 - 300.0 / sqrt(a);
  let far = max(sqrt(c0) - 2600.0, 1.0);
  let disc = b * b - a * (c0 - 510760000.0);
  if (disc <= 0.0) { return false; }
  let s = sqrt(disc);
  let t0 = max((-b - s) / a, 0.0);
  let t1 = min((-b + s) / a, stop);
  if (t1 <= t0) { return false; }
  for (var k = 0; k <= 24; k++) {
    let q = mix(eye, p, mix(t0, t1, f32(k) / 24.0));
    if (under(q, margin + slack * clamp((length(q.xz - g.cone.xy) - 2600.0) / far, 0.0, 1.0))) { return true; }
  }
  let rd = b * b - a * (c0 - 6760000.0);
  if (rd <= 0.0) { return false; }
  let rs = sqrt(rd);
  let ta = (-b - rs) / a;
  let tb = (-b + rs) / a;
  return (ta > 0.0 && ta < stop && crest_at(p, ta, margin) < 0.0) || (tb > 0.0 && tb < stop && crest_at(p, tb, margin) < 0.0);
}

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x), mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
fn fbm(q: vec2<f32>) -> f32 { return 0.55 * vnoise(q) + 0.3 * vnoise(q * 2.03 + 7.1) + 0.15 * vnoise(q * 4.11 + 3.3); }
fn flow(q: vec2<f32>, dir: vec2<f32>, t: f32) -> f32 {
  let p0 = fract(t);
  let p1 = fract(t + 0.5);
  let w = abs(p0 - 0.5) * 2.0;
  return mix(fbm(q - dir * p0), fbm(q - dir * p1 + 17.3), w);
}

fn horizon_haze(d: f32, fog_start: f32, fog_end: f32, rim_start: f32, rim_end: f32, hold: f32) -> f32 {
  let ramp = clamp((d - fog_start) / max(fog_end - fog_start, 1.0), 0.0, 1.0);
  return min(min(ramp, hold) + (1.0 - hold) * smoothstep(rim_start, rim_end, d), 1.0);
}
fn horizon_haze_of(law: vec2<f32>, d: f32, fog_start: f32, fog_end: f32, rim_start: f32, rim_end: f32, hold: f32) -> f32 {
  if (law.x < 0.5) { return horizon_haze(d, fog_start, fog_end, rim_start, rim_end, hold); }
  let f = law.y * d;
  if (law.x > 1.5) { return 1.0 - exp(-f * f); }
  return 1.0 - exp(-f);
}
fn summit_hold_at(hold: f32, alt: f32, d: f32, from_m: f32) -> f32 {
  return hold * (1.0 - 0.7000 * smoothstep(3700.0, 6500.0, alt) * smoothstep(from_m, from_m + 8000.0, d));
}
fn haze_at(d: f32, y: f32) -> f32 {
  return horizon_haze_of(g.fog_law.xy, d, g.haze.x, g.haze.y, g.haze.z, g.haze.w, summit_hold_at(g.hold.x, y - g.hold.y, d, g.hold.z));
}
fn haze_of(p: vec3<f32>) -> f32 { return haze_at(distance(p, g.haze_from.xyz), p.y); }
fn near_drawn(clip_w: f32) -> bool { return clip_w < g.misc.w; }

const GHOST: vec3<f32> = vec3<f32>(0.50000, 1.00000, 0.82000);

struct CurtainOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) side: vec2<f32>,
  @location(1) world: vec3<f32>,
  @location(2) clip_w: f32,
};

@vertex
fn vs_curtain(@location(0) corner: vec4<f32>, @location(1) foot: vec3<f32>) -> CurtainOut {
  var o: CurtainOut;
  if (foot.z > 1.5) { o.pos = vec4<f32>(0.0, 0.0, 2.0, 1.0); return o; }
  var w = g.origin.xyz + vec3<f32>(corner.x, 0.0, corner.y);
  w.y += foot_of(foot, w.xz) + mix(-4.00000, 20.00000, corner.w);
  o.side = corner.zw;
  o.world = w;
  o.pos = g.vp * vec4<f32>(w, 1.0);
  o.clip_w = o.pos.w;
  return o;
}

fn curtain_of(side: vec2<f32>, rise: f32) -> f32 {
  let strands = 0.5 + 0.5 * sin(side.x * 0.8 + rise * 6.0);
  let body = smoothstep(0.08, 0.35, side.y) * (1.0 - smoothstep(0.7, 1.0, side.y));
  return body * (0.2 + 0.8 * smoothstep(0.3, 0.8, rise)) * mix(0.55, 1.0, strands);
}

@fragment
fn fs_curtain(i: CurtainOut) -> @location(0) vec4<f32> {
  let d = distance(i.world, g.eye.xyz);
  let fade = 1.0 - smoothstep(4000.00000, 12000.00000, d);
  if (fade <= 0.0 || near_drawn(i.clip_w) || hidden(i.world, 250.00000)) { discard; }
  let a = curtain_of(i.side, flow(vec2<f32>(i.side.x / 7.0, i.side.y * 2.4), vec2<f32>(0.0, 1.6), g.misc.x));
  return vec4<f32>(GHOST * (a * 0.55000 * night_of(g.misc.y) * fade * (1.0 - haze_of(i.world))), 0.0);
}

struct HaloOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) corner: vec2<f32>,
  @location(1) world: vec3<f32>,
  @location(2) share: f32,
  @location(3) clip_w: f32,
};

@vertex
fn vs_halo(@location(0) corner: vec4<f32>, @location(1) lift: f32, @location(2) foot: vec3<f32>) -> HaloOut {
  var o: HaloOut;
  if (foot.z > 1.5) { o.pos = vec4<f32>(0.0, 0.0, 2.0, 1.0); return o; }
  var c = g.origin.xyz + vec3<f32>(corner.x, 0.0, corner.y);
  c.y += foot_of(foot, c.xz) + lift;
  let r = max(3.20000, distance(c, g.eye.xyz) * g.misc.z * 2.50000);
  o.share = clamp(5.76000 / r, 0.30000, 1.0);
  o.corner = corner.zw;
  o.world = c;
  o.pos = g.vp * vec4<f32>(c + (g.right.xyz * corner.z + g.up.xyz * corner.w) * r, 1.0);
  o.clip_w = o.pos.w;
  return o;
}

@fragment
fn fs_halo(i: HaloOut) -> @location(0) vec4<f32> {
  let q = dot(i.corner, i.corner);
  let d = distance(i.world, g.eye.xyz);
  let fade = 1.0 - smoothstep(12000.00000, 45000.00000, d);
  if (q >= 1.0 || fade <= 0.0 || near_drawn(i.clip_w) || hidden(i.world, 250.00000)) { discard; }
  let a = (1.0 - q) * (1.0 - q) * i.share;
  return vec4<f32>(GHOST * (a * 1.40000 * night_of(g.misc.y) * fade * (1.0 - haze_of(i.world))), 0.0);
}
