//! Replays conformance/fixtures/arena-gambit (written by conformance/arena-gambit.fixture.mjs from the real JS) through
//! the gambit port: every output equal, a big one by the digest of its canonical JSON.

use dfo_arena::gambit::js::OrderedJson;
use dfo_arena::gambit::law::{self, Checked, GambitState, Step};
use dfo_arena::gambit::patrons::{self, GambitTier, GAMBIT_TIERS};
use dfo_arena::gambit::receipt::read_gambit_receipt;
use dfo_arena::gambit::remote::{RemoteGambitSession, RemoteGambitTable};
use dfo_arena::gambit::session::{self, Book, GambitTableSession, RegularChair};
use dfo_arena::gambit::stakes::gambit_stake_ok;
use dfo_arena::gambit::table;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

fn fixture(name: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/arena-gambit/");
    let text = std::fs::read_to_string(format!("{path}{name}"))
        .unwrap_or_else(|_| panic!("{name}: run node conformance/arena-gambit.fixture.mjs"));
    serde_json::from_str(&text).unwrap()
}

/// The fixture's xorshift128.
fn rng(seed: i64) -> impl FnMut() -> f64 {
    let seed = seed as u32;
    let (mut a, mut b, mut c, mut d) =
        (123_456_789u32 ^ seed, 362_436_069u32, 521_288_629u32, 88_675_123u32 ^ seed.wrapping_mul(0x9e37_79b9));
    move || {
        let t = a ^ (a << 11);
        a = b;
        b = c;
        c = d;
        d = d ^ (d >> 19) ^ (t ^ (t >> 8));
        f64::from(d)
    }
}

/// The fixture's broken sources.
fn bad(name: &str) -> Box<dyn FnMut() -> f64> {
    match name {
        "nan" => Box::new(|| f64::NAN),
        "neg" => Box::new(|| -1.0),
        "frac" => Box::new(|| 1.5),
        "big" => Box::new(|| 4_294_967_296.0),
        "zero" => Box::new(|| 0.0),
        "stuck" => Box::new(|| 4_294_967_295.0),
        _ => panic!("source {name}"),
    }
}
fn source(name: &Value, seed: i64) -> Box<dyn FnMut() -> f64> {
    match name.as_str() {
        Some("ok") | None => Box::new(rng(seed)),
        Some(n) => bad(n),
    }
}

fn hex(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn canon(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                let x = n.as_f64().unwrap();
                if x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_992.0 {
                    (x as i64).to_string()
                } else {
                    format!("\"h{}\"", hex(x))
                }
            }
        }
        Value::String(s) => serde_json::to_string(s).unwrap(),
        Value::Array(a) => format!("[{}]", a.iter().map(canon).collect::<Vec<_>>().join(",")),
        Value::Object(o) => {
            // The fixture sorts keys as JS's sort() does (UTF-16 units); serde_json may keep insertion order.
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort_by(|x, y| x.encode_utf16().cmp(y.encode_utf16()));
            let body: Vec<String> = keys
                .iter()
                .map(|k| format!("{}:{}", serde_json::to_string(k).unwrap(), canon(&o[k.as_str()])))
                .collect();
            format!("{{{}}}", body.join(","))
        }
    }
}
fn digest(v: &Value) -> String {
    let s = canon(v);
    let (mut a, mut b) = (0x811c_9dc5u32, 0x050c_5d1fu32);
    for c in s.encode_utf16() {
        let c = u32::from(c);
        a = (a ^ c).wrapping_mul(0x0100_0193);
        b = (b ^ c).wrapping_mul(0x0100_0193) ^ (b >> 15);
    }
    format!("{a:08x}{b:08x}")
}
fn to<T: serde::Serialize>(x: T) -> Value {
    serde_json::to_value(x).unwrap()
}
#[track_caller]
fn same(ours: &Value, js: &Value, what: &str) {
    assert_eq!(canon(ours), canon(js), "{what}");
}
fn word(w: Option<&str>) -> Value {
    w.map_or(Value::Null, Value::from)
}
fn i(v: &Value) -> i64 {
    v.as_f64().unwrap() as i64
}

