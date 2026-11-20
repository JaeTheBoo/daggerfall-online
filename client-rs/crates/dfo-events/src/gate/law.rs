//! The gate's law: when it comes, where, which room it opens onto, the Warden's marks and the night's portents, and
//! the lines that name no time. Ports `src/net/gate/gateLaw.js`. A function of the clock alone: every client and the
//! relay compute the same instants and rolls.

use std::sync::OnceLock;

use dfo_motor::jsmath;

use super::clock::{front_day_of_minute, front_stands, shared_classic_minutes, wall_ms_for_classic_minutes};
use super::courts::GATE_COURTS_MAX;
use super::mods::{
    gate_dire_line, portent_of, read_gate_mods, valid_gate_portents, Valid, Word, CAPTIVE_NAMES, GATE_ASPECTS,
    GATE_DIRE, GATE_TRIALS,
};
use crate::js::{is_safe_integer, round, to_uint32};

pub use super::clock::{gate_lane_open, GATE_LANES_OPEN};

/// Classic minutes in a game day.
pub const GATE_DAY_MINUTES: f64 = 1440.0;
/// The gate's day, minutes past midnight: the omen at 17:00, risen at 19:00, open 20:00-22:00, the wrath at midnight.
pub const GATE_OMEN_MINUTE: f64 = 17.0 * 60.0;
pub const GATE_RISE_MINUTE: f64 = 19.0 * 60.0;
pub const GATE_OPEN_MINUTE: f64 = 20.0 * 60.0;
pub const GATE_SEAL_MINUTE: f64 = 22.0 * 60.0;
pub const GATE_WRATH_MINUTE: f64 = 24.0 * 60.0;
/// One gate every this many game days.
pub const GATE_EVERY_DAYS: f64 = 1.0;
/// How long the gate takes to climb out of the ground, and to sink back, real ms.
pub const GATE_RISE_MS: f64 = 20_000.0;
pub const GATE_COLLAPSE_MS: f64 = 10_000.0;
/// The one salt every client rolls a gate's site with.
pub const GATE_SALT: f64 = 27_262.0; // 0x6a7e
/// How many lanes: the world's theatres.
pub const GATE_LANES: f64 = 10.0;
/// A lane's gate numbers start this far past the last's.
pub const GATE_LANE_SPAN: f64 = 100_000_000.0;
/// Classic minutes a lane's gate runs behind the lane before it (twelve real minutes).
pub const GATE_LANE_STAGGER: f64 = 144.0;

/// `gameDayAt`: the game day a relay-clock instant stands in, on lane `lane`.
pub fn game_day_at(now_ms: f64, lane: f64) -> f64 {
    ((shared_classic_minutes(now_ms) - lane * GATE_LANE_STAGGER) / GATE_DAY_MINUTES).floor()
}
/// `gateNumber`: day + lane * GATE_LANE_SPAN.
pub fn gate_number(day: f64, lane: f64) -> f64 {
    day + lane * GATE_LANE_SPAN
}
/// `gateDayOf`: the game day a gate's number names.
pub fn gate_day_of(n: f64) -> f64 {
    n % GATE_LANE_SPAN
}
/// `gateLaneOf`: the lane a gate's number names.
pub fn gate_lane_of(n: f64) -> f64 {
    (n / GATE_LANE_SPAN).floor()
}
/// `gateBaseMinute`: the classic minute a gate's day begins at.
pub fn gate_base_minute(n: f64) -> f64 {
    gate_day_of(n) * GATE_DAY_MINUTES + gate_lane_of(n) * GATE_LANE_STAGGER
}
/// `gateFrontDay`: the game day a gate's front is read on.
pub fn gate_front_day(n: f64) -> f64 {
    front_day_of_minute(gate_base_minute(n) + GATE_OPEN_MINUTE)
}
/// `isGateDay`: does `n` number a gate?
pub fn is_gate_day(n: f64) -> bool {
    is_safe_integer(n)
        && n >= 0.0
        && gate_lane_of(n) < GATE_LANES
        && gate_day_of(n) % GATE_EVERY_DAYS == 0.0
        && front_stands(gate_front_day(n), gate_lane_of(n))
}

