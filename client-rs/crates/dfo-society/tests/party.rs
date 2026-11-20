//! The party group against the JS: every case in conformance/fixtures/society_party.
//! Run `node conformance/society_party.fixture.mjs` in client-rs first (the fixtures are written by the JS, not kept in
//! git).

use dfo_society::party_rest_law::*;
use dfo_society::party_travel_law::*;
use dfo_society::party_walk::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn must(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society_party").join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|_| panic!("{name} missing: run `node conformance/society_party.fixture.mjs` in client-rs first"));
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number: JSON's, or the name of one JSON cannot carry.
fn n(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        Value::String(s) if s == "-Infinity" => f64::NEG_INFINITY,
        Value::String(s) if s == "-0" => -0.0,
        Value::Null => f64::NAN,
        v => v.as_f64().unwrap_or_else(|| panic!("not a number: {v}")),
    }
}

fn on(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(n(v))
    }
}

/// Two JSON values equal as the JS sees them: numbers by value, objects by keys (a missing key and a null alike when
/// `loose`).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            let keys: std::collections::BTreeSet<&String> = x.keys().chain(y.keys()).collect();
            keys.into_iter().all(|k| same(x.get(k).unwrap_or(&Value::Null), y.get(k).unwrap_or(&Value::Null)))
        }
        _ => a == b,
    }
}

fn check(got: Value, want: &Value, ctx: &Value) {
    assert!(same(&got, want), "\n got {got}\nwant {want}\n  in {ctx}");
}

fn member(v: &Value) -> Option<Member> {
    if v.is_null() {
        None
    } else {
        Some(serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("member {v}: {e}")))
    }
}

fn members(v: &Value) -> Vec<Member> {
    v.as_array().unwrap().iter().filter_map(member).collect()
}

fn pose(v: &Value) -> Option<PartyPose> {
    if v.is_null() {
        None
    } else {
        Some(serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("pose {v}: {e}")))
    }
}

fn party(v: &Value) -> Option<Party> {
    if v.is_null() {
        None
    } else {
        Some(serde_json::from_value(v.clone()).unwrap())
    }
}

const NOW: f64 = 5_000_000.0;

// ─── REST LAW ─────────────────────────────────────────────────────────────────────────────────────────────────────────

fn verdict_json(v: &Option<CampVerdict>) -> Value {
    match v {
        None => Value::Null,
        Some(CampVerdict::Roll) => json!({ "act": "roll" }),
        Some(CampVerdict::Enemy { acct, name }) => json!({ "act": "enemy", "acct": acct, "name": name }),
        Some(CampVerdict::Wait { acct, name }) => json!({ "act": "wait", "acct": acct, "name": name }),
        Some(CampVerdict::Night { acct, name, kind }) => json!({ "act": "night", "acct": acct, "name": name, "kind": kind }),
    }
}

