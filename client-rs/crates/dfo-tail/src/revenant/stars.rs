//! RVN-STARS (`src/systems/revenant/revenantStars.js`): a sworn revenant's experience and level, its star points,
//! the star sky (the Blade, the Grave and the Road), the stars it holds, and what they do for it and its errands.

use serde_json::{json, Map, Value};

use super::js::{self, fin, get, i32_of, num, obj, round, to_number, to_uint32};

/// `RVN_XP`.
pub const XP_WON: f64 = 5.0;
pub const XP_WON_PER: f64 = 1.0;
pub const XP_WON_LEVEL_MOST: f64 = 30.0;
pub const XP_ERRAND: f64 = 15.0;
pub const XP_HARD_SHARE: f64 = 0.5;
pub const XP_ERRAND_LEVEL_MOST: i32 = 10;
/// `RVN_LEVEL_MAX`.
pub const LEVEL_MAX: i32 = 20;

fn n0(v: f64) -> f64 {
    if v.is_finite() && v > 0.0 {
        v
    } else {
        0.0
    }
}

/// `rvnXpWon(foeLevel)`.
pub fn xp_won(foe_level: f64) -> f64 {
    let l = n0(foe_level).floor();
    let l = if l == 0.0 { 1.0 } else { l };
    XP_WON + XP_WON_PER * XP_WON_LEVEL_MOST.min(l.max(1.0))
}

/// `rvnXpErrand(place, won, road)`: `days` and `danger` are the place's.
pub fn xp_errand(days: Option<f64>, danger: Option<f64>, won: bool, road: f64) -> f64 {
    let road = if road.is_nan() { 0.0 } else { road };
    (XP_ERRAND
        * n0(days.unwrap_or(f64::NAN))
        * (1.0 - road)
        * n0(danger.unwrap_or(f64::NAN))
        * if won { 1.0 } else { XP_HARD_SHARE })
    .floor()
}

/// `rvnXpForLevel(L)`.
pub fn xp_for_level(l: f64) -> f64 {
    if l <= 1.0 {
        0.0
    } else {
        round(75.0 * dfo_motor::camera::pow(l - 1.0, 1.7))
    }
}

/// `RVN_XP_MOST`.
pub fn xp_most() -> f64 {
    xp_for_level(f64::from(LEVEL_MAX))
}

/// `rvnXpOf(v)`: `Number(v)`'s whole, capped.
pub fn xp_of(v: Option<&Value>) -> f64 {
    xp_most().min(n0(to_number(v)).floor())
}

/// `rvnLevelOf(xp)`.
pub fn level_of(xp: f64) -> i32 {
    let mut l = 1;
    while l < LEVEL_MAX && n0(xp) >= xp_for_level(f64::from(l + 1)) {
        l += 1;
    }
    l
}

/// `rvnStarPoints(level, rank)`.
pub fn star_points(level: i32, rank: i32) -> i32 {
    (level.min(LEVEL_MAX) - 1).max(0) + (rank.min(5) - 1).max(0)
}

/// `rvnStarsOf(r)`: its experience, level, points, the next level's experience and how many stars it set.
pub fn stars_of(r: Option<&Value>) -> Value {
    let c = get(r, "companion");
    let xp = xp_of(get(c, "xp"));
    let level = level_of(xp);
    let held = match get(c, "stars") {
        Some(Value::Array(a)) => a.len(),
        _ => 1,
    };
    let rank = match get(r, "rank") {
        None | Some(Value::Null) => 1,
        v => i32_of(v),
    };
    obj(vec![
        ("xp", num(xp)),
        ("level", json!(level)),
        ("points", json!(star_points(level, rank))),
        ("next", if level < LEVEL_MAX { num(xp_for_level(f64::from(level + 1))) } else { Value::Null }),
        ("set", json!(held.saturating_sub(1))),
    ])
}

/// `RVN_STAR_STATS`.
pub const STAR_STATS: [&str; 11] =
    ["health", "blows", "art", "haste", "awaken", "odds", "haul", "road", "bold", "loyal", "rest"];

/// `RVN_STAR_MOST`.
pub fn star_most(k: &str) -> f64 {
    match k {
        "health" => 0.5,
        "blows" | "art" => 0.4,
        "haste" => 0.25,
        "awaken" | "bold" => 1.0,
        "odds" | "loyal" | "rest" => 0.5,
        "haul" => 0.4,
        "road" => 0.15,
        _ => 0.0,
    }
}

const RING: [f64; 5] = [150.0, 270.0, 390.0, 510.0, 640.0];

fn at(deg: f64, r: f64) -> [f64; 2] {
    let a = (deg * std::f64::consts::PI) / 180.0;
    [round(dfo_motor::jsmath::sin(a) * r), round(-dfo_motor::jsmath::cos(a) * r)]
}

