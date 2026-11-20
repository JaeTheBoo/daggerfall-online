//! The provinces' ground, the Motherlodes, the stations' vouchers, the update notices, moderation, the card's gate and
//! the one-seat lock held to the JS: every case of `conformance/fixtures/netrest/laws_d.json`. A sequence case carries
//! each step's JS answer in its arguments and answers null when every step matches.

mod common;
use common::{check, num, same, tagged};

use dfo_netrest::laws::{
    moderation as md, motherlode as ml, one_seat as os, profile_card as pc, province as pn, station as st,
    update_notice as un,
};
use serde_json::{json, Value};

const MIN_CASES: usize = 2500;

fn jn(v: &Value) -> f64 {
    tagged(v).or_else(|| v.as_f64()).unwrap_or(f64::NAN)
}
fn nvs(xs: &[f64]) -> Value {
    Value::Array(xs.iter().map(|x| num(*x)).collect())
}
fn steps(a: &Value) -> &[Value] {
    a.as_array().map_or(&[][..], |v| v.as_slice())
}
fn site_v(s: &ml::Site) -> Value {
    json!({"k": s.k, "key": s.key, "x": s.at.x, "y": s.at.y, "climate": s.at.climate, "region": s.at.region,
        "material": s.material, "opensAt": s.opens_at, "closesAt": s.closes_at})
}
fn claim_v(c: &os::SeatClaim) -> Value {
    json!({"t": "seat", "n": c.n, "at": num(c.at)})
}