#[test]
fn units_roster_and_armies() {
    let f = fixture("law.json");
    for c in f["units"].as_array().unwrap() {
        let out = law::make_unit(i(&c["id"]), c["king"] == true, c["ranged"] == true);
        same(&to(out), &c["out"], &format!("makeUnit {c}"));
    }
    same(&to(law::kg_roster()), &f["roster"], "roster");
    same(&to(law::kg_kings()), &f["kings"], "kings");
    same(&to(law::kg_center_out()), &f["centerOut"], "centerOut");
    for c in f["armies"].as_array().unwrap() {
        let budget = i(&c["budget"]);
        same(&word(law::army_refusal(&c["army"], budget)), &c["refusal"], &format!("armyRefusal {c}"));
        if !c["cost"].is_null() {
            let ids: Vec<i64> = c["army"].as_array().unwrap().iter().map(i).collect();
            assert_eq!(law::army_cost(&ids), i(&c["cost"]), "{c}");
            let rec: Vec<bool> = [0, 31, 128, 39, 999].iter().map(|&id| law::can_recruit(&ids, id, budget)).collect();
            same(&to(rec), &c["recruit"], "canRecruit");
        }
    }
    let mut n = 0;
    for c in f["autofill"].as_array().unwrap() {
        let ids: Vec<i64> = c["start"].as_array().unwrap().iter().map(i).collect();
        let mut src = source(&c["src"], i(&c["seed"]));
        same(&to(law::auto_fill(&ids, i(&c["budget"]), &mut *src)), &c["out"], &format!("autoFill {c}"));
        n += 1;
    }
    assert!(n > 50);
}

#[test]
fn draws_rounding_and_blows() {
    let f = fixture("law.json");
    for (k, v) in [0u32, 1, 1 << 31, 0xffff_ffff, 12_345_678].iter().enumerate() {
        let mut src = || f64::from(*v);
        assert_eq!(hex(law::next_double(&mut Checked::new(&mut src)).unwrap()), f["nextDouble"][k]);
    }
    for c in f["roundDiv"].as_array().unwrap() {
        assert_eq!(law::round_div(i(&c[0]), i(&c[1])), i(&c[2]), "{c}");
    }
    for c in f["blows"].as_array().unwrap() {
        let u = f64::from_bits(u64::from_str_radix(c[1].as_str().unwrap(), 16).unwrap());
        assert_eq!(law::blow_roll(i(&c[0]), u), i(&c[2]), "{c}");
    }
    for c in f["warningsArmAt"].as_array().unwrap() {
        assert_eq!(law::warnings_arm_at(i(&c[0])), i(&c[1]));
    }
}

#[test]
fn boards_paths_and_sight() {
    let f = fixture("law.json");
    for m in f["maps"].as_array().unwrap() {
        let mut src = rng(i(&m["seed"]));
        let map = law::build_map(&mut Checked::new(&mut src)).unwrap();
        if !m["full"].is_null() {
            same(&to(&map), &m["full"], "buildMap full");
        }
        assert_eq!(digest(&to(&map)), m["h"], "buildMap {}", m["seed"]);
        assert_eq!(map.layout, m["layout"]);
        assert_eq!(law::map_is_playable(&map.tiles), m["playable"] == true);
        if let Some(paths) = m["paths"].as_array() {
            for p in paths {
                assert_eq!(digest(&to(law::path_map(&map.tiles, i(&p[0]), i(&p[1])))), p[2], "pathMap {p}");
            }
            let mut pick = rng(i(&m["seed"]) - 5000 + 77);
            for _ in 0..6 {
                pick();
                pick();
            }
            let mut los = String::new();
            for _ in 0..120 {
                let a: Vec<i64> = [15.0, 13.0, 15.0, 13.0].iter().map(|m| (pick() % m) as i64).collect();
                los.push(if law::has_line_of_sight(&map.tiles, a[0], a[1], a[2], a[3]) { '1' } else { '0' });
            }
            assert_eq!(los, m["los"], "hasLineOfSight {}", m["seed"]);
        }
    }
    let mut zero = || 0.0;
    same(&to(law::build_map(&mut Checked::new(&mut zero)).unwrap()), &f["openField"], "open field");
    for c in f["newGambit"].as_array().unwrap() {
        let mut src = source(&c["src"], i(&c["seed"]));
        let st = law::new_gambit(&c["armies"], &mut *src, c.get("potions"), c.get("budgets"));
        same(&st.map_or(Value::Null, |s| Value::from(digest(&to(s)))), &c["out"], &format!("newGambit {c}"));
    }
}

