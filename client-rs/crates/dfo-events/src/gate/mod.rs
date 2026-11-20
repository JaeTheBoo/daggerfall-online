//! Oblivion gates - Dagon's Breach: the gate's law (when, where, which room, his marks and the night's portents), its
//! omen on this screen, its site on the map, the court's floors, the Warden's arsenal and what it strikes, his host,
//! the rite, the crowd, the score, the receipts and the spoils' rows.
//!
//! JS sources: `src/net/gate/gateLaw.js` (`law`), `gateMods.js` (`mods`), `gateBrain.js` (`brain`, its client-read
//! constants and pure helpers), `gateStrike.js` (`strike`), `gateRite.js` (`rite`), `gateCrowd.js` (`crowd`),
//! `gateClaims.js` (`claims`), `gateCourts.js` (`courts`), `gateLink.js` (`link`), `gateReceipt.js` and
//! `titheReceipt.js` (`receipt`); `src/systems/gate/gateOmen.js` (`omen`), `gateSite.js` and `theatreGateSite.js`
//! (`site`), `gateScore.js` (`score`), `gateSpoils.js` (`spoils`); `src/systems/activateGate.js` (`activate`) and
//! `src/systems/gainGate.js` (`gain`). The shared clock and the provinces' turns they read are in `clock`.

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
