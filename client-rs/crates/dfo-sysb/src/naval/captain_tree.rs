//! The captain's level and sky of stars (src/systems/naval/captainTree.js): XP off the log, the level and its points,
//! the stars a captain holds and what they do to her ship, her crew's drill and her balls.
//!
//! The client decides (src/systems/naval/captainTree.js `starStats` and the seams that read it): the page reads the held stars off its
//! own save and scales its ship, guns and boarders. The server would need the captain's log and held stars in the
//! record (src/systems/naval/seaFight.js `seaStarHeld` already checks a held star for the judge).

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::OnceLock;

use dfo_motor::jsmath::{cos, sin};
use dfo_sea::gunnery::{natural_shot, shot_gun, shot_id, Gun};
use serde_json::Value;

use crate::js::round;

/// The world's league in metres (src/world/ethericSea.js `LEAGUE_M`).
pub const LEAGUE_M: f64 = 4828.0;
pub const TRADED_GOLD: f64 = 40.0;
pub const CAPTAIN_LEVEL_MAX: f64 = 30.0;
pub const RELOAD_LEAST: f64 = 0.5;
/// Grapeshot's reach (src/systems/naval/shotKinds.js `GRAPE_FULL_S`, `GRAPE_SPENT_S`).
pub const GRAPE_FULL_S: f64 = 1.2;
pub const GRAPE_SPENT_S: f64 = 2.6;

/// The deeds' worth (`CAPTAIN_XP`): a sinking's and a taking's by trade, in its order.
pub const XP_SUNK: [(&str, f64); 5] =
    [("pirate", 40.0), ("merchant", 25.0), ("navy", 50.0), ("ether", 60.0), ("legend", 300.0)];
pub const XP_TAKEN: [(&str, f64); 5] =
    [("pirate", 60.0), ("merchant", 40.0), ("navy", 75.0), ("ether", 90.0), ("legend", 400.0)];
pub const XP_REPELLED: f64 = 30.0;
pub const XP_CLAIMED: f64 = 20.0;
pub const XP_CONTRACT: f64 = 50.0;
pub const XP_LEAGUE: f64 = 12.0;
pub const XP_MAP: f64 = 40.0;
pub const XP_ISLAND: f64 = 25.0;
pub const XP_DEEP: f64 = 15.0;
pub const XP_TRADED: f64 = 1.0;

/// THE STATS a star can carry (`CAPTAIN_STATS`), in order; [`Stats`] is indexed by it.
pub const CAPTAIN_STATS: [&str; 15] = [
    "way", "oars", "turn", "cargo", "hull", "repair", "trade", "harm", "reload", "aim", "grape", "chain", "heated",
    "boarders", "reach",
];
/// A held sky's stats, by [`CAPTAIN_STATS`]' order.
pub type Stats = [f64; 15];

fn n0(v: Option<&Value>) -> f64 {
    match v.and_then(Value::as_f64) {
        Some(x) if x.is_finite() && x > 0.0 => x,
        _ => 0.0,
    }
}

/// The captain's XP from their log (`captainXpOf`); a log it cannot read is 0.
pub fn captain_xp_of(log: &Value) -> f64 {
    if !log.is_object() && !log.is_array() {
        return 0.0;
    }
    let mut xp = 0.0;
    for (trade, w) in XP_SUNK {
        xp += n0(log.get("sunk").and_then(|s| s.get(trade))) * w;
    }
    for (trade, w) in XP_TAKEN {
        xp += n0(log.get("taken").and_then(|s| s.get(trade))) * w;
    }
    xp += n0(log.get("repelled")) * XP_REPELLED + n0(log.get("claimed")) * XP_CLAIMED;
    match log.get("contracts") {
        Some(Value::Object(m)) => m.values().for_each(|v| xp += n0(Some(v)) * XP_CONTRACT),
        Some(Value::Array(a)) => a.iter().for_each(|v| xp += n0(Some(v)) * XP_CONTRACT),
        _ => {}
    }
    xp += (n0(log.get("sailed")) / LEAGUE_M).floor() * XP_LEAGUE;
    xp += n0(log.get("maps")) * XP_MAP + n0(log.get("islands")) * XP_ISLAND + n0(log.get("deepest")) * XP_DEEP;
    xp += (n0(log.get("traded")) / TRADED_GOLD).floor() * XP_TRADED;
    xp.floor()
}

