//! Dagon's Breach against the JS: conformance/events/gate.mjs's cases, every one matched.
#![recursion_limit = "512"]
mod common;
use common::{check, f, num, same};

use std::collections::{BTreeMap, HashMap, HashSet};

use dfo_events::gate::{
    activate as ag, brain as b, claims as cl, clock, courts as co, crowd as cr, gain as gg, law as l, link as lk,
    mods as m, omen as o, receipt as rc, rite as r, score as sc, site as si, spoils as sp, strike as s,
};
use dfo_motor::jsmath;
use serde_json::{json, Map, Value};

const MIN_CASES: usize = 6000;
const NAMES: [&str; 1] = ["Valkynaz Ruhn"];

fn fo(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(f(v))
    }
}
fn arr(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |a| a.as_slice())
}
/// Numbers of an array, a null NaN.
fn fs(v: &Value) -> Vec<f64> {
    arr(v).iter().map(|x| if x.is_null() { f64::NAN } else { f(x) }).collect()
}
/// An array's strings (`None` for a value that is not an array).
fn strs(v: &Value) -> Option<Vec<&str>> {
    v.as_array().map(|a| a.iter().filter_map(Value::as_str).collect())
}
/// An array of strings only (`None` otherwise): marks a fight's profile reads.
fn strict(v: &Value) -> Option<Vec<&str>> {
    v.as_array().and_then(|a| a.iter().map(Value::as_str).collect())
}
fn words(v: &Value) -> Option<Option<Vec<m::Word<'_>>>> {
    if v.is_null() {
        return None;
    }
    Some(v.as_array().map(|a| a.iter().map(|x| x.as_str().map_or(m::Word::Other, m::Word::Str)).collect()))
}
fn wref<'a>(w: &'a Option<Option<Vec<m::Word<'a>>>>) -> Option<Option<&'a [m::Word<'a>]>> {
    w.as_ref().map(|i| i.as_deref())
}
fn opt<T>(x: Option<T>, g: impl FnOnce(T) -> Value) -> Value {
    x.map_or(Value::Null, g)
}
fn ns(x: &[f64]) -> Value {
    Value::Array(x.iter().map(|v| num(*v)).collect())
}
fn p2(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}
fn valid<T: Into<Value>>(v: m::Valid<T>) -> Value {
    match v {
        m::Valid::Null => Value::Null,
        m::Valid::Refused => "undefined".into(),
        m::Valid::Ok(x) => x.into(),
    }
}

fn times(t: &l::GateTimes) -> Value {
    json!({"day": t.day, "omenAt": t.omen_at, "riseAt": t.rise_at, "openAt": t.open_at, "sealAt": t.seal_at, "wrathAt": t.wrath_at})
}
fn ring(r: &l::OmenRing) -> Value {
    json!({"cx": r.cx, "cy": r.cy, "r": r.r, "gx": r.gx, "gy": r.gy})
}
fn cd(c: &l::Countdown) -> Value {
    json!({"to": c.to, "ms": num(c.ms)})
}
fn boss(x: &l::GateBoss) -> Value {
    json!({"id": x.id, "name": x.name, "title": x.title})
}
fn pool(p: &b::Pool) -> Value {
    json!({"r": p.r, "ms": p.ms, "pct": p.pct, "base": p.base})
}
fn put(o: &mut Map<String, Value>, k: &str, v: Option<impl Into<Value>>) {
    if let Some(v) = v {
        o.insert(k.into(), v.into());
    }
}
fn attack_json(a: &b::Attack) -> Value {
    let mut o = Map::new();
    for (k, v) in [
        ("id", json!(a.id)),
        ("key", json!(a.key)),
        ("name", json!(a.name)),
        ("windup", json!(a.windup)),
        ("active", json!(a.active)),
        ("recover", json!(a.recover)),
        ("shape", json!(a.shape)),
        ("pct", json!(a.pct)),
        ("base", json!(a.base)),
        ("el", json!(a.el)),
        ("aim", json!(a.aim)),
        ("phase", json!(a.phase)),
        ("range", json!(a.range)),
        ("w", json!(a.w)),
        ("minGap", json!(a.min_gap)),
    ] {
        o.insert(k.into(), v);
    }
    for (k, v) in [
        ("r", a.r),
        ("arc", a.arc),
        ("width", a.width),
        ("len", a.len),
        ("n", a.n),
        ("r0", a.r0),
        ("r1", a.r1),
        ("max", a.max),
        ("cd", a.cd),
        ("nMin", a.n_min),
        ("selfPct", a.self_pct),
        ("selfBase", a.self_base),
        ("spin", a.spin),
    ] {
        put(&mut o, k, v);
    }
    put(&mut o, "relay", a.relay);
    if let Some(p) = &a.pool {
        o.insert("pool".into(), pool(p));
    }
    Value::Object(o)
}
fn prof(p: &b::Profile) -> Value {
    let atk: Map<String, Value> = b::ATTACKS
        .iter()
        .map(|a| {
            let x = p.line(a);
            (
                a.key.to_string(),
                json!({"r": x.r, "phase": x.phase, "el": x.el, "name": x.name, "pool": x.pool.as_ref().map(pool),
                    "pct": x.pct, "base": x.base}),
            )
        })
        .collect();
    json!({
        "md": p.md, "el": p.el, "size": p.size, "bossR": p.boss_r, "bossH": p.boss_h, "hpX": p.hp_x, "shieldMs": p.shield_ms,
        "hitX": p.hit_x, "dmgX": p.dmg_x, "threatPick": p.threat_pick, "threatDecay": p.threat_decay, "feed": p.feed,
        "feedsMax": p.feeds_max, "echo": p.echo, "legion": p.legion, "trialsLine": p.trials_line, "half": p.half, "atk": atk,
    })
}
fn atk_word(v: &Value) -> b::AtkWord {
    let g = |k: &str| v.get(k).map_or(f64::NAN, f);
    b::AtkWord {
        i: g("i"),
        a: g("a"),
        at: g("at"),
        x: g("x"),
        z: g("z"),
        yw: g("yw"),
        tg: arr(&v["tg"]).iter().map(p2).collect(),
        pk: v
            .get("pk")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()),
    }
}
fn tele(t: &s::Telegraph) -> Value {
    json!({"t": t.t, "landing": t.landing, "over": t.over, "key": t.key, "since": num(t.since)})
}
fn mv_of(v: &Value) -> Option<b::Move> {
    (!v.is_null()).then(|| b::Move {
        x: f(&v["x"]),
        z: f(&v["z"]),
        tx: f(&v["tx"]),
        tz: f(&v["tz"]),
        v: f(&v["v"]),
        at: f(&v["at"]),
    })
}
fn captive_of(v: &Value) -> Option<b::Captive> {
    (!v.is_null()).then(|| b::Captive { at: f(&v["at"]), n: f(&v["n"]), f: f(&v["f"]), w: f(&v["w"]), s: f(&v["s"]) })
}
fn town(t: &si::GateTown, region: bool) -> Value {
    let mut o = Map::new();
    o.insert("name".into(), json!(t.name));
    o.insert("px".into(), json!(t.px));
    o.insert("py".into(), json!(t.py));
    if region {
        o.insert("region".into(), json!(t.region));
    }
    put(&mut o, "area", t.area);
    Value::Object(o)
}
fn site_json(s: &si::GateSite) -> Value {
    let mut o = Map::new();
    o.insert("day".into(), json!(s.day));
    o.insert("region".into(), json!(s.region));
    put(&mut o, "area", s.area);
    put(&mut o, "theatre", s.theatre);
    o.insert("regionName".into(), json!(s.region_name));
    o.insert("px".into(), json!(s.px));
    o.insert("py".into(), json!(s.py));
    o.insert("town".into(), opt(s.town.as_ref(), |t| town(t, true)));
    o.insert("spot".into(), ns(&s.spot));
    o.insert("ring".into(), ring(&s.ring));
    o.insert("near".into(), json!(s.near));
    o.insert("place".into(), json!(s.place));
    Value::Object(o)
}
fn statics(to: &str) -> &'static str {
    ["open", "seal", "collapse"].into_iter().find(|x| *x == to).unwrap_or("")
}

