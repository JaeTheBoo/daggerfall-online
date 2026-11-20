//! The Revenant system (`src/systems/revenant`): a foe that kills you, or that you let get away, comes back for
//! you - named, ranked, scarred, adapted to how you fought it. Beaten, it kneels and you kill it or spare it; spared,
//! it is sworn to you, and walks at your side, wears your gear, grows by its stars and goes abroad on errands.
//!
//! Each JS file is a submodule here, held to the JS by `conformance/tail/revenant.mjs`. A record is the JS's JSON
//! object (`serde_json::Value`), read as the JS reads it; the JS's module state (the list, the retinue's clocks) is
//! a plain struct the caller owns; every draw (`Math.random`) is the caller's `rolls`.
//!
//! The outcomes the JS client still decides (the loot, the trophy, an errand's haul when the home does not serve it)
//! are ported so the client predicts the same, and listed in `notes/revenant.md` under CLIENT-DECIDES.

pub mod arts;
pub mod companions;
pub mod data;
pub mod errands;
pub mod events;
pub mod fate;
pub mod feud;
pub mod gear;
pub mod js;
pub mod kinds;
pub mod lair;
pub mod mark;
pub mod personality;
pub mod record;
pub mod registry;
pub mod sheet;
pub mod stars;
pub mod trophy;
pub mod unquiet;
