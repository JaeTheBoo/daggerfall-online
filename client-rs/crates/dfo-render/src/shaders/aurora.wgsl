// Port of src/render/auroraPass.js AURORA_ALONG + AURORA_FS + AURORA_ADD_FS: the aurora's curtains marched along each
// pixel's ray and ADDED to the sky at the far plane (one, one; the buffer's alpha kept), depth tested LEQUAL so the
// land stands over it. The constants (AURORA_*) are written in by aurora_pass.rs from the JS's own.
// DEPARTURE: the march runs at the frame's own size, straight onto it (the JS marches into a map at the quality tier's
// share and adds the map); the dome map the water reflects (AURORA_DOME_FS) is not drawn.
struct Aurora {
  a: vec4<f32>,       // x = uWeight, y = uHang, z = uPixel, w = uSteps
  wave: vec4<f32>,    // xyz = uWave, w unused
  drift: vec4<f32>,   // xy = uDrift
  ray_lo: vec4<f32>,  // uRayLo
  ray_hi: vec4<f32>,  // uRayHi
  ray_f: vec4<f32>,   // uRayF
};
@group(1) @binding(0) var<uniform> au: Aurora;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
  var p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
  var o: VsOut;
  o.ndc = p[vi];
  o.pos = vec4<f32>(p[vi], 1.0, 1.0);
  return o;
}

fn hash12(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
fn row_noise(x: f32, row: f32) -> f32 {
  let i = floor(x); let u = fract(x);
  return mix(hash12(vec2<f32>(i, row)), hash12(vec2<f32>(i + 1.0, row)), u * u * (3.0 - 2.0 * u));
}
fn arc_at(Q: vec2<f32>, k: f32, row_lo: f32, row_hi: f32, row_f: f32, inv: vec4<f32>, lod_r: f32, lod_w: f32) -> vec2<f32> {
  let x = Q.x;
  let wave = W0A * sin(x * W0F + au.wave.x + k * 2.1) + W1A * sin(x * W1F + au.wave.y + k * 4.7)
    + W2A * (1.0 - lod_w) * sin(x * W2F + au.wave.z + k * 1.3);
  let across = Q.y - (au.a.y + (k - 1.0) * ARC_GAP) - wave;
  let a2 = across * across;
  let swell = 0.55 + 0.45 * sin(x * 0.9 + au.drift.x + k * 1.7);
  let es = a2 * inv.x;
  var sheet = 0.0;
  if (es < 7.6) {
    let rx = x * 7.0 + wave * 3.0;
    let rays = 0.25 + 0.75 * smoothstep(0.2, 0.8, mix(row_noise(rx, row_lo), row_noise(rx, row_hi), row_f));
    sheet = exp(-es) * inv.y * mix(rays, 0.625, lod_r);
  }
  return vec2<f32>(sheet, exp(-a2 * inv.z) * inv.w) * swell;
}
fn aurora_along(dir: vec3<f32>, frag: vec2<f32>) -> vec3<f32> {
  if (dir.y <= 0.0) { return vec3<f32>(0.0); }
  let up = max(dir.y, 0.035);
  let q0 = dir.xz / up;
  let span = au.a.z / (up * up) * 1.75;
  let lod_r = smoothstep(0.25, 0.6, span * 7.0 / 6.2832);
  let lod_w = smoothstep(0.25, 0.6, span * W2F / 6.2832);
  let lod_h = smoothstep(0.25, 0.6, span * 1.7 / 6.2832);
  let hem_h = 1.0 + 0.22 * sin(q0.x * 0.8 + au.drift.y) + 0.3 * (1.0 - lod_h) * (row_noise(q0.x * 1.7, 3.0) - 0.5);
  let y_lo = min(q0.y * hem_h, q0.y * (hem_h + DEPTH));
  let y_hi = max(q0.y * hem_h, q0.y * (hem_h + DEPTH));
  if (y_hi < au.a.y - (ARC_GAP + REACH) || y_lo > au.a.y + (ARC_GAP + REACH)) { return vec3<f32>(0.0); }
  let steps = au.a.w;
  let jitter = hash12(frag);
  let step2 = length(q0) * DEPTH / steps;
  let s_var = SHEET_VAR + step2 * step2 / 12.0;
  let g_var = GLOW_VAR + step2 * step2 / 12.0;
  let inv = vec4<f32>(0.5 / s_var, sqrt(SHEET_VAR / s_var), 0.5 / g_var, sqrt(GLOW_VAR / g_var));
  var col = vec3<f32>(0.0);
  for (var i = 0; i < MAX_STEPS; i++) {
    if (f32(i) >= steps) { break; }
    let hn = (f32(i) + jitter) / steps;
    let Q = q0 * (hem_h + DEPTH * hn);
    let s = 0.7 * arc_at(Q, 0.0, au.ray_lo.x, au.ray_hi.x, au.ray_f.x, inv, lod_r, lod_w)
      + arc_at(Q, 1.0, au.ray_lo.y, au.ray_hi.y, au.ray_f.y, inv, lod_r, lod_w)
      + 0.55 * arc_at(Q, 2.0, au.ray_lo.z, au.ray_hi.z, au.ray_f.z, inv, lod_r, lod_w);
    let hem = smoothstep(0.0, 0.06 + 1.0 / steps, hn) * exp(-hn * 2.4);
    col += (mix(HEM, CROWN, smoothstep(0.2, 0.85, hn)) * s.x + GLOW * 0.12 * s.y) * hem;
  }
  col *= GAIN * 12.0 / steps * au.a.x * min(inverseSqrt(up), HORIZON_LIFT) * smoothstep(0.01, 0.12, dir.y);
  let m = max(col.g, col.b);
  if (m > 1e-5) { col *= PEAK * (1.0 - exp(-m / PEAK)) / m; }
  col += (jitter - 0.5) / 255.0 * step(0.004, col.g + col.b);
  return max(col, vec3<f32>(0.0));
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  // the pixel's ray in the world (src/render/newEraPass.js NEWERA_SKY_FS's way: the view's rotation transposed)
  let rot = mat3x3<f32>(frame.view[0].xyz, frame.view[1].xyz, frame.view[2].xyz);
  let cam = vec3<f32>(i.ndc.x / frame.proj[0][0], i.ndc.y / frame.proj[1][1], -1.0);
  let dir = normalize(transpose(rot) * cam);
  return vec4<f32>(aurora_along(dir, i.pos.xy), 0.0);
}
