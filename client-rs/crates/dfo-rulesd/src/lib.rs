//! The rule files dfo-rulesc did not reach: the src/net laws, the src/systems, ai and characters files the triage
//! marked RULE that no crate names, and the JS dfo-rulesc waited on (skillUseGain, questKept, the temper, master and
//! product laws over the recipes, itemTransfer, itemActs, cardPackActs, bountyQuarry, the enemy motor). Each module
//! names the JS file it ports and what it leaves out. The servers referee every outcome; the rules the JS client still
//! decides are listed in `crates/dfo-rulesd/README.md` under CLIENT-DECIDES.

// `!(a > b)` is the JS's own test, true when either side is NaN: the ports keep it word for word.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub use dfo_rulesc::js;

// src/net
pub mod net;
// src/systems
pub mod systems;
// src/ai and src/characters/enemy
pub mod ai;
// src/combat
pub mod combat;
// src/characters
pub mod characters;
