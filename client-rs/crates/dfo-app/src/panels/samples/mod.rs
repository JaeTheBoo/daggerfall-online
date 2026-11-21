//! The offline viewer's sample rows for the DFO windows, taken from each window crate's own example, so `--screen`
//! shows each window filled through the app's real path.

pub mod collections;
pub mod desk;
pub mod enh;
mod feed;
pub mod gate;
pub mod held;
pub mod naval;
pub mod places;
pub mod professions;
pub mod progress;
pub mod restgrim;
pub mod social_a;
pub mod social_b;
pub mod social_c;
pub mod social_d;

pub(crate) use feed::bay;
pub use feed::feed;

/// The examples' frame, pixels.
pub const W: u32 = 960;
pub const H: u32 = 600;
