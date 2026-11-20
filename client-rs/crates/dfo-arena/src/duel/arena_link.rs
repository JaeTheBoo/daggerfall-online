//! What the client holds of the arena online: the relay's words folded into the hall (the queue, an offer, the bout I
//! am sent to, the bouts to watch) and a mirror of a bout the relay runs, in the bout law's own shape, kept on this
//! screen's clock. Ported from `src/net/arena/arenaLink.js`.
use serde::{Deserialize, Serialize};

use super::arena_brain::arena_bout_seed;
use super::arena_law::{ArenaEv, ArenaOut, ArenaSt, Bill, LiveBout, Walk};
use dfo_motor::jsmath;

/// An offer standing in the hall.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HallOffer {
    /// The bout's id.
    pub o: String,
    /// The opponent.
    pub vs: Bill,
    /// Its lapse, this screen's clock.
    pub until: f64,
    /// A casual bout.
    pub casual: bool,
}

/// The bout I am sent to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HallGo {
    /// The bout's id.
    pub o: String,
    /// My side.
    pub side: i64,
    /// The opponent.
    pub vs: Bill,
    /// When the word came.
    pub at: f64,
    /// A casual bout.
    pub casual: bool,
}

/// The hall as the client holds it (`HALL_EMPTY`'s shape).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hall {
    /// The link's socket (the host's).
    pub status: String,
    /// idle, queued, offer or going.
    pub queue: String,
    /// My band.
    pub band: i64,
    /// How many wait.
    pub n: i64,
    /// The offer standing.
    pub offer: Option<HallOffer>,
    /// The bout I am sent to.
    pub go: Option<HallGo>,
    /// The bouts to watch.
    pub live: Vec<LiveBout>,
    /// The relay's last refusal.
    pub said: Option<String>,
    /// When a word was last heard.
    pub heard_at: f64,
}

impl Default for Hall {
    /// `HALL_EMPTY`.
    fn default() -> Self {
        Hall {
            status: "off".into(),
            queue: "idle".into(),
            band: 0,
            n: 0,
            offer: None,
            go: None,
            live: Vec::new(),
            said: None,
            heard_at: 0.0,
        }
    }
}

/// `foldHall`: one hall word folded (`now` this screen's clock, `off` the relay's less mine). Other words leave it.
pub fn fold_hall(s: &Hall, w: Option<&ArenaOut>, now: f64, off: f64) -> Hall {
    let mut s = s.clone();
    match w {
        Some(ArenaOut::Queued { n, band }) => {
            s.queue = "queued".into();
            s.band = *band;
            s.n = *n;
            s.offer = None;
        }
        Some(ArenaOut::QueueOut { m }) => {
            s.queue = "idle".into();
            s.offer = None;
            s.said = Some(m.clone());
        }
        Some(ArenaOut::Offer { o, vs, until, u }) => {
            s.queue = "offer".into();
            s.offer = Some(HallOffer { o: o.clone(), vs: vs.clone(), until: until - off, casual: *u == Some(1) });
            s.said = None;
        }
        Some(ArenaOut::Go { o, side, vs, u }) => {
            s.queue = "going".into();
            s.offer = None;
            s.go = Some(HallGo { o: o.clone(), side: *side, vs: vs.clone(), at: now, casual: *u == Some(1) });
            s.said = None;
        }
        Some(ArenaOut::Live { l }) => s.live = l.clone(),
        _ => return s,
    }
    s.heard_at = now;
    s
}

/// One fighter of a mirrored bout, in the bout law's shape (systems/arena/arenaBout.js BoutFighter).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoutFighter {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its side.
    pub side: i64,
    /// Its whole health.
    pub max_health: i64,
    /// Its health.
    pub health: i64,
    /// Its temper at the yield line, 0..1.
    pub temper: f64,
    /// An AI fighter.
    pub ai: bool,
    /// Its home.
    pub home: String,
    /// Its epithet.
    pub epithet: String,
    /// How it went out.
    pub out: Option<String>,
    /// When.
    pub out_at: f64,
    /// Damage dealt.
    pub dealt: i64,
    /// Blows landed.
    pub hits: i64,
    /// Blows missed.
    pub misses: i64,
    /// Criticals.
    pub crits: i64,
    /// Below the low line said.
    pub low: bool,
    /// Its comeback said.
    pub comeback: bool,
    /// Since when outside the ring.
    pub outside_at: f64,
    /// Fleeing.
    pub fleeing: bool,
    /// On its mark.
    pub at_mark: bool,
    /// When its temper last rolled.
    pub temper_at: f64,
    /// Where it stands.
    pub pos: Option<[f64; 2]>,
}