#[test]
fn rest_law() {
    let j = must("rest_law.json");
    for c in j["stamp"].as_array().unwrap() {
        let v = if c["v"].is_null() { None } else { Some(n(&c["v"])) };
        assert_eq!(stamp_of(v, n(&c["now"]), n(&c["slack"])).to_bits(), n(&c["out"]).to_bits(), "{c}");
    }
    for c in j["present"].as_array().unwrap() {
        assert_eq!(member_present(member(&c["m"]).as_ref()), c["out"].as_bool().unwrap(), "{c}");
    }
    for c in j["mirror"].as_array().unwrap() {
        assert_eq!(mirror_key(member(&c["m"]).as_ref()).as_deref(), c["out"].as_str(), "{c}");
    }
    for c in j["alone"].as_array().unwrap() {
        let m = member(&c["m"]);
        assert_eq!(rests_alone(m.as_ref()), c["alone"].as_bool().unwrap(), "{c}");
        assert_eq!(rests_apart(m.as_ref(), c["together"].as_bool().unwrap()), c["apart"].as_bool().unwrap(), "{c}");
    }
    for c in j["latest"].as_array().unwrap() {
        let ms = members(&c["members"]);
        let mine = c["mineSet"].as_bool().unwrap().then(|| n(&c["mine"]));
        let got = if c["key"] == "voteAt" {
            latest_stamp(&ms, |p| p.vote_at, mine, NOW)
        } else {
            latest_stamp(&ms, |p| p.rest_started_at, mine, NOW)
        };
        assert_eq!(got, n(&c["out"]), "{c}");
    }
    for c in j["cooldown"].as_array().unwrap() {
        let ms = members(&c["members"]);
        assert_eq!(cooldown_stamp(&ms, Some(n(&c["mine"])), NOW), n(&c["out"]), "{c}");
    }
    for c in j["votes"].as_array().unwrap() {
        let p = pose(&c["p"]);
        let got = vote_stands(p.as_ref(), NOW, Some(n(&c["last"])), n(&c["timeout"]));
        assert_eq!(got, c["out"].as_bool().unwrap(), "{c}");
    }
    for c in j["together"].as_array().unwrap() {
        let got = party_rests_together(c["mineOn"].as_bool().unwrap(), party(&c["party"]).as_ref(), c["iLead"].as_bool().unwrap());
        assert_eq!(got, c["out"].as_bool().unwrap(), "{c}");
    }
    for run in j["cancels"].as_array().unwrap() {
        let mut seen = CancelSeen::new();
        for pair in run["snap"].as_array().unwrap() {
            seen.insert(pair[0].as_str().unwrap().to_string(), on(&pair[1]));
        }
        let me = run["me"].as_str().unwrap();
        for s in run["steps"].as_array().unwrap() {
            let ms = members(&s["members"]);
            let got = cancel_request_for(&ms, me, &mut seen).map(|m| m.acct.clone());
            assert_eq!(got.as_deref(), s["out"].as_str(), "{s}");
        }
    }
    for c in j["nightMoved"].as_array().unwrap() {
        let night = c["night"].as_bool().unwrap();
        let got = night_moved(n(&c["high"]), n(&c["at"]), NOW, |_| night, n(&c["fresh"]));
        assert_eq!(got, c["out"].as_bool().unwrap(), "{c}");
    }
    for run in j["watches"].as_array().unwrap() {
        let mut w = NightWatch::new(n(&run["freshMs"]), n(&run["gapMs"]));
        for s in run["steps"].as_array().unwrap() {
            match s["op"].as_str().unwrap() {
                "moved" => {
                    let (night, due) = (s["night"].as_bool().unwrap(), s["due"].as_bool().unwrap());
                    let got = w.moved(s["acct"].as_str().unwrap(), s["posed"].as_bool().unwrap(), n(&s["at"]), n(&s["now"]), |_| night, || due);
                    assert_eq!(got, s["out"].as_bool().unwrap(), "{s}");
                }
                "keep" => {
                    let keep: Vec<Member> = s["keep"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|a| Member { acct: a.as_str().unwrap().into(), ..Default::default() })
                        .collect();
                    w.keep(&keep);
                }
                "clear" => w.clear(),
                _ => assert_eq!(w.high_of(s["acct"].as_str().unwrap()), on(&s["out"]), "{s}"),
            }
        }
    }
    for c in j["carried"].as_array().unwrap() {
        let q = &c["q"];
        let b = |k: &str| q[k].as_bool().unwrap();
        let got = carried_night_action(CarriedNight {
            with_party: b("withParty"),
            rester_alone: b("resterAlone"),
            exempt: b("exempt"),
            dead: b("dead"),
            near: b("near"),
            here: b("here"),
            busy: || b("busy"),
            town: || b("town"),
        });
        assert_eq!(got.map(|a| a.as_str()), c["out"].as_str(), "{c}");
    }
    for c in j["kinds"].as_array().unwrap() {
        assert_eq!(carried_rest_kind(c["own"].as_str(), c["theirs"].as_str()), c["out"].as_str(), "{c}");
    }
    let kind_of = |t: f64| match t % 3.0 {
        r if r == 0.0 => Some("bed".to_string()),
        r if r == 1.0 => Some("camp".to_string()),
        _ => None,
    };
    let camp_of = |t: f64| Some(if t % 2.0 == 0.0 { "open" } else { "done" }.to_string());
    for run in j["camps"].as_array().unwrap() {
        let mut w = CampWatch::new(kind_of, camp_of, n(&run["waitMs"]), n(&run["freshMs"]));
        let me = run["me"].as_str().unwrap();
        for s in run["steps"].as_array().unwrap() {
            match s["op"].as_str().unwrap() {
                "open" => w.open(&members(&s["members"]), n(&s["now"])),
                "close" => w.close(),
                _ => {
                    let camp: Vec<&str> = s["camp"].as_array().unwrap().iter().map(|a| a.as_str().unwrap()).collect();
                    let v = w.verdict(me, &members(&s["members"]), |m| camp.contains(&m.acct.as_str()), n(&s["now"]));
                    check(verdict_json(&v), &s["out"], s);
                }
            }
        }
        assert_eq!(w.is_open(), run["open"].as_bool().unwrap());
    }
    for c in j["clear"].as_array().unwrap() {
        let feet: Vec<Option<[f64; 3]>> =
            c["feet"].as_array().unwrap().iter().map(|f| f.as_array().map(|a| [n(&a[0]), n(&a[1]), n(&a[2])])).collect();
        let (x, z, min) = (n(&c["x"]), n(&c["z"]), n(&c["min"]));
        assert_eq!(camp_clear(x, z, &feet, min), c["out"].as_bool().unwrap(), "{c}");
        let env = c["envHit"].as_bool().unwrap();
        let got: Vec<bool> = camp_passes(&feet).iter().map(|p| p.overlap(env, x, z, &feet, min)).collect();
        assert_eq!(json!(got), c["passes"], "{c}");
    }
    assert_eq!(j["path"].as_str().unwrap(), PEER_SPRITES_PATH);
    assert_eq!(json!([rest_alone_text(true), rest_alone_text(false)]), j["aloneText"]);
    assert_eq!(j["apartText"].as_str().unwrap(), REST_APART_TEXT);
}

