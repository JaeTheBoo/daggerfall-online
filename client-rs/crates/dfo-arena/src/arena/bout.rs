//! The bout law (`src/systems/arena/arenaBout.js`): every bout on the sand - its phases (call, walk, count, fight, end,
//! verdict, heal, done), how it ends (yield, fall, ring-out, the judges), the events it raises for the crowd, the
//! Herald and the HUD, and the purse the crowd's favour moves. Pure: `now` handed to every call, the dice to the one
//! that rolls.

use super::js;
use dfo_motor::jsmath;
use serde::{Deserialize, Serialize};

/// `BOUT_PHASES`, in order.
pub const BOUT_PHASES: [&str; 8] = ["call", "walk", "count", "fight", "end", "verdict", "heal", "done"];
/// `CALL_BEAT_MS`.
pub const CALL_BEAT_MS: f64 = 1600.0;
/// `WALK_MAX_MS`.
pub const WALK_MAX_MS: f64 = 9000.0;
/// `COUNT_MS` (the duel's countdown, `DUEL_COUNTDOWN_MS`).
pub const COUNT_MS: f64 = 3000.0;
/// `BOUT_LIMIT_MS`.
pub const BOUT_LIMIT_MS: f64 = 180_000.0;
/// `END_HOLD_MS`.
pub const END_HOLD_MS: f64 = 1500.0;
/// `VERDICT_MS`.
pub const VERDICT_MS: f64 = 4500.0;
/// `HEAL_HOLD_MS` (the duel's `DUEL_HEAL_HOLD_MS`).
pub const HEAL_HOLD_MS: f64 = 2000.0;
/// `YIELD_SHARE`.
pub const YIELD_SHARE: f64 = 0.15;
/// `STALL_MS`.
pub const STALL_MS: f64 = 8000.0;
/// `RING_SLACK_M` (the duel's `DUEL_OUT_SLACK_M`).
pub const RING_SLACK_M: f64 = 4.0;
/// `RING_OUT_MS` (the duel's `DUEL_OUT_MS`).
pub const RING_OUT_MS: f64 = 2000.0;
/// `FLEE_MS`.
pub const FLEE_MS: f64 = 1500.0;
/// `KNOCKDOWN_SHARE`.
pub const KNOCKDOWN_SHARE: f64 = 0.25;
/// `COMEBACK_LOW`.
pub const COMEBACK_LOW: f64 = 0.35;
/// `TEMPER_EVERY_MS`.
pub const TEMPER_EVERY_MS: f64 = 1000.0;
/// `TEMPER_ROLL`.
pub const TEMPER_ROLL: f64 = 0.45;

#[allow(clippy::manual_clamp)] // JS's ternaries, kept as written
fn clamp01(x: f64) -> f64 {
    if x < 0.0 {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

/// A fighter as a new bout is handed it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FighterSpec {
    /// Its id.
    pub id: String,
    /// Its name (the id when none).
    pub name: Option<String>,
    /// Its side.
    pub side: f64,
    /// Its whole health.
    pub max_health: f64,
    /// Its health now (whole when none).
    pub health: Option<f64>,
    /// Its temper (0.5 when none).
    pub temper: Option<f64>,
    /// An AI (true unless `false`).
    pub ai: Option<bool>,
    /// Its home.
    pub home: Option<String>,
    /// Its epithet.
    pub epithet: Option<String>,
}

/// A fighter of a bout (`BoutFighter`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct BoutFighter {
    pub id: String,
    pub name: String,
    pub side: i64,
    pub max_health: i64,
    pub health: i64,
    pub temper: f64,
    pub ai: bool,
    pub home: String,
    pub epithet: String,
    /// How it went out ('yield', 'fall', 'ringout'), or none.
    pub out: Option<&'static str>,
    pub out_at: f64,
    pub dealt: i64,
    pub hits: i64,
    pub misses: i64,
    pub crits: i64,
    pub low: bool,
    pub comeback: bool,
    pub outside_at: f64,
    pub fleeing: bool,
    pub at_mark: bool,
    pub temper_at: f64,
    pub pos: Option<[f64; 2]>,
}