/// The XP level `l` begins at, 100 x (l - 1)^1.6 (`xpForLevel`).
pub fn xp_for_level(l: f64) -> f64 {
    if l <= 1.0 {
        0.0
    } else {
        round(100.0 * dfo_motor::camera::pow(l - 1.0, 1.6))
    }
}

/// A captain's level for their XP, 1 to CAPTAIN_LEVEL_MAX (`levelOf`).
pub fn level_of(xp: f64) -> f64 {
    let x = if xp.is_finite() && xp > 0.0 { xp } else { 0.0 };
    let mut l = 1.0;
    while l < CAPTAIN_LEVEL_MAX && x >= xp_for_level(l + 1.0) {
        l += 1.0;
    }
    l
}

/// The points a level gives, one a level past the first (`starPoints`).
pub fn star_points(level: f64) -> f64 {
    (f64::from(crate::js::to_int32(level)).min(CAPTAIN_LEVEL_MAX) - 1.0).max(0.0)
}

/// A captain's whole reading (`captainOf`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Captain {
    pub xp: f64,
    pub level: f64,
    pub points: f64,
    /// The XP the next level begins at; `None` at the top.
    pub next: Option<f64>,
}

/// `captainOf(log)`.
pub fn captain_of(log: &Value) -> Captain {
    let xp = captain_xp_of(log);
    let level = level_of(xp);
    Captain {
        xp,
        level,
        points: star_points(level),
        next: (level < CAPTAIN_LEVEL_MAX).then(|| xp_for_level(level + 1.0)),
    }
}

/// One star of the sky.
#[derive(Debug, Clone, PartialEq)]
pub struct Star {
    pub id: &'static str,
    pub sec: &'static str,
    pub kind: &'static str,
    /// The stats it carries, in the JS's key order.
    pub stats: Vec<(&'static str, f64)>,
    pub pos: [f64; 2],
    pub links: Vec<&'static str>,
}

const RING: [f64; 5] = [150.0, 270.0, 390.0, 510.0, 640.0];
type Row = (&'static str, &'static str, &'static [(&'static str, f64)]);

fn at(deg: f64, r: f64) -> [f64; 2] {
    let a = (deg * std::f64::consts::PI) / 180.0;
    [round(sin(a) * r), round(-cos(a) * r)]
}

fn path(out: &mut Vec<Star>, sec: &'static str, deg: f64, stars: &[Row]) {
    for (i, (id, kind, stats)) in stars.iter().enumerate() {
        out.push(Star {
            id,
            sec,
            kind,
            stats: stats.to_vec(),
            pos: at(deg, RING[i]),
            links: vec![if i == 0 { "helm" } else { stars[i - 1].0 }],
        });
    }
}