/// A bout's result in the law's shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoutResult {
    /// The winning side (None a draw).
    pub side: Option<i64>,
    /// How.
    pub how: String,
    /// The winners' ids.
    pub winners: Vec<String>,
    /// The losers' ids.
    pub losers: Vec<String>,
    /// The judges' card (none online).
    pub judges: Option<()>,
}

/// The ring a mirrored bout stands in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoutRing {
    /// Its centre on the ground.
    pub centre: [f64; 2],
    /// Its radius.
    pub radius: f64,
}

/// A mirrored bout, in the bout law's own state shape (systems/arena/arenaBout.js `newBout`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MirrorBout {
    /// Its id.
    pub id: String,
    /// pvp, ladder or exhibition.
    pub kind: String,
    /// Its tier.
    pub tier: i64,
    /// Its label.
    pub label: String,
    /// The fight's limit, ms.
    pub limit_ms: f64,
    /// Its phase.
    pub phase: String,
    /// The phase's start, this screen's clock.
    pub phase_at: f64,
    /// When it began here.
    pub start_at: f64,
    /// The fight's start (NaN none yet).
    pub fight_at: f64,
    /// Its end (NaN none yet).
    pub end_at: f64,
    /// The judges' floor.
    pub judges_floor: f64,
    /// Its ring.
    pub ring: BoutRing,
    /// Its fighters.
    pub fighters: Vec<BoutFighter>,
    /// The last blow (NaN none).
    pub last_blow_at: f64,
    /// The stall said.
    pub stall_said: bool,
    /// The criers.
    pub criers: i64,
    /// The count's number.
    pub count_n: i64,
    /// Its result.
    pub result: Option<BoutResult>,
    /// Its events not yet taken.
    pub events: Vec<ArenaEv>,
}

/// One of the relay's AI fighters of a mirror.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MirrorAi {
    /// Its fighter id.
    pub id: String,
    /// Its index among the AI fighters.
    pub i: i64,
    /// Its mobile.
    pub mobile: i64,
}

/// The mirror of a bout the relay runs (`mirrorOf`'s answer).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mirror {
    /// The bout in the law's shape.
    pub b: MirrorBout,
    /// My fighter id, '' none.
    pub me: String,
    /// pvp, pve or ex.
    pub kind: String,
    /// A ladder bout's tier.
    pub tier: Option<i64>,
    /// A ladder bout's bout.
    pub bout: Option<i64>,
    /// The bout's seed.
    pub seed: u32,
    /// Waiting for its fighters.
    pub waiting: bool,
    /// Void.
    pub void: bool,
    /// The relay's AI fighters.
    pub ai: Vec<MirrorAi>,
    /// Spectators.
    pub spectators: i64,
}

/// How a relay fighter is billed on this screen (systems/arena/arenaFighters.js fighterIdentity).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FighterIdentity {
    /// Its name.
    pub name: Option<String>,
    /// Its home.
    pub home: Option<String>,
    /// Its epithet.
    pub epithet: Option<String>,
}

/// `BOUT_LIMIT_MS`: the bout law's own fight limit.
// shortcut: private copy of src/systems/arena/arenaBout.js:BOUT_LIMIT_MS (owned by module arena), dedupe at merge.
const BOUT_LIMIT_MS: f64 = 3.0 * 60_000.0;

/// `newBout` with `call`'s phase, the fighters given whole.
// shortcut: private copy of src/systems/arena/arenaBout.js:newBout (owned by module arena), dedupe at merge.
fn new_bout(id: &str, kind: &str, fighters: &[BoutFighter], now: f64, limit_ms: f64, tier: i64) -> Option<MirrorBout> {
    if fighters.len() < 2 {
        return None;
    }
    let first = fighters[0].side;
    if fighters.iter().all(|f| f.side == first) {
        return None;
    }
    Some(MirrorBout {
        id: id.into(),
        kind: kind.into(),
        tier,
        label: String::new(),
        limit_ms,
        phase: "call".into(),
        phase_at: now,
        start_at: now,
        fight_at: f64::NAN,
        end_at: f64::NAN,
        judges_floor: 0.0,
        ring: BoutRing { centre: [0.0, 0.0], radius: 14.0 },
        fighters: fighters
            .iter()
            .map(|f| BoutFighter {
                max_health: f.max_health.max(1),
                health: f.health.max(1),
                temper: f.temper.clamp(0.0, 1.0),
                out: None,
                temper_at: now,
                ..f.clone()
            })
            .collect(),
        last_blow_at: f64::NAN,
        stall_said: false,
        criers: 0,
        count_n: 3,
        result: None,
        events: Vec::new(),
    })
}