/// A star of the sky.
#[derive(Clone, Debug, PartialEq)]
pub struct Star {
    pub id: &'static str,
    pub sec: &'static str,
    pub kind: &'static str,
    pub stats: Vec<(&'static str, f64)>,
    pub pos: [f64; 2],
    pub links: Vec<&'static str>,
}

impl Star {
    /// The JS's frozen record.
    pub fn to_value(&self) -> Value {
        let stats: Map<String, Value> = self.stats.iter().map(|(k, v)| (k.to_string(), num(*v))).collect();
        obj(vec![
            ("id", json!(self.id)),
            ("sec", json!(self.sec)),
            ("kind", json!(self.kind)),
            ("stats", Value::Object(stats)),
            // the JS's `-0` (a star straight above the oath) kept as a double
            ("pos", json!(self.pos.map(|x| if x == 0.0 && x.is_sign_negative() { json!(-0.0) } else { num(x) }))),
            ("links", json!(self.links)),
        ])
    }
}

type Row = (&'static str, &'static str, &'static [(&'static str, f64)]);

fn path(out: &mut Vec<Star>, sec: &'static str, deg: f64, stars: &[Row]) {
    for (i, (id, kind, stats)) in stars.iter().enumerate() {
        out.push(Star {
            id,
            sec,
            kind,
            stats: stats.to_vec(),
            pos: at(deg, RING[i]),
            links: vec![if i == 0 { "oath" } else { stars[i - 1].0 }],
        });
    }
}

/// `RVN_STARS`: the sky, in the JS's order.
pub fn stars() -> &'static [Star] {
    static SKY: std::sync::OnceLock<Vec<Star>> = std::sync::OnceLock::new();
    SKY.get_or_init(|| {
        let mut s =
            vec![Star { id: "oath", sec: "oath", kind: "start", stats: vec![], pos: [0.0, 0.0], links: vec![] }];
        path(
            &mut s,
            "blade",
            330.0,
            &[
                ("b_hp1", "small", &[("health", 0.05)]),
                ("b_hp2", "small", &[("health", 0.05)]),
                ("b_iron", "notable", &[("health", 0.1)]),
                ("b_hp3", "small", &[("health", 0.05)]),
                ("b_deathless", "keystone", &[("health", 0.25), ("blows", -0.1)]),
            ],
        );
        path(
            &mut s,
            "blade",
            30.0,
            &[
                ("b_bl1", "small", &[("blows", 0.04)]),
                ("b_bl2", "small", &[("blows", 0.04)]),
                ("b_relent", "notable", &[("blows", 0.08)]),
                ("b_bl3", "small", &[("blows", 0.04)]),
                ("b_rage", "keystone", &[("blows", 0.2), ("health", -0.1)]),
            ],
        );
        path(
            &mut s,
            "grave",
            90.0,
            &[
                ("g_pow1", "small", &[("art", 0.05)]),
                ("g_pow2", "small", &[("art", 0.05)]),
                ("g_focus", "notable", &[("art", 0.1)]),
                ("g_pow3", "small", &[("art", 0.05)]),
                ("g_pact", "keystone", &[("art", 0.15), ("health", -0.1)]),
            ],
        );
        path(
            &mut s,
            "grave",
            150.0,
            &[
                ("g_hst1", "small", &[("haste", 0.05)]),
                ("g_hst2", "small", &[("haste", 0.05)]),
                ("g_rite", "notable", &[("haste", 0.1)]),
                ("g_hst3", "small", &[("haste", 0.05)]),
            ],
        );
        s.push(Star {
            id: "g_wake",
            sec: "grave",
            kind: "notable",
            stats: vec![("awaken", 1.0)],
            pos: at(120.0, 470.0),
            links: vec!["g_focus", "g_rite"],
        });
        path(
            &mut s,
            "road",
            210.0,
            &[
                ("r_odd1", "small", &[("odds", 0.3)]),
                ("r_haul1", "small", &[("haul", 0.05)]),
                ("r_far", "notable", &[("road", 0.15), ("odds", 0.2)]),
                ("r_haul2", "small", &[("haul", 0.05)]),
                ("r_fortune", "keystone", &[("haul", 0.3), ("bold", 1.0)]),
            ],
        );
        path(
            &mut s,
            "road",
            270.0,
            &[
                ("r_loy1", "small", &[("loyal", 0.1)]),
                ("r_rest1", "small", &[("rest", 0.1)]),
                ("r_bound", "notable", &[("loyal", 0.2)]),
                ("r_rest2", "small", &[("rest", 0.1)]),
                ("r_vigil", "keystone", &[("rest", 0.3), ("loyal", 0.2), ("road", -0.1)]),
            ],
        );
        s
    })
}

