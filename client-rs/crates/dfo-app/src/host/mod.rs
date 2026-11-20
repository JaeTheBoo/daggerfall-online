//! The host's wiring: what the JS keeps as module state behind a setter, a listener door, a registry or a timer
//! (src/systems' doors, src/net's clocks), held here as plain Rust state the client owns. A served row reaches it
//! through [`doors::Doors::serve`] on the Feed path; a request leaves as an [`dfo_intent::Intent`]; a timer is a
//! step of the client's frame. Nothing here decides an outcome: each rule it wraps is its crate's, named beside it.

pub mod clock;
// shortcut: the served rows reach `Doors::serve` and the rules' hosts only from the online game layer, and this
// client runs the offline viewer; drop the allows when the app drives a NetWorld.
#[allow(dead_code)]
pub mod doors;
#[allow(dead_code)]
pub mod rules;
pub mod shots;
pub mod walk;
