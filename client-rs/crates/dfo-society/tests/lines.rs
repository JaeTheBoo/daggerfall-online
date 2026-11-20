//! The living world's lines, meetings and ways against the JS: every case in conformance/fixtures/society_lines.
//! Run `node conformance/society_lines.fixture.mjs` in client-rs first (the fixtures are not kept in git).
//! Floats are compared as JS prints them, so a match is bit for bit.

use dfo_sheet::js::{max, min, number_to_string, string_to_number};
use dfo_society::jstext::js_len;
use dfo_society::lw_beyond_ways::*;
use dfo_society::lw_lines::*;
use dfo_society::lw_living_switch::*;
use dfo_society::lw_meetups::*;
use dfo_society::lw_port_crews::*;
use dfo_society::lw_quarry::*;
use dfo_society::lw_town_paths::*;
use dfo_society::lw_watched_origin::*;
use dfo_society::lw_ways::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

fn load(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society_lines").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|_| {
        panic!("{name} missing: run `node conformance/society_lines.fixture.mjs` in client-rs first")
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A float as JS prints it.
fn f(n: f64) -> Value {
    Value::String(number_to_string(n))
}

/// A fixture float: written as JS prints it, or a plain JSON number.
fn num(v: &Value) -> f64 {
    match v {
        Value::String(s) => string_to_number(s),
        Value::Null => f64::NAN,
        v => v.as_f64().unwrap_or_else(|| panic!("not a number: {v}")),
    }
}

fn int(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| panic!("not an integer: {v}"))
}

fn st(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("not a string: {v}"))
}

fn opt_str(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

fn arr(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("not an array: {v}"))
}

/// Two JSON values alike: numbers by value (0 and -0 alike).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

macro_rules! check {
    ($got:expr, $want:expr, $($ctx:tt)*) => {{
        let (g, w): (Value, Value) = ($got, $want.clone());
        assert!(same(&g, &w), "{}\n  rust: {}\n  js:   {}", format!($($ctx)*), g, w);
    }};
}

// ─── LINES ────────────────────────────────────────────────────────────────────────────────────────────────────────────

fn pool_j(p: Pool) -> Value {
    json!(p)
}

fn acts_j(a: Acts) -> Value {
    Value::Array(
        a.iter()
            .map(|act| {
                Value::Array(
                    act.iter().map(|l| json!([["by", l.by.to_string()], ["text", l.text], ["loud", l.loud]])).collect(),
                )
            })
            .collect(),
    )
}

fn keyed_j<T: Copy>(t: Keyed<T>, each: impl Fn(T) -> Value) -> Value {
    Value::Array(t.iter().map(|(k, v)| json!([k, each(*v)])).collect())
}

fn ctx_of(v: &Value) -> Vec<(String, String)> {
    v.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), st(v).to_string())).collect()).unwrap_or_default()
}