/// `RVN_STAR_CROSS`.
pub const STAR_CROSS: [(&str, &str); 5] =
    [("b_iron", "b_relent"), ("b_relent", "g_focus"), ("g_rite", "r_far"), ("r_far", "r_bound"), ("r_bound", "b_iron")];

/// `rvnStarOf(id)`.
pub fn star_of(id: &str) -> Option<&'static Star> {
    stars().iter().find(|s| s.id == id)
}

/// `RVN_STAR_EDGES`.
pub fn star_edges() -> Vec<(&'static str, &'static str)> {
    let mut e: Vec<(&str, &str)> = stars().iter().flat_map(|s| s.links.iter().map(move |l| (*l, s.id))).collect();
    e.extend(STAR_CROSS);
    e
}

/// `rvnNeighboursOf(id)`: in the order the edges first name them.
pub fn neighbours_of(id: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if star_of(id).is_none() {
        return out;
    }
    for (a, b) in star_edges() {
        let n = if a == id {
            b
        } else if b == id {
            a
        } else {
            continue;
        };
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// `rvnHeldStars(ids, points)`: the stars of `ids` that join the oath, grown in the asked order, at most `points`.
pub fn held_stars(ids: Option<&Value>, points: f64) -> Vec<&'static str> {
    let points = points.floor();
    let mut want: Vec<&'static str> = Vec::new();
    if let Some(a) = ids.and_then(Value::as_array) {
        for id in a.iter().filter_map(Value::as_str) {
            if id != "oath" {
                if let Some(s) = star_of(id) {
                    if !want.contains(&s.id) {
                        want.push(s.id);
                    }
                }
            }
        }
    }
    let mut out = vec!["oath"];
    let mut grew = true;
    while grew && ((out.len() - 1) as f64) < points {
        grew = false;
        for id in &want {
            if (out.len() - 1) as f64 >= points {
                break;
            }
            if out.contains(id) || !neighbours_of(id).iter().any(|n| out.contains(n)) {
                continue;
            }
            out.push(id);
            grew = true;
        }
    }
    out
}

/// A list of star ids as JSON.
pub fn ids_value(ids: &[&str]) -> Value {
    json!(ids)
}

/// `rvnTakesBack(held, id)`: the stars lost with `id` (it, then those no longer joined to the oath).
pub fn takes_back(held: Option<&Value>, id: &str) -> Vec<&'static str> {
    let mut h: Vec<&'static str> = held_stars(held, f64::INFINITY);
    let Some(me) = h.iter().position(|x| *x == id) else { return vec![] };
    if id == "oath" {
        return vec![];
    }
    let own = h.remove(me);
    let mut reach = vec!["oath"];
    let mut stack = vec!["oath"];
    while let Some(cur) = stack.pop() {
        for n in neighbours_of(cur) {
            if h.contains(&n) && !reach.contains(&n) {
                reach.push(n);
                stack.push(n);
            }
        }
    }
    let mut out = vec![own];
    out.extend(h.into_iter().filter(|x| !reach.contains(x)));
    out
}

/// `rvnWayTo(held, id)`: the stars to take to reach `id`, nearest first; `None` for no such star.
pub fn way_to(held: Option<&Value>, id: &str) -> Option<Vec<&'static str>> {
    let h = held_stars(held, f64::INFINITY);
    star_of(id)?;
    if h.contains(&id) {
        return Some(vec![]);
    }
    let mut from: Vec<(&'static str, Option<&'static str>)> = h.iter().map(|q| (*q, None)).collect();
    let mut queue: std::collections::VecDeque<&'static str> = h.iter().copied().collect();
    while let Some(cur) = queue.pop_front() {
        for n in neighbours_of(cur) {
            if from.iter().any(|(k, _)| *k == n) {
                continue;
            }
            from.push((n, Some(cur)));
            if n == id {
                let mut way = Vec::new();
                let mut x = Some(n);
                while let Some(xx) = x.filter(|xx| !h.contains(xx)) {
                    way.insert(0, xx);
                    x = from.iter().find(|(k, _)| *k == xx).and_then(|(_, p)| *p);
                }
                return Some(way);
            }
            queue.push_back(n);
        }
    }
    None
}

fn r4(x: f64) -> f64 {
    round(x * 10000.0) / 10000.0
}

/// `RVN_STAR_LEAST`: each stat's floor, the sum of its losses.
pub fn star_least(k: &str) -> f64 {
    r4(stars().iter().fold(0.0, |n, s| n + s.stats.iter().find(|(x, _)| *x == k).map_or(0.0, |(_, v)| v.min(0.0))))
}

