// The Burning Court's telegraphs (src/render/gate/gateTelegraph.js TELEGRAPH_VS/TELEGRAPH_FS, the gate's program): a
// shape's ground drawn on a quad laid over its own bounds within its court (or a walkway's strip, or a path's own
// strip), in the court frame whose origin is `centre`. The line two pixels wide wherever it is seen, a dark keyline and a
// glow past it, the fill eased in behind it with the grain of what lands, and the landing's flash and shockwave.
// The fog is the frame's (fog.wgsl over group 0), as the JS hands the pass the renderer's own.
struct Tele {
  c0: vec4<f32>,   // xyz uCentre, w uLift
  c1: vec4<f32>,   // xy uLo, zw uHi
  c2: vec4<f32>,   // xy uWalkA, zw uWalkU
  c3: vec4<f32>,   // x uWalkLen, y uStripW, z uOnWalk, w uStrip
  s0: vec4<f32>,   // x uKind, y uCount, z uStyle, w uPool
  s1: vec4<f32>,   // xy uOrigin, z uYaw, w uR
  s2: vec4<f32>,   // x uHalfArc, y uBody, zw uEnd
  s3: vec4<f32>,   // x uHalfW, y uR0, z uR1, w uT
  s4: vec4<f32>,   // x uFlash, y uAlpha, z uSince, w uSpan
  s5: vec4<f32>,   // x uAfter, y uRunS, z uLineW, w uFloorR
  s6: vec4<f32>,   // xy uCourt, zw uWalkC0
  s7: vec4<f32>,   // xy uWalkC1
  color: vec4<f32>,
  edge: vec4<f32>,
  pts: array<vec4<f32>, 10>,   // xy each (TELEGRAPH_POINTS_MAX)
};
@group(1) @binding(0) var<uniform> tele: Tele;

const PI: f32 = 3.141592653589793;
const WALK_HALF_W: f32 = 3.2;
const NOW_S: f32 = 0.18;
const POP_S: f32 = 0.07;
const FILL_S: f32 = 0.12;
const TAU_S: f32 = 0.09;
const WAVE_S: f32 = 0.28;
const WAVE_MPS: f32 = 22.0;
const WAVE_MAX_M: f32 = 3.5;
const MARK_RING: f32 = 0.2;
const EDGE_SAFE: vec3<f32> = vec3<f32>(0.72, 0.95, 1.0);
const POINTS_MAX: i32 = 10;
const SPOKES_MAX: i32 = 8;

struct VOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) court: vec2<f32>,
  @location(1) world: vec3<f32>,
};

@vertex
fn vs_main(@location(0) a: vec2<f32>) -> VOut {
  let u = tele.c2.zw;
  let across = vec2<f32>(u.y, -u.x);
  var c: vec2<f32>;
  if (tele.c3.z > 0.5) {
    c = tele.c2.xy + u * (a.x * tele.c3.x) + across * (a.y * WALK_HALF_W);
  } else if (tele.c3.w > 0.5) {
    c = tele.c2.xy + u * (a.x * tele.c3.x) + across * (a.y * tele.c3.y);
  } else {
    c = mix(tele.c1.xy, tele.c1.zw, a);
  }
  var o: VOut;
  o.court = c;
  o.world = tele.c0.xyz + vec3<f32>(c.x, tele.c0.w, c.y);
  o.pos = frame.proj * frame.view * vec4<f32>(o.world, 1.0);
  return o;
}

fn wrap_angle(a: f32) -> f32 { return a - 2.0 * PI * floor((a + PI) / (2.0 * PI)); }
// how far from o along dir the floor's rim stands (radius R about c)
fn rim_dist(o: vec2<f32>, dir: vec2<f32>, c: vec2<f32>, r: f32) -> f32 {
  let oc = o - c;
  let b = dot(oc, dir);
  let q = dot(oc, oc) - r * r;
  return -b + sqrt(max(b * b - q, 0.0));
}
fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), u.x),
             mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
