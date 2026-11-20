//! Wagons, their rules: the paint ([`looks`]), the seats in the back ([`seats`]) and the riders on them
//! ([`riders`]), the town watch ([`warden`]) and the yard's mend ([`mend`]).
// The JS's NaN-aware comparisons are written as the JS writes them.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod looks;
pub mod mend;
pub mod riders;
pub mod seats;
pub mod warden;
