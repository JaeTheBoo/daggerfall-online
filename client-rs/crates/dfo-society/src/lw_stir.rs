//! The street stirs (`src/systems/livingWorld/stir.js`): now and then two at one spot are more than a talking circle.
//! The watch questions a stranger at a gate or on its rounds, two of the town fall out, a buyer haggles at a stall, a
//! beggar asks a coin, a purse is lifted, two throw dice of an evening, a priest preaches at their temple's door. And
//! the street has its small voices: the night watch calling the hour, a stall's cry, a beggar's call, a drinker's song.
//!
//! Every reader deals the same incidents: they come from the day's plans (the stays at a spot, the spot's key, the
//! day, the people's ids) and the clock, never from what one reader's street shows. Nothing here is sent.

use crate::lw_day_plan::TAVERN_DRINK;
use crate::lw_lines::{
    self as ln, fill_line, first_name_of, keyed, Act, StirLine, BEGGAR_CRIES, BREAK_UP_LINES, CHALLENGE_SCRIPTS,
    DRINKING_SONGS, GATE_SCRIPTS, HAGGLE_SCRIPTS, PLEA_SCRIPTS, QUARREL_SCRIPTS, STALL_CRIES, WATCH_CALLS, WATCH_HOURS,
};
use crate::lw_meetups::{line_minutes, spot_round, ROUND_S};
use crate::lw_seed::{lw_seed, text_seed};
use crate::town_js::{order, text_order};
use dfo_sheet::js::{max, min, number_to_string, round};
use std::collections::HashSet;

/// How long the two of an incident take to come together before its first line, and stand so after its last (real
/// seconds).
pub const STIR_GATHER_S: f64 = 4.0;
pub const STIR_AFTER_S: f64 = 3.0;
/// The share of strangers come in at a gate the watch keeps that it halts; of the watch's stops by a stranger that
/// stop them; of one's stays at a spot that fall out with another there (QUARREL_EVENING times it of an evening
/// between two who drink); of stays at a spot with stalls that haggle; of each near a beggar whom the beggar asks.
pub const GATE_SHARE: f64 = 0.6;
pub const CHALLENGE_SHARE: f64 = 0.5;
pub const QUARREL_SHARE: f64 = 0.03;
pub const QUARREL_EVENING: f64 = 4.0;
pub const HAGGLE_SHARE: f64 = 0.2;
pub const PLEA_SHARE: f64 = 0.1;
/// Who drinks, for an evening's quarrel: the day plan's own tavern-goer.
pub const DRINKER: f64 = TAVERN_DRINK;
pub const SONG_DRINK: f64 = 0.8;
/// The watch's word with one of the town at its stop; the light-fingered among beggars and labourers and how often a
/// crowded day's stay ends in a purse lifted; an evening's dice and warmer word; a priest's sermon at their door.
pub const WATCH_WORD_SHARE: f64 = 0.45;
pub const CUTPURSE_HANDS: f64 = 0.15;
pub const CUTPURSE_SHARE: f64 = 0.35;
pub const CUTPURSE_CROWD: usize = 4;
pub const DICE_SHARE: f64 = 0.05;
pub const FLIRT_SHARE: f64 = 0.02;
pub const SERMON_SHARE: f64 = 0.8;
/// The newer kinds, laid after the first five so a round keeps the incident it always had.
pub const ANTIC_KINDS: [&str; 5] = ["watchword", "cutpurse", "dice", "sermon", "flirt"];
/// A cutpurse runs CHASE_M from their stand from the first shout; the watch catches them CAUGHT_M behind.
pub const CHASE_M: f64 = 12.0;
pub const CAUGHT_M: f64 = 1.0;
/// The stalls that sell a bite.
pub const FOOD_SELLERS: [&str; 4] = ["fisher", "farmer", "carter", "merchant"];
/// The hours the watch's morning words are said in, [from, to).
pub const MORNING_HOURS: (f64, f64) = (5.0, 11.0);
/// A stranger's humour that day: the shares of civil, curt and hostile; a sellsword's and a sailor's rougher.
pub const HUMOURS_STRANGER: [(&str, f64); 3] = [("civil", 0.5), ("curt", 0.3), ("hostile", 0.2)];
pub const HUMOURS_ROUGH: [(&str, f64); 3] = [("civil", 0.3), ("curt", 0.35), ("hostile", 0.35)];
/// The small voices: how long a word stays up (real seconds); the night watch's call within CALL_SPREAD_MIN of the
/// hour, CALL_SHARE of the hours; a stall's cry, a beggar's call and a drinker's song, each every so many minutes.
pub const VOICE_S: f64 = 3.4;
pub const CALL_SHARE: f64 = 0.6;
pub const CALL_SPREAD_MIN: f64 = 6.0;
pub const CRY_EVERY_MIN: f64 = 6.0;
pub const CRY_SHARE: f64 = 0.3;
pub const BEG_EVERY_MIN: f64 = 8.0;
pub const BEG_SHARE: f64 = 0.3;
pub const SONG_EVERY_MIN: f64 = 3.0;
pub const SONG_SHARE: f64 = 0.35;

/// One of the street: `town` their own town's map id (none: of no town), `drink` how much they drink, `work` the
/// building they work at.
#[derive(Clone, Debug, PartialEq)]
pub struct StirWho {
    pub id: String,
    pub name: String,
    pub job: String,
    pub town: Option<f64>,
    pub guard: bool,
    pub drink: Option<f64>,
    pub work: Option<f64>,
}