// the grain of what lands, 0..1 over the fill (its own clock)
fn grain(p: vec2<f32>, t: f32, style: i32, origin: vec2<f32>) -> f32 {
  if (style == 1) { return vnoise(p * 0.7 + vec2<f32>(0.0, -t * 1.6)) * 0.6 + vnoise(p * 1.9 + vec2<f32>(t * 0.7, -t * 2.3)) * 0.4; }
  if (style == 2) {
    let q = p * 0.9;
    let a = abs(fract(q.x + 0.5 * q.y) - 0.5) + abs(fract(q.y * 1.15) - 0.5);
    return 1.0 - smoothstep(0.0, 0.18, abs(a - 0.5));
  }
  if (style == 3) {
    let n = vnoise(p * 1.3 + vec2<f32>(floor(t * 4.0) * 3.1));
    return 1.0 - smoothstep(0.0, 0.07, abs(n - 0.5));
  }
  if (style == 4) {
    let cell = floor(p * 0.8);
    let f = fract(p * 0.8) - 0.5;
    let r = 0.18 + 0.2 * hash2(cell);
    let ph = fract(t * (0.4 + hash2(cell + 7.0)) + hash2(cell + 3.0));
    return (1.0 - smoothstep(r * ph - 0.04, r * ph, length(f))) * (1.0 - ph);
  }
  if (style == 5) {
    let d = p - origin;
    let a = atan2(d.x, d.y);
    let r = length(d);
    return vnoise(vec2<f32>(a * 3.0 + r * 0.25 - t * 0.9, r * 0.35 - t * 0.5));
  }
  return 1.0 - smoothstep(0.0, 0.05, abs(vnoise(p * 0.55) - 0.5));
}

