//! A worked vein cracks (src/systems/veinCrack.js): the batch's crack field (the share worked and the pattern's seed)
//! and the shader block the billboard passes compose. A seam is the texel's colour taken down, lit as the flat is.
// `!(x > 0.0)` keeps the JS's NaN arm: a NaN is not past the line.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

/// A crack's cell, in the art's own texels.
pub const VEIN_CRACK_CELL: f64 = 7.0;
/// What a seam keeps of the texel's colour.
pub const VEIN_CRACK_SHADE: f64 = 0.3;
/// A seam's turn to open: its own share and its distance from the face's heart, weighted.
pub const VEIN_CRACK_ORDER_OWN: f64 = 0.35;
pub const VEIN_CRACK_ORDER_HEART: f64 = 0.75;

/// src/systems/veinCrack.js setBatchCrack: the batch's `crack` field at `share` worked (0 or less: whole, None).
pub fn batch_crack(share: f64, seed: f64) -> Option<[f64; 2]> {
    if !(share > 0.0) {
        return None;
    }
    Some([share.min(1.0), if seed.is_finite() { seed - seed.floor() } else { 0.0 }])
}

/// src/systems/veinCrack.js crackSeedOf: a node's pattern off its key (FNV-1a over its UTF-16 units), 0..1.
pub fn crack_seed_of(key: &str) -> f64 {
    let mut h: u32 = 2166136261;
    for u in key.encode_utf16() {
        h ^= u as u32;
        h = h.wrapping_mul(16777619);
    }
    h as f64 / 4294967296.0
}

/// src/systems/veinCrack.js FLAT_CRACK_GLSL in WGSL: `vein_crack_shade(uv, size, crack)` is what the texel at `uv` of a picture
/// `size` texels keeps of its colour (1 whole, VEIN_CRACK_SHADE on an open seam); `crack` is the batch's field.
pub const FLAT_CRACK_WGSL: &str = r#"
fn crack_hash(c: vec2<f32>, seed: f32) -> f32 { return fract(sin(dot(c, vec2<f32>(127.1, 311.7)) + seed * 61.7) * 43758.5453); }
fn crack_site(c: vec2<f32>, seed: f32) -> vec2<f32> {
  return c + 0.2 + 0.6 * vec2<f32>(crack_hash(c, seed), crack_hash(c + vec2<f32>(31.7, 11.3), seed));
}
fn vein_crack_shade(uv: vec2<f32>, size: vec2<f32>, crack: vec2<f32>) -> f32 {
  if (crack.x <= 0.0) { return 1.0; }
  let texel = floor(uv * size) + 0.5;
  let p = texel / 7.0;
  let cell = floor(p);
  var d1 = 1e9; var d2 = 1e9;
  var c1 = cell; var c2 = cell;
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let c = cell + vec2<f32>(f32(i), f32(j));
      let d = length(p - crack_site(c, crack.y));
      if (d < d1) { d2 = d1; c2 = c1; d1 = d; c1 = c; } else if (d < d2) { d2 = d; c2 = c; }
    }
  }
  if ((d2 - d1) * 7.0 > 1.0) { return 1.0; }
  let own = crack_hash(c1 + c2 + c1 * c2 * 0.013, crack.y);
  let heart = length(texel / size - 0.5) * 1.6;
  return select(1.0, 0.30, crack.x >= own * 0.35 + heart * 0.75);
}
"#;
