//! Who talks with whom where the town gathers (`src/systems/livingWorld/meetups.js`), the line being said this
//! moment, and where each of them stands.
//!
//! Time at a spot runs in rounds on the clock, each spot on a phase of its own. The residents who stand at the spot
//! for the whole of a round pair off for it in an order drawn from the spot, the round and each one's id: two by two,
//! the odd three together. A circle gathers, then talks in exchanges: a script, a pause, another, each on the circle's
//! own draws. Every reader of a minute sees the same two heads together and the same words over them.
//!
//! The street a spot stands in is the town group's (places.js `streetGeometry`): it reaches this module through the
//! [`Street`] trait.

use crate::lw_lines::{fill_line, first_name_of, news_script, pick_script, NewsItem, ScriptAsk};
use crate::lw_math::{atan2, cos, hypot2, sin};
use crate::lw_seed::{lw_seed, text_seed};
use dfo_sheet::js::{max, min, number_to_string};
use std::collections::HashMap;
use std::f64::consts::PI;

/// The crew's beat (naval/crewLife.js `CREW_LINE_S`): a circle says a line every this many real seconds.
pub const CREW_LINE_S: f64 = 3.4;
/// A round at a spot, in the reader's real seconds.
pub const ROUND_S: f64 = 120.0;
/// How long after the round's start a circle's talk may begin, in real seconds.
pub const GATHER_BEAT_S: f64 = 1.5;
/// The span the first exchange begins in after the talk may, in real seconds.
pub const OPEN_S: (f64, f64) = (0.0, 6.0);
/// The span of the pause after each exchange, in real seconds.
pub const PAUSE_S: (f64, f64) = (5.0, 15.0);
/// An exchange's slot, in lines' time.
pub const SLOT_LINES: f64 = 4.0;
/// No exchange begins that the round's end would cut short within this many real seconds.
pub const CLOSE_S: f64 = 3.0;
/// The share of slots spoken; the rest are quiet spells.
pub const TALK_SHARE: f64 = 0.75;
/// How far apart two of a circle stand (m).
pub const CIRCLE_APART: f64 = 1.25;
/// How far the first circle's middle stands out from the spot's centre (m).
pub const CIRCLE_OUT: f64 = 1.6;
/// How far apart two people standing at a spot keep (m).
pub const SPACE_M: f64 = 0.9;
/// The step a free place is looked for in, out or in and along the arc (m).
pub const SPACE_STEP_M: f64 = 0.45;
/// The farthest out a free place is looked for (m).
pub const SPACE_FAR_M: f64 = 12.0;
/// How far before the one who keeps their stand the other of an incident stands (m).
pub const FACE_M: f64 = CIRCLE_APART;
/// The bearings a spot's open ground is sounded along.
pub const STAND_BEARINGS: usize = 64;
/// The farthest a spot's open ground is sounded (m).
pub const STAND_SOUND_M: f64 = 16.0;
/// How short of where its bearing stops a stand is kept (m).
pub const STAND_MARGIN_M: f64 = 0.05;
/// The nearest one alone stands to their spot (m).
pub const ALONE_NEED_M: f64 = 1.0;
/// The farthest one alone stands from their spot (m).
pub const ALONE_FAR_M: f64 = 3.5;

fn golden() -> f64 {
    PI * (3.0 - 5f64.sqrt())
}

/// The turns a moved circle tries about its new middle (a twelfth of a half-turn at a time, either way by turns).
fn space_turns() -> [f64; 12] {
    [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0, -4.0, 5.0, -5.0, 6.0].map(|k| k * PI / 12.0)
}

/// One who may talk at a meeting.
#[derive(Clone, Debug, PartialEq)]
pub struct Talker {
    pub id: String,
    pub name: String,
    pub job: String,
}

/// A round's circle: its members (the first the first opener), its seed, the round's span on the clock, the minute
/// its talk may begin (`from`, the host's: its people gathered), and its place in the round's deal.
#[derive(Clone, Debug, PartialEq)]
pub struct Circle {
    pub members: Vec<Talker>,
    pub seed: u32,
    pub start: f64,
    pub end: f64,
    pub from: f64,
    pub index: usize,
}