#[test]
fn laws_d() {
    check("laws_d.json", MIN_CASES, |name, a| match name {
        "pn.ores" => json!(pn::province_ores(jn(&a[0]))),
        "pn.richness" => num(pn::richness(jn(&a[0]), a[1].as_str().unwrap_or(""))),
        "pn.climates" => nvs(&pn::rich_climates(jn(&a[0]), a[1].as_str().unwrap_or(""), jn(&a[2]))),
        "pn.consts" => json!([pn::RICH_KINDS, pn::PROVINCE_ORE_SLOTS, pn::CYRODIIL_CLIMATE]),
        "ml.consts" => json!([
            ml::MOTHERLODE_SALT,
            ml::MOTHERLODES_A_DAY,
            ml::MOTHERLODE_STRIKERS,
            ml::MOTHERLODE_SILVER,
            ml::MOTHERLODE_TIER,
            ml::MOTHERLODE_RANK,
            ml::MOTHERLODE_THIRD_S,
            ml::MOTHERLODE_RISE_SPREAD_S,
            ml::MOTHERLODE_OPEN_S,
            ml::MOTHERLODE_WARN_S,
            ml::MOTHERLODE_SENSE_WARN_S,
            ml::MOTHERLODE_WATCH_S,
            ml::MOTHERLODE_WATCH_AHEAD_S,
            ml::MOTHERLODE_ORES,
            ml::MOTHERLODE_CLIMATES,
            ml::MOTHERLODE_YIELD
        ]),
        "ml.watchOk" => json!(ml::motherlode_watch_ok(jn(&a[0]), jn(&a[1]))),
        "ml.parseKey" => ml::parse_motherlode_key(a[0].as_str().unwrap_or(""))
            .map_or(Value::Null, |(d, k)| json!({"day": d, "k": k})),
        "ml.times" => {
            let (o, c) = ml::motherlode_times(jn(&a[0]), jn(&a[1]));
            json!({"opensAt": o, "closesAt": c})
        }
        "ml.key" => json!(ml::motherlode_key(jn(&a[0]), jn(&a[1]))),
        "ml.ore" => json!(ml::motherlode_ore(jn(&a[0]), jn(&a[1]), a[2].as_f64())),
        "ml.ground" => json!(ml::motherlode_ground(jn(&a[0]))),
        "ml.sites" => {
            let cands: Vec<ml::Candidate> = steps(&a[1])
                .iter()
                .map(|c| ml::Candidate {
                    x: jn(&c["x"]),
                    y: jn(&c["y"]),
                    climate: jn(&c["climate"]),
                    region: c["region"].as_f64(),
                })
                .collect();
            Value::Array(ml::motherlode_sites(jn(&a[0]), &cands).iter().map(site_v).collect())
        }
        "ml.open" => {
            let lode = a[0].as_object().map(|o| ml::Site {
                k: 0.0,
                key: String::new(),
                at: ml::Candidate { x: 0.0, y: 0.0, climate: 0.0, region: None },
                material: "",
                opens_at: jn(&o["opensAt"]),
                closes_at: jn(&o["closesAt"]),
            });
            json!(ml::motherlode_open(lode.as_ref(), jn(&a[1])))
        }
        "ml.yield" => num(ml::motherlode_yield(jn(&a[0]), a[1] == true)),
        "ml.warn" => num(ml::motherlode_warn_s(a[0] == true)),
        "st.fees" => json!(st::STATION_FEES.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()),
        "st.ok" => json!(st::station_ok(a[0].as_str())),
        "st.decor" => json!(st::decor_station_of(a[0].as_str().unwrap_or(""))),
        "st.freeRoom" => json!(st::free_room_ok(&a[0])),
        "st.voucher" => a[0]
            .as_str()
            .and_then(st::voucher_parts)
            .map_or(Value::Null, |v| json!({"w": v.w, "f": v.f, "g": v.g, "sig": v.sig})),
        "st.voucherText" => json!(st::voucher_text(
            a[0].as_str().unwrap_or(""),
            a[1].as_str().unwrap_or(""),
            jn(&a[2]),
            a[3].as_str().unwrap_or("")
        )),
        "st.workId" => json!(st::work_id_ok(a[0].as_str().unwrap_or(""))),
        "st.sigOk" => json!(st::station_sig_ok(a[0].as_str().unwrap_or(""))),
        "un.consts" => json!([
            un::RELAY_RESTART_TEXT,
            un::BUILD_UPDATE_TEXT,
            un::RELAY_SEEN_MAX,
            un::RELAY_NOTICE_MIN_MS,
            un::BUILD_POLL_MS,
            un::BUILD_FETCH_TIMEOUT_MS
        ]),
        "un.relay" => {
            let mut page = un::UpdateNotice::default();
            for s in steps(&a[0]) {
                let got = page.relay_version_seen(s[0].as_str(), jn(&s[1]));
                if got != s[2] {
                    return json!(["step", s, got]);
                }
            }
            Value::Null
        }
        "un.build" => {
            let mut page = un::UpdateNotice::default();
            for s in steps(&a[0]) {
                let got = page.build_update_seen(s[0].as_str().unwrap_or(""), s[1].as_str().unwrap_or(""));
                if got != s[2] {
                    return json!(["step", s, got]);
                }
            }
            Value::Null
        }
        "un.tagOf" => json!(un::build_tag_of(a[0].as_str().unwrap_or(""))),
        "md.consts" => json!([md::MUTE_MAX_MIN, md::MUTE_DEFAULT_MIN, md::MUTE_USAGE, md::mute_range_text()]),
        "md.parse" => match md::parse_mod_command(a[0].as_str().unwrap_or("")) {
            None => Value::Null,
            Some(md::ModCommand::Mute { name, minutes }) => json!({"op": "mute", "name": name, "minutes": minutes}),
            Some(md::ModCommand::Unmute { name }) => json!({"op": "unmute", "name": name}),
            Some(md::ModCommand::Error(e)) => json!({"error": e}),
        },
        "md.mutedText" => json!(md::muted_text(jn(&a[0]), jn(&a[1]))),
        "md.notices" => {
            let mut gate = md::MutedNotices::new(2000.0);
            for s in steps(&a[0]) {
                if gate.pass(jn(&s[0]), jn(&s[1])) != s[2] {
                    return json!(["step", s]);
                }
            }
            Value::Null
        }
        "md.answer" => json!(md::mute_answer_text(a[0].as_str().unwrap_or(""), jn(&a[1]), a[2] == true)),
        "pc.consts" => json!([pc::CARD_WAIT_MS, pc::CARD_ANSWER_MS, pc::CARD_ANSWER_ASKERS_MAX]),
        "pc.gate" => {
            let mut gate = pc::CardAnswerGate::new(pc::CARD_ANSWER_MS, a[0].as_u64().unwrap_or(64) as usize);
            for s in steps(&a[1]) {
                let ok = gate.pass(s[0].as_str(), jn(&s[1]));
                if ok != s[2] || json!(gate.size()) != s[3] {
                    return json!(["step", s, ok, gate.size()]);
                }
            }
            Value::Null
        }
        "os.lock" => {
            let mut lock = os::SeatLock::new("n5");
            let mut lost = 0;
            for s in steps(&a[0]) {
                let sent = match s[0].as_str() {
                    Some("claim") => claim_v(&lock.claim(jn(&s[1]))),
                    Some("release") => {
                        lock.release();
                        Value::Null
                    }
                    _ => {
                        let m = &s[1];
                        let at = Some(jn(&m["at"]));
                        match lock.heard(m["t"].as_str(), m["n"].as_str().unwrap_or(""), at) {
                            os::SeatHeard::SayAgain(c) => claim_v(&c),
                            os::SeatHeard::Lost => {
                                lost += 1;
                                Value::Null
                            }
                            os::SeatHeard::Nothing => Value::Null,
                        }
                    }
                };
                if !same(&sent, &s[2]) || json!(lock.held()) != s[3] || json!(lost) != s[4] {
                    return json!(["step", s, sent, lock.held(), lost]);
                }
            }
            Value::Null
        }
        "os.consts" => json!([os::SEAT_CHANNEL, os::SEAT_NOTICE, os::SEAT_MID_TEXT, os::PLAY_HERE_LABEL]),
        _ => panic!("unknown case {name}"),
    });
}