fn pairs(c: &[(String, String)]) -> Vec<(&str, &str)> {
    c.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

fn news_item(v: &Value) -> NewsItem {
    let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    NewsItem {
        kind: s("kind"),
        dive: b("dive"),
        helped: b("helped"),
        seen: b("seen"),
        sea: b("sea"),
        watch: b("watch"),
        kin: b("kin"),
        chapter: b("chapter"),
        econ: b("econ"),
        carried: b("carried"),
        who: s("who"),
        foe: s("foe"),
        place: s("place"),
        house: v.get("house").and_then(opt_str),
        guild: v.get("guild").and_then(opt_str),
        from: v.get("from").and_then(opt_str),
    }
}

#[test]
fn lines_tables() {
    let fx = load("lines.json");
    let t = &fx["tables"];
    let pools: [(&str, Pool); 14] = [
        ("TOWN_TALKS", TOWN_TALKS),
        ("MORNING_TALKS", MORNING_TALKS),
        ("DAY_TALKS", DAY_TALKS),
        ("EVENING_TALKS", EVENING_TALKS),
        ("NIGHT_TALKS", NIGHT_TALKS),
        ("LIVING_KEEPSAKE", LIVING_KEEPSAKE),
        ("ROAD_TALKS", ROAD_TALKS),
        ("CAMP_TALKS", CAMP_TALKS),
        ("ROAD_PASS_SCRIPTS", ROAD_PASS_SCRIPTS),
        ("ROAD_PASS_WARNINGS", ROAD_PASS_WARNINGS),
        ("DIED_NEWS", DIED_NEWS),
        ("HOME_NEWS", HOME_NEWS),
        ("ROUTED_NEWS", ROUTED_NEWS),
        ("HELD_NEWS", HELD_NEWS),
    ];
    for (name, p) in pools {
        check!(pool_j(p), t[name], "{name}");
    }
    let keyed_pools: [(&str, Keyed<Pool>); 13] = [
        ("JOB_TALKS", JOB_TALKS),
        ("WEATHER_TALKS", WEATHER_TALKS),
        ("ROOM_TALKS", ROOM_TALKS),
        ("ROAD_NEWS", ROAD_NEWS),
        ("DIVE_NEWS", DIVE_NEWS),
        ("SLAIN_NEWS", SLAIN_NEWS),
        ("KILLED_NEWS", KILLED_NEWS),
        ("HELPED_NEWS", HELPED_NEWS),
        ("SEA_NEWS", SEA_NEWS),
        ("KIN_NEWS", KIN_NEWS),
        ("CHAPTER_NEWS", CHAPTER_NEWS),
        ("CHAPTER_EVENT_NEWS", CHAPTER_EVENT_NEWS),
        ("TOWN_ECON_NEWS", TOWN_ECON_NEWS),
    ];
    for (name, p) in keyed_pools {
        check!(keyed_j(p, pool_j), t[name], "{name}");
    }
    let words: [(&str, Words); 8] = [
        ("BAND_WARNINGS", BAND_WARNINGS),
        ("MINSTREL_SONGS", MINSTREL_SONGS),
        ("PATROL_HALT_LINES", PATROL_HALT_LINES),
        ("CARRIED_OPENERS", CARRIED_OPENERS),
        ("STALL_CRIES", STALL_CRIES),
        ("BEGGAR_CRIES", BEGGAR_CRIES),
        ("DRINKING_SONGS", DRINKING_SONGS),
        ("NEWS_CRIES", NEWS_CRIES),
    ];
    for (name, w) in words {
        check!(json!(w), t[name], "{name}");
    }
    let keyed_words: [(&str, Keyed<Words>); 6] = [
        ("ROAD_GREETINGS", ROAD_GREETINGS),
        ("COMPANY_GREETINGS", COMPANY_GREETINGS),
        ("LIVING_GREETINGS", LIVING_GREETINGS),
        ("WATCH_GREETINGS", WATCH_GREETINGS),
        ("HEARD_GREETINGS", HEARD_GREETINGS),
        ("WATCH_CALLS", WATCH_CALLS),
    ];
    for (name, w) in keyed_words {
        check!(keyed_j(w, |v| json!(v)), t[name], "{name}");
    }
    check!(keyed_j(TOKEN_FALLBACK, |v| json!(v)), t["TOKEN_FALLBACK"], "TOKEN_FALLBACK");
    let acts: [(&str, Acts); 15] = [
        ("QUARREL_SCRIPTS", QUARREL_SCRIPTS),
        ("BREAK_UP_LINES", BREAK_UP_LINES),
        ("HAGGLE_SCRIPTS", HAGGLE_SCRIPTS),
        ("PLEA_SCRIPTS", PLEA_SCRIPTS),
        ("MORNING_WATCH_WORDS", MORNING_WATCH_WORDS),
        ("WATCH_WORDS", WATCH_WORDS),
        ("WATCH_BUYS", WATCH_BUYS),
        ("BEGGAR_WORDS", BEGGAR_WORDS),
        ("MOVE_ALONG", MOVE_ALONG),
        ("CUTPURSE_SCRIPTS", CUTPURSE_SCRIPTS),
        ("CHASE_LINES", CHASE_LINES),
        ("GOT_AWAY_LINES", GOT_AWAY_LINES),
        ("DICE_SCRIPTS", DICE_SCRIPTS),
        ("SERMON_SCRIPTS", SERMON_SCRIPTS),
        ("FLIRT_SCRIPTS", FLIRT_SCRIPTS),
    ];
    for (name, a) in acts {
        check!(acts_j(a), t[name], "{name}");
    }
    check!(keyed_j(CHALLENGE_SCRIPTS, acts_j), t["CHALLENGE_SCRIPTS"], "CHALLENGE_SCRIPTS");
    check!(keyed_j(GATE_SCRIPTS, acts_j), t["GATE_SCRIPTS"], "GATE_SCRIPTS");
    check!(json!(THE_DIVINES), t["THE_DIVINES"], "THE_DIVINES");
    let hours: Vec<Value> = WATCH_HOURS.iter().map(|(h, w)| json!([h.to_string(), w])).collect();
    check!(Value::Array(hours), t["WATCH_HOURS"], "WATCH_HOURS");
    // every table the fixture wrote is held here
    assert_eq!(t.as_object().map(|o| o.len()), Some(61), "tables written");

    let c = &fx["consts"];
    assert_eq!(c["MINSTREL_EVERY_MIN"].as_f64(), Some(MINSTREL_EVERY_MIN));
    assert_eq!(c["MINSTREL_UP_MIN"].as_f64(), Some(MINSTREL_UP_MIN));
    assert_eq!(c["CHAPTER_NEWS_DAYS"].as_u64(), Some(u64::from(CHAPTER_NEWS_DAYS)));
    assert_eq!(c["TOWN_ECON_NEWS_DAYS"].as_u64(), Some(u64::from(TOWN_ECON_NEWS_DAYS)));
    assert_eq!(c["NEWS_SHARE"].as_f64(), Some(NEWS_SHARE));
    assert_eq!(c["CARRIED_SHARE"].as_f64(), Some(CARRIED_SHARE));
}

#[test]
fn lines_fill_and_words() {
    let fx = load("lines.json");
    let ctxs: Vec<Vec<(String, String)>> = arr(&fx["ctxs"]).iter().map(ctx_of).collect();
    for (i, case) in arr(&fx["fills"]).iter().enumerate() {
        let ctx = &ctxs[i % ctxs.len()];
        let text = st(&case[0]);
        check!(json!(fill_line(text, &pairs(ctx))), case[1], "fill {text:?} ctx {}", i % ctxs.len());
    }
    for case in arr(&fx["foes"]) {
        let (name, n) = (st(&case["name"]), num(&case["n"]));
        check!(json!(foe_word(name, n)), case["w"], "foe {name:?} {n}");
    }
    for case in arr(&fx["rooms"]) {
        check!(json!(room_kind_of(num(&case[0]))), case[1], "room {}", case[0]);
    }
    for case in arr(&fx["firstNames"]) {
        check!(json!(first_name_of(st(&case[0]))), case[1], "first name {}", case[0]);
    }
    for case in arr(&fx["minstrels"]) {
        let (id, t) = (st(&case["id"]), num(&case["t"]));
        check!(json!(minstrel_line(id, t, &[("place", "Shornhelm")])), case["line"], "minstrel {id:?} {t}");
    }
    for case in arr(&fx["bands"]) {
        let rep = num(&case["rep"]);
        let known = case["known"].as_bool().unwrap_or(false);
        check!(json!(watch_band(rep, known)), case["band"], "band {rep} {known}");
    }
}

#[test]
fn lines_picks_and_news() {
    let fx = load("lines.json");
    for case in arr(&fx["picks"]) {
        let seed = case["seed"].as_u64().unwrap_or(0) as u32;
        let o = &case["o"];
        let script = if o.is_null() {
            pick_script(seed, &ScriptAsk::default())
        } else {
            let jobs: Vec<&str> = arr(&o["jobs"]).iter().map(st).collect();
            let ask = ScriptAsk {
                jobs: &jobs,
                weather: o["weather"].as_str(),
                hour: num(&o["hour"]),
                road: o["road"].as_str(),
                room: o["room"].as_str(),
            };
            pick_script(seed, &ask)
        };
        check!(json!(script), case["script"], "pick {seed} {o}");
    }
    let lists: Vec<Vec<NewsItem>> =
        arr(&fx["newsLists"]).iter().map(|l| arr(l).iter().map(news_item).collect()).collect();
    for case in arr(&fx["news"]) {
        let seed = case["seed"].as_u64().unwrap_or(0) as u32;
        let list = &lists[int(&case["list"]) as usize];
        let told = news_script(seed, list);
        let item = told.as_ref().and_then(|t| list.iter().position(|i| *i == t.item));
        check!(json!(item), case["item"], "news item {seed}");
        check!(json!(told.map(|t| t.script)), case["script"], "news script {seed}");
    }
}

// ─── MEETUPS ──────────────────────────────────────────────────────────────────────────────────────────────────────────

fn talker(people: &[Value], i: &Value) -> Talker {
    let p = &people[int(i) as usize];
    Talker { id: st(&p["id"]).into(), name: st(&p["name"]).into(), job: st(&p["job"]).into() }
}

fn circle_of(people: &[Value], c: &Value) -> Circle {
    Circle {
        members: arr(&c["members"]).iter().map(|i| talker(people, i)).collect(),
        seed: c["seed"].as_u64().unwrap_or(0) as u32,
        start: num(&c["start"]),
        end: num(&c["end"]),
        from: num(&c["from"]),
        index: int(&c["index"]) as usize,
    }
}

fn circle_j(people: &[Value], c: &Circle) -> Value {
    let idx = |t: &Talker| people.iter().position(|p| p["id"] == t.id.as_str()).map(|i| i as i64).unwrap_or(-1);
    json!({
        "members": c.members.iter().map(idx).collect::<Vec<_>>(),
        "seed": c.seed, "start": f(c.start), "end": f(c.end), "from": f(c.from), "index": c.index,
    })
}

fn line_ctx(v: &Value) -> LineCtx {
    let s = |k: &str| v.get(k).and_then(opt_str);
    LineCtx {
        town: s("town"),
        region: s("region"),
        place: s("place"),
        places: v
            .get("places")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|p| st(p).to_string()).collect())
            .unwrap_or_default(),
        weather: s("weather"),
        road: s("road"),
        news: v.get("news").and_then(Value::as_array).map(|a| a.iter().map(news_item).collect()).unwrap_or_default(),
        player: s("player"),
        room: s("room"),
    }
}

