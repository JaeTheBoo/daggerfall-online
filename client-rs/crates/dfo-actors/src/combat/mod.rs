//! The combat rules no other crate holds: `stats` (combatStats.js), `blood` (bloodMarks.js), `diverse`
//! (diverseWeaponsAssets.js, diverseWeaponsIcons.js over the index), `swap` (swapPace.js), `meaner`
//! (pcaaoMeanerMonsters.js), `rri` (rriEnemyEquipment.js's picks) and `voices` (combatVoices.js).

pub mod blood;
pub mod diverse;
mod diverse_index;
pub mod meaner;
pub mod rri;
pub mod stats;
pub mod swap;
pub mod voices;
