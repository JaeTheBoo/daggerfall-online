//! The sea serpent: its law and clock, its body, what the page reads of its brain, its blows on a ship, where it
//! rises and what the omen says, its receipt and claims, its hoard's numbers and sounds, and the page's link to the
//! fight. Each file names the JS it ports.

// The JS's comparisons are kept as written: a negated one is true for NaN, which the port must keep.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod body;
pub mod brain;
pub mod law;
pub mod link;
pub mod receipt;
pub mod site;
pub mod spoils;
pub mod strike;