#[test]
fn meetups_rounds_and_deals() {
    let fx = load("meetups.json");
    let c = &fx["consts"];
    for (k, v) in [
        ("ROUND_S", ROUND_S),
        ("GATHER_BEAT_S", GATHER_BEAT_S),
        ("SLOT_LINES", SLOT_LINES),
        ("CLOSE_S", CLOSE_S),
        ("TALK_SHARE", TALK_SHARE),
        ("CIRCLE_APART", CIRCLE_APART),
        ("CIRCLE_OUT", CIRCLE_OUT),
        ("SPACE_M", SPACE_M),
        ("SPACE_STEP_M", SPACE_STEP_M),
        ("SPACE_FAR_M", SPACE_FAR_M),
        ("FACE_M", FACE_M),
        ("STAND_BEARINGS", STAND_BEARINGS as f64),
        ("STAND_SOUND_M", STAND_SOUND_M),
        ("STAND_MARGIN_M", STAND_MARGIN_M),
        ("ALONE_NEED_M", ALONE_NEED_M),
        ("ALONE_FAR_M", ALONE_FAR_M),
    ] {
        assert_eq!(c[k].as_f64(), Some(v), "{k}");
    }
    check!(json!([OPEN_S.0, OPEN_S.1]), c["OPEN_S"], "OPEN_S");
    check!(json!([PAUSE_S.0, PAUSE_S.1]), c["PAUSE_S"], "PAUSE_S");
    check!(f(line_minutes(0.4)), c["lineMinutes"], "lineMinutes");

    for case in arr(&fx["rounds"]) {
        let r = spot_round(st(&case["key"]), num(&case["t"]), num(&case["rm"]));
        check!(
            json!([f(r.round), f(r.start), f(r.end)]),
            json!([case["round"], case["start"], case["end"]]),
            "round {case}"
        );
    }
    let people = arr(&fx["people"]);
    for case in arr(&fx["spots"]) {
        let present: Vec<Present> = arr(&case["present"])
            .iter()
            .map(|p| Present { who: talker(people, &p["who"]), t0: num(&p["t0"]), t1: num(&p["t1"]) })
            .collect();
        let got = spot_circles(st(&case["key"]), &present, num(&case["t"]), num(&case["rm"]));
        let got: Vec<Value> = got.iter().map(|c| circle_j(people, c)).collect();
        check!(Value::Array(got), case["circles"], "spot {}", case["key"]);
    }
}

