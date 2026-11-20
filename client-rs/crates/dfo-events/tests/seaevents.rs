//! The sea-and-sky events held to the JS: the Sky-Ketch, starfall, delves and the sea serpent
//! (`conformance/events/seaevents.mjs`).
mod common;
use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::delve::{law as dl, words as dw};
use dfo_events::ketch::{brain, claims, constructs, deck, law, link, receipt, spoils, warden, words};
use dfo_events::serpent::{
    body as pb, brain as pbr, law as pl, link as pk, receipt as prc, site as psi, spoils as psp, strike as pk_strike,
};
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

fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn sp_times(v: &Value) -> Option<pl::SerpentTimes> {
    v.is_object().then(|| pl::SerpentTimes {
        day: f(&v["day"]),
        omen_at: f(&v["omenAt"]),
        rise_at: f(&v["riseAt"]),
        seal_at: f(&v["sealAt"]),
        sound_at: f(&v["soundAt"]),
    })
}
fn sp_legs(v: &Value) -> Vec<pb::Leg> {
    v.as_array().map(|a| a.iter().map(pk::leg_of).collect()).unwrap_or_default()
}
fn sp_modes(v: &Value) -> Vec<pb::Mode> {
    v.as_array().map(|a| a.iter().map(pk::mode_of).collect()).unwrap_or_default()
}
fn sp_coil(v: &Value) -> Option<pb::Coil> {
    v.is_object().then(|| pb::Coil {
        x: f(&v["x"]),
        z: f(&v["z"]),
        th: f(&v["th"]),
        at: f(&v["at"]),
        off: v.get("off").map(f),
        w: v.get("w").map(f),
    })
}
fn sp_body(v: &Value) -> pb::Body {
    pb::Body { legs: sp_legs(&v["legs"]), modes: sp_modes(&v["modes"]), coil: sp_coil(&v["coil"]) }
}
fn leg_val(l: &pb::Leg) -> Value {
    let mut o = json!({ "k": num(l.k), "at": num(l.at), "x": num(l.x), "z": num(l.z), "yw": num(l.yw), "v": num(l.v) });
    if l.k == pb::LEG_ARC {
        o["r"] = num(l.r);
        o["sd"] = num(l.sd);
    }
    o
}
fn sp_atk(v: &Value) -> pk_strike::Atk {
    let tg = v["tg"].as_array().map(|a| a.iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).unwrap_or_default();
    pk_strike::Atk { a: f(&v["a"]), at: f(&v["at"]), x: f(&v["x"]), z: f(&v["z"]), yw: f(&v["yw"]), tg }
}
fn sp_boat(v: &Value) -> pk_strike::Boat {
    pk_strike::Boat { x: f(&v["x"]), z: f(&v["z"]), yw: f(&v["yw"]), hl: f(&v["hl"]), hw: f(&v["hw"]) }
}
fn sp_whole(v: &Value) -> pk_strike::Whole {
    pk_strike::Whole { max_hull: f(&v["maxHull"]), max_sail: f(&v["maxSail"]) }
}
fn sp_lanes(v: &Value) -> Vec<psi::Lane> {
    let port = |p: &Value| psi::Port {
        px: f(&p["px"]),
        py: f(&p["py"]),
        name: s(&p["name"]).into(),
        region: f(&p["region"]),
        road: [f(&p["road"]["x"]), f(&p["road"]["y"])],
    };
    v.as_array()
        .map(|a| a.iter().map(|l| psi::Lane { key: s(&l["key"]).into(), a: port(&l["a"]), b: port(&l["b"]) }).collect())
        .unwrap_or_default()
}
fn sp_way_of(l: &psi::Lane) -> Option<psi::Way> {
    let n = 32768.0;
    let p = |q: &psi::Port| [(q.px + 0.5) * n, (499.0 - q.py + 0.5) * n];
    let (a, b) = (p(&l.a), p(&l.b));
    let m = [(a[0] + b[0]) / 2.0 + n * 2.0, (a[1] + b[1]) / 2.0];
    let pts = vec![a, m, b];
    let len = pts.windows(2).map(|w| dfo_motor::jsmath::hypot2(w[1][0] - w[0][0], w[1][1] - w[0][1])).sum();
    Some(psi::Way { len, pts })
}
fn sp_open(px: f64, py: f64) -> bool {
    (((px * 31.0 + py * 17.0) % 7.0) + 7.0) % 7.0 != 0.0
}
fn xz(p: [f64; 2]) -> Value {
    json!({ "x": num(p[0]), "z": num(p[1]) })
}
fn hurt_val(h: &pk_strike::Hurt) -> Value {
    to(h)
}

