//! The wild zone's PvP side and its network, ported from the JS in `src/`: the flag and its host (`flag`), the villain
//! meter and the watch's hunt (`villain`), the flag's limits (`rules`), the PvP kit and set (`kit`, `set`), the relay's
//! vitals ledgers and the `vit` report's declarations (`vitals`), my blows and the body's pick on the `wild` frame
//! (`fight`), the referee's kin law (`referee`), the fall receipts (`receipt`), the remains' fit (`remains`), the
//! room's remains on my side (`remains_book`) and the HUD's lock (`hud`).
//!
//! CLIENT-DECIDES, kept so both clients match:
//! - `fight::WildFight::blow`: a blow's damage `d` is the striker's own roll (src/net/wild/wildFight.js `blow`).
//! - `fight::WildFight::offer_worn`: the fallen's game lists its own worn offer (src/net/wild/wildFight.js `offerWorn`).
//! - `vitals::vitals_report`: an unflagged or unheard report anchors the ledgers at the game's own magicka and fatigue,
//!   and a report's declarations are the game's word (src/net/wild/pvpVitals.js `vitalsReport`).

// The JS's `!(a < b)` reads NaN as the JS does; the port keeps those comparisons as written.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod fight;
pub mod flag;
pub mod hud;
pub mod js;
pub mod kit;
pub mod receipt;
pub mod referee;
pub mod remains;
pub mod remains_book;
pub mod rules;
pub mod set;
pub mod text;
pub mod villain;
pub mod vitals;