/// An event the bout raises (`BoutEvent`): `k` its kind, `at` its moment, the rest as the kind carries.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BoutEvent {
    /// The kind ('call', 'crier', 'walk', 'count', 'fight', 'hit', ...).
    pub k: String,
    /// When.
    pub at: f64,
    /// The fighter it is of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<String>,
    /// The fighter struck.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<String>,
    /// The damage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dmg: Option<i64>,
    /// The count's number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<i64>,
    /// The winning side (`Some(None)` none: a draw).
    #[serde(default, skip_serializing_if = "Option::is_none", with = "opt_null")]
    pub side: Option<Option<i64>>,
    /// How it ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
}
/// `Option<Option<T>>` as a field that may be missing, null or a value.
mod opt_null {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(v: &Option<Option<i64>>, s: S) -> Result<S::Ok, S::Error> {
        v.as_ref().and_then(|x| x.as_ref()).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Option<i64>>, D::Error> {
        Ok(Some(Option::<i64>::deserialize(d)?))
    }
}
impl BoutEvent {
    fn new(k: &str, at: f64) -> Self {
        BoutEvent { k: k.into(), at, ..Default::default() }
    }
}

/// The ring on the ground: its centre `[x, z]` and radius.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ring {
    /// Its centre.
    pub centre: [f64; 2],
    /// Its radius, metres.
    pub radius: f64,
}

/// A side's tallies for the judges.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct Tally {
    pub side: i64,
    pub dealt: i64,
    pub hits: i64,
    pub misses: i64,
    #[serde(default)]
    pub standing: bool,
}

/// A bout's result.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BoutResult {
    /// The winning side, or none (a draw).
    pub side: Option<i64>,
    /// How it ended.
    pub how: String,
    /// The winners' ids.
    pub winners: Vec<String>,
    /// The losers' ids.
    pub losers: Vec<String>,
    /// The judges' tallies, at time.
    pub judges: Option<Vec<Tally>>,
}

/// A bout (`newBout`'s state).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct Bout {
    pub id: String,
    pub kind: String,
    pub tier: f64,
    pub label: String,
    pub limit_ms: f64,
    pub phase: &'static str,
    pub phase_at: f64,
    pub start_at: f64,
    pub fight_at: f64,
    pub end_at: f64,
    pub judges_floor: f64,
    pub ring: Ring,
    pub fighters: Vec<BoutFighter>,
    pub last_blow_at: f64,
    pub stall_said: bool,
    pub criers: usize,
    pub count_n: i64,
    pub result: Option<BoutResult>,
    pub events: Vec<BoutEvent>,
}

/// `newBout`'s options.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewBout {
    /// The bout's id.
    pub id: String,
    /// 'exhibition', 'ladder', 'champion', 'grand', 'melee'.
    #[serde(default = "exhibition")]
    pub kind: String,
    /// Its fighters.
    pub fighters: Vec<FighterSpec>,
    /// Its ring.
    pub ring: Ring,
    /// Now.
    pub now: f64,
    /// The fight's limit.
    #[serde(default = "limit")]
    pub limit_ms: f64,
    /// The tier.
    #[serde(default)]
    pub tier: f64,
    /// The label.
    #[serde(default)]
    pub label: String,
    /// A player's side must have dealt this share of its opponents' health to win on the judges' card.
    #[serde(default)]
    pub judges_floor: f64,
}
fn exhibition() -> String {
    "exhibition".into()
}
fn limit() -> f64 {
    BOUT_LIMIT_MS
}