struct OmenScript {
    now: f64,
    said: Vec<String>,
    fell_days: Vec<f64>,
    siteless: f64,
}
impl psi::OmenWorld for OmenScript {
    fn now(&self) -> f64 {
        self.now
    }
    fn site(&mut self, day: f64) -> Option<psi::SerpentSite> {
        (day != self.siteless)
            .then(|| psi::site_of_word(day, 1e6 + day, -2e6, &format!("Port {}", dfo_events::js::num_str(day))))
    }
    fn fell_at(&self, day: f64, _site: &psi::SerpentSite) -> Option<f64> {
        self.fell_days.contains(&day).then(|| pl::serpent_times(day).rise_at + 60_000.0)
    }
    fn local_time(&self, m: f64) -> Option<String> {
        Some(format!("T{}", dfo_events::js::num_str(m % 1440.0)))
    }
    fn say(&mut self, line: String) {
        self.said.push(line);
    }
}
struct LinkScript {
    site: (f64, f64, f64),
    heard: Vec<Value>,
}
impl pk::LinkWorld for LinkScript {
    fn site(&self) -> Option<(f64, f64, f64)> {
        Some(self.site)
    }
    fn say(&mut self, line: String) {
        self.heard.push(json!(["say", line]));
    }
    fn on_fell(&mut self, day: f64, fall: &Value, at: (f64, f64)) {
        self.heard.push(json!(["fell", num(day), fall, { "sx": num(at.0), "sz": num(at.1) }]));
    }
    fn on_receipt(&mut self, r: &str) {
        self.heard.push(json!(["rcpt", r]));
    }
}

