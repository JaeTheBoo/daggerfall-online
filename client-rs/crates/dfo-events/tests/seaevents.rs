//! The sea-and-sky events held to the JS: the Sky-Ketch, starfall, delves and the sea serpent
//! (`conformance/events/seaevents.mjs`).
mod common;
use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::ketch::{brain, claims, constructs, deck, law, link, receipt, spoils, warden, words};

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn to(v: impl serde::Serialize) -> Value {
    serde_json::to_value(v).unwrap()
}
fn opt(v: Option<impl Into<Value>>) -> Value {
    v.map_or(Value::Null, Into::into)
}
fn nums(list: &[f64]) -> Value {
    Value::Array(list.iter().map(|x| num(*x)).collect())
}

fn ketch(name: &str, a: &[Value]) -> Option<Value> {
    Some(match name {
        "kt.cities" => to(law::KT_STATION_CITIES),
        "kt.slot" => num(law::ketch_station_slot(f(&a[0]))),
        "kt.theatreOf" => num(law::ketch_theatre_of(f(&a[0]))),
        "kt.voyageOf" => to(law::ketch_voyage_of(f(&a[0]))),
        "kt.voyageAt" => to(law::ketch_voyage_at(f(&a[0]), f(&a[1]))),
        "kt.boards" => json!(law::ketch_boards(f(&a[0]), f(&a[1]))),
        "kt.roomKey" => opt(law::ketch_room_key(f(&a[0]), s(&a[1]))),
        "kt.roomOf" => law::ketch_room_of(s(&a[0])).map_or(Value::Null, |(n, o)| json!([n, o])),
        "kt.stage" => opt(law::kt_stage(s(&a[0]))),
        "kt.word" => json!(words::kt_word(s(&a[0]))),
        "kt.stationWord" => json!(words::kt_station_word(s(&a[0]), f(&a[1]))),
        "kt.city" => json!(words::ketch_city(f(&a[0]))),
        "kt.refusal" => json!(words::ketch_refusal(s(&a[0]))),
        "kt.refuseWord" => {
            json!(words::KT_REFUSE_WORDS.iter().find(|(k, _)| *k == s(&a[0])).map(|(_, v)| *v))
        }
        "kt.stageName" => json!(words::ketch_stage_name(f(&a[0]))),
        "kt.phaseName" => json!(words::ketch_phase_name(f(&a[0]))),
        "kt.blowName" => json!(words::ketch_blow_name(s(&a[0]))),
        "kt.kindName" => json!(words::ketch_kind_name(s(&a[0]))),
        "kt.whenLine" => json!(words::ketch_when_line(f(&a[0]), f(&a[1]))),
        "kt.skyPhase" => json!(words::ketch_sky_phase(s(&a[0]))),
        "kt.pelletsDue" => {
            let (n, g) = spoils::ketch_pellets_due(s(&a[0]), f(&a[1]), f(&a[2]));
            nums(&[n, g])
        }
        "kt.constructPellets" => {
            let mut d = a[1].as_array().unwrap().iter().map(f).collect::<Vec<_>>().into_iter();
            num(spoils::ketch_construct_pellets(s(&a[0]), &mut || d.next().unwrap_or(f64::NAN)))
        }
        "kt.spoilsDay" => json!(spoils::ketch_spoils_day(s(&a[0]), s(&a[1]))),
        "kt.spoilsOf" => spoils::ketch_spoils_of(s(&a[0])).map_or(Value::Null, |(d, o)| json!([d, o])),
        "kt.spoilsGold" => num(spoils::ketch_spoils_gold(f(&a[0]), f(&a[1]))),
        "kt.bowHalf" => num(deck::ketch_bow_half(f(&a[0]))),
        "kt.liftYAt" => num(deck::lift_y_at(f(&a[0]), b(&a[1]))),
        "kt.course" => to(&*deck::KT_COURSE),
        "kt.consts" => json!({ "g": to(*deck::KT_GANGWAY), "l": to(*deck::KT_LINE_LAND), "rg": to(*deck::KT_RAIL_GAPS),
            "res": to(*deck::KT_RESONATORS), "so": to(*deck::KT_SOCKETS), "cycle": deck::KT_LIFT_CYCLE }),
        "kt.railRuns" => to(deck::rail_runs(f(&a[0]), f(&a[1]), &*deck::KT_RAIL_GAPS)),
        "kt.sectionAt" => num(deck::section_at(f(&a[0]), f(&a[1]))),
        "kt.hazards" => to(deck::hazards_between(f(&a[0]), f(&a[1]), b(&a[2]), b(&a[3]))),
        "kt.zoneAt" => opt(deck::deck_zone_at(f(&a[0]), f(&a[1]), f(&a[2]))),
        "kt.gangwayHolds" => json!(deck::gangway_holds(f(&a[0]), f(&a[1]), f(&a[2]))),
        "kt.onBridge" => json!(deck::on_bridge(f(&a[0]), f(&a[1]), f(&a[2]))),
        "kt.zoneFloorY" => num(deck::zone_floor_y(s(&a[0]))),
        "kt.engineNeeds" => num(deck::engine_needs(f(&a[0]))),
        "kt.spidersMax" => num(brain::spiders_max_for(f(&a[0]))),
        "kt.hammerPhase" => num(deck::hammer_phase(f(&a[0]), f(&a[1]))),
        "kt.watchWave" => to(brain::watch_wave(f(&a[0]), f(&a[1]))),
        "kt.leastMs" => num(brain::kt_least_ms(f(&a[0]), b(&a[1]))),
        "kt.leastConsts" => nums(&[brain::kt_cross_least_ms(), brain::kt_sailwalk_least_ms(), brain::KT_FAST_RUN_MPS]),
        "kt.kinds" => to(constructs::KT_KIND_BY_K),
        "kt.wardenBlows" => to(warden::KW_BLOW_BY_A),
        "kt.forkCount" => num(warden::fork_count_for(f(&a[0]))),
        "kt.readReceipt" => opt(receipt::read_ketch_receipt(&a[0])),
        "kt.claimVerdict" => json!(claims::ketch_claim_verdict(&a[0])),
        "kt.recordText" => opt(claims::ketch_record_text(&a[0])),
        "kt.claimRecorded" => json!(claims::kt_claim_recorded(f(&a[0]))),
        "kt.fold" => link::fold_ketch(&a[0], &a[1], f(&a[2])),
        "kt.bodyAt" => nums(&link::kt_body_at(&a[0], f(&a[1]))),
        "kt.bossId" => json!(link::kt_boss_id(f(&a[0]))),
        "kt.wholeBridge" => json!(link::kt_whole_bridge(&a[0])),
        "kt.link" => {
            let mut lk = link::KetchLink::new();
            let mut out = Vec::new();
            for step in a[1].as_array().unwrap() {
                let at = f(&step[1]);
                let mut said = Vec::new();
                lk.word(&step[0], at, &mut |x| said.push(x));
                let pays: Vec<f64> = lk.owed().iter().map(|o| f(&o["i"])).collect();
                out.push(json!({ "said": said, "st": lk.state(), "served": lk.served(), "joined": lk.joined(),
                    "inDue": [lk.in_due(at), lk.in_due(at + 20000.0)], "owed": lk.owed(), "carriers": lk.carriers(),
                    "carrying": lk.carrying(Some("a1")), "song": [lk.song_broken(1.0), lk.song_broken(2.0)] }));
                if pays.len() > 2 {
                    lk.paid(pays[0]);
                }
            }
            Value::Array(out)
        }
        _ => return None,
    })
}

#[test]
fn seaevents() {
    check("seaevents.json", 1200, |name, a| ketch(name, a).unwrap_or_else(|| panic!("no case runner for {name}")));
}