// ── the synthetic Bay and theatre, as gate.mjs builds them ──
struct Bay {
    rows: Vec<Vec<si::MapRow>>,
    spawn: HashSet<i64>,
    heights: bool,
}
impl si::BayMaps for Bay {
    fn region_count(&self) -> usize {
        4
    }
    fn region(&self, r: usize) -> Option<(Vec<si::MapRow>, Vec<String>)> {
        if r == 2 {
            return None;
        }
        let rows = self.rows.get(r)?.clone();
        let names = (0..rows.len()).map(|i| if i == 1 { String::new() } else { format!("Town{r}-{i}") }).collect();
        Some((rows, names))
    }
    fn base_location_count(&self, r: usize) -> Option<usize> {
        Some(if r == 3 { 2 } else { 99 })
    }
    fn climate_index(&self, x: usize, y: usize) -> f64 {
        if (x * 7 + y * 3).is_multiple_of(23) {
            223.0
        } else {
            230.0
        }
    }
    fn politic_index(&self, x: usize, y: usize) -> f64 {
        if (x + y).is_multiple_of(41) {
            64.0
        } else {
            128.0 + (x / 100) as f64
        }
    }
    fn region_index_at(&self, x: usize, y: usize) -> f64 {
        (x / 100) as f64 + if y >= 250 { 30.0 } else { 0.0 }
    }
    fn height_at(&self, x: usize, y: usize) -> Option<f64> {
        self.heights.then(|| ((x * 31 + y * 17) % 256) as f64)
    }
    fn spawns_dungeon(&self, x: usize, y: usize) -> bool {
        self.spawn.contains(&((y * 1000 + x) as i64))
    }
}
fn bay_of(v: &Value, heights: bool) -> Bay {
    Bay {
        rows: arr(&v["rows"])
            .iter()
            .map(|rs| {
                arr(rs)
                    .iter()
                    .map(|x| si::MapRow { map_id: f(&x["mapId"]), location_type: f(&x["locationType"]) })
                    .collect()
            })
            .collect(),
        spawn: arr(&v["spawn"]).iter().map(|x| f(x) as i64).collect(),
        heights,
    }
}
struct Theatre {
    towns: Vec<si::TheatrePlace>,
    blocked: HashSet<i64>,
}
fn area_formula(x: i64, y: i64) -> i64 {
    62 + 2 + 16 * ((y + 8192).div_euclid(96) * 171 + (x + 8192).div_euclid(96))
}
impl si::TheatreWorld for Theatre {
    fn place_at(&self, x: i64, y: i64) -> bool {
        (x * 13 + y * 7) % 29 == 0 || self.towns.iter().any(|t| t.px == x && t.py == y)
    }
    fn in_theatre(&self, x: i64, _y: i64) -> bool {
        x > -50
    }
    fn area_at(&self, x: i64, y: i64) -> Option<i64> {
        Some(if x < 1000 {
            17
        } else if (x + y) % 53 == 0 {
            -1
        } else {
            area_formula(x, y)
        })
    }
    fn wet(&self, x: i64, y: i64) -> bool {
        (x * 5 + y * 11) % 19 == 0
    }
    fn blocked(&self, x: i64, y: i64) -> bool {
        self.blocked.contains(&si::world_pixel_key(x, y))
    }
}
fn theatre_of(v: &Value) -> Theatre {
    Theatre {
        towns: arr(&v["towns"])
            .iter()
            .map(|t| si::TheatrePlace {
                name: t["name"].as_str().unwrap_or("").to_string(),
                px: f(&t["px"]) as i64,
                py: f(&t["py"]) as i64,
                area: f(&t["area"]) as i64,
                kind: f(&t["type"]),
            })
            .collect(),
        blocked: arr(&v["blocked"]).iter().map(|x| f(x) as i64).collect(),
    }
}

// ── the omen's host, as gate.mjs's ──
struct Host {
    now: f64,
    i: usize,
    no_site: bool,
    said: Vec<Value>,
    base_day: f64,
    fell_at: Option<f64>,
    ready_from: usize,
    broken: bool,
}
impl o::OmenHost for Host {
    fn now(&self) -> f64 {
        self.now
    }
    fn site(&mut self, day: f64) -> Option<si::GateSite> {
        if self.no_site {
            return None;
        }
        let spot = l::gate_spot_local(day);
        Some(si::GateSite {
            day,
            region: 17.0,
            area: None,
            theatre: None,
            region_name: "Daggerfall".into(),
            px: 120.0,
            py: 300.0,
            town: None,
            spot,
            ring: l::omen_ring(day, 120.0, 300.0, None),
            near: "Copperham".into(),
            place: "Copperham, Daggerfall".into(),
        })
    }
    fn say(&mut self, text: &str, day: f64) {
        self.said.push(json!([text, day]));
    }
    fn local_time(&self, m: f64) -> Option<String> {
        Some(format!("{}:{:02}", ((m % 1440.0) / 60.0).floor(), m % 60.0))
    }
    fn fell_at(&self, d: f64) -> Option<f64> {
        self.fell_at.filter(|at| d == self.base_day && self.now >= *at)
    }
    fn ready(&self) -> bool {
        self.i >= self.ready_from
    }
    fn rite_broken(&self, _day: f64, _site: &si::GateSite) -> bool {
        self.broken
    }
}

