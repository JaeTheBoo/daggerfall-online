//! The sdsiege conformance: Super Dungeons and sieges against the JS (conformance/events/sdsiege.mjs).

mod common;
#[allow(unused_imports)]
use common::{cases, check, f, num, same};
use dfo_events::siege::{claims, field, health, herald, link, receipt, referee};
use dfo_events::super_dungeon::{
    brain, fight, front, law, marks, omen, receipt as sdr, remnant, score, site, slots, spoils, strike,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const MIN_CASES: usize = 7000;

fn j<T: serde::Serialize>(v: T) -> Value {
    serde_json::to_value(v).unwrap()
}
fn de<T: DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(untag(v)).unwrap()
}
/// The fixture's tagged numbers as plain JSON numbers where serde can hold them (NaN reads as null).
fn untag(v: &Value) -> Value {
    match v {
        Value::String(_) if common::tagged(v).is_some() => {
            let x = common::tagged(v).unwrap();
            serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
        }
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => v.clone(),
    }
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn opt_f(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(f(v))
    }
}
fn fs(v: &Value) -> Vec<f64> {
    v.as_array().map_or(vec![], |a| a.iter().map(f).collect())
}
fn strs(v: &Value) -> Vec<&str> {
    v.as_array().map_or(vec![], |a| a.iter().map(s).collect())
}
fn rec(v: &Value) -> Option<law::SdRecord> {
    if v.is_null() {
        None
    } else {
        Some(de(v))
    }
}
fn orr(sv: &Value) -> brain::SdOrrery {
    brain::orrery_of(f(sv), None).unwrap()
}
fn atk(v: &Value) -> remnant::SdAtk {
    de(v)
}
fn opt_atk(v: &Value) -> Option<remnant::SdAtk> {
    if v.is_null() {
        None
    } else {
        Some(de(v))
    }
}
fn blow_v(b: &remnant::SdBlow) -> Value {
    json!({
        "id": b.id, "key": b.key, "windup": b.windup, "active": b.active, "recover": b.recover, "shape": b.shape,
        "r": b.r, "r1": b.r1, "wave": b.wave, "arc": b.arc, "el": b.el,
        "pool": b.pool.map(|p| json!({"r": p.r, "ms": p.ms})),
    })
}
/// A JS place as the site law reads it: a MAPS.BSA location, or a registry place past the Bay.
fn place(v: &Value) -> site::SdPlace {
    if v.get("mapTableData").is_some() {
        let ext = &v["exterior"];
        site::SdPlace {
            name: s(&v["name"]).into(),
            region: v.get("regionIndex").map_or(f64::NAN, f),
            location_index: v.get("locationIndex").map_or(f64::NAN, f),
            location_type: v["mapTableData"].get("locationType").map_or(f64::NAN, f),
            map_id: f(&v["mapTableData"]["mapId"]),
            width: f(&ext["exteriorData"]["width"]),
            height: f(&ext["exteriorData"]["height"]),
            buildings: f(&ext["buildingCount"]),
            px: v.get("px").map(f),
            py: v.get("py").map(f),
            theatre: None,
        }
    } else {
        site::SdPlace {
            name: s(&v["name"]).into(),
            region: f(&v["region"]),
            location_index: 0.0,
            location_type: f(&v["type"]),
            map_id: f(&v["mapId"]),
            width: f(&v["w"]),
            height: f(&v["h"]),
            buildings: 0.0,
            px: v.get("px").map(f),
            py: v.get("py").map(f),
            theatre: v.get("theatre").map(f),
        }
    }
}
fn hollow(v: &Value) -> Option<omen::SdHollowView> {
    let o = v.as_object()?;
    let st = o.get("site").filter(|x| !x.is_null());
    Some(omen::SdHollowView {
        s: f(&o["s"]),
        site: st.map(|x| (f(&x["px"]), f(&x["py"]), s(&x["cityName"]).to_string())),
        city: st.and_then(|x| x.get("city")).filter(|c| !c.is_null()).map(place),
        loc_name: o.get("loc").and_then(|l| l.get("name")).and_then(Value::as_str).map(String::from),
    })
}
fn proj_site(x: Option<site::SdSite>, list: &[site::SdPlace]) -> Value {
    x.map_or(Value::Null, |x| {
        let i = list.iter().position(|p| *p == x.city).map_or(-1, |i| i as i64);
        json!({"s": x.s, "px": x.px, "py": x.py, "city": i, "cityName": x.city_name, "cityRegion": x.city_region,
            "region": x.region, "lane": x.lane})
    })
}
fn site_world(a: &[Value]) -> Value {
    let t = f(&a[0]);
    let locs: Vec<site::SdPlace> = a[1].as_array().unwrap().iter().map(place).collect();
    let names = |i: f64| ["", "Alik'r", "Daggerfall", "Wayrest"][(i as usize) % 4].to_string();
    let mut cities = serde_json::Map::new();
    for r in [-1.0, 16.0, 17.0, 18.0, 21.0] {
        let out = site::sd_cities(&locs, r, |l| l.location_index % 11.0 != 0.0, names);
        let idx: Vec<usize> = out.iter().map(|c| locs.iter().position(|p| std::ptr::eq(p, *c)).unwrap()).collect();
        cities.insert(dfo_events::js::num_str(r), json!(idx));
    }
    let great: Vec<site::SdPlace> = site::sd_cities(&locs, -1.0, |_| true, names).into_iter().cloned().collect();
    let scan = site::SdBayScan {
        by_region: a[2].as_array().unwrap().iter().map(fs).collect(),
        towns: locs.iter().map(site::city_pixel_of).collect(),
        town_at: a[3].as_object().unwrap().iter().map(|(k, v)| (k.parse().unwrap(), f(v))).collect(),
    };
    let dry = |px: f64, py: f64| (px + py) % 3.0 != 0.0;
    let mut sites = Vec::new();
    for (sl, r) in [(1.0 + t * 31.0, -1.0), (5.0 + t, 17.0), (900.0 + t, -1.0)] {
        sites.push(proj_site(site::find_sd_site(sl, r, &scan, &great, |_, _| true), &locs));
        sites.push(proj_site(site::find_sd_site(sl, r, &scan, &great, dry), &locs));
    }
    let places: Vec<site::SdPlace> = a[4].as_array().unwrap().iter().map(place).collect();
    let pn = s(&a[6]);
    let mut theatre = serde_json::Map::new();
    for (th, r) in [(1.0, -1.0), (2.0, 62.0), (3.0, -1.0)] {
        let out = site::sd_theatre_cities(&places, th, r, pn);
        let idx: Vec<usize> = out.iter().map(|c| places.iter().position(|p| std::ptr::eq(p, *c)).unwrap()).collect();
        theatre.insert(format!("{th}:{r}"), json!(idx));
    }
    let tc: Vec<site::SdPlace> = site::sd_theatre_cities(&places, 1.0, -1.0, "").into_iter().cloned().collect();
    let ts = site::SdTheatreScan {
        towns: places.iter().map(|p| site::Pixel { px: p.px.unwrap(), py: p.py.unwrap() }).collect(),
        town_of: a[5].as_array().unwrap().iter().map(|q| (f(&q[0]), f(&q[1]))).collect(),
    };
    let tdry = |px: f64, py: f64| (px * 7.0 + py) % 4.0 != 0.0;
    let mut tsites = Vec::new();
    for (sl, r) in [(10_000_001.0 + t, -1.0), (30_000_009.0 + t, 62.0)] {
        tsites.push(proj_site(site::find_sd_theatre_site(sl, r, &ts, &tc, |_, _| true), &places));
        tsites.push(proj_site(site::find_sd_theatre_site(sl, r, &ts, &tc, tdry), &places));
    }
    json!({"cities": cities, "sites": sites, "theatre": theatre, "theatreSites": tsites})
}
fn share_of(v: &Value) -> Option<health::ShareReport> {
    let o = v.as_object()?;
    let n = |k: &str| o.get(k).map_or(0.0, f);
    Some(health::ShareReport {
        guard: o.get("guard").map(fs),
        ward: o.get("ward").map(fs),
        shield: n("shield"),
        dodge: n("dodge"),
        evade: n("evade"),
    })
}
fn frame_of(v: &Value) -> Option<field::DoorFrame> {
    let o = v.as_object()?;
    Some(field::DoorFrame {
        door: o.get("door").and_then(|d| Some(field::Door { a: fs(d.get("a")?), b: fs(d.get("b")?) })),
        bx: o.get("box").map(fs).unwrap_or_default(),
        normal: o.get("normal").map(fs),
        arena: o.get("arena") == Some(&json!(true)),
    })
}
#[derive(Default)]
struct Mem(std::collections::BTreeMap<String, String>);
impl slots::SlotStore for Mem {
    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
    fn set(&mut self, key: &str, value: &str) {
        self.0.insert(key.into(), value.into());
    }
}
fn opt<T: serde::Serialize>(v: Option<T>) -> Value {
    v.map_or(Value::Null, j)
}

