//! The Shattered Hour's frame and the Orrery of Endings, ported from `src/net/superDungeon/sdBrain.js`: where the
//! stages stand, the realm's frame, the stones, their gearing, riddles and turns, all drawn from the slot alike on the
//! relay and every client.
//!
//! The stones' rights and the turn judge (`orreryRights*`, `orreryMayTurn`, `orreryWaited`, `orreryTurned`,
//! `orreryLashed`, `orreryJudge`) are the realm's and the Spire brain's on the server; they are not here.

use serde::Serialize;

use super::front::mulberry;
use super::marks::{sd_marks_law, sd_marks_of};

/// The Threshold's centre in the dungeon's frame.
pub const SD_REALM_ORIGIN: [f64; 3] = [25.6, 0.0, 25.6];
/// A disc in the realm's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdDisc {
    pub x: f64,
    pub z: f64,
    pub r: f64,
}
pub const SD_THRESHOLD: SdDisc = SdDisc { x: 0.0, z: 0.0, r: 8.0 };
/// The walk from the Threshold to the Orrery: its line, its span and its half width.
pub const SD_WALK: (f64, f64, f64, f64) = (0.0, 7.0, 25.0, 2.0);
pub const SD_ORRERY: SdDisc = SdDisc { x: 0.0, z: 42.0, r: 18.0 };
/// The Steps' span along z.
pub const SD_STEPS: (f64, f64) = (60.0, 220.0);
pub const SD_ARENA: SdDisc = SdDisc { x: 0.0, z: 246.0, r: 26.0 };
/// The arena's four brass pillars: this far out on its diagonals, this thick and this tall.
pub const SD_PILLAR_R: f64 = 16.0;
pub const SD_PILLAR_W: f64 = 1.6;
pub const SD_PILLAR_H: f64 = 14.0;

/// A point in the realm's frame, in the dungeon's.
pub fn realm_to_dungeon(x: f64, y: f64, z: f64) -> [f64; 3] {
    [SD_REALM_ORIGIN[0] + x, SD_REALM_ORIGIN[1] + y, SD_REALM_ORIGIN[2] + z]
}
/// A point in the dungeon's frame, in the realm's.
pub fn dungeon_to_realm(x: f64, y: f64, z: f64) -> [f64; 3] {
    [x - SD_REALM_ORIGIN[0], y - SD_REALM_ORIGIN[1], z - SD_REALM_ORIGIN[2]]
}

/// One of the Orrery's stones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdStone {
    pub key: &'static str,
    pub name: &'static str,
    pub sign: &'static str,
}
/// The stones, in the wire's order.
pub const SD_STONES: [SdStone; 6] = [
    SdStone { key: "daggerfall", name: "Daggerfall", sign: "the lion" },
    SdStone { key: "sentinel", name: "Sentinel", sign: "the sun" },
    SdStone { key: "wayrest", name: "Wayrest", sign: "the ship" },
    SdStone { key: "orsinium", name: "Orsinium", sign: "the tusk" },
    SdStone { key: "underking", name: "the Underking", sign: "the crown of bone" },
    SdStone { key: "blades", name: "the Blades", sign: "the dragon" },
];
pub const SD_HOURS: f64 = 12.0;
/// The stones' ring in the hall (radius), each at its bearing from +z.
pub const SD_STONE_RING_R: f64 = 11.0;
const BEARING_DEG: [f64; 6] = [30.0, 90.0, 150.0, 210.0, 270.0, 330.0];
/// Each stone's bearing, radians.
pub fn sd_stone_bearings() -> [f64; 6] {
    BEARING_DEG.map(|d| (d * std::f64::consts::PI) / 180.0)
}
/// Where each stone stands, in the realm's frame: `[x, z]`.
pub fn sd_stone_pos() -> [[f64; 2]; 6] {
    sd_stone_bearings().map(|b| {
        [
            SD_ORRERY.x + SD_STONE_RING_R * dfo_motor::jsmath::sin(b),
            SD_ORRERY.z + SD_STONE_RING_R * dfo_motor::jsmath::cos(b),
        ]
    })
}
/// A player within this of a stone turns it; the relay allows a pose's lag over it.
pub const SD_STONE_REACH: f64 = 3.0;
pub const SD_STONE_REACH_SLACK: f64 = 1.0;
/// The fray: at this many turns the Hour snaps back and lashes this share of the idle hands' health.
pub const SD_FRAY_MAX: f64 = 48.0;
pub const SD_FRAY_LASH: f64 = 0.25;
/// One turn a stone in this long, and at most this many turns a second from an account.
pub const SD_STONE_SETTLE_MS: f64 = 700.0;
pub const SD_TURN_HZ: f64 = 3.0;
/// The true hours' shortest way from the start, turns.
pub const SD_TRUTH_TURNS_MIN: f64 = 12.0;
pub const SD_TRUTH_TURNS_MAX: f64 = 24.0;
/// The most times a turner may lengthen the road while others turn, and how long "others turn" lasts.
pub const SD_TURN_LONG_MAX: f64 = 6.0;
pub const SD_TURN_COMPANY_MS: f64 = 60_000.0;
/// The line a refused turner reads.
pub const SD_TURN_WAIT_LINE: &str = "The stones will not answer you while others turn them.";

