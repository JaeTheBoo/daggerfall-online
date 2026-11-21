//! The dungeon fight's timing (a held blow's cues, a swing the game server rolls), the owner's half of a foe's body
//! claims, and a town's economy as the client reads it. Each module names its JS file; `README.md` lists each file's
//! end and what the client decides today (CLIENT-DECIDES).

pub mod body_owner;
pub mod served_swings;
pub mod tell_cues;
pub mod town_econ;