/// One stands at the spot through [t0, t1): a plan's outdoor stay. `duty` the watch on duty; `pair` its patrol's man
/// (0 or none speaks for the watch, 1 stands by).
#[derive(Clone, Debug, PartialEq)]
pub struct SpotStay {
    pub who: StirWho,
    pub kind: String,
    pub t0: f64,
    pub t1: f64,
    pub duty: bool,
    pub pair: Option<f64>,
}

/// The door a spot stands at: its building and, for a temple, its god.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpotDoor {
    pub building: Option<f64>,
    pub god: Option<String>,
}

/// An incident between `members` [a, b]. `anchor` is which of them keeps their own stand; `guard` the watch who steps
/// in; `round` the spot's talk round it falls in; `t0` they begin to come together, `from` its first line, `end` it is
/// over; `loud_from` its first shouted line (infinity: none); `god` a sermon's.
#[derive(Clone, Debug, PartialEq)]
pub struct Incident {
    pub kind: &'static str,
    pub spot: String,
    pub members: [StirWho; 2],
    pub anchor: u8,
    pub guard: Option<StirWho>,
    pub mood: Option<&'static str>,
    pub script: Vec<StirLine>,
    pub seed: u32,
    pub round: f64,
    pub t0: f64,
    pub from: f64,
    pub end: f64,
    pub loud_from: f64,
    pub god: Option<String>,
}

const fn f(n: u32) -> f64 {
    n as f64
}

/// The draw in [0, 1) of a seed's parts.
fn draw(parts: &[f64]) -> f64 {
    f(lw_seed(parts) % 100000) / 100000.0
}

/// A script of a pool, on a seed (none of an empty pool).
fn pick<T: Copy>(pool: &[T], seed: u32) -> Option<T> {
    let i = lw_seed(&[f(seed), f(0x70696b)]) as usize; // 'pik'
    pool.get(i.checked_rem(pool.len())?).copied()
}

/// The hour of the day at minute `t`.
fn hour_of(t: f64) -> f64 {
    (((t % 1440.0) + 1440.0) % 1440.0) / 60.0
}

/// The slack of a sum on the clock: a few of its last bits, never under 1e-9. Late in the online clock a bit is
/// several nanominutes, and a fixed slack lost words whose sum came out one bit long.
fn slack(v: f64) -> f64 {
    max(1e-9, v.abs() * 8.0 * f64::EPSILON)
}

/// The gate's longest word (GATE_SCRIPTS), in lines: a stranger halted there stands for it.
pub fn gate_lines() -> usize {
    GATE_SCRIPTS.iter().flat_map(|(_, acts)| acts.iter()).map(|a| a.len()).max().unwrap_or(0)
}

/// The pleas that name nobody: a stranger's (a beggar knows the town's names, not a traveller's).
pub fn plea_unnamed() -> Vec<Act> {
    PLEA_SCRIPTS.iter().copied().filter(|s| s.iter().all(|l| !l.text.contains("{b}"))).collect()
}

/// Whether one of the town is light of finger: their own draw, the same every day.
pub fn light_fingered(who: &StirWho) -> bool {
    (who.job == "beggar" || who.job == "labourer")
        && !who.guard
        && f(lw_seed(&[f(text_seed(&who.id)), f(0x6c696768)]) % 100000) / 100000.0 < CUTPURSE_HANDS
    // 'ligh'
}

/// Whether one is a stranger to the town's watch: of another town, and not the watch itself.
pub fn stranger_of(who: &StirWho, map_id: f64) -> bool {
    !who.guard && who.town.is_some_and(|t| t != map_id)
}

/// A stranger's humour on `day`: their own draw on the day's.
pub fn humour_of(who: &StirWho, day: f64) -> &'static str {
    let table = if who.job == "mercenary" || who.job == "sailor" { &HUMOURS_ROUGH } else { &HUMOURS_STRANGER };
    let mut r = draw(&[f(text_seed(&who.id)), day, f(0x68756d72)]); // 'humr'
    for (mood, w) in table {
        if r < *w {
            return mood;
        }
        r -= w;
    }
    table[2].0
}

/// A gate's halt (the clock's minutes) and the gate's round its word falls in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateWord {
    pub halt: f64,
    pub round: f64,
}

/// `gateWord`: how long a stranger come in at a gate the watch keeps halts there, and the round its word falls in
/// (none: waved through). The halt holds the gate's longest word whole in one of the gate's rounds, from the next
/// round's start when the one they come in at is too short.
pub fn gate_word(spot_key: &str, day: f64, in_t: f64, per_s: f64) -> Option<GateWord> {
    if !(per_s > 0.0) || draw(&[f(text_seed(spot_key)), day, round(in_t * 60.0), f(0x67617465)]) >= GATE_SHARE {
        return None; // 'gate'
    }
    let len = (STIR_GATHER_S + STIR_AFTER_S) * per_s + gate_lines() as f64 * line_minutes(per_s);
    let r = spot_round(spot_key, in_t, ROUND_S * per_s);
    let start = if in_t + len <= r.end { in_t } else { r.end + 1e-6 };
    Some(GateWord { halt: start - in_t + len, round: spot_round(spot_key, start, ROUND_S * per_s).round })
}

