//! The Elite Breach (Elite Gates) and the elite foes, as the client shows and predicts them.
//!
//! Each submodule names the JS file it ports. The relay referees every run: spoils, kills, health, the halls' specs
//! and the count. What is here is what the client reads, draws, and predicts while it waits for the relay's word.

// `!(x > 0.0)` is the JS's own test and is true for NaN, which the rules rely on; the tables' builders take a row whole.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::too_many_arguments)]

pub mod clock;
pub mod floor;
pub mod foes;
pub mod frag;
pub mod law;
pub mod link;
pub mod lords;
pub mod pay;
pub mod rng;
pub mod run;
pub mod shape;
pub mod span;
pub mod spire;
pub mod text;
pub mod vestige;
