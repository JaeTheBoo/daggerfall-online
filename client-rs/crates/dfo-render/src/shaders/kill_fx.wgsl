// Port of src/render/killFx.js KILL_FX_VS + KILL_FX_FS: the kill effects' instances, one quad each, shaped in the
// fragment stage - glow, spark, shard, ash flake, cog, smoke, ground ring, Daedric sigil, stain, rift, fire beam.
// Two layers: the blended one (premultiplied, ONE / ONE_MINUS_SRC_ALPHA) and the added one (ONE / ONE); fx.rs builds
// this file twice with ADD set (the JS's uAdd uniform). uVP, uEye, uRight and uUp come off the frame (proj * view,
// cam_pos, the view's first two rows). Fogged by fog.wgsl, without the focus and the jungle haze.
const ADD: bool = false;
const TAU: f32 = 6.283185307179586;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>,
  @location(1) world: vec3<f32>,
  @location(2) ca: vec4<f32>,
  @location(3) sq: vec3<f32>,
  @location(4) len: f32,
  @location(5) @interpolate(flat) shape: i32,
};

@vertex
fn vs_main(
  @location(0) ac: vec2<f32>,   // the quad's corner, -1..1
  @location(1) ips: vec4<f32>,  // centre, size
  @location(2) irs: vec2<f32>,  // turn, shape
  @location(3) ica: vec4<f32>,  // colour, alpha
  @location(4) id: vec3<f32>,   // a spark's streak, a ground shape's normal, a standing shape's height (x)
  @location(5) iq: vec3<f32>,   // seed, progress, heat
) -> VsOut {
  var o: VsOut;
  let eye = frame.cam_pos.xyz;
  let right = vec3<f32>(frame.view[0].x, frame.view[1].x, frame.view[2].x);
  let up = vec3<f32>(frame.view[0].y, frame.view[1].y, frame.view[2].y);
  let shape = i32(irs.y + 0.5);
  let s = max(ips.w, 1e-4);
  let c = ips.xyz;
  var p: vec3<f32>;
  o.len = 0.0;
  o.q = ac;
  if (shape >= 6 && shape <= 8) {   // lying on the ground, turned by its turn
    let n = normalize(id);
    let t1 = normalize(cross(n, select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.x) < 0.9)));
    let t2 = cross(n, t1);
    let cs = cos(irs.x);
    let sn = sin(irs.x);
    let q = vec2<f32>(ac.x * cs - ac.y * sn, ac.x * sn + ac.y * cs);
    p = c + (t1 * q.x + t2 * q.y) * s;
  } else if (shape >= 9) {          // standing up, turned to the eye about the world's up
    var to_eye = eye - c;
    to_eye.y = 0.0;
    var side = right;
    if (length(to_eye) > 1e-4) { side = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), to_eye)); }
    let hh = max(id.x, 1e-3);
    // a beam stands on its foot, a rift about its middle
    let base = select(c - vec3<f32>(0.0, hh * 0.5, 0.0), c, shape == 10);
    p = base + side * (ac.x * s) + vec3<f32>(0.0, (ac.y * 0.5 + 0.5) * hh, 0.0);
  } else if (shape == 1 && dot(id, id) > 1e-8) {   // a spark streaked along its flight
    let len = length(id);
    let a = c - id;
    let mid = c - 0.5 * id;
    let ax = id / len;
    var sd = cross(ax, normalize(eye - mid));
    let sl = length(sd);
    if (sl > 1e-3) {
      sd = sd / sl;
      let t = (ac.y * 0.5 + 0.5) * len + ac.y * s;
      p = a + ax * t + sd * (ac.x * s);
      o.q = vec2<f32>(ac.x, t / s);
      o.len = len / s;
    } else {
      p = c + (right * ac.x + up * ac.y) * s;
    }
  } else {                          // facing the eye, turned by its turn
    let cs = cos(irs.x);
    let sn = sin(irs.x);
    let q = vec2<f32>(ac.x * cs - ac.y * sn, ac.x * sn + ac.y * cs);
    p = c + (right * q.x + up * q.y) * s;
  }
  o.shape = shape;
  o.ca = ica;
  o.sq = iq;
  o.world = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

