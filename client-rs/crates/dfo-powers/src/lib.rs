//! Client rules for the powers a character carries beyond the sheet: the Firmament's stars, the werewolf's and the
//! vampire's forms, mounts, the staff's in-game tools and the glow a weapon wears in the hand. Each module names the
//! JS file it ports; the servers referee every outcome, and the rules the JS client still decides are listed in the
//! crate's report.

pub mod firmament;
pub mod forms;
pub mod js;
pub mod mounts;
pub mod staff;
pub mod weapon_glow;