/// A round at a spot: its number and its span on the clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub round: f64,
    pub start: f64,
    pub end: f64,
}

/// `spotRound(spotKey, t, roundMin)`: the round holding minute `t` at a spot, on the spot's own phase.
pub fn spot_round(spot_key: &str, t: f64, round_min: f64) -> Round {
    let phase = f64::from((text_seed(spot_key) >> 7) % 1000) / 1000.0 * round_min;
    let round = ((t + phase) / round_min).floor();
    let start = round * round_min - phase;
    Round { round, start, end: start + round_min }
}

/// One standing at a spot, with the stay that holds them there (`t0`, `t1`: the clock's minutes).
#[derive(Clone, Debug, PartialEq)]
pub struct Present {
    pub who: Talker,
    pub t0: f64,
    pub t1: f64,
}

/// `spotCircles(spotKey, present, t, roundMin)`: the circles at a spot for the round holding minute `t`, of those
/// there for the whole round.
pub fn spot_circles(spot_key: &str, present: &[Present], t: f64, round_min: f64) -> Vec<Circle> {
    if !(round_min > 0.0) {
        return Vec::new();
    }
    let r = spot_round(spot_key, t, round_min);
    let who: Vec<Talker> = present.iter().filter(|p| p.t0 <= r.start && p.t1 >= r.end).map(|p| p.who.clone()).collect();
    deal_circles(spot_key, &who, r.round, r.start, r.end, GATHER_BEAT_S * round_min / ROUND_S)
}

/// JS's `a < b` on two strings: by UTF-16 code units.
fn js_less(a: &str, b: &str) -> bool {
    a.encode_utf16().lt(b.encode_utf16())
}

/// `dealCircles(key, who, round, start, end, beatMin)`: `who` paired off for a round in an order drawn from the key,
/// the round and each one's id: two by two, the odd three together, one alone none.
pub fn deal_circles(key: &str, who: &[Talker], round: f64, start: f64, end: f64, beat_min: f64) -> Vec<Circle> {
    let spot = f64::from(text_seed(key));
    let mut here: Vec<(u32, &Talker)> =
        who.iter().map(|w| (lw_seed(&[spot, round, f64::from(text_seed(&w.id))]), w)).collect();
    here.sort_by(|(ka, a), (kb, b)| {
        ka.cmp(kb)
            .then_with(|| if js_less(&a.id, &b.id) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater })
    });
    let mut out = Vec::new();
    let mut i = 0;
    while here.len() - i >= 2 {
        let n = if here.len() - i == 3 { 3 } else { 2 };
        let members: Vec<Talker> = here[i..i + n].iter().map(|(_, w)| (*w).clone()).collect();
        i += n;
        let mut parts = vec![spot, round];
        parts.extend(members.iter().map(|m| f64::from(text_seed(&m.id))));
        let index = out.len();
        out.push(Circle { members, seed: lw_seed(&parts), start, end, from: start + beat_min, index });
    }
    out
}

/// A draw of the circle's own in the span [lo, hi).
fn draw_in(seed: u32, (lo, hi): (f64, f64), salt: &[f64]) -> f64 {
    let mut parts = vec![f64::from(seed)];
    parts.extend_from_slice(salt);
    lo + f64::from(lw_seed(&parts) % 1000) / 1000.0 * (hi - lo)
}

/// `circleSlots(circle, lineMin)`: when each of a circle's exchanges begins. A line's time that is not above nought
/// lays none (the JS never ends there).
pub fn circle_slots(circle: &Circle, line_min: f64) -> Vec<f64> {
    let mut slots = Vec::new();
    if !(line_min > 0.0) {
        return slots;
    }
    let per_s = line_min / CREW_LINE_S;
    let slot = SLOT_LINES * line_min;
    let close = circle.end - CLOSE_S * per_s;
    let mut s = circle.from + draw_in(circle.seed, OPEN_S, &[f64::from(0x6f70656e_u32)]) * per_s; // 'open'
    while s + slot <= close {
        slots.push(s);
        s += slot + draw_in(circle.seed, PAUSE_S, &[f64::from(0x70617573_u32), slots.len() as f64]) * per_s;
        // 'paus'
    }
    slots
}

