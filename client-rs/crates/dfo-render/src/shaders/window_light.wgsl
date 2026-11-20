// Port of src/render/windowLight.js windowLightGlsl: what the frame's window lights add at a point (WL1), read in
// the window lights' band of LC1's grid, and the far rows (LIGHT-REACH) in theirs. Built by
// window_light::window_light_wgsl, which fills {{GROUP}} (this block's bind group), {{ATTEN}} (the lane's lamp falloff
// of rl and r) and {{SUN}} (the sun map's word for a kind 1 light).
// Left out: the wet ground's glint of the glass (winGlint's enhanced arm, which needs the air's previous depth); here
// it is the classic lane's zero.

struct WinCtl {
  // x: 1 the frame carries window lights, 2 and a sun through glass the sun map holds
  on: vec4<f32>,
  // the grid's rect: origin in pixels, then tiles per pixel
  rect: vec4<f32>,
  // x: 1 / CLUSTER_NEAR, y: the slices' log scale
  zp: vec4<f32>,
  // the camera's forward and its offset: a point's view depth is dot(fwd.xyz, wp) + fwd.w
  fwd: vec4<f32>,
};
@group({{GROUP}}) @binding(0) var<uniform> win_l: array<vec4<f32>, 896>;
// the far rows, then the frame's two words: the eye and the near cut, the lamp's colour and the far cut
@group({{GROUP}}) @binding(1) var<uniform> win_f: array<vec4<f32>, 891>;
@group({{GROUP}}) @binding(2) var<uniform> win_ctl: WinCtl;
@group({{GROUP}}) @binding(3) var win_mask: texture_2d_array<f32>;
@group({{GROUP}}) @binding(4) var win_mask_s: sampler;
@group({{GROUP}}) @binding(5) var cluster_grid: texture_2d<u32>;
@group({{GROUP}}) @binding(6) var cluster_list: texture_2d<u32>;

fn wl_classic_atten(d: f32, r: f32) -> f32 { let a = clamp(1.0 - d / r, 0.0, 1.0); return a * a; }

fn wl_list(at: i32) -> i32 {
  return i32(textureLoad(cluster_list, vec2<i32>(at & 255, at >> 8u), 0).r);
}

// far row i's light at wp: each lit tile's lamp through that tile's own glass, weighted by its distance from the eye
fn win_row(i: i32, wp: vec3<f32>, n: vec3<f32>, is_flat: f32) -> vec3<f32> {
  let o = i * 7;
  let r0 = win_f[o];
  let r3 = win_f[o + 3];
  let r4 = win_f[o + 4];
  let rel = wp - r0.xyz;
  let lr = r4.xyz - r0.xyz;
  let s = dot(rel, r3.xyz);
  let sl = dot(lr, r3.xyz);
  if (s <= 0.0 || sl >= 0.0) { return vec3<f32>(0.0); }
  let tt = s / (s - sl);
  let r1 = win_f[o + 1];
  let r2 = win_f[o + 2];
  let w0 = rel * (1.0 - tt) + lr * tt;
  let pw = 0.2 * tt;
  let pa = pw * length(r1.xyz);
  let pb = pw * length(r2.xyz);
  let b = dot(w0, r2.xyz);
  if (abs(b) > 0.5 + pb) { return vec3<f32>(0.0); }
  let a0 = dot(w0, r1.xyz);
  let stp = (1.0 - tt) / r3.w;
  let r5 = win_f[o + 5];
  let r6 = win_f[o + 6];
  let code = i32(r6.w + 0.5);
  let cnt = code / 59049;
  let j0 = i32(clamp(ceil((a0 - 0.5 - pa) / stp), 0.0, f32(cnt)));
  let j1 = i32(clamp(floor((a0 + 0.5 + pa) / stp), -1.0, f32(cnt - 1)));
  let lod = log2(max(max(pa * r3.w, pb * r4.w) * 128.0, 1.0));
  let layer = i32(r5.w + 0.5) & 255;
  let r = r0.w;
  var p3 = array<i32, 10>(1, 3, 9, 27, 81, 243, 729, 2187, 6561, 19683);
  var acc = vec3<f32>(0.0);
  for (var j = j0; j <= j1; j++) {
    let st = (code / p3[j]) % 3;
    if (st == 0) { continue; }
    let dq = length(r0.xyz + r6.xyz + r5.xyz * f32(j) - win_f[889].xyz);
    let wt = (1.0 - clamp((win_f[889].w - dq) / (win_f[889].w * 0.2), 0.0, 1.0))
      * clamp((win_f[890].w - dq) / (win_f[890].w * 0.2), 0.0, 1.0);
    if (wt <= 0.0) { continue; }
    let u = r1.w + (a0 - f32(j) * stp) * r3.w;
    if (st == 2 && (u < 0.25 - pa * r3.w || u > 0.75 + pa * r3.w)) { continue; }
    let ray = r4.xyz + r5.xyz * f32(j) - wp;
    let rl = length(ray);
    if (rl >= r) { continue; }
    let ndl = select(max(dot(n, ray), 0.0) / max(rl, 1e-4), 1.0, is_flat > 0.5);
    if (ndl <= 0.0) { continue; }
    let m = textureSampleLevel(win_mask, win_mask_s, vec2<f32>(u, r2.w + b * r4.w), layer, lod).r;
    acc += win_f[890].rgb * (m * ndl * ({{ATTEN}}) * wt);
  }
  return acc;
}

