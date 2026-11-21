//! The realm's gold gate: `src/systems/gainGate.js`. Its numbers only: the claim queue itself is the realm home's
//! session (net/realm), async and stateful, and lives with that session's port.

/// How long before claims that did not go are sent again, doubling to the most.
pub const GAIN_RETRY_MS: f64 = 2_000.0;
pub const GAIN_RETRY_MAX_MS: f64 = 30_000.0;
/// How long between asks for gold the home answers `wait`, and how many asks at most.
pub const PILE_WAIT_MS: f64 = 5_000.0;
pub const PILE_WAIT_TRIES: f64 = 72.0;
/// `TOLD.kind`: a source the server already paid or moved.
pub const TOLD_KIND: &str = "told";