/// `newBout(o)`: a new bout in its call; an error when it lacks two fighters or two sides.
pub fn new_bout(o: &NewBout) -> Result<Bout, &'static str> {
    if o.fighters.len() < 2 {
        return Err("arenaBout: a bout needs two fighters");
    }
    let raw_sides: std::collections::HashSet<u64> = o.fighters.iter().map(|f| f.side.to_bits()).collect();
    if raw_sides.len() < 2 {
        return Err("arenaBout: a bout needs two sides");
    }
    let now = o.now;
    let jf = o.judges_floor;
    let mut b = Bout {
        id: o.id.clone(),
        kind: o.kind.clone(),
        tier: o.tier,
        label: o.label.clone(),
        limit_ms: o.limit_ms,
        phase: "call",
        phase_at: now,
        start_at: now,
        fight_at: f64::NAN,
        end_at: f64::NAN,
        judges_floor: if jf.is_finite() && jf > 0.0 { jf.min(1.0) } else { 0.0 },
        ring: o.ring.clone(),
        fighters: o
            .fighters
            .iter()
            .map(|f| BoutFighter {
                id: f.id.clone(),
                name: f.name.clone().unwrap_or_else(|| f.id.clone()),
                side: i64::from(super::ladder::to_i32(f.side)),
                max_health: 1.max(i64::from(super::ladder::to_i32(f.max_health))),
                health: 1.max(i64::from(super::ladder::to_i32(f.health.unwrap_or(f.max_health)))),
                temper: clamp01(f.temper.unwrap_or(0.5)),
                ai: f.ai != Some(false),
                home: f.home.clone().unwrap_or_default(),
                epithet: f.epithet.clone().unwrap_or_default(),
                out: None,
                out_at: f64::NAN,
                dealt: 0,
                hits: 0,
                misses: 0,
                crits: 0,
                low: false,
                comeback: false,
                outside_at: f64::NAN,
                fleeing: false,
                at_mark: false,
                temper_at: now,
                pos: None,
            })
            .collect(),
        last_blow_at: f64::NAN,
        stall_said: false,
        criers: 0,
        count_n: 3,
        result: None,
        events: Vec::new(),
    };
    b.events.push(BoutEvent::new("call", now));
    Ok(b)
}

/// `takeBoutEvents(b)`: the events raised since the last take, in order.
pub fn take_bout_events(b: &mut Bout) -> Vec<BoutEvent> {
    std::mem::take(&mut b.events)
}

fn fighter_ix(b: &Bout, id: &str) -> Option<usize> {
    b.fighters.iter().position(|f| f.id == id)
}
/// `boutFighter(b, id)`.
pub fn bout_fighter<'a>(b: &'a Bout, id: &str) -> Option<&'a BoutFighter> {
    b.fighters.iter().find(|f| f.id == id)
}
/// `standingSides(b)`: the sides still standing, in the order their first fighter stands.
pub fn standing_sides(b: &Bout) -> Vec<i64> {
    let mut out = Vec::new();
    for f in b.fighters.iter().filter(|f| f.out.is_none()) {
        if !out.contains(&f.side) {
            out.push(f.side);
        }
    }
    out
}
/// `boutLive(b)`.
pub fn bout_live(b: &Bout) -> bool {
    b.phase == "fight"
}
/// `boutBefore(b)`.
pub fn bout_before(b: &Bout) -> bool {
    matches!(b.phase, "call" | "walk" | "count")
}
/// `boutOver(b)`.
pub fn bout_over(b: &Bout) -> bool {
    matches!(b.phase, "end" | "verdict" | "heal" | "done")
}
/// `boutTimeLeft(b, now)`: the fight's time left, ms.
pub fn bout_time_left(b: &Bout, now: f64) -> f64 {
    if b.phase == "fight" {
        return 0f64.max(b.fight_at + b.limit_ms - now);
    }
    if bout_before(b) {
        return b.limit_ms;
    }
    if b.fight_at.is_finite() && b.end_at.is_finite() {
        0f64.max(b.fight_at + b.limit_ms - b.end_at)
    } else {
        0.0
    }
}
/// `callMs(b)`.
pub fn call_ms(b: &Bout) -> f64 {
    CALL_BEAT_MS * (1 + b.fighters.len()) as f64
}

