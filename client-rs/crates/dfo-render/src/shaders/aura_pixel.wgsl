// The aura's pixel look (src/render/auraPixel.js AURA_PIXEL_CORE): aura_texel snaps a surface coordinate to its
// texel's middle and keeps that texel in aura_cell for the dither; aura_pixel cuts a colour - an added light's
// brightness, or a covering one's cover. Takes bayer4 from eg_common.wgsl. The footprint's derivatives are taken
// before any branch: WGSL asks them in uniform control flow, where GLSL let auraSnap take them after one.
const AURA_TEXEL: f32 = 0.0250;
const AURA_STEPS: f32 = 10.0;
const AURA_CARD_TEXELS: f32 = 32.0;
const AURA_CLOTH_TEXELS: f32 = 256.0;
const AURA_STRAND_TEXELS: f32 = 64.0;
var<private> aura_cell: vec2<f32>;
var<private> aura_px: f32 = 0.0;

fn aura_snap(p: vec2<f32>, n: vec2<f32>, foot: vec2<f32>, frag: vec2<f32>) -> vec2<f32> {
  aura_cell = floor(frag);
  if (any(1.0 / n <= foot)) { return p; }
  aura_cell = floor(p * n);
  return (aura_cell + 0.5) / n;
}

fn aura_texel(p: vec2<f32>, w: vec3<f32>, texel: f32, least: vec2<f32>, frag: vec2<f32>) -> vec2<f32> {
  let px = dpdx(p);
  let py = dpdy(p);
  let wx = dpdx(w);
  let wy = dpdy(w);
  let foot = abs(px) + abs(py);
  let det = px.x * py.y - py.x * px.y;
  aura_cell = floor(frag);
  if (abs(det) < 1e-14) { return p; }
  let m = vec2<f32>(length(wx * py.y - wy * px.y), length(wy * px.x - wx * py.x)) / abs(det);
  let n = max(exp2(max(ceil(log2(max(m, vec2<f32>(1e-6)) / texel) - 1e-6), vec2<f32>(0.0))), least);
  let q = aura_snap(p, n, foot, frag);
  if (all(q == p)) { aura_px = 0.0; } else { aura_px = max(m.x / n.x, m.y / n.y); }
  return q;
}

fn aura_levels(c0: vec3<f32>) -> vec3<f32> {
  let c = max(c0, vec3<f32>(0.0));
  let l = max(max(c.r, c.g), c.b);
  if (l <= 1e-5) { return vec3<f32>(0.0); }
  let k = floor(sqrt(l) * AURA_STEPS);
  let lo = k / AURA_STEPS;
  let hi = (k + 1.0) / AURA_STEPS;
  let q = select(lo, hi, (l - lo * lo) / (hi * hi - lo * lo) + bayer4(aura_cell) + 0.03125 >= 1.0);
  return c * (q * q / l);
}

fn aura_pixel(c: vec4<f32>, covers: bool) -> vec4<f32> {
  if (!covers) { return vec4<f32>(aura_levels(c.rgb), c.a); }
  let a = clamp(c.a, 0.0, 1.0);
  let q = min(floor(a * AURA_STEPS + bayer4(aura_cell) + 0.03125) / AURA_STEPS, 1.0);
  if (a * AURA_STEPS < 1.0) { return vec4<f32>(aura_levels(c.rgb), q); }   // a faint cover: its light alone, dithered
  return vec4<f32>(c.rgb * (q / a), q);
}
