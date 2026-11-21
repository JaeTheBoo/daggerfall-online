//! The sea's realm acts' readers (src/systems/naval/seaActs.js): the record's charts and deliveries, and a board
//! offer's id read. The act rules themselves (`chartRead`, `cacheRaise`, `jobTake`, `jobDone`, `jobDrop`) are the
//! judge's: the server's copy of the character runs them (src/systems/realmActRules.js); the client sends the act (dfo-sea
//! `acts`) and shows the answer.

use serde_json::Value;

/// A chart's cache holds this many of a strongbox's lots.
pub const CACHE_LOTS: f64 = 2.0;

/// A chart's row: its seed, and 1 once its cache is raised.
pub type ChartRow = (Value, Value);

/// The record's charts, a fresh list (`yardChartsOf`).
pub fn yard_charts_of(entity: &Value) -> Vec<ChartRow> {
    rows_of(entity.get("yardCharts"), 2).into_iter().map(|r| (r[0].clone(), r[1].clone())).collect()
}

/// The record's deliveries, a fresh list (`yardJobsOf`): `[offer id, port key, pay, state]`.
pub fn yard_jobs_of(entity: &Value) -> Vec<[Value; 4]> {
    rows_of(entity.get("yardJobs"), 4)
        .into_iter()
        .map(|r| [r[0].clone(), r[1].clone(), r[2].clone(), r[3].clone()])
        .collect()
}

/// Each row's first `n` fields, an absent one `null` (JS reads it `undefined`).
fn rows_of(v: Option<&Value>, n: usize) -> Vec<Vec<Value>> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().map(|r| (0..n).map(|i| r.get(i).cloned().unwrap_or(Value::Null)).collect()).collect())
        .unwrap_or_default()
}

/// An offer's id read (`jobParts`): its port's key, its board's day and its place.
pub fn job_parts(id: &str) -> (String, f64, f64) {
    let u = crate::js::units(id);
    let colon = b':' as u16;
    let last = |from: i64| -> i64 {
        let top = from.min(u.len() as i64 - 1).max(0);
        (0..=top).rev().find(|&i| u.get(i as usize) == Some(&colon)).unwrap_or(-1)
    };
    let i = last(u.len() as i64);
    let j = last(i - 1);
    let n = u.len() as i64;
    let at = |k: i64| if k < 0 { (n + k).max(0) } else { k.min(n) } as usize;
    let slice = |a: i64, b: Option<i64>| {
        let (a, b) = (at(a), b.map_or(u.len(), at));
        if a >= b {
            String::new()
        } else {
            crate::js::from_units(&u[a..b])
        }
    };
    let num = |s: String| crate::js::string_to_number(&s);
    (slice(0, Some(j)), num(slice(j + 1, Some(i))), num(slice(i + 1, None)))
}
