//! `src/systems/enhancedSounds.js`: one switch for the port's own sounds (the wind, the climb, the horse, the soundscape),
//! under the enhanced skin. The key does not begin with `enhanced` so the online lane does not force it on.

use serde_json::Value;

/// The pref's key.
pub const ENHANCED_SOUNDS_KEY: &str = "soundEnhancements";

/// `enhancedSoundsOn()`: the enhanced skin and a truthy pref.
pub fn enhanced_sounds_on(enhanced: bool, pref: &Value) -> bool {
    enhanced && crate::js::truthy(pref)
}
