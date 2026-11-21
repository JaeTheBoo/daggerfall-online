//! The wild zone: Cyrodiil's open PvP province and the open Eltheric Ocean, ported from `src/systems/wild/`.
//!
//! The zone is keyed by world map pixel, in the Bay and past it: a mask of cells (`mask`) answers whether a pixel is
//! in the zone, near it, and in which ring; the rings set loot and fees. The client shows and predicts with these
//! rules; the account service and the relays referee the fights, the falls and the drops.
//!
//! CLIENT-DECIDES (kept so both clients match, each marked where it happens): the notice roll of a foe in the zone
//! (`alert`), the zone's foes' health, damage and extra loot pile (`zone`), the day's halls and their foes (`halls`),
//! the giants' walk (`giants`), and the fee of a journey inside the zone (`zone::wild_journey`).

// `!(a <= b)` is the JS's own test, true for NaN; kept as written so a NaN input answers as the JS does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod alert;
pub mod cyrodiil;
pub mod death;
pub mod drop;
pub mod edge;
pub mod ether;
pub mod giants;
pub mod grace;
pub mod halls;
pub mod hosts;
pub mod insure;
pub mod js;
pub mod mask;
pub mod rejoin;
pub mod safe;
pub mod store_lock;
pub mod text;
pub mod zone;
