//! Starfall: the festival's falling stars, their law and clock, the covens and their masters, where a night's stars
//! fall, what the page shows and says of them, a held star's receipt, claims and spoils. Each file names the JS it
//! ports.

// The JS's comparisons are kept as written: a negated one is true for NaN, which the port must keep.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod client;
pub mod coven;
pub mod law;
pub mod night;
pub mod receipt;
pub mod sites;
pub mod spoils;
pub mod words;
