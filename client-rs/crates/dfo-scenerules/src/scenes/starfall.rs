//! The rules of `src/scenes/starfall/*.js`: what a star's receipt grants (src/scenes/starfall/starRewards.js `grant`), the level its
//! spoils roll at (src/scenes/spoilsPool.js `spoilsLevel`) and the Renown a star's record adopts (`adopt`). The claims' carrier,
//! the spoils pool and the save hooks are the host's wiring.
//!
//! CLIENT-DECIDES (src/scenes/starfall/starRewards.js:69, `grant`): where the realm does not serve the spoils, this client rolls the star's
//! spoils itself from the receipt's seed (`starSpoilsList`) and puts them in its own pack. The server needs to roll
//! and grant them against the receipt.

pub mod starfall_host;

use dfo_events::starfall::receipt::read_star_receipt;
use dfo_events::starfall::spoils::{star_spoils_day, star_spoils_kept, STAR_SPOILS_GRANTED};
use dfo_netrest::laws::renown_tracker::{renown_answer, RenownAnswer};
use serde_json::{json, Value};

use crate::js::{is_safe_integer, number_to_string, string_to_number, to_int32};

/// src/scenes/spoilsPool.js `spoilsLevel`: the level spoils roll at - the player's own, never past the claim's (a whole number
/// from 1), never under 1.
pub fn spoils_level(player_level: f64, claim_level: f64) -> f64 {
    let cap = if is_safe_integer(claim_level) && claim_level >= 1.0 { claim_level } else { f64::INFINITY };
    1f64.max(f64::from(to_int32(player_level)).max(1.0).min(cap))
}

/// `v === who()`: a character id, or null where none stands (undefined never matches).
fn same_who(v: Option<&Value>, who: Option<&str>) -> bool {
    match (v, who) {
        (Some(Value::String(c)), Some(w)) => c == w,
        (Some(Value::Null), None) => true,
        _ => false,
    }
}

/// What a star's receipt grants: the pool's day and account keys, the roll's seed, night, star and level, and the
/// words said when it lands or waits for its owner.
#[derive(Clone, Debug, PartialEq)]
pub struct StarGrant {
    pub day: String,
    pub acct: String,
    pub seed: f64,
    pub night: f64,
    pub star: f64,
    pub level: f64,
    pub text: String,
    pub owner: Value,
    pub kept: String,
}

/// src/scenes/starfall/starRewards.js `grant`: a kept entry `{ r, ch, lv, nm }` read - None for a receipt that is not a star's. `who` the
/// standing character, `my_level` its level.
pub fn star_grant(entry: &Value, who: Option<&str>, my_level: f64) -> Option<StarGrant> {
    let c = read_star_receipt(entry.get("r")?)?;
    let n = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let cl = n(&c["l"]);
    let mine = same_who(entry.get("ch"), who);
    let player = if mine {
        my_level
    } else {
        let lv = match entry.get("lv") {
            None | Some(Value::Null) => 0.0,
            Some(Value::String(s)) => string_to_number(s),
            Some(Value::Bool(b)) => f64::from(u8::from(*b)),
            Some(v) => v.as_f64().unwrap_or(f64::NAN),
        };
        [lv, cl, 1.0].into_iter().find(|x| *x != 0.0 && !x.is_nan()).unwrap_or(1.0)
    };
    let (night, star) = (n(&c["night"]), n(&c["star"]));
    let nm = entry.get("nm").and_then(Value::as_str).filter(|s| !s.is_empty());
    Some(StarGrant {
        day: star_spoils_day(&number_to_string(night), &number_to_string(star)),
        acct: c["s"].as_str().unwrap_or_default().to_string(),
        seed: n(&c["c"]),
        night,
        star,
        level: spoils_level(player, cl),
        text: STAR_SPOILS_GRANTED.into(),
        owner: entry.get("ch").cloned().unwrap_or(Value::Null),
        kept: star_spoils_kept(nm),
    })
}

/// src/scenes/starfall/starRewards.js `adopt`: the Renown a star's record answers, for the character that held it alone (None for any
/// other); `said` the rise the page last said.
pub fn star_renown(data: &Value, who: Option<&str>, said: Option<f64>) -> Option<RenownAnswer> {
    let renown = data.get("renown")?;
    if !same_who(renown.get("character"), who) {
        return None;
    }
    let mut r = renown.clone();
    r["order"] = data.get("order").cloned().unwrap_or(Value::Null);
    let sent = match renown.get("credited") {
        None | Some(Value::Null) => 0.0,
        Some(v) => v.as_f64().unwrap_or(f64::NAN),
    };
    Some(renown_answer(&r, sent, said))
}

/// The answer as JSON, the JS's keys.
pub fn renown_json(a: &RenownAnswer) -> Value {
    json!({ "level": a.level, "order": a.order, "announce": a.announce, "capped": a.capped, "xp": a.xp, "room": a.room })
}