fn enter(b: &mut Bout, phase: &'static str, now: f64, e: BoutEvent) {
    b.phase = phase;
    b.phase_at = now;
    b.events.push(BoutEvent { k: phase.into(), at: now, ..e });
}

/// `boutAtMarks(b, id, now)`: the fighter's mark is reached; the count starts when every fighter stands on theirs.
pub fn bout_at_marks(b: &mut Bout, id: &str, now: f64) -> bool {
    let Some(i) = fighter_ix(b, id) else { return false };
    if b.phase != "walk" {
        return false;
    }
    b.fighters[i].at_mark = true;
    if b.fighters.iter().all(|x| x.at_mark) {
        b.count_n = 3;
        enter(b, "count", now, BoutEvent { n: Some(3), ..Default::default() });
    }
    true
}

/// `boutTick(b, now, rng)`: the clock's work. `rng` the dice for the tempers.
pub fn bout_tick(b: &mut Bout, now: f64, rng: &mut dyn FnMut() -> f64) {
    let t = now - b.phase_at;
    match b.phase {
        "call" => {
            let due = (b.fighters.len() as f64).min((t / CALL_BEAT_MS).floor());
            while (b.criers as f64) < due {
                let id = b.fighters[b.criers].id.clone();
                b.criers += 1;
                b.events.push(BoutEvent { a: Some(id), ..BoutEvent::new("crier", now) });
            }
            if t >= call_ms(b) {
                enter(b, "walk", now, BoutEvent::default());
            }
        }
        "walk" => {
            if t >= WALK_MAX_MS {
                b.count_n = 3;
                enter(b, "count", now, BoutEvent { n: Some(3), ..Default::default() });
            }
        }
        "count" => {
            let n = 3.0 - (t / (COUNT_MS / 3.0)).floor();
            if n >= 1.0 && n < b.count_n as f64 {
                b.count_n = n as i64;
                b.events.push(BoutEvent { n: Some(n as i64), ..BoutEvent::new("count", now) });
            }
            if t >= COUNT_MS {
                b.fight_at = now;
                b.last_blow_at = now;
                for f in &mut b.fighters {
                    f.temper_at = now;
                    f.outside_at = f64::NAN;
                }
                enter(b, "fight", now, BoutEvent::default());
            }
        }
        "fight" => fight_tick(b, now, rng),
        "end" => {
            if t >= END_HOLD_MS {
                let (side, how) = match &b.result {
                    Some(r) => (r.side, r.how.clone()),
                    None => (None, String::new()),
                };
                enter(b, "verdict", now, BoutEvent { side: Some(side), how: Some(how), ..Default::default() });
            }
        }
        "verdict" if t >= VERDICT_MS => enter(b, "heal", now, BoutEvent::default()),
        "heal" if t >= HEAL_HOLD_MS => enter(b, "done", now, BoutEvent::default()),
        _ => {}
    }
}

fn share(f: &BoutFighter) -> f64 {
    if f.max_health > 0 {
        clamp01(f.health as f64 / f.max_health as f64)
    } else {
        0.0
    }
}
/// `fighterShare(f)`: a fighter's share of health (0..1).
pub fn fighter_share(f: &BoutFighter) -> f64 {
    share(f)
}