#[test]
fn whole_games_through_gambit_act() {
    let games = fixture("games.json");
    let mut steps = 0;
    for g in games.as_array().unwrap() {
        let seed = i(&g["seed"]);
        let mut src = rng(seed);
        let mut st = law::new_gambit(&g["armies"], &mut src, Some(&g["potions"]), Some(&g["budgets"])).unwrap();
        if !g["startFull"].is_null() {
            same(&to(&st), &g["startFull"], "start");
        }
        assert_eq!(digest(&to(&st)), g["start"], "game {seed} start");
        for (k, rec) in g["steps"].as_array().unwrap().iter().enumerate() {
            let mut broken = rec["src"].as_str().map(bad);
            let rand: &mut dyn FnMut() -> f64 = match &mut broken {
                Some(b) => &mut **b,
                None => &mut src,
            };
            let cmd = &rec["cmd"];
            let whole = |k: &str| cmd[k].as_f64().is_some_and(|x| x.fract() == 0.0 && x.abs() < 1e9);
            // reach_path takes a cell; the JS's fraction or huge column (an illegal command) is no cell
            if let Some(path) = rec.get("path").filter(|_| whole("col") && whole("row")) {
                let p = law::piece_by_id(&st.pieces, i(&cmd["piece"])).unwrap().clone();
                same(&to(law::reach_path(&st, &p, i(&cmd["col"]), i(&cmd["row"]))), path, "reachPath");
            }
            let out = if rec["op"] == "fin" {
                law::finish_turn(&st, rand)
            } else {
                law::gambit_act(&st, i(&rec["side"]), &rec["cmd"], rand)
            };
            let at = format!("game {seed} step {k} {rec}");
            match out {
                Step::Refused(w) => assert_eq!(Value::from(w), rec["refused"], "{at}"),
                Step::Taken { state, events } => {
                    assert!(rec.get("refused").is_none(), "{at}: took it");
                    let ev = to(&events);
                    if rec["ev"].is_string() {
                        assert_eq!(digest(&ev), rec["ev"], "{at} events {ev}");
                    } else {
                        same(&ev, &rec["ev"], &at);
                    }
                    assert_eq!(digest(&to(&state)), rec["h"], "{at} state");
                    st = state;
                }
            }
            steps += 1;
        }
        assert_eq!(digest(&to(&st)), g["end"]);
        same(&to(st.over), &g["over"], "over");
        if !g["endFull"].is_null() {
            same(&to(&st), &g["endFull"], "end");
        }
    }
    assert!(steps > 3000, "{steps}");
}

fn tier_named(key: &str) -> GambitTier {
    *GAMBIT_TIERS.iter().find(|t| t.key == key).unwrap()
}

#[test]
fn tiers_crowns_and_regular_steps() {
    let f = fixture("regulars.json");
    for c in f["tiers"].as_array().unwrap() {
        assert_eq!(patrons::tier_for(i(&c[0])).key, c[1], "{c}");
    }
    for c in f["crowns"].as_array().unwrap() {
        assert_eq!(session::regular_crown(i(&c[0]), c[1].as_str().unwrap()), c[2], "{c}");
    }
    let chairs: Vec<RegularChair> = f["regulars"]["in"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| RegularChair { name: r["name"].as_str().unwrap().into(), seed: i(&r["seed"]), chair: i(&r["chair"]) })
        .collect();
    let got: Vec<Value> = session::gambit_regulars(&chairs).iter().map(|(r, t)| json!([r.name, t.key])).collect();
    same(&Value::from(got), &f["regulars"]["out"], "gambitRegulars");
    for c in f["crownIndex"].as_array().unwrap() {
        assert_eq!(session::crown_index(c[0].as_str()) as i64, i(&c[1]));
    }
    for c in f["stakeOf"].as_array().unwrap() {
        assert_eq!(
            session::stake_of(&tier_named(c[0].as_str().unwrap()), c[1].as_f64().unwrap()),
            c[2].as_f64().unwrap()
        );
    }
    let base: GambitState = serde_json::from_value(f["stepBase"].clone()).unwrap();
    let mut src = rng(77);
    assert_eq!(patrons::deal_regular(&[0, 128], &GAMBIT_TIERS[1], &mut src).unwrap(), base);
    for c in f["steps"].as_array().unwrap() {
        let mut st = base.clone();
        match c["which"].as_str().unwrap() {
            "base" => {}
            "turned" => st.turn = 1,
            "ending" => (st.turn, st.ending) = (1, true),
            _ => (st.turn, st.actions) = (1, 1),
        }
        let tier = GambitTier { blunder: c["tier"].as_f64().unwrap(), ..GAMBIT_TIERS[1] };
        let mut ai = source(&c["ai"], 88);
        let mut game = rng(99);
        let out = patrons::regular_step(&st, 1, &tier, &mut *ai, &mut game)
            .map(|r| json!({ "cmd": r.cmd, "ev": r.events, "h": digest(&to(&r.state)) }));
        same(&out.unwrap_or(Value::Null), &c["out"], &format!("regularStep {c}"));
    }
}

