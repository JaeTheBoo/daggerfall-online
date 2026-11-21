// Port of src/render/auraRing.js AURA_VS + AURA_FS for Dagon's Fire (AURA_LOOK.dagonfire, look 0): the ground's quad
// (the ring of fire, its embers, the cracked stone within and the licks past it) and the flames' low cylinder (tongues,
// flares and sparks). Added onto the frame (ONE, ONE), tested against the world's depth, never writing it, fogged to
// black as the JS adds it. Every rate is whole over AURA_CLOCK_PERIOD, so the wrapped clock never steps.
// Not ported: the other looks (1..20, each its own program in the JS), the Daggerfall-pixel cut (uPixel), the Deep
// Waters fog and the jungle haze.
struct Aura {
  at: vec4<f32>,      // uAt, w = uSeed
  ring: vec4<f32>,    // x uKindle, y uRingR, z uFlameH, w uGroundR
  clock: vec4<f32>,   // x uTime (auraClock), y uLift, z uKind (0 the ground, 1 the flames)
};
@group(1) @binding(0) var<uniform> aura: Aura;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) p: vec2<f32>,
  @location(1) world_pos: vec3<f32>,
};

const TAU: f32 = 6.283185307179586;

@vertex
fn vs_main(@location(0) a_p: vec2<f32>) -> VsOut {
  var o: VsOut;
  var w: vec3<f32>;
  if (aura.clock.z < 0.5) {
    o.p = a_p * aura.ring.w;
    w = aura.at.xyz + vec3<f32>(o.p.x, aura.clock.y, o.p.y);
  } else {
    let a = a_p.x * TAU;
    o.p = a_p;
    w = aura.at.xyz + vec3<f32>(cos(a) * aura.ring.y, aura.clock.y + a_p.y * aura.ring.z, sin(a) * aura.ring.y);
  }
  o.world_pos = w;
  o.pos = frame.proj * frame.view * vec4<f32>(w, 1.0);
  return o;
}

// GLSL's mod: x - y * floor(x / y), never WGSL's truncating %.
fn gmod2(x: vec2<f32>, y: vec2<f32>) -> vec2<f32> { return x - y * floor(x / y); }
fn gmod(x: f32, y: f32) -> f32 { return x - y * floor(x / y); }

fn h21(q: vec2<f32>) -> f32 {
  var p = fract(q * vec2<f32>(123.34, 456.21));
  p = p + dot(p, p + 45.32);
  return fract(p.x * p.y);
}
fn vnoise_p(p: vec2<f32>, per: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  let i0 = gmod2(i, per);
  let i1 = gmod2(i + 1.0, per);
  return mix(mix(h21(i0), h21(vec2<f32>(i1.x, i0.y)), u.x), mix(h21(vec2<f32>(i0.x, i1.y)), h21(i1), u.x), u.y);
}
fn fbm_p(p0: vec2<f32>, per0: vec2<f32>) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var p = p0;
  var per = per0;
  for (var k = 0; k < 4; k++) { s += a * vnoise_p(p, per); p *= 2.0; per *= 2.0; a *= 0.5; }
  return s;
}
// Dagon's fire, by heat (0 cold .. 1 white).
fn fire_ramp(v: f32) -> vec3<f32> {
  var c = mix(vec3<f32>(0.30, 0.015, 0.01), vec3<f32>(0.95, 0.20, 0.03), smoothstep(0.10, 0.45, v));
  c = mix(c, vec3<f32>(1.0, 0.62, 0.12), smoothstep(0.45, 0.75, v));
  return mix(c, vec3<f32>(1.0, 0.95, 0.78), smoothstep(0.82, 1.0, v));
}