/// An exchange: its slot and the minute it began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExchangeAt {
    pub k: usize,
    pub s: f64,
}

/// `exchangeAt(circle, t, lineMin)`: the exchange a circle is in at minute `t`, or `None`: gathering, between two,
/// or past the last the round holds.
pub fn exchange_at(circle: &Circle, t: f64, line_min: f64) -> Option<ExchangeAt> {
    if !(line_min > 0.0) || t < circle.from || t >= circle.end {
        return None;
    }
    let slot = SLOT_LINES * line_min;
    circle_slots(circle, line_min)
        .into_iter()
        .enumerate()
        .take_while(|(_, s)| *s <= t)
        .find(|(_, s)| t < s + slot)
        .map(|(k, s)| ExchangeAt { k, s })
}

/// `slotSpoken(circle, k)`: whether a circle's slot `k` is spoken, else a quiet spell.
pub fn slot_spoken(circle: &Circle, k: usize) -> bool {
    f64::from(lw_seed(&[f64::from(circle.seed), k as f64, f64::from(0x73706b6e_u32)]) % 1000) / 1000.0 < TALK_SHARE
    // 'spkn'
}

/// Where and when a meeting talks: the town and region, a town of the road (`places`, else `place`), the reader's
/// weather word, a party's road talk (`walk` or `camp`), the news the town has, the player's name, and the room's
/// kind inside (`lw_lines::room_kind_of`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineCtx {
    pub town: Option<String>,
    pub region: Option<String>,
    pub place: Option<String>,
    pub places: Vec<String>,
    pub weather: Option<String>,
    pub road: Option<String>,
    pub news: Vec<NewsItem>,
    pub player: Option<String>,
    pub room: Option<String>,
}

/// An exchange's script, and the news it tells, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct Exchange {
    pub script: Vec<&'static str>,
    pub told: Option<NewsItem>,
}

/// The reader's keep of each exchange's script, by the circle's seed and the slot.
pub type ExchangeMemo = HashMap<(u32, usize), Exchange>;

/// A line being said: who says it, its words, its place in the script and the exchange's slot.
#[derive(Clone, Debug, PartialEq)]
pub struct SaidLine {
    pub who: Talker,
    pub text: String,
    pub index: usize,
    pub k: usize,
}

/// `circleLine(circle, t, lineMin, ctx, memo)`: the line a circle is saying at minute `t`: the exchange's opener says
/// its even lines and the others answer in turn. `None` in a gathering, a pause, a quiet spell or past the script's
/// end (and for a circle of fewer than two, which the deal never makes).
pub fn circle_line(
    circle: &Circle,
    t: f64,
    line_min: f64,
    ctx: &LineCtx,
    memo: Option<&mut ExchangeMemo>,
) -> Option<SaidLine> {
    let at = exchange_at(circle, t, line_min)?;
    if !slot_spoken(circle, at.k) {
        return None;
    }
    let index = ((t - at.s) / line_min).floor() as usize;
    let Exchange { script, told } = exchange_script(circle, at.k, line_min, ctx, memo);
    let line = *script.get(index)?;
    let n = circle.members.len();
    if n == 0 {
        return None;
    }
    let turn = if index % 2 == 1 { 1 + ((index - 1) >> 1) % n.checked_sub(1).filter(|m| *m > 0)? } else { 0 };
    let who = circle.members.get((at.k + turn) % n)?.clone();
    let a = first_name_of(&circle.members.get(at.k % n)?.name).to_string();
    let b = first_name_of(&circle.members.get((at.k + 1) % n)?.name).to_string();
    let place = match &told {
        Some(item) => Some(item.place.clone()),
        None => place_of(circle, at.k, ctx),
    };
    let told_who =
        told.as_ref().map(|i| if i.kind == "routed" { i.who.clone() } else { first_name_of(&i.who).to_string() });
    let fill: Vec<(&str, Option<&str>)> = vec![
        ("town", ctx.town.as_deref()),
        ("region", ctx.region.as_deref()),
        ("place", place.as_deref()),
        ("a", Some(&a)),
        ("b", Some(&b)),
        ("who", told_who.as_deref()),
        ("foe", told.as_ref().map(|i| i.foe.as_str())),
        ("player", ctx.player.as_deref()),
        ("house", told.as_ref().and_then(|i| i.house.as_deref())),
        ("guild", told.as_ref().and_then(|i| i.guild.as_deref())),
        ("from", told.as_ref().and_then(|i| i.from.as_deref())),
    ];
    let fill: Vec<(&str, &str)> = fill.into_iter().filter_map(|(k, v)| Some((k, v?))).collect();
    Some(SaidLine { who, text: fill_line(line, &fill), index, k: at.k })
}