fn single(
    id: &'static str,
    kind: &'static str,
    stats: &[(&'static str, f64)],
    pos: [f64; 2],
    link: &'static str,
) -> Star {
    Star { id, sec: "commander", kind, stats: stats.to_vec(), pos, links: vec![link] }
}

/// THE SKY (`CAPTAIN_STARS`): the Helm and its eight paths, in the JS's order.
pub fn captain_stars() -> &'static [Star] {
    static SKY: OnceLock<Vec<Star>> = OnceLock::new();
    SKY.get_or_init(|| {
        let mut s =
            vec![Star { id: "helm", sec: "helm", kind: "start", stats: vec![], pos: [0.0, 0.0], links: vec![] }];
        path(
            &mut s,
            "master",
            225.0,
            &[
                ("m_way1", "small", &[("way", 0.03)]),
                ("m_way2", "small", &[("way", 0.03)]),
                ("m_clean", "notable", &[("way", 0.06)]),
                ("m_way3", "small", &[("way", 0.03)]),
                ("m_wind", "keystone", &[("way", 0.12), ("oars", -0.12)]),
            ],
        );
        path(
            &mut s,
            "master",
            255.0,
            &[
                ("m_oar1", "small", &[("oars", 0.05)]),
                ("m_turn1", "small", &[("turn", 0.06)]),
                ("m_quick", "notable", &[("turn", 0.12), ("oars", 0.05)]),
                ("m_oar2", "small", &[("oars", 0.05)]),
            ],
        );
        path(
            &mut s,
            "master",
            285.0,
            &[
                ("m_hold1", "small", &[("cargo", 0.06)]),
                ("m_hold2", "small", &[("cargo", 0.06)]),
                ("m_deep", "notable", &[("cargo", 0.12)]),
                ("m_trade1", "small", &[("trade", 0.2)]),
                ("m_prince", "keystone", &[("cargo", 0.25), ("trade", 0.3), ("harm", -0.1)]),
            ],
        );
        path(
            &mut s,
            "master",
            315.0,
            &[
                ("m_hull1", "small", &[("hull", 0.04)]),
                ("m_rep1", "small", &[("repair", 0.15)]),
                ("m_oak", "notable", &[("hull", 0.08), ("repair", 0.1)]),
                ("m_hull2", "small", &[("hull", 0.04)]),
                ("m_iron", "keystone", &[("hull", 0.2), ("way", -0.08)]),
            ],
        );
        path(
            &mut s,
            "commander",
            45.0,
            &[
                ("c_rel1", "small", &[("reload", 0.03)]),
                ("c_rel2", "small", &[("reload", 0.03)]),
                ("c_drill", "notable", &[("reload", 0.06)]),
                ("c_harm1", "small", &[("harm", 0.04)]),
                ("c_line", "keystone", &[("harm", 0.15), ("reload", -0.1)]),
            ],
        );
        path(
            &mut s,
            "commander",
            75.0,
            &[
                ("c_aim1", "small", &[("aim", 0.06)]),
                ("c_aim2", "small", &[("aim", 0.06)]),
                ("c_long", "notable", &[("aim", 0.12)]),
                ("c_harm2", "small", &[("harm", 0.04)]),
            ],
        );
        path(&mut s, "commander", 105.0, &[("c_shot1", "small", &[("harm", 0.03)])]);
        s.push(single("c_grape", "notable", &[("grape", 0.3)], at(92.0, 290.0), "c_shot1"));
        s.push(single("c_chain", "notable", &[("chain", 0.3)], at(118.0, 290.0), "c_shot1"));
        s.push(single("c_hot", "notable", &[("heated", 0.5)], at(105.0, 430.0), "c_grape"));
        path(
            &mut s,
            "commander",
            135.0,
            &[
                ("c_board1", "small", &[("boarders", 1.0)]),
                ("c_ram1", "small", &[("reach", 0.15)]),
                ("c_irons", "notable", &[("reach", 0.25), ("boarders", 1.0)]),
                ("c_board2", "small", &[("boarders", 1.0)]),
                ("c_creed", "keystone", &[("boarders", 2.0), ("hull", -0.1)]),
            ],
        );
        s
    })
}

/// The stars joined across paths (`CAPTAIN_CROSS`).
pub const CAPTAIN_CROSS: [(&str, &str); 7] = [
    ("m_clean", "m_quick"),
    ("m_quick", "m_deep"),
    ("m_deep", "m_oak"),
    ("c_drill", "c_long"),
    ("c_long", "c_grape"),
    ("c_chain", "c_hot"),
    ("c_hot", "c_irons"),
];

/// A star by its id (`starOf`).
pub fn star_of(id: &str) -> Option<&'static Star> {
    captain_stars().iter().find(|s| s.id == id)
}

/// Every line of the sky, once each (`CAPTAIN_EDGES`).
pub fn captain_edges() -> Vec<(&'static str, &'static str)> {
    let mut e: Vec<_> = captain_stars().iter().flat_map(|s| s.links.iter().map(move |l| (*l, s.id))).collect();
    e.extend(CAPTAIN_CROSS);
    e
}

fn neighbours() -> &'static HashMap<&'static str, Vec<&'static str>> {
    static N: OnceLock<HashMap<&'static str, Vec<&'static str>>> = OnceLock::new();
    N.get_or_init(|| {
        let mut m: HashMap<&'static str, Vec<&'static str>> = captain_stars().iter().map(|s| (s.id, vec![])).collect();
        for (a, b) in captain_edges() {
            for (x, y) in [(a, b), (b, a)] {
                if let Some(v) = m.get_mut(x) {
                    if !v.contains(&y) {
                        v.push(y);
                    }
                }
            }
        }
        m
    })
}

