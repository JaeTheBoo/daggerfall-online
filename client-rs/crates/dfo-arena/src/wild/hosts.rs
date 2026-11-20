//! The rules inside the zone's hosts, without their wiring: what the drop's answer makes of the death record
//! (`src/scenes/wildDropHost.js` `wildDropTaken`), when an escrow is asked back and how a failed ask is retried
//! (`src/scenes/wildEscrowHost.js`), and how a seizure's fall is retried (`src/scenes/wildSeizeHost.js`).

use dfo_motor::jsmath as m;
use serde_json::{json, Value};

use super::js::{jnum, to_number, truthy};

/// `wildDropTaken`'s death record from the service's answer `d`: `took` the pieces that came out of my record (the
/// first named `first_name`, the item crate's `itemLongName`), `letters` the letters lowered (count, gold), `insured`
/// the policies spent. Answers the record and its letters' tenth, for `WildDeathState::set`.
pub fn drop_taken_death(
    d: &Value,
    killer: Option<&str>,
    took: &[Value],
    first_name: Option<&str>,
    letters: Option<(f64, f64)>,
    insured: f64,
) -> (Value, Value) {
    let n = d.get("items").and_then(Value::as_array).map_or(0, Vec::len) as f64;
    let wi0 = d.get("wi").and_then(Value::as_f64) == Some(0.0);
    let first_took = d.get("took").and_then(|t| t.get(0)).is_some_and(|t| truthy(Some(t)));
    let claimed = if wi0 && !took.is_empty() && first_took { first_name } else { None };
    let held = wi0 && truthy(d.get("escrow").and_then(|e| e.get("r")));
    let lg = letters.map_or(0.0, |l| l.1);
    let last = if truthy(d.get("last")) {
        let purse = to_number(d.get("gold").and_then(|g| g.get("purse")));
        m::max(0.0, m::floor(if purse.is_nan() { 0.0 } else { purse })) + lg
    } else {
        0.0
    };
    let dropped = if truthy(d.get("order")) { n - if wi0 { 1.0 } else { 0.0 } } else { 0.0 };
    let rec = json!({
        "killer": killer, "kill": true, "dropped": jnum(dropped), "claimed": claimed, "held": held,
        "burnt": jnum(if truthy(d.get("burnt")) { n } else { 0.0 }), "letters": took,
        "insured": jnum(insured), "shield": d.get("shield") == Some(&Value::Bool(true)), "last": jnum(last),
    });
    (rec, if letters.is_some() { jnum(lg) } else { Value::Null })
}

/// An escrow of my piece, as `wildEscrowHeld` keeps it: when it is due back (ms) and the note's minutes.
pub fn escrow_due(back_s: Option<f64>, now: f64) -> (f64, f64) {
    let due_ms = back_s.filter(|b| b.is_finite()).map_or(now, |b| b * 1000.0);
    (m::max(now, due_ms), m::max(1.0, m::ceil((due_ms - now) / 60_000.0)))
}

/// `again(res)`: a failure worth retrying (the session's own outcome left to it).
pub fn retry_worth(error: Option<&str>, unknown: bool) -> bool {
    !unknown && matches!(error, Some("offline" | "server" | "rate" | "no-session"))
}

/// What to do with an escrow after a failed reclaim.
#[derive(Clone, Debug, PartialEq)]
pub enum EscrowNext {
    /// Asked back: done.
    Done,
    /// The killer collected it: forget it, say so.
    Taken,
    /// Ask again at this time (ms); `tries` counted.
    Due { at: f64, tries: u32 },
    /// Forget it.
    Drop,
}

/// `wildEscrowFrame`'s reclaim answer: `ok`, the error and the service's `wait` (seconds).
pub fn escrow_after(
    ok: bool,
    error: Option<&str>,
    unknown: bool,
    wait: Option<f64>,
    tries: u32,
    now: f64,
) -> EscrowNext {
    if ok {
        return EscrowNext::Done;
    }
    match error {
        Some("escrow-collected") => EscrowNext::Taken,
        Some("escrow-wait") => EscrowNext::Due { at: now + m::max(1.0, wait.unwrap_or(30.0)) * 1000.0 + 1000.0, tries },
        _ if retry_worth(error, unknown) && tries < 8 => {
            EscrowNext::Due { at: now + 15_000.0 * f64::from(tries + 1), tries: tries + 1 }
        }
        _ => EscrowNext::Drop,
    }
}

