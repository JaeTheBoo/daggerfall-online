//! Port of src/render/auraPixel.js: the aura's pixel look - a glow drawn at a Daggerfall flat's texel and cut to a few
//! dithered levels. The law in Rust (`aura_texels_per`) and the fragment half in WGSL (`AURA_PIXEL_WGSL`, after
//! eg_common.wgsl's bayer4). No pass draws an aura yet: a pass that does prepends EG_COMMON's bayer4 to this text.

/// A texel's side (m): a Daggerfall flat's pixel at scale 0.
pub const AURA_TEXEL_M: f64 = 0.025;
/// Surfaces the measured texel misleads take a count of their own: a card, the cloth, a wing's strand.
pub const AURA_CARD_TEXELS: f64 = 32.0;
pub const AURA_CLOTH_TEXELS: f64 = 256.0;
pub const AURA_STRAND_TEXELS: f64 = 64.0;
/// The light's levels, spaced by their square root so a dim glow keeps fine steps.
pub const AURA_PIXEL_STEPS: f64 = 10.0;
/// The fragment half: `aura_texel`, `aura_levels`, `aura_pixel`.
pub const AURA_PIXEL_WGSL: &str = include_str!("shaders/aura_pixel.wgsl");

/// `auraTexelsPer(metres, least)`: texels to a unit of a surface coordinate that spans `metres` - a power of two,
/// rounded up, so a texel is AURA_TEXEL_M at most and half of it at least; never under `least`.
pub fn aura_texels_per(metres: f64, least: f64) -> f64 {
    let n = if metres > 0.0 { 2f64.powf((((metres / AURA_TEXEL_M).log2()) - 1e-6).ceil().max(0.0)) } else { 1.0 };
    least.max(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wgsl_validates() {
        let src = format!("{}\n{AURA_PIXEL_WGSL}", BAYER);
        let module = wgpu::naga::front::wgsl::parse_str(&src).expect("aura_pixel.wgsl parses");
        wgpu::naga::valid::Validator::new(Default::default(), Default::default())
            .validate(&module)
            .expect("aura_pixel.wgsl validates");
    }

    // eg_common.wgsl's eg_mod and bayer4, which the aura's text takes.
    const BAYER: &str = "fn eg_mod(a: f32, b: f32) -> f32 { return a - b * floor(a / b); }
fn bayer4(p: vec2<f32>) -> f32 {
  let x = i32(eg_mod(p.x, 4.0));
  let y = i32(eg_mod(p.y, 4.0));
  let z = x ^ y;
  return f32(((z & 1) << 3u) | ((y & 1) << 2u) | (z & 2) | ((y >> 1u) & 1)) / 16.0;
}";
}
