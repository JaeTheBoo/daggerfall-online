//! `crew` held to `conformance/sea-crew.fixture.mjs`: the JS's crew rules, answer for answer.
mod common;

use std::collections::{HashSet, VecDeque};

use common::{assert_same, bits, bits3, dec, same_bits};
use dfo_sea::crew::*;
use dfo_sea::js::num;
use serde_json::{json, Value};

fn load(file: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/sea-crew/").to_string() + file;
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/sea-crew.fixture.mjs` in client-rs first)"));
    serde_json::from_str(&text).expect("fixture JSON")
}
fn nf(v: &Value, key: &str) -> f64 {
    v.get(key).filter(|x| !x.is_null()).map_or(f64::NAN, dec)
}
fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}
fn hand_of(v: &Value) -> Hand {
    Hand {
        name: v["name"].as_str().unwrap_or("").into(),
        role: v["role"].as_str().unwrap_or("").into(),
        mobile: nf(v, "mobile"),
        gender: Gender::of(v.get("gender")),
        fights: nf(v, "fights"),
        boardings: nf(v, "boardings"),
        prior: nf(v, "prior"),
        hall: None,
        lift: None,
    }
}
fn roster_of(v: &Value) -> Vec<RosterHand> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| RosterHand { mobile: dec(&r["mobile"]), gender: Gender::of(r.get("gender")) })
        .collect()
}
fn roster_json(r: &[RosterHand]) -> Value {
    Value::Array(r.iter().map(|h| json!({ "mobile": num(h.mobile), "gender": h.gender.as_str() })).collect())
}
fn posts_json(p: &std::collections::BTreeMap<String, Holder>) -> Value {
    Value::Object(
        p.iter().map(|(k, h)| (k.clone(), json!({ "name": h.name, "tier": h.tier, "label": h.label }))).collect(),
    )
}
fn class_of(v: &Value) -> Option<ShipClass> {
    v.as_object()
        .map(|_| ShipClass { faction: v["faction"].as_str().unwrap_or("").into(), boarders: dec(&v["boarders"]) })
}

#[test]
fn tables() {
    let t = load("tables.json");
    for (k, d) in MORALE_EVENT {
        bits(d, &t["moraleEvent"][k], k);
    }
    for (o, label, said) in ORDER_TEXT {
        assert_eq!(t["orderText"][o]["label"], label);
        assert_eq!(t["orderText"][o]["said"], said);
    }
    assert_same(&json!(ROLES), &t["roles"], "roles");
    assert_same(&json!(CREW_ROLES), &t["crewRoles"], "crew roles");
    let sp: Vec<Value> = SPIRITS.iter().map(|s| json!({ "at": s.at, "key": s.key, "label": s.label })).collect();
    assert_same(&json!(sp), &t["spirits"], "spirits");
    for (k, l) in MORALE_LINES {
        assert_same(&json!(l), &t["moraleLines"][k], k);
    }
    assert_eq!(t["moraleLines"].as_object().unwrap().len(), MORALE_LINES.len());
    let vt: Vec<Value> =
        VETERANCY.iter().map(|v| json!({ "tier": v.tier, "at": v.at, "key": v.key, "label": v.label })).collect();
    assert_same(&json!(vt), &t["veterancy"], "veterancy");
    for (role, w) in POST_WORTH {
        let j = match w {
            Worth::Share { kind, base, per } => json!({ "kind": kind, "base": base, "per": per }),
            Worth::Hands(h) => json!({ "kind": "hands", "hands": h }),
        };
        assert_same(&j, &t["postWorth"][role], role);
    }
    let nums = [
        MORALE_START,
        MORALE_MAX,
        LOSSES_CAP,
        LOSSES_WINDOW_S,
        SEA_DECAY_S,
        PORT_RISE_S,
        PORT_CAP,
        HIGH_SPIRITS,
        LOW_SPIRITS,
        SING_MIN,
        MORALE_RELOAD,
        MORALE_MEND,
        GUNS_RELOAD,
        SEASONED_HIRE,
    ];
    for (i, n) in nums.iter().enumerate() {
        bits(*n, &t["nums"][i], "nums");
    }
    for (k, l) in CREW_BLURBS {
        assert_same(&json!(l), &t["blurbs"][k], k);
    }
    assert_eq!(t["blurbs"].as_object().unwrap().len(), CREW_BLURBS.len());
    assert_same(&json!(CREW_TALKS), &t["talks"], "talks");
    let ch: Vec<Value> =
        CHANTIES.iter().map(|c| json!({ "name": c.name, "chorus": c.chorus, "verses": c.verses })).collect();
    assert_same(&json!(ch), &t["chanties"], "chanties");
    assert_same(&json!(PLAYER_CREW), &t["playerCrew"], "player crew");
    assert_same(&json!(CREW_SHOWN), &t["shown"], "shown");
    assert_same(&json!(ROLE_POSTS), &t["rolePosts"], "role posts");
    assert_same(&json!(LOOKOUT_YIELD), &t["lookoutYield"], "lookout yield");
    assert_eq!(t["allHands"], ALL_HANDS);
    let life = [
        CREW_WALK,
        CREW_HURRY,
        CREW_TURN,
        CREW_IDLE_S[0],
        CREW_IDLE_S[1],
        CREW_TALK_REACH,
        CREW_TALK_SEEK,
        CREW_BLOCKED_S,
        CREW_LINE_S,
        CREW_BLURB_S[0],
        CREW_BLURB_S[1],
        CHANTY_S[0],
        CHANTY_S[1],
        CHANTY_FIRST_S[0],
        CHANTY_FIRST_S[1],
        CREW_MUSTER_M,
        WORK_S[0],
        WORK_S[1],
        WORK_SWING_S[0],
        WORK_SWING_S[1],
        CHORE_SHARE,
        WORK_SHARE,
        LOOKOUT_BACK,
        POST_SHARE,
        POST_REACH,
        POST_STAND,
        POST_APART,
    ];
    for (i, n) in life.iter().enumerate() {
        bits(*n, &t["lifeNums"][i], "life nums");
    }
    for (k, m) in mobile::ALL {
        bits(m, &t["mobile"][k], k);
    }
    for (f, men, captain) in MUSTERS {
        assert_same(&json!(men), &t["musters"][f]["men"], f);
        bits(captain, &t["musters"][f]["captain"], f);
    }
    bits(DECK_STEP, &t["deckNums"][0], "step");
    bits(FLIGHT_OVER, &t["deckNums"][1], "flight");
}

#[test]
fn laws() {
    let t = load("laws.json");
    for c in t["laws"].as_array().unwrap() {
        let m = dec(&c["m"]);
        let o = opt_str(&c["o"]);
        assert_eq!(spirits_of(m).key, c["spirits"], "{c}");
        bits(morale_factor(m), &c["factor"], "factor");
        bits(reload_scale_of(m, o), &c["reload"], "reload");
        bits(mend_scale_of(m), &c["mend"], "mend");
        bits(hands_bonus_of(m, o), &c["hands"], "hands");
    }
    for c in t["service"].as_array().unwrap() {
        let (s, tier) = if c["h"].is_null() {
            (service_of(f64::NAN, f64::NAN, f64::NAN), veteran_of(0.0).tier)
        } else {
            let h = hand_of(&c["h"]);
            (h.service(), veteran_of(h.service()).tier)
        };
        bits(s, &c["service"], &format!("{c}"));
        assert_eq!(json!(tier), c["tier"], "{c}");
    }
    for c in t["worths"].as_array().unwrap() {
        let role = c["role"].as_str().unwrap();
        let tier = dec(&c["tier"]);
        bits(post_worth(role, tier), &c["worth"], &format!("{c}"));
        assert_eq!(post_words(role, tier), c["words"], "{c}");
    }
    for c in t["crews"].as_array().unwrap() {
        let hands: Vec<Hand> = c["hands"].as_array().unwrap().iter().map(hand_of).collect();
        let away: Option<HashSet<String>> =
            c["away"].as_array().map(|a| a.iter().map(|n| n.as_str().unwrap().to_string()).collect());
        assert_same(&posts_json(&posts_of(&hands, away.as_ref())), &c["posts"], "posts");
        let w = crew_worth(&hands, away.as_ref());
        for (k, x) in [("reload", w.reload), ("mend", w.mend), ("sight", w.sight), ("wear", w.wear), ("way", w.way)] {
            bits(x, &c["worth"][k], k);
        }
        bits(w.hands, &c["worth"]["hands"], "hands");
        assert_same(&posts_json(&w.posts), &c["worth"]["posts"], "worth posts");
        let order = opt_str(&c["order"]);
        if !c["card"].is_null() {
            let card = crew_card(dec(&c["morale"]), &hands, opt_str(&c["ship"]), order, away.as_ref());
            assert_same(&json!(card), &c["card"], "card");
        }
        for (k, crewed) in [true, false].into_iter().enumerate() {
            let rows: Vec<Value> =
                order_rows(crewed, order).into_iter().map(|(id, label)| json!({ "id": id, "label": label })).collect();
            assert_same(&json!(rows), &c["rows"][k], "rows");
        }
    }
    assert_eq!(no_worth().reload, 1.0);
}

#[test]
fn sessions() {
    let t = load("sessions.json");
    for (si, s) in t.as_array().unwrap().iter().enumerate() {
        let seed = dec(&s["seed"]) as u32;
        let record = if s["record"].is_null() { None } else { Some(&s["record"]) };
        let mut crew = ShipCrew::new(seed, record);
        let mut names: VecDeque<Value> = s["names"].as_array().unwrap().iter().cloned().collect();
        let seeds = s["seeds"].as_array().unwrap();
        let mut seeds_at = 0;
        for (k, step) in s["ops"].as_array().unwrap().iter().enumerate() {
            let what = format!("session {si} op {k}: {}", step["op"]);
            let op = step["op"].as_array().unwrap();
            let res = &step["res"];
            match op[0].as_str().unwrap() {
                "sync" => {
                    let roster = roster_of(&op[1]);
                    let service = if op[2].is_null() { f64::NAN } else { dec(&op[2]) };
                    let mut namer = |hire: f64, g: Gender| {
                        let n = names.pop_front().expect("a name the JS made");
                        assert!(same_bits(hire, dec(&n[0])), "{what}: hire");
                        assert_eq!(g.as_str(), n[1], "{what}: gender");
                        assert_eq!(crew.name_seed(hire), seeds[seeds_at].as_f64().unwrap() as u32, "{what}: seed");
                        seeds_at += 1;
                        n[2].as_str().unwrap().to_string()
                    };
                    let (fell, joined) = {
                        let mut c2 = crew.clone();
                        let out = c2.sync(&roster, service, &mut namer);
                        crew = c2;
                        out
                    };
                    let got = json!({
                        "fell": fell.iter().map(|h| h.name.clone()).collect::<Vec<_>>(),
                        "joined": joined.iter().map(Hand::to_json).collect::<Vec<_>>(),
                    });
                    assert_same(&got, res, &what);
                }
                "assign" => {
                    let (ok, text) = crew.assign(op[1].as_str().unwrap(), op[2].as_str().unwrap());
                    assert_same(&json!({ "ok": ok, "text": text }), res, &what);
                }
                "enlist" => {
                    let lift = if op[2].is_null() { 0.0 } else { dec(&op[2]) };
                    let h = crew.enlist(&op[1], lift);
                    assert_same(&h.map_or(Value::Null, |h| h.to_json()), res, &what);
                }
                "release" => {
                    let h = crew.release(op[1].as_str().unwrap());
                    assert_same(&h.map_or(Value::Null, |h| h.to_json()), res, &what);
                }
                "event" => crew.event(op[1].as_str().unwrap(), if op[2].is_null() { 1.0 } else { dec(&op[2]) }),
                "fightOver" => crew.fight_over(),
                "tick" => crew.tick(
                    dec(&op[1]),
                    op[2].as_bool().unwrap(),
                    op[3].as_bool().unwrap(),
                    if op[4].is_null() { 1.0 } else { dec(&op[4]) },
                ),
                "give" => assert_eq!(json!(crew.give(op[1].as_str())), *res, "{what}"),
                "line" => assert_eq!(crew.line().map_or(Value::Null, |l| json!(l)), *res, "{what}"),
                "drankGrog" => crew.drank_grog(if op[1].is_null() { None } else { Some(dec(&op[1])) }),
                "grogOn" => {
                    assert_eq!(
                        json!(crew.grog_on(if op[1].is_null() { None } else { Some(dec(&op[1])) })),
                        *res,
                        "{what}"
                    )
                }
                "look" => {
                    let i = op[1].as_i64().unwrap();
                    let got = json!({
                        "name": crew.name_of(i), "called": crew.called_of(i), "sings": crew.sings(),
                        "spirits": crew.spirits().key, "order": crew.order(),
                    });
                    assert_same(&got, res, &what);
                }
                other => panic!("{other}"),
            }
            bits(crew.morale(), &step["morale"], &what);
            if !step["snap"].is_null() {
                assert_same(&crew.snapshot(), &step["snap"], &what);
            }
        }
        assert!(names.is_empty(), "session {si}: names left");
        assert_eq!(seeds_at, seeds.len(), "session {si}: seeds");
    }
}

#[test]
fn rosters() {
    let t = load("rosters.json");
    for c in t.as_array().unwrap() {
        let hull = dec(&c["hull"]);
        let seed = dec(&c["seed"]) as u32;
        let class = class_of(&c["shipClass"]);
        let share = dec(&c["crewShare"]);
        let crew = dec(&c["crew"]);
        let what = format!("{c}");
        assert_same(&roster_json(&crew_roster(hull, seed, class.as_ref(), share, crew)), &c["roster"], &what);
        bits(crew_count(hull, class.as_ref(), share, crew), &c["count"], &what);
        bits(player_crew_count(hull, crew), &c["player"], &what);
        if let Some(cl) = &class {
            let (captain, men) = muster_of(cl, share);
            bits(captain, &c["muster"]["captain"], &what);
            assert_same(&json!(men), &c["muster"]["men"], &what);
        }
    }
}

/// A deck that answers the JS's questions as the JS's deck answered them (`trace`), and its height from its cells.
struct Replay {
    cell: f64,
    min_x: f64,
    min_z: f64,
    nx: usize,
    nz: usize,
    y: Vec<f64>,
    count: usize,
    trace: VecDeque<Value>,
}
impl Replay {
    fn ask(&mut self, name: &str, args: &[Option<f64>]) -> Value {
        let t = self.trace.pop_front().unwrap_or_else(|| panic!("deck asked {name} {args:?} past the JS's questions"));
        assert_eq!(t[0], name, "deck asked {name} {args:?}, the JS asked {t}");
        let a = t[1].as_array().unwrap();
        assert_eq!(a.len(), args.len(), "{name}");
        for (x, j) in args.iter().zip(a) {
            match x {
                None => assert!(j.is_null(), "{name} {args:?} vs {t}"),
                Some(x) => assert!(same_bits(*x, dec(j)), "{name} {args:?} vs {t}"),
            }
        }
        t[2].clone()
    }
}
fn p3(v: &Value) -> Option<P3> {
    v.as_array().map(|a| [dec(&a[0]), dec(&a[1]), dec(&a[2])])
}
impl Deck for Replay {
    fn count(&self) -> usize {
        self.count
    }
    fn cells(&self) -> DeckCells<'_> {
        DeckCells { cell: self.cell, min_z: self.min_z, nx: self.nx, y: &self.y }
    }
    fn walkable(&mut self, x: f64, z: f64) -> bool {
        self.ask("walkable", &[Some(x), Some(z)]).as_bool().unwrap()
    }
    fn height_at(&mut self, x: f64, z: f64) -> f64 {
        let i = ((x - self.min_x) / self.cell).floor();
        let k = ((z - self.min_z) / self.cell).floor();
        if i < 0.0 || k < 0.0 || i >= self.nx as f64 || k >= self.nz as f64 {
            return f64::NAN;
        }
        self.y[k as usize * self.nx + i as usize]
    }
    fn nearest(&mut self, x: f64, z: f64, level: f64) -> Option<P3> {
        p3(&self.ask("nearest", &[Some(x), Some(z), Some(level)]))
    }
    fn clamp(&mut self, x: f64, z: f64, level: f64) -> Option<P3> {
        p3(&self.ask("clamp", &[Some(x), Some(z), Some(level)]))
    }
    fn rail(&mut self, side: f64, z: f64, level: f64) -> Option<P3> {
        p3(&self.ask("rail", &[Some(side), Some(z), Some(level)]))
    }
    fn spots(&mut self, n: f64, level: Option<f64>) -> Vec<P3> {
        self.ask("spots", &[Some(n), level]).as_array().unwrap().iter().filter_map(p3).collect()
    }
    fn path(&mut self, a: [f64; 2], b: [f64; 2]) -> Option<Vec<P3>> {
        let v = self.ask("path", &[Some(a[0]), Some(a[1]), Some(b[0]), Some(b[1])]);
        v.as_array().map(|ps| ps.iter().filter_map(p3).collect())
    }
}

fn opt_bits(rust: Option<f64>, js: &Value, what: &str) {
    match rust {
        None => assert!(js.is_null(), "{what}: rust none, js {js}"),
        Some(x) => bits(x, js, what),
    }
}
fn check_dump(life: &CrewLife<Replay>, d: &Value, what: &str) {
    let ms = d["members"].as_array().unwrap();
    assert_eq!(life.members.len(), ms.len(), "{what}: members");
    for (m, j) in life.members.iter().zip(ms) {
        let w = format!("{what} member {}", m.i);
        assert_eq!(json!(m.i), j["i"], "{w}");
        bits(m.mobile, &j["mobile"], &w);
        assert_eq!(m.gender.as_str(), j["gender"], "{w}");
        assert_eq!(json!(m.station), j["station"], "{w} station");
        bits3(m.post, &j["post"], &format!("{w} post"));
        bits3(m.pos, &j["pos"], &format!("{w} pos"));
        bits(m.yaw, &j["yaw"], &format!("{w} yaw"));
        opt_bits(m.face, &j["face"], &format!("{w} face"));
        assert_eq!(m.state.as_str(), j["state"], "{w} state");
        bits(m.t, &j["t"], &format!("{w} t"));
        assert_eq!(m.path.as_ref().map_or(Value::Null, |p| json!(p.len())), j["path"], "{w} path");
        assert_eq!(json!(m.leg), j["leg"], "{w} leg");
        bits(m.speed, &j["speed"], &w);
        assert_eq!(json!(m.mate.map(|k| life.members[k].i)), j["mate"], "{w} mate");
        match (&m.talk, j["talk"].as_array()) {
            (None, None) => {}
            (Some(t), Some(a)) => {
                assert_eq!(json!(t.script), a[0], "{w} talk");
                assert_eq!(json!(t.line), a[1], "{w} talk");
                bits(t.t, &a[2], &format!("{w} talk t"));
                assert_eq!(json!(t.lead), a[3], "{w} talk");
            }
            _ => panic!("{w} talk: {:?} vs {}", m.talk, j["talk"]),
        }
        match (&m.line, j["line"].as_array()) {
            (None, None) => {}
            (Some(l), Some(a)) => {
                assert_eq!(l.text, a[0], "{w} line");
                assert_eq!(l.kind, a[1], "{w} line");
                bits(l.t, &a[2], &format!("{w} line t"));
            }
            _ => panic!("{w} line: {:?} vs {}", m.line, j["line"]),
        }
        bits(m.blurb_t, &j["blurbT"], &format!("{w} blurbT"));
        for (k, b) in [
            ("moving", m.moving),
            ("gone", m.gone),
            ("taken", m.taken),
            ("below", m.below),
            ("swing", m.swing),
            ("ashore", m.ashore),
        ] {
            assert_eq!(json!(b), j[k], "{w} {k}");
        }
        bits(m.swing_t, &j["swingT"], &format!("{w} swingT"));
        bits(m.block_t, &j["blockT"], &format!("{w} blockT"));
    }
    assert_eq!(json!(life.singing()), d["singing"], "{what} singing");
    assert_eq!(json!(life.asleep()), d["asleep"], "{what} asleep");
    assert_eq!(json!(life.below_count()), d["below"], "{what} below");
    assert_eq!(json!(life.standing()), d["standing"], "{what} standing");
    let sp: Vec<Value> = life.speech().into_iter().map(|(i, t, k)| json!([i, t, k])).collect();
    assert_same(&json!(sp), &d["speech"], &format!("{what} speech"));
}

#[test]
fn lives() {
    let t = load("lives.json");
    for c in t["extents"].as_array().unwrap() {
        let g = &c["grid"];
        let y: Vec<f64> = g["y"].as_array().unwrap().iter().map(dec).collect();
        let cells =
            DeckCells { cell: dec(&g["cell"]), min_z: dec(&g["minZ"]), nx: g["nx"].as_u64().unwrap() as usize, y: &y };
        let count = c["count"].as_u64().unwrap() as usize;
        assert_eq!(y.iter().filter(|v| !v.is_nan()).count(), count);
        let main = if count > 0 { main_level(&cells) } else { f64::NAN };
        bits(main, &c["main"], "main");
        for (k, level) in [f64::NAN, main, main + 1.4].into_iter().enumerate() {
            let e = deck_extent_z(&cells, count, level);
            match (e, c["ext"][k].as_array()) {
                (None, None) => {}
                (Some(e), Some(a)) => {
                    bits(e[0], &a[0], "ext lo");
                    bits(e[1], &a[1], "ext hi");
                }
                _ => panic!("extent {k}: {e:?} vs {}", c["ext"][k]),
            }
        }
    }
    for l in t["lives"].as_array().unwrap() {
        let name = l["name"].as_str().unwrap();
        let deck = l["grid"].as_object().map(|_| {
            let g = &l["grid"];
            let y: Vec<f64> = g["y"].as_array().unwrap().iter().map(dec).collect();
            Replay {
                cell: dec(&g["cell"]),
                min_x: dec(&g["minX"]),
                min_z: dec(&g["minZ"]),
                nx: g["nx"].as_u64().unwrap() as usize,
                nz: g["nz"].as_u64().unwrap() as usize,
                count: y.iter().filter(|v| !v.is_nan()).count(),
                y,
                trace: l["trace"].as_array().unwrap().iter().cloned().collect(),
            }
        });
        let roster = roster_of(&l["roster"]);
        let places: Vec<P3> = l["places"].as_array().unwrap().iter().filter_map(p3).collect();
        let mut crew = l["crewSeed"].as_f64().map(|seed| {
            let mut c = ShipCrew::new(seed as u32, None);
            let mut names: VecDeque<Value> = l["crewNames"].as_array().unwrap().iter().cloned().collect();
            c.sync(&roster, f64::NAN, &mut |_, _| names.pop_front().unwrap()[2].as_str().unwrap().to_string());
            c.event("win", 1.0);
            c.event("grog", 1.0);
            c
        });
        let mut life = CrewLife::new(deck, &roster, dec(&l["seed"]) as u32, &places, l["faction"].as_str());
        let st = &l["start"];
        assert_eq!(
            life.hatch.map(|p| p.map(f64::to_bits)),
            p3(&st["hatch"]).map(|p| p.map(f64::to_bits)),
            "{name} hatch"
        );
        assert_eq!(life.bow.map(|p| p.map(f64::to_bits)), p3(&st["bow"]).map(|p| p.map(f64::to_bits)), "{name} bow");
        check_dump(&life, &st["dump"], &format!("{name} start"));
        for (k, e) in l["log"].as_array().unwrap().iter().enumerate() {
            let what = format!("{name} step {k}");
            let dt = dec(&e[0]);
            let c = &e[1];
            let b = |key: &str| c.get(key).and_then(Value::as_bool).unwrap_or(false);
            let roles: Option<Vec<Option<String>>> =
                crew.as_ref().map(|cr| cr.hands().iter().map(|h| Some(h.role.clone())).collect());
            let lookout =
                crew.as_ref().map(|cr| cr.hands().iter().position(|h| h.role == "Lookout").map_or(-1.0, |p| p as f64));
            let order = c.get("order").and_then(Value::as_str);
            let mut line_fn = || crew.as_mut().and_then(|cr| cr.line()).map(str::to_string);
            let mut ctx = StepCtx {
                battle: b("battle"),
                struck: b("struck"),
                muster: c.get("muster").map(dec),
                way: c.get("way").and_then(Value::as_str),
                avoid: c.get("avoid").and_then(p3),
                order,
                sings: c.get("sings").and_then(Value::as_bool),
                line: None,
                asleep: b("asleep"),
                work: c.get("work").map(dec),
                call: c.get("call").and_then(Value::as_str),
                lookout,
                roles: roles.as_deref(),
            };
            if b("line") {
                ctx.line = Some(&mut line_fn);
            }
            life.step(dt, &mut ctx);
            if let Some(act) = e[2].as_array() {
                let res = &e[3];
                match act[0].as_str().unwrap() {
                    "trim" => life.trim(act[1].as_u64().unwrap() as usize),
                    "restore" => life.restore(act[1].as_u64().unwrap() as usize, &roster_of(&act[2])),
                    "away" => {
                        let ids: HashSet<usize> =
                            act[1].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
                        assert_eq!(json!(life.away(&ids)), *res, "{what} away");
                    }
                    "take" => {
                        let from = act.get(2).and_then(Value::as_u64).unwrap_or(0) as usize;
                        let got: Vec<Value> = life
                            .take(act[1].as_u64().unwrap() as usize, from)
                            .into_iter()
                            .map(|t| json!({ "mobile": num(t.mobile), "gender": t.gender.as_str(), "pos": t.pos.map(num), "yaw": num(t.yaw) }))
                            .collect();
                        let js = res.as_array().unwrap();
                        assert_eq!(got.len(), js.len(), "{what} take");
                        for (g, j) in got.iter().zip(js) {
                            assert_eq!(g["gender"], j["gender"], "{what} take");
                            bits(g["mobile"].as_f64().unwrap(), &j["mobile"], &what);
                            bits3(p3(&g["pos"]).unwrap(), &j["pos"], &what);
                            bits(g["yaw"].as_f64().unwrap(), &j["yaw"], &what);
                        }
                    }
                    "lookout" => {
                        let l = life.lookout().map(|k| life.members[k].i);
                        assert_eq!(json!(l), *res, "{what} lookout");
                    }
                    "postOf" => {
                        let p = life.post_of_place(act[1].as_u64().unwrap() as usize);
                        match (p, res.as_object()) {
                            (None, None) => {}
                            (Some(p), Some(_)) => {
                                bits3(p.at, &res["at"], &what);
                                bits(p.face, &res["face"], &what);
                            }
                            _ => panic!("{what} postOf: {p:?} vs {res}"),
                        }
                    }
                    other => panic!("{other}"),
                }
            }
            if !e[4].is_null() {
                check_dump(&life, &e[4], &what);
            }
        }
        if let Some(d) = life.into_deck() {
            assert!(d.trace.is_empty(), "{name}: the JS asked {} more of its deck", d.trace.len());
        }
    }
}