// ─── TRAVEL LAW ───────────────────────────────────────────────────────────────────────────────────────────────────────

fn opts_json(o: &TripOptions) -> Value {
    json!({ "speedCautious": o.speed_cautious, "sleepModeInn": o.sleep_mode_inn, "travelShip": o.travel_ship })
}

fn round_json(r: &Option<TripRound>) -> Value {
    match r {
        None => Value::Null,
        Some(r) => json!({ "x": r.x, "y": r.y, "o": r.o, "at": r.at, "go": r.go }),
    }
}

fn tally_json(t: &TripTally) -> Value {
    json!({ "ready": t.ready, "declined": t.declined, "waiting": t.waiting })
}

struct Probe(f64);

impl BesideProbe for Probe {
    fn clear(&mut self, _from: [f64; 3], dir: [f64; 3], dist: f64) -> bool {
        ((dir[0] * 10.0).floor() + (dir[2] * 10.0).floor() + self.0 + dist.floor()) % 3.0 != 0.0
    }
    fn floor(&mut self, pos: [f64; 3]) -> Option<[f64; 3]> {
        let k = (pos[0] * 4.0).floor() + (pos[2] * 4.0).floor() + self.0;
        if k % 7.0 == 0.0 {
            None
        } else {
            Some([pos[0], pos[1] + (k % 5.0) * 0.4 - 0.6, pos[2]])
        }
    }
}

