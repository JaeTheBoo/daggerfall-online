// Port of src/render/eliteGates/egMotes.js EG_MOTE_LAW_GLSL + EG_MOTES_VS + EG_MOTES_FS: THE AIR - every mote a pure
// function of its seeded draws and the clock, laid in one field anchored at the hall the eye stands in and wrapped
// about the eye, faded at the cell's edge and over the hall's floors; added onto the frame, fogged as the world is.
// Departure: WebGPU draws no point sprites, so a mote is an instanced screen-square quad of the size the JS hands
// gl_PointSize, and its point coordinate is the quad's corner.
struct Motes {
  eye: vec4<f32>,      // uEye: the field is wrapped about it
  anchor: vec4<f32>,   // uAnchor: the eye's hall's origin, the field's
  a: vec4<f32>,        // x = uTime (wrapped), y = uPxPerM, z = uGain, w = uFloors
  vp: vec4<f32>,       // xy = the world image (px)
  floors: array<vec4<f32>, FLOORS_X2>,   // uFloor: two a floor (egMoteFloors)
};
@group(1) @binding(0) var<uniform> motes: Motes;

const PERIOD: f32 = 720.0;
const TAU: f32 = 6.283185307179586;
const CELL: f32 = MOTE_CELL;
const FLOORS_MAX: i32 = FLOORS_N;
const F_UNDER: f32 = F_UNDER_V;
const F_EASE: f32 = F_EASE_V;
const F_MARGIN: f32 = F_MARGIN_V;
const PX_MIN: f32 = PX_MIN_V;
const PX_MAX: f32 = PX_MAX_V;
const PX_SOLID: f32 = PX_SOLID_V;
var<private> KA: array<vec4<f32>, 6> = array<vec4<f32>, 6>(KA_ROWS);   // up or down, its heights, its sway
var<private> KB: array<vec4<f32>, 6> = array<vec4<f32>, 6>(KB_ROWS);   // its lives a period, its size
var<private> KC: array<vec4<f32>, 6> = array<vec4<f32>, 6>(KC_ROWS);   // its sways a life, its wind, hot, breathing
var<private> KD: array<f32, 6> = array<f32, 6>(KD_ROWS);               // glinting
var<private> LO: array<vec3<f32>, 6> = array<vec3<f32>, 6>(LO_ROWS);
var<private> HI: array<vec3<f32>, 6> = array<vec3<f32>, 6>(HI_ROWS);
var<private> GLOW: array<f32, 6> = array<f32, 6>(GLOW_ROWS);

struct Mote {
  p: vec3<f32>,
  size: f32,
  alpha: f32,
  heat: f32,
};

// moteAt: where mote s stands at the clock's T in the field (its anchor's frame), its size, its alpha over its life
// and its warmth
fn mote_at(s: vec4<f32>, t: f32) -> Mote {
  let k = i32(s.x + 0.5);
  let a4 = KA[k];
  let b4 = KB[k];
  let c4 = KC[k];
  let a = s.y;
  let b = s.z;
  let c = s.w;
  let n = floor(b4.x + a * (b4.y - b4.x + 1.0));   // whole lives a period
  let lives = t * n / PERIOD + b;
  let u = fract(lives);
  let life = floor(lives) - n * floor(floor(lives) / n);   // which life (each its own place)
  let px = fract(c * 7.31 + life * 0.618034 + a * 1.37);
  let pz = fract(a * 3.97 + life * 0.414214 + c * 5.13);
  var y: f32;
  if (a4.x > 0.0) { y = mix(a4.y, a4.z, u); } else { y = mix(a4.z, a4.y, u); }
  let ph = u * TAU * c4.x;
  var m: Mote;
  m.size = mix(b4.z, b4.w, c);
  if (c4.z > 0.5) { m.alpha = min(1.0, u * 8.0) * (1.0 - u); } else { m.alpha = min(1.0, u * 8.0) * min(1.0, (1.0 - u) * 6.0); }
  if (c4.z > 0.5) { m.heat = 1.0 - u * u; } else { m.heat = 0.5; }   // a hot one cools as it climbs
  if (c4.w > 0.5) {
    let br = 0.5 + 0.5 * sin(TAU * 24.0 * t / PERIOD + c * TAU);
    m.alpha *= 0.55 + 0.45 * br;
    m.heat = br;
  }
  if (KD[k] > 0.5) {
    var g = max(sin(TAU * 90.0 * t / PERIOD + b * 41.0), 0.0);
    g *= g;
    g *= g;
    m.alpha *= 0.35 + 0.65 * g;
    m.heat = g;
  }
  m.p = vec3<f32>(px * CELL + sin(ph + c * TAU) * a4.w + c4.y * CELL * t / PERIOD, y, pz * CELL + cos(ph * 0.83 + a * TAU) * a4.w * 0.8);
  return m;
}

