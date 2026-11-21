// Port of src/render/armoryPass.js ARMORY_VS + ARMORY_FS: the Aura Armory's pieces on a body - tubes, cards and decals -
// added onto the frame (the Insignia Armlet covers), depth-tested, never written, fogged, cut to the auras' levels.
// One pipeline a piece: armory_pass.rs sets PIECE (the JS's uPiece constant). Every rate is whole over the auras'
// clock. Takes eg_common.wgsl's bayer4 and aura_pixel.wgsl. Not ported: the armlet's crest picture (uArms), the
// focus and the jungle haze in the fog.
const PIECE: i32 = 0;
const TAU: f32 = 6.283185307179586;
const CARDS: f32 = 12.0;          // ARMORY_CARDS
const CLOCK: f32 = 120.0;         // AURA_CLOCK_PERIOD

struct Armory {
  a: vec4<f32>,        // uA, w = uSeed
  b: vec4<f32>,        // uB, w = uScale
  n: vec4<f32>,        // uN, w = uSize
  u: vec4<f32>,        // uU, w = uGain
  vel: vec4<f32>,      // uVel, w = uFace
  r: vec4<f32>,        // uR, z = uTime, w = uKindle
  misc: vec4<f32>,     // x uMesh, y uPart, z uLift, w uPixel
  clip: vec4<f32>,     // uClip
  right: vec4<f32>,    // uCamRight, w = uMirror
  up: vec4<f32>,       // uCamUp
  ink: vec4<f32>,      // uInk
  field: vec4<f32>,    // uField
  trail: array<vec4<f32>, 8>,
};
@group(1) @binding(0) var<uniform> arm: Armory;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) p: vec2<f32>,
  @location(1) world: vec3<f32>,
  @location(2) s: vec4<f32>,
};

fn gmod(x: f32, y: f32) -> f32 { return x - y * floor(x / y); }
fn gmod2(x: vec2<f32>, y: vec2<f32>) -> vec2<f32> { return x - y * floor(x / y); }
fn seed() -> f32 { return arm.a.w; }
fn scl() -> f32 { return arm.b.w; }
fn t_now() -> f32 { return arm.r.z; }
fn mesh() -> i32 { return i32(arm.misc.x + 0.5); }
fn part() -> i32 { return i32(arm.misc.y + 0.5); }
fn hk(p0: f32) -> f32 { var p = fract(p0 * 0.1031 + seed()); p *= p + 33.33; p *= p + p; return fract(p); }