fn omen_run(a: &[Value]) -> Value {
    let lane = f(&a[0]);
    let base = l::gate_at(1_789_344_000_000.0 + 66.0 * 24.0 * 3_600_000.0, lane);
    let mut h = Host {
        now: 0.0,
        i: 0,
        no_site: a[4].as_bool().unwrap_or(false),
        said: Vec::new(),
        base_day: base.day,
        fell_at: fo(&a[1]).map(|off| base.open_at + off),
        ready_from: f(&a[2]) as usize,
        broken: a[5].as_bool().unwrap_or(false),
    };
    let mut omen = o::GateOmen::new(f(&a[3]), lane);
    let mut frames = Vec::new();
    for (i, st) in arr(&a[6]).iter().enumerate() {
        h.i = i;
        h.now = f(st);
        let before = h.said.len();
        let c = omen.frame(&mut h).map(|c| {
            json!({"day": c.t.day, "phase": c.phase, "site": opt(c.site.as_ref(), |s| json!({"px": s.px, "py": s.py,
                "near": s.near, "place": s.place, "ring": ring(&s.ring), "spot": ns(&s.spot)}))})
        });
        let mm = omen.map_mark(&h).map(|mm| {
            json!({"day": mm.day, "cx": mm.cx, "cy": mm.cy, "r": mm.r, "label": mm.label, "phase": mm.phase,
                "tip": {"title": mm.tip.title, "lines": mm.tip.lines}})
        });
        let stand = omen.standing(&h).map(|st| {
            json!({"day": st.day, "px": st.px, "py": st.py, "spot": ns(&st.spot), "phase": st.phase, "t": times(&st.t),
                "fellAt": st.fell_at, "near": st.near})
        });
        let sky = omen
            .sky(&h, [100.0, 0.0, -50.0], &|px, py| [px * 10.0, 0.0, py * -10.0])
            .map(|k| json!({"weight": k.weight, "x": k.x, "z": k.z}));
        let said: Vec<Value> = h.said[before..].to_vec();
        let cage = omen
            .cage_site(&mut h)
            .and_then(|_| omen.cage_site(&mut h))
            .map(|(d, x, y)| json!({"day": d, "px": x, "py": y}));
        frames
            .push(json!({"now": h.now, "c": c, "said": said, "mark": mm, "standing": stand, "sky": sky, "cage": cage}));
    }
    Value::Array(frames)
}

fn strike(a: &[Value]) -> Value {
    let atk = atk_word(&a[0]);
    let p = b::fight_profile(strict(&a[1]).as_deref());

    let (px, pz, now, prev) = (f(&a[2]), f(&a[3]), f(&a[4]), f(&a[5]));
    let me = a[6].as_str();
    let others: Vec<Option<[f64; 2]>> = arr(&a[7]).iter().map(|x| (!x.is_null()).then(|| p2(x))).collect();
    let place_of = |id: &str| match id {
        "p1" => Some([3.0, 4.0]),
        "p2" => Some([-6.0, 2.0]),
        _ => None,
    };
    let p4 = |v: Vec<[f64; 4]>| Value::Array(v.iter().map(|x| ns(x)).collect());
    let pools: Vec<Value> = s::landing_pools(&atk, &p)
        .iter()
        .map(|q| json!({"x": q.x, "z": q.z, "r": q.r, "from": q.from, "until": q.until, "pct": q.pct, "base": q.base, "el": q.el}))
        .collect();
    let brand = s::brand_on(&atk, me, px, pz, &place_of, &p);
    let unmake_r = b::attack("unmake").r.unwrap_or(f64::NAN);
    json!({
        "inAttack": s::in_attack(&atk, px, pz, &p), "verdict": s::strike_verdict(&atk, px, pz, now, prev, &p), "pools": pools,
        "head": s::charge_head(&atk, now).map(|x| ns(&x)), "charge": s::charge_strikes(&atk, px, pz, now, prev, &p),
        "wheel": s::wheel_strikes(&atk, px, pz, now, prev), "spokes": p4(s::spoke_lanes(&atk)), "blades": p4(s::wheel_blades(&atk, now)),
        "angle": num(s::wheel_angle(&atk, now)), "spin": num(s::wheel_spin(&atk)), "wedges": s::in_wedges(&atk, px, pz, unmake_r),
        "blow": s::blow_of(&atk, &p).map(|x| json!({"pct": x.pct, "base": x.base, "el": x.el, "name": x.name, "saved": x.saved})),
        "tele": s::telegraph_at(&atk, 3.0, now).as_ref().map(tele), "marked": s::marked_verdict(&atk, now),
        "markedMe": s::marked_me(&atk, me), "at0": s::marked_at(&atk, 0, me, Some([px, pz]), &place_of).map(|x| ns(&x)),
        "at1": s::marked_at(&atk, 1, me, None, &place_of).map(|x| ns(&x)), "chain": s::chain_holds(&atk, px, pz),
        "pull": s::chain_pull(&atk, px, pz, 18.0).map(|x| ns(&x)), "brand": {"self": brand.self_, "burst": brand.burst},
        "torment": s::torment_share(&atk, me, px, pz, &place_of, &others, &p), "isMarked": s::is_marked_blow(b::attack_by_id(atk.a)),
    })
}

fn song(k: &str) -> Value {
    let songs = sc::gate_score_songs();
    let s = match k {
        "war1" => &songs.war1,
        "war2" => &songs.war2,
        "war3" => &songs.war3,
        _ => &songs.fell,
    };
    let p = &s.press;
    let ev: Vec<Value> = s
        .events
        .iter()
        .map(|e| match *e {
            sc::Ev::NoteOn { tick, channel, note, velocity, duration } => {
                json!([tick, 0, channel, note, velocity, duration])
            }
            sc::Ev::ProgramChange { tick, channel, program } => json!([tick, 1, channel, program, 0, 0]),
            sc::Ev::Controller { tick, channel, controller, value } => json!([tick, 2, channel, controller, value, 0]),
        })
        .collect();
    json!({"name": s.name, "press": {"threshold": p.threshold, "knee": p.knee, "ratio": p.ratio, "attack": p.attack,
        "release": p.release, "ceiling": p.ceiling, "out": p.out}, "bpm": s.beats_per_minute, "spt": s.seconds_per_tick,
        "dur": s.duration_ticks, "seamless": s.seamless, "level": s.level, "events": ev})
}
fn score_state(v: &Value) -> Option<sc::ScoreState> {
    if v.is_null() {
        return None;
    }
    let day = v.get("day").filter(|d| !d.is_null()).map(f);
    let fell_at = v.get("fell").filter(|x| x.is_object()).map(|x| f(&x["at"]));
    let wrath = v.get("wrath").is_some_and(|w| !w.is_null());
    let wrath_at = v.get("wrathAt").filter(|w| !w.is_null()).map_or(f64::NAN, f);
    let phase = v.get("phase").map_or(f64::NAN, f);
    Some(sc::ScoreState { day, fell_at, wrath, wrath_at, phase })
}

