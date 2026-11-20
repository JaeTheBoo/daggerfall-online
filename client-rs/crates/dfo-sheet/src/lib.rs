//! The character sheet rules, ported from the JS in `src/`: what the client needs to show and predict a
//! character. Attributes and their live value, skills and their raise rules, levels and the level-up act, the
//! derived stats (health, fatigue, magicka, encumbrance, the jump multiplier the motor reads), races, career
//! bits, effects as shown, reputation, the sheet slice a page tells its home, the game server's sheet claim and
//! the classic character record.
//!
//! The JS stays the source of truth; `conformance/sheet.fixture.mjs` runs it over many generated characters and
//! the tests here match every number bit for bit. The server decides: where these rules decide an outcome (a
//! raise, a level-up's roll, a reputation change), the client runs them only to predict the server's answer.

// `!(a >= b)` is the JS's own test: it is true for NaN, which `a < b` is not
#![allow(clippy::neg_cmp_op_on_partial_ord)]
#![warn(missing_docs)]

pub mod advance;
pub mod character;
pub mod derived;
pub mod dfrandom;
pub mod effects;
pub mod faction;
pub mod gs_sheet;
pub mod js;
pub mod jspow;
pub mod jsval;
pub mod level;
pub mod master;
pub mod mentor;
pub mod races;
pub mod record;
pub mod rolls;
pub mod sheet_slice;
pub mod skills;
pub mod softcap;
pub mod special;
pub mod spread;
pub mod stats;
pub mod vitals;

pub use character::{ActiveEffect, Career, Character, PerSkill, PerStat, Skills, Stat};