fn h12(p0: vec2<f32>) -> f32 {
  var p = fract(p0 * vec2<f32>(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h12(i), h12(i + vec2<f32>(1.0, 0.0)), f.x), mix(h12(i + vec2<f32>(0.0, 1.0)), h12(i + vec2<f32>(1.0, 1.0)), f.x), f.y);
}
fn fbm(p: vec2<f32>) -> f32 { return 0.5 * vnoise(p) + 0.3 * vnoise(p * 2.03 + 7.1) + 0.2 * vnoise(p * 4.01 + 3.7); }
// a triangle of three points round the centre, each its own reach off the seed - a shard's outline; > 0 inside
fn shard_in(q: vec2<f32>, seed: f32) -> f32 {
  let a = vec2<f32>(cos(seed * 6.0), sin(seed * 6.0)) * (0.75 + 0.25 * fract(seed * 13.0));
  let b = vec2<f32>(cos(seed * 6.0 + 2.3), sin(seed * 6.0 + 2.3)) * (0.55 + 0.4 * fract(seed * 29.0));
  let c = vec2<f32>(cos(seed * 6.0 + 4.2), sin(seed * 6.0 + 4.2)) * (0.6 + 0.4 * fract(seed * 47.0));
  let e1 = (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x);
  let e2 = (c.x - b.x) * (q.y - b.y) - (c.y - b.y) * (q.x - b.x);
  let e3 = (a.x - c.x) * (q.y - c.y) - (a.y - c.y) * (q.x - c.x);
  return min(min(e1, e2), e3);
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  var col = i.ca.rgb;
  let a = i.ca.a;
  var k = 0.0;
  var heat = i.sq.z;
  let seed = i.sq.x;
  let u = i.sq.y;
  let q = i.q;
  let r = length(q);
  let shape = i.shape;
  if (shape == 0) {            // a glow
    if (r >= 1.0) { discard; }
    k = exp(-r * r * 4.5);
    heat *= exp(-r * r * 18.0);
  } else if (shape == 1) {     // a spark, streaked
    let da = max(0.0, max(-q.y, q.y - i.len));
    let rr = length(vec2<f32>(q.x, da));
    if (rr >= 1.0) { discard; }
    k = (1.0 - rr) * (1.0 - rr);
    heat *= 1.0 - smoothstep(0.0, 0.45, rr);
  } else if (shape == 2) {     // a shard: its outline, two faces and a lit edge
    let e = shard_in(q, seed);
    if (e <= 0.0) { discard; }
    let face = step(0.0, q.x * cos(seed * 11.0) + q.y * sin(seed * 11.0));
    col *= mix(0.62, 1.12, face);
    col += vec3<f32>(0.35) * (1.0 - smoothstep(0.0, 0.07, e));
    k = 1.0;
  } else if (shape == 3) {     // an ash flake, ragged
    let aq = abs(q);
    let d = pow(aq.x * aq.x * aq.x + aq.y * aq.y * aq.y, 1.0 / 3.0);
    if (d > 0.85 - 0.35 * vnoise(q * 3.0 + seed * 17.0)) { discard; }
    col *= 0.85 + 0.3 * vnoise(q * 5.0 + seed * 3.0);
    k = 1.0;
  } else if (shape == 4) {     // a cog: its teeth, its rim, its spokes' windows, brass lit from above
    if (r >= 1.0) { discard; }
    let ang = atan2(q.y, q.x);
    let tooth = smoothstep(0.35, 0.45, abs(fract(ang * 10.0 / TAU) - 0.5) * 2.0);
    let outer = 0.74 + 0.22 * tooth;
    if (r > outer || r < 0.2) { discard; }
    let win = step(0.36, r) * step(r, 0.58) * step(0.2, abs(fract(ang * 5.0 / TAU) - 0.5) * 2.0);
    if (win > 0.5) { discard; }
    let lit = 0.62 + 0.38 * dot(normalize(q + 1e-4), normalize(vec2<f32>(-0.5, 0.8)));
    col *= lit + 0.45 * (1.0 - smoothstep(0.0, 0.06, abs(r - outer + 0.03))) + 0.25 * (1.0 - smoothstep(0.0, 0.04, abs(r - 0.6)));
    k = 1.0;
  } else if (shape == 5) {     // a puff of smoke or dust
    if (r >= 1.0) { discard; }
    let nz = fbm(q * 1.7 + vec2<f32>(seed * 7.0, seed * 3.0) + vec2<f32>(0.0, -u * 0.8));
    k = (1.0 - smoothstep(0.15, 1.0, r)) * (0.45 + 0.75 * nz);
    col *= 0.8 + 0.35 * nz;
  } else if (shape == 6) {     // a ring rolling out over the ground
    if (r >= 1.0) { discard; }
    let x = (r - 0.82) / 0.07;
    k = exp(-x * x) * (0.8 + 0.4 * vnoise(vec2<f32>(atan2(q.y, q.x) * 6.0, u * 4.0)));
    k += 0.12 * (1.0 - smoothstep(0.0, 0.82, r)) * (1.0 - u);
  } else if (shape == 7) {     // the Daedric sigil: three rings, eight blades between, runes round its rim, an eye
    if (r >= 1.0) { discard; }
    let ang = atan2(q.y, q.x);
    let d1 = (r - 0.93) / 0.025;
    let d2 = (r - 0.8) / 0.015;
    let d3 = (r - 0.42) / 0.02;
    let d4 = (r - 0.14) / 0.03;
    let ring = exp(-d1 * d1) + exp(-d2 * d2) * 0.9 + exp(-d3 * d3);
    let sect = fract(ang * 8.0 / TAU) - 0.5;
    let blade = step(0.42, r) * step(r, 0.8) * step(abs(sect), (0.8 - r) * 0.55 + 0.012);
    let rune = step(0.82, r) * step(r, 0.91) * step(0.55, h12(vec2<f32>(floor(ang * 48.0 / TAU), 3.0))) * step(0.25, abs(fract(ang * 48.0 / TAU) - 0.5) * 2.0);
    let eye = exp(-d4 * d4) + (1.0 - smoothstep(0.0, 0.08, r));
    let burn = 0.75 + 0.5 * vnoise(vec2<f32>(ang * 5.0, r * 8.0 - u * 6.0));
    k = clamp(ring + blade * 0.9 + rune * 0.8 + eye, 0.0, 1.4) * burn;
    if (k < 0.02) { discard; }
  } else if (shape == 8) {     // a stain on the ground
    if (r >= 1.0) { discard; }
    let m = 1.0 - r * r;
    k = m * m * (0.7 + 0.5 * vnoise(q * 4.0 + seed * 9.0));
  } else if (shape == 9) {     // a rift: its void, or (the added layer) its burning rim
    let wob = 0.55 + 0.45 * vnoise(vec2<f32>(q.y * 4.0, seed * 9.0 + u * 3.0));
    let e = (q.x * q.x) / (wob * wob) + q.y * q.y;
    if (e >= 1.0) { discard; }
    if (ADD) {
      let d = (sqrt(e) - 0.82) / 0.12;
      k = exp(-d * d) * (0.8 + 0.6 * vnoise(q * 8.0 + u * 5.0));
      heat *= k;
    } else {
      k = 1.0 - smoothstep(0.6, 1.0, e);
    }
  } else {                     // a beam of fire standing on its foot
    let x = abs(q.x);
    let y = q.y * 0.5 + 0.5;
    let nz = fbm(vec2<f32>(q.x * 2.2 + seed * 5.0, y * 3.0 - u * 6.0));
    let wdt = 0.55 + 0.45 * nz;
    if (x > wdt) { discard; }
    k = pow(1.0 - x / wdt, 1.6) * (1.0 - smoothstep(0.45 + 0.25 * nz, 1.0, y)) * (0.6 + 0.6 * nz);
    heat *= pow(1.0 - x / wdt, 3.0) * (1.0 - y);
  }
  let lit = mix(col, vec3<f32>(1.0, 0.97, 0.9), clamp(heat, 0.0, 1.0) * 0.8);
  let f = fog_factor_at(i.world);
  if (ADD) { return vec4<f32>(lit * (k * a * f), 1.0); }
  let al = clamp(k * a, 0.0, 1.0) * f;
  return vec4<f32>(lit * al, al);   // premultiplied
}