/// `{place}`: a town of the town's road, the exchange's draw, else the caller's own.
fn place_of(circle: &Circle, k: usize, ctx: &LineCtx) -> Option<String> {
    if ctx.places.is_empty() {
        return ctx.place.clone();
    }
    let i = lw_seed(&[f64::from(circle.seed), k as f64, f64::from(0x706c6163_u32)]) as usize % ctx.places.len(); // 'plac'
    ctx.places.get(i).cloned()
}

/// `exchangeScript(circle, k, lineMin, ctx, memo)`: the exchange's script, drawn as it begins and kept to its end:
/// news of the road now and then, else the meeting's own talk; never the script the circle said last.
pub fn exchange_script(
    circle: &Circle,
    k: usize,
    line_min: f64,
    ctx: &LineCtx,
    mut memo: Option<&mut ExchangeMemo>,
) -> Exchange {
    if let Some(kept) = memo.as_deref().and_then(|m| m.get(&(circle.seed, k))) {
        return kept.clone();
    }
    let slots = circle_slots(circle, line_min);
    let s = slots.get(k).copied().unwrap_or(circle.from);
    let hour = ((((s % 1440.0) + 1440.0) % 1440.0) / 60.0).floor();
    let n = circle.members.len();
    let jobs: Vec<&str> = (0..n).filter_map(|i| circle.members.get((k + i) % n)).map(|m| m.job.as_str()).collect();
    // the last exchange said: a quiet spell between is no new start
    let last = (0..k)
        .rev()
        .find(|j| slot_spoken(circle, *j))
        .map(|j| exchange_script(circle, j, line_min, ctx, memo.as_deref_mut()).script);
    let road = ctx.road.as_deref().filter(|r| !r.is_empty());
    let mut got = Exchange { script: Vec::new(), told: None };
    for i in 0..4 {
        let seed = lw_seed(&[f64::from(circle.seed), k as f64, f64::from(i)]);
        let told = if road.is_some() { None } else { news_script(seed, &ctx.news) };
        got = match told {
            Some(t) => Exchange { script: t.script, told: Some(t.item) },
            None => {
                let ask =
                    ScriptAsk { jobs: &jobs, weather: ctx.weather.as_deref(), hour, road, room: ctx.room.as_deref() };
                Exchange { script: pick_script(seed, &ask).to_vec(), told: None }
            }
        };
        if last.as_ref() != Some(&got.script) {
            break;
        }
    }
    if let Some(m) = memo {
        m.insert((circle.seed, k), got.clone());
    }
    got
}

/// `clockMinutes(seconds, minutesPerSecond)`: the clock's minutes in a span of real seconds.
pub fn clock_minutes(seconds: f64, minutes_per_second: f64) -> f64 {
    seconds * minutes_per_second
}

