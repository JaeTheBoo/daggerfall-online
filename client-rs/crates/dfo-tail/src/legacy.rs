//! Project Legacy, the family line (`src/systems/legacy`): the record of persons and its inheritance, the span and
//! Arkay's toll, courting and the wedding, the house's news, heirlooms and remains, the bloodline in the world, the
//! tree's layout, the store and the birth's handoff - and the host's and the realm line's rule parts
//! (`src/scenes/legacyHost.js`, `src/scenes/legacyRemainsStand.js`, `src/systems/legacy/realmLine.js`).
//!
//! A family is its JSON record (`serde_json::Value`), changed as the JS changes it; `jsv` holds the JS value rules it
//! is read by. Rolls take the caller's dice, the name banks are the caller's (`family::NameBanks`), and a member's
//! look is held to the hello's law by the caller (`family::LookLaw`, `src/net/wire.js` validLook in `dfo-wire`).
//! `notes/legacy.md` lists what the client still decides that the realm should own.

pub mod age;
pub mod deeds;
pub mod family;
pub mod heirloom;
pub mod host;
pub mod household;
pub mod influence;
pub mod jsv;
pub mod law;
pub mod leaf;
pub mod marriage;
pub mod places;
pub mod revived;
pub mod store;
pub mod tables;
pub mod tree;
pub mod union_kin;
pub mod waiting;
