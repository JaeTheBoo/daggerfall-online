//! The grant law's reader half and the Maul's claim against the JS (conformance/rulesg/f_grant.mjs).
mod common;

use common::{cases, check, f};
use serde_json::{json, Value};

use dfo_rulesg::grant_law as gl;
use dfo_rulesg::maul_claim::{maul_claim_body, maul_claim_of_proof, MaulAnswer, MaulStep, SEASON_MAUL_PATH};

fn hex(s: &str) -> Option<Vec<u8>> {
    s.len()
        .is_multiple_of(2)
        .then(|| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect())
        .flatten()
}

fn consts() -> Value {
    json!({
        "GRANT_SIG_V": gl::GRANT_SIG_V, "GRANT_TTL_MS": gl::GRANT_TTL_MS, "GRANT_SKEW_MS": gl::GRANT_SKEW_MS,
        "GRANT_OPEN_KINDS": gl::GRANT_OPEN_KINDS, "GRANT_ROOM_KINDS": gl::GRANT_ROOM_KINDS,
        "GRANT_REFUSALS": gl::GRANT_REFUSALS, "GRANT_DICE": gl::GRANT_DICE, "GRANT_MARKLESS": gl::GRANT_MARKLESS,
        "GRANT_RELAY_MIN": gl::GRANT_RELAY_MIN, "GRANT_STATS_RELAY_MIN": gl::GRANT_STATS_RELAY_MIN,
        "STAR_GRANT_RELAY_MIN": gl::STAR_GRANT_RELAY_MIN, "GRANT_WORLD_RELAY_MIN": gl::GRANT_WORLD_RELAY_MIN,
        "GRANT_ASK_ID_MAX": gl::GRANT_ASK_ID_MAX, "GRANT_RENEW_MAX": gl::GRANT_RENEW_MAX,
        "GRANT_TALLY_ROWS_MAX": gl::GRANT_TALLY_ROWS_MAX, "GRANT_TALLY_MS": gl::GRANT_TALLY_MS,
        "GRANT_TALLY_COUNT_MAX": gl::GRANT_TALLY_COUNT_MAX, "GRANT_READER_REFUSALS": gl::GRANT_READER_REFUSALS,
        "GRANT_CASE_REASONS": gl::GRANT_CASE_REASONS, "GRANT_STANDDOWN_REASONS": gl::GRANT_STANDDOWN_REASONS,
        "GRANT_HZ_MAX": gl::GRANT_HZ_MAX, "GRANT_BURST_MAX": gl::GRANT_BURST_MAX, "GRANT_WAIT_MS": gl::GRANT_WAIT_MS,
        "GRANT_RENEW_LEAD_MS": gl::GRANT_RENEW_LEAD_MS, "GRANT_FRAME_GRANTS_MAX": gl::GRANT_FRAME_GRANTS_MAX,
    })
}

/// The JS claim, replayed: each ask's body and wait, the script's answers in turn.
fn claim(proof: &Value, script: &[Value]) -> Value {
    let Some(mut c) = maul_claim_of_proof(proof, true) else { return Value::Null };
    let (mut asks, mut waits, mut held) = (vec![], vec![], Value::Null);
    let mut answers = script.iter();
    while let Some(ask) = c.ask() {
        if ask.wait_ms > 0.0 {
            waits.push(json!(ask.wait_ms));
        }
        asks.push(json!({ "rid": ask.body["rid"], "proof": ask.body.get("proof").cloned().unwrap_or(Value::Null) }));
        match c.answer(answers.next().filter(|a| !a.is_null())) {
            MaulStep::Again => continue,
            MaulStep::End(MaulAnswer::Yes { day }) => {
                held = json!({ "day": day, "who": "acct1|char" });
                break;
            }
            MaulStep::End(_) => break,
        }
    }
    json!({ "asks": asks, "waits": waits, "taken": !held.is_null(), "held": held })
}

#[test]
fn the_grant_reader_and_the_maul_claim_are_the_js_ones() {
    let all = cases("f_grant.json");
    let grants = all.iter().find(|c| c[0] == "grants").unwrap()[2].as_array().unwrap().clone();
    let grant = |v: &Value| if v.is_number() { grants[f(v) as usize].clone() } else { v.clone() };
    check("f_grant.json", 7000, |name, a| match name {
        "consts" => consts(),
        "grants" => Value::Array(grants.clone()),
        "bytes" => gl::grant_bytes(&grant(&a[0])).into(),
        "verify" | "verifyRaw" => {
            let key = a[1].as_str().and_then(hex);
            let g = if name == "verify" { grant(&a[0]) } else { a[0].clone() };
            gl::verify_grant(&g, key.as_deref()).into()
        }
        "wire" => gl::wire_grant(&grant(&a[0])),
        "wireRaw" => gl::wire_grant(&a[0]),
        "readBack" => gl::grant_pixel_read_back(&grant(&a[0]), a[1].as_bool().unwrap()).into(),
        "elite" => gl::grant_elite(&grant(&a[0]), f(&a[1])).into(),
        "marksAllow" => gl::grant_marks_allow(&grant(&a[0]), f(&a[1]), &a[2]).into(),
        "refusal" => {
            let at = &a[1];
            let g = grant(&a[0]);
            let at = gl::GrantAt {
                from: at["from"].as_str().unwrap(),
                cell: at["cell"].as_str().unwrap(),
                cover: at.get("cover").and_then(Value::as_str),
                now_ms: f(&at["nowMs"]),
                i: f(&at["i"]),
            };
            gl::grant_refusal(&g, &at).map_or(Value::Null, Value::from)
        }
        "kindOf" => gl::grant_kind_of(&a[0]).into(),
        "dice" => {
            let mut d = gl::grant_dice(f(&a[0]), f(&a[1]));
            let three = |r: &mut gl::GrantRng| json!([r.next(), r.next(), r.next()]);
            json!({ "species": three(&mut d.species), "level": three(&mut d.level),
                "weapon": three(&mut d.weapon), "health": three(&mut d.health) })
        }
        "relay" => {
            let v = a[0].as_str();
            json!([
                gl::relay_supports_grant(v),
                gl::relay_supports_grant_stats(v),
                gl::relay_supports_star_grant(v),
                gl::relay_supports_grant_world(v)
            ])
        }
        "body" => json!([[SEASON_MAUL_PATH, maul_claim_body(a[0].as_str().unwrap(), a[1].as_str())]]),
        "claim" => claim(&a[1], a[2].as_array().unwrap()),
        "proof" => maul_claim_of_proof(&a[0], true).is_some().into(),
        _ => panic!("unknown case {name}"),
    });
}