#[test]
fn travel_law() {
    let j = must("travel_law.json");
    for c in j["bits"].as_array().unwrap() {
        let o = &c["o"];
        let opts = TripOptions {
            speed_cautious: o["speedCautious"].as_bool().unwrap(),
            sleep_mode_inn: o["sleepModeInn"].as_bool().unwrap(),
            travel_ship: o["travelShip"].as_bool().unwrap(),
            player_controlled: false,
        };
        assert_eq!(trip_bits(&opts) as f64, n(&c["out"]));
    }
    for c in j["optsOf"].as_array().unwrap() {
        check(opts_json(&trip_options_of(on(&c["b"]))), &c["out"], c);
    }
    for c in j["rounds"].as_array().unwrap() {
        check(round_json(&trip_round_of(pose(&c["p"]).as_ref(), NOW, n(&c["timeout"]))), &c["out"], c);
    }
    for c in j["answers"].as_array().unwrap() {
        let got = match trip_answer_of(pose(&c["p"]).as_ref(), n(&c["at"])) {
            TripAnswer::Ready => "ready",
            TripAnswer::Declined => "declined",
            TripAnswer::Waiting => "waiting",
        };
        assert_eq!(got, c["out"].as_str().unwrap(), "{c}");
    }
    for c in j["tallies"].as_array().unwrap() {
        let t = trip_tally(&members(&c["gathered"]), n(&c["at"]));
        check(tally_json(&t), &c["out"], c);
        assert_eq!(trip_sets_out(&t), c["sets"].as_bool().unwrap());
        assert_eq!(trip_count_text(&t), c["count"].as_str().unwrap());
    }
    for c in j["trips"].as_array().unwrap() {
        let here = c["here"].as_object().map(|h| (n(&h["x"]), n(&h["y"])));
        let got = leader_trip_of(party(&c["party"]).as_ref(), c["me"].as_str(), member(&c["leader"]).as_ref(), c["outdoors"].as_bool().unwrap(), here);
        let got = match got {
            Err(r) => json!({ "refuse": r }),
            Ok(t) => json!({ "x": t.x, "y": t.y, "inside": t.inside, "loc": t.loc, "name": t.name, "acct": t.acct }),
        };
        check(got, &c["out"], c);
    }
    for c in j["beside"].as_array().unwrap() {
        let got = beside_target_of(pose(&c["p"]).as_ref(), n(&c["x"]), n(&c["y"])).map(|f| json!({ "x": f[0], "y": f[1], "z": f[2] }));
        check(got.unwrap_or(Value::Null), &c["out"], c);
    }
    for c in j["journeyed"].as_array().unwrap() {
        let pair = |v: &Value| v.as_object().map(|o| (n(&o["px"]), n(&o["py"])));
        assert_eq!(leader_journeyed(pair(&c["was"]), pair(&c["now"])), c["out"].as_bool().unwrap(), "{c}");
    }
    for c in j["landings"].as_array().unwrap() {
        let at = [n(&c["at"][0]), n(&c["at"][1]), n(&c["at"][2])];
        let got = beside_landing_of(at, &mut Probe(n(&c["c"])), n(&c["first"]), &BESIDE_OFFSETS);
        let got = got.map(|l| json!({ "pos": l.pos, "yaw": l.yaw.map(|y| if y == 0.0 && y.is_sign_negative() { json!("-0") } else { json!(y) }) }));
        let want = &c["out"];
        match (&got, want) {
            (Some(g), Value::Object(w)) => {
                assert!(same(&g["pos"], &w["pos"]), "{c}");
                let (gy, wy) = (&g["yaw"], &w["yaw"]);
                assert!(gy.is_null() == wy.is_null(), "{c}");
                if let (Some(a), Some(b)) = (gy.as_f64(), wy.as_f64()) {
                    assert_eq!(a.to_bits(), b.to_bits(), "{c}");
                }
            }
            (None, Value::Null) => {}
            _ => panic!("got {got:?} want {want} in {c}"),
        }
    }
    for c in j["fares"].as_array().unwrap() {
        let comp = &c["computed"];
        let cost = (!comp.is_null()).then(|| Cost { total_cost: on(&comp["totalCost"]), pieces_cost: on(&comp["piecesCost"]) });
        let got = fare_text(cost.as_ref().map(|c| c as &dyn FareCost), c["afford"].as_bool().unwrap(), c["short"].as_bool().unwrap());
        assert_eq!(got, c["out"].as_str().unwrap(), "{c}");
    }
    for c in j["offers"].as_array().unwrap() {
        let t = &c["trip"];
        let trip = LeaderTrip {
            x: None,
            y: None,
            inside: match t["inside"].as_str() {
                Some("dungeon") => Some("dungeon"),
                Some("building") => Some("building"),
                _ => None,
            },
            loc: t["loc"].as_str().unwrap().into(),
            name: t["name"].as_str().unwrap().into(),
            acct: String::new(),
        };
        let (dest, fare, unwell) = (c["dest"].as_str(), c["fare"].as_str().unwrap(), c["unwell"].as_bool().unwrap());
        assert_eq!(json!(leader_offer_rows(&trip, dest, fare, unwell)), c["rows"], "{c}");
        assert_eq!(json!(trip_ask_rows(c["leaderName"].as_str(), dest, fare, unwell)), c["ask"], "{c}");
    }
    check(json!(BESIDE_OFFSETS), &j["offsets"], &Value::Null);
    let t = &j["text"];
    for (k, v) in [
        ("noParty", text::NO_PARTY),
        ("leading", text::LEADING),
        ("offline", text::OFFLINE),
        ("unseen", text::UNSEEN),
        ("inside", text::INSIDE),
        ("here", text::HERE),
        ("called", text::CALLED),
        ("off", text::OFF),
        ("late", text::LATE),
        ("moved", text::MOVED),
        ("stay", text::STAY),
        ("lost", text::LOST),
        ("busy", text::BUSY),
    ] {
        assert_eq!(t[k].as_str().unwrap(), v, "{k}");
    }
    assert_eq!(t.as_object().unwrap().len(), 13);
}

// ─── PARTY WALK ───────────────────────────────────────────────────────────────────────────────────────────────────────

fn walk(v: &Value) -> Option<Walk> {
    if v.is_null() {
        None
    } else {
        Some(serde_json::from_value(v.clone()).unwrap())
    }
}

fn walk_json(w: &Option<Walk>) -> Value {
    serde_json::to_value(w).unwrap()
}

fn answer(v: &Value) -> WalkAnswer {
    WalkAnswer { at: on(&v["at"]), yes: v["yes"].as_bool().unwrap_or(false), go: on(&v["go"]), balk: v["balk"].as_bool().unwrap_or(false) }
}

