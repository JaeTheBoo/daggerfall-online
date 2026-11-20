//! The books' chat words and audit lines, Renown's kill credit and report answers, the Roll's stop, the wedding's
//! words, the staff panel's tags and the books' fixed words held to the JS: every case of
//! `conformance/fixtures/netrest/laws_f.json`.

mod common;
use common::{check, f, num, same, tagged};

use dfo_netrest::laws::{
    books as bk, commands as cm, renown_tracker as rt, roll_tracker as ro, staff as sf, wed as ws,
};
use serde_json::{json, Value};

const MIN_CASES: usize = 400;

fn jn(v: &Value) -> f64 {
    tagged(v).or_else(|| v.as_f64()).unwrap_or(f64::NAN)
}
fn cmd_v(c: Option<cm::BookCommand>) -> Value {
    match c {
        None => Value::Null,
        Some(cm::BookCommand::NoteRemove(id)) => json!({"op": "remove", "id": id}),
        Some(cm::BookCommand::Audit(None)) => json!({"op": "audit"}),
        Some(cm::BookCommand::Audit(Some(p))) => json!({"op": "audit", "page": p}),
        Some(cm::BookCommand::Strike(k)) => json!({"op": "strike", "key": k}),
        Some(cm::BookCommand::Error(e)) => json!({"error": e}),
    }
}
fn bytes(v: &Value) -> Vec<u8> {
    v.as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0) as u8).collect()).unwrap_or_default()
}
fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| jn(v))
}