fn result_of(b: &MirrorBout, side: Option<i64>, how: &str) -> BoutResult {
    BoutResult {
        side,
        how: how.into(),
        winners: match side {
            None => Vec::new(),
            Some(s) => b.fighters.iter().filter(|f| f.side == s).map(|f| f.id.clone()).collect(),
        },
        losers: b.fighters.iter().filter(|f| Some(f.side) != side).map(|f| f.id.clone()).collect(),
        judges: None,
    }
}

/// `mirrorOf`: the mirror from a whole `st` word - `names(i, mobile)` bills the relay's own fighters; `prev` a mirror
/// of the same bout keeps its tallies; `off` the relay's clock less this screen's. None for a bout of fewer than two
/// sides (the bout law refuses one).
pub fn mirror_of(
    st: &ArenaSt,
    now: f64,
    prev: Option<Mirror>,
    off: f64,
    names: impl Fn(i64, i64) -> Option<FighterIdentity>,
) -> Option<Mirror> {
    let seed = arena_bout_seed(&st.o);
    let humans = st.f.iter().filter(|x| x.6 == 0).count() as i64;
    let fighters: Vec<BoutFighter> =
        st.f.iter()
            .enumerate()
            .map(|(k, (id, name, side, hp, max, out, ai, mob, tmp, _, _))| {
                let who = if *ai != 0 { names(k as i64 - humans, *mob) } else { None };
                let who = who.unwrap_or_default();
                BoutFighter {
                    id: id.clone(),
                    name: who.name.unwrap_or_else(|| name.clone()),
                    side: *side,
                    max_health: *max,
                    health: *hp,
                    temper: *tmp as f64 / 100.0,
                    ai: *ai != 0,
                    home: who.home.unwrap_or_default(),
                    epithet: who.epithet.unwrap_or_default(),
                    out: (!out.is_empty()).then(|| out.clone()),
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
                }
            })
            .collect();
    let mut b = match prev.map(|p| p.b).filter(|b| b.id == st.o) {
        Some(b) => b,
        None => {
            let kind = match st.kind.as_str() {
                "pvp" => "pvp",
                "ex" => "exhibition",
                _ => "ladder",
            };
            let lim = if st.lim != 0.0 && !st.lim.is_nan() { st.lim } else { BOUT_LIMIT_MS };
            new_bout(&st.o, kind, &fighters, now, lim, st.tier.unwrap_or(0))?
        }
    };
    b.events.clear();
    for f in &fighters {
        if let Some(m) = b.fighters.iter_mut().find(|x| x.id == f.id) {
            m.name = f.name.clone();
            m.home = f.home.clone();
            m.epithet = f.epithet.clone();
            m.max_health = f.max_health;
            m.health = f.health;
            m.out = f.out.clone();
            m.ai = f.ai;
        }
    }
    let ph = match st.ph.as_str() {
        "wait" => "call",
        "void" => "done",
        p => p,
    };
    if b.phase != ph {
        b.phase = ph.into();
        b.phase_at = st.pa - off;
    }
    if let Some(fa) = st.fa {
        b.fight_at = fa - off;
    }
    if let (Some(r), None) = (&st.res, &b.result) {
        b.result = Some(result_of(&b, r.side, &r.how));
    }
    Some(Mirror {
        me: st.me.clone(),
        kind: st.kind.clone(),
        tier: st.tier,
        bout: st.bout,
        seed,
        waiting: st.ph == "wait",
        void: st.ph == "void",
        ai: st
            .f
            .iter()
            .filter(|x| x.6 != 0)
            .enumerate()
            .map(|(i, x)| MirrorAi { id: x.0.clone(), i: i as i64, mobile: x.7 })
            .collect(),
        spectators: st.sp,
        b,
    })
}

const PHASE_EVENTS: [&str; 8] = ["call", "walk", "count", "fight", "end", "verdict", "heal", "done"];
const OUT_EVENTS: [&str; 3] = ["yield", "fall", "ringout"];