#[test]
fn meetups_talk() {
    let fx = load("meetups.json");
    let people = arr(&fx["people"]);
    let ctxs: Vec<LineCtx> = arr(&fx["ctxs"]).iter().map(line_ctx).collect();
    let mut said_lines = 0;
    for (n, case) in arr(&fx["talks"]).iter().enumerate() {
        if let Some(bare) = case.get("bare") {
            let circle = Circle {
                members: vec![talker(people, &json!(0)), talker(people, &json!(1))],
                seed: 77,
                start: 100.0,
                end: 102.0,
                from: 100.02,
                index: 0,
            };
            let mut t = 99.9;
            for want in arr(&bare["lines"]) {
                check!(json!(circle_line(&circle, t, 0.0226, &ctxs[1], None).map(|l| l.text)), want, "bare {t}");
                t += 0.03;
            }
            assert_eq!(exchange_at(&circle, 100.5, 0.0), None);
            assert_eq!(exchange_at(&circle, 100.5, f64::NAN), None);
            assert!(circle_slots(&circle, f64::NAN).is_empty());
            continue;
        }
        let circle = circle_of(people, &case["circle"]);
        let line_min = num(&case["lineMin"]);
        let ctx = &ctxs[int(&case["ctx"]) as usize];
        let slots = circle_slots(&circle, line_min);
        check!(json!(slots.iter().map(|s| f(*s)).collect::<Vec<_>>()), case["slots"], "slots {n}");
        let spoken: Vec<bool> = (0..slots.len()).map(|k| slot_spoken(&circle, k)).collect();
        check!(json!(spoken), case["spoken"], "spoken {n}");
        let mut memo = ExchangeMemo::new();
        for line in arr(&case["lines"]) {
            let t = num(&line["t"]);
            let at = exchange_at(&circle, t, line_min).map(|a| json!({ "k": a.k, "s": f(a.s) }));
            check!(json!(at), line["at"], "at {n} {t}");
            let said = circle_line(&circle, t, line_min, ctx, Some(&mut memo));
            if said.is_some() {
                said_lines += 1;
            }
            let said = said.map(|s| {
                let who = people.iter().position(|p| p["id"] == s.who.id.as_str());
                json!({ "who": who, "text": s.text, "index": s.index, "k": s.k })
            });
            check!(json!(said), line["said"], "said {n} {t}");
        }
    }
    assert!(said_lines > 500, "the talk says something: {said_lines}");
}

/// The fixture's made-up street: a wall east of the spot, a wall south of it, and a post standing in it.
struct FakeStreet {
    wx: f64,
    wz: f64,
    px: f64,
    pz: f64,
    pr: f64,
}

impl Street for FakeStreet {
    fn holds(&self, x: f64, z: f64) -> bool {
        let in_post = (x - self.px) * (x - self.px) + (z - self.pz) * (z - self.pz) < self.pr * self.pr;
        x <= self.wx && z >= self.wz && !in_post
    }
    fn reach(&self, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
        let (dx, dz) = (bx - ax, bz - az);
        let len = (dx * dx + dz * dz).sqrt();
        let mut t = 1.0;
        if bx > self.wx {
            t = min(t, (self.wx - ax) / dx);
        }
        if bz < self.wz {
            t = min(t, (self.wz - az) / dz);
        }
        max(0.0, t) * len
    }
    fn clear(&self, ax: f64, az: f64, bx: f64, bz: f64) -> bool {
        self.holds(ax, az) && self.holds(bx, bz) && self.holds((ax + bx) / 2.0, (az + bz) / 2.0)
    }
}

fn stand_j(p: &Stand) -> Value {
    json!({ "x": f(p.x), "z": f(p.z), "yaw": f(p.yaw) })
}

#[test]
fn meetups_stands() {
    let fx = load("meetups.json");
    let streets = arr(&fx["streets"]);
    for (n, case) in arr(&fx["stands"]).iter().enumerate() {
        let sp = &case["spot"];
        let spot = Spot { x: num(&sp["x"]), z: num(&sp["z"]), key: sp["key"].as_str().map(str::to_owned) };
        let s = &streets[int(&case["street"]) as usize];
        let street = FakeStreet {
            wx: spot.x + num(&s["wx"]),
            wz: spot.z + num(&s["wz"]),
            px: spot.x + num(&s["px"]),
            pz: spot.z + num(&s["pz"]),
            pr: num(&s["pr"]),
        };
        let mut keep = StandKeep::default();
        let shapes: Vec<CircleShape> = arr(&case["shapes"])
            .iter()
            .enumerate()
            .map(|(index, size)| CircleShape { index, size: int(size) as usize })
            .collect();
        for (i, c) in shapes.iter().enumerate() {
            let bare = &case["bare"][i];
            let stands: Vec<Value> = circle_stands(&spot, *c, None).iter().map(stand_j).collect();
            check!(Value::Array(stands), bare["stands"], "bare stands {n}.{i}");
            let (mx, mz) = circle_middle(&spot, *c, None);
            check!(json!([f(mx), f(mz)]), bare["mid"], "bare mid {n}.{i}");
            let own: Vec<Value> = circle_stands(&spot, *c, Some((&street, &mut keep))).iter().map(stand_j).collect();
            check!(Value::Array(own), case["own"][i], "own stands {n}.{i}");
            let (mx, mz) = circle_middle(&spot, *c, Some((&street, &mut keep)));
            check!(json!([f(mx), f(mz)]), case["mids"][i], "mid {n}.{i}");
        }
        let laid = circles_stands(&spot, &shapes, &street, &mut keep);
        let laid_j: Vec<Value> = laid.iter().map(|c| Value::Array(c.iter().map(stand_j).collect())).collect();
        check!(Value::Array(laid_j), case["laid"], "laid {n}");
        let ids: Vec<String> = arr(&case["ids"]).iter().map(|v| st(v).to_string()).collect();
        let beside: HashMap<String, String> =
            arr(&case["beside"]).iter().map(|p| (st(&p[0]).to_string(), st(&p[1]).to_string())).collect();
        let taken: Vec<(f64, f64)> = laid.iter().flatten().map(|p| (p.x, p.z)).collect();
        let alone = alone_stands(&spot, &ids, &taken, &street, &mut keep, Some(&beside));
        let alone_j: Vec<Value> = alone.iter().map(|(id, p)| json!([id, stand_j(p)])).collect();
        check!(Value::Array(alone_j), case["alone"], "alone {n}");
        for (i, id) in ids.iter().enumerate() {
            check!(stand_j(&alone_stand(&spot, id, None)), case["aloneBare"][i], "alone bare {n}.{i}");
            check!(
                stand_j(&alone_stand(&spot, id, Some((&street, &mut keep)))),
                case["aloneOwn"][i],
                "alone own {n}.{i}"
            );
        }
        for b in arr(&case["bearings"]) {
            let (bb, hold) = open_bearing(&spot, &street, &mut keep, num(&b[0]), num(&b[1]));
            check!(json!([f(bb), f(hold)]), json!([b[2], b[3]]), "bearing {n} {b}");
        }
    }
}

