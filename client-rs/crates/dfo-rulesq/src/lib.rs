//! The dungeon's action graph (movers, doors, chains), the gathering, hunting and fishing rules the hosts ask, a foe's
//! strike traits and the PvP fight's clock. Each module names its JS file; `README.md` lists each file's end and what
//! the client decides today (CLIENT-DECIDES).

pub mod action_graph;
pub mod acts;
pub mod fish_cast;
pub mod foe_traits;
pub mod gather_pose;
pub mod gather_press;
pub mod hunt_bodies;
pub mod tree_fall;
