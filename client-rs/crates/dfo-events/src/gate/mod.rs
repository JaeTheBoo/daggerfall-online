//! Oblivion gates - Dagon's Breach: the gate's law (when, where, which room, his marks and the night's portents), its
//! omen on this screen, its site on the map, the court's floors, the Warden's arsenal and what it strikes, his host,
//! the rite, the crowd, the score, the receipts and the spoils' rows.
//!
//! Each module names its JS source in `src/net/gate/`, `src/systems/gate/`, `src/systems/activateGate.js` or `src/systems/gainGate.js`; the
//! shared clock and the provinces' turns they read are in `clock`.

// The JS's `!(x > 0)` reads NaN as false; the port keeps that shape.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod activate;
pub mod brain;
pub mod claims;
pub mod clock;
pub mod courts;
pub mod crowd;
pub mod gain;
pub mod law;
pub mod link;
pub mod mods;
pub mod omen;
pub mod receipt;
pub mod rite;
pub mod score;
pub mod site;
pub mod spoils;
pub mod strike;