// ─── TOWN PATHS ───────────────────────────────────────────────────────────────────────────────────────────────────────

struct Grid {
    width: usize,
    height: usize,
    weights: Vec<f64>,
    bytes: Option<Vec<u8>>,
}

impl NavGrid for Grid {
    fn width(&self) -> usize {
        self.width
    }
    fn height(&self) -> usize {
        self.height
    }
    fn weight_at(&self, gx: i64, gy: i64) -> f64 {
        self.weights.get((gy * self.width as i64 + gx) as usize).copied().unwrap_or(f64::NAN)
    }
    fn grid(&self) -> Option<&[u8]> {
        self.bytes.as_deref()
    }
}

fn cell(v: &Value) -> [i64; 2] {
    [int(&v[0]), int(&v[1])]
}

fn cells_j(c: &[[i64; 2]]) -> Value {
    json!(c)
}

#[test]
fn town_paths() {
    let fx = load("town_paths.json");
    let costs: Vec<Value> = [0.0, 1.0, 4.0, 6.0, 7.0, 12.0, 15.0].iter().map(|w| f(step_cost(*w))).collect();
    check!(Value::Array(costs), fx["stepCost"], "stepCost");
    let mut found = 0;
    for (g, gc) in arr(&fx["grids"]).iter().enumerate() {
        let nav = Grid {
            width: int(&gc["width"]) as usize,
            height: int(&gc["height"]) as usize,
            weights: arr(&gc["weights"]).iter().map(num).collect(),
            bytes: gc["bytes"].as_array().map(|b| b.iter().map(|v| int(v) as u8).collect()),
        };
        let mut scratch = PathScratch::default();
        for (i, case) in arr(&gc["finds"]).iter().enumerate() {
            let (a, b) = (cell(&case["a"]), cell(&case["b"]));
            let mut opts = PathOpts::default();
            if let Some(m) = case["opts"].get("maxExpansions") {
                opts.max_expansions = num(m);
            }
            if let Some(h) = case["opts"].get("hWeight") {
                opts.h_weight = num(h);
            }
            let cells = find_town_path(&nav, &mut scratch, a, b, opts);
            check!(json!(cells.as_deref().map(cells_j)), case["cells"], "find {g}.{i}");
            found += usize::from(cells.is_some());
            let mut search = TownPathSearch::new(&nav, &mut scratch, a, b, opts);
            let mut got = PathStep::Pending;
            for (k, s) in arr(&case["sliced"]).iter().enumerate() {
                if k % 3 == 2 {
                    let far = [nav.width as i64 - 1, nav.height as i64 - 1];
                    find_town_path(&nav, &mut scratch, [0, 0], far, PathOpts::default());
                }
                got = search.step(&nav, &mut scratch, num(&s[0]));
                check!(json!(search.spent), s[1], "slice {g}.{i}.{k}");
            }
            let got = match got {
                PathStep::Found(c) => cells_j(&c),
                PathStep::NoWay => Value::Null,
                PathStep::Pending => json!("wait"),
            };
            check!(got, case["got"], "sliced {g}.{i}");
            if let Some(cells) = &cells {
                let line = path_line(cells);
                let pts: Vec<Value> = line.pts.iter().map(|p| json!([f(p[0]), f(p[1])])).collect();
                let want = json!({ "pts": pts, "len": f(line.len), "cum": line.cum.iter().map(|c| f(*c)).collect::<Vec<_>>() });
                check!(want, case["line"], "line {g}.{i}");
                let ss = [-1.0, 0.0, 0.7, 1.6, 3.3, line.len / 2.0, line.len, line.len + 4.0, f64::NAN];
                let points: Vec<Value> = ss
                    .iter()
                    .map(|s| {
                        let (x, z, yaw) = point_on_line(&line, *s);
                        json!([f(x), f(z), f(yaw)])
                    })
                    .collect();
                check!(Value::Array(points), case["points"], "points {g}.{i}");
            }
        }
        let mut book = PathBook::new(&nav, 6);
        for (i, op) in arr(&gc["ops"]).iter().enumerate() {
            match st(&op["op"]) {
                "budget" => book.set_budget(num(&op["n"])),
                "cells" => book.set_cells(num(&op["n"])),
                "run" => book.run(&nav),
                _ => {
                    let first = op["first"].as_bool().unwrap_or(false);
                    let got = match book.want(&nav, cell(&op["a"]), cell(&op["b"]), first) {
                        None => json!("wait"),
                        Some(None) => Value::Null,
                        Some(Some(l)) => json!({ "len": f(l.len), "pts": l.pts.len() }),
                    };
                    check!(got, op["got"], "want {g}.{i}");
                }
            }
            check!(json!([f(book.spent()), book.waiting(), book.size()]), op["after"], "book {g}.{i}");
        }
    }
    assert!(found > 100, "the grids hold ways: {found}");
}

