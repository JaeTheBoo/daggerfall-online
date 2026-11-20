//! The render scale (src/systems/renderScale.js): the world drawn into an image of the world rect times the scale and
//! presented to the full rect; the HUD and menus are never scaled, and Retro Picture Mode's own image wins over it.
//! A tier is matched by its STRING, as the Features tile matches it: "0.750" or ".5" is no tier.

/// The 'render-scale' row's tiers (src/systems/features.js), largest first.
pub const RENDER_SCALES: [f64; 5] = [1.0, 0.85, 0.75, 0.67, 0.5];
const TIER_WORDS: [&str; 5] = ["1", "0.85", "0.75", "0.67", "0.5"];

/// src/systems/renderScale.js renderScaleOf: a stored or door value as a render scale, None when it names no tier.
pub fn render_scale_of(v: Option<&str>) -> Option<f64> {
    let v = v.filter(|s| !s.is_empty())?;
    TIER_WORDS.iter().position(|w| *w == v).map(|i| RENDER_SCALES[i])
}

/// src/systems/renderScale.js renderScaleSetting: the `?renderscale=` door, else the player's tier, else 100%.
pub fn render_scale_setting(door: Option<&str>, pref: Option<&str>) -> f64 {
    render_scale_of(door).or_else(|| render_scale_of(pref)).unwrap_or(1.0)
}