/// A star sum: each stat in `RVN_STAR_STATS` order.
#[derive(Clone, Debug, PartialEq)]
pub struct StarStats(pub [f64; 11]);

impl StarStats {
    /// The stat named `k` (0 for no such stat).
    pub fn get(&self, k: &str) -> f64 {
        STAR_STATS.iter().position(|x| *x == k).map_or(0.0, |i| self.0[i])
    }
    /// The JS's object.
    pub fn to_value(&self) -> Value {
        let m: Map<String, Value> = STAR_STATS.iter().zip(self.0).map(|(k, v)| (k.to_string(), num(v))).collect();
        Value::Object(m)
    }
}

/// `rvnStarStats(held)`.
pub fn star_stats(held: Option<&Value>) -> StarStats {
    let mut out = [0.0; 11];
    for id in held_stars(held, f64::INFINITY) {
        if let Some(s) = star_of(id) {
            for (k, v) in &s.stats {
                if let Some(i) = STAR_STATS.iter().position(|x| x == k) {
                    out[i] = r4(out[i] + v);
                }
            }
        }
    }
    for (i, k) in STAR_STATS.iter().enumerate() {
        out[i] = star_least(k).max(star_most(k).min(out[i]));
    }
    StarStats(out)
}

/// `rvnStatsOf(r)`: a sworn one's star sum (none for any other).
pub fn stats_of(r: Option<&Value>) -> StarStats {
    let c = get(r, "companion");
    if super::js::truthy(get(r, "sworn")) && get(c, "stars").is_some_and(Value::is_array) {
        let points = to_number(get(Some(&stars_of(r)), "points"));
        let held = held_stars(get(c, "stars"), points);
        star_stats(Some(&json!(held)))
    } else {
        star_stats(Some(&json!(["oath"])))
    }
}

/// `rvnStatScale(stats, key)`.
pub fn stat_scale(stats: &StarStats, key: &str) -> f64 {
    let v = stats.get(key);
    0.1f64.max(1.0 + if v.is_nan() { 0.0 } else { v })
}

/// `rvnAwakened(r)`.
pub fn awakened(r: Option<&Value>) -> bool {
    stats_of(r).get("awaken") > 0.0
}

/// `rvnLoyaltyMove(r, d, c)`: a loss shrunk by its Loyal stars, the fraction carried in the companion `c`'s
/// `lossCarry`. Returns the whole move and, where `c` is given and the move is a loss, the carry to write back.
pub fn loyalty_move(r: Option<&Value>, d: f64, c: Option<&Value>) -> (f64, Option<f64>) {
    if d.is_nan() || d >= 0.0 {
        return (d, None);
    }
    let had = fin(get(c, "lossCarry")).unwrap_or(0.0);
    let exact = d * (1.0 - stats_of(r).get("loyal")) + had;
    let whole = (exact - 1e-9).ceil();
    let carry = js::truthy(c).then(|| round((exact - whole) * 1e6) / 1e6);
    (whole, carry)
}

/// `rvnRestMinutes(r, minutes)`.
pub fn rest_minutes(r: Option<&Value>, minutes: f64) -> f64 {
    round(minutes * (1.0 - stats_of(r).get("rest")))
}

/// An errand's sky: its Road stars (`rvnErrandSky`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ErrandSky {
    pub odds: f64,
    pub haul: f64,
    pub road: f64,
    pub bold: bool,
}

impl ErrandSky {
    /// `{ odds, haul, road, bold }`.
    pub fn to_value(&self) -> Value {
        obj(vec![
            ("odds", num(self.odds)),
            ("haul", num(self.haul)),
            ("road", num(self.road)),
            ("bold", json!(self.bold)),
        ])
    }
}

/// `rvnErrandSky(r)`.
pub fn errand_sky(r: Option<&Value>) -> ErrandSky {
    let s = stats_of(r);
    ErrandSky { odds: s.get("odds"), haul: s.get("haul"), road: s.get("road"), bold: s.get("bold") > 0.0 }
}

/// `rvnErrandSkyOf(v)`: a saved sky, each stat held to its bounds.
pub fn errand_sky_of(v: Option<&Value>) -> Option<ErrandSky> {
    if !v.is_some_and(Value::is_object) && !v.is_some_and(Value::is_array) {
        return None;
    }
    let n = |k: &str| star_least(k).max(star_most(k).min(fin(get(v, k)).unwrap_or(0.0)));
    Some(ErrandSky { odds: n("odds"), haul: n("haul"), road: n("road"), bold: super::js::is_true(get(v, "bold")) })
}

/// `x >>> 0` for a JSON number (a seed).
pub fn seed_of(v: Option<&Value>) -> u32 {
    to_uint32(to_number(v))
}