#[test]
fn evenings_against_regulars() {
    let f = fixture("regulars.json");
    let mut ticks = 0;
    for rec in f["sessions"].as_array().unwrap() {
        let g = i(&rec["g"]);
        let seed = i(&rec["seed"]);
        let army: Vec<i64> = rec["army"].as_array().unwrap().iter().map(i).collect();
        let tier = *patrons::tier_for(seed);
        let mut s = GambitTableSession::new(
            &army,
            &format!("Reg{g}"),
            seed,
            tier,
            rec["stake"].as_f64().unwrap(),
            Box::new(rng(64000 + g)),
            1000.0,
        );
        assert_eq!(digest(&Value::from(s.drain())), rec["init"], "session {g} init");
        for t in rec["ticks"].as_array().unwrap() {
            let now = t["now"].as_f64().unwrap();
            if let Some(cmd) = t.get("cmd") {
                same(&word(s.act(cmd, now)), &t["ret"], &format!("session {g} act {t}"));
            } else if t.get("forfeit").is_some() {
                s.forfeit(now);
            } else {
                s.tick(now);
            }
            let ev = Value::from(s.drain());
            assert_eq!(digest(&ev), t["ev"], "session {g} at {now}: {ev}");
            same(&to(s.turn_of()), &t["turn"], "turnOf");
            if let Some(full) = t.get("full") {
                same(&to(&s.state), full, "session state");
            }
            ticks += 1;
        }
        let over = s.over.map(|o| json!({ "winner": o.winner, "by": o.by }));
        same(&over.unwrap_or(Value::Null), &rec["over"], "over");
        let settle = s.settlement().map(|x| json!({ "pay": x.pay, "net": x.net }));
        same(&settle.unwrap_or(Value::Null), &rec["settlement"], "settlement");
        same(&s.state.as_ref().map_or(Value::Null, |st| Value::from(digest(&to(st)))), &rec["state"], "state");
    }
    assert!(ticks > 2000, "{ticks}");
}

#[test]
fn the_nights_book() {
    let f = fixture("regulars.json");
    let mut book = Book::default();
    for op in f["book"].as_array().unwrap() {
        let (key, day, name) = (op["key"].as_str().unwrap(), i(&op["day"]), op["name"].as_str().unwrap());
        book = session::gambit_purses_after(&book, key, day, name, op["net"].as_f64().unwrap());
        assert_eq!(serde_json::to_string(&book).unwrap(), op["book"].as_str().unwrap(), "{op}");
        assert_eq!(session::gambit_night_paid(&book, key, day, name), i(&op["paid"]));
        let tier = &GAMBIT_TIERS[i(&op["tier"]) as usize];
        assert_eq!(session::gambit_night_left(&book, key, day, name, tier), i(&op["left"]));
    }
    for c in f["restore"].as_array().unwrap() {
        let raw: OrderedJson = serde_json::from_str(c["raw"].as_str().unwrap()).unwrap();
        let out = session::gambit_purses_restore(&raw);
        assert_eq!(serde_json::to_string(&out).unwrap(), c["out"].as_str().unwrap(), "{c}");
    }
    for c in f["restoreBooks"].as_array().unwrap() {
        let raw: OrderedJson = serde_json::from_str(c["raw"].as_str().unwrap()).unwrap();
        let after = session::gambit_purses_after(&session::gambit_purses_restore(&raw), "a", 1, "x", 5.0);
        assert_eq!(serde_json::to_string(&after).unwrap(), c["after"].as_str().unwrap(), "{c}");
    }
}

