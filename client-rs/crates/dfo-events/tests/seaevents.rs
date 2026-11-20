//! The sea-and-sky events held to the JS: the Sky-Ketch, starfall, delves and the sea serpent
//! (`conformance/events/seaevents.mjs`).
mod common;
use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::delve::{law as dl, words as dw};
use dfo_events::ketch::{brain, claims, constructs, deck, law, link, receipt, spoils, warden, words};
use dfo_events::starfall::{
    client as sc, coven as cv, law as sl, night as sn, receipt as sr, sites as ss, spoils as sp, words as sw,
};
use std::collections::HashMap;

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

fn coven_by_id(id: &str) -> &'static cv::Coven {
    cv::STAR_COVENS.iter().chain(cv::STAR_PROVINCE_COVENS.iter()).find(|c| c.id == id).unwrap()
}
fn site_ref(v: &Value) -> sc::StarSiteRef<'static> {
    sc::StarSiteRef {
        n: f(&v["n"]),
        k: f(&v["k"]),
        px: f(&v["px"]),
        py: f(&v["py"]),
        coven: coven_by_id(s(&v["coven"])),
        near: s(&v["near"]).into(),
    }
}
fn town(v: &Value) -> ss::Town {
    ss::Town {
        name: s(&v["name"]).into(),
        px: f(&v["px"]),
        py: f(&v["py"]),
        region: f(&v["region"]),
        area: v.get("area").map(f),
    }
}
fn ids(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}
fn pairs(v: &Value) -> HashMap<i64, i64> {
    v.as_array().unwrap().iter().map(|p| (p[0].as_i64().unwrap(), p[1].as_i64().unwrap())).collect()
}