/// One incident to lay: `anchor` the one who keeps their stand, [o0, o1) the overlap of their stays, `guards` the
/// watch that may step in with `steps_of`'s words, `unwatched` the words when none does.
struct Ask<'a> {
    kind: &'static str,
    a: &'a StirWho,
    b: &'a StirWho,
    anchor: u8,
    script: Act,
    seed: u32,
    o0: f64,
    o1: f64,
    mood: Option<&'static str>,
    guards: Option<&'a [&'a SpotStay]>,
    steps_of: &'a [Act],
    unwatched: Option<&'a [Act]>,
}

impl<'a> Ask<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        kind: &'static str,
        a: &'a StirWho,
        b: &'a StirWho,
        anchor: u8,
        script: Act,
        seed: u32,
        o0: f64,
        o1: f64,
    ) -> Self {
        Ask {
            kind,
            a,
            b,
            anchor,
            script,
            seed,
            o0,
            o1,
            mood: None,
            guards: None,
            steps_of: BREAK_UP_LINES,
            unwatched: None,
        }
    }
}

/// The spot and clock an incident is laid on.
struct Layer<'a> {
    spot_key: &'a str,
    gather: f64,
    after: f64,
    line_min: f64,
    round_min: f64,
}

impl Layer<'_> {
    /// Lays `q` soon after they meet, whole in the spot's round, else from the next round's start, if it fits.
    fn lay(&self, q: Ask, into: &mut Vec<Incident>) -> bool {
        let room = q.o1 - q.o0 - self.gather - q.script.len() as f64 * self.line_min - self.after;
        let soon = q.o0 + draw(&[f(q.seed), f(0x77616974)]) * min(5.0, max(0.0, room)); // 'wait'
        let steps = pick(q.steps_of, lw_seed(&[f(q.seed), f(0x6272656b)])).unwrap_or(&[]); // 'brek'
        let alone = q.unwatched.and_then(|u| pick(u, lw_seed(&[f(q.seed), f(0x676f6e65)]))); // 'gone'
        let next = spot_round(self.spot_key, soon, self.round_min).end + 1e-6;
        for t0 in [soon, next] {
            let r = spot_round(self.spot_key, t0, self.round_min);
            let from = t0 + self.gather;
            let need = from + (q.script.len() + steps.len()) as f64 * self.line_min + self.after;
            // the watch that stands through it, its words too, steps in
            let g = q.guards.and_then(|gs| gs.iter().find(|w| w.t0 <= from && w.t1 >= need)).map(|w| w.who.clone());
            let mut lines = q.script.to_vec();
            if g.is_some() {
                lines.extend_from_slice(steps);
            } else if let Some(al) = alone {
                lines.extend_from_slice(al);
            }
            let end = from + lines.len() as f64 * self.line_min + self.after;
            if end > q.o1 + slack(q.o1) || end > r.end + slack(r.end) {
                continue;
            }
            let loud = lines.iter().position(|l| l.loud);
            into.push(Incident {
                kind: q.kind,
                spot: self.spot_key.to_string(),
                members: [q.a.clone(), q.b.clone()],
                anchor: q.anchor,
                guard: g,
                mood: q.mood,
                script: lines,
                seed: q.seed,
                round: r.round,
                t0,
                from,
                end,
                loud_from: loud.map_or(f64::INFINITY, |i| from + i as f64 * self.line_min),
                god: None,
            });
            return true;
        }
        false
    }
}

fn by_id(x: &SpotStay, y: &SpotStay) -> std::cmp::Ordering {
    text_order(&x.who.id, &y.who.id)
}

/// Of two who meet at the spot, the one there first (their stay's start, then the lower id): 0 `x`, 1 `y`.
fn first(x: &SpotStay, y: &SpotStay) -> u8 {
    u8::from(y.t0 < x.t0 || (y.t0 == x.t0 && by_id(y, x).is_lt()))
}

fn overlap(x: &SpotStay, y: &SpotStay) -> (f64, f64) {
    (max(x.t0, y.t0), min(x.t1, y.t1))
}

fn pair_of(a: &StirWho, b: &StirWho) -> String {
    if text_order(&a.id, &b.id).is_lt() {
        format!("{}|{}", a.id, b.id)
    } else {
        format!("{}|{}", b.id, a.id)
    }
}