// the cards' places, piece by piece: card k's centre (xyz) and size (w, 0 for none), and its age, kind and light
fn life_of(k: f32, l: f32) -> vec2<f32> { let x = (t_now() + hk(k + 1.0) * l) / l; return vec2<f32>(fract(x), gmod(floor(x), CLOCK / l)); }
fn ring_out(up: vec3<f32>, ang: f32) -> vec3<f32> {
  let n1 = normalize(arm.n.xyz - up * dot(arm.n.xyz, up));
  let n2 = cross(up, n1);
  return n1 * cos(ang) + n2 * sin(ang);
}
fn card_at(k: f32, info: ptr<function, vec4<f32>>) -> vec4<f32> {
  *info = vec4<f32>(0.0, 0.0, 1.0, 0.0);
  let ua = arm.a.xyz;
  let ub = arm.b.xyz;
  let un = arm.n.xyz;
  let uu = arm.u.xyz;
  let s = scl();
  let t = t_now();
  if (PIECE == 0 || PIECE == 5) {
    if (part() == 1) { *info = vec4<f32>(0.0, 1.0, 1.0, 0.0); return vec4<f32>(ua, arm.n.w * (0.85 + 0.15 * sin(TAU * t / 4.0))); }   // the Origin's spark
    if (PIECE == 0) {   // embers lifting off the horns' points
      let l = 2.0 + gmod(k, 3.0);
      let lf = life_of(k, l);
      let ang = TAU * floor(hk(lf.y * 7.0 + k * 3.1) * 7.0) / 7.0;
      let drift = (cross(uu, un) * sin(k * 1.7 + lf.x * 3.0) + un * cos(k * 2.3 + lf.x * 2.0)) * 0.05 * lf.x;
      *info = vec4<f32>(lf.x, 0.0, 1.0 - lf.x, 0.0);
      return vec4<f32>(ua + ring_out(uu, ang) * arm.r.x * 0.62 + uu * (arm.r.y * 0.85 + lf.x * 0.32 * s) + drift * s, 0.02 * s * (1.0 - 0.5 * lf.x));
    }
    let ang = TAU * (k / CARDS * 1.5 + t / 24.0);   // motes orbiting the halo
    *info = vec4<f32>(0.5, 0.0, 0.6 + 0.4 * sin(TAU * (t / 6.0 + k / 8.0)), 0.0);
    return vec4<f32>(ua + ring_out(uu, ang) * arm.r.x * 1.12 + uu * 0.03 * s * sin(TAU * (t / 6.0 + k / 8.0)), 0.013 * s);
  }
  if (PIECE == 1 || PIECE == 6) {
    if (part() == 1) { *info = vec4<f32>(0.0, 1.0, 1.0, 0.0); return vec4<f32>(ua, arm.n.w); }   // the glow at the heart
    let age = fract(t / 1.0 + seed());
    let beat = gmod(floor(t / 1.0 + seed()), 120.0);
    let ang = TAU * (k / 8.0 + hk(beat + k) * 0.12);
    let right = normalize(cross(uu, un));
    let dir = normalize(right * cos(ang) + uu * sin(ang) * 0.8 + un * 0.9);
    *info = vec4<f32>(age, 0.0, select(0.0, 1.0 - age / 0.7, age < 0.7), 0.0);
    return vec4<f32>(ua + (dir * age * 0.22 + uu * age * age * 0.06) * s, 0.016 * s * (1.0 - age));
  }
  if (PIECE == 2 || PIECE == 7) {
    let l = select(1.5 + 0.5 * gmod(k, 2.0), 2.0 + gmod(k, 3.0), PIECE == 2);
    let lf = life_of(k, l);
    if (PIECE == 2) {   // ash falling off the chains
      let base = mix(ua, ub, hk(lf.y * 5.3 + k * 1.9)) + ring_out(normalize(ub - ua), hk(k + lf.y) * TAU) * arm.r.x;
      *info = vec4<f32>(lf.x, 0.0, 1.0 - lf.x, 0.0);
      return vec4<f32>(base + (vec3<f32>(0.0, -lf.x * 0.42, 0.0) + un * 0.03 * sin(lf.x * 6.0 + k)) * s, 0.015 * s);
    }
    let axis = normalize(ub - ua);   // wisps trailing the bands
    let base = mix(ua, ub, 0.5) + ring_out(axis, TAU * (k / 8.0 + hk(lf.y + k))) * arm.r.x;
    *info = vec4<f32>(lf.x, 0.0, (1.0 - lf.x) * (0.45 + 0.55 * arm.u.w), 0.0);
    return vec4<f32>(base + (-arm.vel.xyz * lf.x * 0.3 + vec3<f32>(0.0, lf.x * 0.12, 0.0)) * s, 0.02 * s * (1.0 - 0.6 * lf.x));
  }
  if (PIECE == 3 && part() == 1) {   // the footfall embers
    let tr = arm.trail[i32(k)];
    if (tr.w < 0.0 || tr.w > 1.0) { return vec4<f32>(0.0); }
    *info = vec4<f32>(tr.w, 2.0, 1.0 - tr.w, 0.0);
    return vec4<f32>(tr.xyz + vec3<f32>(0.0, 0.02, 0.0), 0.07 * s * (1.0 - 0.6 * tr.w));
  }
  if (PIECE == 3 || PIECE == 8) {   // sparks rising off the shins
    let l = 1.0 + gmod(k, 2.0);
    let lf = life_of(k, l);
    let axis = normalize(ub - ua);
    let base = mix(ua, ub, hk(lf.y * 3.7 + k) * 0.7) + ring_out(axis, hk(k * 1.3 + lf.y) * TAU) * arm.r.x * 1.1;
    *info = vec4<f32>(lf.x, 0.0, (1.0 - lf.x) * (0.35 + 0.65 * arm.u.w), 0.0);
    return vec4<f32>(base + vec3<f32>(0.0, lf.x * 0.36, 0.0) * s + un * 0.03 * sin(k + lf.x * 5.0) * s, 0.013 * s);
  }
  return vec4<f32>(0.0);
}