fn mutate(base: &Value, path: &[Value], del: bool, val: &Value) -> Value {
    let mut f = base.clone();
    let mut o = &mut f;
    for k in &path[..path.len() - 1] {
        o = match k {
            Value::String(s) => &mut o[s.as_str()],
            k => &mut o[k.as_u64().unwrap() as usize],
        };
    }
    match (path.last().unwrap(), del) {
        (Value::String(s), true) => {
            o.as_object_mut().unwrap().remove(s);
        }
        (k, true) => {
            o.as_array_mut().unwrap().remove(k.as_u64().unwrap() as usize);
        }
        (Value::String(s), false) => o[s.as_str()] = val.clone(),
        (k, false) => o[k.as_u64().unwrap() as usize] = val.clone(),
    }
    f
}

#[test]
fn the_wire_and_the_guests_eye() {
    let f = fixture("wire.json");
    for c in f["ins"].as_array().unwrap() {
        same(&table::valid_gambit_in(&c["m"]).unwrap_or(Value::Null), &c["out"], &format!("validGambitIn {c}"));
    }
    let bases = f["bases"].as_array().unwrap();
    for (b, ok) in bases.iter().zip(f["baseValid"].as_array().unwrap()) {
        assert_eq!(Value::from(table::valid_gambit_out(b)), *ok);
    }
    let mut n = 0;
    for m in f["muts"].as_array().unwrap() {
        let frame = mutate(&bases[i(&m["b"]) as usize], m["p"].as_array().unwrap(), m["del"] == true, &m["val"]);
        assert_eq!(Value::from(table::valid_gambit_out(&frame)), m["out"], "validGambitOut {m}");
        let game = &frame["state"]["game"];
        let st = if game.is_object()
            || game.is_array()
            || game.as_bool() == Some(true)
            || game.as_f64().is_some_and(|x| x != 0.0)
            || game.as_str().is_some_and(|s| !s.is_empty())
        {
            Value::from(table::valid_gambit_state(game))
        } else {
            Value::Null
        };
        assert_eq!(st, m["st"], "validGambitState {m}");
        n += 1;
    }
    assert!(n > 1000);
    for c in f["extraOut"].as_array().unwrap() {
        assert_eq!(Value::from(table::valid_gambit_out(&c["m"])), c["out"], "{c}");
    }
    for c in f["flips"].as_array().unwrap() {
        if !c["in"].is_null() {
            let st: GambitState = serde_json::from_value(c["in"].clone()).unwrap();
            same(&to(table::flip_gambit_state(&st)), &c["out"], "flipGambitState");
        }
        let evs: Vec<Value> = c["ev"].as_array().unwrap().iter().map(table::flip_gambit_event).collect();
        same(&Value::from(evs), &c["evOut"], "flipGambitEvent");
    }
    for c in f["unflip"].as_array().unwrap() {
        same(&table::unflip_command(&c[0]), &c[1], "unflipCommand");
    }
    for c in f["stakes"].as_array().unwrap() {
        assert_eq!(Value::from(gambit_stake_ok(&c[0])), c[1], "{c}");
    }
    for c in f["receipts"].as_array().unwrap() {
        same(&read_gambit_receipt(&c[0]).unwrap_or(Value::Null), &c[1], &format!("readGambitReceipt {c}"));
    }
}

