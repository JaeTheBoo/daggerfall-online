//! The frames the game client speaks, as the JS client speaks them today.
//!
//! Every type here mirrors a rule in `src/net/wire.js` (relay), `src/net/gsWire.js` (game server) or the
//! account service's routes. The JS stays the source of truth: `conformance/` turns its rules into fixtures
//! and the tests in this crate must read and write each fixture byte for byte.

/// The relay protocol version this crate speaks (`RELAY_VERSION` in `src/net/wire.js`).
pub const RELAY_VERSION: &str = "world347";

pub mod account;
pub mod gs;
pub mod relay;