/// `lineMinutes(minutesPerSecond)`: a line's beat on the clock.
pub fn line_minutes(minutes_per_second: f64) -> f64 {
    clock_minutes(CREW_LINE_S, minutes_per_second)
}

// ─── WHERE THEY STAND ─────────────────────────────────────────────────────────────────────────────────────────────────

/// The street about a spot (places.js `Street`): whether it holds a body at a point, how far along the way from `a`
/// toward `b` it holds one, and whether it holds one the whole way.
pub trait Street {
    fn holds(&self, x: f64, z: f64) -> bool;
    fn reach(&self, ax: f64, az: f64, bx: f64, bz: f64) -> f64;
    fn clear(&self, ax: f64, az: f64, bx: f64, bz: f64) -> bool;
}

/// A spot people gather at: its centre and its key.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub z: f64,
    pub key: Option<String>,
}

impl Spot {
    fn key_of(&self) -> String {
        self.key.clone().unwrap_or_else(|| format!("{},{}", number_to_string(self.x), number_to_string(self.z)))
    }
}

/// A place to stand and the way it faces (a world yaw: 0 is +z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// A circle as its stands see it: its place in the round's deal and how many stand in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CircleShape {
    pub index: usize,
    pub size: usize,
}

/// One street's sounding of its spots' open ground, kept by spot key (64 soundings a spot, taken once). Keep one per
/// street: the street never changes under a town.
#[derive(Clone, Debug, Default)]
pub struct StandKeep {
    profiles: HashMap<String, [f64; STAND_BEARINGS]>,
}

/// `openBearing(spot, street, a, need)`: the bearing a stand drawn at bearing `a` takes, on the spot's open ground
/// that holds at least `need`, and how far that bearing holds.
pub fn open_bearing(spot: &Spot, street: &dyn Street, keep: &mut StandKeep, a: f64, need: f64) -> (f64, f64) {
    let reach = *keep.profiles.entry(spot.key_of()).or_insert_with(|| {
        let mut reach = [0.0; STAND_BEARINGS];
        for (i, r) in reach.iter_mut().enumerate() {
            let b = (i as f64 / STAND_BEARINGS as f64) * PI * 2.0;
            *r = street.reach(spot.x, spot.z, spot.x + sin(b) * STAND_SOUND_M, spot.z + cos(b) * STAND_SOUND_M);
        }
        reach
    });
    let mut open: Vec<usize> = (0..STAND_BEARINGS).filter(|i| reach[*i] >= need).collect();
    if open.is_empty() {
        let mut best = 0;
        for i in 1..STAND_BEARINGS {
            if reach[i] > reach[best] {
                best = i;
            }
        }
        open.push(best);
    }
    let mut b = a;
    if open.len() < STAND_BEARINGS {
        let u = a / (PI * 2.0) - (a / (PI * 2.0)).floor();
        let f = u * open.len() as f64;
        let j = min((open.len() - 1) as f64, f.floor());
        b = match (j.is_nan(), open.get(j as usize)) {
            (false, Some(&i)) => {
                let next = open[(j as usize + 1) % open.len()] == (i + 1) % STAND_BEARINGS;
                ((i as f64 + (f - j) * if next { 1.0 } else { 0.5 }) / STAND_BEARINGS as f64) * PI * 2.0
            }
            _ => f64::NAN,
        };
    }
    let hold = street.reach(spot.x, spot.z, spot.x + sin(b) * STAND_SOUND_M, spot.z + cos(b) * STAND_SOUND_M);
    (b, hold)
}

/// A circle's middle with a street: its bearing, how far out, and what that bearing holds.
fn middle_of(spot: &Spot, c: CircleShape, street: &dyn Street, keep: &mut StandKeep) -> (f64, f64, f64) {
    let a = c.index as f64 * golden();
    let r = CIRCLE_OUT + 0.9 * c.index as f64;
    let (b, hold) = open_bearing(spot, street, keep, a, CIRCLE_OUT + CIRCLE_APART);
    let rc = if hold >= r + CIRCLE_APART / 2.0 { r } else { max(0.0, hold - CIRCLE_APART / 2.0 - STAND_MARGIN_M) };
    (b, rc, hold)
}

