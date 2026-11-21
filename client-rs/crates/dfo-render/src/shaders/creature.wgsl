// Port of src/render/ambientLifePass.js VS + FS (AMBIENT_LIFE_PROGRAMS): every bird, bat, butterfly and runner in one
// instanced draw of 39 vertices, the body built here from its kind's measures; GLOW_PASS 1 draws the fireflies'
// added points instead (drawLights). Lit by the flats' light (uLight, the host's), fogged as the terrain is.
// Not ported: the Deep Waters fog (dwWaterFog) and the jungle haze inside the fog (see SHADERS.md).
struct Creature {
  kind_a: array<vec4<f32>, 16>,  // uKindA
  kind_b: array<vec4<f32>, 16>,  // uKindB
  shape: array<vec4<f32>, 4>,    // uShape, four a vec4
  light: vec4<f32>,              // uLight, w = uPixel
};
@group(1) @binding(0) var<uniform> cr: Creature;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) color: vec3<f32>,
  @location(2) uv: vec2<f32>,
};

fn turn(p0: vec3<f32>, a: vec3<f32>) -> vec3<f32> {
  let cb = cos(a.z); let sb = sin(a.z);
  var p = vec3<f32>(p0.x * cb - p0.y * sb, p0.x * sb + p0.y * cb, p0.z);
  let cp = cos(a.y); let sp = sin(a.y);
  p = vec3<f32>(p.x, p.y * cp + p.z * sp, -p.y * sp + p.z * cp);
  let cy = cos(a.x); let sy = sin(a.x);
  return vec3<f32>(p.x * cy + p.z * sy, p.y, -p.x * sy + p.z * cy);
}
fn pick(c: i32, a: vec3<f32>, b: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
  if (c == 0) { return a; }
  if (c == 1) { return b; }
  return d;
}

fn wing_corner(t: i32, c: i32, A: vec4<f32>, B: vec4<f32>, spread: f32, amp: f32, phase: f32) -> vec3<f32> {
  let L = A.y;
  if (t < 2) {
    let s = select(1.0, -1.0, t == 0);
    return pick(c, vec3<f32>(0.0, 0.0, L * 0.5), vec3<f32>(s * L * 0.14, 0.0, L * 0.05), vec3<f32>(0.0, 0.0, -L * 0.5));
  }
  if (t == 2) {
    return pick(c, vec3<f32>(0.0, 0.0, -L * 0.3), vec3<f32>(-B.y, 0.0, -L * 0.5 - B.x), vec3<f32>(B.y, 0.0, -L * 0.5 - B.x));
  }
  if (t > 8) {
    let beak = vec3<f32>(0.0, 0.1, 0.58) * L; let crown = vec3<f32>(0.0, 0.3, 0.34) * L; let back = vec3<f32>(0.0, 0.2, 0.05) * L;
    let rump = vec3<f32>(0.0, 0.06, -0.35) * L; let belly = vec3<f32>(0.0, -0.16, -0.05) * L; let breast = vec3<f32>(0.0, -0.08, 0.3) * L;
    if (t == 9) { return pick(c, beak, crown, breast); }
    if (t == 10) { return pick(c, crown, back, breast); }
    if (t == 11) { return pick(c, back, belly, breast); }
    return pick(c, back, rump, belly);
  }
  let span = A.x * mix(0.3, 1.0, spread);
  let sweep = B.z + (1.0 - spread) * A.x * 0.6;
  let a1 = mix(-0.35, B.w + amp * sin(phase), spread);
  let a2 = a1 + mix(-0.4, amp * 0.55 * sin(phase - 1.1), spread);
  let s = select(-1.0, 1.0, t < 6);
  let k = t - select(6, 3, t < 6);
  let d1 = vec3<f32>(s * cos(a1), sin(a1), 0.0);
  let d2 = vec3<f32>(s * cos(a2), sin(a2), 0.0);
  let root = vec3<f32>(s * L * 0.07, 0.0, L * 0.08);
  let mid = root + d1 * span * 0.45 - vec3<f32>(0.0, 0.0, sweep * 0.35);
  let tip = mid + d2 * span * 0.55 - vec3<f32>(0.0, 0.0, sweep);
  let h1 = vec3<f32>(0.0, 0.0, A.z * 0.5); let h2 = vec3<f32>(0.0, 0.0, A.w * 0.5);
  if (k == 0) { return pick(c, root + h1, root - h1, mid - h2); }
  if (k == 1) { return pick(c, root + h1, mid - h2, mid + h2); }
  return pick(c, mid + h2, mid - h2, tip);
}