/// A gate's instants, relay-clock ms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateTimes {
    pub day: f64,
    pub omen_at: f64,
    pub rise_at: f64,
    pub open_at: f64,
    pub seal_at: f64,
    pub wrath_at: f64,
}

/// `gateTimes`.
pub fn gate_times(day: f64) -> GateTimes {
    let base = gate_base_minute(day);
    let at = |minute: f64| round(wall_ms_for_classic_minutes(base + minute));
    GateTimes {
        day,
        omen_at: at(GATE_OMEN_MINUTE),
        rise_at: at(GATE_RISE_MINUTE),
        open_at: at(GATE_OPEN_MINUTE),
        seal_at: at(GATE_SEAL_MINUTE),
        wrath_at: at(GATE_WRATH_MINUTE),
    }
}

/// `gateAt`: the gate the clock is about at `now_ms` on lane `lane`.
pub fn gate_at(now_ms: f64, lane: f64) -> GateTimes {
    let mut day = game_day_at(now_ms, lane);
    if day >= 1.0 && is_gate_day(gate_number(day - 1.0, lane)) {
        let y = gate_times(gate_number(day - 1.0, lane));
        if now_ms < y.wrath_at + GATE_COLLAPSE_MS {
            return y;
        }
    }
    // A day that is no gate day of any lane forever would loop; the fronts bring each lane round within eight days.
    let mut guard = 0;
    while !is_gate_day(gate_number(day, lane)) && guard < 4096 {
        day += 1.0;
        guard += 1;
    }
    gate_times(gate_number(day, lane))
}

/// `gateOrder`: negative when `a` opens first.
pub fn gate_order(a: f64, b: f64) -> f64 {
    let d = gate_times(a).open_at - gate_times(b).open_at;
    if d != 0.0 && !d.is_nan() {
        d
    } else {
        a - b
    }
}

/// The phases, in the order a gate lives them.
pub const GATE_PHASES: [&str; 8] = ["quiet", "omen", "rising", "sealed", "open", "closed", "collapsing", "gone"];

fn finite(x: Option<f64>) -> Option<f64> {
    x.filter(|v| v.is_finite())
}

/// `gatePhase`: where a gate stands in its life at `now_ms`; `fell_at` the relay's word of the kill.
pub fn gate_phase(t: Option<&GateTimes>, now_ms: f64, fell_at: Option<f64>) -> &'static str {
    let Some(t) = t else { return "quiet" };
    if !now_ms.is_finite() {
        return "quiet";
    }
    let end = match finite(fell_at) {
        Some(f) if f >= t.open_at => f.min(t.wrath_at),
        _ => t.wrath_at,
    };
    if now_ms >= end + GATE_COLLAPSE_MS {
        "gone"
    } else if now_ms >= end {
        "collapsing"
    } else if now_ms >= t.seal_at {
        "closed"
    } else if now_ms >= t.open_at {
        "open"
    } else if now_ms >= t.rise_at + GATE_RISE_MS {
        "sealed"
    } else if now_ms >= t.rise_at {
        "rising"
    } else if now_ms >= t.omen_at {
        "omen"
    } else {
        "quiet"
    }
}

/// `gateStands`: is the gate drawn in this phase?
pub fn gate_stands(phase: &str) -> bool {
    matches!(phase, "rising" | "sealed" | "open" | "closed" | "collapsing")
}
/// `gateMarked`: does the map ring show in this phase?
pub fn gate_marked(phase: &str) -> bool {
    phase != "quiet" && phase != "gone"
}

/// What a countdown counts toward ("open", "seal", "collapse") and the ms left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Countdown {
    pub to: &'static str,
    pub ms: f64,
}

/// `gateCountdown` with the phase given (the JS default is `gatePhase(t, now)`).
pub fn gate_countdown(t: Option<&GateTimes>, now_ms: f64, phase: &str) -> Option<Countdown> {
    let t = t?;
    match phase {
        "omen" | "rising" | "sealed" => Some(Countdown { to: "open", ms: 0f64.max(t.open_at - now_ms) }),
        "open" => Some(Countdown { to: "seal", ms: 0f64.max(t.seal_at - now_ms) }),
        "closed" => Some(Countdown { to: "collapse", ms: 0f64.max(t.wrath_at - now_ms) }),
        _ => None,
    }
}