#[test]
fn laws_f() {
    check("laws_f.json", MIN_CASES, |name, a| {
        match name {
        "nb.parse" => cmd_v(cm::parse_note_command(a[0].as_str().unwrap_or(""))),
        "hb.parse" => cmd_v(cm::parse_hall_command(a[0].as_str().unwrap_or(""))),
        "tb.parse" => cmd_v(cm::parse_town_command(a[0].as_str().unwrap_or(""))),
        "hb.audit" => json!(cm::hall_audit_lines(&a[0], &|f| format!("F{}", f))),
        "tb.audit" => {
            let map_at = |x: &Value, y: &Value| match (x.as_f64(), y.as_f64()) {
                (Some(1.0), Some(2.0)) => Some(123_456.0),
                (Some(3.0), Some(4.0)) => Some(99.0),
                (Some(5.0), Some(6.0)) => Some(-1.0),
                _ => None,
            };
            json!(cm::town_audit_lines(&a[0], &map_at))
        }
        "tb.maps" => json!({"1,2": 123_456, "3,4": 99, "5,6": -1}),
        "nb.rid" => {
            let b: [u8; 15] = bytes(&a[0]).try_into().unwrap_or([0; 15]);
            json!(cm::rid36('n', &b))
        }
        "wb.rid" => {
            let b: [u8; 15] = bytes(&a[0]).try_into().unwrap_or([0; 15]);
            json!(cm::rid36('w', &b))
        }
        "rid.hex8" | "rid.hex12" => json!(cm::hex_rid(&bytes(&a[0]))),
        "rt.kills" => {
            let mut k = rt::RenownKills::default();
            for s in a[0].as_array().into_iter().flatten() {
                let (foe, now) = (s[1].as_u64().unwrap_or(0), jn(&s[3]));
                let got = match s[0].as_str() {
                    Some("struck") => {
                        k.struck(foe, s[2] == true, now);
                        json!(k.struck_at(foe).map(num))
                    }
                    Some("died") => json!(k.died(foe, now)),
                    Some("carry") => {
                        let to = s[2].as_u64().unwrap_or(0);
                        k.carry(foe, to);
                        json!(k.struck_at(to).map(num))
                    }
                    _ => {
                        k.revived(foe);
                        json!(k.struck_at(foe).map(num))
                    }
                };
                if !same(&got, &s[4]) {
                    return json!(["step", s, got]);
                }
            }
            Value::Null
        }
        "rt.level" => {
            let o = &a[0];
            let g = |v: &Value| v.as_f64();
            // `??` passes over null and undefined alone
            let pick = [&o["streamedLevel"], &o["entity"]["level"], &o["builtLevel"]];
            let first = pick.iter().find(|v| !v.is_null()).map(|v| g(v));
            num(rt::renown_foe_level(first.flatten().or(Some(f64::NAN)), None, None))
        }
        "rt.answer" => {
            let r = rt::renown_answer(&a[0], jn(&a[1]), opt(&a[2]));
            json!({"level": r.level, "order": r.order, "announce": r.announce, "capped": r.capped, "xp": r.xp, "room": r.room})
        }
        "rt.soon" => {
            let o = &a[0];
            let hour = o.get("hourLeftMs").filter(|v| !v.is_null()).map(jn);
            json!(rt::renown_report_soon(opt(&o["xp"]), jn(&o["pending"]), opt(&o["room"]), o["capped"] == true, hour))
        }
        "rt.consts" => json!([rt::RENOWN_ASSIST_MS, rt::RENOWN_BACKOFF_MAX_MS]),
        "ro.stop" => match ro::roll_stop_text(a[0].as_str().unwrap_or("")) {
            ro::RollStopWords::Silent => json!("silent"),
            ro::RollStopWords::Refusal(_) => json!("refusal"),
            ro::RollStopWords::Stopped => json!(ro::ROLL_STOPPED_TEXT),
        },
        "ro.consts" => json!([ro::ROLL_STOPS, ro::ROLL_STOPPED_TEXT]),
        "ro.vampire" => {
            let r = &a[0]["racialOverride"];
            json!(!r.is_null() && ro::roll_vampire_of(r["ended"] == true, r["racial"].as_str()))
        }
        "ws.why" => json!(ws::wed_why_text(a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or("They"))),
        "ws.mine" => json!(ws::wed_mine_text(a[0].as_str().unwrap_or(""))),
        "ws.consts" => json!([ws::WED_ASK_TTL_MS, ws::WED_DONE_WAIT_MS, ws::WED_REASK_MS, ws::WED_INCOMING_MAX]),
        "sh.tags" => sf::valid_tags(&a[0]).map_or(Value::Null, |t| {
            json!({"dist": t.dist, "esp": t.esp, "lines": t.lines, "flags": t.flags.iter().map(|(k, g)| json!([k, {"level": g.level, "why": g.why, "watch": g.watch}])).collect::<Vec<_>>()})
        }),
        "sh.consts" => json!([
            sf::TAGS_MAX,
            sf::TAG_WHY_MAX,
            sf::TAG_LEVELS,
            sf::NAMEPLATE_DISTS,
            sf::NAMEPLATE_DIST,
            sf::STAFF_MAP_SEND_MS,
            sf::STAFF_POLL_MS,
            sf::STAFF_TAB
        ]),
        "sm.region" => json!(sf::region_of(&a[0])),
        "sc.invite" => json!(sf::invite_of(&a[0])),
        "sc.texts" => json!([
            sf::FROZEN_TITLE,
            sf::FROZEN_BODY,
            sf::FROZEN_LIFTED,
            sf::FROZEN_CHAT,
            sf::STAFF_NAME,
            sf::frozen_reason_text(Some("spam")),
            sf::frozen_reason_text(None),
            sf::staff_invite_text("https://x")
        ]),
        "mb.texts" => json!([
            bk::motherlode_warn_text("Ebony", "Wrothgarian Mountains", 10.0),
            bk::motherlode_risen_text("Ebony", "Skyrim"),
            bk::MOTHERLODE_WATCH_TEXT,
            bk::MOTHERLODE_FOUND_TEXT,
            bk::MOTHERLODE_FULL_TEXT,
            bk::MOTHERLODE_READ_MS,
            bk::MOTHERLODE_RETRY_MS,
            bk::MOTHERLODE_WATCH_KEPT,
            bk::MOTHERLODE_ACT_S,
            bk::MOTHERLODE_TURN_SPREAD_MS,
            bk::MOTHERLODE_ME_MS
        ]),
        "pc.consts" => json!([bk::PLAY_BEAT_S, bk::PLAY_GRACE_S]),
        "nb.consts" => json!([
            bk::NOTICE_SEEN_KEY,
            bk::NOTICE_SEEN_MAX,
            bk::NOTICE_TRIES,
            bk::NOTICE_RETRY_MS,
            bk::NOTE_LETTER_START.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            bk::NOTE_LETTER_LOST,
            cm::NOTE_USAGE
        ]),
        "wb.consts" => json!([
            bk::WRIT_KEPT_KEY,
            bk::WRIT_TRIES,
            bk::WRIT_RETRY_MS,
            bk::WRIT_ID_MS,
            bk::WRIT_MOVED,
            bk::WRIT_KEPT_TEXT
        ]),
        "tb.consts" => json!([
            bk::TOWN_ECON_WATCH_KEY,
            bk::TOWN_ECON_WATCH_HELD_MAX,
            bk::TOWN_ECON_CLAIM_EVERY_MS,
            bk::TOWN_ECON_RETRY_MS,
            bk::TOWN_ECON_REPORTED_KEY,
            bk::TOWN_ECON_REPORTED_MAX,
            bk::TOWN_ECON_DONE,
            bk::TOWN_ECON_STOPS,
            bk::TOWN_ECON_DUE_LOOK_MS,
            bk::TOWN_SEA_SEEN_MAX,
            cm::TOWN_USAGE
        ]),
        "hb.consts" => json!([bk::HALL_REPORTED_KEY, bk::HALL_DONE, bk::HALL_REPORTED_MAX, bk::HALL_STOPS, cm::HALL_USAGE]),
        _ => {
            let _ = f;
            panic!("unknown case {name}")
        }
    }
    });
}