/// `mirrorEvents`: the relay's events moved onto this screen's clock (`clock` the offset, learned from each - None
/// before the first) and onto the mirror; handed back to be heard.
pub fn mirror_events(m: Option<&mut Mirror>, events: &[ArenaEv], now: f64, clock: &mut Option<f64>) -> Vec<ArenaEv> {
    let mut out = Vec::new();
    let Some(m) = m else { return out };
    let b = &mut m.b;
    for e0 in events {
        let off = match *clock {
            None => e0.at - now,
            Some(c) => jsmath::max(e0.at - now, c - 5.0),
        };
        *clock = Some(off);
        let at = e0.at - off;
        let mut e = e0.clone();
        e.at = at;
        if PHASE_EVENTS.contains(&e.k.as_str()) && b.phase != e.k {
            b.phase = e.k.clone();
            b.phase_at = at;
        }
        if e.k == "fight" {
            b.fight_at = at;
            b.last_blow_at = at;
        }
        let side = e.side.flatten();
        let how = e.how.clone().unwrap_or_default();
        if e.k == "end" {
            b.end_at = at;
            if b.result.is_none() {
                b.result = Some(result_of(b, side, &how));
            }
        }
        if e.k == "verdict" && b.result.is_none() {
            b.result = Some(result_of(b, side, &how));
        }
        if OUT_EVENTS.contains(&e.k.as_str()) {
            if let Some(f) = b.fighters.iter_mut().find(|x| Some(&x.id) == e.a.as_ref()) {
                if f.out.is_none() {
                    f.out = Some(e.k.clone());
                    f.out_at = at;
                }
            }
        }
        if e.k == "hit" {
            if let Some(f) = b.fighters.iter_mut().find(|x| Some(&x.id) == e.a.as_ref()) {
                f.dealt += e.dmg.unwrap_or(0);
                f.hits += 1;
            }
            b.last_blow_at = at;
        }
        if e.k == "miss" {
            if let Some(f) = b.fighters.iter_mut().find(|x| Some(&x.id) == e.a.as_ref()) {
                f.misses += 1;
            }
        }
        out.push(e);
    }
    out
}

/// `mirrorHealth`: the `hp` word on the mirror; my own `[health, max]` when I fight.
pub fn mirror_health(m: Option<&mut Mirror>, h: &[(String, i64, i64)]) -> Option<[i64; 2]> {
    let m = m?;
    let mut mine = None;
    for (id, hp, max) in h {
        if let Some(f) = m.b.fighters.iter_mut().find(|x| &x.id == id) {
            f.health = *hp;
            f.max_health = *max;
        }
        if *id == m.me {
            mine = Some([*hp, *max]);
        }
    }
    mine
}

/// `walkAt`: an AI fighter's place at `now` (this screen's clock) from its last walk word.
pub fn walk_at(mv: &Walk, now: f64, off: f64) -> [f64; 2] {
    if mv.v.is_nan() || mv.v <= 0.0 {
        return [mv.x, mv.z];
    }
    let len = jsmath::hypot2(mv.tx - mv.x, mv.tz - mv.z);
    if len < 1e-6 {
        return [mv.tx, mv.tz];
    }
    let along = jsmath::min(len, (jsmath::max(0.0, now - (mv.at - off)) / 1000.0) * mv.v);
    [mv.x + ((mv.tx - mv.x) / len) * along, mv.z + ((mv.tz - mv.z) / len) * along]
}

/// `walkDone`: the walk is over at `now`.
pub fn walk_done(mv: &Walk, now: f64, off: f64) -> bool {
    mv.v.is_nan()
        || mv.v <= 0.0
        || (jsmath::max(0.0, now - (mv.at - off)) / 1000.0) * mv.v >= jsmath::hypot2(mv.tx - mv.x, mv.tz - mv.z)
}

/// A verdict a relay's word says: the winning side (None a draw).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    /// The side.
    pub side: Option<i64>,
}

/// `verdictOfWord`: the verdict a whole `st`'s result or an `ev` word's end or verdict says, or None.
pub fn verdict_of_word(w: Option<&ArenaOut>) -> Option<Verdict> {
    match w? {
        ArenaOut::St(st) => st.res.as_ref().map(|r| Verdict { side: r.side }),
        ArenaOut::Ev { e } => {
            e.iter().find(|x| x.k == "end" || x.k == "verdict").map(|x| Verdict { side: x.side.flatten() })
        }
        _ => None,
    }
}