fn crowd_run() -> Value {
    let mut crowd = cr::GateCrowd::new();
    let mut runs = Vec::new();
    for fr in 0..12 {
        let ff = f64::from(fr);
        let peers: Vec<cr::Peer> = (0..20)
            .map(|i| {
                let fi = f64::from(i);
                cr::Peer {
                    id: format!("p{i}"),
                    at: [jsmath::sin(ff + fi) * 30.0, 0.0, jsmath::cos(ff * 0.5 + fi) * 30.0],
                }
            })
            .collect();
        let ids: Vec<String> =
            crowd.cut(&peers, fr != 5, [0.0; 3], 8.0, &|id| id == "p3").iter().map(|p| p.id.clone()).collect();
        let shows: Vec<bool> = peers.iter().map(|p| crowd.shows(&p.id)).collect();
        let cuts: Vec<bool> = peers.iter().map(|p| crowd.cuts_peer(&p.id)).collect();
        runs.push(json!({"ids": ids, "shows": shows, "cuts": cuts}));
    }
    Value::Array(runs)
}

fn activate_run(a: &[Value]) -> Value {
    let mut g = ag::create_activate_gate();
    let gj = |g: &ag::ActivateGate| {
        json!({"down": g.down, "castPending": g.cast_pending, "clickDelay": g.click_delay, "clickDelayStart": g.click_delay_start,
            "pressCast": g.press_cast})
    };
    let mut seq = Vec::new();
    for i in arr(&a[0]) {
        let b = |k: &str| i.get(k).and_then(Value::as_bool).unwrap_or(false);
        let out = ag::activate_frame(
            &mut g,
            ag::ActivateInput {
                down: b("down"),
                has_ready_spell: b("hasReadySpell"),
                touch_spell: b("touchSpell"),
                hud_blocked: b("hudBlocked"),
                paused: b("paused"),
                now: f(&i["now"]),
            },
        );
        let mut o = Map::new();
        o.insert("cast".into(), out.cast.into());
        o.insert("activate".into(), out.activate.into());
        put(&mut o, "pressCast", out.press_cast);
        seq.push(json!({"out": o, "gate": gj(&g)}));
    }
    ag::set_click_delay(&mut g, 5.0, 10.0);
    seq.push(json!({"gate": gj(&g)}));
    ag::set_click_delay(&mut g, -1.0, 11.0);
    seq.push(json!({"gate": gj(&g)}));
    Value::Array(seq)
}

fn tables() -> Value {
    let aspects: Vec<Value> = m::GATE_ASPECTS
        .iter()
        .map(|a| {
            let names: Map<String, Value> = a.names.iter().map(|(k, v)| ((*k).to_string(), json!(v))).collect();
            json!({"id": a.id, "name": a.name, "epithet": a.epithet, "el": a.el, "ground": a.ground, "names": names,
                "omen": a.omen, "stuff": a.stuff})
        })
        .collect();
    let trials: Vec<Value> = m::GATE_TRIALS
        .iter()
        .map(|t| {
            let mut o = Map::new();
            o.insert("id".into(), json!(t.id));
            o.insert("name".into(), json!(t.name));
            o.insert("text".into(), json!(t.text));
            for (k, v) in [
                ("size", t.size),
                ("hp", t.hp),
                ("slamR", t.slam_r),
                ("shieldMs", t.shield_ms),
                ("hit", t.hit),
                ("dmg", t.dmg),
                ("groundMs", t.ground_ms),
                ("threatPick", t.threat_pick),
                ("threatDecay", t.threat_decay),
                ("heal", t.heal),
                ("feeds", t.feeds),
            ] {
                put(&mut o, k, v);
            }
            if t.legion {
                o.insert("legion".into(), true.into());
            }
            Value::Object(o)
        })
        .collect();
    let portents: Vec<Value> = m::GATE_PORTENTS
        .iter()
        .map(|p| json!({"id": p.id, "bit": p.bit, "name": p.name, "line": p.line, "tip": p.tip}))
        .collect();
    json!({"aspects": aspects, "trials": trials, "portents": portents, "dire": m::GATE_DIRE, "direLine": m::gate_dire_line(),
        "captives": m::CAPTIVE_NAMES, "dames": m::CAPTIVE_DAMES, "bosses": l::GATE_BOSSES.iter().map(boss).collect::<Vec<_>>(),
        "bag": l::PORTENT_BAG, "phases": l::GATE_PHASES, "lanesOpen": ns(&clock::GATE_LANES_OPEN)})
}