/// `circleMiddle(spot, circle, street)`: the point a circle's people face in to.
pub fn circle_middle(spot: &Spot, c: CircleShape, street: Option<(&dyn Street, &mut StandKeep)>) -> (f64, f64) {
    let Some((street, keep)) = street else {
        let a = c.index as f64 * golden();
        let r = CIRCLE_OUT + 0.9 * c.index as f64;
        return (spot.x + sin(a) * r, spot.z + cos(a) * r);
    };
    let (b, rc, _) = middle_of(spot, c, street, keep);
    (spot.x + sin(b) * rc, spot.z + cos(b) * rc)
}

/// A place of a circle about its middle `(cx, cz)` at bearing `b`, facing the middle.
fn ring(cx: f64, cz: f64, b: f64) -> Stand {
    let x = cx + sin(b) * (CIRCLE_APART / 2.0);
    let z = cz + cos(b) * (CIRCLE_APART / 2.0);
    Stand { x, z, yaw: atan2(cx - x, cz - z) }
}

/// `circleStands(spot, circle, street)`: where each of a circle stands, facing in toward its middle. With a street,
/// the circle turned about its middle till every place is held and seen from the spot; failing that, its people
/// along the way out to it.
pub fn circle_stands(spot: &Spot, c: CircleShape, street: Option<(&dyn Street, &mut StandKeep)>) -> Vec<Stand> {
    let n = c.size;
    let a = c.index as f64 * golden();
    let Some((street, keep)) = street else {
        let (cx, cz) = circle_middle(spot, c, None);
        return (0..n).map(|i| ring(cx, cz, a + (i as f64 / n as f64) * PI * 2.0)).collect();
    };
    let (b, rc, hold) = middle_of(spot, c, street, keep);
    let (cx, cz) = (spot.x + sin(b) * rc, spot.z + cos(b) * rc);
    for t in 0..24u32 {
        let turn = -by_turns(t) * (PI / 12.0);
        let mut places = Vec::with_capacity(n);
        for i in 0..n {
            let p = ring(cx, cz, a + (b - a) + (i as f64 / n as f64) * PI * 2.0 + turn);
            if !street.clear(spot.x, spot.z, p.x, p.z) {
                break;
            }
            places.push(p);
        }
        if places.len() == n {
            return places;
        }
    }
    // nowhere about its middle: along the way out to it, a pace apart, each facing the middle
    let far = max(0.0, hold - STAND_MARGIN_M);
    let span = (n as f64 - 1.0) * CIRCLE_APART;
    let mut d0 = min(rc - span / 2.0, far - span);
    let mut gap = CIRCLE_APART;
    if d0 < 0.0 {
        d0 = 0.0;
        gap = if n > 1 { far / (n as f64 - 1.0) } else { 0.0 };
    }
    (0..n)
        .map(|i| {
            let d = d0 + i as f64 * gap;
            Stand { x: spot.x + sin(b) * d, z: spot.z + cos(b) * d, yaw: if d < rc { b } else { b + PI } }
        })
        .collect()
}

/// `aloneStand(spot, id, street)`: where one alone stands about the spot (their own place, from their id), facing it.
pub fn alone_stand(spot: &Spot, id: &str, street: Option<(&dyn Street, &mut StandKeep)>) -> Stand {
    let k = text_seed(id);
    let a = f64::from(k % 3600) / 3600.0 * PI * 2.0;
    let r = ALONE_NEED_M + f64::from((k >> 12) % 1000) / 1000.0 * (ALONE_FAR_M - ALONE_NEED_M);
    let Some((street, keep)) = street else {
        return Stand { x: spot.x + sin(a) * r, z: spot.z + cos(a) * r, yaw: a + PI };
    };
    let (b, hold) = open_bearing(spot, street, keep, a, (r * 2.0).ceil() / 2.0);
    let rr = if hold >= r { r } else { max(0.0, hold - STAND_MARGIN_M) };
    Stand { x: spot.x + sin(b) * rr, z: spot.z + cos(b) * rr, yaw: b + PI }
}

