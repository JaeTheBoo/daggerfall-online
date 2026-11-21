//! The street watch (`src/scenes/cityGuards.js`): the crime response's spawn law, the town's defenders, the villain
//! hunt's ring, the roster's walk-offs, frightened run and countdown, and what a blow on a watchman levies.
//! See README.md for what each module ports and the parts of cityGuards.js that are drawing or wiring.

// `!(x > y)` is the JS's own test, true for NaN as the JS's is.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod civil;
pub mod law;
pub mod roster;
pub mod spawn;
