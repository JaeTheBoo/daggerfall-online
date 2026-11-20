//! Raids: a town's raid as every machine reads it (`law`), its kind (`kinds`), the day's roll and the lines
//! (`parties`), a town's thanks (`spoils`), its receipt (`receipt`) and its claim (`claims`), and the sea raiders
//! (`sea`). `util` holds what the dragon and staff modules share with these.

pub mod claims;
mod front;
pub mod kinds;
pub mod law;
pub mod parties;
pub mod receipt;
pub mod sea;
pub mod spoils;
pub mod util;

pub use front::{front_lanes, front_stands};