/// An hour, 0 to 11.
pub fn sd_hour(h: f64) -> f64 {
    ((h % SD_HOURS) + SD_HOURS) % SD_HOURS
}
/// The hour a stone shows: 1 to 12.
pub fn sd_hour_shown(h: f64) -> f64 {
    let x = sd_hour(h);
    if x == 0.0 || x.is_nan() {
        SD_HOURS
    } else {
        x
    }
}
/// The fewest turns that move a stone `t` hours.
pub fn sd_turns_for(t: f64) -> f64 {
    use crate::js::JsMath;
    sd_hour(t).js_min(SD_HOURS - sd_hour(t))
}

/// The slot's own seed for a draw.
pub fn sd_seed(s: f64, salt: u32) -> u32 {
    let mut h = crate::js::to_uint32(s).wrapping_mul(0x9e37_79b1) ^ salt;
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}
/// mulberry32: the port's seeded die.
pub fn sd_rng(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        mulberry(a)
    }
}
fn pick(r: &mut impl FnMut() -> f64, n: usize) -> usize {
    (r() * n as f64).floor() as usize
}
fn shuffle<T: Copy>(r: &mut impl FnMut() -> f64, xs: &[T]) -> Vec<T> {
    let mut a = xs.to_vec();
    for i in (1..a.len()).rev() {
        let j = pick(r, i + 1);
        a.swap(i, j);
    }
    a
}

const SD_ORRERY_SALT: u32 = 0x0e4ae7;
const SD_HOUR_WORDS: [&str; 12] = [
    "twelfth", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
    "eleventh",
];
const SD_COUNT_WORDS: [&str; 6] = ["", "one", "two", "three", "four", "five"];
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// An hour's word: `sd_hour_word(3)` is "third", the twelfth's 0.
pub fn sd_hour_word(h: f64) -> &'static str {
    SD_HOUR_WORDS.get(sd_hour(crate::js::round(h)) as usize).copied().unwrap_or("")
}

/// One plaque's clue: `plain` (a keeps hour h), `offset` (a keeps b's hour and k more), `opposite` (six hours from b),
/// `mirror` (a stands as far before twelve as b stands past it).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdRiddle {
    pub kind: &'static str,
    pub a: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<f64>,
    pub text: String,
}
/// A riddle's words.
pub fn sd_riddle_text(kind: &str, a: usize, b: Option<usize>, h: f64, k: f64) -> String {
    let an = cap(SD_STONES.get(a).map_or("", |x| x.name));
    let bn = b.map_or("", |b| SD_STONES.get(b).map_or("", |x| x.name));
    match kind {
        "plain" => format!("{an} keeps the {} hour.", sd_hour_word(h)),
        "opposite" => format!("{an} stands opposite {bn}."),
        "mirror" => format!("{an} stands as far before twelve as {bn} stands past it."),
        _ if k == 0.0 => format!("{an} keeps the hour {bn} keeps."),
        _ => format!(
            "{an} keeps the hour {bn} keeps, and {} {}.",
            SD_COUNT_WORDS.get(k.abs() as usize).copied().unwrap_or(""),
            if k > 0.0 { "more" } else { "fewer" }
        ),
    }
}
/// Whether a set of hours answers a riddle.
pub fn sd_riddle_holds(c: &SdRiddle, hours: &[f64]) -> bool {
    let a = sd_hour(hours.get(c.a).copied().unwrap_or(f64::NAN));
    let b = c.b.map_or(0.0, |b| sd_hour(hours.get(b).copied().unwrap_or(f64::NAN)));
    match c.kind {
        "plain" => a == sd_hour(c.h.unwrap_or(f64::NAN)),
        "opposite" => a == sd_hour(b + 6.0),
        "mirror" => sd_hour(a + b) == 0.0,
        _ => a == sd_hour(b + c.k.unwrap_or(f64::NAN)),
    }
}