/// `countdownWords`: "opens in 4:07", "seals in 8:41", "collapses in 6:12".
pub fn countdown_words(cd: Option<&Countdown>) -> Option<String> {
    let cd = cd?;
    let verb = match cd.to {
        "open" => "opens",
        "seal" => "seals",
        _ => "collapses",
    };
    Some(format!("{verb} in {}", countdown_text(cd.ms)))
}

/// `countdownText`: "4:07", the seconds rounded up.
pub fn countdown_text(ms: f64) -> String {
    let s = 0f64.max(((if ms.is_finite() { ms } else { 0.0 }) / 1000.0).ceil());
    format!("{}:{:0>2}", crate::js::num_str((s / 60.0).floor()), crate::js::num_str(s % 60.0))
}

/// `gateRoomKey`: `gate:<day>`, a later court `gate:<day>.<k>`.
pub fn gate_room_key(day: f64, court: f64) -> String {
    if court > 0.0 {
        format!("gate:{}.{}", crate::js::num_str(day), crate::js::num_str(court))
    } else {
        format!("gate:{}", crate::js::num_str(day))
    }
}
/// `isGateRoom`: `^gate:(0|[1-9]\d{0,8})(\.(1..GATE_COURTS_MAX-1))?$`.
pub fn is_gate_room(key: &str) -> bool {
    let Some(rest) = key.strip_prefix("gate:") else { return false };
    let (day, court) = match rest.split_once('.') {
        Some((d, c)) => (d, Some(c)),
        None => (rest, None),
    };
    let day_ok = day == "0"
        || (!day.is_empty() && day.len() <= 9 && day.bytes().all(|b| b.is_ascii_digit()) && !day.starts_with('0'));
    let court_ok = court.is_none_or(|c| {
        !c.is_empty()
            && !c.starts_with('0')
            && c.bytes().all(|b| b.is_ascii_digit())
            && c.parse::<f64>().is_ok_and(|k| (1.0..GATE_COURTS_MAX).contains(&k))
    });
    day_ok && court_ok
}
/// `gateDayOfRoom`.
pub fn gate_day_of_room(key: &str) -> Option<f64> {
    is_gate_room(key).then(|| key[5..].split('.').next().unwrap_or("").parse().unwrap_or(f64::NAN))
}
/// `gateCourtOfRoom`.
pub fn gate_court_of_room(key: &str) -> Option<f64> {
    is_gate_room(key).then(|| key.split('.').nth(1).map_or(0.0, |c| c.parse().unwrap_or(f64::NAN)))
}
/// `gateAdmits`: may a player enter this day's arena for the first time now?
pub fn gate_admits(day: f64, now_ms: f64) -> bool {
    let t = gate_times(day);
    is_gate_day(day) && gate_lane_open(gate_lane_of(day)) && now_ms >= t.open_at && now_ms < t.seal_at
}
/// `gateHolds`: may one who has entered be in the room now?
pub fn gate_holds(day: f64, now_ms: f64) -> bool {
    let t = gate_times(day);
    is_gate_day(day)
        && gate_lane_open(gate_lane_of(day))
        && now_ms >= t.open_at
        && now_ms < t.wrath_at + GATE_COLLAPSE_MS
}

/// `gateHash`: the mix spawned dungeons roll with.
pub fn gate_hash(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &n in ns {
        h ^= to_uint32(n);
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}
/// `gateRoll`: roll `k` of a gate's day.
pub fn gate_roll(day: f64, k: f64) -> u32 {
    gate_hash(&[GATE_SALT, day, k])
}
fn unit(day: f64, k: f64) -> f64 {
    f64::from(gate_roll(day, k)) / 4_294_967_296.0
}

/// A lane's place in the cycles is this many gates on from the lane before it.
pub const GATE_LANE_INDEX_STEP: f64 = 14.0;
/// `gateIndex`: a gate's place in the sequence of gates.
pub fn gate_index(day: f64) -> f64 {
    (gate_day_of(day) / GATE_EVERY_DAYS).floor() + gate_lane_of(day) * GATE_LANE_INDEX_STEP
}

/// Fisher-Yates over `n` on round `round`'s rolls in stream `key`.
fn shuffled_round(round: f64, key: f64, n: usize) -> Vec<usize> {
    let mut a: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = (gate_hash(&[GATE_SALT, round, key, i as f64]) % (i as u32 + 1)) as usize;
        a.swap(i, j);
    }
    a
}
fn modn(g: f64, n: usize) -> usize {
    let n = n as f64;
    (((g % n) + n) % n) as usize
}