/// Whether a point keeps `SPACE_M` from every place taken.
fn free_of(placed: &[(f64, f64)], x: f64, z: f64) -> bool {
    placed.iter().all(|p| hypot2(p.0 - x, p.1 - z) >= SPACE_M - 1e-6)
}

/// `-1, +1, -1, ...` by turns, a step further each two: the JS's `(k % 2 ? 1 : -1) * Math.ceil(k / 2)`.
fn by_turns(k: u32) -> f64 {
    (if k % 2 == 1 { 1.0 } else { -1.0 }) * (f64::from(k) / 2.0).ceil()
}

/// `aloneStands(spot, ids, taken, street, beside)`: the places of those alone at a spot, none on another nor on a
/// circle: each one's own place where it keeps `SPACE_M` from every place taken before, else the nearest about the
/// spot that does. `beside`: one to stand before another of `ids` (an incident's two), placed at their turn before
/// the other's place. Answers each id's stand in the order placed.
pub fn alone_stands(
    spot: &Spot,
    ids: &[String],
    taken: &[(f64, f64)],
    street: &dyn Street,
    keep: &mut StandKeep,
    beside: Option<&HashMap<String, String>>,
) -> Vec<(String, Stand)> {
    struct Lay<'a> {
        spot: &'a Spot,
        ids: &'a [String],
        street: &'a dyn Street,
        beside: Option<&'a HashMap<String, String>>,
        out: Vec<(String, Stand)>,
        placed: Vec<(f64, f64)>,
        waiting: HashMap<String, Vec<String>>,
    }
    impl Lay<'_> {
        fn got(&self, id: &str) -> Option<Stand> {
            self.out.iter().find(|(k, _)| k == id).map(|(_, s)| *s)
        }
        fn lay(&mut self, id: &str, keep: &mut StandKeep) {
            let to = self.beside.and_then(|b| b.get(id)).cloned();
            if let Some(to) = &to {
                let waits = self.waiting.get(id).is_some_and(|w| w.contains(to));
                if to != id && self.ids.contains(to) && self.got(to).is_none() && !waits {
                    self.waiting.entry(to.clone()).or_default().push(id.to_string());
                    return;
                }
            }
            let by = to.as_deref().and_then(|t| self.got(t));
            let got = by.and_then(|by| self.beside_stand(by)).unwrap_or_else(|| self.alone(id, keep));
            match self.out.iter_mut().find(|(k, _)| k == id) {
                Some(slot) => slot.1 = got,
                None => self.out.push((id.to_string(), got)),
            }
            self.placed.push((got.x, got.z));
            for w in self.waiting.get(id).cloned().unwrap_or_default() {
                self.lay(&w, keep);
            }
            self.waiting.remove(id);
        }
        fn beside_stand(&self, by: Stand) -> Option<Stand> {
            beside_stand(self.spot, by, &|x, z| free_of(&self.placed, x, z), self.street)
        }
        fn alone(&self, id: &str, keep: &mut StandKeep) -> Stand {
            let spot = self.spot;
            let own = alone_stand(spot, id, Some((self.street, keep)));
            if free_of(&self.placed, own.x, own.z) {
                return own;
            }
            let r0 = hypot2(own.x - spot.x, own.z - spot.z);
            let b0 = atan2(own.x - spot.x, own.z - spot.z);
            for k in 0..=((2.0 * SPACE_FAR_M / SPACE_STEP_M) as u32) {
                let r = r0 + by_turns(k) * SPACE_STEP_M;
                if r < ALONE_NEED_M || r > SPACE_FAR_M {
                    continue;
                }
                let turns = (PI * r / SPACE_STEP_M).floor() as u32;
                for j in 0..=2 * turns {
                    let b = b0 + by_turns(j) * (SPACE_STEP_M / r);
                    let (x, z) = (spot.x + sin(b) * r, spot.z + cos(b) * r);
                    if free_of(&self.placed, x, z) && self.street.clear(spot.x, spot.z, x, z) {
                        return Stand { x, z, yaw: b + PI };
                    }
                }
            }
            own
        }
    }
    let mut lay = Lay { spot, ids, street, beside, out: Vec::new(), placed: taken.to_vec(), waiting: HashMap::new() };
    for id in ids {
        lay.lay(id, keep);
    }
    lay.out
}