#[test]
fn party_walk() {
    let j = must("walk.json");
    for c in j["cases"].as_array().unwrap() {
        let tw = walk(&c["tw"]);
        let now = n(&c["now"]);
        let d = &c["dest"];
        let dest = WalkDest {
            pixel: (n(&d["pixel"]["x"]), n(&d["pixel"]["y"])),
            point: d["point"].as_object().map(|p| (n(&p["x"]), n(&p["z"]))),
        };
        let jd = c["jd"].as_object().map(|o| JourneyDest { x: n(&o["x"]), y: n(&o["y"]), spot: o["spot"].as_bool().unwrap() });
        assert_eq!(walk_halt_lapsed(tw.as_ref(), now), c["lapsed"].as_bool().unwrap(), "{c}");
        check(walk_json(&Some(walk_of(&dest, now))), &c["of"], c);
        assert_eq!(same_walk_dest(tw.as_ref(), jd.as_ref(), c["any"].as_bool().unwrap()), c["same"].as_bool().unwrap(), "{c}");
        check(walk_json(&walk_begin(tw.as_ref(), &dest, now, n(&c["gathered"]))), &c["begin"], c);
        let stops: Vec<Option<f64>> = c["stops"].as_array().unwrap().iter().map(on).collect();
        let (journeying, ended) = (c["journeying"].as_bool().unwrap(), c["ended"].as_bool().unwrap());
        let st = leader_walk_step(tw.as_ref(), journeying, jd.as_ref(), ended, &stops, now);
        check(json!({ "tw": walk_json(&st.tw), "halt": st.halt }), &c["step"], c);
        assert_eq!(leader_must_halt(tw.as_ref(), &stops, now), c["halt"].as_bool().unwrap(), "{c}");
        let held = c["held"].as_object().map(|h| WalkHeld {
            acct: h["acct"].as_str().unwrap().into(),
            tw: walk(&h["tw"]),
            at: n(&h["at"]),
        });
        let s = &c["seen"];
        let heard = walk_heard(held.as_ref(), s["acct"].as_str().unwrap(), s["present"].as_bool().unwrap(), walk(&s["tw"]).as_ref(), now);
        check(json!({ "acct": heard.acct, "tw": walk_json(&heard.tw), "at": if heard.at.is_finite() { json!(heard.at) } else { json!("-Infinity") } }), &c["heard"], c);
        let mine = (!c["mine"].is_null()).then(|| answer(&c["mine"]));
        let a = member_answer(mine.as_ref(), tw.as_ref());
        let mut aj = json!({ "at": a.at, "yes": a.yes, "go": a.go });
        if a.balk {
            aj["balk"] = json!(true);
        }
        check(aj, &c["answer"], c);
        assert_eq!(member_following(mine.as_ref(), tw.as_ref()), c["following"].as_bool().unwrap(), "{c}");
        let sq = &c["stopQ"];
        let stop = member_stop_of(
            sq["was"].as_bool().unwrap(),
            sq["journeying"].as_bool().unwrap(),
            sq["ended"].as_bool().unwrap(),
            sq["following"].as_bool().unwrap(),
            sq["why"].as_str(),
        );
        assert_eq!(stop.map(|s| s.as_str()), c["stop"].as_str(), "{c}");
        let q = &c["q"];
        let mq = MemberWalkQuery {
            tw: tw.as_ref(),
            mine: answer(&q["mine"]),
            gathered: q["gathered"].as_bool().unwrap(),
            journeying: q["journeying"].as_bool().unwrap(),
            on_walk: q["onWalk"].as_bool().unwrap(),
            was: q["was"].as_bool().unwrap(),
            free: q["free"].as_bool().unwrap(),
            now: n(&q["now"]),
        };
        assert_eq!(member_walk_step(&mq).map(|s| s.as_str()), c["mstep"].as_str(), "{c}");
    }
    for c in j["asks"].as_array().unwrap() {
        let got = walk_ask_stands(walk(&c["tw"]).as_ref(), on(&c["round"]), n(&c["now"]), c["danger"].as_bool().unwrap());
        assert_eq!(got, c["out"].as_bool().unwrap(), "{c}");
    }
}

// ─── PING, CAPTION, ARRIVAL ───────────────────────────────────────────────────────────────────────────────────────────

use dfo_society::automap::Aabb;
use dfo_society::{party_arrival as pa, party_ping as pp, party_ping_caption as pc};

fn v3(v: &Value) -> [f64; 3] {
    [n(&v[0]), n(&v[1]), n(&v[2])]
}

fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|&x| num(x)).collect())
}

fn num(x: f64) -> Value {
    if x.is_nan() {
        json!("NaN")
    } else if x == f64::INFINITY {
        json!("Infinity")
    } else if x == f64::NEG_INFINITY {
        json!("-Infinity")
    } else if x == 0.0 && x.is_sign_negative() {
        json!("-0")
    } else {
        json!(x)
    }
}

/// The fixture's fake world: walls on planes (an odd one a gate), stepped ground, a capsule dropped onto it.
struct World {
    wx: Vec<f64>,
    wz: Vec<f64>,
    base: f64,
}

