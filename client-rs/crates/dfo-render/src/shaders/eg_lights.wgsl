// Port of src/render/eliteGates/egLightPass.js EG_LIGHT_VS + EG_LIGHT_FS: the Spire's beams, pillars, rings and glyphs,
// written on the CPU a frame, added over what they stand in (a glyph a little more, so its shape reads). THE FOG FLOOR
// within its metres and a beam's own floor past it; the light is faded with the fog, never mixed toward its colour.
struct Lights {
  a: vec4<f32>,    // x = uTime (seconds % 60), y = uStill, z = uBeamFog, w = uSpent
  ff: vec4<f32>,   // uFogFloor: floor, within, ease
};
@group(1) @binding(0) var<uniform> lights: Lights;

const KIND_BEAM: i32 = 0;
const KIND_PILLAR: i32 = 1;
const KIND_RING: i32 = 2;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world_pos: vec3<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) @interpolate(flat) kind: i32,
  @location(3) @interpolate(flat) x: f32,
  @location(4) col: vec3<f32>,
};

@vertex
fn vs_main(@location(0) p: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) k: vec2<f32>, @location(3) col: vec3<f32>) -> VsOut {
  var o: VsOut;
  o.world_pos = p;
  o.uv = uv;
  o.kind = i32(k.x + 0.5);
  o.x = k.y;
  o.col = col;
  let c = eg_vp() * vec4<f32>(p, 1.0);
  o.pos = vec4<f32>(c.xy, c.z - 0.0004 * c.w, c.w);   // a hair toward the eye: a ring wins over its plate
  return o;
}

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let pa = p - a;
  let ba = b - a;
  let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  return length(pa - ba * h);
}

// a glyph's ink at p (its square from -1 to 1): here a ring, danger a triangle and its bar, mine a diamond, the
// witness's eye an almond and its pupil
fn glyph_ink(p: vec2<f32>, g: f32) -> f32 {
  var d: f32;
  if (g < 0.5) {
    d = abs(length(p) - 0.62);
  } else if (g < 1.5) {
    let a = vec2<f32>(0.0, 0.8);
    let b = vec2<f32>(-0.78, -0.62);
    let c = vec2<f32>(0.78, -0.62);
    d = min(min(seg(p, a, b), seg(p, b, c)), seg(p, c, a));
    d = min(d, seg(p, vec2<f32>(0.0, 0.32), vec2<f32>(0.0, -0.12)));
    d = min(d, length(p - vec2<f32>(0.0, -0.36)) - 0.02);
  } else if (g < 2.5) {
    d = abs(abs(p.x) + abs(p.y) - 0.72) * 0.7071;
  } else {
    let lid = abs(length(vec2<f32>(p.x, abs(p.y) + 0.55)) - 1.05);
    if (abs(p.x) < 0.86) { d = lid; } else { d = 1.0; }
    d = min(d, max(0.0, length(p) - 0.24));
  }
  return 1.0 - smoothstep(0.08, 0.16, d);
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  var intensity: f32;
  var a = 0.0;
  let u = abs(i.uv.x);
  let v = clamp(i.uv.y, 0.0, 1.0);
  if (i.kind == KIND_BEAM) {
    var ripple = 1.0;
    if (lights.a.y <= 0.5) { ripple = 0.88 + 0.12 * sin(v * 24.0 - lights.a.x * 2.4); }
    intensity = (exp(-u * u * 10.0) + 0.35 * (1.0 - u)) * pow(1.0 - v, 1.5) * ripple;
  } else if (i.kind == KIND_PILLAR) {
    intensity = (exp(-u * u * 6.0) + 0.25) * (1.0 - smoothstep(0.8, 1.0, u)) * pow(1.0 - v, 0.7);
  } else if (i.kind == KIND_RING) {
    var lit = lights.a.w;
    if (v <= i.x) { lit = 1.0; }
    intensity = (1.0 - u * u) * lit;
  } else {
    intensity = glyph_ink(i.uv, i.x);
    a = 0.6 * intensity;
  }
  var kept = eg_fog_kept(i.world_pos, lights.ff.xyz);
  if (i.kind == KIND_BEAM) { kept = max(kept, lights.a.z); }
  let f = max(fog_factor_at(i.world_pos), kept);
  return vec4<f32>(i.col * intensity * f, a * f);
}
