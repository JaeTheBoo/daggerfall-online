//! A wrecked ship's hold, shut while her wreck may be boarded (src/systems/naval/seaHoldGuard.js). The JS keeps the
//! shut holds in module state and the page's storage; here they are a plain map the host keeps and saves as JSON
//! under [`SEA_HOLD_SHUT_KEY`].

use std::collections::BTreeMap;

use dfo_society::guild_words::{t, Words};
use serde_json::{Map, Value};

/// The hold is shut this long at most (ms).
pub const SEA_HOLD_SHUT_MS: f64 = 240_000.0;
/// Where the shut holds are kept.
pub const SEA_HOLD_SHUT_KEY: &str = "dfo.sea.holdShut";
const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// The shut holds: boat uid to the moment (ms) it opens. Keys in JS object order (integers ascending).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeaHolds {
    shut: BTreeMap<i64, f64>,
}

fn safe_int(v: f64) -> bool {
    v.is_finite() && v.fract() == 0.0 && v.abs() <= MAX_SAFE
}

impl SeaHolds {
    /// The holds as kept (`load`): only safe-integer keys with finite values; anything else is nothing kept.
    pub fn load(saved: Option<&str>) -> Self {
        let mut s = Self::default();
        if let Some(Value::Object(o)) = saved.and_then(|t| serde_json::from_str::<Value>(t).ok()) {
            for (k, v) in o {
                let n = crate::js::string_to_number(&k);
                if let (true, Some(v)) = (safe_int(n), v.as_f64()) {
                    s.shut.insert(n as i64, v);
                }
            }
        }
        s
    }
    /// The holds as saved (`save`): `JSON.stringify(Object.fromEntries(shut))`.
    pub fn save(&self) -> String {
        let m: Map<String, Value> = self.shut.iter().map(|(k, v)| (k.to_string(), crate::js::number(*v))).collect();
        Value::Object(m).to_string()
    }
    /// Her hold shut (`shutSeaHold`): only a positive safe-integer uid.
    pub fn shut(&mut self, uid: f64, now: f64) {
        if safe_int(uid) && uid > 0.0 {
            self.shut.insert(uid as i64, now + SEA_HOLD_SHUT_MS);
        }
    }
    /// Her hold open again (`openSeaHold`).
    pub fn open(&mut self, uid: f64) {
        if safe_int(uid) {
            self.shut.remove(&(uid as i64));
        }
    }
    /// Is boat `uid`'s hold shut now (`seaHoldShut`)? A hold past its moment opens.
    pub fn is_shut(&mut self, uid: f64, now: f64) -> bool {
        if !safe_int(uid) {
            return false;
        }
        let Some(&until) = self.shut.get(&(uid as i64)) else { return false };
        if now < until {
            return true;
        }
        self.shut.remove(&(uid as i64));
        false
    }
}

/// What a page says of a shut hold (`seaHoldShutText`).
pub fn sea_hold_shut_text(w: &dyn Words) -> String {
    t(w, "sea.pvp.holdShut", "Her hold is shut while her wreck may be boarded.", &[])
}
