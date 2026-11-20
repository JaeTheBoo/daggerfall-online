//! The crate's shared helpers: JavaScript's number rules (from `dfo_events::js`) and the JS math (from
//! `dfo_motor::jsmath`, V8's own ieee754 port, so -0 and the last bit match).

pub use dfo_events::js::*;
pub use dfo_motor::jsmath;
