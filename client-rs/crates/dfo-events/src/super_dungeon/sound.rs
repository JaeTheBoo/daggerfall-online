//! The Rift's bell, ported from `src/systems/superDungeon/sdRiftSound.js`: its key, the archive's voices it is made of,
//! its rate, length, level and range, its shape, and the way home's toll.
//!
//! Building the toll (`buildRiftBell` over src/systems/arena/arenaSound.js's voices and filters) and sounding it
//! (`startRiftBell`, `tollRiftBell`) are the audio engine's; they are not here.

/// The made sound's key on the engine.
pub const RIFT_BELL_KEY: &str = "sd:riftBell";
/// DAGGER.SND's records it is made of: the ship's bell, the bubbles.
pub const RIFT_BELL_RECORDS: (u32, u32) = (107, 114);
/// The rate it is built at, its length (one toll a loop) and its level (RMS).
pub const RIFT_BELL_RATE: f64 = 22050.0;
pub const RIFT_BELL_SECONDS: f64 = 6.5;
pub const RIFT_BELL_RMS: f64 = 0.07;
/// How far it is heard (full within the first, gone past the second, metres) and the engine's low-pass on it (Hz).
pub const RIFT_BELL_RANGE: (f64, f64) = (3.0, 40.0);
pub const RIFT_BELL_LOWPASS_HZ: f64 = 900.0;
/// The toll's shape: its pitch ratio, its echo's delay and share, the swell's rate and depth, the darkening's cutoff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiftBellShape {
    pub ratio: f64,
    pub echo_s: f64,
    pub echo: f64,
    pub swell_hz: f64,
    pub swell: f64,
    pub dark_hz: f64,
}
pub const RIFT_BELL_SHAPE: RiftBellShape =
    RiftBellShape { ratio: 0.62, echo_s: 0.33, echo: 0.35, swell_hz: 0.45, swell: 0.3, dark_hz: 1100.0 };
/// The way home's toll: the Rift's bell a fourth higher, heard across the arena.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomeToll {
    pub pitch: f64,
    pub ref_distance: f64,
    pub max_distance: f64,
}
pub const SD_HOME_TOLL: HomeToll = HomeToll { pitch: 4.0 / 3.0, ref_distance: 6.0, max_distance: 70.0 };
