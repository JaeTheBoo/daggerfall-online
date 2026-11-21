//! The actors' rules: foe AI and navigation, points of interest, the player's own rules, character and enemy tables,
//! and the combat rules no other crate holds. Each module names the `src/` file it ports.
//!
//! Server authority: the client shows and predicts with these rules. Where the JS client decides an outcome the
//! server should own, the module says `CLIENT-DECIDES` and the crate's report lists it.
// The ports keep the JS's comparisons as written: `!(a <= b)` and `x < lo || x > hi` treat NaN as the JS does,
// which `partial_cmp` rewrites and `RangeInclusive::contains` would not.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

pub mod ai;
pub mod combat;
pub mod enemy;
pub mod formats;
pub mod nav;
pub mod player;
pub mod poi;
pub mod shared;