/// The stars beside `id`, in the JS Set's order (`neighboursOf`).
pub fn neighbours_of(id: &str) -> Vec<&'static str> {
    neighbours().get(id).cloned().unwrap_or_default()
}

/// A held sky through its door (`heldStars`): the Helm and known stars, once each, each joined to the Helm through
/// held stars, no more than `points` past the Helm. `ids` is read as the JS reads any value: only strings count.
pub fn held_stars(ids: &Value, points: f64) -> Vec<&'static str> {
    let mut want: Vec<&'static str> = Vec::new();
    for id in ids.as_array().into_iter().flatten().filter_map(Value::as_str) {
        if let Some(s) = star_of(id).filter(|s| s.id != "helm") {
            if !want.contains(&s.id) {
                want.push(s.id);
            }
        }
    }
    let mut out = vec!["helm"];
    let mut seen: HashSet<&str> = out.iter().copied().collect();
    let mut grew = true;
    while grew && ((out.len() - 1) as f64) < points {
        grew = false;
        for id in &want {
            if (out.len() - 1) as f64 >= points {
                break;
            }
            if seen.contains(id) || !neighbours_of(id).iter().any(|n| seen.contains(n)) {
                continue;
            }
            seen.insert(id);
            out.push(id);
            grew = true;
        }
    }
    out
}

fn held_set(held: &Value) -> Vec<&'static str> {
    held_stars(held, f64::INFINITY)
}

/// Whether `id` can be taken now (`takeable`).
pub fn takeable(held: &Value, id: &str, points: f64) -> bool {
    let h = held_set(held);
    star_of(id).is_some()
        && !h.contains(&id)
        && neighbours_of(id).iter().any(|n| h.contains(n))
        && ((h.len() - 1) as f64) < points
}

/// The stars a star given back takes with it (`takesBack`): itself first, then every held star joined to the Helm
/// only through it; empty for the Helm or a star not held.
pub fn takes_back(held: &Value, id: &str) -> Vec<&'static str> {
    let mut h = held_set(held);
    let Some(pos) = h.iter().position(|x| *x == id) else { return vec![] };
    if id == "helm" {
        return vec![];
    }
    let me = h.remove(pos);
    let mut reach: HashSet<&str> = HashSet::from(["helm"]);
    let mut stack = vec!["helm"];
    while let Some(cur) = stack.pop() {
        for n in neighbours_of(cur) {
            if h.contains(&n) && reach.insert(n) {
                stack.push(n);
            }
        }
    }
    let mut out = vec![me];
    out.extend(h.into_iter().filter(|x| !reach.contains(x)));
    out
}

/// Whether `id` can be given back alone (`refundable`).
pub fn refundable(held: &Value, id: &str) -> bool {
    takes_back(held, id).len() == 1
}

/// The shortest way from the held sky to `id`, nearest first (`wayTo`): empty when held, `None` where none.
pub fn way_to(held: &Value, id: &str) -> Option<Vec<&'static str>> {
    let h = held_set(held);
    star_of(id)?;
    if h.contains(&id) {
        return Some(vec![]);
    }
    let mut from: HashMap<&str, Option<&'static str>> = h.iter().map(|q| (*q, None)).collect();
    let mut queue: VecDeque<&'static str> = h.iter().copied().collect();
    while let Some(cur) = queue.pop_front() {
        for n in neighbours_of(cur) {
            if from.contains_key(n) {
                continue;
            }
            from.insert(n, Some(cur));
            if n == id {
                let mut way = Vec::new();
                let mut x = Some(n);
                while let Some(s) = x.filter(|s| !h.contains(s)) {
                    way.insert(0, s);
                    x = from.get(s).copied().flatten();
                }
                return Some(way);
            }
            queue.push_back(n);
        }
    }
    None
}

/// THE STATS of a held sky (`starStats`).
pub fn star_stats(held: &Value) -> Stats {
    let mut out = [0.0; 15];
    for id in held_set(held) {
        for (k, v) in star_of(id).map(|s| s.stats.as_slice()).unwrap_or_default() {
            if let Some(i) = CAPTAIN_STATS.iter().position(|s| s == k) {
                out[i] = round((out[i] + v) * 10000.0) / 10000.0;
            }
        }
    }
    out
}