fn runner_corner(t: i32, c: i32, A: vec4<f32>, B: vec4<f32>, phase: f32, amp: f32) -> vec3<f32> {
  let L = A.x; let W = A.y; let H = A.z;
  if (t < 4) {
    let spine = vec3<f32>(0.0, H, -L * 0.05); let nose = vec3<f32>(0.0, H * 0.55, L * 0.38); let tail = vec3<f32>(0.0, H * 0.45, -L * 0.5);
    let l = vec3<f32>(-W, H * 0.3, 0.0); let r = vec3<f32>(W, H * 0.3, 0.0);
    if (t == 0) { return pick(c, nose, l, spine); }
    if (t == 1) { return pick(c, l, tail, spine); }
    if (t == 2) { return pick(c, tail, r, spine); }
    return pick(c, r, nose, spine);
  }
  if (t < 8) {
    if (B.w > 0.5) { return vec3<f32>(0.0, H * 0.5, 0.0); }
    let hw = W * 0.65;
    let crown = vec3<f32>(0.0, H * 0.85, L * 0.42); let snout = vec3<f32>(0.0, H * 0.4, L * 0.5 + W * 1.3);
    let l = vec3<f32>(-hw, H * 0.5, L * 0.42); let r = vec3<f32>(hw, H * 0.5, L * 0.42); let nape = vec3<f32>(0.0, H * 0.55, L * 0.3);
    if (t == 4) { return pick(c, snout, l, crown); }
    if (t == 5) { return pick(c, l, nape, crown); }
    if (t == 6) { return pick(c, nape, r, crown); }
    return pick(c, r, snout, crown);
  }
  if (t == 8) {
    let tw = max(B.x, 0.006);
    return pick(c, vec3<f32>(-tw, H * 0.45, -L * 0.45), vec3<f32>(tw, H * 0.45, -L * 0.45), vec3<f32>(0.0, H * 0.4 + B.y, -L * 0.5 - A.w));
  }
  let leg = t - 9;
  let s = select(1.0, -1.0, leg == 0 || leg == 2);
  let f = select(-1.0, 1.0, leg < 2);
  let pair = select(3.14159, 0.0, leg == 0 || leg == 3);
  let hip = vec3<f32>(s * W * 0.7, H * 0.35, f * L * 0.22);
  let foot = vec3<f32>(s * (W * 0.7 + B.z), 0.0, f * L * 0.22 + sin(phase + pair) * amp * L * 0.18);
  return pick(c, hip, hip - vec3<f32>(0.0, 0.0, max(0.02, L * 0.08)), foot);
}

fn corner(t: i32, c: i32, shape: f32, A: vec4<f32>, B: vec4<f32>, turn4: vec4<f32>, wing: vec4<f32>) -> vec3<f32> {
  if (shape < 0.5) { return wing_corner(t, c, A, B, wing.x, wing.y, turn4.w); }
  return runner_corner(t, c, A, B, turn4.w, wing.y);
}

@vertex
fn vs_main(
  @builtin(vertex_index) vi: u32,
  @location(0) place: vec4<f32>,
  @location(1) turn4: vec4<f32>,
  @location(2) wing: vec4<f32>,
  @location(3) color: vec4<f32>,
) -> VsOut {
  let kind = i32(wing.z + 0.5);
  let A = cr.kind_a[kind];
  let B = cr.kind_b[kind];
  var o: VsOut;
  if (GLOW_PASS == 1) {
    let k = i32(vi);
    var c = vec2<f32>(1.0, 1.0);
    if (k == 0) { c = vec2<f32>(0.0, 0.0); }
    else if (k == 1 || k == 4) { c = vec2<f32>(1.0, 0.0); }
    else if (k == 2 || k == 3) { c = vec2<f32>(0.0, 1.0); }
    // never under three pixels across its hot core (the inner 0.4 of the quad), so a far light holds steady
    let s = max(A.x * place.w * 4.0, length(place.xyz - frame.cam_pos.xyz) * cr.light.w * 3.0 / 0.4);
    let w = place.xyz + (frame.bb_right.xyz * (c.x - 0.5) + frame.bb_up.xyz * (c.y - 0.5)) * s;
    o.uv = c; o.world = w; o.color = color.rgb * wing.w;
    o.pos = frame.proj * frame.view * vec4<f32>(w, 1.0);
    return o;
  }
  let v = i32(vi);
  let t = v / 3;
  let shape = cr.shape[kind / 4][kind % 4];
  let p0 = corner(t, 0, shape, A, B, turn4, wing);
  let p1 = corner(t, 1, shape, A, B, turn4, wing);
  let p2 = corner(t, 2, shape, A, B, turn4, wing);
  var p = pick(v - t * 3, p0, p1, p2);
  // a bird with its wings shut stands on its feet
  if (shape < 0.5) { p.y += (max(0.17 * A.y, 0.16 * A.x) + 0.005) * (1.0 - wing.x); }
  let w = place.xyz + turn(p * place.w, turn4.xyz);
  var n = cross(p1 - p0, p2 - p0);
  if (length(n) > 1e-9) { n = normalize(turn(n, turn4.xyz)); } else { n = vec3<f32>(0.0, 1.0, 0.0); }
  if (dot(n, frame.cam_pos.xyz - w) < 0.0) { n = -n; }
  var col = color.rgb;
  if (n.y < -0.25) { col = mix(color.rgb, vec3<f32>(0.9, 0.88, 0.82), color.a) * 0.85; }
  o.color = col * cr.light.xyz * (0.72 + 0.28 * clamp(n.y * 0.5 + 0.5, 0.0, 1.0));
  o.world = w; o.uv = vec2<f32>(0.0);
  o.pos = frame.proj * frame.view * vec4<f32>(w, 1.0);
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let f = fog_factor_at(i.world);
  if (GLOW_PASS == 1) {
    let r = length(i.uv - 0.5) * 2.0;
    let a = 1.0 - smoothstep(0.0, 0.4, r) + pow(max(0.0, 1.0 - r), 2.0) * 0.35;   // a hot core in a soft halo
    return vec4<f32>(i.color * a * f, 0.0);
  }
  return vec4<f32>(mix(frame.fog_color.rgb, i.color, f), 1.0);
}
