//! `src/net/tradeSession.js`'s pure parts against the JS's answers (`conformance/economy/trade.mjs`).

mod common;
use common::{check, f, num};

use dfo_economy::trade::*;
use serde_json::{json, Value};

/// A position as the JS's `isPos` reads it: an array whose entries that are not numbers read as NaN.
fn pos(v: &Value) -> Option<Vec<f64>> {
    v.as_array()
        .map(|a| a.iter().map(|x| if x.is_string() && common::tagged(x).is_none() { f64::NAN } else { f(x) }).collect())
}

#[test]
fn trade_session_parts_match_the_js() {
    check("trade.json", 800, |name, a| match name {
        "range" => {
            let (p, q) = (pos(&a[0]), pos(&a[1]));
            let max = if a[2].is_null() { TRADE_RANGE_M } else { f(&a[2]) };
            json!({
                "d": num(trade_distance(p.as_deref(), q.as_deref())),
                "near": in_trade_range(p.as_deref(), q.as_deref(), max),
            })
        }
        "why" => json!(trade_why_text(a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or("They"))),
        "words" => {
            let n = a[0].as_str().unwrap_or("They");
            json!({ "refused": trade_refused_text(n), "unreadable": trade_unreadable_text(n) })
        }
        "consts" => json!({
            "OUTBOX_TTL_MS": OUTBOX_TTL_MS,
            "ASK_TTL_MS": ASK_TTL_MS,
            "COMMIT_WAIT_MS": COMMIT_WAIT_MS,
            "OUTBOX_MAX": OUTBOX_MAX,
            "REALM_TRADE_REV_BASE": REALM_TRADE_REV_BASE,
            "TRADE_RANGE_M": TRADE_RANGE_M,
            "OFFER_TOO_BIG_TEXT": OFFER_TOO_BIG_TEXT,
            "OLDER_BUILD_TRADE_TEXT": OLDER_BUILD_TRADE_TEXT,
        }),
        "bytes" => json!({
            "frame": trade_frame_bytes(&a[0]),
            "commit": trade_commit_bytes(&a[1], f(&a[2]), a[3].as_str(), a[4].as_str().unwrap_or(""), f(&a[5])),
        }),
        "fits" => {
            let pad = "y".repeat(f(&a[1]) as usize);
            let mut recs = a[0].clone();
            for r in recs.as_array_mut().into_iter().flatten() {
                r["shortName"] = Value::from(pad.as_str());
            }
            let sid = a[4].as_str().unwrap_or("");
            json!(offer_fits(&recs, f(&a[2]), a[3].as_str().unwrap_or(""), sid, f(&a[5])))
        }
        other => panic!("unknown case {other}"),
    });
}