fn fight_tick(b: &mut Bout, now: f64, rng: &mut dyn FnMut() -> f64) {
    if !b.stall_said && now - b.last_blow_at >= STALL_MS {
        b.stall_said = true;
        b.events.push(BoutEvent::new("stall", now));
    }
    for i in 0..b.fighters.len() {
        if b.fighters[i].out.is_some() {
            continue;
        }
        if let Some(p) = b.fighters[i].pos {
            let d = jsmath::hypot2(p[0] - b.ring.centre[0], p[1] - b.ring.centre[1]);
            let f = &mut b.fighters[i];
            if d > b.ring.radius + RING_SLACK_M {
                if !f.outside_at.is_finite() {
                    f.outside_at = now;
                }
                if now - f.outside_at >= RING_OUT_MS {
                    out(b, i, "ringout", now);
                    continue;
                }
            } else if d > b.ring.radius {
                if !f.outside_at.is_finite() {
                    f.outside_at = now;
                }
                if !f.fleeing && now - f.outside_at >= FLEE_MS {
                    f.fleeing = true;
                    let id = f.id.clone();
                    b.events.push(BoutEvent { a: Some(id), ..BoutEvent::new("flee", now) });
                }
            } else {
                f.outside_at = f64::NAN;
                f.fleeing = false;
            }
        }
        let f = &mut b.fighters[i];
        if f.ai && share(f) <= YIELD_SHARE && now - f.temper_at >= TEMPER_EVERY_MS {
            f.temper_at = now;
            if ai_yields(f.temper, share(f), rng) {
                out(b, i, "yield", now);
            }
        }
    }
    if b.phase == "fight" && now - b.fight_at >= b.limit_ms {
        time_up(b, now);
    }
}

/// `aiYields(temper, healthShare, rng)`: an AI's temper at the yield line.
pub fn ai_yields(temper: f64, health_share: f64, rng: &mut dyn FnMut() -> f64) -> bool {
    // NaN in either never yields: the JS's `!(x <= y)` guards
    if health_share.is_nan() || health_share > YIELD_SHARE || temper.is_nan() || temper <= 0.0 {
        return false;
    }
    rng() < clamp01(temper) * TEMPER_ROLL
}

fn out(b: &mut Bout, i: usize, how: &'static str, now: f64) {
    if b.fighters[i].out.is_some() {
        return;
    }
    b.fighters[i].out = Some(how);
    b.fighters[i].out_at = now;
    let id = b.fighters[i].id.clone();
    b.events.push(BoutEvent { a: Some(id), ..BoutEvent::new(how, now) });
    let left = standing_sides(b);
    if left.len() <= 1 {
        finish(b, left.first().copied(), how, now, None);
    }
}

fn finish(b: &mut Bout, side: Option<i64>, how: &str, now: f64, judges: Option<Vec<Tally>>) {
    if b.result.is_some() {
        return;
    }
    let winners = match side {
        None => Vec::new(),
        Some(s) => b.fighters.iter().filter(|f| f.side == s).map(|f| f.id.clone()).collect(),
    };
    let losers = b.fighters.iter().filter(|f| Some(f.side) != side).map(|f| f.id.clone()).collect();
    b.result = Some(BoutResult { side, how: how.into(), winners, losers, judges });
    b.end_at = now;
    enter(b, "end", now, BoutEvent { side: Some(side), how: Some(how.into()), ..Default::default() });
}

/// `judgeBout(sides)`: the best side by damage dealt, then hits, then fewest misses; `None` a draw.
pub fn judge_bout(sides: &[Tally]) -> Option<i64> {
    // CLIENT-DECIDES: the judges' verdict of an offline bout at its time limit.
    let mut ranked = sides.to_vec();
    ranked.sort_by(|x, y| y.dealt.cmp(&x.dealt).then(y.hits.cmp(&x.hits)).then(x.misses.cmp(&y.misses)));
    let a = ranked.first()?;
    if let Some(c) = ranked.get(1) {
        if a.dealt == c.dealt && a.hits == c.hits && a.misses == c.misses {
            return None;
        }
    }
    Some(a.side)
}
/// `boutTallies(b)`: each side's tallies, in the order the sides first appear.
pub fn bout_tallies(b: &Bout) -> Vec<Tally> {
    let mut by: Vec<Tally> = Vec::new();
    for f in &b.fighters {
        let t = match by.iter_mut().find(|t| t.side == f.side) {
            Some(t) => t,
            None => {
                by.push(Tally { side: f.side, dealt: 0, hits: 0, misses: 0, standing: false });
                by.last_mut().expect("just pushed")
            }
        };
        t.dealt += f.dealt;
        t.hits += f.hits;
        t.misses += f.misses;
        t.standing = t.standing || f.out.is_none();
    }
    by
}
fn time_up(b: &mut Bout, now: f64) {
    b.events.push(BoutEvent::new("timeout", now));
    let tallies: Vec<Tally> = bout_tallies(b).into_iter().filter(|t| t.standing).collect();
    let mut side = judge_bout(&tallies);
    if b.judges_floor > 0.0 {
        if let Some(s) = side {
            if b.fighters.iter().any(|f| f.side == s && !f.ai) {
                let theirs: i64 = b.fighters.iter().filter(|f| f.side != s).map(|f| f.max_health).sum();
                let dealt = tallies.iter().find(|t| t.side == s).map_or(0, |t| t.dealt);
                if (dealt as f64) < b.judges_floor * theirs as f64 {
                    let ai: Vec<Tally> = tallies
                        .iter()
                        .filter(|t| !b.fighters.iter().any(|f| f.side == t.side && !f.ai))
                        .cloned()
                        .collect();
                    side = if ai.is_empty() { None } else { judge_bout(&ai) };
                }
            }
        }
    }
    finish(b, side, "judges", now, Some(tallies));
}

