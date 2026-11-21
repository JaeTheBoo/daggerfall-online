//! The sea's client rules, ported from the JS client (`src/systems/naval`, `src/systems/comeSailAway`, `src/net/sea`).
//!
//! The JS stays the source of truth. `conformance/sea.fixture.mjs` runs the JS rules and writes fixtures; the tests in
//! this crate must land on the same words and the same numbers, bit for bit.
//!
//! - [`acts`]: the sea's acts as the page asks them (the judge answers).
//! - [`wire`]: the `nv` word of the ships a client stands, the `hit` frame, and who stands a ship ([`wire::claim_beats`]).
//! - [`csa_wire`]: Come Sail Away's `sa` word, the boats a player owns.
//! - [`ballistics`], [`gunnery`]: a volley's balls, flown from its word.
//! - [`helm`]: a ship's helm and way, and a peer's boat led between words.
//! - [`damage`]: a ship's hurt as it is shown, and a ball's.
//! - [`law`]: the bounty and season boards as the client reads them.
//! - [`serpent`]: the sea serpent's body, drawn and aimed at from the relay's word.
// The port keeps the JS's own shape: `!(a > b)` is true for a NaN where `a <= b` is not, and a clamp written out reads
// as the JS's `clamp`, so a reader can hold the two side by side.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains, clippy::manual_clamp)]
pub mod acts;
pub mod ballistics;
pub mod boat;
pub mod captain;
pub mod cargo;
pub mod crew;
pub mod csa_wire;
pub mod damage;
pub mod gunnery;
pub mod helm;
pub mod js;
pub mod law;
pub mod marks;
pub mod serpent;
pub mod tables;
pub mod wire;
pub mod yard;