// what the frame's window lights add at wp (normal n; a flat passes is_flat 1 and its sun map's word flat_sun), the
// fragment at frag_xy
fn win_lit(wp: vec3<f32>, n: vec3<f32>, is_flat: f32, flat_sun: f32, frag_xy: vec2<f32>) -> vec3<f32> {
  if (win_ctl.on.x < 0.5) { return vec3<f32>(0.0); }
  let tc = clamp(vec2<i32>((frag_xy - win_ctl.rect.xy) * win_ctl.rect.zw), vec2<i32>(0), vec2<i32>(15, 8));
  let zc = clamp(i32(log(max((dot(win_ctl.fwd.xyz, wp) + win_ctl.fwd.w) * win_ctl.zp.x, 1.0)) * win_ctl.zp.y), 0, 23);
  let cell = textureLoad(cluster_grid, vec2<i32>(tc.x + tc.y * 16, zc + 24), 0).rg;
  let cnt = i32(cell.y);
  var acc = vec3<f32>(0.0);
  for (var j = 0; j < 128; j++) {
    if (j >= cnt) { break; }
    let i = wl_list(65536 + i32(cell.x) + j) * 7;
    let c0 = win_l[i];
    let rel = wp - c0.xyz;
    let d2 = dot(rel, rel);
    if (d2 >= c0.w * c0.w) { continue; }
    let c3 = win_l[i + 3];
    let s = dot(rel, c3.xyz);
    if (s <= 0.0) { continue; }
    let d = sqrt(d2);
    if (d2 < 36.0) {
      let c6 = win_l[i + 6];
      let x2 = d2 / 36.0;
      let win = (1.0 - x2 * x2) * (1.0 - x2 * x2);
      let cr = select(max(-dot(n, rel), 0.0) / max(d, 1e-4), 1.0, is_flat > 0.5);
      acc += c6.rgb * (c6.w * (s / max(d, 1e-4)) * cr / (3.14159265 * d2 + c6.w) * win);
    }
    let c4 = win_l[i + 4];
    let c5 = win_l[i + 5];
    let code = i32(c5.w + 0.5);
    let kind = code >> 8u;
    var ray: vec3<f32>;
    var tt: f32;
    if (kind == 0) {
      ray = c4.xyz - wp;
      tt = s / (s - dot(c4.xyz - c0.xyz, c3.xyz));
    } else {
      ray = c4.xyz;
      let dn = dot(ray, c3.xyz);
      if (dn > -1e-3) { continue; }
      tt = -s / dn;
    }
    let w = wp + ray * tt - c0.xyz;
    let c1 = win_l[i + 1];
    let c2 = win_l[i + 2];
    let a = dot(w, c1.xyz);
    let b = dot(w, c2.xyz);
    let pw = select(0.0093 * tt, 0.2 * tt, kind == 0);
    let pa = pw * length(c1.xyz);
    let pb = pw * length(c2.xyz);
    if (abs(a) > 0.5 + pa || abs(b) > 0.5 + pb) { continue; }
    if (kind == 2 && wp.y < c0.y - 0.5 / max(length(c2.xyz), 1e-4) - 2.5) { continue; }
    let rl = length(ray);
    let ndl = select(max(dot(n, ray), 0.0) / max(rl, 1e-4), 1.0, is_flat > 0.5);
    if (ndl <= 0.0) { continue; }
    let lod = log2(max(max(pa * c3.w, pb * c4.w) * 128.0, 1.0));
    let m = textureSampleLevel(win_mask, win_mask_s, vec2<f32>(c1.w + a * c3.w, c2.w + b * c4.w), code & 255, lod).r;
    if (m <= 0.0) { continue; }
    let r = c0.w;
    var g = 1.0;
    if (kind == 0) { g = {{ATTEN}}; } else if (kind == 1) { g = {{SUN}}; }
    acc += c5.rgb * (m * ndl * g);
  }
  let fcell = textureLoad(cluster_grid, vec2<i32>(tc.x + tc.y * 16, zc + 48), 0).rg;
  let fcnt = i32(fcell.y);
  for (var j = 0; j < 127; j++) {
    if (j >= fcnt) { break; }
    acc += win_row(wl_list(131072 + i32(fcell.x) + j), wp, n, is_flat);
  }
  return acc;
}

fn win_glint(wp: vec3<f32>, n: vec3<f32>, v: vec3<f32>, pw: f32, scatter: f32) -> vec3<f32> { return vec3<f32>(0.0); }