/// What to do with a killer's collect after its answer.
#[derive(Clone, Debug, PartialEq)]
pub enum CollectNext {
    Done,
    Due {
        at: f64,
        tries: u32,
    },
    /// Forget it; `late` says the piece was no longer held.
    Drop {
        late: bool,
    },
}

/// `wildEscrowFrame`'s collect answer.
pub fn collect_after(ok: bool, error: Option<&str>, unknown: bool, tries: u32, now: f64) -> CollectNext {
    if ok {
        return CollectNext::Done;
    }
    if retry_worth(error, unknown) && tries < 8 {
        return CollectNext::Due { at: now + 5_000.0 * f64::from(tries + 1), tries: tries + 1 };
    }
    CollectNext::Drop { late: matches!(error, Some("escrow-late" | "escrow-returned" | "escrow-collected")) }
}

/// A thrown reclaim or collect: try again in 30 s.
pub fn act_threw(tries: u32, now: f64) -> (f64, u32) {
    (now + 30_000.0, tries + 1)
}

/// `src/net/wild/wildReceipt.js` `WILD_FALL_GRACE_S`.
// shortcut: private copy of src/net/wild/wildReceipt.js:WILD_FALL_GRACE_S (owned by module pvp), dedupe at merge.
pub const WILD_FALL_GRACE_S: f64 = 30.0;

/// What a seizure does after a fall that laid nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum SeizeNext {
    /// Ask again at this time (ms).
    Due { at: f64, tries: u32, grace_waited: bool },
    /// Give it up.
    Drop,
}

/// `wildSeizeFrame`'s retry: up to three for a passing failure, once past the fallen's grace.
pub fn seize_after(error: Option<&str>, tries: u32, grace_waited: bool, now: f64) -> SeizeNext {
    if matches!(error, Some("offline" | "server" | "rate" | "seq" | "no-session")) && tries < 3 {
        return SeizeNext::Due { at: now + 5_000.0 * f64::from(tries + 1), tries: tries + 1, grace_waited };
    }
    if error == Some("grace") && !grace_waited {
        return SeizeNext::Due { at: now + (WILD_FALL_GRACE_S + 5.0) * 1000.0, tries, grace_waited: true };
    }
    SeizeNext::Drop
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escrow_and_collect() {
        assert_eq!(escrow_due(Some(200.0), 100_000.0), (200_000.0, 2.0));
        assert_eq!(escrow_due(None, 5.0), (5.0, 1.0));
        assert_eq!(
            escrow_after(false, Some("escrow-wait"), false, Some(0.2), 2, 0.0),
            EscrowNext::Due { at: 2000.0, tries: 2 }
        );
        assert_eq!(escrow_after(false, Some("rate"), false, None, 7, 0.0), EscrowNext::Due { at: 120_000.0, tries: 8 });
        assert_eq!(escrow_after(false, Some("rate"), false, None, 8, 0.0), EscrowNext::Drop);
        assert_eq!(escrow_after(false, Some("server"), true, None, 0, 0.0), EscrowNext::Drop);
        assert_eq!(escrow_after(false, Some("escrow-collected"), false, None, 0, 0.0), EscrowNext::Taken);
        assert_eq!(collect_after(false, Some("escrow-late"), false, 0, 0.0), CollectNext::Drop { late: true });
        assert_eq!(collect_after(false, Some("offline"), false, 1, 10.0), CollectNext::Due { at: 10_010.0, tries: 2 });
        assert_eq!(
            seize_after(Some("grace"), 0, false, 0.0),
            SeizeNext::Due { at: 35_000.0, tries: 0, grace_waited: true }
        );
        assert_eq!(seize_after(Some("grace"), 0, true, 0.0), SeizeNext::Drop);
        assert_eq!(
            seize_after(Some("seq"), 2, false, 0.0),
            SeizeNext::Due { at: 15_000.0, tries: 3, grace_waited: false }
        );
    }

    #[test]
    fn drop_death() {
        let d = json!({ "items": [1, 2, 3], "wi": 0, "took": [{ "f": "bag" }], "order": 1, "escrow": { "r": "x" }, "last": 1, "gold": { "purse": 41.7 } });
        let (v, tenth) = drop_taken_death(&d, Some("Ann"), &[json!({})], Some("Helm"), Some((1.0, 9.0)), 2.0);
        assert_eq!(tenth, 9);
        assert_eq!(v["dropped"], 2);
        assert_eq!(v["claimed"], "Helm");
        assert_eq!(v["held"], true);
        assert_eq!(v["last"], 50);
        assert_eq!(v["burnt"], 0);
    }
}
