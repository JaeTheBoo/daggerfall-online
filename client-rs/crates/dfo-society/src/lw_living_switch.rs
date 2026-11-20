//! The living world's switch (`src/systems/livingWorld/livingSwitch.js`): the Features row `living-world`, on by
//! default and the enhanced skin's alone. The classic skin, and the row off, keep Daggerfall Unity's walkers. Read
//! where a town is built, so a change takes effect when a town next loads.

/// The preference's key.
pub const LIVING_WORLD_KEY: &str = "livingWorld";

/// `livingWorldOn()`: whether the streets are the living world's. `pin` a test's override; `enhanced` whether the
/// enhanced skin is on; `pref_off` whether the player's preference is stored as `false`.
pub fn living_world_on(pin: Option<bool>, enhanced: bool, pref_off: bool) -> bool {
    pin.unwrap_or(enhanced && !pref_off)
}