/// `besideStand(spot, by, free, street)`: the place `FACE_M` before one standing (`by`), else a step of arc either
/// way about them by turns: free, held by the street with nothing between, and seen from the spot; facing them.
pub fn beside_stand(spot: &Spot, by: Stand, free: &dyn Fn(f64, f64) -> bool, street: &dyn Street) -> Option<Stand> {
    let turns = (PI * FACE_M / SPACE_STEP_M).ceil() as u32;
    (0..=2 * turns).find_map(|j| {
        let b = by.yaw + by_turns(j) * (SPACE_STEP_M / FACE_M);
        let (x, z) = (by.x + sin(b) * FACE_M, by.z + cos(b) * FACE_M);
        let ok =
            free(x, z) && street.holds(x, z) && street.clear(by.x, by.z, x, z) && street.clear(spot.x, spot.z, x, z);
        ok.then_some(Stand { x, z, yaw: b + PI })
    })
}

/// `circlesStands(spot, circles, street)`: the circles of a round at a spot, none on another: each at its own places
/// where they keep `SPACE_M` from every place a circle before it took, else about the nearest middle whose places do.
pub fn circles_stands(
    spot: &Spot,
    circles: &[CircleShape],
    street: &dyn Street,
    keep: &mut StandKeep,
) -> Vec<Vec<Stand>> {
    let mut placed: Vec<(f64, f64)> = Vec::new();
    let mut out = Vec::with_capacity(circles.len());
    for &c in circles {
        let mut got = circle_stands(spot, c, Some((street, keep)));
        if !got.iter().all(|p| free_of(&placed, p.x, p.z)) {
            got = moved_circle(spot, c, street, keep, &placed).unwrap_or(got);
        }
        placed.extend(got.iter().map(|p| (p.x, p.z)));
        out.push(got);
    }
    out
}

/// A circle whose own places are taken, about the nearest middle whose places are free.
fn moved_circle(
    spot: &Spot,
    c: CircleShape,
    street: &dyn Street,
    keep: &mut StandKeep,
    placed: &[(f64, f64)],
) -> Option<Vec<Stand>> {
    let (mx, mz) = circle_middle(spot, c, Some((street, keep)));
    let n = c.size;
    let half = CIRCLE_APART / 2.0;
    let r0 = hypot2(mx - spot.x, mz - spot.z);
    let b0 = atan2(mx - spot.x, mz - spot.z);
    for k in 0..=((2.0 * SPACE_FAR_M / SPACE_STEP_M) as u32) {
        let r = r0 + by_turns(k) * SPACE_STEP_M;
        if r < half + ALONE_NEED_M || r > SPACE_FAR_M {
            continue;
        }
        let arcs = (PI * r / SPACE_STEP_M).floor() as u32;
        for j in 0..=2 * arcs {
            let b = b0 + by_turns(j) * (SPACE_STEP_M / r);
            let (cx, cz) = (spot.x + sin(b) * r, spot.z + cos(b) * r);
            for turn in space_turns() {
                let mut places = Vec::with_capacity(n);
                for i in 0..n {
                    let bb = b + (i as f64 / n as f64) * PI * 2.0 + turn;
                    let (x, z) = (cx + sin(bb) * half, cz + cos(bb) * half);
                    if !free_of(placed, x, z) || !street.clear(spot.x, spot.z, x, z) {
                        break;
                    }
                    places.push(Stand { x, z, yaw: atan2(cx - x, cz - z) });
                }
                if places.len() == n {
                    return Some(places);
                }
            }
        }
    }
    None
}
