//! The fleet and the ports: the Fleet's ledger and its refits' price and stores (`fleet`), where a port town's
//! shipyard and lighthouse stand (`port_sites`), and the raid foes this session stood (`raid_live`). Each module names
//! its JS file; `README.md` lists what the client decides (CLIENT-DECIDES) and what stays the host's.

pub mod fleet;
pub mod out_cold;
pub mod poi_bakes;
pub mod port_sites;
pub mod raid_live;
pub mod technique_run;
