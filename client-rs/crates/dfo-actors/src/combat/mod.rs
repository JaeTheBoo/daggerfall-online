//! The combat rules no other crate holds: `stats` (src/combat/combatStats.js), `blood` (src/combat/blood/bloodMarks.js), `diverse`
//! (src/combat/diverseWeapons/diverseWeaponsAssets.js, src/combat/diverseWeapons/diverseWeaponsIcons.js over the index), `swap` (src/combat/weapon/swapPace.js),
//! `rri` (src/combat/rriEnemyEquipment.js's picks) and `voices` (src/combat/combatVoices.js).

pub mod blood;
pub mod diverse;
mod diverse_index;
pub mod rri;
pub mod stats;
pub mod swap;
pub mod voices;