/// `spotIncidents`: the day's incidents at one spot, from every stay at it that day (`given`, the plans'). Each is
/// laid as it would be, and one a round at the spot is kept (the gate's first, then the first in time); the newer
/// kinds (`antics`, off for the pins' read of the first five) only in a round none of the first five took and with
/// none of their people busy. `line_min` a line's minutes, `per_s` the clock's minutes a real second.
#[allow(clippy::too_many_arguments)]
pub fn spot_incidents(
    spot_key: &str,
    given: &[SpotStay],
    day: f64,
    map_id: f64,
    line_min: f64,
    per_s: f64,
    spot: Option<&SpotDoor>,
    antics_on: bool,
) -> Vec<Incident> {
    if !(line_min > 0.0) || !(per_s > 0.0) || given.len() < 2 {
        return Vec::new();
    }
    let spot_seed = f(text_seed(spot_key));
    // in the clock's order, then the ids', whatever order they were read in
    let mut stays: Vec<&SpotStay> = given.iter().collect();
    dfo_js::sort_by(&mut stays, |x, y| {
        (order(x.t0 - y.t0).then_with(|| by_id(x, y)).then_with(|| order(x.t1 - y.t1))) as i8 as f64
    });
    let layer = Layer {
        spot_key,
        gather: STIR_GATHER_S * per_s,
        after: STIR_AFTER_S * per_s,
        line_min,
        round_min: ROUND_S * per_s,
    };
    let (gather, after) = (layer.gather, layer.after);
    let mut laid: Vec<Incident> = Vec::new();
    let mut stopped: HashSet<String> = HashSet::new();
    // the watch's stops that stopped a stranger: no word there
    let mut stopped_at: HashSet<String> = HashSet::new();

    // the gate: the halted strangers of each arrival, one of them questioned by the post keeping the gate through it
    let mut halted: Vec<(f64, Vec<&SpotStay>)> = Vec::new();
    for s in stays.iter().filter(|s| s.kind == "gate" && stranger_of(&s.who, map_id)) {
        let same = |k: f64| k == s.t0 || (k.is_nan() && s.t0.is_nan());
        match halted.iter_mut().find(|(k, _)| same(*k)) {
            Some((_, l)) => l.push(s),
            None => halted.push((s.t0, vec![s])),
        }
    }
    for (t0, them) in &halted {
        let t0 = *t0;
        let t1 = them.iter().fold(f64::INFINITY, |m, s| min(m, s.t1));
        let post =
            stays.iter().filter(|g| g.duty && g.kind == "post" && g.t0 <= t0 && g.t1 >= t1).min_by(|x, y| by_id(x, y));
        let Some(post) = post else { continue };
        let seed = lw_seed(&[spot_seed, day, round(t0 * 60.0), f(0x67617465)]); // 'gate'
        let key = |x: &SpotStay| lw_seed(&[f(seed), f(text_seed(&x.who.id))]);
        let Some(s) = them.iter().min_by(|x, y| key(x).cmp(&key(y)).then_with(|| by_id(x, y))) else { continue };
        let mood = humour_of(&s.who, day);
        let id_seed = f(text_seed(&s.who.id));
        if let Some(script) = pick(keyed(GATE_SCRIPTS, mood).unwrap_or(&[]), lw_seed(&[f(seed), id_seed])) {
            let o0 = t1 - (gather + script.len() as f64 * line_min + after);
            let mut q = Ask::new("gate", &post.who, &s.who, 0, script, lw_seed(&[f(seed), id_seed, 1.0]), o0, t1);
            q.mood = Some(mood);
            layer.lay(q, &mut laid); // the post keeps it
        }
        stopped.insert(s.who.id.clone());
    }

    // the watch stops a stranger: one stop of a stranger a day at the spot for each of its stops
    for g in &stays {
        if !g.duty || g.kind != "watch" || g.pair == Some(1.0) {
            continue;
        }
        let seed = lw_seed(&[spot_seed, day, f(text_seed(&g.who.id)), round(g.t0), f(0x68616c74)]); // 'halt'
        if draw(&[f(seed)]) >= CHALLENGE_SHARE {
            continue;
        }
        let mut them: Vec<(&SpotStay, u32)> = stays
            .iter()
            .filter(|s| !s.duty && s.kind != "gate" && stranger_of(&s.who, map_id) && !stopped.contains(&s.who.id))
            .map(|s| (*s, lw_seed(&[f(seed), f(text_seed(&s.who.id)), round(s.t0)])))
            .collect();
        them.sort_by(|x, y| x.1.cmp(&y.1).then_with(|| by_id(x.0, y.0)));
        for (s, _) in them {
            let mood = humour_of(&s.who, day);
            let id_seed = f(text_seed(&s.who.id));
            let Some(script) = pick(keyed(CHALLENGE_SCRIPTS, mood).unwrap_or(&[]), lw_seed(&[f(seed), id_seed])) else {
                continue;
            };
            let (o0, o1) = overlap(g, s);
            let mut q =
                Ask::new("challenge", &g.who, &s.who, first(g, s), script, lw_seed(&[f(seed), id_seed, 1.0]), o0, o1);
            q.mood = Some(mood);
            if layer.lay(q, &mut laid) {
                stopped.insert(s.who.id.clone());
                stopped_at.insert(format!("{}|{}", g.who.id, number_to_string(g.t0)));
                break;
            }
        }
    }

    // two at the spot together: a plea, a haggle, a quarrel; one a day between the same two at one spot. The watch
    // that steps in is never the second of a pair, who stands by.
    let watch: Vec<&SpotStay> = stays.iter().copied().filter(|s| s.duty && s.pair != Some(1.0)).collect();
    let mut met: HashSet<String> = HashSet::new();
    // the stays that meet one, from those begun a longest stay before it to its end: never the whole day's again
    let longest = stays.iter().fold(0.0, |m, y| max(m, y.t1 - y.t0));
    let met_by = |x: &SpotStay| -> Vec<&SpotStay> {
        let (mut lo, mut hi) = (0, stays.len());
        while lo < hi {
            let m = (lo + hi) >> 1;
            if stays[m].t0 < x.t0 - longest {
                lo = m + 1;
            } else {
                hi = m;
            }
        }
        stays[lo..]
            .iter()
            .take_while(|y| y.t0 < x.t1)
            .filter(|y| {
                let (o0, o1) = overlap(x, y);
                o1 > o0
            })
            .copied()
            .collect()
    };
    let unnamed = plea_unnamed();
    for x in &stays {
        if x.duty {
            continue;
        }
        let seed = lw_seed(&[spot_seed, day, f(text_seed(&x.who.id)), round(x.t0)]);
        if x.kind == "beg" {
            // a beggar asks one standing near: PLEA_SHARE of each who stands there with them
            for y in met_by(x) {
                if y.duty || y.kind == "beg" || y.who.id == x.who.id {
                    continue;
                }
                let pair = pair_of(&x.who, &y.who);
                let ps = lw_seed(&[spot_seed, day, f(text_seed(&pair))]);
                if met.contains(&pair) || draw(&[f(ps), f(0x706c6561)]) >= PLEA_SHARE {
                    continue; // 'plea'
                }
                met.insert(pair);
                let (o0, o1) = overlap(x, y);
                // the beggar keeps their place, but comes to a stall's keeper; a stranger is asked by no name
                let pool: &[Act] = if stranger_of(&y.who, map_id) { &unnamed } else { PLEA_SCRIPTS };
                if let Some(script) = pick(pool, ps) {
                    let anchor = u8::from(y.kind == "stall");
                    layer.lay(Ask::new("plea", &x.who, &y.who, anchor, script, ps, o0, o1), &mut laid);
                }
            }
            continue;
        }
        if x.kind == "stall" {
            continue; // a stall is haggled at, by one come to it
        }
        let stalls: Vec<&SpotStay> =
            met_by(x).into_iter().filter(|y| y.kind == "stall" && !y.duty && y.who.id != x.who.id).collect();
        if !stalls.is_empty() && draw(&[f(seed), f(0x68616767)]) < HAGGLE_SHARE {
            // 'hagg': one come to a spot with stalls haggles at one of them
            let Some(y) = stalls.get(lw_seed(&[f(seed), f(0x61742020)]) as usize % stalls.len()) else { continue }; // 'at  '
            let pair = pair_of(&x.who, &y.who);
            let ps = lw_seed(&[spot_seed, day, f(text_seed(&pair))]);
            if met.contains(&pair) {
                continue;
            }
            met.insert(pair);
            let (o0, o1) = overlap(x, y);
            if let Some(script) = pick(HAGGLE_SCRIPTS, ps) {
                layer.lay(Ask::new("haggle", &x.who, &y.who, 1, script, ps, o0, o1), &mut laid);
                // at the stall
            }
            continue;
        }
        // one of the town falls out with another of it there: each one's own draw, the other the draw's of those
        // there with them, so a busy spot's falling out grows with its people, not with their pairs
        if x.who.town != Some(map_id) || x.who.guard {
            continue;
        }
        let others: Vec<&SpotStay> = met_by(x)
            .into_iter()
            .filter(|y| {
                !y.duty
                    && y.kind != "stall"
                    && y.kind != "beg"
                    && y.who.id != x.who.id
                    && y.who.town == Some(map_id)
                    && !y.who.guard
            })
            .collect();
        let Some(y) = others.get(lw_seed(&[f(seed), f(0x77697468)]) as usize % others.len().max(1)) else { continue }; // 'with'
        let (o0, o1) = overlap(x, y);
        let evening = ((o0 % 1440.0) + 1440.0) % 1440.0 >= 18.0 * 60.0
            && x.who.drink.unwrap_or(0.0) > DRINKER
            && y.who.drink.unwrap_or(0.0) > DRINKER;
        if draw(&[f(seed), f(0x71727265)]) >= QUARREL_SHARE * if evening { QUARREL_EVENING } else { 1.0 } {
            continue; // 'qrre'
        }
        let pair = pair_of(&x.who, &y.who);
        let ps = lw_seed(&[spot_seed, day, f(text_seed(&pair))]);
        if met.contains(&pair) {
            continue;
        }
        met.insert(pair);
        if let Some(script) = pick(QUARREL_SCRIPTS, ps) {
            // the one who falls out, the aggrieved
            let mut q = Ask::new("quarrel", &x.who, &y.who, first(x, y), script, ps, o0, o1);
            q.guards = Some(&watch);
            layer.lay(q, &mut laid);
        }
    }

    // the newer kinds, on their own draws, laid after the first five
    let mut antics: Vec<Incident> = Vec::new();
    let busy = |t: f64| stays.iter().filter(|s| s.t0 <= t && s.t1 > t).count();
    // the watch on its rounds has a word with one of the town at its stop: a bite at a stall, a beggar moved on
    for g in stays.iter().filter(|_| antics_on) {
        if !g.duty
            || g.kind != "watch"
            || g.pair == Some(1.0)
            || stopped_at.contains(&format!("{}|{}", g.who.id, number_to_string(g.t0)))
        {
            continue;
        }
        let seed = lw_seed(&[spot_seed, day, f(text_seed(&g.who.id)), round(g.t0), f(0x776f7264)]); // 'word'
        if draw(&[f(seed)]) >= WATCH_WORD_SHARE {
            continue;
        }
        let them = met_by(g)
            .into_iter()
            .filter(|s| {
                !s.duty
                    && s.kind != "gate"
                    && s.who.town == Some(map_id)
                    && !s.who.guard
                    && !met.contains(&pair_of(&g.who, &s.who))
            })
            .map(|s| (s, lw_seed(&[f(seed), f(text_seed(&s.who.id)), round(s.t0)])))
            .min_by(|x, y| x.1.cmp(&y.1).then_with(|| by_id(x.0, y.0)));
        let Some((y, _)) = them else { continue };
        met.insert(pair_of(&g.who, &y.who)); // one word a day between a watchman and one of the town at a spot
        let (o0, o1) = overlap(g, y);
        // a beggar moved along goes, the words at the end of their pitch; one who stays on has a word that keeps them
        let gone = if y.kind == "beg" { pick(ln::MOVE_ALONG, seed) } else { None };
        let gone_len = gone.map_or(0.0, |s| gather + s.len() as f64 * line_min + after);
        if let Some(gone) = gone {
            if g.t1 >= y.t1 && y.t1 - o0 > gone_len {
                let q = Ask::new(
                    "watchword",
                    &g.who,
                    &y.who,
                    1,
                    gone,
                    lw_seed(&[f(seed), 1.0]),
                    max(o0, y.t1 - gone_len),
                    y.t1,
                );
                layer.lay(q, &mut antics);
                continue;
            }
        }
        let buys = y.kind == "stall" && FOOD_SELLERS.contains(&y.who.job.as_str());
        let h = hour_of(o0);
        let pool: Vec<Act> = if buys {
            ln::WATCH_BUYS.to_vec()
        } else if y.kind == "beg" {
            ln::BEGGAR_WORDS.to_vec()
        } else if h >= MORNING_HOURS.0 && h < MORNING_HOURS.1 {
            [ln::MORNING_WATCH_WORDS, ln::WATCH_WORDS].concat()
        } else {
            ln::WATCH_WORDS.to_vec()
        };
        let anchor = if buys || y.kind == "beg" { 1 } else { first(g, y) };
        if let Some(script) = pick(&pool, seed) {
            layer.lay(
                Ask::new("watchword", &g.who, &y.who, anchor, script, lw_seed(&[f(seed), 1.0]), o0, o1),
                &mut antics,
            );
        }
    }
    for x in stays.iter().filter(|_| antics_on) {
        if x.duty {
            continue;
        }
        let seed = lw_seed(&[spot_seed, day, f(text_seed(&x.who.id)), round(x.t0), f(0x616e7463)]); // 'antc'
                                                                                                    // a purse lifted by day at a crowded spot at the end of the cutpurse's stay, the one robbed staying on: the
                                                                                                    // watch on duty standing by gives chase, else the robbed shout after them
        if x.who.town == Some(map_id) && light_fingered(&x.who) && draw(&[f(seed), f(0x63757470)]) < CUTPURSE_SHARE {
            // 'cutp'
            let marks: Vec<&SpotStay> = met_by(x)
                .into_iter()
                .filter(|y| !y.duty && y.kind != "beg" && y.who.id != x.who.id && !y.who.guard)
                .collect();
            let y = marks.get(lw_seed(&[f(seed), f(0x6d61726b)]) as usize % marks.len().max(1)); // 'mark'
            let first_len = |acts: &[Act]| acts.first().map_or(0, |a| a.len());
            let len =
                gather + (first_len(ln::CUTPURSE_SCRIPTS) + first_len(ln::CHASE_LINES) + 1) as f64 * line_min + after;
            let o0 = y.map_or(0.0, |y| overlap(x, y).0);
            let at = max(o0, x.t1 - len);
            let h = hour_of(at);
            if let Some(y) = y {
                let pair = pair_of(&x.who, &y.who);
                if !met.contains(&pair)
                    && h >= 9.0
                    && h < 18.0
                    && y.t1 >= x.t1
                    && busy(at) >= CUTPURSE_CROWD
                    && x.t1 - o0 > len
                {
                    let ps = lw_seed(&[spot_seed, day, f(text_seed(&pair)), f(0x63757470)]);
                    met.insert(pair);
                    if let Some(script) = pick(ln::CUTPURSE_SCRIPTS, ps) {
                        let mut q = Ask::new("cutpurse", &x.who, &y.who, 1, script, ps, at, x.t1);
                        q.guards = Some(&watch);
                        q.steps_of = ln::CHASE_LINES;
                        q.unwatched = Some(ln::GOT_AWAY_LINES);
                        layer.lay(q, &mut antics);
                    }
                    continue;
                }
            }
        }
        // a priest at their own temple's door with one there: a sermon
        let door = spot.and_then(|s| s.building);
        if x.who.job == "priest"
            && x.kind == "social"
            && door.is_some()
            && x.who.work == door
            && draw(&[f(seed), f(0x7365726d)]) < SERMON_SHARE
        {
            // 'serm'
            let them: Vec<&SpotStay> = met_by(x).into_iter().filter(|y| !y.duty && y.who.id != x.who.id).collect();
            let y = them.get(lw_seed(&[f(seed), f(0x68656172)]) as usize % them.len().max(1)); // 'hear'
            if let Some(y) = y.filter(|y| !met.contains(&pair_of(&x.who, &y.who))) {
                met.insert(pair_of(&x.who, &y.who));
                let (o0, o1) = overlap(x, y);
                if let Some(script) = pick(ln::SERMON_SCRIPTS, seed) {
                    let q = Ask::new("sermon", &x.who, &y.who, 0, script, lw_seed(&[f(seed), 2.0]), o0, o1);
                    if layer.lay(q, &mut antics) {
                        if let Some(inc) = antics.last_mut() {
                            inc.god = spot.and_then(|s| s.god.clone()); // the temple's own god
                        }
                    }
                }
                continue;
            }
        }
        // of an evening, two of the town (the watch off duty too) at dice, else a warmer word: the evening of their
        // meeting, not of the stay's start
        if x.who.town != Some(map_id) || matches!(x.kind.as_str(), "stall" | "beg" | "gate") || hour_of(x.t1) < 18.0 {
            continue;
        }
        let others: Vec<&SpotStay> = met_by(x)
            .into_iter()
            .filter(|y| {
                !y.duty && y.kind != "stall" && y.kind != "beg" && y.who.id != x.who.id && y.who.town == Some(map_id)
            })
            .collect();
        let Some(y) = others.get(lw_seed(&[f(seed), f(0x77697468)]) as usize % others.len().max(1)) else { continue }; // 'with'
        let pair = pair_of(&x.who, &y.who);
        let ps = lw_seed(&[spot_seed, day, f(text_seed(&pair)), f(0x616e7463)]);
        if met.contains(&pair) {
            continue;
        }
        let (o0, o1) = overlap(x, y);
        if hour_of(o0) < 18.0 && hour_of(o1) >= 18.0 {
            continue; // met before six: a stay over the evening's start
        }
        let r = draw(&[f(seed), f(0x64696365)]); // 'dice'
        let kind = if r < DICE_SHARE {
            Some(("dice", ln::DICE_SCRIPTS))
        } else if r < DICE_SHARE + FLIRT_SHARE && !x.who.guard && !y.who.guard {
            Some(("flirt", ln::FLIRT_SCRIPTS))
        } else {
            None
        };
        if let Some((kind, pool)) = kind {
            met.insert(pair);
            if let Some(script) = pick(pool, ps) {
                layer.lay(Ask::new(kind, &x.who, &y.who, first(x, y), script, ps, o0, o1), &mut antics);
            }
        }
    }

    // one at the spot a round, and one at a time for each of its people: the gate's first, halted for it, then the
    // first in time; the newer kinds only in a round none of the first five took
    let not_gate = |p: &Incident| u8::from(p.kind != "gate");
    dfo_js::sort_by(&mut laid, |p, q| {
        ({ not_gate(p).cmp(&not_gate(q)).then_with(|| order(p.t0 - q.t0)).then_with(|| p.seed.cmp(&q.seed)) }) as i8
            as f64
    });
    dfo_js::sort_by(&mut antics, |p, q| (order(p.t0 - q.t0).then_with(|| p.seed.cmp(&q.seed))) as i8 as f64);
    let mut out: Vec<Incident> = Vec::new();
    for inc in laid {
        if !out.iter().any(|o| o.round == inc.round) {
            out.push(inc);
        }
    }
    for inc in antics {
        let busy_with = out.iter().any(|o| {
            o.round == inc.round
                || (o.t0 < inc.end
                    && inc.t0 < o.end
                    && o.members.iter().any(|m| inc.members.iter().any(|n| n.id == m.id)))
        });
        if !busy_with {
            out.push(inc);
        }
    }
    dfo_js::sort_by(&mut out, |p, q| (order(p.t0 - q.t0).then_with(|| p.seed.cmp(&q.seed))) as i8 as f64);
    out
}