fn starfall(name: &str, a: &[Value]) -> Option<Value> {
    let n = |i: usize| f(&a[i]);
    Some(match name {
        "sf.runs" => json!(sl::starfall_runs(n(0))),
        "sf.nightAt" => num(sl::star_night_at(n(0))),
        "sf.frontLanes" => nums(&sl::front_lanes(n(0))),
        "sf.ok" => json!(sl::star_ok(n(0), n(1))),
        "sf.times" => to(sl::star_times(n(0), n(1))),
        "sf.inWindow" => json!(sl::star_in_window(n(0), n(1))),
        "sf.lostAt" => num(sl::star_lost_at(n(0), n(1))),
        "sf.spot" => nums(&sl::star_spot_local(n(0), n(1))),
        "sf.bearing" => num(sl::star_streak_bearing(n(0), n(1))),
        "sf.roll" => json!(sl::star_roll(n(0), n(1), n(2))),
        "sf.heart" => json!(sn::heart_star(n(0), n(1))),
        "sf.nightDay" => num(sn::night_day_of_year(n(0))),
        "sf.lane" => {
            let k = n(0);
            nums(&[sl::star_lane_of(k), sl::star_index_of(k), sl::star_of_lane(sl::star_lane_of(k), 1.0)])
        }
        "sf.clearFloor" => num(sl::star_clear_floor_ms(n(0), n(1))),
        "sf.circleSize" => num(sl::star_circle_size(n(0), b(&a[1]))),
        "sf.killTag" => json!(sl::star_kill_tag(n(0), n(1), n(2), n(3), n(4))),
        "sf.ofKillTag" => sl::star_of_kill_tag(s(&a[0])).map_or(Value::Null, |m| nums(&m)),
        "sf.heldBy" => json!(sw::held_by(&a[0], n(1))),
        "sf.regionHeld" => json!(sw::region_held(s(&a[0]), &a[1], n(2))),
        "sf.cardHeldBy" => json!(sw::card_held_by(&a[0], n(1))),
        "sf.regionOmen" => json!(sw::region_omen(s(&a[0]), s(&a[1]), b(&a[2]))),
        "sf.regionFell" => json!(sw::region_fell(s(&a[0]))),
        "sf.atWave" => json!(sw::at_wave(n(0))),
        "sf.atWords" => json!([
            sw::AT_BREATH,
            sw::AT_LOW,
            sw::AT_HELD,
            sw::AT_HELD_HEART,
            sw::AT_LOST,
            sw::AT_DAWN,
            sw::at_circle_broken(true),
            sw::at_circle_broken(false)
        ]),
        "sf.cardWords" => json!([
            sw::card_name(true),
            sw::card_name(false),
            sw::card_near("X"),
            sw::card_wave("2", "4"),
            sw::CARD_WAITS,
            sw::CARD_GATHERS,
            sw::CARD_BREATH,
            sw::CARD_HELD,
            sw::CARD_LOST,
            sw::CARD_LIGHT,
            sw::card_left("1:02"),
            sw::card_falls("9 pm"),
            sw::CARD_FALLING,
            sw::card_master(true),
            sw::card_master(false),
            sw::CARD_WARDED,
            sw::CARD_FELLED,
            sw::CARD_LEGEND,
            sw::CARD_TAKES,
            sw::card_comes(true),
            sw::card_comes(false),
            sw::card_rite("The Fen Witches")
        ]),
        "sf.cardCircle" => json!(sw::card_circle(n(0), b(&a[1]))),
        "sf.cardDefenders" => json!(sw::card_defenders(n(0))),
        "sf.female" => json!(cv::coven_female(n(0))),
        "sf.waveFoes" => nums(&cv::star_wave_foes(n(0), n(1), n(2), n(3), n(4))),
        "sf.circleFoes" => nums(&cv::star_circle_foes(n(0), n(1), n(2), n(3), n(4))),
        "sf.masterOf" => {
            let coven = if a[2].is_null() { None } else { cv::star_coven_of(5.0, n(2)) };
            to(cv::star_master_of(n(0), n(1), coven))
        }
        "sf.covenOf" => opt(cv::star_coven_of(n(0), n(1)).map(|c| c.id)),
        "sf.coven" => {
            let c = coven_by_id(s(&a[0]));
            json!({ "region": c.region, "location": c.location, "place": c.place, "factionId": c.faction_id,
                "witches": c.witches, "member": c.member, "theatre": c.theatre, "covenLocation": cv::coven_location(c),
                "faction": cv::coven_faction_name(c), "covenWitches": cv::coven_witches(c), "leader": c.leader })
        }
        "sf.covensOfLane" => json!(cv::covens_of_lane(n(0)).iter().map(|c| c.id).collect::<Vec<_>>()),
        "sf.clockPhase" => json!(sc::star_clock_phase(n(0), n(1), n(2))),
        "sf.standPlaces" => to(sc::star_stand_places(n(0), n(1), n(2), n(3))),
        "sf.circlePlaces" => to(sc::star_circle_places(n(0))),
        "sf.wordOf" => {
            let m = &a[0];
            let t = |k: &str| m.get(k).is_some_and(|v| v.as_bool().unwrap_or_else(|| f(v) != 0.0));
            let g = |k: &str| m.get(k).map_or(0.0, f);
            let mine = sc::Mine {
                struck: t("struck"),
                own: t("own"),
                kw: g("kw"),
                kn: g("kn"),
                wc: g("wc"),
                hb: g("hb"),
                mf: t("mf"),
            };
            let w = sc::star_word_of(499000.0, 26.0, -4000.0, 300.0, &mine, n(1));
            json!([to(w), sc::star_word_key(&w)])
        }
        "sf.clockText" => json!(sc::clock_text(n(0))),
        "sf.phaseLine" => json!(sc::star_phase_line(Some(&a[0]), s(&a[1]))),
        "sf.tracker" => to(sc::star_tracker_model(&site_ref(&a[0]), Some(&a[1]), n(2), s(&a[3]), b(&a[4]))),
        "sf.mapMarks" | "sf.timerRows" => {
            let sites: Vec<_> = a[0].as_array().unwrap().iter().map(site_ref).collect();
            let night = sites[0].n;
            let key = |k: f64, px: f64, py: f64| sc::star_held_key(night, k, px, py);
            if name == "sf.timerRows" {
                let held = key(1.0, 120.0, 210.0);
                to(sc::star_timer_rows(&sites, n(1), &|k| k == held))
            } else {
                let held = |k: &str| (k == key(1.0, 120.0, 210.0)).then(|| json!({ "top": ["Ann", "Bo"], "c": 4 }));
                let led = |k: &str| {
                    if k == key(0.0, 100.0, 200.0) {
                        Some(json!({ "p": 4, "b": 3 }))
                    } else if k == key(2.0, 140.0, 230.0) {
                        Some(json!({ "p": 6 }))
                    } else if k == key(24.0, -3000.0, 900.0) {
                        Some(json!({ "p": 4, "b": 1 }))
                    } else {
                        None
                    }
                };
                to(sc::star_map_marks(&sites, n(1), &held, &led, &|ms| format!("at {}", dfo_events::js::num_str(ms))))
            }
        }
        "sf.heldLine" => {
            let site = (!a[0].is_null()).then(|| site_ref(&a[0]));
            opt(sc::star_held_line(site.as_ref(), &a[1], n(2)))
        }
        "sf.findSites" => {
            let sa = &a[1];
            let scan = ss::BayScan {
                by_region: sa["byRegion"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| (p[0].as_i64().unwrap(), ids(&p[1])))
                    .collect(),
                towns: sa["towns"].as_array().unwrap().iter().map(town).collect(),
                town_at: pairs(&sa["townAt"]),
            };
            let out = a[0].as_array().unwrap().iter().map(|nv| {
                let night = f(nv);
                let first = cv::star_coven_of(night, 0.0)
                    .and_then(|c| scan.by_region.get(&(c.region as i64)))
                    .and_then(|l| l.first().copied());
                let gate = |d: f64| {
                    if d % 3.0 == 0.0 {
                        first.map(|id| ((id % 1000) as f64, (id / 1000) as f64))
                    } else {
                        None
                    }
                };
                json!([to(ss::find_star_sites(night, &scan, &|_| None)), to(ss::find_star_sites(night, &scan, &gate))])
            });
            Value::Array(out.collect())
        }
        "sf.findTheatreSites" => {
            let sa = &a[1];
            let scan = ss::TheatreScan {
                by_area: sa["byArea"].as_array().unwrap().iter().map(ids).collect(),
                towns: sa["towns"].as_array().unwrap().iter().map(town).collect(),
                town_of: pairs(&sa["townOf"]),
            };
            let out = a[0].as_array().unwrap().iter().map(|nv| {
                let lanes =
                    [8.0, 3.0, 0.0, 9.0].map(|lane| to(ss::find_theatre_star_sites(f(nv), lane, &scan, &|_| None)));
                Value::Array(lanes.to_vec())
            });
            Value::Array(out.collect())
        }
        "sf.siteKey" => json!(ss::star_site_key(n(0), n(1), n(2), n(3))),
        "sf.goldGlass" => {
            let (g, gl) = sp::star_spoils_gold_glass(n(0), n(1), n(2), n(3));
            nums(&[g, gl])
        }
        "sf.spoilsDay" => json!(sp::star_spoils_day(s(&a[0]), s(&a[1]))),
        "sf.spoilsText" => json!([
            sp::STAR_SPOILS_GRANTED,
            sp::STAR_SPOILS_RECOVERED,
            sp::star_spoils_kept(Some("Ann")),
            sp::star_spoils_kept(Some("")),
            sp::star_spoils_kept(None)
        ]),
        "sf.sounds" => Value::Object(sp::STAR_SOUNDS.iter().map(|(k, c)| (k.to_string(), to(c))).collect()),
        "sf.heardAfter" => num(sp::star_heard_after_ms(n(0))),
        "sf.glassText" => json!(sp::STARGLASS_TEXT),
        "sf.isGlass" => json!(sp::is_starglass(&a[0])),
        "sf.glassCount" => num(sp::starglass_count(n(0))),
        "sf.readReceipt" => opt(sr::read_star_receipt(&a[0])),
        "sf.claimVerdict" => json!(sr::star_claim_verdict(&a[0])),
        "sf.recordText" => opt(sr::star_record_text(&a[0])),
        "sf.claimRecorded" => json!(sr::star_claim_recorded(n(0), n(1))),
        "sf.claimWords" => json!([sr::STAR_CLAIM_GUEST, sr::STAR_CLAIM_DAY_FULL]),
        _ => return None,
    })
}