// ─── WAYS ─────────────────────────────────────────────────────────────────────────────────────────────────────────────

/// The fixture's made-up world: the drawn network by its id, a straight-line planner, a clock of 0.7 a read, and a
/// fetch of the land's pieces for every odd network.
#[derive(Default)]
struct FakeWorld {
    net: Option<u64>,
    clock: f64,
    token: u64,
}

impl WayWorld for FakeWorld {
    fn roads(&mut self) -> Option<u64> {
        self.net
    }
    fn plan(&mut self, a: [i64; 2], b: [i64; 2]) -> Option<WayPlan> {
        if (a[0] + b[0]) % 5 == 0 {
            return None;
        }
        let mid = [(a[0] + b[0]) >> 1, (a[1] + b[1]) >> 1];
        Some(WayPlan {
            pixels: vec![a, mid, b],
            kinds: vec!["road".into(), "track".into(), "road".into()],
            cost: Some((a[0] + b[1]) as f64),
        })
    }
    fn now(&mut self) -> f64 {
        self.clock += 0.7;
        self.clock
    }
    fn keep(&mut self, net: u64) -> Option<u64> {
        if net.is_multiple_of(2) {
            return None;
        }
        self.token += 1;
        Some(self.token)
    }
}

/// The fixture's ways past the Bay: they wait one ask in three.
#[derive(Default)]
struct FakeBeyond {
    epoch: f64,
    calls: u64,
    frames: u64,
    clears: u64,
}

impl BeyondPlanner for FakeBeyond {
    fn epoch(&mut self) -> f64 {
        self.epoch
    }
    fn plan(&mut self, a: [i64; 2], b: [i64; 2], cross: bool) -> Option<Option<WayPlan>> {
        self.calls += 1;
        if self.calls.is_multiple_of(3) {
            return None;
        }
        if (a[0] + a[1] + b[0]) % 4 == 0 {
            return Some(None);
        }
        Some(Some(WayPlan {
            pixels: vec![a, b],
            kinds: vec![if cross { "cross" } else { "far" }.into()],
            cost: Some(3.0),
        }))
    }
    fn frame(&mut self) {
        self.frames += 1;
    }
    fn clear(&mut self) {
        self.clears += 1;
    }
}

fn way_j(w: Option<Option<WayPlan>>) -> Value {
    match w {
        None => json!("wait"),
        Some(None) => Value::Null,
        Some(Some(p)) => json!({ "pixels": p.pixels, "kinds": p.kinds, "cost": p.cost }),
    }
}

#[test]
fn ways() {
    let fx = load("ways.json");
    let towns: Vec<WayTown> = arr(&fx["towns"])
        .iter()
        .map(|t| WayTown { map_id: num(&t["mapId"]), px: int(&t["px"]), py: int(&t["py"]) })
        .collect();
    let mut planned = 0;
    for run in arr(&fx["runs"]) {
        let with_beyond = run["withBeyond"].as_bool().unwrap_or(false);
        let mut world = FakeWorld::default();
        let mut far = FakeBeyond::default();
        let mut book = WayBook::new();
        for (i, op) in arr(&run["ops"]).iter().enumerate() {
            let beyond: Option<&mut dyn BeyondPlanner> = if with_beyond { Some(&mut far) } else { None };
            match st(&op["op"]) {
                "net" => world.net = op["id"].as_u64(),
                "epoch" => far.epoch = num(&op["e"]),
                "frame" => book.frame(num(&op["n"]), num(&op["ms"]), beyond),
                "settle" => {
                    if let Some(t) = op["token"].as_u64() {
                        book.kept(t);
                    }
                }
                _ => {
                    let (a, b) = (&towns[int(&op["a"]) as usize], &towns[int(&op["b"]) as usize]);
                    let got = book.way_of(&mut world, beyond, a, b);
                    planned += usize::from(matches!(got, Some(Some(_))));
                    check!(way_j(got), op["got"], "way {with_beyond} {i}");
                }
            }
            let after = json!({
                "generation": book.generation(), "size": book.size(), "keeping": book.keeping(),
                "frames": far.frames, "clears": far.clears, "clock": f(world.clock),
            });
            check!(after, op["after"], "after {with_beyond} {i}");
        }
    }
    assert!(planned > 20, "the ways plan: {planned}");
}

// ─── WAYS PAST THE BAY ────────────────────────────────────────────────────────────────────────────────────────────────

fn hash(x: i64, y: i64, k: i32) -> u32 {
    ((x as i32).wrapping_mul(73856093) ^ (y as i32).wrapping_mul(19349663) ^ (k + 1).wrapping_mul(83492791)) as u32
}

/// The fixture's ground past the Bay: everything by a hash of the pixel, and a planner that answers from a checksum
/// of the table it is handed (and logs what it was handed).
struct FakeGround {
    laid: bool,
    bay_on: u64,
    pending: Option<[i64; 4]>,
    bay_roads: Vec<u8>,
    bay_tracks: Vec<u8>,
    log: Vec<Value>,
}

