//! Delves: a dungeon's encounter sites, their law, pieces and words. Each file names the JS it ports.

// The JS's comparisons are kept as written: a negated one is true for NaN, which the port must keep.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod law;
pub mod words;
