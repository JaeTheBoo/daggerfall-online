//! `src/net/renownTracker.js`: which kills pay this player's Renown (a blow of theirs within half a minute of the death), what
//! the page does with a report's answer, and whether the next report goes at the minute's pace. The account service
//! credits every report against its own bounds; the report loop over the account client is the host's.
//!
//! Full paths of the JS this module ports: `src/net/renownTracker.js`.

use std::collections::HashMap;

use serde_json::Value;

use super::renown::{renown_progress, RENOWN_REPORT_MS};
use crate::js::is_safe_integer;

/// `src/net/renownTracker.js` RENOWN_ASSIST_MS.
pub const RENOWN_ASSIST_MS: f64 = 30_000.0;
/// `src/net/renownTracker.js` RENOWN_BACKOFF_MAX_MS.
pub const RENOWN_BACKOFF_MAX_MS: f64 = 15.0 * 60_000.0;

/// A foe's stamp: when this player's last blow landed, and whether it has paid.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Struck {
    at: f64,
    paid: bool,
}

/// `src/net/renownTracker.js`'s kill stamps, keyed by the host's own foe handle.
#[derive(Clone, Debug, Default)]
pub struct RenownKills {
    struck: HashMap<u64, Struck>,
}

impl RenownKills {
    /// `renownFoeStruck(foe, now)`: a blow of the player's landed; `never_pays` the city watch or this player's ally.
    pub fn struck(&mut self, foe: u64, never_pays: bool, now: f64) {
        match self.struck.get_mut(&foe) {
            Some(e) => {
                e.at = now;
                if never_pays {
                    e.paid = true;
                }
            }
            None => {
                self.struck.insert(foe, Struck { at: now, paid: never_pays });
            }
        }
    }

    /// `renownStruckAt(foe)`: when the player's last blow on it landed.
    pub fn struck_at(&self, foe: u64) -> Option<f64> {
        self.struck.get(&foe).map(|e| e.at)
    }

    /// `renownFoeCarry(from, to)`: a foe stood again as a new record is the same fight.
    pub fn carry(&mut self, from: u64, to: u64) {
        if from == to {
            return;
        }
        if let Some(e) = self.struck.get(&from).copied() {
            self.struck.insert(to, e);
        }
    }

    /// `renownFoeRevived(foe)`: a foe up again in place is a new fight.
    pub fn revived(&mut self, foe: u64) {
        self.struck.remove(&foe);
    }

    /// `renownFoeDied(foe, now)`: whether it pays - once, with a blow of the player's within RENOWN_ASSIST_MS.
    pub fn died(&mut self, foe: u64, now: f64) -> bool {
        let Some(e) = self.struck.get_mut(&foe) else { return false };
        // a NaN gap pays nothing, as the JS's negated test reads it
        let within = (now - e.at).partial_cmp(&RENOWN_ASSIST_MS).is_some_and(|o| o.is_le());
        if e.paid || !within || now < e.at {
            return false;
        }
        e.paid = true;
        true
    }
}

/// `src/net/renownTracker.js` `renownFoeLevel(foe)`: the level its owner streamed, the entity's, or the one it was built at.
pub fn renown_foe_level(streamed: Option<f64>, entity: Option<f64>, built: Option<f64>) -> f64 {
    let l = streamed.or(entity).or(built).unwrap_or(f64::NAN);
    if l.is_finite() && l > 0.0 {
        l
    } else {
        1.0
    }
}

/// `src/net/renownTracker.js` `renownAnswer(data, sent, said)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct RenownAnswer {
    /// The service's level, for the page to adopt.
    pub level: Option<f64>,
    /// The signed order, whenever one was signed.
    pub order: Option<String>,
    /// A rise the page has not said yet.
    pub announce: Option<f64>,
    /// Whether the hour's bound cut this report short.
    pub capped: bool,
    /// The track's total as the service holds it.
    pub xp: Option<f64>,
    /// What the hour's bound still takes.
    pub room: Option<f64>,
}

fn safe(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| is_safe_integer(*x))
}

/// `src/net/renownTracker.js` `renownAnswer(data, sent, said)`: what the page does with a report's answer.
pub fn renown_answer(data: &Value, sent: f64, said: Option<f64>) -> RenownAnswer {
    let level = safe(&data["level"]).filter(|l| *l >= 1.0);
    let order = data["order"].as_str().filter(|o| !o.is_empty()).map(str::to_string);
    let announce = level.filter(|l| data["rose"] == true && said.is_none_or(|s| *l > s));
    let t = |k: &str| super::util::truthy(data.get(k));
    let capped = safe(&data["credited"]).is_some_and(|c| c < sent) && !t("max") && !t("repeat") && !t("served");
    RenownAnswer {
        level,
        order,
        announce,
        capped,
        xp: safe(&data["xp"]).filter(|x| *x >= 0.0),
        room: safe(&data["room"]).filter(|x| *x >= 0.0),
    }
}

/// `src/net/renownTracker.js` `renownReportSoon({ xp, pending, room, capped, hourLeftMs })`: whether the next report's answer
/// is one the page needs at the minute's pace.
pub fn renown_report_soon(
    xp: Option<f64>,
    pending: f64,
    room: Option<f64>,
    capped: bool,
    hour_left_ms: Option<f64>,
) -> bool {
    if capped || hour_left_ms.is_some_and(|h| h.is_finite() && h <= RENOWN_REPORT_MS) {
        return true;
    }
    let (Some(xp), Some(room)) = (xp.filter(|x| is_safe_integer(*x)), room.filter(|x| is_safe_integer(*x))) else {
        return true;
    };
    let n = if pending.is_finite() && pending > 0.0 { pending } else { 0.0 };
    if n >= room {
        return true;
    }
    let p = renown_progress(xp);
    p.need > 0.0 && n >= p.need - p.into
}