impl BeyondGround for FakeGround {
    fn layer_byte(&self, kind: LayerKind, x: i64, y: i64) -> f64 {
        if !self.laid {
            return 0.0;
        }
        let k = match kind {
            LayerKind::Roads => 0,
            LayerKind::Tracks => 1,
            LayerKind::Join => 2,
        };
        let v = hash(x, y, k);
        if v.is_multiple_of(9) {
            f64::from((v >> 8) % 300)
        } else {
            0.0
        }
    }
    fn dry(&self, x: i64, y: i64) -> bool {
        !hash(x, y, 3).is_multiple_of(5)
    }
    fn bay(&self) -> Option<u64> {
        (self.bay_on != 0).then_some(self.bay_on)
    }
    fn bay_road(&self, k: usize) -> f64 {
        f64::from(if self.bay_on == 1 { self.bay_roads[k] } else { self.bay_tracks[k] })
    }
    fn bay_track(&self, k: usize) -> f64 {
        f64::from(self.bay_tracks[k])
    }
    fn bay_water(&self, x: i64, y: i64) -> bool {
        hash(x, y, 4).is_multiple_of(7)
    }
    fn landed_in(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> bool {
        self.pending.is_none_or(|p| !(p[0] < x1 && p[2] > x0 && p[1] < y1 && p[3] > y0))
    }
    fn plan(&mut self, a: [i64; 2], b: [i64; 2], g: &PlanTable) -> Option<WayPlan> {
        let mut sum: u32 = 0;
        for i in 0..(g.width * g.height) {
            let water = if g.is_water(i % g.width, i / g.width) { 7 } else { 0 };
            let add = u32::from(g.roads[i as usize]) * 3 + u32::from(g.tracks[i as usize]) * 5 + water;
            sum = sum.wrapping_mul(31).wrapping_add(add);
        }
        self.log.push(json!([
            a[0],
            a[1],
            b[0],
            b[1],
            g.width,
            g.height,
            g.margins,
            sum,
            g.is_water(-1, 0),
            g.is_water(a[0], a[1])
        ]));
        if g.is_water(a[0], a[1]) && sum.is_multiple_of(3) {
            return None;
        }
        let d = ((a[0] - b[0]).abs() + (a[1] - b[1]).abs()) as f64;
        Some(WayPlan {
            pixels: vec![a, b],
            kinds: vec![format!("k{}", sum % 4)],
            cost: Some(d * if sum % 2 == 1 { 0.9 } else { 1.7 }),
        })
    }
}

#[test]
fn beyond_ways() {
    let fx = load("beyond_ways.json");
    let bay = |k: i32, keep: fn(u32) -> bool, v: u8| -> Vec<u8> {
        (0..500000i64).map(|i| if keep(hash(i % 1000, i / 1000, k)) { v } else { 0 }).collect()
    };
    let bay_roads = bay(7, |h| h % 6 == 0, 3);
    let bay_tracks = bay(8, |h| h % 5 == 0, 1);
    let mut planned = 0;
    for run in arr(&fx["runs"]) {
        let per = num(&run["tilesPerFrame"]);
        let mut ground = FakeGround {
            laid: true,
            bay_on: 0,
            pending: None,
            bay_roads: bay_roads.clone(),
            bay_tracks: bay_tracks.clone(),
            log: Vec::new(),
        };
        let mut beyond = BeyondWays::new(per);
        for (i, op) in arr(&run["ops"]).iter().enumerate() {
            match st(&op["op"]) {
                "frame" => beyond.frame(op["n"].as_f64()),
                "clear" => beyond.clear(),
                "drop" => {
                    let b: Vec<i64> = arr(&op["box"]).iter().map(int).collect();
                    beyond.drop_region(b[0], b[1], b[2], b[3]);
                }
                "bay" => ground.bay_on = op["on"].as_u64().unwrap_or(0),
                "laid" => ground.laid = op["laid"].as_bool().unwrap_or(false),
                "pending" => {
                    ground.pending = op["box"].as_array().map(|b| [int(&b[0]), int(&b[1]), int(&b[2]), int(&b[3])])
                }
                _ => {
                    let (a, b) = (cell(&op["a"]), cell(&op["b"]));
                    let cross = op["cross"].as_bool().unwrap_or(false);
                    ground.log.clear();
                    let got = beyond.plan(&mut ground, a, b, cross);
                    planned += usize::from(matches!(got, Some(Some(_))));
                    let got = match got {
                        None => json!("wait"),
                        Some(None) => Value::Null,
                        Some(Some(p)) => {
                            json!({ "pixels": p.pixels, "kinds": p.kinds, "cost": f(p.cost.unwrap_or(f64::NAN)) })
                        }
                    };
                    check!(got, op["got"], "plan {per} {i}");
                    check!(Value::Array(ground.log.clone()), op["asked"], "asked {per} {i}");
                }
            }
            assert_eq!(beyond.tiles() as i64, int(&op["tiles"]), "tiles {per} {i}");
        }
    }
    assert!(planned > 20, "the ways past the Bay plan: {planned}");
}

// ─── PORT CREWS, QUARRY, WATCHED WORDS, THE SWITCH ────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
struct Sailor {
    slot: f64,
    name: String,
}

impl Slotted for Sailor {
    fn slot(&self) -> f64 {
        self.slot
    }
}

#[test]
fn port_crews() {
    let fx = load("small.json");
    let mut ashore_seen = 0;
    for (n, case) in arr(&fx["cases"]).iter().enumerate() {
        let lanes: Vec<Lane> =
            arr(&case["lanes"]).iter().map(|l| Lane { key: st(&l[0]).into(), a: num(&l[1]), b: num(&l[2]) }).collect();
        let counts: HashMap<String, f64> =
            arr(&case["counts"]).iter().map(|c| (st(&c[0]).to_string(), num(&c[1]))).collect();
        let count_of = |l: &Lane| counts.get(&l.key).copied().unwrap_or(f64::NAN);
        let salt = int(&case["salt"]) as usize;
        let packet_at = |b: &Berth| -> Option<PacketNow> {
            let h = (b.k + js_len(&b.lane.key) + salt) % 4;
            match h {
                3 => None,
                0 => Some(PacketNow { phase: "sail".into(), port: None, until: None }),
                _ => Some(PacketNow {
                    phase: "dwell".into(),
                    port: Some(if h == 1 { b.lane.a } else { b.lane.b }),
                    until: (h == 2).then_some(50.0 + b.k as f64),
                }),
            }
        };
        let rosters: HashMap<i64, Vec<Sailor>> = arr(&case["rosters"])
            .iter()
            .map(|r| {
                let list =
                    arr(&r[1]).iter().map(|s| Sailor { slot: num(&s["slot"]), name: st(&s["name"]).into() }).collect();
                (int(&r[0]), list)
            })
            .collect();
        let sailors_of = |p: f64| rosters.get(&(p as i64)).cloned().unwrap_or_default();
        for per in arr(&case["per"]) {
            let port = num(&per["port"]);
            let packets = port_packets(&lanes, port, &count_of);
            let pj: Vec<Value> = packets.iter().map(|b| json!([b.lane.key, b.k, b.count])).collect();
            check!(Value::Array(pj), per["packets"], "packets {n} {port}");
            let sailors = sailors_of(port);
            let berths: Vec<Value> = sailors
                .iter()
                .map(|s| json!(berth_of(s, &sailors, &packets).map(|b| json!([b.lane.key, b.k]))))
                .collect();
            check!(Value::Array(berths), per["berths"], "berths {n} {port}");
            let at: Vec<Value> = sailors
                .iter()
                .map(|s| match sailor_at(berth_of(s, &sailors, &packets), port, &packet_at) {
                    SailorAt::Home => json!({ "at": "home" }),
                    SailorAt::Sea => json!({ "at": "sea" }),
                    SailorAt::Abroad { port, until } => {
                        let mut o = json!({ "at": "abroad", "port": port });
                        if let Some(u) = until {
                            o["until"] = json!(u);
                        }
                        o
                    }
                })
                .collect();
            check!(Value::Array(at), per["at"], "at {n} {port}");
            let ashore = crews_ashore(port, &lanes, &count_of, &packet_at, &sailors_of);
            ashore_seen += ashore.len();
            let aj: Vec<Value> =
                ashore.iter().map(|x| json!([x.res.name, x.until, x.berth.lane.key, x.berth.k])).collect();
            check!(Value::Array(aj), per["ashore"], "ashore {n} {port}");
        }
    }
    assert!(ashore_seen > 0, "some crews come ashore");
}

#[test]
fn quarry_words_and_switch() {
    let fx = load("small.json");
    let q = &fx["quarry"];
    let mut quarry = Quarry::new("res:1");
    let blows: Vec<f64> = (0..3).map(|_| quarry.hurt_from_foe()).collect();
    check!(json!(blows), q["blows"], "blows");
    assert_eq!(arr(&q["struck"]).len(), 1, "struck once");
    assert_eq!(num(&q["health"]), quarry.health);
    assert_eq!(num(&q["height"]), quarry.height);
    assert_eq!(num(&q["centre"]), quarry.centre_offset);
    assert_eq!(num(&q["blow"]), quarry_blow());

    let claim = |c: &ClaimSource, pf: Value| match c {
        ClaimSource::Contract => json!("contract"),
        ClaimSource::Trip { kind, key, .. } => json!({ "kind": kind, "key": key, "pf": pf }),
    };
    for case in arr(&fx["escort"]) {
        let g = escort_gold(case["id"].as_str());
        let pf = match &g {
            ClaimSource::Trip { trip, .. } => json!(trip),
            ClaimSource::Contract => Value::Null,
        };
        check!(claim(&g, pf), case["gold"], "escort {}", case["id"]);
    }
    for case in arr(&fx["counter"]) {
        let items = [
            CounterPiece { group: "Weapons".into(), stack_count: None },
            CounterPiece { group: "Currency".into(), stack_count: Some(40.0) },
            CounterPiece { group: "Ingredients".into(), stack_count: Some(6.0) },
            CounterPiece { group: "Books".into(), stack_count: Some(1.5) },
        ];
        let told = counter_told(&items, case["id"].as_str());
        let mut proofs = vec![Value::Null; items.len()];
        let mut coin = vec![Value::Null; items.len()];
        if let Some(t) = &told {
            for (i, n) in &t.proofs {
                proofs[*i] = json!({ "t": t.trip, "n": n });
            }
            for (i, it) in items.iter().enumerate() {
                if it.group == "Currency" {
                    coin[i] = claim(&t.coin, json!({ "t": t.trip }));
                }
            }
        }
        check!(json!(proofs), case["proofs"], "counter proofs {}", case["id"]);
        check!(json!(coin), case["coin"], "counter coin {}", case["id"]);
    }

    assert_eq!(fx["switchKey"].as_str(), Some(LIVING_WORLD_KEY));
    let switches = [living_world_on(Some(true), false, true), living_world_on(Some(false), true, false)];
    check!(json!(switches), fx["switches"], "switch");
    assert!(living_world_on(None, true, false));
    assert!(!living_world_on(None, true, true));
    assert!(!living_world_on(None, false, false));
}
