//! Port of src/render/wetGlsl.js: the wet world on the enhanced lane (the ground darkens and shines, puddles stand
//! on road stone, drops ring them while it rains, the sun glints in them) as a WGSL chunk, `shaders/wet.wgsl`, and
//! its dials. Zero wetness draws the classic look untouched.
//!
//! Left to the including program: the uniforms the GLSL read (uWet and the sun, fog and ambient come in as
//! arguments), the lane's `wet_fresnel` and the snow cover's `snow_noise`, neither ported yet; and the window glint
//! and puddle-proxy passes that read the WIN_GLINT and PUDDLE dials.

/// How dark a soaked surface's albedo goes (ground, then walls), and a puddle's on top of it.
pub const WET_DARK: f64 = 0.55;
pub const WET_WALL_DARK: f64 = 0.8;
pub const PUDDLE_DARK: f64 = 0.1;
/// A puddle's wet lobe, its glint gain, and a lit window's glint gain.
pub const PUDDLE_GLOSS: f64 = 1024.0;
pub const PUDDLE_GLINT: f64 = 5.0;
pub const PUDDLE_WIN_GLINT: f64 = 3.0;
/// Kill the Blinn column along the view on the ground (0 = isotropic).
pub const PUDDLE_STRETCH: f64 = 9.0;
/// Window glint: near keeps the lattice, far dissolves the hard square; metres to the window.
pub const WIN_GLINT_LOD0: f64 = 0.5;
pub const WIN_GLINT_LOD1: f64 = 3.0;
pub const WIN_GLINT_NEAR_M: f64 = 4.0;
pub const WIN_GLINT_FAR_M: f64 = 16.0;
pub const WIN_GLINT_FADE_M: f64 = 22.0;
/// How much of the ambient a night mirror shows.
pub const WET_SKY_AMBIENT: f64 = 0.5;
/// A wall's gloss; soil and damp road never sheen.
pub const WET_SHEEN: f64 = 0.2;
pub const WET_SHEEN_SOIL: f64 = 0.0;
pub const WET_SHEEN_ROAD: f64 = 0.0;
pub const PUDDLE_SHEEN_SOIL: f64 = 0.0;
/// How wide the puddle's edge is, in the noise's 0..1.
pub const PUDDLE_EDGE: f64 = 0.22;
/// Puddles: the flat they need (n.y), their noise salt ('PUDD'), how far their threshold falls at a full fill.
pub const PUDDLE_FLAT: [f64; 2] = [0.96, 0.995];
pub const PUDDLE_SALT: u32 = 0x50554444;
pub const PUDDLE_SPREAD: f64 = 0.45;
/// Ripples: a drop cell's side (m), drops a second in a cell, the fade distance (m), ring half-width in cell units,
/// the slope a ring puts on the face.
pub const RIPPLE_CELL_M: f64 = 0.28;
pub const RIPPLE_RATE: f64 = 1.25;
pub const RIPPLE_NEAR_M: f64 = 30.0;
pub const RIPPLE_WIDTH: f64 = 0.14;
pub const RIPPLE_SLOPE: f64 = 0.32;
/// Ring radius in cell units grows from GROW0 to GROW0 + GROW1 over the drop's life.
pub const RIPPLE_GROW0: f64 = 0.08;
pub const RIPPLE_GROW1: f64 = 0.85;
/// The most of the sky a wet surface shows.
pub const WET_SKY_MAX: f64 = 0.9;
/// src/render/snowCoverGlsl.js SNOW_TILE_M: a ground tile's side (m).
pub const SNOW_TILE_M: f64 = 6.4;

/// src/render/airPass.js glslFloat: an integer gets its `.0`, anything else prints as JS prints it.
pub fn wgsl_float(v: f64) -> String {
    if v.fract() == 0.0 && v.is_finite() {
        format!("{}.0", dfo_js::num_str(v))
    } else {
        dfo_js::num_str(v)
    }
}

/// Fills a chunk's UPPER_CASE tokens, the longest name first so none eats another's head.
pub(crate) fn fill(src: &str, tokens: &mut [(&str, String)]) -> String {
    tokens.sort_by_key(|(k, _)| std::cmp::Reverse(k.len()));
    tokens.iter().fold(src.to_string(), |s, (k, v)| s.replace(k, v))
}

/// The wet chunk (RAIN_WET_GLSL with RAIN_GROUND_GLSL) as WGSL, its dials filled.
pub fn wet_wgsl() -> String {
    let f = wgsl_float;
    fill(
        include_str!("shaders/wet.wgsl"),
        &mut [
            ("RIPPLE_CELL_M", f(RIPPLE_CELL_M)),
            ("RIPPLE_RATE", f(RIPPLE_RATE)),
            ("RIPPLE_WIDTH", f(RIPPLE_WIDTH)),
            ("RIPPLE_GROW0", f(RIPPLE_GROW0)),
            ("RIPPLE_GROW1", f(RIPPLE_GROW1)),
            ("RIPPLE_NEAR_FROM_M", f(RIPPLE_NEAR_M * 0.4)),
            ("RIPPLE_NEAR_M", f(RIPPLE_NEAR_M)),
            ("RIPPLE_SLOPE", f(RIPPLE_SLOPE)),
            ("PUDDLE_DARK", f(PUDDLE_DARK)),
            ("WET_SHEEN", f(WET_SHEEN)),
            ("WET_SKY_AMBIENT", f(WET_SKY_AMBIENT)),
            ("WET_SKY_MAX", f(WET_SKY_MAX)),
            ("SNOW_TILE_M", f(SNOW_TILE_M)),
            ("PUDDLE_SALT_1u", format!("{}u", PUDDLE_SALT + 1)),
            ("PUDDLE_SALTu", format!("{PUDDLE_SALT}u")),
            ("PUDDLE_SPREAD", f(PUDDLE_SPREAD)),
            ("PUDDLE_EDGE", f(PUDDLE_EDGE)),
            ("PUDDLE_FLAT_0", f(PUDDLE_FLAT[0])),
            ("PUDDLE_FLAT_1", f(PUDDLE_FLAT[1])),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_print_as_glsl_float() {
        assert_eq!(wgsl_float(30.0), "30.0");
        assert_eq!(wgsl_float(0.28), "0.28");
        assert_eq!(wgsl_float(RIPPLE_NEAR_M * 0.4), "12.0");
        assert!(!wet_wgsl().contains("RIPPLE_"));
    }
}