fn serpent(name: &str, a: &[Value]) -> Option<Value> {
    let n = |i: usize| f(&a[i]);
    let pt = |p: Option<[f64; 2]>| p.map_or(Value::Null, |p| nums(&p));
    Some(match name {
        "sp.at" => {
            let now = n(0);
            let t = pl::serpent_at(now);
            let ph = pl::serpent_phase(t.as_ref(), now, None);
            let cd = pl::serpent_countdown(t.as_ref(), now, None);
            json!([
                num(pl::serpent_day_at(now)),
                to(t),
                ph,
                pl::serpent_swims(ph),
                pl::serpent_marked(ph),
                to(cd),
                pl::serpent_countdown_words(cd.as_ref())
            ])
        }
        "sp.phase" => json!(pl::serpent_phase(sp_times(&a[0]).as_ref(), n(1), opt_f(&a[2]))),
        "sp.isDay" => json!(pl::is_serpent_day(n(0))),
        "sp.admits" => json!([pl::serpent_admits(n(0), n(1)), pl::serpent_holds(n(0), n(1))]),
        "sp.clock" => json!(pl::serpent_clock(n(0))),
        "sp.rolls" => {
            let (day, sx, sz, ka, kb) = (n(0), n(1), n(2), n(3), n(4));
            let rolls: Vec<u32> = [0.0, 1.0, 5.0, 7.0, 8.0, 9.0].iter().map(|k| pl::serpent_roll(day, *k)).collect();
            json!([
                rolls,
                num(pl::serpent_rise_yaw(day)),
                pl::serpent_boss_of(day).id,
                pl::serpent_lane_score(day, ka, kb),
                num(pl::serpent_along_at(day, ka, kb)),
                to(pl::serpent_ring(day, sx, sz))
            ])
        }
        "sp.siteKey" => json!(pl::serpent_site_key(n(0), n(1))),
        "sp.sameSite" => {
            let p = |v: &Value| v.as_array().map(|q| (f(&q[0]), f(&q[1])));
            json!(pl::same_serpent_site(p(&a[0]), p(&a[1])))
        }
        "sp.bosses" => {
            json!([to(pl::SERPENT_BOSSES), pl::serpent_boss_by_id("nope").id, pl::serpent_boss_by_id("sethrakul").id])
        }
        "sp.lines" => json!([
            pl::sighting_line("Sentinel", "14:32", "Sethrakul"),
            pl::rising_line("Wayrest", "Sethrakul", "4m 07s"),
            pl::seal_line("Alinor", "Sethrakul", "15:00"),
            pl::sound_line("Sentinel", "Sethrakul")
        ]),
        "sp.slain" => json!(pl::slain_line(s(&a[0]), "Sethrakul", &a[1])),
        "sp.consts" => json!([
            num(pl::SERPENT_SURFACE_MS),
            num(pl::SERPENT_DIVE_MS),
            pl::SERPENT_LANE_TRIES,
            num(pl::SERPENT_SITE_LAW),
            num(pl::SERPENT_BRAIN_V),
            num(pl::SERPENT_BRAIN_MIN),
            num(pl::SERPENT_EMBERS),
            pl::SERPENT_PHASES
        ]),
        "sp.radius" => num(pb::radius_at(n(0))),
        "sp.legAt" => to(pb::leg_at(&pk::leg_of(&a[0]), n(1))),
        "sp.headAt" => to(pb::head_at(&sp_legs(&a[0]), n(1))),
        "sp.spine" => to(pb::spine_point(&sp_legs(&a[0]), n(1), n(2))),
        "sp.legFrom" => {
            let (legs, t) = (sp_legs(&a[0]), n(1));
            json!([
                leg_val(&pb::leg_from(&legs, t, 0.0, 11.0, 0.0, 1.0)),
                leg_val(&pb::leg_from(&legs, t, 1.0, 14.0, 60.0, -1.0)),
                leg_val(&pb::leg_from(&legs, t, 1.0, 14.0, 60.0, 0.0))
            ])
        }
        "sp.prune" => json!(pbr::prune_legs(&sp_legs(&a[0]), n(1))),
        "sp.timeline" | "sp.modeTimeline" => {
            let mut list = a[0].as_array().cloned().unwrap_or_default();
            let at = |v: &Value| f(&v["at"]);
            let changed = if name == "sp.timeline" {
                pb::on_timeline(&mut list, a[1].clone(), at, |x, y| pb::same_leg(&pk::leg_of(x), &pk::leg_of(y)))
            } else {
                pb::on_timeline(&mut list, a[1].clone(), at, |x, y| pb::same_mode(&pk::mode_of(x), &pk::mode_of(y)))
            };
            json!([changed, list])
        }
        "sp.depthOf" => num(pb::depth_of(n(0), n(1), n(2), n(3))),
        "sp.depthAt" => {
            let m = sp_modes(&a[0]);
            nums(&[pb::depth_at(&m, n(1), n(2)), pb::mode_at(&m, n(2))])
        }
        "sp.coil" => {
            let c = sp_coil(&a[0]);
            let angle = c.as_ref().map_or(Value::Null, |c| num(pb::coil_angle_at(c, n(1))));
            json!([angle, num(pb::coil_weight(c.as_ref(), n(1)))])
        }
        "sp.coilPoint" => {
            let c = sp_coil(&a[0])?;
            let [x, y, z] = pb::coil_point(&c, n(1), c.th);
            json!({ "x": num(x), "y": num(y), "z": num(z) })
        }
        "sp.body" => {
            let (b, t) = (sp_body(&a[0]), n(1));
            let pts = pb::body_at(&b, t);
            let near = pb::nearest_exposed(&pts, pts[3].x + 4.0, pts[3].z - 2.0)
                .map_or(Value::Null, |(d, i)| json!({ "d": num(d), "i": i }));
            json!({
                "pts": to(&pts), "any": pb::any_exposed(&pts), "head": pb::head_exposed(&b, &pts, t, false),
                "headStun": pb::head_exposed(&b, &pts, t, true), "near": near,
                "box": to(pb::segment_box(&pts, 2, -0.5, &|x, z| (x, z))),
                "boxF": to(pb::segment_box(&pts, 5, 0.0, &|x, z| (x * 2.0, z - 1.0))),
            })
        }
        "sp.bodyConsts" => json!([
            num(pb::BODY_LEN),
            to(pb::radii()),
            pb::MODE_NAMES,
            pb::MODES_KEPT,
            pb::LEGS_KEPT,
            num(pb::EXPOSED_M)
        ]),
        "sp.attacks" => to(pbr::SERPENT_ATTACK_BY_ID),
        "sp.hull" => nums(&[pbr::clamp_hull(n(0)), pbr::ref_of(n(0))]),
        "sp.wrapYaw" => num(pbr::serpent_wrap_yaw(n(0))),
        "sp.coilHolds" => json!(pbr::coil_holds(sp_coil(&a[0]).as_ref(), n(1))),
        "sp.shipsFighting" => num(pbr::serpent_ships_fighting(&a[0])),
        "sp.onShip" => json!(pbr::serpent_on_ship(&a[0])),
        "sp.brainConsts" => {
            let zones: serde_json::Map<String, Value> =
                pbr::ZONES.iter().map(|(k, v)| ((*k).into(), num(*v))).collect();
            json!([
                num(pbr::ARENA_R), num(pbr::ENGAGE_R), num(pbr::ADMIT_R), num(pbr::FAN_R), num(pbr::CRUISE_V), num(pbr::RAM_V),
                num(pbr::SERPENT_DRAWN_MS), nums(&pbr::SHIP_REF), num(pbr::SERPENT_HIT_CAP_X), num(pbr::SERPENT_HAND_REF), zones,
                nums(&pbr::SERPENT_PHASE_AT), num(pbr::SERPENT_SHIELD_MS), pbr::SERPENT_PHASE_NAMES, num(pbr::SERPENT_POOL_TICK_MS),
                num(pbr::ram_len()), num(pbr::ram_reach()), num(pbr::SPIT_FLIGHT_MS), to(pbr::CRUSH),
                { "hull": pbr::GRIP.hull, "base": pbr::GRIP.base, "crew": pbr::GRIP.crew },
                num(pbr::MAEL_R), num(pbr::MAEL_EYE_R), nums(&pbr::MAEL_PULL), num(pbr::MAEL_SWIRL),
                { "hull": pbr::MAEL_GRIND[0], "base": pbr::MAEL_GRIND[1] }, num(pbr::SERPENT_HAND_SHARE)
            ])
        }
        "sp.meets" => {
            let (atk, bt) = (sp_atk(&a[0]), sp_boat(&a[1]));
            json!([
                pk_strike::shape_meets(&atk, &bt, n(2)),
                pk_strike::shape_meets(&atk, &bt, atk.at),
                nums(&pk_strike::shove_of(&atk, &bt))
            ])
        }
        "sp.ramHead" => {
            let atk = sp_atk(&a[0]);
            Value::Array(
                [9999.0, 10000.0, 11000.0, 14400.0, 14401.0]
                    .iter()
                    .map(|t| pt(pk_strike::ram_head(&atk, *t)))
                    .collect(),
            )
        }
        "sp.glob" => {
            let atk = sp_atk(&a[0]);
            let g = |t: f64, j: f64| pk_strike::glob_at(&atk, t, j).map_or(Value::Null, |p| nums(&p));
            let mut v: Vec<Value> = [9000.0, 9099.0, 9500.0, 10000.0, 10001.0].iter().map(|t| g(*t, 14.0)).collect();
            v.push(g(9500.0, 3.0));
            Value::Array(v)
        }
        "sp.pool" => {
            let p = pk_strike::pool_of(&sp_atk(&a[0]))?;
            let b = |x: f64, z: f64, t: f64| pk_strike::pool_bites(&p, x, z, t);
            json!([
                to(p),
                b(p.x + 5.0, p.z, 12000.0),
                b(p.x + 14.0, p.z, 12000.0),
                b(p.x, p.z, 19000.0),
                b(p.x, p.z, 9999.0)
            ])
        }
        "sp.fleetShare" => num(pk_strike::fleet_share(n(0))),
        "sp.hurt" => {
            let blow = pk_strike::blow_of(pbr::attack(s(&a[0]))?);
            let wh = sp_whole(&a[1]);
            let mut carry = pk_strike::Carry { hull: 0.3, sail: -0.2, crew: 0.45, venom: 0.0 };
            let h = pk_strike::ship_hurt(&blow, &wh, n(2), Some(&mut carry));
            json!([hurt_val(&h), to(carry), hurt_val(&pk_strike::ship_hurt(&blow, &wh, n(2), None))])
        }
        "sp.crush" => {
            let (wh, k) = (sp_whole(&a[0]), n(1));
            let mut carry = pk_strike::Carry { hull: 0.1, venom: 0.4, ..Default::default() };
            let c = pk_strike::crush_hurt(&wh, k, Some(&mut carry));
            let v = pk_strike::venom_hurt(7.0, k, Some(&mut carry));
            json!([hurt_val(&c), num(v), num(pk_strike::venom_hurt(7.0, k, None)), to(carry)])
        }
        "sp.grip" => {
            let (wh, dt, k) = (sp_whole(&a[0]), n(1), n(2));
            let (h, (ch, cc)) = pk_strike::grip_hurt(&wh, dt, (0.5, 0.9), k);
            let (g, gc) = pk_strike::grind_hurt(&wh, dt, 0.7, k);
            json!([{ "hurt": hurt_val(&h), "carry": { "hull": num(ch), "crew": num(cc) } }, { "hurt": hurt_val(&g), "carry": num(gc) }])
        }
        "sp.venomBite" => {
            let p = pbr::attack("spit")?.pool?;
            num(pk_strike::venom_bite(p.pct, p.base, n(0)))
        }
        "sp.shoveLeft" => nums(&pk_strike::shove_left([f(&a[0][0]), f(&a[0][1])], n(1))),
        "sp.mael" => {
            let m =
                a[0].is_object().then(|| pk_strike::Mael { at: f(&a[0]["at"]), x: f(&a[0]["x"]), z: f(&a[0]["z"]) });
            to(pk_strike::mael_pull(m.as_ref(), n(1), n(2), n(3)))
        }
        "sp.strikeConsts" => nums(&[
            pk_strike::SERPENT_PAIR_SHARE,
            pk_strike::SERPENT_THROW_X,
            pk_strike::SERPENT_CANVAS_X,
            pk_strike::SHOVE_S,
            pk_strike::MAEL_GROW_MS,
        ]),
        "sp.tries" => {
            let lanes = sp_lanes(&a[1]);
            Value::Array(
                psi::serpent_lane_tries(n(0), &lanes).iter().map(|(i, e, sc)| json!([i, nums(e), sc])).collect(),
            )
        }
        "sp.findSite" => to(psi::find_serpent_site(n(0), &sp_lanes(&a[1]), &sp_way_of, &sp_open)),
        "sp.pixel" => nums(&psi::site_pixel_of_native(n(0), n(1))),
        "sp.along" => {
            let pts = a[0]["pts"].as_array()?.iter().map(|p| [f(&p["x"]), f(&p["z"])]).collect();
            xz(psi::point_along(&psi::Way { len: f(&a[0]["len"]), pts }, n(1)))
        }
        "sp.siteOfWord" => to(psi::site_of_word(n(0), n(1), n(2), s(&a[3]))),
        "sp.inRing" => {
            let r = &a[0];
            let ring =
                r.is_object().then(|| pl::Ring { cx: f(&r["cx"]), cy: f(&r["cy"]), r: f(&r["r"]), gx: 0.0, gy: 0.0 });
            json!([
                psi::inside_serpent_ring(ring.as_ref(), n(1), n(2), 1.0),
                psi::inside_serpent_ring(ring.as_ref(), n(1), n(2), 0.0)
            ])
        }
        "sp.omen" => {
            let mut om = psi::SerpentOmen::new(n(0));
            let fell_days = a[1].as_array()?.iter().map(f).collect();
            let mut w = OmenScript { now: 0.0, said: Vec::new(), fell_days, siteless: n(2) };
            let mut out = Vec::new();
            for step in a[3].as_array()? {
                w.now = f(step);
                w.said.clear();
                let phase = om.frame(&mut w).map(|c| c.phase);
                out.push(json!([phase, w.said, to(om.map_mark(w.now)), to(om.swimming(&w))]));
            }
            Value::Array(out)
        }
        "sp.gold" => num(psp::serpent_spoils_gold(n(0), n(1), s(&a[2]))),
        "sp.spoilsText" => {
            let boss = &pl::SERPENT_BOSSES[0];
            json!([
                psp::spoils_granted(boss), psp::SPOILS_RECOVERED, psp::spoils_kept("Ama", boss), psp::spoils_kept("", boss),
                { "store": psp::SERPENT_SPOILS_STORE_KEY, "day": psp::SERPENT_SPOILS_DAY_KEY }, num(psp::SERPENT_SPOILS_RECORDS_MAX),
                psp::serpent_spoils_day(10001.0), num(psp::SERPENT_SPOILS_GOLD_PER_LEVEL), num(psp::STOOD_GOLD),
                num(psp::SERPENT_SPOILS_LEGENDARY),
                { "boss": psp::SERPENT_SPOILS_SOURCE.0, "tier": psp::SERPENT_SPOILS_SOURCE.1, "luck": psp::SERPENT_SPOILS_SOURCE.2 }
            ])
        }
        "sp.sounds" => {
            let cues: serde_json::Map<String, Value> =
                psp::SERPENT_SOUNDS.iter().map(|(k, c)| ((*k).into(), to(c))).collect();
            let rows: serde_json::Map<String, Value> =
                psp::SERPENT_VOICE_ROWS.iter().map(|(k, r)| ((*k).into(), num(*r))).collect();
            json!([cues, rows])
        }
        "sp.receipt" => opt(prc::read_serpent_receipt(&a[0])),
        "sp.receiptConsts" => json!([
            prc::SERPENT_RECEIPT_V,
            num(prc::SERPENT_RECEIPT_TTL_S),
            prc::SERPENT_RECEIPT_MAX,
            prc::SERPENT_EARNED,
            num(prc::SERPENT_RECEIPT_LV_MAX)
        ]),
        "sp.claimText" => {
            let boss = &pl::SERPENT_BOSSES[0];
            let honour: serde_json::Map<String, Value> =
                prc::SERPENT_HONOUR_KEYS.iter().map(|(k, v)| ((*k).into(), json!(v))).collect();
            json!([
                prc::serpent_claim_recorded(3.0, 120.0, boss),
                prc::serpent_claim_recorded(1.0, 0.0, boss),
                prc::SERPENT_CLAIM_GUEST,
                prc::SERPENT_CLAIM_TITLE,
                prc::SERPENT_CLAIM_AURA,
                honour,
                prc::SERPENT_CLAIM_MENDABLE,
                prc::SERPENT_CLAIMS_KEY,
                prc::SERPENT_SETTLED_KEY,
                num(prc::SERPENT_SETTLED_MAX),
                num(prc::SERPENT_CLAIMS_MAX),
                num(prc::SERPENT_CLAIM_RETRY_MS),
                num(prc::SERPENT_ME_POLL_MS)
            ])
        }
        "sp.verdict" => json!(prc::serpent_claim_verdict(&a[0])),
        "sp.record" => opt(prc::serpent_record_text(&a[0])),
        "sp.fold" => {
            let mut st = pk::serpent_state_empty();
            let mut out = Vec::new();
            for (i, w) in a[0].as_array()?.iter().enumerate() {
                st = pk::fold_serpent(&st, w, 100.0 + i as f64);
                out.push(st.clone());
            }
            Value::Array(out)
        }
        "sp.noText" => Value::Object(pk::SERPENT_NO_TEXT.iter().map(|(k, v)| ((*k).into(), json!(v))).collect()),
        "sp.link" => {
            let site = &a[1];
            let mut w = LinkScript { site: (f(&site["day"]), f(&site["sx"]), f(&site["sz"])), heard: Vec::new() };
            let (sx, sz) = (w.site.1, w.site.2);
            let mut lk = pk::SerpentLink::new();
            let words = a[0].as_array()?;
            let mut out = Vec::new();
            for (i, word) in words.iter().enumerate() {
                w.heard.clear();
                lk.word(word, 500.0 + i as f64, &mut w);
                let told = lk
                    .told_at(10001.0)
                    .map_or(Value::Null, |t| json!({ "d": num(t.d), "sx": num(t.sx), "sz": num(t.sz), "pl": t.pl }));
                out.push(json!([
                    w.heard,
                    lk.state(),
                    lk.served(),
                    opt(lk.fell_at(10001.0, sx, sz)),
                    opt(lk.fell_at(10003.0, sx, sz)),
                    opt(lk.receipt(10001.0)),
                    told
                ]));
                if i + 3 == words.len() {
                    lk.leave();
                }
            }
            Value::Array(out)
        }
        _ => return None,
    })
}

type Runner = fn(&str, &[Value]) -> Option<Value>;
const RUNNERS: &[Runner] = &[ketch, starfall, delve, serpent];

#[test]
fn seaevents() {
    check("seaevents.json", 7000, |name, a| {
        RUNNERS.iter().find_map(|r| r(name, a)).unwrap_or_else(|| panic!("no case runner for {name}"))
    });
}
