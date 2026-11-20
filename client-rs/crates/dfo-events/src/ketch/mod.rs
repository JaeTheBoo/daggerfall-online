//! The Sky-Ketch: its law and clock, its deck, its constructs and Warden as the page reads them, its words, its
//! receipt and claims, its spoils' numbers, and the page's link to the ship. Each file names the JS it ports.

// The JS's comparisons are kept as written: a negated one is true for NaN, which the port must keep.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod brain;
pub mod claims;
pub mod constructs;
pub mod deck;
pub mod kit;
pub mod law;
pub mod link;
pub mod receipt;
pub mod spoils;
pub mod warden;
pub mod words;