/// `pickGateRegion`: the gate's region of `regions` (ascending), from the provinces' shuffle bag.
pub fn pick_gate_region(day: f64, regions: &[f64]) -> Option<f64> {
    let n = regions.len();
    if n == 0 {
        return None;
    }
    let g = gate_index(day);
    if n <= 2 {
        return regions.get(modn(g, n)).copied();
    }
    let round = (g / n as f64).floor();
    let at = g - round * n as f64;
    let mut bag = shuffled_round(round, 11.0, n);
    if bag[0] == shuffled_round(round - 1.0, 11.0, n)[n - 1] {
        bag.swap(0, 1);
    }
    // Past 2^53 the float step can land `at` outside the round; the JS reads undefined there.
    if !(0.0..n as f64).contains(&at) {
        return None;
    }
    bag.get(at as usize).and_then(|&i| regions.get(i)).copied()
}
/// `pickGatePixel`: one of the region's `pixels`, by the day's roll.
pub fn pick_gate_pixel(day: f64, pixels: &[f64]) -> Option<f64> {
    if pixels.is_empty() {
        return None;
    }
    pixels.get((gate_roll(day, 2.0) as usize) % pixels.len()).copied()
}

/// A map pixel's side, metres.
pub const PIXEL_M: f64 = 819.2;
/// How far from its pixel's centre a gate may stand, metres.
pub const GATE_SPOT_SPREAD_M: f64 = 200.0;
/// `gateSpotLocal`: the gate's spot in its pixel, [east, north] metres from the south-west corner.
pub fn gate_spot_local(day: f64) -> [f64; 2] {
    let a = unit(day, 3.0) * 2.0 * std::f64::consts::PI;
    let r = unit(day, 4.0).sqrt() * GATE_SPOT_SPREAD_M;
    [PIXEL_M / 2.0 + jsmath::cos(a) * r, PIXEL_M / 2.0 + jsmath::sin(a) * r]
}
/// `gateYaw`: the way the gate faces, radians about y.
pub fn gate_yaw(day: f64) -> f64 {
    unit(day, 8.0) * 2.0 * std::f64::consts::PI
}

/// The omen's ring: this many map pixels across its radius...
pub const OMEN_RING_PIXELS: f64 = 2.0;
/// ...its centre pulled up to this far off the gate.
pub const OMEN_RING_SHIFT_PIXELS: f64 = 1.2;

/// The omen's ring on the map, map pixels (y south), and the gate's own point in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OmenRing {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub gx: f64,
    pub gy: f64,
}
/// `omenRing`; `spot` the gate's spot (gateSpotLocal's by default).
pub fn omen_ring(day: f64, px: f64, py: f64, spot: Option<[f64; 2]>) -> OmenRing {
    let spot = spot.unwrap_or_else(|| gate_spot_local(day));
    let gx = px + spot[0] / PIXEL_M;
    let gy = py + 1.0 - spot[1] / PIXEL_M;
    let a = unit(day, 6.0) * 2.0 * std::f64::consts::PI;
    let r = unit(day, 7.0).sqrt() * OMEN_RING_SHIFT_PIXELS;
    OmenRing { cx: gx + jsmath::cos(a) * r, cy: gy + jsmath::sin(a) * r, r: OMEN_RING_PIXELS, gx, gy }
}

/// One boss of the table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateBoss {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
}
/// `GATE_BOSSES`.
pub const GATE_BOSSES: [GateBoss; 1] =
    [GateBoss { id: "ruhn", name: "Valkynaz Ruhn", title: "Warden of the Burning Gate" }];
/// `gateBossOf`.
pub fn gate_boss_of(day: f64) -> &'static GateBoss {
    &GATE_BOSSES[gate_roll(day, 5.0) as usize % GATE_BOSSES.len()]
}

