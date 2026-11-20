//! A set's reach - the highest stage it has stood at for a character - and the catch-up drink of a piece below it
//! (`src/systems/sigil/setReach.js`). `reachOfRanks` is `dfo_items::sigils::reach_of_ranks`.

use dfo_items::sigils::{reach_of_ranks, SigilData, CATCH_UP_MULT};
use serde_json::Value;

/// `SET_REACH_SAVE_VENDOR`: the save's slot for the record.
pub const SET_REACH_SAVE_VENDOR: &str = "SigilSetReach";
/// `STAGE_MAX`: Ascendant.
const STAGE_MAX: usize = 4;

/// `catchUpXp(xp, have, reach)`: the XP a piece holding `have` drinks of `xp` earned, its set's reach `reach` -
/// `CATCH_UP_MULT` times while it stands below that stage's XP, the rest whole once there. `have` is NaN where the
/// JS reads `undefined`.
pub fn catch_up_xp(xp: f64, have: f64, reach: f64) -> f64 {
    let x = if xp.is_nan() || xp == 0.0 { 0.0 } else { xp };
    let gain = x.floor().max(0.0);
    if !(reach > 0.0) || gain == 0.0 {
        return gain;
    }
    let stages = &SigilData::get().stages;
    let to = stages[(reach as usize).min(STAGE_MAX)].xp;
    let was = if have.is_nan() { 0.0 } else { have.max(0.0) };
    if was >= to {
        return gain;
    }
    let fast = gain * CATCH_UP_MULT;
    if was + fast <= to {
        return fast;
    }
    to - was + (gain - ((to - was) / CATCH_UP_MULT).ceil()).max(0.0)
}

/// `validReachRecord(r)`: a save's record, each named set's reach a whole stage 0 to 4, in the sets' order.
pub fn valid_reach_record(r: Option<&Value>) -> Vec<(String, i64)> {
    let m = r.filter(|r| r.is_object()).and_then(|r| r.get("reach")).and_then(Value::as_object);
    let Some(m) = m else { return Vec::new() };
    SigilData::get()
        .set_ids
        .iter()
        .filter_map(|id| {
            let v = m.get(id)?.as_f64()?;
            (v.fract() == 0.0 && (0.0..=STAGE_MAX as f64).contains(&v)).then(|| (id.clone(), v as i64))
        })
        .collect()
}

/// The reach each set has stood at for this character (src/systems/sigil/setReach.js's module state, made explicit).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetReach {
    reach: Vec<(String, i64)>,
}

impl SetReach {
    /// The record a save restores (`restoreSaveData`).
    pub fn restore(r: Option<&Value>) -> Self {
        SetReach { reach: valid_reach_record(r) }
    }

    /// `getSaveData()`'s `reach`, in the order the reaches were first recorded.
    pub fn record(&self) -> &[(String, i64)] {
        &self.reach
    }

    /// `recordedReach(id)`: the reach recorded for a set, or -1.
    pub fn recorded(&self, id: &str) -> i64 {
        self.reach.iter().find(|(k, _)| k == id).map_or(-1, |(_, v)| *v)
    }

    /// `noteReach(worn)`: record each set's reach from the ranks worn, never lowered; answers each set's reach now.
    pub fn note(&mut self, worn: &[(String, Vec<usize>)]) -> Vec<(String, i64)> {
        let mut out = Vec::new();
        for id in &SigilData::get().set_ids {
            let ranks = worn.iter().find(|(k, _)| k == id).map_or(&[][..], |(_, r)| r.as_slice());
            let was = self.recorded(id);
            let now = was.max(reach_of_ranks(ranks));
            if now > was {
                match self.reach.iter_mut().find(|(k, _)| k == id) {
                    Some((_, v)) => *v = now,
                    None => self.reach.push((id.clone(), now)),
                }
            }
            if now >= 0 {
                out.push((id.clone(), now));
            }
        }
        out
    }
}