fn consts() -> Value {
    let programs: Map<String, Value> = sc::SCORE_PROGRAMS.iter().map(|(k, v)| ((*k).to_string(), json!(v))).collect();
    let channels: Map<String, Value> =
        ["ostinato", "bass", "strings", "brass", "choir", "organ", "timpani", "hit", "bells", "kit"]
            .iter()
            .map(|k| ((*k).to_string(), json!(sc::score_channel(k))))
            .collect();
    json!({
        "GATE_DAY_MINUTES": l::GATE_DAY_MINUTES, "GATE_OMEN_MINUTE": l::GATE_OMEN_MINUTE, "GATE_RISE_MINUTE": l::GATE_RISE_MINUTE,
        "GATE_OPEN_MINUTE": l::GATE_OPEN_MINUTE, "GATE_SEAL_MINUTE": l::GATE_SEAL_MINUTE, "GATE_WRATH_MINUTE": l::GATE_WRATH_MINUTE,
        "GATE_RISE_MS": l::GATE_RISE_MS, "GATE_COLLAPSE_MS": l::GATE_COLLAPSE_MS, "GATE_SALT": l::GATE_SALT, "GATE_LANES": l::GATE_LANES,
        "GATE_LANE_SPAN": l::GATE_LANE_SPAN, "GATE_LANE_STAGGER": l::GATE_LANE_STAGGER, "PIXEL_M": l::PIXEL_M,
        "TITHE_AFTER_MS": l::TITHE_AFTER_MS, "GATE_FEEDS_MAX": m::GATE_FEEDS_MAX, "COURT_R": b::COURT_R, "BOSS_R": b::BOSS_R,
        "BOSS_H": b::BOSS_H, "COURT_CENTRE": ns(&b::COURT_CENTRE), "COURTS": b::COURTS.iter().map(|c| ns(c)).collect::<Vec<_>>(),
        "WALK_ENDS": b::WALK_ENDS, "OPENING_MS": b::OPENING_MS, "SHIELD_MS": b::SHIELD_MS, "PHASE_AT": ns(&b::PHASE_AT),
        "POOLS": {"hellfire": pool(&b::POOL_HELLFIRE), "meteor": pool(&b::POOL_METEOR)}, "GAZE_BLIND_MS": b::GAZE_BLIND_MS,
        "SUNDER_PAIR_MS": b::SUNDER_PAIR_MS, "SUNDER_SIZE": ns(&b::SUNDER_SIZE), "SUNDER_KITS": b::SUNDER_KITS,
        "CRYSTAL_R": b::CRYSTAL_R, "CRYSTAL_H": b::CRYSTAL_H, "RECKON_RING": ns(&b::RECKON_RING), "RECKON_CLOSE_MS": b::RECKON_CLOSE_MS,
        "COURT_WATCH_ASK_MS": b::COURT_WATCH_ASK_MS, "POOL_TICK_MS": b::POOL_TICK_MS, "VG_KIND_W": ns(&b::VG_KIND_W),
        "CAPTIVE_RING_R": b::CAPTIVE_RING_R, "STRIKE_LATE_MS": s::STRIKE_LATE_MS, "RITE_REACH_M": r::RITE_REACH_M,
        "RITE_FAITHFUL_MAX": r::RITE_FAITHFUL_MAX, "RITE_CAREERS": ns(&r::RITE_CAREERS), "RITE_SUMMONER_CAREER": r::RITE_SUMMONER_CAREER,
        "RITE_SUMMONER_HEALTH": r::RITE_SUMMONER_HEALTH, "RITE_WORD_MS": r::RITE_WORD_MS, "RITE_GRACE_MS": r::RITE_GRACE_MS,
        "GATE_CROWD_TIERS": ns(&cr::GATE_CROWD_TIERS), "GATE_CROWD_HOLD_M": cr::GATE_CROWD_HOLD_M, "GATE_CLAIMS_MAX": cl::GATE_CLAIMS_MAX,
        "GATE_CLAIM_RETRY_MS": cl::GATE_CLAIM_RETRY_MS, "GATE_COURT_FIGHTERS": co::GATE_COURT_FIGHTERS, "GATE_COURTS_MAX": co::GATE_COURTS_MAX,
        "RECEIPT_MAX": rc::RECEIPT_MAX, "RECEIPT_TTL_S": rc::RECEIPT_TTL_S, "TITHE_RECEIPT_MAX": rc::TITHE_RECEIPT_MAX,
        "GATE_TOWN_MAX_PX": si::GATE_TOWN_MAX_PX, "GATE_REGION_MIN_PIXELS": si::GATE_REGION_MIN_PIXELS, "SCORE_STING_MS": sc::SCORE_STING_MS,
        "SCORE_STING_LEAD_MS": sc::SCORE_STING_LEAD_MS, "SCORE_TPQ": sc::SCORE_TPQ, "SCORE_PROGRAMS": programs, "SCORE_CHANNELS": channels,
        "SPOILS_GOLD_PER_LEVEL": sp::SPOILS_GOLD_PER_LEVEL, "PORTAL_STONE_SHARDS": sp::PORTAL_STONE_SHARDS,
        "PORTAL_GIFT_STONES": sp::PORTAL_GIFT_STONES, "SIGIL_TIER": sp::SIGIL_TIER, "TITHE_GOLD_PER_LEVEL": sp::TITHE_GOLD_PER_LEVEL,
        "SPOILS_PORTENT_BITS": sp::SPOILS_PORTENT_BITS, "GAIN_RETRY_MS": gg::GAIN_RETRY_MS, "PILE_WAIT_TRIES": gg::PILE_WAIT_TRIES,
        "TOLD": gg::TOLD_KIND, "OMEN_SETTLE_MS": o::OMEN_SETTLE_MS, "SEAL_SAY_HOLD_MS": o::SEAL_SAY_HOLD_MS,
    })
}