/// A cutpurse's run at one minute: how far from their stand the cutpurse has run, how far behind them the watch
/// runs, and whether either still runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CutpurseRun {
    pub thief: f64,
    pub guard: f64,
    pub running: bool,
}

/// `cutpurseRun(inc, t, perS, speed, reach)`: the run at minute `t`, from the first shout at a frightened run's pace
/// `speed` m/s, `reach` at most (CHASE_M unless the street holds less); the watch catches them CAUGHT_M behind.
pub fn cutpurse_run(inc: &Incident, t: f64, per_s: f64, speed: f64, reach: f64) -> Option<CutpurseRun> {
    if inc.kind != "cutpurse" || !(per_s > 0.0) || t < inc.loud_from || t >= inc.end {
        return None;
    }
    let s = (t - inc.loud_from) / per_s;
    let thief = min(reach, speed * s);
    let guard =
        if inc.guard.is_some() { max(0.0, min(thief - CAUGHT_M, speed * max(0.0, s - 0.6) * 1.15)) } else { 0.0 };
    Some(CutpurseRun {
        thief,
        guard,
        running: thief < reach || (inc.guard.is_some() && guard < thief - CAUGHT_M - 1e-6),
    })
}

/// What a reader knows to fill an incident's lines: the town, the region, places it names, and the stranger's own
/// town where the roads know it (`home`: the gate's and the watch's `{place}`).
#[derive(Clone, Copy, Debug, Default)]
pub struct StirCtx<'a> {
    pub town: Option<&'a str>,
    pub region: Option<&'a str>,
    pub places: &'a [&'a str],
    pub home: Option<&'a str>,
}

