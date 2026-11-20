//! The rest of `src/net` as the client shows and predicts it, and the region name generators.
//!
//! The relay and the game server referee every outcome. Each module names the JS file it ports; rules where today's
//! JS client decides an outcome are listed as CLIENT-DECIDES in the crate's report.

pub mod js;

pub mod elite;
pub mod laws;
pub mod names;
pub mod peer;
pub mod sea;
pub mod side;