const ASPECT_BAG: f64 = 12.0;
const TRIAL_BAG: f64 = 13.0;
const ROUND_BAG: f64 = 14.0;
const GATE_BAG: f64 = 15.0;

#[derive(Clone, Copy)]
struct Marks {
    a: usize,
    t: [usize; 2],
}
fn marks_apart(x: &Marks, y: &Marks) -> bool {
    x.a != y.a && !x.t.iter().any(|k| y.t.contains(k))
}

/// The cycle of marks: every aspect with every pair of trials once, no two gates running sharing a mark.
fn marks_cycle() -> &'static [Vec<&'static str>] {
    static CYCLE: OnceLock<Vec<Vec<&'static str>>> = OnceLock::new();
    CYCLE.get_or_init(|| {
        let n_a = GATE_ASPECTS.len();
        let n_t = GATE_TRIALS.len();
        let n_s = n_t + (n_t % 2);
        let pi = shuffled_round(0.0, TRIAL_BAG, n_t);
        let sig = shuffled_round(0.0, ASPECT_BAG, n_a);
        let fo = shuffled_round(0.0, ROUND_BAG, n_s - 1);
        let matchings: Vec<Vec<[usize; 2]>> = fo
            .iter()
            .map(|&i| {
                let mut pairs = vec![[i, n_s - 1]];
                for j in 1..n_s / 2 {
                    pairs.push([(i + j) % (n_s - 1), (i + n_s - 1 - j) % (n_s - 1)]);
                }
                pairs
                    .into_iter()
                    .filter(|q| q[0] < n_t && q[1] < n_t)
                    .map(|[x, y]| {
                        let (u, v) = (pi[x], pi[y]);
                        if u <= v {
                            [u, v]
                        } else {
                            [v, u]
                        }
                    })
                    .collect()
            })
            .collect();
        let mut rounds: Vec<Vec<Marks>> = Vec::new();
        for s in 0..n_a {
            for m in &matchings {
                rounds.push(m.iter().enumerate().map(|(j, t)| Marks { a: sig[(j + s) % n_a], t: *t }).collect());
            }
        }
        let mut seq: Vec<Vec<Marks>> = vec![Vec::new(); rounds.len()];
        fn place(p: usize, last: Option<Marks>, rounds: &[Vec<Marks>], seq: &mut Vec<Vec<Marks>>) -> bool {
            if p == rounds.len() {
                return last.is_some_and(|l| marks_apart(&l, &seq[0][0]));
            }
            let r: Vec<Marks> =
                shuffled_round(p as f64, GATE_BAG, rounds[p].len()).into_iter().map(|k| rounds[p][k]).collect();
            for f in 0..r.len() {
                if let Some(l) = last {
                    if !marks_apart(&l, &r[f]) {
                        continue;
                    }
                }
                for l in (0..r.len()).rev() {
                    if l == f {
                        continue;
                    }
                    let mut row = vec![r[f]];
                    row.extend(r.iter().enumerate().filter(|(k, _)| *k != f && *k != l).map(|(_, m)| *m));
                    row.push(r[l]);
                    seq[p] = row;
                    if place(p + 1, Some(r[l]), rounds, seq) {
                        return true;
                    }
                }
            }
            false
        }
        // The tables and the salt are pinned; the JS throws where no cycle exists, which never happens.
        place(0, None, &rounds, &mut seq);
        seq.iter()
            .flatten()
            .map(|g| vec![GATE_ASPECTS[g.a].id, GATE_TRIALS[g.t[0]].id, GATE_TRIALS[g.t[1]].id])
            .collect()
    })
}
/// `gateMarksCycleLength`.
pub fn gate_marks_cycle_length() -> usize {
    marks_cycle().len()
}
/// `gateModsOf`: the Warden's marks for a gate's day, `[aspect, trial, trial]`.
pub fn gate_mods_of(day: f64) -> &'static [&'static str] {
    let c = marks_cycle();
    &c[modn(gate_index(day), c.len())]
}

