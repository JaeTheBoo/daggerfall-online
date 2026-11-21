//! The naval host (src/scenes/naval/navalHost.js `createNavalHost`), stood as far as the client's sea needs it: the
//! storm's strikes the sea's ventures read.

pub mod strikes;

/// The naval host's state, stepped from the client's frame.
#[derive(Default)]
pub struct NavalHost {
    /// world.js `lightning`: the storm overhead's strikes (`seaVentures.step(lightning?.strikes ?? 0)`).
    pub strikes: strikes::Strikes,
}
