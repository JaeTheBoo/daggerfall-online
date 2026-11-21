//! `src/net/sea/seaRef.js` as the client reaches it: the sea referee's numbers (`SEA_REF`), which the client's
//! broadsides keep within (`src/scenes/naval/seaBroadsides.js`: a shot word's rate under `hz`, a wreck's boarding window
//! `boardMs`).
//!
//! The referee itself (`seaHelm`, `seaShot`, `seaBoard`, `seaStep`, `seaCarry`, `seaWreckOf`, `seaGone`) runs on the relay
//! alone, and the client never calls it, so it is not ported. The same holds for `src/net/bossRef.js` (the boss
//! judges and the trail readers `posAt`, `posAfter`, `posYAt`) and `src/net/bossSeam.js` (the boss contract): the client
//! reaches them only through the import graph of the constants it reads beside them.

use serde::Serialize;

/// `SEA_REF`'s fields, named as the JS names them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeaRef {
    /// A ship's toughness at most.
    pub tough_max: f64,
    /// How long a ship unstruck by a captain takes to be whole (ms).
    pub mend_ms: f64,
    /// How long a captain's shot is her killer's when her own reckoning breaks her (ms).
    pub credit_ms: f64,
    /// How long a wreck stays one (ms).
    pub wreck_ms: f64,
    /// How long her killer has to board her (ms).
    pub board_ms: f64,
    /// How near her killer must come to board her (m).
    pub board_m: f64,
    /// A gun's reach (m).
    pub reach_m: f64,
    /// The poses' slack (m).
    pub slack_m: f64,
    /// Shot words a second at most.
    pub hz: f64,
    /// The purse's refill, by the reference.
    pub rate_x: f64,
    /// The purse's depth, by the reference.
    pub depth_x: f64,
    /// One word's cap, by the reference.
    pub cap_x: f64,
    /// The canvas's cap, by the reference.
    pub sail_cap_x: f64,
    /// A fire once so often (ms).
    pub fire_ms: f64,
    /// How long a helm's word stands (ms).
    pub helm_ms: f64,
    /// The most ships a room keeps.
    pub ships_max: f64,
    /// The most wrecks a room keeps.
    pub wrecks_max: f64,
}

/// `SEA_REF`: the sea referee's numbers.
pub const SEA_REF: SeaRef = SeaRef {
    tough_max: 2.4,
    mend_ms: 120_000.0,
    credit_ms: 30_000.0,
    wreck_ms: 600_000.0,
    board_ms: 180_000.0,
    board_m: 40.0,
    reach_m: 300.0,
    slack_m: 30.0,
    hz: 10.0,
    rate_x: 1.5,
    depth_x: 20.0,
    cap_x: 14.0,
    sail_cap_x: 4.0,
    fire_ms: 10_000.0,
    helm_ms: 20_000.0,
    ships_max: 200.0,
    wrecks_max: 64.0,
};
