//! Holds the raids, dragons and staff events to the JS: each case in conformance/fixtures/events/raidstaff.json is
//! `[name, args, answer]`, written by conformance/events/raidstaff.mjs from the real modules.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::dragon::{
    body, brain, claims as dclaims, flight, journey, keep, keep_wire, law as dlaw, link, mount, receipt as dreceipt,
    site, spoils as dspoils, staff_dragon as sd, words,
};
use dfo_events::raid::{claims, front_lanes, kinds, law, parties, receipt, sea, spoils};
use dfo_events::staff::{events as sev, law as slaw, receipt as sreceipt, spoils as sspoils};

const MIN_CASES: usize = 5800;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn b(v: &Value) -> bool {
    match v {
        Value::Bool(x) => *x,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(t) => !t.is_empty(),
        Value::Null => false,
        _ => true,
    }
}
fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn opt_s(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn nums(v: &Value) -> Vec<f64> {
    arr(v).iter().map(f).collect()
}
fn p3(v: &Value) -> [f64; 3] {
    let n = nums(v);
    [n[0], n[1], n[2]]
}
fn opt_json<T>(v: Option<T>, to: impl Fn(T) -> Value) -> Value {
    v.map_or(Value::Null, to)
}

fn groups(v: &Value) -> Vec<law::RaidTownGroup> {
    arr(v)
        .iter()
        .map(|g| law::RaidTownGroup {
            region: f(&g["region"]),
            area: g.get("area").map(f),
            towns: arr(&g["towns"])
                .iter()
                .map(|t| law::RaidTown {
                    index: f(&t["index"]),
                    name: s(&t["name"]).into(),
                    px: f(&t["px"]),
                    py: f(&t["py"]),
                })
                .collect(),
        })
        .collect()
}
fn town_json(t: &law::RaidTown) -> Value {
    json!({"index": num(t.index), "name": t.name, "px": num(t.px), "py": num(t.py)})
}
fn groups_json(gs: &[law::RaidTownGroup]) -> Value {
    Value::Array(
        gs.iter()
            .map(|g| {
                let mut o =
                    json!({"region": num(g.region), "towns": g.towns.iter().map(town_json).collect::<Vec<_>>()});
                if let Some(a) = g.area {
                    o["area"] = num(a);
                }
                o
            })
            .collect(),
    )
}
fn raids_json(rs: &[parties::Raid]) -> Value {
    Value::Array(
        rs.iter()
            .map(|r| {
                let mut o = json!({
                    "regionIndex": num(r.region_index), "locationIndex": num(r.location_index), "startDay": num(r.start_day),
                    "locationName": r.location_name, "type": num(r.ty), "startMinute": num(r.start_minute),
                    "endMinute": num(r.end_minute), "killed": 0, "attackAmount": num(r.attack_amount), "cleansed": false,
                    "announced": false, "struck": false, "px": num(r.px), "py": num(r.py), "sacked": false, "safe": 0, "lost": 0,
                });
                if let Some(a) = r.area {
                    o["area"] = num(a);
                }
                o
            })
            .collect(),
    )
}

fn open(px: f64, py: f64) -> bool {
    (((px * 7.0 + py * 13.0) % 5.0) + 5.0) % 5.0 != 0.0
}
fn sea_ok(x: f64, z: f64) -> bool {
    ((x / 9000.0).floor() + (z / 7000.0).floor()) % 4.0 != 0.0
}
fn raider_json(r: &sea::Raider) -> Value {
    json!({"id": r.id, "cx": num(r.cx), "cy": num(r.cy), "life": num(r.life), "seed": r.seed,
        "born": {"x": num(r.born.x), "z": num(r.born.z)}, "bornMs": num(r.born_ms), "heading0": num(r.heading0)})
}
fn native(v: &Value) -> sea::Native {
    sea::Native { x: f(&v["x"]), z: f(&v["z"]) }
}

fn omen(v: &Value) -> dlaw::Omen {
    dlaw::Omen { w: f(&v["w"]), s: f(&v["s"]) }
}
fn opt_omen(v: &Value) -> Option<dlaw::Omen> {
    v.is_object().then(|| omen(v)).filter(|_| v.get("w").is_some() && v.get("s").is_some())
}
fn place_json(p: body::Place) -> Value {
    json!({"x": num(p.x), "z": num(p.z), "a": num(p.a), "yw": num(p.yw)})
}
fn place(v: &Value) -> body::Place {
    body::Place { x: f(&v["x"]), z: f(&v["z"]), a: f(&v["a"]), yw: f(&v["yw"]) }
}
fn legs(v: &Value) -> Vec<body::Leg> {
    arr(v).iter().map(body::Leg::from_json).collect()
}

fn keep_from(v: &Value) -> Option<keep::DragonKeep> {
    if !v.is_object() {
        return None;
    }
    let mut k = keep::DragonKeep::fresh();
    k.where_ = s(&v["where"]).into();
    k.flight = v
        .get("flight")
        .filter(|x| x.is_object())
        .map(|x| keep::KeepFlight { kind: s(&x["kind"]).into(), at: f(&x["at"]) });
    Some(k)
}
fn shown_json(x: keep::Shown) -> Value {
    json!({"back": num(x.shape.back), "up": num(x.shape.up), "moving": x.shape.moving, "kind": x.kind, "age": num(x.age)})
}

fn staff_raid_json(r: &sev::StaffRaid) -> Value {
    json!([r.key, num(r.attack_amount), r.cleansed, r.staff["fb"]])
}

fn run(name: &str, a: &[Value]) -> Value {
    let g = |i: usize| a.get(i).cloned().unwrap_or(Value::Null);
    match name {
        // raidLaw
        "raidKeyOk" => json!(law::raid_key_ok(s(&a[0]))),
        "raidDayOfKey" => opt_json(law::raid_day_of_key(s(&a[0])), num),
        "raidLaneOfKey" => json!(law::raid_lane_of_key(s(&a[0]))),
        "raidSideOk" => json!(law::raid_side_ok(s(&a[0]), f(&a[1]), f(&a[2]))),
        "raidSig" => json!(law::raid_sig(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
        "raidLedgerId" => json!(law::raid_ledger_id(s(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]), f(&a[5]))),
        "raidKindOfTuple" => json!(law::raid_kind_of_tuple(s(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "raidSigOk" => json!(law::raid_sig_ok(s(&a[0]))),
        "raidPartyKind" => json!(law::raid_party_kind(f(&a[0]), f(&a[1]))),
        "raidDayRandom" => {
            let mut r = law::RaidDayRandom::new(f(&a[0]), f(&a[1]));
            Value::Array((0..8).map(|_| num(r.draw())).collect())
        }
        "raidsPerDay" => num(law::raids_per_day(f(&a[0]))),
        "raidLaneCount" => num(law::raid_lane_count(f(&a[0]))),
        "raidLaneOfRegion" => json!(law::raid_lane_of_region(f(&a[0]))),
        "raidLaneOpen" => json!(law::raid_lane_open(f(&a[0]))),
        "raidLaneParties" => json!(law::raid_lane_parties(f(&a[0]))),
        "raidLanesBeyond" => json!(law::raid_lanes_beyond()),
        "frontLanes" => json!(front_lanes(f(&a[0]))),
        "raidLaneStands" => json!(law::raid_lane_stands(f(&a[0]), f(&a[1]))),
        "rollRaidTowns" => {
            let (day, lane) = (f(&a[0]), f(&a[3]));
            let mut r = law::RaidDayRandom::new(day, lane);
            let out = law::roll_raid_towns(day, &groups(&a[1]), f(&a[2]), &mut || r.draw(), law::raid_lane_parties(lane));
            Value::Array(
                out.iter()
                    .map(|x| {
                        let mut o = json!({"region": num(x.region), "town": town_json(&x.town), "st": num(x.st), "ty": num(x.ty), "tg": num(x.tg)});
                        if let Some(ar) = x.area {
                            o["area"] = num(ar);
                        }
                        o
                    })
                    .collect(),
            )
        }
        "raidsForDay" => raids_json(&parties::raids_for_day(f(&a[0]), &groups(&a[1]))),
        "raidsForLane" => raids_json(&parties::raids_for_lane(f(&a[0]), f(&a[1]), &groups(&a[2]), b(&a[3]))),
        "raidTownsCanon" => json!(law::raid_towns_canon(&groups(&a[0]))),
        "raidTownsHash" => json!(law::raid_towns_hash(s(&a[0]))),
        "raidTownsShaOk" => json!(law::raid_towns_sha_ok(s(&a[0]))),

        // raidKinds
        "raidKindOf" => {
            let r = &a[0];
            let t = (!r.is_null()).then(|| kinds::RaidTuple {
                key: opt_s(&g(0)["key"]),
                region_index: f(&r["regionIndex"]),
                location_index: f(&r["locationIndex"]),
                start_day: f(&r["startDay"]),
                start_minute: f(&r["startMinute"]),
                attack_amount: f(&r["attackAmount"]),
                ty: f(&r["type"]),
                staff: r.get("staff").is_some_and(b),
            });
            json!(kinds::raid_kind_of(t.as_ref()))
        }
        "raidWavesFor" => num(kinds::raid_waves_for(f(&a[0]))),
        "raidWavePlan" => {
            let p = kinds::raid_wave_plan(f(&a[0]));
            json!({"sizes": p.sizes, "ends": p.ends, "leaderAt": num(p.leader_at)})
        }
        "raidWaveAt" => {
            let (w, left) = kinds::raid_wave_at(&kinds::raid_wave_plan(f(&a[0])), f(&a[1]));
            json!({"wave": num(w), "left": num(left)})
        }
        "raidLeaderOf" => num(kinds::raid_leader_of(f(&a[0]))),
        "raidLeaderName" => json!(kinds::raid_leader_name(f(&a[0]))),
        "raidLeaderNameOf" => json!(kinds::raid_leader_name_of(f(&a[0]))),
        "raidKillsX" => num(kinds::raid_kills_x(a[0].as_str())),
        "wayLength" => num(kinds::way_length(&arr(&a[0]).iter().map(p3).collect::<Vec<_>>())),
        "alongWay" => {
            let pts: Vec<[f64; 3]> = arr(&a[0]).iter().map(p3).collect();
            opt_json(kinds::along_way(&pts, f(&a[1])), |p| json!([num(p[0]), num(p[1]), num(p[2])]))
        }
        "raidKindName" => json!(kinds::raid_kind_name(s(&a[0]))),
        "raidKindAsk" => json!(kinds::raid_kind_ask(s(&a[0]), s(&a[1]))),
        "raidWaveLine" => json!(kinds::raid_wave_line(f(&a[0]), f(&a[1]), s(&a[2]))),
        "raidLeaderLine" => json!(kinds::raid_leader_line(s(&a[0]), s(&a[1]))),
        "raidBearerFellLine" => json!(kinds::raid_bearer_fell_line(s(&a[0]))),
        "raidRefugeeSafeLine" => json!(kinds::raid_refugee_safe_line(f(&a[0]), f(&a[1]))),
        "raidRefugeeLostLine" => json!(kinds::raid_refugee_lost_line()),
        "raidHeldLine" => json!(kinds::raid_held_line(s(&a[0]))),
        "raidObjectiveDetail" => {
            let o = &a[1];
            let field = |k: &str| o.get(k).filter(|v| !v.is_null()).map(f);
            let obj = (!o.is_null()).then(|| kinds::Objective {
                wave: field("wave"),
                of: field("of"),
                fallen: o.get("fallen").is_some_and(b),
                pct: field("pct"),
                safe: field("safe"),
                lost: field("lost"),
            });
            json!(kinds::raid_objective_detail(s(&a[0]), obj.as_ref()))
        }

        // spoils, receipts, claims
        "raidSpoilsGold" => num(spoils::raid_spoils_gold(f(&a[0]), f(&a[1]), b(&a[2]))),
        "staffSpoilsGold" => num(sspoils::staff_spoils_gold(f(&a[0]), f(&a[1]))),
        "dragonSpoilsGold" => num(dspoils::dragon_spoils_gold(f(&a[0]), f(&a[1]), s(&a[2]))),
        "raidSpoilsDay" => json!(spoils::raid_spoils_day(s(&a[0]))),
        "raidSpoilsKept" => json!(spoils::raid_spoils_kept(s(&a[0]))),
        "readRaidReceipt" => receipt::read_raid_receipt(&a[0]).unwrap_or(Value::Null),
        "readDragonReceipt" => dreceipt::read_dragon_receipt(&a[0]).unwrap_or(Value::Null),
        "readStaffReceipt" => sreceipt::read_staff_receipt(&a[0]).unwrap_or(Value::Null),
        "raidClaimVerdict" => json!(claims::raid_claim_verdict(&a[0])),
        "dragonClaimVerdict" => json!(dclaims::dragon_claim_verdict(&a[0])),
        "raidRecordText" => json!(claims::raid_record_text(&a[0])),
        "dragonRecordText" => json!(dclaims::dragon_record_text(&a[0])),
        "raidClaimRecorded" => json!(claims::raid_claim_recorded(f(&a[0]), f(&a[1]))),
        "cidOk" => json!(claims::cid_ok(s(&a[0]))),

        // raidingParties
        "raidClassicGapS" => num(parties::raid_classic_gap_s(f(&a[0]))),
        "raidTypeName" => json!(parties::raid_type_name(f(&a[0]))),
        "raidTypeAdjective" => json!(parties::raid_type_adjective(f(&a[0]))),
        "attackLine" => json!(parties::attack_line(s(&a[0]), s(&a[1]), f(&a[2]))),
        "cleansedLine" => json!(parties::cleansed_line(s(&a[0]), s(&a[1]), f(&a[2]))),
        "withdrawnLine" => json!(parties::withdrawn_line(s(&a[0]), s(&a[1]))),
        "chooseRaider" => {
            let d = f(&a[1]);
            num(parties::choose_raider(f(&a[0]), &mut || d))
        }
        "raidSpawnRange" => {
            let at = &a[0];
            let r = parties::raid_spawn_range(at.get("min").map(f), at.get("max").map(f), at.get("los").map(b));
            json!({"minDistance": num(r.min_distance), "maxDistance": num(r.max_distance), "lineOfSightCheck": r.line_of_sight_check, "open": r.open})
        }
        "defendedLine" => {
            let top: Vec<String> = arr(&a[0]).iter().map(|x| s(x).to_string()).collect();
            json!(parties::defended_line(&top, f(&a[1])))
        }
        "raidRegions" => {
            let regions: Vec<Option<parties::MapRegion>> = arr(&a[1])
                .iter()
                .map(|r| {
                    r.is_object().then(|| parties::MapRegion {
                        map_table: arr(&r["mapTable"])
                            .iter()
                            .map(|row| {
                                row.is_object().then(|| parties::MapRow {
                                    location_type: f(&row["locationType"]),
                                    longitude: f(&row["longitude"]),
                                    latitude: f(&row["latitude"]),
                                })
                            })
                            .collect(),
                        map_names: arr(&r["mapNames"]).iter().map(|n| s(n).to_string()).collect(),
                        base_location_count: b(&a[3]).then(|| r.get("base").map_or(99.0, f)),
                    })
                })
                .collect();
            let picker = a[2].as_array().map(|p| p.iter().map(f).collect::<Vec<_>>());
            let out = parties::raid_regions(f(&a[0]), &|r| regions.get(r).cloned().flatten(), picker.as_deref());
            opt_json(out, |gs| groups_json(&gs))
        }
        "raidLaneGroups" => {
            let places: Vec<parties::WorldPlace> = arr(&a[0])
                .iter()
                .map(|p| parties::WorldPlace {
                    ty: f(&p["type"]),
                    location: f(&p["location"]),
                    region: f(&p["region"]),
                    area: f(&p["area"]),
                    map_id: f(&p["mapId"]),
                    name: s(&p["name"]).into(),
                    px: f(&p["px"]),
                    py: f(&p["py"]),
                })
                .collect();
            groups_json(&parties::raid_lane_groups(&places, f(&a[1]), &|p| p.map_id % 7.0 == 0.0))
        }
        "raidHome" => num(parties::raid_home(opt_f(&a[0]), f(&a[1]))),
        "raidKey" => {
            let r = &a[0];
            json!(parties::raid_key(r["key"].as_str(), f(&r["regionIndex"]), f(&r["locationIndex"]), f(&r["startDay"])))
        }
        "raidActive" => json!(parties::raid_active(b(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "outOfSight" => {
            let pt = |v: &Value| v.is_array().then(|| p3(v));
            json!(parties::out_of_sight(pt(&a[0]), pt(&a[1]), f(&a[2]), f(&a[3]), b(&a[4])))
        }
        "raidHeld" => {
            let r = &a[1];
            let st = parties::HeldState {
                ld: r.get("ld").is_some_and(b),
                leader_fell: r.get("obj").is_some_and(|o| f(&o["leaderFell"]) > f64::NEG_INFINITY),
                wv: r.get("wv").map(f),
                attack_amount: f(&r["attackAmount"]),
                sacked: r.get("sacked").is_some_and(b),
                st_at: r.get("stAt").map(f),
                safe: f(&r["safe"]),
            };
            json!(parties::raid_held(s(&a[0]), &st, f(&a[2])))
        }
        "raidSideOf" => num(parties::raid_side_of(f(&a[0]), f(&a[1]), f(&a[2]))),
        "staffPackGapS" => num(parties::staff_pack_gap_s(f(&a[0]), f(&a[1]))),
        "staffPackWaitS" => num(parties::staff_pack_wait_s(f(&a[0]), f(&a[1]))),
        "staffPackPaceS" => {
            let d = f(&a[0]);
            num(parties::staff_pack_pace_s(&mut || d))
        }
        "staffPackScale" => {
            let (cap, speed) = parties::staff_pack_scale(f(&a[0]));
            json!({"cap": num(cap), "speed": num(speed)})
        }
        "staffBossSpot" => {
            let players: Vec<parties::SpotPlayer> = arr(&a[0])
                .iter()
                .map(|p| parties::SpotPlayer { id: s(&p[0]).into(), feet: p[1].as_array().map(|x| x.iter().map(f).collect()), level: f(&p[2]) })
                .collect();
            json!(parties::staff_boss_spot(&players))
        }
        "staffAttackLine" | "staffBossLine" | "staffEndLine" => {
            let city = parties::staff_city(f(&a[0]), f(&a[1]), false);
            let place = parties::staff_place_name(None, s(&a[2]), s(&a[3]));
            json!(match name {
                "staffAttackLine" => parties::staff_attack_line(city, &place),
                "staffBossLine" => parties::staff_boss_line(city, s(&a[4]), &place),
                _ => parties::staff_end_line(city, b(&a[5]), s(&a[4]), &place),
            })
        }
        "staffBoardLine" => {
            let top: Vec<(String, f64, bool)> = arr(&a[0]).iter().map(|r| (s(&r[0]).into(), f(&r[1]), b(&r[2]))).collect();
            json!(parties::staff_board_line(&top))
        }

        // seaRaiders
        "raiderOf" => {
            let mut sea_fn = sea_ok;
            let sea_opt: Option<&mut dyn FnMut(f64, f64) -> bool> = if b(&a[3]) { Some(&mut sea_fn) } else { None };
            opt_json(sea::raider_of(f(&a[0]), f(&a[1]), f(&a[2]), &mut open, sea_opt), |r| raider_json(&r))
        }
        "raiderAt" => {
            let r = sea::raider_of(f(&a[0]), f(&a[1]), f(&a[2]), &mut open, None).unwrap();
            let p = sea::raider_at(&r, f(&a[3]), &mut sea_ok);
            json!({"x": num(p.x), "z": num(p.z), "heading": num(p.heading)})
        }
        "raidersNear" => {
            let out = sea::raiders_near(f(&a[0]), f(&a[1]), f(&a[2]), &mut open, &mut sea_ok, f(&a[3]));
            Value::Array(
                out.iter()
                    .map(|(r, p)| {
                        let mut o = raider_json(r);
                        o["x"] = num(p.x);
                        o["z"] = num(p.z);
                        o["heading"] = num(p.heading);
                        o
                    })
                    .collect(),
            )
        }
        "chaseStep" => {
            let q = &a[0];
            let c = sea::chase_step(
                native(&q["pos"]),
                native(&q["quarry"]),
                f(&q["dt"]),
                f(&q["scale"]),
                f(&q["contact"]),
                f(&q["now"]),
                f(&q["best"]),
                f(&q["bestAt"]),
                &mut sea_ok,
            );
            json!({"state": c.state, "pos": {"x": num(c.pos.x), "z": num(c.pos.z)}, "left": num(c.left), "best": num(c.best), "bestAt": num(c.best_at)})
        }
        "raiderIdOk" => json!(sea::raider_id_ok(s(&a[0]))),
        "raiderLifeOf" => num(sea::raider_life_of(s(&a[0]))),
        "raiderNearMe" => json!(sea::raider_near_me(s(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "raiderWordOf" => {
            let chases: Vec<(String, sea::Native)> = arr(&a[0]).iter().map(|c| (s(&c[0]).into(), native(&c[1]))).collect();
            let spent: Vec<String> = arr(&a[1]).iter().map(|x| s(x).into()).collect();
            sea::raider_word_of(&chases, &spent)
        }
        "validRaiderWord" => sea::valid_raider_word(&a[0]),
        "nativeOfPixel" => {
            let n = sea::native_of_pixel(f(&a[0]), f(&a[1]));
            json!({"x": num(n.x), "z": num(n.z)})
        }
        "pixelOfNative" => {
            let (x, y) = sea::pixel_of_native(f(&a[0]), f(&a[1]));
            json!({"x": num(x), "y": num(y)})
        }
        "raiderSight" => num(sea::raider_sight(b(&a[0]))),

        // dragonLaw, dragonBody, dragonBrain
        "gateHash" => json!(dlaw::gate_hash(&nums(&a[0]))),
        "isDragonOmen" => json!(dlaw::is_dragon_omen(opt_omen(&a[0]))),
        "dragonRoll" => json!(dlaw::dragon_roll(omen(&a[0]), f(&a[1]))),
        "dragonLookOf" => num(dlaw::dragon_look_of(omen(&a[0]))),
        "dragonTimes" => {
            let t = dlaw::dragon_times(omen(&a[0]));
            json!({"w": num(t.w), "landAt": num(t.land_at), "leaveAt": num(t.leave_at)})
        }
        "dragonCellOf" => {
            let c = dlaw::dragon_cell_of(omen(&a[0]));
            json!({"cx": num(c.cx), "cy": num(c.cy)})
        }
        "dragonSitePick" => json!(dlaw::dragon_site_pick(omen(&a[0]))),
        "dragonToldAt" => json!(dlaw::dragon_told_at(omen(&a[0]), f(&a[1]), f(&a[2]))),
        "dragonSiteOk" => json!(dlaw::dragon_site_ok(omen(&a[0]), f(&a[1]), f(&a[2]))),
        "dragonPlaceOf" => num(dlaw::dragon_place_of(f(&a[0]), f(&a[1]))),
        "dragonQuietAt" => num(dlaw::dragon_quiet_at(f(&a[0]))),
        "dragonAskEnd" => num(dlaw::dragon_ask_end(f(&a[0]))),
        "dragonWatchAt" => num(dlaw::dragon_watch_at(f(&a[0]))),
        "dragonWatchesAbout" => json!(dlaw::dragon_watches_about(f(&a[0]))),
        "dragonSiteKey" => json!(dlaw::dragon_site_key(f(&a[0]), f(&a[1]))),
        "roostLeg" => body::roost_leg(omen(&a[0])).to_json(),
        "lineLeg" => body::line_leg(f(&a[0]), f(&a[1]), p3(&a[2]), p3(&a[3]), f(&a[4]), f(&a[5])).to_json(),
        "orbitLeg" => {
            let n = nums(&Value::Array(a.to_vec()));
            body::orbit_leg(n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7], n[8]).to_json()
        }
        "dragonLegAt" => place_json(body::dragon_leg_at(&body::Leg::from_json(&a[0]), f(&a[1]))),
        "planAt" => opt_json(body::plan_at(&legs(&a[0]), f(&a[1])), place_json),
        "legOf" => {
            let ls = legs(&a[0]);
            let l = body::leg_of(&ls, f(&a[1]));
            json!(l.map(|l| ls.iter().position(|x| std::ptr::eq(x, l)).unwrap()))
        }
        "planEnd" => num(body::plan_end(&legs(&a[0]))),
        "orbitFrom" => body::orbit_from(place(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]), f(&a[5])).to_json(),
        "fallLeg" => body::fall_leg(place(&a[0]), f(&a[1])).to_json(),
        "climbLeg" => body::climb_leg(place(&a[0]), f(&a[1]), f(&a[2])).to_json(),
        "dragonBlows" => Value::Array(
            brain::DRAGON_BLOWS
                .iter()
                .map(|x| json!({"id": x.id, "key": x.key, "wu": x.wu, "p": x.p, "el": x.el, "air": x.air, "ph": x.ph, "w": x.w}))
                .collect(),
        ),
        "dragonBrainNumbers" => json!([
            brain::DRAGON_STATE_SEND_MS, brain::DRAGON_ENGAGE_R, brain::DRAGON_ADMIT_R, brain::DRAGON_FAN_R,
            brain::DRAGON_BLOWS_KEPT, brain::BLOW_KEEP_MS, brain::DRAGON_MODE_AIR, brain::DRAGON_MODE_GROUND,
            body::DRAGON_BODY_R, body::DRAGON_BODY_H, dlaw::DRAGON_LAND_SPAN_MS, dlaw::DRAGON_CLIMB_MS,
            dlaw::DRAGON_REMAINS_MS, dlaw::DRAGON_NATIVE_PER_M, dlaw::DRAGON_BRAIN_V, dlaw::DRAGON_CELL_PX, dlaw::DRAGON_PLACES
        ]),

        // the keep's wire and the link
        "dragonNameOnWire" => json!(keep_wire::dragon_name_on_wire(&a[0])),
        "dragonKeepRecordKey" => json!(keep_wire::dragon_keep_record_key(Some(&a[0]).filter(|r| !r.is_null()))),
        "dragonKeepWireRecord" => {
            let sh = &a[0];
            let shown = sh.is_object().then(|| keep_wire::Shown {
                spot: nums(&sh["spot"]),
                yaw: f(&sh["yaw"]),
                kind: opt_s(&sh["kind"]),
                age: f(&sh["age"]),
                look: f(&sh["look"]),
                name: s(&sh["name"]).into(),
            });
            let rec = keep_wire::dragon_keep_wire_record(shown.as_ref(), &|p| [p[0] + 100.0, p[1], p[2] - 100.0]);
            rec.unwrap_or(Value::Null)
        }
        "validDragonKeepRecord" => keep_wire::valid_dragon_keep_record(&a[0]).unwrap_or(Value::Null),
        "foldDragonSeq" => {
            let (t0, step) = (f(&a[1]), f(&a[2]));
            // each word comes with its place in the whole list, which sets its clock
            let mut st = link::dragon_state_empty();
            let mut out = Vec::new();
            for iw in arr(&a[0]) {
                let (i, w) = (f(&iw[0]), &iw[1]);
                st = link::fold_dragon(&st, w, t0 + i * step);
                out.push(st.clone());
            }
            Value::Array(out)
        }
        "dragonLinkSeq" => {
            let site = &a[1];
            let mine = link::MySite { w: f(&site["w"]), sx: f(&site["sx"]), sz: f(&site["sz"]) };
            let now = f(&a[2]);
            let mut ln = link::DragonLink::new();
            let mut steps = Vec::new();
            for w in arr(&a[0]) {
                let ev = ln.word(&w, Some(mine), now);
                let (said, got) = match ev {
                    Some(link::LinkEvent::Say(m)) => (vec![m], vec![]),
                    Some(link::LinkEvent::Receipt(r)) => (vec![], vec![r]),
                    None => (vec![], vec![]),
                };
                steps.push(json!([ln.state(), ln.served(), said, got]));
            }
            steps.push(json!([ln.receipt(490000.0, 1234.0), ln.receipt(490000.0, -1.0), ln.receipt(1.0, -1.0)]));
            ln.leave();
            let said = usize::from(ln.word(&json!({"k": "no", "m": "far"}), Some(mine), now).is_some());
            steps.push(json!([ln.state(), ln.served(), said]));
            Value::Array(steps)
        }
        "sameDragonSite" => {
            let m = &a[0];
            json!(link::same_dragon_site(m.is_object().then(|| (f(&m["sx"]), f(&m["sz"]))), &a[1]))
        }

        // the keep, the mount, the site
        "normalizeDragonName" => json!(keep::normalize_dragon_name(a[0].as_str())),
        "dragonKeepRestored" => keep::DragonKeep::restored(&a[0], &|it| {
            let mut v = it.clone();
            v["fixed"] = json!(1);
            v
        })
        .to_json(),
        "dragonKeepSaved" => keep::DragonKeep::restored(&a[0], &|it| {
            let mut v = it.clone();
            v["fixed"] = json!(1);
            v
        })
        .saved(),
        "keepOps" => {
            let mut k = keep::DragonKeep::restored(
                &json!({"where": "waiting", "nx": 1, "nz": 2, "yaw": 3, "name": "Red", "bags": [{"a": 1}], "last": false}),
                &|it| it.clone(),
            );
            let mut out = Vec::new();
            for op in arr(&a[0]) {
                let n = |i: usize| f(&op[i]);
                k = match s(&op[0]) {
                    "ridden" => k.ridden(),
                    "left" => k.left(n(1), n(2), n(3)),
                    "called" => k.called(n(1), n(2), n(3), n(4)),
                    "sentAway" => k.sent_away(n(1)),
                    _ => k.not_last(),
                };
                out.push(k.to_json());
            }
            Value::Array(out)
        }
        "keepFlightAt" => opt_json(keep::keep_flight_at(s(&a[0]), f(&a[1])), |x| {
            json!({"back": num(x.back), "up": num(x.up), "moving": x.moving})
        }),
        "keepShownAt" => opt_json(keep::keep_shown_at(keep_from(&a[0]).as_ref(), f(&a[1])), shown_json),
        "keepComing" => json!(keep::keep_coming(keep_from(&a[0]).as_ref(), f(&a[1]))),
        "dragonKeepName" => json!(keep::dragon_keep_name(a[0].as_str())),
        "dragonKeepText" => json!(keep::dragon_keep_text(s(&a[0]), s(&a[1]))),
        "dragonCareText" => json!(keep::dragon_care_text(s(&a[0]), f(&a[1]))),
        "dragonKeepRow" => json!(keep::dragon_keep_row(s(&a[0]))),
        "dragonKeepCard" => json!(keep::dragon_keep_card(s(&a[0]), opt_f(&a[1]), b(&a[2]))),
        "dragonCardWords" => {
            let m = &a[0];
            let model = m.is_object().then(|| keep::CardModel {
                where_: s(&m["where"]).into(),
                coming: m.get("coming").is_some_and(b),
                far: m.get("far").map(f),
            });
            opt_json(keep::dragon_card_words(model.as_ref()), |(st, tone, line)| json!({"state": st, "tone": tone, "line": line}))
        }
        "dragonCallRefusal" => {
            let st = &a[1];
            let cs = keep::CallState {
                outdoors: b(&st["outdoors"]),
                aboard: b(&st["aboard"]),
                riding: b(&st["riding"]),
                near: b(&st["near"]),
            };
            json!(keep::dragon_call_refusal(a[0].as_str(), cs))
        }
        "isDragonMount" => json!(mount::is_dragon_mount(&a[0])),
        "dragonSeedOf" => num(mount::dragon_seed_of(&a[0])),
        "dragonLookOfItem" => num(mount::dragon_look_of_item(&a[0])),
        "dragonMountWellFormed" => json!(mount::dragon_mount_well_formed(&a[0])),
        "dragonMountOf" => {
            let list = arr(&a[0]);
            json!(mount::dragon_mount_of(&list).map(|m| list.iter().position(|x| std::ptr::eq(x, m)).unwrap()))
        }
        "hasDragon" => json!(mount::has_dragon(&arr(&a[0]))),
        "newDragonMount" => mount::new_dragon_mount(s(&a[0]), f(&a[1])),
        "dragonMountRow" => mount::dragon_mount_row(),
        "dragonIdOk" => json!(mount::dragon_id_ok(s(&a[0]))),
        "dragonSiteOf" => {
            let list = |v: &Value| v.as_array().map(|l| l.iter().map(|x| (f(&x[0]), s(&x[1]).to_string())).collect::<Vec<_>>());
            let (bay, th) = (list(&a[1]), list(&a[2]));
            match site::dragon_site_of(omen(&a[0]), &mut || bay.clone(), &mut |_, _, _| th.clone()) {
                site::SiteAnswer::Site(x) => json!({"w": num(x.w), "px": num(x.px), "py": num(x.py), "sx": num(x.sx), "sz": num(x.sz), "near": x.near}),
                site::SiteAnswer::NotYet => Value::Null,
                site::SiteAnswer::NoGround => json!(false),
            }
        }
        "dragonSpoilsDay" => json!(dspoils::dragon_spoils_day(f(&a[0]), opt_f(&a[1]))),

        // words, flight, journey, the staff ride
        "dragonName" => json!(words::dragon_name(b(&a[0]))),
        "dragonSpoilsGranted" => json!(words::dragon_spoils_granted(b(&a[0]))),
        "dragonCircles" => json!(words::dragon_circles(s(&a[0]), b(&a[1]))),
        "dragonTitle" => json!(words::dragon_title()),
        "dragonWords" => json!(words::dragon_words(s(&a[0]), s(&a[1]))),
        "dragonBlowName" => json!(words::dragon_blow_name(s(&a[0]))),
        "dragonBarAloft" => json!(words::DRAGON_BAR_ALOFT),
        "dragonBarGrounded" => json!(words::dragon_bar_grounded(s(&a[0]))),
        "dragonBarClimbs" => json!(words::dragon_bar_climbs(s(&a[0]))),
        "dragonBarFighters" => json!(words::dragon_bar_fighters(f(&a[0]))),
        "dragonNoText" => json!(words::dragon_no_text(s(&a[0]))),
        "dragonSpoilsRecovered" => json!(words::DRAGON_SPOILS_RECOVERED),
        "dragonSpoilsKept" => json!(words::dragon_spoils_kept(s(&a[0]))),
        "dragonClaimRecorded" => json!(words::dragon_claim_recorded(f(&a[0]))),
        "dragonClaimGuest" => json!(words::DRAGON_CLAIM_GUEST),
        "dragonClaimTamed" => json!(words::dragon_claim_tamed()),
        "dragonClaimBound" => json!(words::DRAGON_CLAIM_BOUND),
        "dragonFlightSeq" => {
            let mut fl = flight::DragonFlight::new();
            let out: Vec<Value> = arr(&a[0])
                .iter()
                .map(|step| {
                    let r = match s(&step[0]) {
                        "lift" => json!(fl.lift()),
                        "land" => json!(fl.land()),
                        _ => {
                            let st = &step[1];
                            let input = flight::FlightInput {
                                mounted: b(&st["mounted"]),
                                outdoors: st.get("outdoors").and_then(Value::as_bool),
                                jump: b(&st["jump"]),
                                grounded: b(&st["grounded"]),
                                winded: b(&st["winded"]),
                            };
                            json!(fl.step(f(&st["dt"]), input))
                        }
                    };
                    json!([r, fl.aloft(), fl.fly_mult(), fl.sink()])
                })
                .collect();
            Value::Array(out)
        }
        "dragonFlightPlan" => {
            let pt = |v: &Value| v.is_object().then(|| (f(&v["x"]), f(&v["y"])));
            opt_json(journey::dragon_flight_plan(pt(&a[0]), pt(&a[1])), |p| {
                json!({"pixels": p.pixels.iter().map(|(x, y)| json!({"x": num(*x), "y": num(*y)})).collect::<Vec<_>>(), "cost": num(p.cost), "kinds": p.kinds})
            })
        }
        "flownLeg" => json!(journey::flown_leg(a[0].as_str())),
        "cruiseHold" => num(journey::cruise_hold(f(&a[0]))),
        "mayRideDragon" => json!(sd::may_ride_dragon(&a[0])),
        "relaySupportsDragonRide" => json!(sd::relay_supports_dragon_ride(s(&a[0]))),
        "relaySupportsStaffEvents" => json!(slaw::relay_supports_staff_events(s(&a[0]))),
        "dragonRideSeq" => {
            let mut r = sd::DragonRide::new();
            let out: Vec<Value> = arr(&a[0])
                .iter()
                .map(|o| {
                    let n = |i: usize| f(&o[i]);
                    match s(&o[0]) {
                        "pose" => opt_json(r.pose_ride(o[1].as_str()), num),
                        "note" => {
                            r.note_relay(s(&o[1]));
                            Value::Null
                        }
                        "mount" => {
                            r.mount(b(&o[1]), n(2));
                            Value::Null
                        }
                        "fire" => json!(r.fire(n(1))),
                        "firing" => json!(r.firing(n(1))),
                        "cast" => {
                            let (c, rt, el) = r.wire_cast(n(1), n(2), n(3));
                            json!([num(c), num(rt), num(el)])
                        }
                        "look" => num(r.look()),
                        "setLook" => {
                            r.set_look(n(1));
                            Value::Null
                        }
                        "fly" => num(r.fly_mult()),
                        "land" => json!(r.land()),
                        _ => Value::Null,
                    }
                })
                .collect();
            json!([out, r.riding()])
        }
        "dragonBolt" => sd::dragon_bolt(),
        "dragonAimDistance" => {
            let bodies: Vec<sd::AimBody> = arr(&a[2])
                .iter()
                .map(|x| sd::AimBody { feet: x.get("feet").and_then(Value::as_array).map(|p| p.iter().map(f).collect()), height: x.get("height").map(f) })
                .collect();
            num(sd::dragon_aim_distance(p3(&a[0]), p3(&a[1]), &bodies))
        }
        "dragonVolley" => {
            let v = sd::dragon_volley(p3(&a[0]), p3(&a[1]), f(&a[2]));
            Value::Array(v.iter().map(|(p, d)| json!({"pos": p.map(num), "dir": d.map(num)})).collect())
        }
        "parseDragonCommand" => {
            let t = if a[0].is_null() { "" } else { s(&a[0]) };
            sd::parse_dragon_command(t).unwrap_or(Value::Null)
        }

        // staff events
        "staffEventFault" => json!(slaw::staff_event_fault(&a[0])),
        "validStaffEvent" => slaw::valid_staff_event(&a[0]).unwrap_or(Value::Null),
        "staffEventIdOk" => json!(slaw::staff_event_id_ok(s(&a[0]))),
        "staffEventKeyOk" => json!(slaw::staff_event_key_ok(s(&a[0]))),
        "staffEventIdOf" => json!(slaw::staff_event_id_of(s(&a[0]))),
        "staffEventKey" => json!(slaw::staff_event_key(s(&a[0]))),
        "staffEventKindOk" => json!(slaw::staff_event_kind_ok(Some(&a[0]))),
        "staffEventLapsed" => json!(slaw::staff_event_lapsed(f(&a[0]), f(&a[1]))),
        "staffTownPixelOk" => json!(slaw::staff_town_pixel_ok(Some(&a[0]), Some(&a[1]), f(&a[2]), Some(&a[3]))),
        "validStaffEventIn" => slaw::valid_staff_event_in(&a[0]).unwrap_or(Value::Null),
        "validStaffBoard" => slaw::valid_staff_board(Some(&a[0])).unwrap_or(Value::Null),
        "validStaffEventOut" => slaw::valid_staff_event_out(&a[0]).unwrap_or(Value::Null),
        "staffSpoilsDay" => json!(sspoils::staff_spoils_day(s(&a[0]))),
        "staffClaims" => json!(sspoils::staff_claims(&a[0])),
        "staffSpoilsGranted" => json!(sspoils::STAFF_SPOILS_GRANTED),
        "staffBookSeq" => {
            let mut book = sev::StaffBook::new();
            let id_of = |v: &Value| s(v).to_string();
            let out: Vec<Value> = arr(&a[0])
                .iter()
                .map(|o| {
                    let find = |book: &sev::StaffBook, id: &str| {
                        book.raids().into_iter().chain(book.raids_ended()).find(|r| r.staff["id"] == id).cloned()
                            .or_else(|| book.raid_of_key(&format!("s.{id}")).cloned())
                    };
                    match s(&o[0]) {
                        "book" => json!(book.book(&o[1])),
                        "raids" => Value::Array(book.raids().iter().map(|r| staff_raid_json(r)).collect()),
                        "ended" => Value::Array(book.raids_ended().iter().map(|r| json!(r.key)).collect()),
                        "ledger" => {
                            let l = &o[1];
                            let led = sev::StaffLedger { n: f(&l["n"]), bd: b(&l["bd"]), bu: b(&l["bu"]), bk: b(&l["bk"]), fc: f(&l["fc"]) };
                            json!(book.ledger_word(&id_of(&l["id"]), led))
                        }
                        "ledgerOf" => opt_json(book.ledger_of(s(&o[1])), |l| {
                            json!({"n": num(l.n), "bd": u8::from(l.bd), "bu": u8::from(l.bu), "bk": u8::from(l.bk), "fc": num(l.fc)})
                        }),
                        "wanted" => num(book.boss_wanted(&find(&book, s(&o[1])).unwrap())),
                        "room" => json!(book.room(&find(&book, s(&o[1])).unwrap(), f(&o[2]), f(&o[3]))),
                        "bound" => opt_json(book.boss_bound(s(&o[1]), f(&o[2])), num),
                        "here" => {
                            let t = &o[1];
                            let town = t.is_object().then(|| sev::TownHere { region_index: f(&t["regionIndex"]), location_index: f(&t["locationIndex"]) });
                            let px = o[2].is_object().then(|| (f(&o[2]["x"]), f(&o[2]["y"])));
                            json!(book.raid_here(town, px, b(&o[3])).map(|r| r.key.clone()))
                        }
                        "byHand" => json!(sev::staff_boss_by_hand(&find(&book, s(&o[1])).unwrap())),
                        "say" => num(book.boss_to_say(s(&o[1]))),
                        "lost" => num(book.boss_lost(s(&o[1]), b(&o[2]), f(&o[3]))),
                        "ofKey" => json!(book.raid_of_key(s(&o[1])).map(|r| r.key.clone())),
                        "end" => json!(book.end(s(&o[1]))),
                        "raider" => {
                            let d = f(&o[2]);
                            num(sev::staff_raider(&find(&book, s(&o[1])).unwrap(), &mut || d))
                        }
                        _ => Value::Null,
                    }
                })
                .collect();
            Value::Array(out)
        }
        _ => panic!("no rule for case {name}"),
    }
}

#[test]
fn raidstaff_matches_js() {
    check("raidstaff.json", MIN_CASES, run);
}
