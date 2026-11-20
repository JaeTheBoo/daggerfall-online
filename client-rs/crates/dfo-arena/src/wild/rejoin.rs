//! A page that rejoins the zone dead, ported from `src/systems/wild/wildRejoin.js` `createWildRejoin`: the relay's
//! `down` word of my death while this page was away, its hold served so far, and my body's place.

use dfo_motor::jsmath as m;
use serde_json::{json, Value};

use super::js::text as jtext;
use super::zone::{WildDeathState, WildHere, WILD_DEATH_HOLD_S};

/// `WILD_REJOIN_KNOWN_MS`: how long after its own death a page takes no `down` word.
pub const WILD_REJOIN_KNOWN_MS: f64 = (WILD_DEATH_HOLD_S + 30.0) * 1000.0;

/// The death a `down` word told of (`waiting`).
#[derive(Clone, Debug, PartialEq)]
pub struct RejoinDeath {
    pub served_s: f64,
    pub p: Option<Vec<Value>>,
}

/// My body's place (`bodyAt`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub struct BodyAt {
    pub p: [f64; 3],
    pub room: String,
    pub dungeon: Option<String>,
    pub px: Option<(f64, f64)>,
}

/// The rejoin's state.
#[derive(Clone, Debug)]
pub struct WildRejoin {
    own_death_at: f64,
    waiting: Option<RejoinDeath>,
}

impl Default for WildRejoin {
    fn default() -> Self {
        WildRejoin { own_death_at: f64::NEG_INFINITY, waiting: None }
    }
}

impl WildRejoin {
    /// `bodyAt(p, room)`: `dungeon` and `px` are the host's place now.
    pub fn body_at(p: [f64; 3], room: &str, dungeon: Option<&str>, px: Option<(f64, f64)>) -> BodyAt {
        BodyAt { p, room: room.into(), dungeon: dungeon.map(str::to_string), px }
    }
    /// `begin()`: this page's first dead frame - the death a word told of, if it is still fresh.
    pub fn begin(&mut self, now: f64) -> Option<RejoinDeath> {
        let w = self.waiting.take();
        let death = if now - self.own_death_at < WILD_REJOIN_KNOWN_MS { w } else { None };
        self.own_death_at = now;
        death
    }
    /// `heard(word, { alive })`: the relay's `down` word. On a fresh death it sets the page's death record; the caller
    /// then presents the death screen (`present`).
    pub fn heard(
        &mut self,
        word: Option<&Value>,
        alive: bool,
        now: f64,
        death: &mut WildDeathState,
        here: &WildHere,
    ) -> Option<RejoinDeath> {
        if !alive || now - self.own_death_at < WILD_REJOIN_KNOWN_MS {
            return None;
        }
        let w = word?;
        let ms = w.get("ms").and_then(Value::as_f64).filter(|x| x.is_finite() && *x > 0.0)?;
        self.own_death_at = now;
        let served_s = m::max(0.0, WILD_DEATH_HOLD_S - m::ceil(ms / 1000.0));
        let waiting = RejoinDeath { served_s, p: w.get("p").and_then(Value::as_array).cloned() };
        let mut d = json!({ "kill": true, "dropped": 0, "served": super::js::jnum(served_s) });
        if w.get("aw").and_then(Value::as_f64) == Some(1.0) {
            d["away"] = Value::Bool(true);
            if let Some(n) = jtext(w.get("n")) {
                d["killer"] = Value::String(n.into());
            }
        }
        death.set(Some(&d), None, here);
        self.waiting = Some(waiting.clone());
        Some(waiting)
    }
}