/// A blow landed (`boutHit`'s argument).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Blow {
    /// The striker.
    pub from: String,
    /// The struck.
    pub to: String,
    /// The damage (already applied).
    pub dmg: f64,
    /// The struck's health after it, when the game knows it.
    pub health: Option<f64>,
    /// A critical strike.
    #[serde(default)]
    pub crit: bool,
    /// When.
    pub now: f64,
}
/// `boutHit(b, blow)`: a blow landed; raises hit, crit, knockdown and comeback. False when it counts nothing.
pub fn bout_hit(b: &mut Bout, blow: &Blow) -> bool {
    if !bout_live(b) {
        return false;
    }
    let (Some(ai), Some(ti)) = (fighter_ix(b, &blow.from), fighter_ix(b, &blow.to)) else { return false };
    if ai == ti
        || b.fighters[ai].out.is_some()
        || b.fighters[ti].out.is_some()
        || b.fighters[ai].side == b.fighters[ti].side
    {
        return false;
    }
    let dn = if blow.dmg.is_nan() { 0.0 } else { blow.dmg };
    let d = 0f64.max(js::round(dn));
    if d.is_nan() || d <= 0.0 {
        return false;
    }
    let d = d as i64;
    let now = blow.now;
    let was = share(&b.fighters[ti]);
    {
        let t = &mut b.fighters[ti];
        t.health = match blow.health {
            Some(h) if h.is_finite() => 0.max(t.max_health.min(js::round(h) as i64)),
            _ => 0.max(t.health - d),
        };
    }
    let (aid, tid) = (b.fighters[ai].id.clone(), b.fighters[ti].id.clone());
    b.fighters[ai].dealt += d;
    b.fighters[ai].hits += 1;
    b.last_blow_at = now;
    b.stall_said = false;
    let ev = |k: &str| BoutEvent { a: Some(aid.clone()), b: Some(tid.clone()), ..BoutEvent::new(k, now) };
    b.events.push(BoutEvent { dmg: Some(d), ..ev("hit") });
    if blow.crit {
        b.fighters[ai].crits += 1;
        b.events.push(BoutEvent { dmg: Some(d), ..ev("crit") });
    }
    let now2 = share(&b.fighters[ti]);
    if d as f64 >= b.fighters[ti].max_health as f64 * KNOCKDOWN_SHARE || (was > YIELD_SHARE && now2 <= YIELD_SHARE) {
        b.events.push(ev("knockdown"));
    }
    if now2 <= COMEBACK_LOW {
        b.fighters[ti].low = true;
    }
    let a = &b.fighters[ai];
    if a.low && !a.comeback && share(a) >= now2 {
        b.fighters[ai].comeback = true;
        b.events.push(BoutEvent { a: Some(aid), ..BoutEvent::new("comeback", now) });
    }
    true
}