/// The Orrery of a slot: the hidden order, the gearing (`gear[i][j]` hours stone j turns when i turns forward), the
/// start, the way from it to the truth, the true hours, the plaques' riddles and its fray.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdOrrery {
    pub s: f64,
    pub order: Vec<usize>,
    pub gear: Vec<Vec<f64>>,
    pub start: Vec<f64>,
    pub way: Vec<f64>,
    pub truth: Vec<f64>,
    pub riddles: Vec<SdRiddle>,
    pub fray: f64,
}
/// The Spire's widened draw: its own turns range and fray.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OrreryOpts {
    pub turns_min: Option<f64>,
    pub turns_max: Option<f64>,
    pub fray: Option<f64>,
}

fn solve_gear(order: &[usize], gear: &[Vec<f64>], st: &[f64], truth: &[f64]) -> Vec<f64> {
    let mut t = vec![0.0; order.len()];
    for p in (0..order.len()).rev() {
        let j = order[p];
        let mut have = st[j];
        for &q in &order[p + 1..] {
            have += t[q] * gear[q][j];
        }
        t[j] = sd_hour(truth[j] - have);
    }
    t
}
fn way_turns(way: &[f64]) -> f64 {
    way.iter().map(|&t| sd_turns_for(t)).sum()
}

/// The Orrery of slot `s` (`opts` the Spire's widened draw), or None for a slot the law does not know.
pub fn orrery_of(s: f64, opts: Option<OrreryOpts>) -> Option<SdOrrery> {
    if !crate::js::is_safe_integer(s) || s < 1.0 {
        return None;
    }
    let t_min = opts.and_then(|o| o.turns_min).unwrap_or(SD_TRUTH_TURNS_MIN);
    let t_max = opts.and_then(|o| o.turns_max).unwrap_or(SD_TRUTH_TURNS_MAX);
    let mut r = sd_rng(sd_seed(s, SD_ORRERY_SALT));
    let n = SD_STONES.len();
    let all: Vec<usize> = (0..n).collect();
    let order = shuffle(&mut r, &all);
    let mut gear: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    for p in 1..n {
        // The shuffle draws before the count, as the JS evaluates them.
        let mut partners = shuffle(&mut r, &order[..p]);
        partners.truncate(if p == 1 { 1 } else { 1 + pick(&mut r, 2) });
        for j in partners {
            gear[order[p]][j] = [-2.0, -1.0, 1.0, 2.0][pick(&mut r, 4)];
        }
    }
    let chain = shuffle(&mut r, &all);
    let mut truth = vec![0.0; n];
    let mut clues: Vec<(&'static str, usize, Option<usize>, f64, f64)> = Vec::new();
    for q in 0..n {
        let a = chain[q];
        if q < 2 {
            truth[a] = pick(&mut r, 12) as f64;
            clues.push(("plain", a, None, truth[a], f64::NAN));
            continue;
        }
        let b = chain[pick(&mut r, q)];
        let roll = r();
        if roll < 0.2 {
            truth[a] = sd_hour(truth[b] + 6.0);
            clues.push(("opposite", a, Some(b), f64::NAN, f64::NAN));
        } else if roll < 0.5 {
            truth[a] = sd_hour(-truth[b]);
            if r() < 0.5 {
                clues.push(("mirror", a, Some(b), f64::NAN, f64::NAN));
            } else {
                clues.push(("mirror", b, Some(a), f64::NAN, f64::NAN));
            }
        } else {
            let k = pick(&mut r, 11) as f64 - 5.0;
            truth[a] = sd_hour(truth[b] + k);
            clues.push(("offset", a, Some(b), f64::NAN, k));
        }
    }
    let (start, way) = loop {
        let start: Vec<f64> = (0..n).map(|_| pick(&mut r, 12) as f64).collect();
        let way = solve_gear(&order, &gear, &start, &truth);
        let w = way_turns(&way);
        if !(w < t_min || w > t_max) {
            break (start, way);
        }
    };
    let riddles = shuffle(&mut r, &clues)
        .into_iter()
        .map(|(kind, a, b, h, k)| SdRiddle {
            kind,
            a,
            b,
            h: (kind == "plain").then_some(h),
            k: (kind == "offset").then_some(k),
            text: sd_riddle_text(kind, a, b, h, k),
        })
        .collect();
    let fray = match opts {
        Some(o) => o.fray.unwrap_or(SD_FRAY_MAX),
        None => sd_marks_law(&sd_marks_of(s)).fray.unwrap_or(SD_FRAY_MAX),
    };
    Some(SdOrrery { s, order, gear, start, way, truth, riddles, fray })
}

/// The stones after turning stone `i` one hour (`a` 1 forward, -1 back).
pub fn orrery_turn(o: &SdOrrery, st: &[f64], i: usize, a: f64) -> Vec<f64> {
    st.iter()
        .enumerate()
        .map(|(j, &h)| sd_hour(h + a * o.gear.get(i).and_then(|g| g.get(j)).copied().unwrap_or(f64::NAN)))
        .collect()
}
/// How many stones stand at their true hours.
pub fn orrery_lit(o: &SdOrrery, st: &[f64]) -> usize {
    st.iter().enumerate().filter(|&(j, &h)| o.truth.get(j).is_some_and(|&t| sd_hour(h) == t)).count()
}
/// The Concord: every stone at its true hour.
pub fn orrery_concord(o: &SdOrrery, st: &[f64]) -> bool {
    orrery_lit(o, st) == SD_STONES.len()
}
/// The turns that take `st` to the truth, each stone's 0 to 11 forward.
pub fn orrery_solve(o: &SdOrrery, st: &[f64]) -> Vec<f64> {
    solve_gear(&o.order, &o.gear, st, &o.truth)
}
/// The fewest turns from `st` to the Concord.
pub fn orrery_shortest(o: &SdOrrery, st: &[f64]) -> f64 {
    way_turns(&orrery_solve(o, st))
}
/// A hall's state: the stones, the fray, the Concord.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OrreryState {
    pub st: Vec<f64>,
    pub f: f64,
    pub ok: bool,
}
/// A hall's state fresh.
pub fn orrery_fresh(o: &SdOrrery) -> OrreryState {
    OrreryState { st: o.start.clone(), f: 0.0, ok: false }
}
/// One turn's answer: the stones, the fray, the Concord, the snap back and how many stand true.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OrreryStep {
    pub st: Vec<f64>,
    pub f: f64,
    pub ok: bool,
    pub x: bool,
    pub lit: usize,
}
/// One turn judged; None once the Concord holds.
pub fn orrery_step(o: &SdOrrery, state: &OrreryState, i: usize, a: f64) -> Option<OrreryStep> {
    if state.ok {
        return None;
    }
    let mut st = orrery_turn(o, &state.st, i, a);
    let mut f = state.f + 1.0;
    let mut x = false;
    let ok = orrery_concord(o, &st);
    if !ok && f >= o.fray {
        st = o.start.clone();
        f = 0.0;
        x = true;
    }
    let lit = orrery_lit(o, &st);
    Some(OrreryStep { st, f, ok, x, lit })
}

/// Whether a pose (the realm's frame) reaches stone `i`, `slack` allowed for a pose's lag.
pub fn stone_in_reach(i: usize, x: f64, z: f64, slack: f64) -> bool {
    let p = sd_stone_pos()[i];
    dfo_motor::jsmath::hypot2(x - p[0], z - p[1]) <= SD_STONE_REACH + slack
}
/// Whether a pose (the realm's frame) stands in the Orrery's hall.
pub fn in_orrery_hall(x: f64, z: f64) -> bool {
    dfo_motor::jsmath::hypot2(x - SD_ORRERY.x, z - SD_ORRERY.z) <= SD_ORRERY.r
}
