//! The duelling record as words, and the Inspect card's kept reads of it. Ported from `src/net/duel/duelRecord.js`.
//! The account service counts the record off the relay's signed receipts; this only says it and keeps what it read.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use super::js;

/// `duelKd`: wins over losses (each whole, none below zero); with no losses, the wins.
pub fn duel_kd(wins: f64, losses: f64) -> f64 {
    let w = if wins.is_finite() && wins > 0.0 { wins.trunc() } else { 0.0 };
    let l = if losses.is_finite() && losses > 0.0 { losses.trunc() } else { 0.0 };
    if l != 0.0 {
        w / l
    } else {
        w
    }
}

/// `duelRecordText`: "3 won, 1 lost (K/D 3.00)", "No duels yet", or None for no record (`rec` not an object).
pub fn duel_record_text(rec: &Value) -> Option<String> {
    if !matches!(rec, Value::Object(_) | Value::Array(_)) {
        return None;
    }
    let pos = |k: &str| js::safe_int_of(rec.get(k)).filter(|x| *x > 0).unwrap_or(0);
    let (w, l) = (pos("wins"), pos("losses"));
    if w == 0 && l == 0 {
        return Some("No duels yet".into());
    }
    Some(format!("{w} won, {l} lost (K/D {})", js::to_fixed(duel_kd(w as f64, l as f64), 2)))
}

/// `duelUncountedText`: the line for a bout the account service did not count, by its `why`; None for a draw.
pub fn duel_uncounted_text(why: Option<&str>) -> Option<&'static str> {
    Some(match why {
        Some("draw") => return None,
        Some("guest") => "This duel did not count toward your record: only duels between registered accounts count.",
        Some("gap") => "This duel did not count toward your record: it came too soon after your last.",
        Some("pair") => "This duel did not count toward your record: you have fought them enough times today.",
        Some("winner") => "This duel did not count toward your record: they have won enough duels today.",
        _ => "This duel did not count toward your record.",
    })
}

/// `DUEL_RECORD_TTL_MS`: how long a read record is kept before it is asked again.
pub const DUEL_RECORD_TTL_MS: f64 = 60_000.0;

/// A one-number tally the record's answer carries beside the duels (`{ closed }`, `{ defended }`, ...).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    /// Gates closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<i64>,
    /// Towns defended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defended: Option<i64>,
    /// Serpents or dragons slain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slain: Option<i64>,
    /// Hours broken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broken: Option<i64>,
}

/// A player's duelling record as the Inspect card keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DuelRecord {
    /// Duels won.
    pub wins: i64,
    /// Duels lost.
    pub losses: i64,
    /// Gates closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gates: Option<Tally>,
    /// Towns defended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raids: Option<Tally>,
    /// Serpents slain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serpents: Option<Tally>,
    /// Dragons slain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dragons: Option<Tally>,
    /// Shattered Hours broken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sds: Option<Tally>,
}

/// The record in the account service's `/v1/duel/record` answer `{ ok, data }` (createDuelRecords' read): the wins and
/// losses whole, and each tally only when whole; None when the answer holds no record.
pub fn duel_record_of_answer(r: &Value) -> Option<DuelRecord> {
    let d = if js::truthy(r.get("ok")) { r.get("data")? } else { return None };
    let wins = js::safe_int_of(d.get("wins"))?;
    let losses = js::safe_int_of(d.get("losses"))?;
    let tally = |k: &str, f: &str| {
        let v = js::safe_int_of(d.get(k).and_then(|x| x.get(f)))?;
        let mut t = Tally { closed: None, defended: None, slain: None, broken: None };
        match f {
            "closed" => t.closed = Some(v),
            "defended" => t.defended = Some(v),
            "slain" => t.slain = Some(v),
            _ => t.broken = Some(v),
        }
        Some(t)
    };
    Some(DuelRecord {
        wins,
        losses,
        gates: tally("gates", "closed"),
        raids: tally("raids", "defended"),
        serpents: tally("serpents", "slain"),
        dragons: tally("dragons", "slain"),
        sds: tally("sds", "broken"),
    })
}

/// What the Inspect card knows of a player's record now (`get`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub enum RecordView {
    /// Known.
    Known(Box<DuelRecord>),
    /// A read is out.
    Asking,
    /// Nothing known, or the service could not say.
    Unknown,
}

#[derive(Clone, Debug)]
struct Kept {
    rec: Option<DuelRecord>,
    at: f64,
    asking: bool,
}

/// `createDuelRecords`: the Inspect card's reads, kept. The read itself is the host's: [`DuelRecords::get`] says
/// when to start one, and the host hands its answer to [`DuelRecords::landed`].
#[derive(Clone, Debug)]
pub struct DuelRecords {
    kept: HashMap<String, Kept>,
    ttl_ms: f64,
}

impl Default for DuelRecords {
    fn default() -> Self {
        Self::new(DUEL_RECORD_TTL_MS)
    }
}

impl DuelRecords {
    /// Reads kept `ttl_ms`.
    pub fn new(ttl_ms: f64) -> Self {
        DuelRecords { kept: HashMap::new(), ttl_ms }
    }

    /// `get`: what is known of `id` now, and whether a read of it should start now (a stale or missing one).
    pub fn get(&mut self, id: &str, now: f64) -> (RecordView, bool) {
        if id.is_empty() {
            return (RecordView::Unknown, false);
        }
        let stale = match self.kept.get(id) {
            None => true,
            Some(e) => !e.asking && now - e.at >= self.ttl_ms,
        };
        if stale {
            let e = self.kept.entry(id.to_string()).or_insert(Kept { rec: None, at: f64::NEG_INFINITY, asking: false });
            e.asking = true;
        }
        let view = match self.kept.get(id) {
            Some(Kept { rec: Some(r), .. }) => RecordView::Known(Box::new(r.clone())),
            Some(Kept { asking: true, .. }) => RecordView::Asking,
            _ => RecordView::Unknown,
        };
        (view, stale)
    }

    /// A read of `id` landed: `answer` the service's `{ ok, data }`, or None when the read failed (the kept record
    /// stays). Answers the record to tell the card (`onRecord`).
    pub fn landed(&mut self, id: &str, answer: Option<&Value>, now: f64) -> Option<DuelRecord> {
        let e = self.kept.entry(id.to_string()).or_insert(Kept { rec: None, at: f64::NEG_INFINITY, asking: false });
        if let Some(a) = answer {
            e.rec = duel_record_of_answer(a);
        }
        e.at = now;
        e.asking = false;
        e.rec.clone()
    }

    /// `forget`: drop one (the player's own, after a duel of theirs).
    pub fn forget(&mut self, id: &str) {
        self.kept.remove(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn kept_reads() {
        let mut k = DuelRecords::default();
        assert_eq!(k.get("a", 0.0), (RecordView::Asking, true));
        assert_eq!(k.get("a", 10.0), (RecordView::Asking, false));
        let rec = k.landed("a", Some(&json!({ "ok": true, "data": { "wins": 2, "losses": 1 } })), 100.0);
        assert_eq!(rec.as_ref().map(|r| r.wins), Some(2));
        assert!(matches!(k.get("a", 200.0), (RecordView::Known(_), false)));
        assert!(matches!(k.get("a", 60_100.0), (RecordView::Known(_), true)));
        assert!(k.landed("a", None, 60_200.0).is_some());
        k.forget("a");
        assert_eq!(k.get("", 0.0), (RecordView::Unknown, false));
    }
}
