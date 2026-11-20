//! The event board, its ground, notices and timers, the kill law and chapter events: the rules every world event's
//! row, card and line pass through on the client.

// The JS's `!(a >= b)` keeps a NaN on the true side; the negations stay as written.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod chapter;
pub mod ground;
pub mod kill_law;
pub mod kinds;
pub mod model;
pub mod notices;
pub mod seat_clock;
pub mod timers;
pub mod toasts;
pub mod way;
