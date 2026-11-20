//! Small scene and page seams the hosts wire: each holds the decisions its JS file makes and answers what the host
//! does next (an event raised, a word said, a pile laid). The host's own objects stay the host's.

pub mod deep_remains;
pub mod pending_offer;
pub mod player_gps;
pub mod questline_host;