fn run(name: &str, a: &[Value]) -> Value {
    let a0 = a.first().cloned().unwrap_or(Value::Null);
    match name {
        // ─── front law and the clock ───
        "sharedClassicMinutes" => num(front::shared_classic_minutes(f(&a0))),
        "wallMsForClassicMinutes" => num(front::wall_ms_for_classic_minutes(f(&a0))),
        "frontDayOfMinute" => num(front::front_day_of_minute(f(&a0))),
        "frontNextDay" => num(front::front_next_day(f(&a0), f(&a[1]))),
        // ─── sdLaw ───
        "sdLaneOf" => num(law::sd_lane_of(f(&a0))),
        "sdLaneOpen" => json!(law::sd_lane_open(f(&a0))),
        "sdPhase" => json!(law::sd_phase(rec(&a0).as_ref(), f(&a[1]))),
        "sdStands" => json!(law::sd_stands(s(&a0))),
        "sdMarked" => json!(law::sd_marked(s(&a0))),
        "sdFrontFrom" => num(law::sd_front_from(f(&a0), f(&a[1]))),
        "sdRiseNotBefore" => {
            let set: Vec<Option<law::SdRecord>> = a[2].as_array().unwrap().iter().map(rec).collect();
            num(law::sd_rise_not_before(&rec(&a0).unwrap(), f(&a[1]), &set))
        }
        "sdRoll" => json!(law::sd_roll(f(&a0), f(&a[1]))),
        "sdNameOf" => json!(law::sd_name_of(f(&a0), s(&a[1]))),
        "sdPubOwner" => json!(law::sd_pub_owner(f(&a0))),
        "isSdPubOwner" => json!(law::is_sd_pub_owner(s(&a0))),
        "sdRoomKey" => json!(law::sd_room_key(f(&a0), s(&a[1]))),
        "isSdRoom" => json!(law::is_sd_room(s(&a0))),
        "sdSlotOfRoom" => opt(law::sd_slot_of_room(s(&a0))),
        "sdOwnerOfRoom" => json!(law::sd_owner_of_room(s(&a0))),
        "sdWhere" => json!(law::sd_where(s(&a0), s(&a[1]), s(&a[2]))),
        "sdFoundLine" => json!(law::sd_found_line(s(&a0["who"]), s(&a0["near"]), s(&a0["region"]), s(&a0["province"]))),
        "sdNameIn" => json!(law::sd_name_in(s(&a0))),
        "sdFellLine" => json!(law::sd_fell_line(s(&a0["top"]), f(&a0["n"]), s(&a0["name"]))),
        "sdFadeLine" => json!(law::sd_fade_line(s(&a0["name"]))),
        // ─── sdMarks ───
        "disjointRing" => opt(marks::disjoint_ring(f(&a0) as usize)),
        "sdMarksCycle" => j(marks::sd_marks_cycle()),
        "sdMarksOf" => j(marks::sd_marks_of(f(&a0))),
        "sdEndingOf" => opt(marks::sd_ending_of(&strs(&a0))),
        "sdOmensOf" => j(marks::sd_omens_of(&strs(&a0))),
        "validSdMarks" => json!(marks::valid_sd_marks(&strs(&a0))),
        "sdMarksLaw" => j(marks::sd_marks_law(&strs(&a0))),
        // ─── sdBrain ───
        "realmToDungeon" => j(brain::realm_to_dungeon(f(&a0), f(&a[1]), f(&a[2])).map(num)),
        "dungeonToRealm" => j(brain::dungeon_to_realm(f(&a0), f(&a[1]), f(&a[2])).map(num)),
        "sdStoneBearings" => j(brain::sd_stone_bearings()),
        "sdStonePos" => j(brain::sd_stone_pos().map(|[x, z]| json!({"x": x, "z": z}))),
        "sdHour" => num(brain::sd_hour(f(&a0))),
        "sdHourShown" => num(brain::sd_hour_shown(f(&a0))),
        "sdTurnsFor" => num(brain::sd_turns_for(f(&a0))),
        "sdSeed" => json!(brain::sd_seed(f(&a0), f(&a[1]) as u32)),
        "sdRng" => {
            let mut r = brain::sd_rng(f(&a0) as u32);
            j((0..8).map(|_| r()).collect::<Vec<_>>())
        }
        "sdHourWord" => json!(brain::sd_hour_word(f(&a0))),
        "orreryOf" => {
            let o = a[1].as_object().map(|o| brain::OrreryOpts {
                turns_min: o.get("turnsMin").map(f),
                turns_max: o.get("turnsMax").map(f),
                fray: o.get("fray").map(f),
            });
            opt(brain::orrery_of(f(&a0), o))
        }
        "sdRiddleText" => {
            let c = &a0;
            let b = c.get("b").and_then(Value::as_u64).map(|b| b as usize);
            json!(brain::sd_riddle_text(
                s(&c["kind"]),
                c["a"].as_u64().unwrap() as usize,
                b,
                c.get("h").map_or(f64::NAN, f),
                c.get("k").map_or(f64::NAN, f)
            ))
        }
        "sdRiddleHolds" => {
            let c = &a0;
            let kind = ["plain", "offset", "opposite", "mirror"].into_iter().find(|k| *k == s(&c["kind"])).unwrap();
            let r = brain::SdRiddle {
                kind,
                a: c["a"].as_u64().unwrap() as usize,
                b: c.get("b").and_then(Value::as_u64).map(|b| b as usize),
                h: c.get("h").map(f),
                k: c.get("k").map(f),
                text: String::new(),
            };
            json!(brain::sd_riddle_holds(&r, &fs(&a[1])))
        }
        "orreryTurn" => j(brain::orrery_turn(&orr(&a0), &fs(&a[1]), a[2].as_u64().unwrap() as usize, f(&a[3]))),
        "orreryLit" => json!(brain::orrery_lit(&orr(&a0), &fs(&a[1]))),
        "orreryConcord" => json!(brain::orrery_concord(&orr(&a0), &fs(&a[1]))),
        "orrerySolve" => j(brain::orrery_solve(&orr(&a0), &fs(&a[1]))),
        "orreryShortest" => num(brain::orrery_shortest(&orr(&a0), &fs(&a[1]))),
        "orreryFresh" => j(brain::orrery_fresh(&orr(&a0))),
        "orreryStep" => {
            let st = brain::OrreryState { st: fs(&a[1]["st"]), f: f(&a[1]["f"]), ok: a[1]["ok"] == json!(true) };
            opt(brain::orrery_step(&orr(&a0), &st, a[2].as_u64().unwrap() as usize, f(&a[3])))
        }
        "stoneInReach" => json!(brain::stone_in_reach(a0.as_u64().unwrap() as usize, f(&a[1]), f(&a[2]), f(&a[3]))),
        "inOrreryHall" => json!(brain::in_orrery_hall(f(&a0), f(&a[1]))),
        // ─── sdRemnant ───
        "heartCountFor" => num(remnant::heart_count_for(f(&a0))),
        "heartRingFor" => j(remnant::heart_ring_for(f(&a0))),
        "heartHpFor" => num(remnant::heart_hp_for(&fs(&a0), f(&a[1]))),
        "pulsePct" => num(remnant::pulse_pct(f(&a0))),
        "sdPillars" => j(remnant::sd_pillars()),
        "sdBlowById" => j(remnant::sd_blow_by_id().iter().map(blow_v).collect::<Vec<_>>()),
        "windupFor" => num(remnant::windup_for(remnant::sd_blow_of(f(&a0)).unwrap(), f(&a[1]), f(&a[2]))),
        "blowShape" => remnant::blow_shape(&atk(&a0)).as_ref().map_or(Value::Null, blow_v),
        "atkWindup" => {
            let at = atk(&a0);
            num(remnant::atk_windup(Some(&at), remnant::sd_blow_of(f(&a[1])).unwrap(), f(&a[2]), f(&a[3])))
        }
        "pulsePctOf" => num(remnant::pulse_pct_of(opt_atk(&a0).as_ref())),
        "sdFightProfile" => {
            let mk = a0.as_array().map(|_| strs(&a0));
            j(remnant::sd_fight_profile(mk.as_deref()))
        }
        "arenaOf" => j(remnant::arena_of(f(&a0), f(&a[1])).map(num)),
        "inArena" => json!(remnant::in_arena(f(&a0), f(&a[1]), f(&a[2]))),
        "keepInArena" => j(remnant::keep_in_arena(f(&a0), f(&a[1]), f(&a[2]))),
        "stompRingAt" => opt(remnant::stomp_ring_at(&atk(&a0), f(&a[1]))),
        "stompFrontAt" => num(remnant::stomp_front_at(&atk(&a0), f(&a[1]))),
        "ringPassed" => json!(remnant::ring_passed(&atk(&a0), f(&a[1]), f(&a[2]), f(&a[3]), a[4].as_bool())),
        "handAngleAt" => opt(remnant::hand_angle_at(&atk(&a0), f(&a[1]))),
        "handSwept" => json!(remnant::hand_swept(&atk(&a0), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
        "behindPillar" => json!(remnant::behind_pillar(f(&a0), f(&a[1]), f(&a[2]), f(&a[3]))),
        // ─── sdFightLink ───
        "sdFightEmpty" => j(fight::sd_fight_empty()),
        "sdBodyAt" => {
            let b: Option<fight::SdBody> = if a0.is_null() { None } else { Some(de(&a0)) };
            j(fight::sd_body_at(b.as_ref(), f(&a[1])))
        }
        "sdTextDragonBreak" => json!(fight::sd_text_dragon_break(f(&a0))),
        "sdTextEchoFell" => json!(fight::sd_text_echo_fell(s(&a0), f(&a[1]))),
        "sdTextEchoRose" => json!(fight::sd_text_echo_rose(f(&a0))),
        "sdTextHeartBroken" => json!(fight::sd_text_heart_broken(s(&a0), f(&a[1]))),
        "foldSdFight" => {
            let mut st = fight::sd_fight_empty();
            for w in a0.as_array().unwrap() {
                st = fight::fold_sd_fight(&st, if w.is_null() { None } else { Some(w) }, f(&a[1]));
            }
            j(st)
        }
        "sdHourOver" => json!(fight::sd_hour_over(Some(&de(&a0)), f(&a[1]))),
        "sdHeartsOf" => opt(fight::sd_hearts_of(&de(&a0), f(&a[1]))),
        "sdEndAgain" => json!(fight::sd_end_again(opt_atk(&a0).as_ref(), Some(&de(&a[1])))),
        "sdBlowDone" => json!(fight::sd_blow_done(opt_atk(&a0).as_ref(), f(&a[1]))),
        // ─── sdStrike ───
        "sdBlowVerdict" => {
            let b = |k: &str| a[6].get(k).and_then(Value::as_bool);
            let seen = strike::SdSeen {
                disc: b("disc"),
                ring: b("ring"),
                ro: b("ro"),
                beam: b("beam"),
                discs: b("discs"),
                all: b("all"),
            };
            let at = opt_atk(&a0);
            j(strike::sd_blow_verdict(
                at.as_ref(),
                f(&a[1]),
                f(&a[2]),
                f(&a[3]),
                f(&a[4]),
                a[5] == json!(true),
                &seen,
                a[7] == json!(true),
            ))
        }
        "sdVolleyPools" => j(strike::sd_volley_pools(opt_atk(&a0).as_ref())),
        "sdPoolUnder" => {
            let pools = strike::sd_volley_pools(Some(&atk(&a0)));
            opt(strike::sd_pool_under(&pools, f(&a[1]), f(&a[2]), f(&a[3])))
        }
        // ─── sdOmen ───
        "timerText" => json!(omen::timer_text(f(&a0))),
        "sdOmenLight" => num(omen::sd_omen_light(rec(&a0).as_ref(), f(&a[1]))),
        "sdStateWords" => json!(omen::sd_state_words(rec(&a0).as_ref(), f(&a[1]))),
        "sdBannerText" => json!(omen::sd_banner_text(s(&a0), rec(&a[1]).as_ref(), f(&a[2]))),
        "sdMapMark" => opt(omen::sd_map_mark(rec(&a0).as_ref(), hollow(&a[1]).as_ref(), f(&a[2]))),
        "sdNoticeCard" => {
            let mark = (!a0.is_null()).then(|| omen::SdMapMark {
                day: f(&a0["day"]),
                cx: f(&a0["cx"]),
                cy: f(&a0["cy"]),
                r: f(&a0["r"]),
                label: s(&a0["label"]).into(),
                phase: s(&a0["phase"]).into(),
                tip: omen::SdTip { title: String::new(), lines: vec![] },
            });
            opt(omen::sd_notice_card(mark.as_ref(), s(&a[1])))
        }
        "sdRumor" => {
            let here = a[3].as_object().map(|h| (f(&h["px"]), f(&h["py"])));
            let mut talk = omen::SdTalk {
                answers: f(&a[4]["numAnswersGivenTellMeAboutOrRumors"]),
                spy_master: a[4]["isSpyMaster"] == json!(true),
            };
            let roll = f(&a[5]);
            let out =
                omen::sd_rumor(rec(&a0).as_ref(), hollow(&a[1]).as_ref(), f(&a[2]), here, Some(&mut talk), || roll);
            json!({"out": out, "talk": {"numAnswersGivenTellMeAboutOrRumors": talk.answers, "isSpyMaster": talk.spy_master}})
        }
        "sdOmenSeen" => {
            let site = a0.as_object().map(|o| (f(&o["px"]), f(&o["py"])));
            json!(omen::sd_omen_seen(site, f(&a[1]), f(&a[2])))
        }
        "sdAirNear" => num(omen::sd_air_near(f(&a0))),
        "sdAirDusk" => num(omen::sd_air_dusk(f(&a0))),
        "sdAirWeight" => num(omen::sd_air_weight(f(&a0), f(&a[1]), f(&a[2]))),
        "sdBrassLight" => {
            let v = fs(&a0);
            j(omen::sd_brass_light([v[0], v[1], v[2]], f(&a[1])))
        }
        "sdMarksLine" => json!(omen::sd_marks_line(s(&a0["name"]), f(&a0["s"]))),
        "sdHourLine" => json!(omen::sd_hour_line(s(&a0["name"]), s(&a0["near"]), s(&a0["region"]), s(&a0["province"]))),
        "sdRumorLine" => json!(omen::sd_rumor_line(s(&a0), a[1].as_str())),
        // ─── sdSite ───
        "sdSalt" => num(site::sd_salt(f(&a0))),
        "cityPixelOf" => j(site::city_pixel_of(&place(&a0))),
        "sdSiteWorld" => site_world(a),
        "pickSdTemplate" => opt(site::pick_sd_template(f(&a0), f(&a[1]) as usize)),
        "sdWorldMapId" => json!(site::sd_world_map_id(f(&a0))),
        "worldPixelOfKey" => {
            let p = site::world_pixel_of_key(f(&a0));
            json!([p.px, p.py])
        }
        // ─── sdScore ───
        "sdScorePlace" => json!(score::sd_score_place(f(&a0), f(&a[1]), a[2].as_str())),
        "hourScoreFor" => {
            json!(score::hour_score_for(a0.as_str(), Some(&de(&a[1])), f(&a[2]), a[3] == json!(true)))
        }
        "hourScore" => {
            let mut h = score::HourScore::default();
            let outs: Vec<Option<&str>> = a0
                .as_array()
                .unwrap()
                .iter()
                .map(|st| h.want(st[0].as_str(), Some(&de(&st[1])), f(&st[2]), st[3] == json!(true)))
                .collect();
            json!(outs)
        }
        // ─── sdSpoils ───
        "sdSpoilsDay" => {
            let d = a0.as_str().map_or_else(|| dfo_events::js::num_str(f(&a0)), str::to_string);
            json!(spoils::sd_spoils_day(&d))
        }
        "sdSpoilsSlot" => a0.as_str().map_or(Value::Null, |d| opt(spoils::sd_spoils_slot(d))),
        "sdSpoilsGold" => num(spoils::sd_spoils_gold(f(&a0), f(&a[1]))),
        // ─── sdSlots ───
        "sdSlots" => {
            let mut store = Mem::default();
            if let Some(raw) = a0.as_str() {
                store.0.insert("sd.k".into(), raw.into());
            }
            let mut k = slots::SdSlotsKept::new("sd.k");
            let mut outs = Vec::new();
            for op in a[1].as_array().unwrap() {
                let (sv, me, t) = (opt_f(&op[1]), op[2].as_str(), f(&op[3]));
                outs.push(match s(&op[0]) {
                    "has" => json!(k.has(sv.unwrap(), me, &store)),
                    "mayRise" => json!(k.may_rise(sv, t)),
                    "add" => {
                        k.add(sv.unwrap(), me, &mut store, t);
                        Value::Null
                    }
                    "rise" => {
                        k.rise(sv, me, &mut store, t);
                        Value::Null
                    }
                    "poke" => {
                        let key = me.map_or("sd.k".to_string(), |m| format!("sd.k:{m}"));
                        store.0.insert(key, "[42]".into());
                        Value::Null
                    }
                    _ => Value::Null,
                });
            }
            json!({"outs": outs, "store": store.0})
        }
        // ─── sdReceipt and sdClaims ───
        "sdReceiptValid" => json!(sdr::sd_receipt_valid(&a0)),
        "readSdReceipt" => a0.as_str().and_then(sdr::read_sd_receipt).unwrap_or(Value::Null),
        "sdClaimVerdict" => json!(sdr::sd_claim_verdict(&a0)),
        "sdRecordText" => json!(sdr::sd_record_text(&a0)),
        "sdClaimRecorded" => json!(sdr::sd_claim_recorded(f(&a0))),
        // ─── siegeRef ───
        "isSiegeRoom" => json!(referee::is_siege_room(s(&a0))),
        "siegeOfRoom" => {
            referee::siege_of_room(s(&a0)).map_or(Value::Null, |(key, week)| json!({"key": key, "week": week}))
        }
        "isRoyalRoom" => json!(referee::is_royal_room(s(&a0))),
        "isBattleRoom" => json!(referee::is_battle_room(s(&a0))),
        "battleOfRoom" => opt(referee::battle_of_room(s(&a0))),
        "siegeRoomKey" => json!(referee::siege_room_key(f(&a0), f(&a[1]))),
        "royalRoomKey" => json!(referee::royal_room_key(f(&a0), f(&a[1]))),
        "siegeVitality" => num(referee::siege_vitality(f(&a0))),
        "pvpHitMax" => num(referee::pvp_hit_max(f(&a0))),
        "pvpBlowKind" => json!(referee::pvp_blow_kind(f(&a0))),
        "siegeIsBow" => json!(referee::siege_is_bow(f(&a0))),
        "armsTop" => opt(referee::arms_top(f(&a0), f(&a[1]))),
        "armsOk" => json!(referee::arms_ok(&a0)),
        "siegeBlowMax" => num(referee::siege_blow_max(opt_f(&a0), f(&a[1]), &a[2])),
        "armsOf" => j(referee::arms_of(&a0, |it| it.get("material").and_then(Value::as_f64) != Some(9.0))),
        "siegeHeld" => {
            referee::siege_held(&a0, opt_f(&a[1]), f(&a[2])).map_or(Value::Null, |(w, m)| json!({"w": w, "m": m}))
        }
        "siegeNextWave" => num(referee::siege_next_wave(f(&a0), f(&a[1]))),
        "siegeThrone" => {
            let (banners, hold) = referee::siege_throne(s(&a0));
            json!({"banners": banners, "holdS": hold})
        }
        "siegeLengthMs" => opt(referee::siege_length_ms(s(&a0))),
        "siegeBannerCount" => json!(referee::siege_banner_count(s(&a0))),
        "fieldOf" => opt(referee::field_of(&untag(&a0), s(&a[1]), s(&a[2]))),
        "worksOf" => opt(referee::works_of(&a0, s(&a[1]), s(&a[2]))),
        "siegeGateVitality" => num(referee::siege_gate_vitality(f(&a0))),
        "siegeRamVitality" => num(referee::siege_ram_vitality(f(&a0) != 0.0)),
        "siegeWaveMs" => num(referee::siege_wave_ms(s(&a0), f(&a[1]), s(&a[2]))),
        "isSiegeNpcId" => json!(a0.as_str().is_some_and(referee::is_siege_npc_id)),
        "siegeNpcAt" => {
            let n = &a0;
            let p = referee::siege_npc_at(
                s(&n["kind"]),
                f(&n["x"]),
                f(&n["z"]),
                f(&n["tx"]),
                f(&n["tz"]),
                f(&n["at"]),
                f(&a[1]),
            );
            j(p)
        }
        "honoured" => json!(referee::honoured(f(&a0), f(&a[1]), s(&a[2]), f(&a[3]), f(&a[4]))),
        // ─── refereeHealthShare ───
        "pvpHealShare" => num(health::pvp_heal_share(f(&a0))),
        "guardedBlow" => num(health::guarded_blow(share_of(&a0).as_ref(), s(&a[1]), f(&a[2]))),
        "wardedCast" => num(health::warded_cast(share_of(&a0).as_ref(), opt_f(&a[1]), f(&a[2]))),
        "shieldedBlow" => num(health::shielded_blow(share_of(&a0).as_ref(), a[1] == json!(true), f(&a[2]))),
        "pvpEvadeChance" => num(health::pvp_evade_chance(share_of(&a0).as_ref(), opt_f(&a[1]), opt_f(&a[2]))),
        // ─── siegeField ───
        "doorFace" => opt(field::door_face(frame_of(&a0).as_ref())),
        "castleEntranceOf" => {
            let doors: Vec<field::DoorFrame> = a0.as_array().unwrap().iter().filter_map(frame_of).collect();
            opt(field::castle_entrance_of(&doors))
        }
        "siegeFieldOf" => {
            let t = &a0;
            let keys = |k: &str| strs(&t[k]).into_iter().map(String::from).collect::<Vec<_>>();
            let boxes = |k: &str| t[k].as_array().unwrap().iter().map(|g| g.get("box").map(fs)).collect::<Vec<_>>();
            let town = field::FieldTown {
                frames: t["frames"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .filter_map(|(k, v)| Some((k.clone(), frame_of(v)?)))
                    .collect(),
                palace_keys: keys("palaceKeys"),
                temple_keys: keys("templeKeys"),
                hall_keys: keys("hallKeys"),
                gates: boxes("gates"),
                boards: boxes("boards"),
                bounty: fs(&t["bounty"]).into_iter().map(|x| x as usize).collect(),
                centre: [f(&t["centre"][0]), f(&t["centre"][1])],
                tier: s(&t["tier"]).into(),
                castle: frame_of(&t["castle"]),
            };
            let fp = field::siege_field_of(&town);
            let (px, py) = (f(&a[1]), f(&a[2]));
            json!({"f": j(&fp), "wire": field::siege_field_wire(px, py, fp.as_ref()), "ring": field::royal_ring_wire(px, py, fp.as_ref())})
        }
        "noticeBoardIndex" => {
            let boards: Vec<Option<Vec<f64>>> = a0.as_array().unwrap().iter().map(|g| g.get("box").map(fs)).collect();
            let bounty = fs(&a[1]).into_iter().map(|x| x as usize).collect();
            let centre = a[2].as_array().map(|c| [f(&c[0]), f(&c[1])]);
            json!(field::notice_board_index(&boards, &bounty, centre))
        }
        "buildingKeysOfType" => {
            let blocks: Vec<field::TownBlock> = a0
                .as_array()
                .unwrap()
                .iter()
                .map(|b| {
                    let rmb = &b["dfBlock"]["rmbBlock"];
                    field::TownBlock {
                        x: f(&b["x"]),
                        y: f(&b["y"]),
                        building_types: rmb["fldHeader"]["buildingDataList"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|d| f(&d["buildingType"]))
                            .collect(),
                        sub_records: rmb.get("subRecords").and_then(Value::as_array).map(Vec::len),
                    }
                })
                .collect();
            json!(field::building_keys_of_type(&blocks, |x, y, i| format!("{x}:{y}:{i}"), f(&a[1])))
        }
        // ─── siegeLink ───
        "siegeStateEmpty" => j(link::siege_state_empty()),
        "siegeClockText" => json!(link::siege_clock_text(f(&a0))),
        "siegeLink" => {
            let now = f(&a[1]);
            let mut st = link::siege_state_empty();
            for w in a0.as_array().unwrap() {
                st = link::fold_siege(&st, Some(w), now);
            }
            let b = &a[2];
            let guild = |g: &Value| {
                g.as_object().map(|o| link::SiegeGuild {
                    name: o.get("name").and_then(Value::as_str).map(String::from),
                    tag: o.get("tag").and_then(Value::as_str).map(String::from),
                })
            };
            let battle = link::SiegeBattle {
                seat: s(&b["seat"]).into(),
                kind: s(&b["kind"]).into(),
                tier: s(&b["tier"]).into(),
                attacker: guild(&b["attacker"]),
                defender: guild(&b["defender"]),
            };
            let hon = (a[5] == json!(true)).then_some(&a[6]);
            let hud = link::siege_hud_model(&st, &battle, s(&a[3]), now, a[4] == json!(true), hon, a[7] == json!(true));
            let results: Vec<String> = ["attack", "defend", "tie", "forfeit", "absent"]
                .iter()
                .map(|r| link::siege_result_title(r, &battle))
                .collect();
            let npcs: Vec<[f64; 2]> = st.npcs.iter().map(|n| link::siege_npc_shown(n, now + 1500.0)).collect();
            json!({"state": j(&st), "hud": j(hud), "rising": link::siege_rising_line(&st), "guards": link::siege_guards_text(&st),
                "results": results, "npcs": npcs})
        }
        "foldSiege" => j(link::fold_siege(&link::siege_state_empty(), None, 0.0)),
        "bannerMark" => {
            let g = |v: &Value| {
                v.as_object().map(|o| link::SiegeGuild {
                    name: o.get("name").and_then(Value::as_str).map(String::from),
                    tag: o.get("tag").and_then(Value::as_str).map(String::from),
                })
            };
            json!(link::banner_mark(&a0, g(&a[1]).as_ref(), g(&a[2]).as_ref()))
        }
        "siegeClaimRefusal" => json!(link::siege_claim_refusal(&a0)),
        "siegeHonourLine" => json!(link::siege_honour_line((a0 == json!(true)).then_some(&a[1]))),
        "marksText" => json!(link::marks_text(f(&a0))),
        // ─── siegeHerald ───
        "heraldMarks" => j(herald::herald_marks(f(&a0), f(&a[1]))),
        "heraldDue" => json!(herald::herald_due(f(&a0), f(&a[1]), f(&a[2]))),
        // ─── siegeReceipt ───
        "siegeReceiptValid" => json!(receipt::siege_receipt_valid(&a0)),
        "readSiegeReceipt" => receipt::read_siege_receipt(s(&a0)).unwrap_or(Value::Null),
        "royalReceiptValid" => json!(receipt::royal_receipt_valid(&a0)),
        "readRoyalReceipt" => receipt::read_royal_receipt(s(&a0)).unwrap_or(Value::Null),
        // ─── siegeClaims and siegeSession ───
        "siegeClaimSettles" => json!(claims::siege_claim_settles(&a0)),
        "royalClaimSettles" => json!(claims::royal_claim_settles(&a0)),
        "duelClaimSettles" => json!(claims::duel_claim_settles(&a0)),
        "passRetryMs" => num(claims::pass_retry_ms(f(&a0), opt_f(&a[1]))),
        "isBattleLeaveCommand" => json!(claims::is_battle_leave_command(a0.as_str())),
        "sessionText" => {
            use claims::session_text as t;
            let entered = ["watch", "attack", "defend"].map(t::entered);
            let struck = ["guard", "captain", "rebel", "x"].map(t::struck_by);
            json!({
                "notHere": t::not_here("Anticlere"), "old": t::OLD,
                "entered": entered, "left": t::LEFT,
                "refused": t::refused("it is full"), "away": t::away("Wayrest"), "closed": t::CLOSED,
                "breach": t::breach("Sentinel"), "ramDown": t::RAM_DOWN, "captainDown": t::CAPTAIN_DOWN,
                "struckBy": struck, "none": claims::BATTLE_NONE_TEXT,
            })
        }
        _ => panic!("no case {name}"),
    }
}

#[test]
fn sdsiege() {
    // A tally by name first, so a broken port reads at a glance.
    let mut bad = std::collections::BTreeMap::<String, (usize, String)>::new();
    for c in cases("sdsiege.json") {
        let (name, args) = (c[0].as_str().unwrap(), c[1].as_array().unwrap());
        let got = run(name, args);
        if !same(&got, &c[2]) {
            let e =
                bad.entry(name.to_string()).or_insert((0, format!("{args:?}\n    js:   {}\n    rust: {got}", c[2])));
            e.0 += 1;
        }
    }
    for (n, (k, first)) in &bad {
        eprintln!("{n}: {k}\n    {first}");
    }
    check("sdsiege.json", MIN_CASES, run);
}