#[test]
fn remote_tables_and_sessions() {
    let f = fixture("remote.json");
    let frames = f["frames"].as_array().unwrap();
    let dealt = i(&f["dealt"]) as usize;
    for seat in f["seats"].as_array().unwrap() {
        let who = seat["who"].as_str().unwrap();
        let side = i(&seat["side"]);
        let watch = seat["watch"] == true;
        let mut t = RemoteGambitTable::new(Some(who));
        let sent = Rc::new(RefCell::new(Vec::<Value>::new()));
        let mut session: Option<RemoteGambitSession> = None;
        let mut local = 20_000.0;
        for (k, (frame, e)) in frames.iter().zip(seat["log"].as_array().unwrap()).enumerate() {
            let at = format!("{who} frame {k}");
            let events = t.apply(frame, local);
            assert_eq!(t.seat(), i(&e["seat"]), "{at}");
            assert_eq!(json!([t.ready(0), t.ready(1)]), e["ready"], "{at}");
            same(&to(t.clock_left(local + 300.0)), &e["clock"], &at);
            same(&t.other().get("id").cloned().unwrap_or(Value::Null), &e["other"], &at);
            let game = &frame["state"]["game"];
            match &mut session {
                None if game.is_object() => {
                    let st: GambitState = serde_json::from_value(game.clone()).unwrap();
                    let log = Rc::clone(&sent);
                    session = Some(RemoteGambitSession::new(
                        side,
                        &st,
                        frame["state"]["gameNo"].as_f64().unwrap(),
                        Box::new(move |c| {
                            log.borrow_mut().push(c.clone());
                            log.borrow().len() % 7 != 3
                        }),
                        Box::new(|| true),
                        local,
                        watch,
                        k != dealt,
                    ));
                }
                Some(s) => s.feed(events, &frame["state"]),
                None => {}
            }
            if let Some(s) = &mut session {
                if let Some(cmd) = e.get("cmd") {
                    same(&word(s.act(cmd, local)), &e["ret"], &format!("{at} act"));
                }
                for dt in [100.0, 300.0, 600.0] {
                    s.tick(local + dt);
                }
                let ev = Value::from(s.drain());
                assert_eq!(digest(&ev), e["ev"], "{at} events {ev}");
                same(&to(s.turn_of()), &e["turn"], &at);
                assert_eq!(digest(&to(&s.state)), e["state"], "{at} state");
                same(&to(s.settlement().map(|_| json!({ "pay": 0, "net": 0 }))), &e["settle"], &at);
                assert_eq!(s.held.len() as i64, i(&e["held"]), "{at} held");
            }
            local += 700.0;
        }
        if let Some(s) = &mut session {
            for (dt, want) in [1000.0, 3000.0, 4000.0, 6000.0].iter().zip(seat["tail"].as_array().unwrap()) {
                s.tick(local + dt);
                same(&Value::from(s.drain()), want, &format!("{who} tail"));
            }
            s.forfeit(local);
            let over = s.over.as_ref().map(|o| json!({ "winner": o.winner, "by": o.by, "how": o.how }));
            same(&over.unwrap_or(Value::Null), &seat["over"], "over");
        }
        same(&Value::from(sent.borrow().clone()), &seat["sent"], &format!("{who} sent"));
        assert_eq!(t.skew, seat["skew"].as_f64().unwrap());
        same(&to(&t.error), &seat["error"], "error");
    }
    let mut tb = RemoteGambitTable::new(Some("x"));
    let r = &f["refusal"];
    same(&Value::from(tb.apply(&json!({ "table": 0, "error": "stale", "now": 500 }), 200.0)), &r["ev"], "refusal");
    same(&to(&tb.error), &r["error"], "error");
    assert_eq!(tb.skew, r["skew"].as_f64().unwrap());
    assert_eq!(tb.seat(), i(&r["seat"]));
    same(&to(tb.clock_left(0.0)), &r["clock"], "clock");
    let last = frames.last().unwrap();
    let st: GambitState = serde_json::from_value(frames[dealt]["state"]["game"].clone()).unwrap();
    let mut s2 = RemoteGambitSession::new(
        1,
        &st,
        frames[dealt]["state"]["gameNo"].as_f64().unwrap(),
        Box::new(|_| true),
        Box::new(|| true),
        0.0,
        false,
        false,
    );
    let mut told = last["state"].clone();
    told["game"] = Value::Null;
    s2.feed(vec![], &told);
    s2.tick(10.0);
    s2.tick(5000.0);
    same(&Value::from(s2.drain()), &f["told"]["ev"], "told");
}