fn delve_site(v: &Value) -> dl::DelveSite {
    let vault = v["vault"].as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]);
    dl::DelveSite {
        i: f(&v["i"]),
        kind: s(&v["kind"]).into(),
        x: f(&v["x"]),
        y: f(&v["y"]),
        z: f(&v["z"]),
        r: f(&v["r"]),
        tier: s(&v["tier"]).into(),
        vault,
    }
}
fn spots(list: &[dl::Spot]) -> Value {
    Value::Array(list.iter().map(|p| nums(p)).collect())
}
fn nums_of(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default()
}

fn delve(name: &str, a: &[Value]) -> Option<Value> {
    let n = |i: usize| f(&a[i]);
    Some(match name {
        "dv.kind" => {
            let k = dl::delve_kind(s(&a[0])).map(|(id, family)| json!({ "id": num(id), "family": family }));
            json!([k, dl::is_wave_kind(s(&a[0]))])
        }
        "dv.kindById" => opt(dl::delve_kind_by_id(n(0))),
        "dv.party" => {
            nums(&[dl::delve_party(n(0)), dl::braziers_for(n(0)), dl::seal_count(n(0)), dl::hold_wave_size(2.0, n(0))])
        }
        "dv.holdWave" => num(dl::hold_wave_size(n(0), n(1))),
        "dv.errand" => num(dl::delve_errand_ms(n(0))),
        "dv.tier" => nums(&[dl::hold_captain_traits(s(&a[0])), dl::litany_count(s(&a[0]))]),
        "dv.showMs" => num(dl::litany_show_ms(n(0))),
        "dv.springCount" => num(dl::spring_count(n(0), n(1))),
        "dv.hp" => {
            let l = nums_of(&a[0]);
            nums(&[dl::spring_hp(&l), dl::seal_hp(&l, 3.0), dl::seal_hp(&l, 0.0)])
        }
        "dv.sealRoute" => nums(&[dl::seal_route_m(n(0)), dl::seal_window_ms(n(0))]),
        "dv.spots" => {
            let (st, k) = (delve_site(&a[0]), n(1));
            json!({
                "litany": spots(&dl::litany_plates(&st)), "gates": spots(&dl::hold_gates(&st)),
                "heart": nums(&dl::site_heart(&st)), "springs": spots(&dl::spring_spots(&st, k)),
                "braziers": spots(&dl::brazier_spots(&st, k)), "axis": num(dl::vault_axis(&st)),
                "weigh": spots(&dl::weigh_plates(&st)), "drift": spots(&dl::drift_spots(&st)),
                "weights": spots(&dl::weight_spots(&st)), "seals": spots(&dl::seal_spots(&st, k)),
                "plates": spots(&dl::delve_plates(&st)), "breaks": spots(&dl::break_spots(&st, k)),
            })
        }
        "dv.inWard" => {
            let st = delve_site(&a[0]);
            json!([dl::in_ward(&st, n(1), n(2), n(3)), num(dl::plate_at(&dl::delve_plates(&st), n(1), n(2), n(3)))])
        }
        "dv.ledger" => dl::new_delve_ledger(&delve_site(&a[0]), s(&a[1]), n(2), n(3)),
        "dv.litanyOrder" => nums(&dl::litany_order(n(0), n(1), n(2))),
        "dv.planHash" => {
            let sites: Vec<dl::DelveSite> =
                a[0].as_array().map(|l| l.iter().map(delve_site).collect()).unwrap_or_default();
            json!(dl::delve_plan_hash(&sites))
        }
        "dv.gatherMs" => num(dl::gather_ms(s(&a[0]))),
        "dv.killTag" => json!(dl::delve_kill_tag(n(0), n(1), n(2), n(3))),
        "dv.ofKillTag" => dl::delve_of_kill_tag(s(&a[0])).map_or(Value::Null, |m| nums(&m)),
        "dv.consts" => nums(&[
            dl::DELVE_PACE_MPS,
            dl::DELVE_BURDEN,
            dl::DELVE_PRESS_M,
            dl::HOLD_CAPTAIN_MIN_MS,
            dl::VIGIL_LIGHT,
            dw::DELVE_VAULT_GOLD_PER_LEVEL,
            dw::DELVE_SAY_S,
            dw::DELVE_SAY_LONG_S,
        ]),
        "dv.near" => json!(dw::delve_near(s(&a[0]), n(1), s(&a[2]))),
        "dv.line" => json!(dw::delve_line(s(&a[0]), s(&a[1]), n(2), n(3))),
        _ => return None,
    })
}

type Runner = fn(&str, &[Value]) -> Option<Value>;
const RUNNERS: &[Runner] = &[ketch, starfall, delve];

#[test]
fn seaevents() {
    check("seaevents.json", 6200, |name, a| {
        RUNNERS.iter().find_map(|r| r(name, a)).unwrap_or_else(|| panic!("no case runner for {name}"))
    });
}