impl World {
    fn of(v: &Value) -> World {
        let list = |k: &str| v[k].as_array().unwrap().iter().map(n).collect();
        World { wx: list("wx"), wz: list("wz"), base: n(&v["base"]) }
    }
    fn ray(&self, o: [f64; 3], d: [f64; 3], max: f64) -> (f64, Option<String>) {
        let (mut best, mut key) = (f64::INFINITY, None);
        for (i, &p) in self.wx.iter().enumerate() {
            if d[0] == 0.0 {
                continue;
            }
            let t = (p - o[0]) / d[0];
            if t >= 0.0 && t <= max && t < best {
                best = t;
                key = Some(if i % 2 == 1 { format!("gate:{i}") } else { format!("wall{i}") });
            }
        }
        for (i, &p) in self.wz.iter().enumerate() {
            if d[2] == 0.0 {
                continue;
            }
            let t = (p - o[2]) / d[2];
            if t >= 0.0 && t <= max && t < best {
                best = t;
                key = Some(if i % 2 == 1 { format!("gate:z{i}") } else { format!("wallz{i}") });
            }
        }
        (best, key)
    }
}

impl pp::RayCollider for World {
    fn raycast_hit(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<pp::RayHit> {
        let (dist, key) = self.ray(o, d, max);
        (dist != f64::INFINITY).then_some(pp::RayHit { dist, key, normal: None })
    }
    fn raycast(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> f64 {
        self.ray(o, d, max).0
    }
}

impl pa::ArrivalCollider for World {
    fn raycast(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> f64 {
        self.ray(o, d, max).0
    }
    fn move_capsule(&mut self, pos: &mut [f32; 3], _dx: f64, dy: f64, _dz: f64, _h: f64, _probe: bool) -> pa::CapsuleMove {
        let (x, z) = (pos[0] as f64, pos[2] as f64);
        let fy = (x * 0.37 + z * 0.21).floor() * 0.5 + self.base;
        let want = pos[1] as f64 + dy;
        let grounded = want <= fy;
        pos[1] = if grounded { fy } else { want } as f32;
        if (((x * 3.0).floor() % 7.0) + 7.0) % 7.0 == 0.0 {
            pos[0] = (x + 0.3) as f32;
        }
        let hit_ceiling = (((z * 2.0).floor() % 11.0) + 11.0) % 11.0 == 0.0;
        let ground_key = grounded.then(|| format!("g{}", (fy * 2.0).floor() as i64));
        pa::CapsuleMove { grounded, hit_ceiling, ground_key }
    }
}

fn ground_of(x: f64, z: f64) -> f64 {
    if x > 30.0 && z < -30.0 {
        return f64::NAN;
    }
    let m = ((x / 8.0).floor() + (z / 8.0).floor()) % 2.0;
    0.02 * x + 0.01 * z + if m != 0.0 && !m.is_nan() { 1.5 } else { 0.0 }
}

fn opt3(v: Option<[f64; 3]>) -> Value {
    v.map_or(Value::Null, |p| nums(&p))
}

#[test]
fn party_ping() {
    let f = must("ping.json");
    for c in f["cases"].as_array().unwrap() {
        let mut world = World::of(&c["world"]);
        let (eye, dir) = (v3(&c["eye"]), v3(&c["dir"]));
        let reach = on(&c["reach"]);
        let mut ground = ground_of;
        let g = pp::ping_ground(eye, dir, &mut ground, reach.unwrap_or(pp::PING_GROUND_M));
        check(opt3(g), &c["ground"], c);
        let boxes: Vec<Aabb> =
            c["buildings"].as_array().unwrap().iter().map(|b| Aabb { min: v3(&b["aabb"]["min"]), max: v3(&b["aabb"]["max"]) }).collect();
        let b = pp::building_stop(eye, dir, &mut world, &boxes, reach.unwrap_or(pp::PING_GROUND_M));
        check(b.map_or(Value::Null, |d| json!(d)), &c["building"], c);
        let marks: Vec<pp::Mark> = c["marks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| pp::Mark { at: m.get("at").map(v3), mine: m["mine"].as_bool().unwrap_or(false) })
            .collect();
        check(json!(pp::mark_under_look(eye, dir, &marks)), &c["mark"], c);
        let dist = n(&c["dist"]);
        check(opt3(pp::aim_point(eye, dir, dist, reach.unwrap_or(pp::PING_REACH_M))), &c["aim"], c);
        let hit = (!c["hit"].is_null()).then(|| pp::RayHit {
            dist: n(&c["hit"]["dist"]),
            key: None,
            normal: c["hit"].get("normal").map(v3),
        });
        check(opt3(pp::settle_aim(eye, dir, hit.as_ref(), on(&c["down"]))), &c["settle"], c);
    }
    for c in f["places"].as_array().unwrap() {
        let pixel = (!c["pixel"].is_null()).then(|| (n(&c["pixel"]["x"]), n(&c["pixel"]["y"])));
        let id = (!c["id"].is_null()).then_some(&c["id"]);
        let got = pp::ping_place(c["mode"].as_str(), id, pixel);
        check(got.map_or(Value::Null, |p| json!({ "k": p.k, "space": p.space })), &c["out"], c);
    }
    for c in f["keys"].as_array().unwrap() {
        check(json!(pp::place_ok(c["k"].as_str().unwrap())), &c["ok"], c);
    }
    for c in f["fades"].as_array().unwrap() {
        let a = pp::fade_alpha(
            n(&c["now"]),
            n(&c["born"]),
            n(&c["until"]),
            on(&c["inn"]).unwrap_or(pp::PING_IN_MS),
            on(&c["out"]).unwrap_or(pp::PING_OUT_MS),
        );
        check(num(a), &c["a"], c);
    }
    for c in f["routes"].as_array().unwrap() {
        let circles: Vec<[f64; 3]> = c["circles"].as_array().unwrap().iter().map(v3).collect();
        let mut clear = |_a: &[f64; 3], b: &[f64; 3]| {
            !circles.iter().any(|q| dfo_society::party_js::hypot2(b[0] - q[0], b[2] - q[1]) < q[2])
        };
        let mut ground = ground_of;
        let route = pp::ground_route(
            v3(&c["from"]),
            v3(&c["to"]),
            if c["ground"].as_bool().unwrap() { Some(&mut ground) } else { None },
            if circles.is_empty() { None } else { Some(&mut clear) },
        );
        check(route.map_or(Value::Null, |r| Value::Array(r.iter().map(|p| nums(p)).collect())), &c["route"], c);
    }
    for c in f["ribbons"].as_array().unwrap() {
        let pts: Vec<[f64; 3]> = c["pts"].as_array().unwrap().iter().map(v3).collect();
        let s = &c["shape"];
        let shape = if s.is_null() {
            pp::RibbonShape::default()
        } else {
            pp::RibbonShape { dash: n(&s["dash"]), gap: n(&s["gap"]), lift: n(&s["lift"]), half: n(&s["half"]) }
        };
        check(nums(&pp::path_ribbon(&pts, &shape)), &c["out"], c);
    }
}

struct Picks {
    person: Option<(f64, Option<String>)>,
    peer: Option<(f64, Option<String>)>,
}

impl pc::CaptionPicks for Picks {
    fn nearest_person(&mut self, _e: [f64; 3], _d: [f64; 3]) -> Option<(f64, Option<String>)> {
        self.person.clone()
    }
    fn peer_in_front(&mut self, _e: [f64; 3], _d: [f64; 3], _r: f64) -> Option<(f64, Option<String>)> {
        self.peer.clone()
    }
}

#[test]
fn party_caption() {
    let f = must("caption.json");
    for c in f["cleans"].as_array().unwrap() {
        let raw = match &c["raw"] {
            Value::Null => None,
            Value::String(s) => Some(s.clone()),
            v => Some(v.to_string()),
        };
        check(json!(pc::clean(raw.as_deref())), &c["out"], c);
    }
    for c in f["subjects"].as_array().unwrap() {
        let crowd: Vec<pc::CrowdHit> = c["crowd"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| pc::CrowdHit {
                name: h["name"].as_str().map(String::from),
                elite: h["elite"].as_bool().unwrap_or(false),
                dist: n(&h["dist"]),
            })
            .collect();
        let got = pc::ping_subject(c["has"].as_bool().unwrap(), None, None, &crowd);
        check(got.map_or(Value::Null, |s| json!({ "name": s.name, "elite": s.elite, "dist": s.dist })), &c["out"], c);
    }
    for c in f["names"].as_array().unwrap() {
        let o = pc::ObjectHit {
            door: false,
            searchable: true,
            kind_name: c["kindName"].as_str().map(String::from),
            lock: Some(if c["locked"].as_bool().unwrap() { 1.0 } else { 0.0 }),
            distance: 1.0,
        };
        check(json!(pc::object_name(&o)), &c["name"], c);
    }
    let door = pc::ObjectHit { door: true, searchable: false, kind_name: None, lock: None, distance: 1.0 };
    assert_eq!(pc::object_name(&door).as_deref(), Some("Door"));
    for c in f["crowds"].as_array().unwrap() {
        let hit = |v: &Value| (!v.is_null()).then(|| (n(&v["d"]), v["name"].as_str().map(String::from)));
        let mut picks = Picks { person: hit(&c["person"]), peer: hit(&c["peer"]) };
        let mut world = World::of(&c["world"]);
        let col: Option<&mut dyn pp::RayCollider> = if c["col"].as_bool().unwrap() { Some(&mut world) } else { None };
        let got = pc::ping_crowd(v3(&c["eye"]), v3(&c["dir"]), n(&c["reach"]), &mut picks, col);
        let got: Vec<Value> = got.iter().map(|h| json!({ "name": h.name, "dist": num(h.dist) })).collect();
        check(Value::Array(got), &c["out"], c);
    }
}

fn landing_json(l: &Option<pa::PartyLanding>, no_yaw: Value) -> Value {
    match l {
        None => Value::Null,
        Some(l) => json!({
            "pos": nums(&l.pos),
            "yaw": l.yaw.map_or(no_yaw, num),
            "groundKey": l.ground_key,
        }),
    }
}

struct Seams {
    script: Vec<Value>,
    attempt: i64,
}

impl Seams {
    fn row(&self, k: &str) -> bool {
        self.script[self.attempt as usize % self.script.len()][k].as_bool().unwrap()
    }
}

impl pa::ArrivalSeams for Seams {
    fn beside_landing(&mut self, _feet: [f64; 3], seat: f64) -> Option<pa::PartyLanding> {
        self.row("beside").then(|| pa::PartyLanding { pos: [self.attempt as f64, 1.0, 0.0], yaw: Some(seat), ground_key: None })
    }
    fn supported_landing(&mut self, at: [f64; 3]) -> Option<pa::PartyLanding> {
        self.row("sup").then(|| pa::PartyLanding {
            pos: [self.attempt as f64, 2.0, at[0]],
            yaw: None,
            ground_key: Some("own".into()),
        })
    }
    fn sync(&mut self) {
        self.attempt += 1;
    }
    fn beside_at(&mut self) -> Option<[f64; 3]> {
        self.row("at").then_some([1.0, 2.0, 3.0])
    }
}

#[test]
fn party_arrival() {
    let f = must("arrival.json");
    assert_eq!(f["text"]["waiting"], pa::ARRIVAL_WAITING);
    assert_eq!(f["text"]["returned"], pa::ARRIVAL_RETURNED);
    assert_eq!(n(&f["waitMs"]), pa::PARTY_ARRIVAL_WAIT_MS);
    assert_eq!(n(&f["pollMs"]), pa::PARTY_ARRIVAL_POLL_MS);
    for c in f["supported"].as_array().unwrap() {
        let at = v3(&c["at"]);
        let min_y = on(&c["minY"]).unwrap_or(f64::NEG_INFINITY);
        let seat = n(&c["seat"]);
        let mut world = World::of(&c["world"]);
        let s = pa::supported_party_position(&mut world, at, min_y);
        check(landing_json(&s, json!("none")), &c["s"], c);
        let b = pa::party_arrival_beside(at, &mut world, seat, min_y);
        check(landing_json(&b, Value::Null), &c["b"], c);
        let feet = v3(&c["feet"]);
        let (off, comp) = (v3(&json!([c["off"][0], c["off"][1], 0])), n(&c["comp"]));
        let l = pa::beside_leader_landing(feet, seat, (feet[0] - off[0], feet[2] - off[1]), comp, &mut world, n(&c["sea"]));
        check(landing_json(&l, Value::Null), &c["l"], c);
    }
    for c in f["lands"].as_array().unwrap() {
        let (step, base) = (n(&c["step"]), n(&c["base"]));
        let mut seams = Seams { script: c["script"].as_array().unwrap().clone(), attempt: -1 };
        let mut said = Vec::new();
        let mut arrival = pa::PartyArrival::new(base, n(&c["seat"]), [9.0, 9.0, 9.0]);
        let mut i = 0.0;
        let out = loop {
            i += 1.0;
            match arrival.step(base + i * step, &mut seams, &mut |l: &str| said.push(l.to_string())) {
                pa::ArrivalStep::Wait { .. } => continue,
                pa::ArrivalStep::Landed(l) => {
                    break json!({ "landing": landing_json(&Some(l.landing), Value::Null), "beside": landing_json(&l.beside, Value::Null) })
                }
                pa::ArrivalStep::Unavailable => break json!("PartyArrivalUnavailable"),
            }
        };
        check(out, &c["out"], c);
        check(json!(seams.attempt + 1), &c["attempts"], c);
        check(json!(said), &c["said"], c);
    }
    for c in f["lines"].as_array().unwrap() {
        let got = pa::arrival_line(c["bt"].as_str(), c["bm"].as_str(), c["party"].as_bool().unwrap(), c["beside"].as_bool().unwrap(), "Ordinary.");
        check(json!(got), &c["out"], c);
    }
}
