//! The Warden's Arsenal on this screen (src/scenes/gate/gateArsenal.js), its display side: the order under the
//! crosshair for each mark, and the rims its shapes are drawn in. Who is marked, the Chains' pull and every blow's
//! verdict are dfo-events::gate::strike's.

/// ARSENAL_TEXT: the one thing to do.
pub const TEXT_CHAINED: &str = "Chained! Run from him!";
pub const TEXT_BRANDED: &str = "Dagon's Brand is on you. Keep clear of the others!";
pub const TEXT_NEAR_BRAND: &str = "Dagon's Brand! Keep clear!";
pub const TEXT_TORMENT_ME: &str = "Shared Torment on you. Gather the others!";
pub fn text_torment_other(name: &str) -> String {
    format!("Shared Torment! Stand with {name}!")
}
pub const TEXT_TORMENT_ANON: &str = "Shared Torment! Stand in the gold!";
pub const TEXT_GAZE: &str = "Look away!";

/// The Gaze's rim (white), the Torment's (its ring's gold), the Chains' past the break (the safe edge).
pub const GAZE_COLOR: [f64; 3] = [1.0, 0.97, 0.9];
pub const TORMENT_RIM: [f64; 3] = [1.0, 0.82, 0.3];
pub const CHAIN_FREE_RIM: [f64; 3] = [0.72, 0.95, 1.0];
/// A blow's last moment (ms; the telegraph's TELEGRAPH_NOW_MS).
pub const NOW_MS: f64 = 180.0;
