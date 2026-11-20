//! The zone referee's law the client reads too (src/net/wild/wildRef.js): its numbers, who is kin (never struck), and the
//! safe streets' bar. The referee's state machine itself (`wildZone`, `wildBlow`, the falls) is the relay's.

use serde_json::Value;

use super::villain::is_villain;

/// `WILD_REF` (src/net/wild/wildRef.js): the zone referee's numbers, ms and counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WildRefConsts {
    /// How long a carried bar stands.
    pub mend_ms: f64,
    /// How long a fall waits to be signed.
    pub pick_ms: f64,
    /// The party's truce.
    pub truce_ms: f64,
    /// How long a fallen stays down.
    pub rise_ms: f64,
    /// Away this long comes back whole.
    pub away_ms: f64,
    /// A jumper strikes nothing this long.
    pub jump_ms: f64,
    /// The most fighters a room keeps.
    pub fighters_max: f64,
    /// The most falls a room keeps.
    pub falls_max: f64,
    /// How recent a fair player's blow names them a death's killer.
    pub credit_ms: f64,
}

/// `WILD_REF` (src/net/wild/wildRef.js).
pub const WILD_REF: WildRefConsts = WildRefConsts {
    mend_ms: 30_000.0,
    pick_ms: 10_000.0,
    truce_ms: 600_000.0,
    rise_ms: 10_000.0,
    away_ms: 60_000.0,
    jump_ms: 2_000.0,
    fighters_max: 200.0,
    falls_max: 64.0,
    credit_ms: 10_000.0,
};

/// `WILD_GRACE` (src/net/wild/wildRef.js): safe passage's length, and the away and no-fight an entry asks, ms.
pub const WILD_GRACE_MS: f64 = 60_000.0;
/// `WILD_GRACE.awayMs` (src/net/wild/wildRef.js).
pub const WILD_GRACE_AWAY_MS: f64 = 30_000.0;
/// `WILD_GRACE.fightMs` (src/net/wild/wildRef.js).
pub const WILD_GRACE_FIGHT_MS: f64 = 60_000.0;
/// `WILD_BAR.sayMs` (src/net/wild/wildRef.js): a flagged fighter's bar is said at most this often.
pub const WILD_BAR_SAY_MS: f64 = 500.0;
/// `WILD_DOWN_SAY_MIN_MS` (src/net/wild/wildRef.js): the least lie the referee tells a fallen of.
pub const WILD_DOWN_SAY_MIN_MS: f64 = 5_000.0;
/// `WILD_FALL_PREFIX` (src/net/wild/wildRef.js): a fall's storage key prefix.
pub const WILD_FALL_PREFIX: &str = "wildfall:";

/// One guild: two guild marks, each a non-empty string and the same (src/net/wild/wildRef.js `sameGuild`).
pub fn same_guild(a: &Value, b: &Value) -> bool {
    matches!((a, b), (Value::String(x), Value::String(y)) if !x.is_empty() && x == y)
}

/// Who is kin in the zone, never a fair foe (src/net/wild/wildRef.js `wildKin`): my party or its truce, my duel's
/// opponent, one of my guild (`guilds` the two marks).
pub fn wild_kin(party: bool, duel: bool, guilds: Option<(&Value, &Value)>) -> bool {
    party || duel || guilds.is_some_and(|(a, b)| same_guild(a, b))
}

/// A fighter as the streets' bar reads it: its own word on the safe streets, and the villain meter the room keeps (NaN
/// for none).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreetsView {
    /// It stands in a settlement's safe streets.
    pub streets: bool,
    /// Its villain meter.
    pub vi: f64,
}

/// Why a blow from `a` on `t` is refused by the safe streets, or None (src/net/wild/wildRef.js `wildStreetsBar`).
pub fn wild_streets_bar(a: &StreetsView, t: &StreetsView) -> Option<&'static str> {
    if t.streets && !is_villain(t.vi) {
        return Some("streets");
    }
    if a.streets && !is_villain(a.vi) && !is_villain(t.vi) {
        return Some("streets");
    }
    None
}