// floorFade: what the hall's floors leave of a mote at p (the scene's frame)
fn floor_fade(p: vec3<f32>) -> f32 {
  var k = 1.0;
  let nf = i32(motes.a.w + 0.5);
  for (var i = 0; i < FLOORS_MAX; i++) {
    if (i >= nf) { break; }
    let f0 = motes.floors[2 * i];
    let f1 = motes.floors[2 * i + 1];
    var low = f1.z;
    if (f0.x < 0.5) { low = f1.x; } else if (f0.x < 1.5) { low = f1.y; }
    let dy = p.y - f1.z;
    if (p.y < low - F_UNDER || dy > f1.w + F_EASE) { continue; }
    var d: f32;
    if (f0.x < 0.5) {
      d = length(p.xz - f0.yz) - f0.w;
    } else if (f0.x < 1.5) {
      let q = max(f0.yz - p.xz, p.xz - vec2<f32>(f0.w, f1.x));
      d = max(q.x, q.y);
    } else {
      let pa = p.xz - f0.yz;
      let ba = vec2<f32>(f0.w, f1.x) - f0.yz;
      let t = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
      d = length(pa - ba * t) - f1.y;
    }
    if (d > F_MARGIN) { continue; }
    k = min(k, smoothstep(f1.w, f1.w + F_EASE, dy));
  }
  return k;
}

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) heat: f32,
  @location(1) alpha: f32,
  @location(2) @interpolate(flat) kind: f32,
  @location(3) px: f32,
  @location(4) world_pos: vec3<f32>,
  @location(5) q: vec2<f32>,
};

@vertex
fn vs_main(@location(0) corner: vec2<f32>, @location(1) seed: vec4<f32>) -> VsOut {
  var o: VsOut;
  var m = mote_at(seed, motes.a.x);
  // THE FIELD about the eye: the cell it stands in round the eye's, faded at the cell's edge and over the floors
  var w = motes.anchor.xyz + m.p;
  var rel = w.xz - motes.eye.xz;
  rel -= CELL * floor(rel / CELL + 0.5);
  w = vec3<f32>(motes.eye.x + rel.x, w.y, motes.eye.z + rel.y);
  m.alpha *= 1.0 - smoothstep(0.72, 0.98, max(abs(rel.x), abs(rel.y)) / (CELL * 0.5));
  m.alpha *= floor_fade(w);
  o.kind = seed.x;
  o.heat = m.heat;
  o.world_pos = w;
  o.q = corner;
  let cp = eg_vp() * vec4<f32>(w, 1.0);
  let px = m.size * motes.a.y / max(cp.w, 0.1);
  o.px = clamp(px, PX_MIN, PX_MAX);
  o.alpha = m.alpha * clamp(px / PX_MIN, 0.0, 1.0);
  if (o.alpha > 0.002) {
    o.pos = vec4<f32>(cp.xy + corner * o.px / motes.vp.xy * cp.w, cp.zw);
  } else {
    o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);   // a mote with nothing left is no fragment
  }
  return o;
}

// a mote's light over its point, at most 1: a glow's core, body and rim in three steps, a flake's square, and a mote
// drawn PX_SOLID px or less one solid dot
fn mote_shape(q: vec2<f32>, glow: f32, px: f32) -> f32 {
  if (px <= PX_SOLID) { if (glow < 0.5) { return 0.8; } return 1.0; }
  if (glow < 0.5) { if (max(abs(q.x), abs(q.y)) < 0.62) { return 0.8; } return 0.0; }
  let d = dot(q, q);
  if (d < 0.2) { return 1.0; }
  if (d < 0.55) { return 0.5; }
  if (d < 1.0) { return 0.2; }
  return 0.0;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let k = i32(i.kind + 0.5);
  let s = mote_shape(i.q, GLOW[k], i.px);
  if (s <= 0.0 || i.alpha <= 0.002) { discard; }
  return vec4<f32>(mix(LO[k], HI[k], i.heat) * s * i.alpha * fog_factor_at(i.world_pos) * motes.a.z, 1.0);
}
