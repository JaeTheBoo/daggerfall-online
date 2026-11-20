//! The lords' feats and the recap's tallies against the JS: conformance/fixtures/rulesc/net_eg_feats.json.

mod common;
mod netkit;

use dfo_rulesc::net::elite_gates::{eg_feats as ft, eg_tally as tl};
use netkit::{a, f, st};
use serde_json::{json, Value};

/// Replays one tally script over its breach record.
fn script(start: &Value, ops: &[Value]) -> Value {
    let mut b = start.clone();
    let mut outs = Vec::new();
    for op in ops {
        let s = op[1].as_str().unwrap_or("");
        outs.push(match op[0].as_str() {
            Some("wake") => {
                tl::eg_tally_wake(b.get_mut("F"), s);
                Value::Null
            }
            Some("blow") => {
                let (got, lord) = (common::f(&op[2]), op[3].as_bool().unwrap_or(false));
                // the member and the fight are two parts of one record: lend each its own copy, then put both back
                let mut m = b["mem"].get(s).cloned();
                let mut fight = b.get("F").cloned();
                tl::eg_tally_blow(m.as_mut(), fight.as_mut(), s, got, lord);
                if let (Some(m), Some(mem)) = (m, b.get_mut("mem").and_then(Value::as_object_mut)) {
                    mem.insert(s.into(), m);
                }
                if let (Some(fight), Some(o)) = (fight, b.as_object_mut()) {
                    o.insert("F".into(), fight);
                }
                Value::Null
            }
            Some("fall") => {
                tl::eg_tally_fall(b.get_mut("F"), s);
                Value::Null
            }
            _ => common::num(tl::eg_tally_heal(&mut b, s, &op[2], common::f(&op[3]))),
        });
    }
    json!({ "outs": outs, "B": b, "chart": tl::eg_chart_of(Some(&b)), "tallies": tl::eg_tallies_of(Some(&b)) })
}

#[test]
fn eg_feats() {
    common::check("net_eg_feats.json", 900, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!([
                ft::EG_FEAT_SWIFT_MS,
                ft::EG_FEAT_TWINS_MS,
                ft::EG_FEAT_BRIDGE,
                ft::EG_FEATS_ALL,
                ft::EG_FEAT_BANDS,
                ft::EG_HERALD_TELL_MAX,
                tl::EG_TALLY_ROWS
            ]),
            "signName" => json!(ft::eg_feat_sign_name(st(args, 0))),
            "egFeatName" => json!(ft::eg_feat_name(st(args, 0), f(args, 1))),
            "egFeatBits" => json!(ft::eg_feat_bits(st(args, 0), a(args, 1), a(args, 2), f(args, 3))),
            "egTwinsTogether" => json!(ft::eg_twins_together(&args[0])),
            "egBandMastered" => json!(ft::eg_band_mastered(a(args, 0), f(args, 1))),
            "tallyScript" => script(&args[0], args[1].as_array().map_or(&[][..], Vec::as_slice)),
            "chartAndTallies" => {
                let b = a(args, 0).filter(|v| !v.is_null());
                json!([tl::eg_chart_of(b), tl::eg_tallies_of(b)])
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