fn ground(p: vec2<f32>, t: f32, turn: f32, seed: f32, ring_r: f32, ground_r: f32) -> vec3<f32> {
  let r = length(p);
  let a = atan2(p.y, p.x);
  let u = fract((a + turn) / TAU);
  let flow = fbm_p(vec2<f32>(u * 18.0 + floor(seed * 7.0), r * 3.2 - t * 1.75), vec2<f32>(18.0, 210.0));
  let band = 1.0 - smoothstep(0.0, 0.26, abs(r - ring_r - (flow - 0.5) * 0.16));
  let crest = 0.55 + 0.45 * sin(u * TAU * 7.0 - t * TAU * 1.5);
  let heat = band * (0.35 + 0.65 * flow) * (0.7 + 0.3 * crest);
  var ember = 0.0;
  for (var k = 0; k < 10; k++) {
    let fk = f32(k);
    let s = fract(sin(fk * 91.7 + seed * 13.1) * 43758.5);
    let ea = fk / 10.0 * TAU + turn * (1.0 + floor(s * 3.0)) + s * TAU;
    let er = ring_r + 0.12 * sin(t * TAU * 0.25 * (1.0 + fk * 0.5) + fk);
    let d = length(p - vec2<f32>(cos(ea), sin(ea)) * er);
    ember += exp(-d * d * 900.0) * (0.6 + 0.4 * sin(t * TAU * 1.5 + fk * 3.0));
  }
  let inner = 0.22 * (1.0 - smoothstep(0.0, ring_r, r)) * (0.8 + 0.2 * sin(t * TAU / 3.0 + seed));
  let edge = 1.0 - smoothstep(ground_r - 0.35, ground_r, r);
  let within = smoothstep(0.1, 0.3, r) * (1.0 - smoothstep(ring_r - 0.06, ring_r + 0.02, r));
  let c1 = vnoise_p(vec2<f32>(u * 20.0 + floor(seed * 7.0), r * 6.0 - t * 0.25), vec2<f32>(20.0, 30.0));
  let c2 = vnoise_p(vec2<f32>(u * 44.0 + 3.0, r * 13.0 + t * 0.25), vec2<f32>(44.0, 30.0));
  let seam = max(pow(1.0 - abs(c1 * 2.0 - 1.0), 16.0), 0.55 * pow(1.0 - abs(c2 * 2.0 - 1.0), 22.0));
  let seam_heat = seam * within * (0.3 + 0.7 * smoothstep(0.15, ring_r, r)) * (0.75 + 0.25 * crest);
  let lk = fbm_p(vec2<f32>(u * 36.0 + floor(seed * 3.0), r * 5.0 - t * 1.5), vec2<f32>(36.0, 180.0));
  let out1 = (r - ring_r - 0.1) / 0.3;
  let licks = smoothstep(0.42 + 0.35 * clamp(out1, 0.0, 1.0), 0.75, lk) * step(0.0, out1 + 0.3)
    * (1.0 - smoothstep(0.0, 1.0, out1));
  var col = fire_ramp(clamp(heat * 1.05, 0.0, 1.0)) * heat * 0.95 + vec3<f32>(1.0, 0.72, 0.30) * ember * 1.2
    + vec3<f32>(0.55, 0.08, 0.02) * inner;
  col += fire_ramp(0.42 + 0.35 * seam_heat) * seam_heat * 0.55 + fire_ramp(0.35 + 0.3 * licks) * licks * 0.35;
  return col * edge;
}

fn flames(p: vec2<f32>, t: f32, turn: f32, seed: f32, ring_r: f32, flame_h: f32) -> vec3<f32> {
  let u = fract(p.x + turn / TAU);
  let v = p.y;
  let sway = 0.012 * sin(v * 9.0 + t * TAU * 1.5 + u * TAU * 5.0);
  let n = fbm_p(vec2<f32>((u + sway) * 26.0 + floor(seed * 5.0), v * 1.3 - t * 2.4), vec2<f32>(26.0, 288.0));
  let n2 = vnoise_p(vec2<f32>(u * 60.0, v * 3.0 - t * 4.8), vec2<f32>(60.0, 576.0));
  let f = n * 0.8 + n2 * 0.25;
  var flare = 0.0;
  for (var k = 0; k < 5; k++) {
    let fk = f32(k);
    let h = fract(sin(fk * 47.3 + seed * 11.0) * 43758.5);
    let du = fract(u - (fk + 0.35 * h) / 5.0 + 0.5) - 0.5;
    let beat = pow(max(0.5 + 0.5 * sin(TAU * (t / 5.0 * (1.0 + gmod(fk, 2.0)) + h)), 0.0), 10.0);
    flare = max(flare, beat * exp(-du * du * 900.0));
  }
  let th = 0.28 + v * 0.62 - flare * 0.12;
  let body = smoothstep(th - 0.06, th + 0.10, f);
  let core = smoothstep(th + 0.06, th + 0.25, f);
  let fade = pow(1.0 - v, 1.3);
  let root = 1.0 - smoothstep(0.0, 0.16, v);
  var col = (fire_ramp(0.3 + 0.45 * core + 0.12 * root) * body * (0.8 + 0.1 * root) + vec3<f32>(1.0, 0.8, 0.45) * core * 0.3)
    * fade;
  let circ = TAU * ring_r;
  var sparks = 0.0;
  for (var m = 0; m < 24; m++) {
    let fm = f32(m);
    let h1 = fract(sin(fm * 73.13 + seed * 7.0) * 43758.5453);
    let h2 = fract(sin(fm * 29.71 + 1.9) * 24634.6345);
    let mv = fract(t / 3.0 * (1.0 + gmod(fm, 3.0)) + h2);
    let dm = vec2<f32>((fract(u - h1 + 0.5) - 0.5) * circ + 0.05 * sin(TAU * (mv * 1.5 + h1)), (v - mv * 0.85) * flame_h * 0.6);
    sparks += exp(-dot(dm, dm) / 0.00012) * (1.0 - mv) * smoothstep(0.0, 0.1, mv);
  }
  col += vec3<f32>(1.0, 0.62, 0.18) * sparks * 1.1;
  return col;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let t = aura.clock.x;
  let turn = t * TAU * 0.125;   // AURA_TURN_HZ
  var col: vec3<f32>;
  if (aura.clock.z < 0.5) {
    if (length(i.p) > aura.ring.w) { discard; }
    col = ground(i.p, t, turn, aura.at.w, aura.ring.y, aura.ring.w);
  } else {
    col = flames(i.p, t, turn, aura.at.w, aura.ring.y, aura.ring.z);
  }
  return vec4<f32>(col * aura.ring.x * fog_factor_at(i.world_pos), 1.0);
}
