//! The combat laws the scene hosts share (src/scenes/hostCombat.js), each held to the JS by a conformance part
//! (`conformance/dfo-rulest/<part>.mjs`). See README.md for what each module ports.

// `!(a > b)` is the JS's own test, true when either side is NaN: the ports keep it word for word.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod door;
pub mod kit;
pub mod landing;
pub mod sounds;
pub mod stand_ask;
pub mod voices;

/// One positional play (`audio.play3d(clip, at, volume, { maxDistance, distanceModel, pitch })`): the host's audio
/// device plays it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play3d {
    pub clip: i64,
    pub at: [f64; 3],
    pub volume: f64,
    pub max_distance: f64,
    /// `distanceModel: 'linear'`; otherwise the device's own rolloff.
    pub linear: bool,
    /// The playback rate; `None` the clip's own.
    pub pitch: Option<f64>,
}