#[test]
fn gate_matches_the_js() {
    let mut bay_scans: HashMap<bool, si::GateScan> = HashMap::new();
    let mut theatre_scans: HashMap<i64, si::TheatreGateScan> = HashMap::new();
    let boss_name = NAMES[0];
    check("gate.json", MIN_CASES, |name, a| {
        let n0 = || f(&a[0]);
        match name {
            "frontLanes" => json!(clock::front_lanes(n0())),
            "frontStands" => json!(clock::front_stands(n0(), f(&a[1]))),
            "number" => {
                let n = n0();
                json!({"dayOf": num(l::gate_day_of(n)), "laneOf": num(l::gate_lane_of(n)), "base": num(l::gate_base_minute(n)),
                    "front": num(l::gate_front_day(n)), "isGate": l::is_gate_day(n), "index": num(l::gate_index(n))})
            }
            "gateNumber" => num(l::gate_number(n0(), f(&a[1]))),
            "isGateDay" => json!(l::is_gate_day(n0())),
            "gateTimes" => times(&l::gate_times(n0())),
            "gameDayAt" => num(l::game_day_at(n0(), f(&a[1]))),
            "gateAt" => times(&l::gate_at(n0(), f(&a[1]))),
            "gateOrderAns" => num(l::gate_order(n0(), f(&a[1]))),
            "gatePhase" => {
                let t = l::gate_times(n0());
                let now = f(&a[1]);
                let phase = l::gate_phase(Some(&t), now, fo(&a[2]));
                let c = l::gate_countdown(Some(&t), now, phase);
                json!({"phase": phase, "stands": l::gate_stands(phase), "marked": l::gate_marked(phase),
                    "cd": c.as_ref().map(cd), "words": l::countdown_words(c.as_ref())})
            }
            "gatePhaseNull" => json!(l::gate_phase(None, 0.0, None)),
            "countdownText" => json!(l::countdown_text(n0())),
            "gateRoomKey" => json!(l::gate_room_key(n0(), f(&a[1]))),
            "room" => {
                let k = a[0].as_str().unwrap_or("");
                json!({"is": l::is_gate_room(k), "day": l::gate_day_of_room(k), "court": l::gate_court_of_room(k)})
            }
            "admits" => json!({"admits": l::gate_admits(n0(), f(&a[1])), "holds": l::gate_holds(n0(), f(&a[1]))}),
            "gateHash" => json!(l::gate_hash(&fs(&a[0]))),
            "pickGateRegion" => json!(l::pick_gate_region(n0(), &fs(&a[1]))),
            "pickGatePixel" => json!(l::pick_gate_pixel(n0(), &fs(&a[1]))),
            "rolls" => {
                let n = n0();
                json!({"spot": ns(&l::gate_spot_local(n)), "yaw": l::gate_yaw(n), "ring": ring(&l::omen_ring(n, 120.0, 300.0, None)),
                    "ringFar": ring(&l::omen_ring(n, -2400.0, -900.0, Some([10.0, 20.0]))), "boss": boss(l::gate_boss_of(n)),
                    "mods": l::gate_mods_of(n), "portents": l::gate_portents_of(n), "tithe": l::gate_tithe_of(n),
                    "captive": l::captive_index_of(n), "captiveName": l::captive_name_of(n), "roll5": l::gate_roll(n, 5.0)})
            }
            "marks" => {
                let n = n0();
                json!({"mods": l::gate_mods_of(n), "pt": l::gate_portents_of(n), "tithe": l::gate_tithe_of(n), "cap": l::captive_index_of(n)})
            }
            "marksCycleLength" => json!(l::gate_marks_cycle_length()),
            "portents" => {
                let w = words(&a[0]);
                let st = strs(&a[0]);
                let plan = b::night_plan(wref(&w));
                json!({"valid": valid(m::valid_gate_portents(wref(&w))), "line": l::portents_line(wref(&w)),
                    "words": m::gate_portents_words(wref(&w)), "bits": m::portent_bits(w.as_ref().and_then(|x| x.as_deref())),
                    "plan": {"key": plan.key, "pt": plan.pt, "root": plan.root, "floors": plan.floors, "walks": plan.walks},
                    "carry": l::marks_carry_portent(st.as_deref())})
            }
            "mods" => {
                let w = words(&a[0]);
                let st = strs(&a[0]);
                json!({"valid": valid(m::valid_gate_mods(wref(&w))), "words": m::gate_mods_words(st.as_deref()),
                    "line": l::marks_line(boss_name, st.as_deref()), "carry": l::marks_carry_portent(st.as_deref())})
            }
            "riseLine" => json!(l::rise_line(a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""))),
            "wrathLine" => json!(l::wrath_line(a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""))),
            "tables" => tables(),

            "attacks" => Value::Array(b::ATTACKS.iter().map(attack_json).collect()),
            "court" => {
                let (x, z) = (n0(), f(&a[1]));
                json!({"near": b::nearest_court(x, z), "inCourt": b::in_court(x, z, f(&a[2]) as usize, f(&a[3]))})
            }
            "walkwayOf" => opt(b::walkway_of(n0() as usize), |w| {
                json!({"k": w.k, "a": w.a, "b": w.b, "ax": w.ax, "az": w.az, "bx": w.bx, "bz": w.bz, "ux": w.ux, "uz": w.uz, "len": w.len})
            }),
            "walkFormed" => num(b::walk_formed(&fs(&a[0]), f(&a[1]) as usize, f(&a[2]))),
            "liveFloors" => {
                let w = words(&a[0]);
                json!(b::live_floors(&b::night_plan(wref(&w)), &fs(&a[1]), f(&a[2])))
            }
            "floor" => {
                let w = words(&a[0]);
                let plan = b::night_plan(wref(&w));
                let (xa, now, x, z) = (fs(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]));
                json!({"on": b::on_floor(x, z, &xa, now, f(&a[5]), &plan),
                    "clamp": b::clamp_to_floor(x, z, &xa, now, f(&a[6]), &plan).map(|p| ns(&p))})
            }
            "lv" => json!({"clamp": num(b::clamp_lv(n0())), "dps": num(b::dps_ref(n0())), "heal": num(b::heal_ref(n0()))}),
            "counts" => {
                let n = n0();
                json!({"crystal": num(b::crystal_count_for(n)), "harrier": num(b::harrier_count_for(n)), "sapper": num(b::sapper_count_for(n)),
                    "bearer": num(b::bearer_count_for(n)), "vanguard": num(b::vanguard_count_for(n)), "brand": num(b::brand_count_for(n))})
            }
            "hp" => {
                let (lvs, n) = (fs(&a[0]), f(&a[1]));
                json!({"crystal": num(b::crystal_hp_for(&lvs, n)), "harrier": num(b::harrier_hp_for(&lvs)),
                    "team": num(b::host_team_hp_for(b::SAPPER_TEAM_S, &lvs, n)), "tithe": num(b::tithe_hp_for(&lvs))})
            }
            "profile" => prof(&b::fight_profile(strict(&a[0]).as_deref())),
            "profileOf" => {
                let md = strict(&a[0]);
                let sd = a[2].as_bool().unwrap_or(false);
                json!({"of": prof(&b::profile_of(md.as_deref(), fo(&a[1]), sd)), "flame": prof(&b::flame_profile_of(md.as_deref(), fo(&a[1]), sd))})
            }
            "windupOf" => opt(b::attack_by_id(n0()), |x| num(b::windup_of(x, f(&a[1])))),
            "wrapYaw" => num(b::wrap_yaw(n0())),
            "keepInCourt" => ns(&b::keep_in_court(n0(), f(&a[1]), f(&a[2]), b::COURTS[f(&a[3]) as usize])),
            "finalCourt" => {
                let st = strs(&a[0]);
                json!({"final": b::final_court(st.as_deref()), "sunders": b::sunders(st.as_deref())})
            }
            "courtOfPhase" => json!(b::court_of_phase(n0())),
            "standsAt" => num(b::stands_at(n0(), f(&a[1]), fo(&a[2]))),
            "hasPart" => json!(b::has_part(n0(), f(&a[1]), f(&a[2]))),
            "xaWire" => json!(b::xa_wire(&fs(&a[0]))),
            "hostBlowUnder" => opt(b::host_blow_under(n0(), &b::fight_profile(strict(&a[1]).as_deref())), |h| {
                json!({"kind": h.kind, "key": h.key, "name": h.name, "windup": h.windup, "active": h.active, "recover": h.recover,
                    "r": h.r, "pct": h.pct, "base": h.base, "el": h.el})
            }),
            "hostAt" => {
                let mv = mv_of(&a[2]);
                json!({"host": ns(&b::host_at(3.0, 4.0, mv.as_ref(), f(&a[3]))), "boss": ns(&lk::boss_at(3.0, 4.0, mv.as_ref(), f(&a[3])))})
            }
            "ward" => {
                let cp = captive_of(&a[0]);
                let atk = (!a[1].is_null()).then(|| atk_word(&a[1]));
                let now = f(&a[2]);
                json!({"takes": b::ward_takes(cp.as_ref(), atk.as_ref()), "spent": b::captive_spent(cp.as_ref(), atk.as_ref(), now),
                    "open": atk.is_some() && b::reckon_open(atk.as_ref(), now)})
            }
            "leapAt" => opt(b::leap_at(&atk_word(&a[0]), f(&a[1])), |p| ns(&p)),
            "vgStages" => Value::Array(
                b::VG_STAGES
                    .iter()
                    .map(|st| {
                        json!({"floor": st.floor, "walk": st.walk, "waves": st.waves.iter().map(|w| json!({"kinds": w.kinds, "s": w.s,
                            "lord": w.lord})).collect::<Vec<_>>()})
                    })
                    .collect(),
            ),
            "hostKinds" => json!({"kinds": b::HOST_KINDS.iter().map(|k| json!({"id": k.id, "key": k.key, "r": k.r, "h": k.h,
                "speed": k.speed})).collect::<Vec<_>>(), "rise": ns(&b::HOST_RISE_MS), "standing": b::HOST_STANDING_MAX,
                "team": b::VG_TEAM_S, "share": b::VG_SHARE_X, "names": b::PHASE_NAMES}),

            "strike" => strike(a),
            "host" => {
                let atk = (!a[0].is_null()).then(|| s::HostAtk { at: f(&a[0]["at"]), x: f(&a[0]["x"]), z: f(&a[0]["z"]) });
                let (k, px, pz, now) = (f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]));
                json!({"verdict": s::host_verdict(atk.as_ref(), k, px, pz, now), "tele": s::host_telegraph_at(atk.as_ref(), k, now).as_ref().map(tele)})
            }
            "gaze" => json!(s::gaze_holds(n0(), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
            "wheelSlack" => num(s::wheel_slack(n0(), f(&a[1]), f(&a[2]))),
            "strikeDamage" => num(s::strike_damage(n0(), f(&a[1]), f(&a[2]))),
            "savedShare" => num(s::saved_share(n0(), f(&a[1]))),
            "poolUnder" => {
                let pools: Vec<s::LandPool> = arr(&a[0])
                    .iter()
                    .map(|p| s::LandPool {
                        x: f(&p["x"]),
                        z: f(&p["z"]),
                        r: f(&p["r"]),
                        from: f(&p["from"]),
                        until: f(&p["until"]),
                        pct: 0.0,
                        base: 0.0,
                        el: "",
                    })
                    .collect();
                opt(s::pool_under(&pools, f(&a[1]), f(&a[2]), f(&a[3])), |q| {
                    json!({"x": q.x, "z": q.z, "r": q.r, "from": q.from, "until": q.until})
                })
            }
            "segmentDistance" => num(s::segment_distance(n0(), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]), f(&a[5]))),

            "rite" => {
                let n = n0();
                let (from, to) = r::rite_window(n);
                let faithful: Vec<Value> =
                    r::rite_faithful_of(n).iter().map(|x| json!({"career": x.career, "summoner": x.summoner})).collect();
                json!({"offset": ns(&r::rite_offset(n)), "local": ns(&r::rite_local_of(n)), "native": ns(&r::rite_native_of(n, 120.0, 300.0)),
                    "window": {"from": from, "to": to}, "faithful": faithful, "tag": r::rite_kill_tag(n, 120.0, 300.0)})
            }
            "riteTime" => {
                let (n, now) = (n0(), f(&a[1]));
                json!({"holds": r::rite_holds(n, now), "heard": r::rite_heard(n, now), "stands": r::rite_stands(n, now, fo(&a[2])),
                    "cage": r::cage_stands(n, now)})
            }
            "riteRosterFell" => {
                let slain: Option<BTreeMap<String, f64>> = a[1].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), f(v))).collect());
                json!(r::rite_roster_fell(n0(), slain.as_ref(), a[2].as_bool().unwrap_or(false)))
            }

            "omenLines" => {
                let st = o::GATE_STORM_RING;
                json!({"omen": o::omen_time_line("Copperham, Daggerfall", "20:00"), "open": o::open_time_line("Copperham", "22:00"),
                    "seal": o::seal_time_line("Copperham", "00:00"), "rite": o::rite_omen_line(), "full": o::gate_sky_full_m(),
                    "storm": {"salt": st.salt, "near": st.near, "split": st.split, "far": st.far, "nearShare": st.near_share}})
            }
            "insideGateRing" => {
                let mk = (!a[0].is_null()).then(|| o::Ring { cx: f(&a[0]["cx"]), cy: f(&a[0]["cy"]), r: f(&a[0]["r"]) });
                json!(o::inside_gate_ring(mk.as_ref(), f(&a[1]), f(&a[2]), f(&a[3])))
            }
            "gateSceneXZ" => {
                let t = fs(&a[1]);
                ns(&o::gate_scene_xz(p2(&a[0]), [t[0], t[1], t[2]]))
            }
            "sky" => {
                let t = l::gate_times(n0());
                let (now, fell, dist) = (f(&a[1]), fo(&a[2]), f(&a[3]));
                json!({"phase": num(o::gate_sky_phase_weight(Some(&t), now, fell)), "near": num(o::gate_sky_near(dist)),
                    "w": num(o::gate_sky_weight(Some(&t), now, fell, dist))})
            }
            "skyNull" => num(o::gate_sky_phase_weight(None, 0.0, None)),
            "fellLines" => {
                let near = a[0].as_str();
                let top = strs(&a[1]);
                json!({"fell": o::fell_line(near, boss_name, top.as_deref()), "court": o::court_fell_line(near, boss_name, top.as_deref(), f(&a[2]))})
            }
            "gateTip" => {
                let c = (!a[3].is_null()).then(|| l::Countdown { to: statics(a[3]["to"].as_str().unwrap_or("")), ms: f(&a[3]["ms"]) });
                let phase = l::GATE_PHASES.into_iter().find(|p| Some(*p) == a[1].as_str()).unwrap_or("quiet");
                let tip = o::gate_tip(a[0].as_str().unwrap_or(""), phase, f(&a[2]), c.as_ref(), fo(&a[4]), l::gate_boss_of(f(&a[2])));
                json!({"title": tip.title, "lines": tip.lines})
            }
            "omenRun" => omen_run(a),

            "bayScan" => {
                let heights = a[1].as_bool().unwrap_or(false);
                let scan = si::scan_gate_pixels(&bay_of(&a[0], heights));
                let by: Map<String, Value> = scan.by_region.iter().map(|(r, l)| (r.to_string(), ns(l))).collect();
                let town_at: Vec<Value> =
                    scan.town_at.iter().enumerate().filter(|(_, t)| **t >= 0).map(|(p, t)| json!([p, t])).collect();
                let out = json!({"byRegion": by, "towns": scan.towns.iter().map(|t| town(t, true)).collect::<Vec<_>>(),
                    "townAt": town_at, "regions": ns(&si::gate_regions(&scan))});
                bay_scans.insert(heights, scan);
                out
            }
            "findGateSite" => {
                let heights = a[1].as_bool().unwrap_or(false);
                let scan = bay_scans.entry(heights).or_insert_with(|| si::scan_gate_pixels(&bay_of(&a[0], heights)));
                let names: Vec<&str> = arr(&a[3]).iter().map(|x| x.as_str().unwrap_or("")).collect();
                opt(si::find_gate_site(f(&a[2]), scan, &names).as_ref(), site_json)
            }
            "bayScanSlices" => {
                let bay = bay_of(&a[0], true);
                let mut sc = si::GateScanner::new();
                let (mut steps, mut n) = (0, 0);
                let regions = loop {
                    let mut more = || {
                        n += 1;
                        n % 37 != 0
                    };
                    if let Some(out) = sc.step(&bay, &mut more) {
                        break si::gate_regions(out);
                    }
                    steps += 1;
                };
                json!({"steps": steps, "regions": ns(&regions), "progress": sc.progress()})
            }
            "bayLaws" => json!({"claimed": si::politic_claimed(n0()), "sea": si::gate_sea_pixel(f(&a[1]), f(&a[2]))}),
            "theatreScan" => {
                let w = theatre_of(&a[0]);
                let th = f(&a[1]) as i64;
                let mut s = si::TheatreGateScanner::new(th);
                let scan = s.step(&w.towns, &w, None).cloned().expect("a whole scan");
                let by: Map<String, Value> = scan.by_area.iter().map(|(r, l)| (r.to_string(), ns(l))).collect();
                let out = json!({"byArea": by, "towns": scan.towns.iter().map(|t| town(t, false)).collect::<Vec<_>>(),
                    "townOf": scan.town_of.iter().map(|(k, t)| json!([k, t])).collect::<Vec<_>>(), "areas": ns(&si::theatre_gate_areas(&scan))});
                theatre_scans.insert(th, scan);
                out
            }
            "findTheatreGateSite" => {
                let th = f(&a[1]) as i64;
                let scan = theatre_scans.entry(th).or_insert_with(|| {
                    let w = theatre_of(&a[0]);
                    si::TheatreGateScanner::new(th).step(&w.towns, &w, None).cloned().expect("a whole scan")
                });
                let names = a[3].clone();
                let area_name = |k: i64| names.get(k.to_string()).and_then(Value::as_str).unwrap_or("").to_string();
                opt(si::find_theatre_gate_site(f(&a[2]), scan, &area_name).as_ref(), site_json)
            }
            "theatreSlices" => {
                let w = theatre_of(&a[0]);
                let mut s = si::TheatreGateScanner::new(f(&a[1]) as i64);
                let (mut steps, mut k) = (0, 0);
                loop {
                    let mut more = || {
                        k += 1;
                        k % 5 != 0
                    };
                    if s.step(&w.towns, &w, Some(&mut more)).is_some() {
                        break;
                    }
                    steps += 1;
                }
                json!({"steps": steps, "progress": s.progress()})
            }

            "midiNote" => json!(sc::midi_note(a[0].as_str().unwrap_or(""))),
            "song" => song(a[0].as_str().unwrap_or("")),
            "courtScoreFor" => json!(sc::court_score_for(score_state(&a[0]).as_ref(), f(&a[1]))),
            "courtScoreRun" => {
                let mut cs = sc::CourtScore::new();
                Value::Array(arr(&a[0]).iter().map(|st| json!(cs.want(score_state(&st[0]).as_ref(), f(&st[1])))).collect())
            }

            "gateCrowdMax" => num(cr::gate_crowd_max(if a[0].is_number() { n0() } else { f64::NAN })),
            "crowdDrawn" => {
                let peers: Vec<cr::Peer> = arr(&a[0])
                    .iter()
                    .map(|p| {
                        let at = fs(&p["at"]);
                        cr::Peer { id: p["id"].as_str().unwrap_or("").to_string(), at: [at[0], at[1], at[2]] }
                    })
                    .collect();
                let me = fs(&a[1]);
                let mates: HashSet<String> = arr(&a[3]).iter().filter_map(|x| x.as_str().map(String::from)).collect();
                let was: HashSet<String> = arr(&a[4]).iter().filter_map(|x| x.as_str().map(String::from)).collect();
                json!(cr::crowd_drawn(&peers, [me[0], me[1], me[2]], f(&a[2]), &|id| mates.contains(id), Some(&was), cr::GATE_CROWD_HOLD_M))
            }
            "crowdRun" => crowd_run(),

            "claimVerdict" => json!(cl::gate_claim_verdict(&a[0], (!a[1].is_null()).then_some(&a[1]))),
            "recordText" => json!(cl::gate_record_text(&a[0])),
            "claimTexts" => json!({"rec": cl::claim_recorded_text(7.0), "rite": cl::CLAIM_RITE_TEXT, "guest": cl::CLAIM_GUEST_TEXT,
                "guestRite": cl::CLAIM_GUEST_RITE_TEXT}),
            "receiptValid" => json!(rc::receipt_valid(&a[0])),
            "readReceipt" => json!(rc::read_receipt(a[0].as_str().unwrap_or(""))),
            "titheValid" => json!(rc::tithe_receipt_valid(&a[0])),
            "refusal" => json!(lk::gate_refusal_text(a[0].as_str().unwrap_or(""))),
            "courtWatch" => json!(lk::court_watch_text()),
            "captiveOfState" => {
                let c = a[0].as_array().map(|_| fs(&a[0]));
                opt(lk::captive_of_state(c.as_deref()), |c| json!({"at": c.at, "n": c.n, "f": c.f, "w": c.w, "s": c.s}))
            }
            "crossLaid" => {
                let w = words(&a[0]);
                let g = &a[2];
                let tg0 = g["tg"].get(0).map(p2);
                opt(lk::cross_laid(wref(&w), &fs(&a[1]), f(&g["a"]), f(&g["at"]), f(&g["x"]), f(&g["z"]), tg0), |v| {
                    json!(v.iter().map(|x| x.is_finite().then_some(*x)).collect::<Vec<_>>())
                })
            }
            "seatLive" => {
                let st = fs(&a[0]);
                json!(co::seat_live([st[0], st[1], st[2]], f(&a[1])))
            }
            "courtOk" => json!(co::court_ok(n0())),

            "activateRun" => activate_run(a),
            "spoilsIs" => {
                let ti = a[0].get("templateIndex").map(f);
                let group = a[0].get("group").and_then(Value::as_str);
                json!({"sigil": sp::is_sigil_stone(ti), "shard": sp::is_welkynd_shard(ti), "stone": sp::is_portal_stone(ti),
                    "book": sp::is_portal_book(ti, group)})
            }
            "stacks" => json!({"shards": num(sp::stack_count(n0())), "stones": num(sp::stack_count(n0()))}),
            "templates" => Value::Array(
                sp::GATE_TEMPLATES
                    .iter()
                    .map(|t| {
                        let mut o = Map::new();
                        for (k, v) in [
                            ("index", json!(t.index)),
                            ("name", json!(t.name)),
                            ("baseWeight", json!(t.base_weight)),
                            ("hitPoints", json!(t.hit_points)),
                            ("basePrice", json!(t.base_price)),
                            ("rarity", json!(t.rarity)),
                            ("worldTextureArchive", json!(t.world_texture_archive)),
                            ("worldTextureRecord", json!(t.world_texture_record)),
                        ] {
                            o.insert(k.into(), v);
                        }
                        for (k, v) in [
                            ("stackable", t.stackable),
                            ("bound", t.bound),
                            ("hasNoEncumbrance", t.has_no_encumbrance),
                            ("packOnly", t.pack_only),
                        ] {
                            if v {
                                o.insert(k.into(), true.into());
                            }
                        }
                        Value::Object(o)
                    })
                    .collect(),
            ),
            "gift" => {
                let due = sp::gift_due(a[0].as_f64(), f(&a[1]));
                json!({"stones": due, "book": due})
            }
            "consts" => consts(),
            _ => panic!("unknown case {name}"),
        }
    });
    let _ = same;
}