@vertex
fn vs_main(@location(0) ap: vec2<f32>) -> VsOut {
  var o: VsOut;
  let eye = frame.cam_pos.xyz;
  var p: vec3<f32>;
  let ua = arm.a.xyz;
  let ub = arm.b.xyz;
  if (mesh() == 0) {   // a tube round the segment uA..uB, its radius uR.x at uA and uR.y at uB, u = 0 toward uN
    let ax = ub - ua;
    let l = max(length(ax), 1e-4);
    let t = ax / l;
    var n1 = arm.n.xyz - t * dot(arm.n.xyz, t);
    if (length(n1) > 1e-3) { n1 = normalize(n1); } else { n1 = normalize(cross(t, select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), abs(t.y) < 0.9))); }
    let n2 = cross(t, n1);
    let a = ap.x * TAU;
    let nrm = n1 * cos(a) + n2 * sin(a);
    p = ua + ax * ap.y + nrm * mix(arm.r.x, arm.r.y, ap.y);
    o.p = ap;
    o.s = vec4<f32>(dot(nrm, normalize(eye - p)), l, 0.0, 0.0);
  } else {
    let k = floor(ap.x * 0.5);
    let c = vec2<f32>(ap.x - 2.0 * k, ap.y) * 2.0 - 1.0;
    o.p = c;
    if (mesh() == 2) {   // a decal facing uN, its up uU, a half-width uSize
      let right = normalize(cross(arm.u.xyz, arm.n.xyz));
      let up = normalize(cross(arm.n.xyz, right));
      p = ua + (right * c.x + up * c.y) * arm.n.w;
      o.s = vec4<f32>(0.0);
    } else {
      var info: vec4<f32>;
      let cs = card_at(k, &info);
      p = cs.xyz + (arm.right.xyz * c.x + arm.up.xyz * c.y) * cs.w;
      o.s = info;
    }
  }
  p += normalize(eye - p) * arm.misc.z;   // the card law: a sprite's pieces on the card's near side
  o.world = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