/// A stat of a sky, 0 for a key no star carries.
pub fn stat(stats: &Stats, key: &str) -> f64 {
    CAPTAIN_STATS.iter().position(|s| *s == key).map_or(0.0, |i| stats[i])
}

/// A stat's multiple of the ship's own number, never under 0.1 (`statScale`); `None` stats is no stars.
pub fn stat_scale(stats: Option<&Stats>, key: &str) -> f64 {
    let v = stats.map_or(0.0, |s| stat(s, key));
    (1.0 + if v.is_nan() { 0.0 } else { v }).max(0.1)
}

/// Her refits (src/systems/fleet.js `refitOf`) as her captain's stars better them (`captainRefit`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refit {
    pub cargo: f64,
    pub speed: f64,
    pub hull: f64,
    pub guns: f64,
    pub oars: f64,
    pub turn: f64,
}

/// `captainRefit(refit, stats)`: `oars` and `turn` are set from the stars.
pub fn captain_refit(refit: Option<Refit>, stats: Option<&Stats>) -> Option<Refit> {
    let r = refit?;
    Some(Refit {
        cargo: r.cargo * stat_scale(stats, "cargo"),
        speed: r.speed * stat_scale(stats, "way"),
        hull: r.hull * stat_scale(stats, "hull"),
        guns: r.guns * stat_scale(stats, "harm"),
        oars: stat_scale(stats, "oars"),
        turn: stat_scale(stats, "turn"),
    })
}

/// Her crew's worth as her captain's stars drill them (`captainWorth`): `(reload, mend, hands)`.
pub fn captain_worth(reload: f64, mend: f64, hands: f64, stats: Option<&Stats>) -> (f64, f64, f64) {
    let Some(s) = stats else { return (reload, mend, hands) };
    (
        crate::js::max(reload * (1.0 - stat(s, "reload")), RELOAD_LEAST),
        mend * stat_scale(stats, "repair"),
        crate::js::max(hands + round(stat(s, "boarders")), 0.0),
    )
}

/// A ball's gun with the shot locker's stars over it, and heated shot's chance of fire multiple (`fireK`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StruckGun {
    pub gun: Gun,
    pub fire_k: Option<f64>,
}

/// A ball of the captain's as it strikes (`captainShot`).
pub fn captain_shot(gun_kind: &str, gun: Gun, shot: Option<&str>, stats: Option<&Stats>) -> StruckGun {
    let plain = StruckGun { gun, fire_k: None };
    let Some(st) = stats else { return plain };
    if gun_kind == "barrel" {
        return plain;
    }
    let s = shot.map_or_else(|| natural_shot(gun_kind), shot_id);
    let has = |k: &str| {
        let v = stat(st, k);
        v != 0.0 && !v.is_nan()
    };
    match s {
        "grape" if has("grape") => {
            StruckGun { gun: Gun { crew: gun.crew * stat_scale(stats, "grape"), ..gun }, fire_k: None }
        }
        "chain" if has("chain") => {
            StruckGun { gun: Gun { sail: gun.sail * stat_scale(stats, "chain"), ..gun }, fire_k: None }
        }
        "heated" if has("heated") => StruckGun { gun, fire_k: Some(stat_scale(stats, "heated")) },
        _ => plain,
    }
}

/// Grapeshot's men by its flight `t` (src/systems/naval/shotKinds.js `shotReach`).
pub fn shot_reach(shot: Option<&str>, t: f64) -> f64 {
    match shot {
        Some(s) if shot_id(s) == "grape" && t > GRAPE_FULL_S => {
            1.0 - 0.5 * ((t - GRAPE_FULL_S) / (GRAPE_SPENT_S - GRAPE_FULL_S)).min(1.0)
        }
        _ => 1.0,
    }
}

/// The gun a ball struck with (`struckGun`): its load's, the stars over it, grapeshot's men by its time aloft.
pub fn struck_gun(gun_kind: &str, gun: Gun, shot: Option<&str>, t: f64, stats: Option<&Stats>) -> StruckGun {
    let mut g = captain_shot(gun_kind, shot_gun(gun_kind, gun, shot), shot, stats);
    let reach = shot_reach(shot, t);
    if reach < 1.0 {
        g.gun.crew *= reach;
    }
    g
}
