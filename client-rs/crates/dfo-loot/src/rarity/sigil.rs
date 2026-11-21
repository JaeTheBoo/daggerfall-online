//! The sigil rolls a won list takes (`src/systems/sigil/sigil.js` rollSigil, `src/systems/sigil/sigilSets.js` rollSetSigil and
//! rollSetJoin): the minimum the ladder's door needs, over `dfo_items`' sigil tables.

use dfo_items::lawdata::LawData;
use serde_json::{json, Value};

/// A weapon sigil a win stamps joins a set of the world one time in this many.
pub const SET_WEAPON_JOIN_IN: f64 = 3.0;
pub const SIGIL_CHANCE_BASE: f64 = 200.0;
pub const SIGIL_CHANCE_PER: f64 = 40.0;

/// `partyOf(n)`: a fight's size, whole, 1..PARTY_MAX.
fn party_of(n: f64) -> f64 {
    if n.is_finite() {
        1f64.max(LawData::get().consts.party_max.min(n.floor()))
    } else {
        1.0
    }
}

fn chance(party: f64) -> f64 {
    SIGIL_CHANCE_BASE + SIGIL_CHANCE_PER * (party_of(party) - 1.0)
}

fn band(tier: &str) -> Option<[f64; 2]> {
    LawData::get().sigil_bands.get(tier).copied()
}

/// `rollSigil(tier, party, rolls)`: none most times, else a fresh record at Faint.
pub fn roll_sigil(tier: &str, party: f64, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
    let [_, hi] = band(tier)?;
    if rolls() * 1000.0 >= chance(party) {
        return None;
    }
    let lo = dfo_items::marks::sigil_floor(tier, Some(&Value::from(party)));
    let power = lo + (rolls() * (hi + 1.0 - lo)).floor();
    Some(
        json!({ "power": crate::shared::js::number(power), "party": crate::shared::js::number(party_of(party)), "xp": 0 }),
    )
}

/// `rollWorldSet(rolls)`: one of the world's sets at even odds.
fn roll_world_set(rolls: &mut dyn FnMut() -> f64) -> String {
    let ids = &LawData::get().world_set_ids;
    let n = ids.len() as f64;
    let i = (n - 1.0).min((rolls() * n).floor()).max(0.0) as usize;
    ids.get(i).cloned().unwrap_or_default()
}

/// `rollSetSigil(tier, party, rolls)`: a won piece of armour's or a shield's set sigil, or none.
pub fn roll_set_sigil(tier: &str, party: f64, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
    band(tier)?;
    if rolls() * 1000.0 >= chance(party) {
        return None;
    }
    let set = roll_world_set(rolls);
    Some(json!({ "set": set, "party": crate::shared::js::number(party_of(party)), "xp": 0 }))
}

/// `rollSetJoin(rolls)`: a fresh weapon sigil's set one time in three.
pub fn roll_set_join(rolls: &mut dyn FnMut() -> f64) -> Option<String> {
    if rolls() * SET_WEAPON_JOIN_IN < 1.0 {
        Some(roll_world_set(rolls))
    } else {
        None
    }
}