/// The stream the portents' bag is shuffled on.
pub const PORTENT_BAG_KEY: f64 = 16.0;
/// One round of the portents' bag.
pub const PORTENT_BAG: [&str; 6] = ["vanguard", "vanguard", "sunder", "sunder", "captive", "dire"];
/// `marksCarryPortent`: any but a Legion-Lord night's.
pub fn marks_carry_portent(md: Option<&[&str]>) -> bool {
    !md.is_some_and(|m| m.contains(&"legion"))
}
fn carriers_before() -> &'static [f64] {
    static PRE: OnceLock<Vec<f64>> = OnceLock::new();
    PRE.get_or_init(|| {
        let c = marks_cycle();
        let mut pre = vec![0.0];
        for (i, m) in c.iter().enumerate() {
            pre.push(pre[i] + if marks_carry_portent(Some(m)) { 1.0 } else { 0.0 });
        }
        pre
    })
}
/// `gatePortentsOf`: a night's portents, `None` for none.
pub fn gate_portents_of(day: f64) -> Option<Vec<&'static str>> {
    if !is_gate_day(day) {
        return None;
    }
    let c = marks_cycle();
    let l = c.len();
    let g = gate_index(day);
    let pos = modn(g, l);
    let q = (g / l as f64).floor();
    if !marks_carry_portent(Some(&c[pos])) {
        return None;
    }
    let pre = carriers_before();
    let n = q * pre[l] + pre[pos];
    if ((n % 2.0) + 2.0) % 2.0 == 1.0 {
        return None;
    }
    let k = n / 2.0;
    let round = (k / PORTENT_BAG.len() as f64).floor();
    let at = k - round * PORTENT_BAG.len() as f64;
    let id = PORTENT_BAG[shuffled_round(round, PORTENT_BAG_KEY, PORTENT_BAG.len())[at as usize]];
    Some(if id == "dire" { GATE_DIRE.to_vec() } else { vec![id] })
}

/// The Tithe-Imp: one night in TITHE_ONE_IN.
pub const TITHE_ONE_IN: u32 = 5;
pub const TITHE_AFTER_MS: f64 = 50_000.0;
pub const TITHE_SPREAD_MS: f64 = 100_000.0;
/// `gateTitheOf`: when a night's Tithe-Imp rises, ms after his wake; `None` on a night with none.
pub fn gate_tithe_of(day: f64) -> Option<f64> {
    (is_gate_day(day) && gate_roll(day, 21.0).is_multiple_of(TITHE_ONE_IN))
        .then(|| TITHE_AFTER_MS + f64::from(gate_roll(day, 22.0) % (TITHE_SPREAD_MS / 1000.0) as u32) * 1000.0)
}
/// `captiveIndexOf`.
pub fn captive_index_of(day: f64) -> usize {
    gate_roll(day, 23.0) as usize % CAPTIVE_NAMES.len()
}
/// `captiveNameOf`.
pub fn captive_name_of(day: f64) -> &'static str {
    CAPTIVE_NAMES[captive_index_of(day)]
}
/// `portentsLine`: the portents said; '' for none.
pub fn portents_line(pt: Option<Option<&[Word]>>) -> String {
    let Valid::Ok(ok) = valid_gate_portents(pt) else { return String::new() };
    let mut lines: Vec<&str> = ok.iter().filter_map(|id| portent_of(id)).map(|p| p.line).collect();
    if ok.len() > 1 {
        lines.insert(0, gate_dire_line());
    }
    lines.join(" ")
}
/// `riseLine`.
pub fn rise_line(near: &str, left: &str) -> String {
    format!("Dagon's Breach rises near {near}. It opens in {left}.")
}
/// `wrathLine`.
pub fn wrath_line(near: &str, boss: &str) -> String {
    format!("The Covenant tears Dagon's Breach near {near} shut. {boss} is cast back into the Deadlands.")
}
/// `marksLine`: "Valkynaz Ruhn comes the Rime-Wrought tonight, Colossal and Echoing."
pub fn marks_line(boss: &str, md: Option<&[&str]>) -> String {
    let r = read_gate_mods(md);
    let names: Vec<&str> = r.trials.iter().map(|t| t.name).collect();
    let said = if names.len() > 1 {
        format!("{} and {}", names[..names.len() - 1].join(", "), names[names.len() - 1])
    } else {
        names.first().map_or(String::new(), |s| (*s).to_string())
    };
    format!(
        "{boss} comes {} tonight{}.",
        r.aspect.epithet,
        if said.is_empty() { String::new() } else { format!(", {said}") }
    )
}