@fragment
fn fs_main(v: VOut) -> @location(0) vec4<f32> {
  let kind = i32(tele.s0.x + 0.5);
  let count = i32(tele.s0.y + 0.5);
  let style = i32(tele.s0.z + 0.5);
  let pool = i32(tele.s0.w + 0.5);
  let origin = tele.s1.xy;
  let yaw = tele.s1.z;
  let r = tele.s1.w;
  let half_arc = tele.s2.x;
  let body = tele.s2.y;
  let end = tele.s2.zw;
  let half_w = tele.s3.x;
  let r0 = tele.s3.y;
  let r1 = tele.s3.z;
  let ut = tele.s3.w;
  let flash = tele.s4.x;
  let alpha = tele.s4.y;
  let since = tele.s4.z;
  let span = tele.s4.w;
  let after = tele.s5.x;
  let run_s = tele.s5.y;
  let line_w = tele.s5.z;
  let floor_r = tele.s5.w;
  let ucourt = tele.s6.xy;
  let vc = v.court;

  let c = length(vc - ucourt);
  // the court's own disc; a laid walkway's strip is its own (cut after the derivatives below)
  var clip_out: bool;
  if (tele.c3.z < 0.5) {
    clip_out = c > floor_r;
  } else {
    clip_out = length(vc - tele.s6.zw) <= floor_r || length(vc - tele.s7.xy) <= floor_r;
  }
  let rel = vc - origin;
  let d = length(rel);
  var inside = false;
  var edge = 1e3;
  var s = 0.0;
  var course = 0.0;
  var mark = -1.0;
  if (kind == 0) {
    let ang = abs(wrap_angle(atan2(rel.x, rel.y) - yaw));
    inside = d <= r && (d <= body || ang <= half_arc);
    let fd = vec2<f32>(sin(yaw), cos(yaw));
    let q = vec2<f32>(abs(rel.x * fd.y - rel.y * fd.x), dot(rel, fd));
    let cs = vec2<f32>(sin(half_arc), cos(half_arc));
    let sector = max(length(q) - r, length(q - cs * clamp(dot(q, cs), 0.0, r)) * sign(cs.y * q.x - cs.x * q.y));
    edge = abs(min(sector, d - body));
    s = d / r;
  } else if (kind == 1) {
    inside = d <= r;
    edge = abs(d - r);
    s = d / r;
  } else if (kind == 2) {
    var m = 1e3;
    var near = origin;
    for (var i = 0; i < POINTS_MAX; i++) {
      if (i >= count) { break; }
      let di = length(vc - tele.pts[i].xy);
      if (di < m) { m = di; near = tele.pts[i].xy; }
    }
    inside = m <= r;
    edge = abs(m - r);
    s = m / r;
    let q = vc - near;
    course = (atan2(q.x, q.y) + PI) / (2.0 * PI);
  } else if (kind == 3) {
    let w = end - origin;
    let l2 = dot(w, w);
    var h = 0.0;
    if (l2 > 0.0) { h = clamp(dot(rel, w) / l2, 0.0, 1.0); }
    let ld = length(vc - (origin + w * h));
    inside = ld <= half_w;
    edge = abs(ld - half_w);
    s = h;
  } else if (kind == 4) {
    inside = d >= r0 && d <= r1;
    edge = min(abs(d - r0), abs(d - r1));
    let far = min(r1, rim_dist(origin, rel / max(d, 1e-4), ucourt, floor_r));
    s = clamp((d - r0) / max(far - r0, 1e-3), 0.0, 1.0);
  } else if (kind == 6) {
    var best = 1e3;
    var bh = 0.0;
    for (var i = 0; i < SPOKES_MAX; i++) {
      if (i >= count) { break; }
      let a = yaw + f32(i) * 6.283185307179586 / f32(count);
      let dir = vec2<f32>(sin(a), cos(a));
      let h = clamp(dot(rel, dir), 0.0, r);
      let ld = length(rel - dir * h);
      if (ld < best) { best = ld; bh = clamp(h / min(r, rim_dist(origin, dir, ucourt, floor_r)), 0.0, 1.0); }
    }
    inside = best <= half_w;
    edge = abs(best - half_w);
    s = bh;
  } else if (kind == 8) {
    let per = 6.283185307179586 / f32(max(count, 1));
    let a = atan2(rel.x, rel.y) - yaw;
    let off = abs(a - per * floor(a / per + 0.5)) - half_arc;
    let across = d * sin(min(abs(off), 1.5707963));
    inside = d <= r && off <= 0.0;
    if (inside) {
      edge = min(across, r - d);
    } else {
      edge = max(select(0.0, across, off > 0.0), d - r);
    }
    s = d / min(r, rim_dist(origin, rel / max(d, 1e-4), ucourt, floor_r));
  } else if (kind == 7) {
    // his mark: a dashed ring about his feet, a faint floor inside it and a chevron before it where he faces
    let fdir = vec2<f32>(sin(yaw), cos(yaw));
    let along = dot(rel, fdir);
    let side = rel.x * fdir.y - rel.y * fdir.x;
    let k = (along - r) / r1;
    let chev = select(0.0, 1.0, k >= 0.0 && k <= 1.0 && abs(side) <= half_w * (1.0 - k));
    let ring = 1.0 - smoothstep(0.04, MARK_RING, abs(d - r));
    let dash = step(0.4, fract((atan2(rel.x, rel.y) + PI) / (2.0 * PI) * 10.0));
    let floor_in = select(0.0, 1.0, d <= r);
    mark = 0.4 * ring * dash + 0.65 * chev * (0.7 + 0.3 * (1.0 - k)) + 0.04 * floor_in;
  } else {
    inside = true;
    edge = abs(floor_r - c);
    s = c / floor_r;
  }
  // Departure: WGSL takes derivatives only in uniform control flow, so they are read before the mark's early out (the
  // JS's mark returns first and never reads them); the values the mark writes are the same.
  let aa = max(fwidth(edge), 1e-4) * line_w;
  let foot = max(length(fwidth(vc)), 1e-4);
  let fs = max(fwidth(s), 1e-4);
  if (kind == 7) {
    if (mark < 0.001 || clip_out) { discard; }
    return vec4<f32>(tele.color.rgb * mark * alpha * fog_factor_at(v.world), 0.0);
  }
  let fin = select(0.0, 1.0, inside);
  if (clip_out) { discard; }
  var now = 0.0;
  if (pool == 0) { now = smoothstep(span - NOW_S, span, since) * (1.0 - flash); }
  let wid = 1.0 + 0.6 * now;
  let core = max(1.0 - smoothstep(aa * wid, 2.2 * aa * wid, edge), 1.0 - smoothstep(0.05, 0.08, edge));
  let glow = (1.0 - fin) * exp(-edge / (4.0 * aa + 0.12));
  let keyl = (1.0 - fin) * (1.0 - core) * (1.0 - smoothstep(2.2 * aa, 7.0 * aa, edge));
  if (fin + core + glow + keyl < 0.002 && after < 0.0) { discard; }
  let g = grain(vc, since, style, origin) * (1.0 - smoothstep(0.08, 0.25, foot));
  let f = alpha * fog_factor_at(v.world);
  if (pool == 1) {
    // burning ground is terrain: the floor darkened under it, its element greyed and dim, a broken rim, no glow
    let seethe = 0.85 + 0.15 * sin(since * 6.283185307179586 * 0.6);
    let dash = step(0.45, fract(course * 16.0));
    let tint = mix(tele.color.rgb, vec3<f32>(dot(tele.color.rgb, vec3<f32>(0.3, 0.5, 0.2))), 0.35);
    let lit = tint * (fin * (0.10 + 0.20 * g) * seethe + 0.32 * core * dash);
    return vec4<f32>(lit * f, fin * 0.45 * f);
  }
  if (pool == 2) {
    // a path or a tether: dashes flowing along it to him
    let flow = step(0.5, fract(s * length(end - origin) / 1.5 - since * 1.25));
    return vec4<f32>(tele.color.rgb * fin * (0.1 + 0.9 * flow) * f, 0.0);
  }
  // the fill, eased in behind the line, dim at the word and deep at the landing, a soft lip on its front
  let filled = fin * (1.0 - smoothstep(ut - fs, ut + fs, s));
  let lip = filled * exp(-(ut - s) * (ut - s) * 144.0) * (1.0 - step(0.999, ut));
  let t2 = ut * ut;
  let pop = 1.0 + 0.8 * exp(-since / POP_S);
  let in_fade = smoothstep(0.0, FILL_S, since);
  let inner = (fin * 0.10 + filled * (0.20 + 0.55 * t2) + lip * 0.35 + fin * (0.05 + 0.07 * ut) * g) * in_fade;
  // the throb on the line, quickening to three beats a second at the landing
  let hz = 1.5 + 0.5 * t2;
  let throb = 0.85 + 0.15 * cos(6.283185307179586 * hz * since);
  let safe = select(0.0, 1.0, kind == 4 && d < r0 + 0.5 * (r1 - r0));
  let edge_col = mix(tele.edge.rgb, vec3<f32>(1.0, 0.95, 0.85), 0.45 * now);
  let line_col = mix(edge_col, EDGE_SAFE, safe);
  let line = (core * (0.95 * throb * pop + 0.65 * now) + glow * 0.22) * (1.0 - 0.3 * safe);
  var rgb = tele.color.rgb * inner + line_col * line;
  var a = fin * (0.22 + 0.18 * filled) * in_fade + keyl * 0.55;
  if (after >= 0.0) {
    // the landing: white-hot at once, decaying into a dark scorch; a charge's lit ahead of his head, spent behind it
    var k = exp(-after / TAU_S);
    if (kind == 3 && run_s > 0.0) {
      let passed = after - s * run_s;
      k = select(0.75, exp(-passed / TAU_S), passed >= 0.0);
    }
    let hot = mix(tele.color.rgb, vec3<f32>(1.0, 0.96, 0.88), 0.6);
    rgb = hot * fin * (0.22 + 1.25 * k) + edge_col * core * (0.35 + 0.8 * k);
    a = fin * (0.6 - 0.3 * k);
    var size = r;
    if (kind == 3 || kind == 6) { size = 2.0 * half_w; } else if (kind == 4) { size = 4.0; }
    let rw = min(after * WAVE_MPS, clamp(0.5 * size, 1.0, WAVE_MAX_M));
    let wave = (1.0 - fin) * (1.0 - safe) * exp(-(edge - rw) * (edge - rw) * 4.0) * clamp(1.0 - after / WAVE_S, 0.0, 1.0);
    if (kind != 5) { rgb += hot * wave * 0.9; }
  }
  return vec4<f32>(rgb * f, clamp(a, 0.0, 1.0) * f);
}