/// A line said: who says it, its text, whether shouted, and its place in the script.
#[derive(Clone, Debug, PartialEq)]
pub struct StirSaid<'a> {
    pub who: &'a StirWho,
    pub text: String,
    pub loud: bool,
    pub index: usize,
}

/// `stirLine(inc, t, lineMin, ctx)`: the line an incident is saying at minute `t` (none: gathering, or done).
pub fn stir_line<'a>(inc: &'a Incident, t: f64, line_min: f64, ctx: &StirCtx) -> Option<StirSaid<'a>> {
    if !(line_min > 0.0) || t < inc.from {
        return None;
    }
    let index = ((t - inc.from) / line_min).floor();
    if !(index >= 0.0) {
        return None;
    }
    let index = index as usize;
    let line = inc.script.get(index)?;
    let who = match line.by {
        'g' => inc.guard.as_ref()?,
        'a' => &inc.members[0],
        _ => &inc.members[1],
    };
    let home = ctx.home.filter(|h| !h.is_empty() && (inc.kind == "gate" || inc.kind == "challenge"));
    let place = home.or_else(|| {
        let i = (lw_seed(&[f(inc.seed), f(0x706c6163)]) as usize).checked_rem(ctx.places.len())?; // 'plac'
        ctx.places.get(i).copied()
    });
    let god = inc.god.as_deref().or(if inc.kind == "sermon" { Some(ln::THE_DIVINES) } else { None });
    let text = fill_line(
        line.text,
        &[
            ("town", ctx.town.unwrap_or("")),
            ("region", ctx.region.unwrap_or("")),
            ("place", place.unwrap_or("")),
            ("god", god.unwrap_or("")),
            ("a", first_name_of(&inc.members[0].name)),
            ("b", first_name_of(&inc.members[1].name)),
        ],
    );
    Some(StirSaid { who, text, loud: line.loud, index })
}