var<private> vp: vec2<f32>;
var<private> vs: vec4<f32>;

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
fn fire_ramp(v: f32) -> vec3<f32> {
  var c = mix(vec3<f32>(0.30, 0.015, 0.01), vec3<f32>(0.95, 0.20, 0.03), smoothstep(0.10, 0.45, v));
  c = mix(c, vec3<f32>(1.0, 0.62, 0.12), smoothstep(0.45, 0.75, v));
  return mix(c, vec3<f32>(1.0, 0.95, 0.78), smoothstep(0.82, 1.0, v));
}
fn eternal_ramp(v: f32) -> vec3<f32> {
  var c = mix(vec3<f32>(0.090, 0.043, 0.290), vec3<f32>(0.247, 0.388, 1.000), smoothstep(0.08, 0.4, v));
  c = mix(c, vec3<f32>(0.561, 0.357, 1.000), smoothstep(0.4, 0.65, v));
  c = mix(c, vec3<f32>(0.839, 0.722, 1.000), smoothstep(0.65, 0.85, v));
  return mix(c, vec3<f32>(0.957, 0.933, 1.000), smoothstep(0.85, 1.0, v));
}
fn ramp(v: f32) -> vec3<f32> { if (PIECE < 5) { return fire_ramp(v); } return eternal_ramp(v); }
fn beat_at(ph: f32, c: f32, w: f32) -> f32 { let d = abs(fract(ph - c + 0.5) - 0.5); return exp(-d * d / (w * w)); }
fn heart_beat() -> f32 { let ph = fract(t_now() / 1.0 + seed()); return beat_at(ph, 0.08, 0.07) + 0.6 * beat_at(ph, 0.32, 0.08); }
fn face() -> f32 { return arm.vel.w; }
// a soft round card: an ember, a mote, a spark; a star for the Origin's spark
fn card_light() -> vec3<f32> {
  let d = length(vp);
  if (vs.y > 0.5 && vs.y < 1.5) {
    if (PIECE == 5) {
      let star = max(exp(-abs(vp.x) * 14.0 - abs(vp.y) * 2.6), exp(-abs(vp.y) * 14.0 - abs(vp.x) * 2.6)) + exp(-d * d * 9.0);
      return ramp(0.92) * star * 0.9;
    }
    let g = exp(-d * d * 4.0) * (1.0 - smoothstep(0.7, 1.0, d));
    let beat = select(0.6, heart_beat(), PIECE == 1);
    return ramp(0.55 + 0.2 * beat) * g * (0.18 + 0.22 * beat) * face();
  }
  let e = pow(max(1.0 - d, 0.0), 2.0) * vs.z;
  if (PIECE == 2) { return mix(vec3<f32>(0.1, 0.09, 0.085), fire_ramp(0.62), (1.0 - smoothstep(0.2, 0.75, vs.x))) * e * 0.8; }
  if (vs.y > 1.5) { return fire_ramp(0.85 - 0.55 * vs.x) * e * (0.85 + 0.15 * sin(TAU * (t_now() * 2.0 + vs.x))) * 0.9; }
  return ramp(0.95 - 0.55 * vs.x) * e * select(1.0, face(), PIECE == 1);
}
// two nearest cell distances of a periodic Voronoi lattice
fn cells_p(p: vec2<f32>, per: vec2<f32>) -> vec2<f32> {
  let i = floor(p);
  let f = fract(p);
  var d = vec2<f32>(8.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let g = vec2<f32>(f32(x), f32(y));
      let c = gmod2(i + g, per);
      let e = length(g + vec2<f32>(h21(c), h21(c + 17.3)) * 0.8 + 0.1 - f);
      if (e < d.x) { d = vec2<f32>(e, d.x); } else { d = vec2<f32>(d.x, min(d.y, e)); }
    }
  }
  return d;
}
fn line_at(d: f32, w: f32) -> f32 { return 1.0 - smoothstep(w * 0.4, w, abs(d)); }
fn sq(x: f32) -> f32 { return x * x; }
// the Crown of the Burning Door: a circlet of molten iron, horns of flame over it, the Door at the brow
fn crown_light() -> vec3<f32> {
  let u = vp.x;
  let v = vp.y;
  let t = t_now();
  let n = fbm_p(vec2<f32>(u * 28.0, v * 2.5 - t * 2.4), vec2<f32>(28.0, 288.0));
  let uf = abs(fract(u + 0.5) - 0.5);
  if (part() == 0) {
    let rims = exp(-sq((v - 0.14) / 0.08)) + exp(-sq((v - 0.86) / 0.08));
    let rivet = pow(max(cos(TAU * 14.0 * u), 0.0), 30.0) * exp(-sq((v - 0.5) / 0.14)) * smoothstep(0.03, 0.06, uf);
    let gd = abs(fract(u - t / 4.0 + 0.5) - 0.5);
    let glint = exp(-gd * gd * 900.0) * (0.4 + 0.6 * rims);
    let key = exp(-sq(uf / 0.025)) * (1.0 - smoothstep(0.6, 1.0, v));
    let heat = 0.28 + 0.16 * n + 0.42 * rims + 0.5 * rivet + 0.45 * glint + 0.4 * key;
    return fire_ramp(clamp(heat, 0.0, 1.0)) * (0.55 + 0.45 * (1.0 - abs(vs.x))) * (0.35 + 0.65 * smoothstep(0.25, 0.6, heat));
  }
  let circ = TAU * (0.133 - 0.058 * v);
  let y = v * 0.27;
  let x = uf * circ;
  let wob = (n - 0.5) * 0.35 * v;
  let d_t = abs(fract(u * 7.0 + 0.5 + wob) - 0.5) / 7.0;
  let d_s = abs(fract(u * 7.0 + wob) - 0.5) / 7.0;
  let h_t = 0.8 + 0.2 * vnoise_p(vec2<f32>(floor(u * 7.0 + 0.5), t * 1.5), vec2<f32>(7.0, 180.0));
  let h_s = 0.42 + 0.14 * vnoise_p(vec2<f32>(floor(u * 7.0) + 11.0, t * 1.5), vec2<f32>(7.0, 180.0));
  let w_t = 0.034 * pow(max(1.0 - v / h_t, 0.0), 0.75) + 0.002;
  let w_s = 0.026 * pow(max(1.0 - v / h_s, 0.0), 0.8) + 0.002;
  let tall = (1.0 - smoothstep(w_t * 0.25, w_t, d_t)) * step(v, h_t) * smoothstep(0.05, 0.09, x);
  let stub = (1.0 - smoothstep(w_s * 0.25, w_s, d_s)) * step(v, h_s);
  let core = max(tall * (1.0 - smoothstep(0.0, w_t * 0.45, d_t)), stub * (1.0 - smoothstep(0.0, w_s * 0.45, d_s)));
  let low = (1.0 - smoothstep(0.0, 0.32, v)) * (0.35 + 0.65 * n);
  var heat = max(max(tall * (0.82 - 0.62 * v / h_t), stub * (0.72 - 0.55 * v / h_s)) * (0.75 + 0.3 * n) + 0.22 * core, low * 0.6);
  let jamb = 0.042 * select(pow(max(1.0 - (y - 0.09) / 0.08, 0.0), 0.6), 1.0, y < 0.09);
  let fr = line_at(x - jamb, 0.007) * step(y, 0.17) + line_at(y - 0.006, 0.006) * step(x, 0.042);
  let inside = step(x, jamb) * step(y, 0.17);
  let swirl = fbm_p(vec2<f32>(u * 56.0 + v * 6.0, v * 5.0 - t * 2.4), vec2<f32>(56.0, 288.0));
  heat = max(heat * (1.0 - inside), max(fr * (0.88 + 0.12 * n), inside * (0.25 + 0.55 * swirl * swirl)));
  return fire_ramp(clamp(heat, 0.0, 1.0)) * smoothstep(0.02, 0.15, heat) * 0.85;
}
// the Ember Heart: a coal crusted in plates, molten in their cracks, beating; veins of fire across the ribs
fn heart_light() -> vec3<f32> {
  let r = length(vp);
  let a = atan2(vp.y, vp.x) / TAU + 0.5;
  let beat = heart_beat();
  let coal = 1.0 - smoothstep(0.08, 0.36, r);
  let cd = cells_p(vec2<f32>(a * 9.0, r * 7.0), vec2<f32>(9.0, 64.0));
  let crack = 1.0 - smoothstep(0.02, 0.1, cd.y - cd.x);
  let plate = 0.32 + 0.18 * vnoise_p(vec2<f32>(a * 24.0, r * 6.0), vec2<f32>(24.0, 64.0));
  let coal_heat = mix(plate * (0.7 + 0.3 * beat), 0.72 + 0.28 * beat, crack) + 0.35 * (1.0 - smoothstep(0.0, 0.14, r)) * beat;
  let ridge = 1.0 - abs(2.0 * vnoise_p(vec2<f32>(a * 9.0, r * 4.0 + 3.0), vec2<f32>(9.0, 64.0)) - 1.0);
  let fine = 1.0 - abs(2.0 * vnoise_p(vec2<f32>(a * 23.0, r * 9.0 + 7.0), vec2<f32>(23.0, 128.0)) - 1.0);
  let reach = (1.0 - smoothstep(0.3, 0.98, r)) * smoothstep(0.14, 0.32, r);
  let veins = pow(ridge, 9.0) * reach;
  let caps = pow(fine, 22.0) * (1.0 - smoothstep(0.35, 0.9, r)) * smoothstep(0.2, 0.4, r);
  let wave = pow(0.5 + 0.5 * cos(TAU * (r * 1.6 - t_now() / 1.0 - seed())), 3.0);
  let rib_y = vp.y + 0.42 * vp.x * vp.x;
  let ribs = exp(-sq((fract(rib_y * 3.4) - 0.5) / 0.05)) * smoothstep(0.32, 0.55, abs(vp.x)) * (1.0 - smoothstep(0.75, 0.95, r));
  let heat = max(coal * coal_heat, max(veins * (0.3 + 0.45 * wave + 0.25 * beat), max(caps * (0.22 + 0.4 * wave), ribs * wave * 0.32)));
  return fire_ramp(heat) * smoothstep(0.03, 0.12, heat) * face() * 0.92;
}
// the Ashbound Bracers: a chain of iron wound round the limb, molten inside, a fire running along it
fn chain_light() -> vec3<f32> {
  let u = vp.x;
  let v = vp.y;
  let l = vs.y;
  let turns = max(1.0, floor(l / 0.075));
  let p = u + v * turns;
  let across = fract(p) - 0.5;
  let s = (u - floor(p)) * 14.0;
  let le = s - 2.0 * floor(s * 0.5 + 0.5);
  let lo = s - 1.0 - 2.0 * floor((s - 1.0) * 0.5 + 0.5);
  let ed = length(vec2<f32>(le / 1.05, across / 0.36));
  let ring = line_at(ed - 0.8, 0.22);
  let rim = line_at(ed - 0.8, 0.08);
  let bar = (1.0 - smoothstep(0.06, 0.11, abs(across))) * (1.0 - smoothstep(0.7, 0.9, abs(lo)));
  let link = floor(s * 0.5 + 0.5) * 2.0 + select(0.0, 1.0, bar > ring);
  let cool = step(0.84, h21(vec2<f32>(link, floor(p))));
  let run = 0.5 + 0.5 * cos(TAU * (s / 28.0 - t_now() / 2.0));
  let n = vnoise_p(vec2<f32>(u * 16.0, v * 8.0 - t_now() * 1.5), vec2<f32>(16.0, 180.0));
  let chain = max(ring, bar);
  let heat = chain * mix(0.42 + 0.3 * run + 0.18 * n, 0.24 + 0.06 * n, cool) + 0.22 * max(rim, bar * 0.7) * (1.0 - cool) + 0.05 * n;
  return fire_ramp(clamp(heat, 0.0, 1.0)) * (chain * 1.1 + 0.06 * n) * (0.6 + 0.4 * (1.0 - abs(vs.x)));
}
// Cinderstride: cracked coal at the ankle and sheets of flame up the shin. Eternal Greaves: blue-violet flame under a
// lattice of light, a band at the knee with the Origin's spark
fn leg_light() -> vec3<f32> {
  let u = vp.x;
  let v = vp.y;
  let t = t_now();
  let eternal = PIECE == 8;
  let twist = select(0.0, v * 0.6, eternal);
  let n = fbm_p(vec2<f32>((u + twist) * 20.0, v * 2.0 - t * 2.4), vec2<f32>(20.0, 288.0));
  let n2 = fbm_p(vec2<f32>((u - twist) * 13.0 + 5.0, v * 1.5 - t * 2.4), vec2<f32>(13.0, 288.0));
  let tongues = pow(0.5 + 0.5 * cos(TAU * ((u + twist) * 7.0 + n * 0.6)), 1.5);
  let h = select(0.72, 0.95, eternal) * (0.42 + 0.5 * tongues * n + 0.3 * n);
  let h2 = select(0.55, 0.7, eternal) * (0.4 + 0.6 * n2);
  let edge = h - v;
  let edge2 = h2 - v;
  let flame = smoothstep(0.0, 0.12, edge) * smoothstep(0.0, 0.14, v);
  let flame2 = smoothstep(0.0, 0.1, edge2) * smoothstep(0.0, 0.14, v) * 0.55;
  let core = pow(tongues, 3.0) * smoothstep(0.1, 0.4, edge) * 0.25;
  let top = select(0.95, 0.68, eternal);
  let heat = clamp(max(edge / max(h, 0.05) * select(1.05, 0.8, eternal) + 0.15 * n + core, edge2 / max(h2, 0.05) * 0.7), 0.0, top);
  var c = ramp(heat) * max(flame, flame2) * select(0.8, 0.6, eternal);
  if (!eternal) {
    let cd = cells_p(vec2<f32>(u * 26.0, v * 9.0), vec2<f32>(26.0, 64.0));
    let ring = exp(-sq((v - 0.17) / 0.05));
    let crack = 1.0 - smoothstep(0.02, 0.09, cd.y - cd.x);
    c += fire_ramp(0.3 + 0.55 * crack + 0.12 * n) * ring * (0.3 + 0.7 * crack) * 0.7;
  } else {
    let l1 = line_at(fract(u * 3.0 + v * 2.2 + 0.5) - 0.5, 0.035);
    let l2 = line_at(fract(u * 3.0 - v * 2.2 + 0.5) - 0.5, 0.035);
    let lattice = max(l1, l2) * smoothstep(0.12, 0.2, v) * (1.0 - smoothstep(0.82, 0.88, v));
    let knee = line_at(v - 0.9, 0.035);
    let uf = abs(fract(u + 0.5) - 0.5);
    let star = exp(-sq(uf / 0.012) - sq((v - 0.9) / 0.09) * 0.4) + exp(-sq(uf / 0.05) - sq((v - 0.9) / 0.02));
    let dd = abs(fract(u * 3.0 + v * 2.2 - t / 6.0 + 0.5) - 0.5);
    c += eternal_ramp(0.58 + 0.2 * exp(-dd * dd * 60.0)) * lattice * 0.38 + eternal_ramp(0.6) * knee * 0.45 + eternal_ramp(0.85) * min(star, 1.0) * 0.5;
  }
  return c;
}
// the Eternal Halo's band of blue-violet fire with runes and a comet; the Eternal Armlets' band low on the arm
fn ring_light() -> vec3<f32> {
  let u = vp.x;
  let v = vp.y;
  let t = t_now();
  let n = fbm_p(vec2<f32>(u * 40.0, v * 2.0 - t * 2.4), vec2<f32>(40.0, 288.0));
  let s = fract(u - t / 6.0);
  let comet = exp(-s * 14.0) * 0.85 + exp(-sq(min(s, 1.0 - s) / 0.012)) * 0.6;
  if (PIECE == 5) {
    let rims = line_at(v - 0.12, 0.1) + line_at(v - 0.88, 0.1);
    let g = floor(u * 36.0);
    let gx = fract(u * 36.0) - 0.5;
    let gy = v - 0.5;
    let kind = floor(h21(vec2<f32>(g, 3.0)) * 3.0);
    var rune: f32;
    if (kind < 1.0) { rune = line_at(gx, 0.09) * (1.0 - smoothstep(0.18, 0.26, abs(gy))); }
    else if (kind < 2.0) { rune = line_at(abs(gx) * 1.6 + abs(gy) - 0.28, 0.07); }
    else { rune = exp(-(gx * gx + gy * gy) / 0.006); }
    let heat = 0.26 + 0.2 * n + 0.32 * rims + 0.34 * rune + 0.5 * comet;
    return eternal_ramp(clamp(heat, 0.0, 1.0)) * (0.45 + 0.55 * (1.0 - abs(vs.x))) * 0.85;
  }
  let band_v = v / 0.4;
  let in_band = step(v, 0.4);
  let rims = line_at(band_v - 0.12, 0.12) + line_at(band_v - 0.88, 0.12);
  let dx = abs(fract(u * 16.0) - 0.5);
  let diamond = line_at(dx * 1.5 + abs(band_v - 0.5) - 0.32, 0.08);
  let band = in_band * (0.22 + 0.18 * n + 0.38 * rims + 0.32 * diamond + 0.42 * comet);
  let flick = smoothstep(0.36, 0.44, v) * (1.0 - smoothstep(0.44, 0.66 + 0.34 * n, v));
  let heat = max(band, flick * (0.3 + 0.32 * n + 0.3 * comet));
  return eternal_ramp(clamp(heat, 0.0, 0.9)) * max(in_band, flick) * (0.45 + 0.55 * (1.0 - abs(vs.x))) * 0.62;
}
// the Eternal Sigil: the Origin's ouroboros round the spark, runes inside, rays turning, ticks at the rim
fn sigil_light() -> vec3<f32> {
  let r = length(vp);
  let a = atan2(vp.y, vp.x) / TAU + 0.5;
  let t = t_now();
  let ga = fract(a - 0.25 + 0.5) - 0.5;
  let head = exp(-sq((ga - 0.06) / 0.03));
  let taper = (1.0 - smoothstep(-0.22, -0.02, ga)) * step(ga, 0.0) + step(0.0, ga);
  let w = 0.055 * (0.35 + 0.65 * taper + 0.7 * head) * step(0.012, abs(ga) + step(0.0, ga) * 0.02);
  let across = (r - 0.62) / max(w, 1e-3);
  let body = 1.0 - smoothstep(0.7, 1.0, abs(across));
  let tt = a * 48.0;
  let sx = fract(tt) - 0.5;
  let scale = line_at(across - (-0.6 + 1.1 * (1.0 - 4.0 * sx * sx)), 0.2) * body;
  let edge_l = line_at(abs(across) - 0.85, 0.2) * body;
  let eye = exp(-(sq((ga - 0.075) * 3.9 / 0.08) + sq((across - 0.35) / 0.25)));
  let dd = abs(fract(a - t / 8.0 + 0.5) - 0.5);
  let run = exp(-dd * dd * 120.0);
  let ring = body * (0.32 + 0.3 * run) + scale * 0.32 + edge_l * 0.35 + eye * 1.1;
  let ticks = exp(-sq((r - 0.82) / 0.03)) * pow(max(cos(TAU * 12.0 * a), 0.0), 24.0);
  let rg = floor(a * 24.0);
  let rx = fract(a * 24.0) - 0.5;
  let ry = (r - 0.44) / 0.05;
  var rune: f32;
  if (h21(vec2<f32>(rg, 9.0)) < 0.5) { rune = line_at(rx, 0.12) * (1.0 - smoothstep(0.6, 0.9, abs(ry))); }
  else { rune = line_at(abs(rx) * 1.4 + abs(ry) * 0.5 - 0.3, 0.1); }
  let runes = rune * (1.0 - smoothstep(0.9, 1.3, abs(ry)));
  let ra = fract(a * 8.0 + t / 24.0) - 0.5;
  let rays = exp(-sq(ra / 0.02)) * smoothstep(0.08, 0.16, r) * (1.0 - smoothstep(0.2, 0.36, r));
  let star = max(exp(-abs(vp.x) * 16.0 - abs(vp.y) * 3.5), exp(-abs(vp.y) * 16.0 - abs(vp.x) * 3.5)) * (1.0 - smoothstep(0.0, 0.5, r));
  let heat = ring + ticks * 0.6 + runes * 0.4 + rays * 0.35 + star * (0.75 + 0.25 * sin(TAU * t / 4.0));
  return eternal_ramp(0.3 + 0.7 * min(heat, 1.0)) * min(heat, 1.2) * face() * 0.85;
}
// the Crystal Spurs: a cone of crystal, six facets lit by the eye, its colour turning through the prism
fn prism(h: f32) -> vec3<f32> {
  let x = fract(h) * 3.0;
  let a = vec3<f32>(0.550, 0.320, 1.000);
  let b = vec3<f32>(0.220, 0.850, 0.950);
  let c = vec3<f32>(1.000, 0.380, 0.720);
  if (x < 1.0) { return mix(a, b, smoothstep(0.0, 1.0, x)); }
  if (x < 2.0) { return mix(b, c, smoothstep(1.0, 2.0, x)); }
  return mix(c, a, smoothstep(2.0, 3.0, x));
}
fn crystal_light() -> vec3<f32> {
  let f = vp.x * 6.0;
  let facet = floor(f);
  let lit = 0.3 + 0.7 * clamp(vs.x, 0.0, 1.0) * (0.75 + 0.25 * sin(facet * 2.1 + 1.3));
  let edge = line_at(min(fract(f), 1.0 - fract(f)), 0.08);
  let h = t_now() / 20.0 + seed() + f32(part()) * 0.17 + vp.y * 0.35;
  let tip = smoothstep(0.5, 1.0, vp.y);
  let run = fract(t_now() / 5.0 + f32(part()) * 0.29);
  let g = (vp.y - run * 1.4 + 0.2) / 0.08;
  let glint = exp(-g * g) * edge;
  return (prism(h) * (lit * (0.45 + 0.55 * tip) + edge * 0.25) + vec3<f32>(1.0) * glint * 0.6) * 0.85;
}
// the Insignia Armlet: a gilt band with the guild's field and ink, and a soft glow of the ink where the crest stands
fn insignia_light() -> vec4<f32> {
  let t = t_now();
  if (mesh() == 0) {
    if (vs.x < -0.05) { discard; }   // the band's far side, behind the arm
    let shade = 0.45 + 0.55 * clamp(vs.x, 0.0, 1.0);
    let y = vp.y;
    let rim = clamp(step(y, 0.24) + step(0.76, y), 0.0, 1.0);
    let bead = clamp(line_at(y - 0.24, 0.05) + line_at(y - 0.76, 0.05), 0.0, 1.0);
    let engrave = 0.5 + 0.5 * sin(vp.x * TAU * 24.0 + step(0.5, y) * 1.6);
    let gold = mix(vec3<f32>(0.5, 0.32, 0.08), vec3<f32>(1.0, 0.82, 0.42), 0.65 + 0.35 * engrave);
    let enamel = mix(arm.field.xyz, arm.ink.xyz, line_at(y - 0.5, 0.06));
    let c = mix(enamel, gold, max(rim, bead)) * shade;
    let glint = pow(max(0.0, sin((vp.x - t / 4.0 + seed()) * TAU)), 24.0) * rim;
    return vec4<f32>(c + vec3<f32>(1.0, 0.95, 0.8) * glint * 0.8 * shade, 1.0);
  }
  let pulse = 0.75 + 0.25 * sin((t / 6.0 + seed()) * TAU);
  let g = (1.0 - smoothstep(0.35, 1.0, length(vp))) * 0.22 * pulse * face();
  return vec4<f32>(mix(arm.ink.xyz, vec3<f32>(1.0, 0.85, 0.5), 0.35) * g, 0.0);
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  if (dot(arm.clip.xyz, i.world) + arm.clip.w < 0.0) { discard; }   // past the painted arm's inner edge
  vp = i.p;
  vs = i.s;
  let kindle = arm.r.w * fog_factor_at(i.world);
  var o: vec4<f32>;
  if (PIECE == 10) {
    let a = insignia_light();
    o = vec4<f32>(max(a.rgb, vec3<f32>(0.0)) * kindle, a.a * kindle);
  } else {
    var c = vec3<f32>(0.0);
    if (mesh() == 1) { c = card_light(); }
    else if (PIECE == 0) { c = crown_light(); }
    else if (PIECE == 1) { c = heart_light(); }
    else if (PIECE == 2) { c = chain_light(); }
    else if (PIECE == 3 || PIECE == 8) { c = leg_light(); }
    else if (PIECE == 5 || PIECE == 7) { c = ring_light(); }
    else if (PIECE == 6) { c = sigil_light(); }
    else if (PIECE == 11) { c = crystal_light(); }
    o = vec4<f32>(max(c, vec3<f32>(0.0)) * kindle, 1.0);
  }
  // the light cut to the auras' levels, dithered on the screen's own pixels
  if (arm.misc.w > 0.5) { aura_cell = floor(i.pos.xy); o = aura_pixel(o, PIECE == 10); }
  return o;
}