/// `boutMiss(b, { from, now })`: a blow that missed - the judges' third count.
pub fn bout_miss(b: &mut Bout, from: &str, now: f64) -> bool {
    if !bout_live(b) {
        return false;
    }
    let Some(i) = fighter_ix(b, from) else { return false };
    if b.fighters[i].out.is_some() {
        return false;
    }
    b.fighters[i].misses += 1;
    let id = b.fighters[i].id.clone();
    b.events.push(BoutEvent { a: Some(id), ..BoutEvent::new("miss", now) });
    true
}

/// `boutFell(b, id, now)`: the fighter reached the 1 HP floor - down.
pub fn bout_fell(b: &mut Bout, id: &str, now: f64) -> bool {
    if !bout_live(b) {
        return false;
    }
    let Some(i) = fighter_ix(b, id) else { return false };
    if b.fighters[i].out.is_some() {
        return false;
    }
    b.fighters[i].health = b.fighters[i].health.min(1);
    out(b, i, "fall", now);
    true
}

/// `boutYield(b, id, now)`: a yield by choice - `None` taken, else the refusal ('not-live', 'early').
pub fn bout_yield(b: &mut Bout, id: &str, now: f64) -> Option<&'static str> {
    let i = fighter_ix(b, id);
    let Some(i) = i.filter(|&i| bout_live(b) && b.fighters[i].out.is_none()) else { return Some("not-live") };
    if share(&b.fighters[i]) > YIELD_SHARE {
        return Some("early");
    }
    out(b, i, "yield", now);
    None
}

/// `boutPos(b, id, xz)`: where a fighter stands now (the ring's frame).
pub fn bout_pos(b: &mut Bout, id: &str, xz: Option<[f64; 2]>) -> bool {
    let Some(i) = fighter_ix(b, id) else { return false };
    let Some(xz) = xz.filter(|p| p[0].is_finite() && p[1].is_finite()) else { return false };
    b.fighters[i].pos = Some(xz);
    true
}

/// `boutHealth(b, id, health)`: a fighter's health set from the game.
pub fn bout_health(b: &mut Bout, id: &str, health: f64) -> bool {
    let Some(i) = fighter_ix(b, id) else { return false };
    let h = if health.is_nan() { 0.0 } else { js::round(health) };
    let f = &mut b.fighters[i];
    f.health = 0f64.max((f.max_health as f64).min(h)) as i64;
    true
}

/// `PURSE_FAVOUR_MAX`.
pub const PURSE_FAVOUR_MAX: f64 = 0.5;
/// `PURSE_FAVOUR_MIN`.
pub const PURSE_FAVOUR_MIN: f64 = -0.25;
/// `boutPurse(base, favour)`: the purse raised or cut by the crowd's favour, whole gold.
pub fn bout_purse(base: f64, favour: f64) -> f64 {
    // CLIENT-DECIDES: an offline bout's purse, by the crowd's favour.
    let fv = if favour.is_nan() { 0.0 } else { favour };
    let f = (-1f64).max(1f64.min(fv));
    let k = 1.0 + if f >= 0.0 { f * PURSE_FAVOUR_MAX } else { -f * PURSE_FAVOUR_MIN };
    let b = if base.is_nan() { 0.0 } else { base };
    0f64.max(js::round(b * k))
}

fn join_names(names: Vec<&str>) -> String {
    match names.len() {
        0 => String::new(),
        1 => names[0].to_string(),
        n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
    }
}
/// `sideNames(b, side)`: a side's fighters' names, joined ("Aldo and Bran").
pub fn side_names(b: &Bout, side: Option<i64>) -> String {
    join_names(b.fighters.iter().filter(|f| Some(f.side) == side).map(|f| f.name.as_str()).collect())
}
/// `otherNames(b, side)`: every fighter not on `side`, joined.
pub fn other_names(b: &Bout, side: Option<i64>) -> String {
    join_names(b.fighters.iter().filter(|f| Some(f.side) != side).map(|f| f.name.as_str()).collect())
}