/// `stirLoud(inc, t)`: whether minute `t` is in an incident's shouting.
pub fn stir_loud(inc: &Incident, t: f64) -> bool {
    t >= inc.loud_from && t < inc.end
}

/// The plan entry a small voice is said in: its kind, the watch on duty, the patrol's man.
#[derive(Clone, Copy, Debug)]
pub struct VoiceEntry<'a> {
    pub kind: &'a str,
    pub duty: bool,
    pub pair: Option<f64>,
}

/// What a reader knows to fill a small voice: the town, its weather word, places it names.
#[derive(Clone, Copy, Debug, Default)]
pub struct VoiceCtx<'a> {
    pub town: Option<&'a str>,
    pub weather: Option<&'a str>,
    pub places: &'a [&'a str],
}

/// A small voice: its text, and whether it is shouted (`shout`) or sung (`sing`).
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    pub text: String,
    pub kind: &'static str,
}

/// `smallVoice(who, e, t, perS, ctx, fromTavern)`: what one says aloud by themselves at minute `t` in plan entry `e`.
/// The night watch on duty calls the hour, a stall cries its wares by day (a courier the news), a beggar calls, and
/// one who drinks sings on a walk home from the tavern late (`from_tavern`, asked only then). Each now and then, on
/// their own draws of the clock.
pub fn small_voice(
    who: &StirWho,
    e: Option<&VoiceEntry>,
    t: f64,
    per_s: f64,
    ctx: &VoiceCtx,
    from_tavern: impl Fn() -> bool,
) -> Option<Voice> {
    let e = e?;
    if !(per_s > 0.0) {
        return None;
    }
    let up = VOICE_S * per_s;
    let id = f(text_seed(&who.id));
    let tod = ((t % 1440.0) + 1440.0) % 1440.0;
    let hour = (tod / 60.0).floor();
    let day_hour = (t / 60.0).floor();
    let hour_word = WATCH_HOURS.iter().find(|(h, _)| f(*h) == hour).map(|(_, w)| *w);
    let fill = |text: &str, seed: u32| {
        let place = (lw_seed(&[f(seed), f(0x706c6163)]) as usize)
            .checked_rem(ctx.places.len())
            .and_then(|i| ctx.places.get(i).copied());
        fill_line(
            text,
            &[("town", ctx.town.unwrap_or("")), ("hour", hour_word.unwrap_or("")), ("place", place.unwrap_or(""))],
        )
    };
    // a voice every `every` minutes, `share` of them, up `up` at its own minute in it
    let now = |every: f64, share: f64, salt: u32| -> Option<u32> {
        let k = (t / every).floor();
        let seed = lw_seed(&[id, k, f(salt)]);
        if draw(&[f(seed)]) >= share {
            return None;
        }
        let at = k * every + draw(&[f(seed), 1.0]) * max(0.0, every - up);
        (t >= at && t < at + up).then_some(seed)
    };
    let said = |pool: &[&'static str], seed: u32, kind: &'static str| {
        pick(pool, seed).map(|w| Voice { text: fill(w, seed), kind })
    };
    if e.duty && (e.kind == "watch" || e.kind == "post") && e.pair != Some(1.0) && hour_word.is_some() {
        // the first of a pair calls it, the second stands by
        let seed = lw_seed(&[id, day_hour, f(0x63616c6c)]); // 'call'
        if draw(&[f(seed)]) >= CALL_SHARE {
            return None;
        }
        let at = day_hour * 60.0 + draw(&[f(seed), 1.0]) * CALL_SPREAD_MIN;
        if !(t >= at && t < at + up) {
            return None;
        }
        let w = ctx.weather.filter(|w| matches!(*w, "rain" | "thunder" | "snow" | "fog")).unwrap_or("fair");
        return said(keyed(WATCH_CALLS, w).unwrap_or(&[]), seed, "shout");
    }
    let by_day = (8.0..18.0).contains(&hour);
    if e.kind == "stall" && who.job == "courier" && by_day {
        return now(CRY_EVERY_MIN, CRY_SHARE, 0x6e657773).and_then(|s| said(ln::NEWS_CRIES, s, "shout"));
        // 'news'
    }
    if e.kind == "stall" && by_day {
        return now(CRY_EVERY_MIN, CRY_SHARE, 0x63727920).and_then(|s| said(STALL_CRIES, s, "shout"));
        // 'cry '
    }
    if e.kind == "beg" {
        return now(BEG_EVERY_MIN, BEG_SHARE, 0x62656720).and_then(|s| said(BEGGAR_CRIES, s, "shout"));
        // 'beg '
    }
    if e.kind == "walk" && who.drink.unwrap_or(0.0) > SONG_DRINK && (hour >= 21.0 || hour < 3.0) && from_tavern() {
        return now(SONG_EVERY_MIN, SONG_SHARE, 0x736f6e67).and_then(|s| said(DRINKING_SONGS, s, "sing"));
        // 'song'
    }
    None
}
