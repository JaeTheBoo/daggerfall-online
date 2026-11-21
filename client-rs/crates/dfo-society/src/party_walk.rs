//! Group travel where the leader drives (`src/systems/party/partyWalk.js`): the leader's Overworld walk on their pose
//! (`tw`), a member's stop (`ts`), and each side's next step. A member's yes or no is local and rides nothing.
//!
//! CLIENT-DECIDES: the leader's client halts the walk on a member's stop (src/systems/party/partyWalk.js:161 `leaderMustHalt`,
//! src/systems/party/partyWalk.js:139 `leaderWalkStep`). The relay should own the halt.

use serde::{Deserialize, Serialize};

/// How near the leader a member stands to be asked (m).
pub const PARTY_WALK_RADIUS_M: f64 = 60.0;
/// How long a round is asked about (ms).
pub const PARTY_WALK_ASK_MS: f64 = 30_000.0;
/// How long the leader's last walk is believed without a pose to say it (ms).
pub const PARTY_WALK_GRACE_MS: f64 = 10_000.0;
/// How long a halted walk waits to be taken up again (ms).
pub const PARTY_WALK_HALT_MS: f64 = 5.0 * 60_000.0;
/// How far past the walk's clock a member's stop may stand and still halt the party (ms).
pub const PARTY_WALK_TS_SKEW_MS: f64 = 30_000.0;
/// The stops that say a journey cannot run as the traveller is.
pub const WALK_BALKS: [&str; 5] = ["health", "fatigue", "stuck", "blocked", "ocean"];

/// The leader's walk as their pose carries it: the destination pixel, a spot's own point (natives), the round's
/// stamp, the moment it (re)set out, and the moment it halted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Walk {
    pub x: f64,
    pub y: f64,
    pub at: f64,
    pub go: f64,
    #[serde(default)]
    pub h: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sx: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sz: Option<f64>,
}

/// A walk's destination: a map pixel and, for a spot, its point (natives).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkDest {
    pub pixel: (f64, f64),
    pub point: Option<(f64, f64)>,
}

/// A live journey's destination: its pixel and whether it is a spot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JourneyDest {
    pub x: f64,
    pub y: f64,
    pub spot: bool,
}

fn round(v: f64) -> f64 {
    dfo_sheet::js::round(v)
}

/// `walkHaltLapsed(tw, now)`: halted and waited past PARTY_WALK_HALT_MS.
pub fn walk_halt_lapsed(tw: Option<&Walk>, now: f64) -> bool {
    tw.and_then(|t| t.h).is_some_and(|h| now - h > PARTY_WALK_HALT_MS)
}

/// `walkOf(dest, at)`.
pub fn walk_of(dest: &WalkDest, at: f64) -> Walk {
    let at = round(at);
    Walk {
        x: dest.pixel.0,
        y: dest.pixel.1,
        at,
        go: at,
        h: None,
        sx: dest.point.map(|p| round(p.0)),
        sz: dest.point.map(|p| round(p.1)),
    }
}

/// `sameWalkDest(tw, d, anyKind)`.
pub fn same_walk_dest(tw: Option<&Walk>, d: Option<&JourneyDest>, any_kind: bool) -> bool {
    match (tw, d) {
        (Some(tw), Some(d)) => tw.x == d.x && tw.y == d.y && (any_kind || tw.sx.is_some() == d.spot),
        _ => false,
    }
}

/// `walkBegin(prev, dest, now, gathered)`: the walk taken up again or re-aimed, a new round, or none.
pub fn walk_begin(prev: Option<&Walk>, dest: &WalkDest, now: f64, gathered: f64) -> Option<Walk> {
    let live = if walk_halt_lapsed(prev, now) { None } else { prev };
    let jd = JourneyDest { x: dest.pixel.0, y: dest.pixel.1, spot: dest.point.is_some() };
    if let Some(live) = live.filter(|l| same_walk_dest(Some(l), Some(&jd), false)) {
        let moved = dest.point.is_some_and(|p| Some(round(p.0)) != live.sx || Some(round(p.1)) != live.sz);
        if live.h.is_none() && !moved {
            return Some(live.clone());
        }
        let mut w = Walk { go: round(now), h: None, ..live.clone() };
        if let Some(p) = dest.point {
            w.sx = Some(round(p.0));
            w.sz = Some(round(p.1));
        }
        return Some(w);
    }
    (gathered > 0.0).then(|| walk_of(dest, now))
}

/// The leader's step: the walk as it stands now (none: over) and whether my journey must stop.
#[derive(Clone, Debug, PartialEq)]
pub struct LeaderStep {
    pub tw: Option<Walk>,
    pub halt: bool,
}

/// `leaderWalkStep({tw, journeying, dest, ended, stops, now})`.
pub fn leader_walk_step(
    tw: Option<&Walk>,
    journeying: bool,
    dest: Option<&JourneyDest>,
    ended: bool,
    stops: &[Option<f64>],
    now: f64,
) -> LeaderStep {
    let none = LeaderStep { tw: None, halt: false };
    let Some(tw) = tw.filter(|_| !ended) else { return none };
    let mine = same_walk_dest(Some(tw), dest, false);
    if tw.h.is_none() {
        if !journeying {
            return LeaderStep { tw: Some(Walk { h: Some(round(now)), ..tw.clone() }), halt: false };
        }
        if !mine {
            return none;
        }
        if leader_must_halt(Some(tw), stops, now) {
            return LeaderStep { tw: Some(Walk { h: Some(round(now)), ..tw.clone() }), halt: true };
        }
        return LeaderStep { tw: Some(tw.clone()), halt: false };
    }
    if walk_halt_lapsed(Some(tw), now) {
        return none;
    }
    if journeying {
        let tw = mine.then(|| Walk { go: round(now), h: None, ..tw.clone() });
        return LeaderStep { tw, halt: false };
    }
    if if dest.is_some() { !mine } else { tw.sx.is_none() } {
        return none;
    }
    LeaderStep { tw: Some(tw.clone()), halt: false }
}

/// `leaderMustHalt(tw, stops, now)`: a present member's stop after the last set-out, and not from the future.
pub fn leader_must_halt(tw: Option<&Walk>, stops: &[Option<f64>], now: f64) -> bool {
    let Some(tw) = tw else { return false };
    if tw.h.is_some() {
        return false;
    }
    let latest = now + PARTY_WALK_TS_SKEW_MS;
    stops.iter().flatten().any(|&s| s.is_finite() && s > tw.go && s <= latest)
}

/// What a member last heard of the leader's walk.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkHeld {
    pub acct: String,
    pub tw: Option<Walk>,
    pub at: f64,
}

/// `walkHeard(held, {acct, present, tw}, now)`: a present pose believed at once; a missing one keeps the last walk
/// PARTY_WALK_GRACE_MS.
pub fn walk_heard(held: Option<&WalkHeld>, acct: &str, present: bool, tw: Option<&Walk>, now: f64) -> WalkHeld {
    if present {
        return WalkHeld { acct: acct.to_string(), tw: tw.cloned(), at: now };
    }
    let h = match held {
        Some(h) if h.acct == acct => h.clone(),
        _ => WalkHeld { acct: acct.to_string(), tw: None, at: f64::NEG_INFINITY },
    };
    if h.tw.is_some() && now - h.at <= PARTY_WALK_GRACE_MS {
        h
    } else {
        WalkHeld { tw: None, ..h }
    }
}

/// A member's answer to a round: the round, yes or no, the set-out last walked on, and whether their own journey
/// balked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkAnswer {
    pub at: Option<f64>,
    pub yes: bool,
    pub go: Option<f64>,
    pub balk: bool,
}

/// `NO_WALK_ANSWER`.
pub const NO_WALK_ANSWER: WalkAnswer = WalkAnswer { at: None, yes: false, go: None, balk: false };

/// `memberAnswer(mine, tw)`: kept only while it answers the walk that stands.
pub fn member_answer(mine: Option<&WalkAnswer>, tw: Option<&Walk>) -> WalkAnswer {
    match (mine, tw) {
        (Some(m), Some(tw)) if m.at == Some(tw.at) => *m,
        _ => NO_WALK_ANSWER,
    }
}

/// `memberFollowing(mine, tw)`.
pub fn member_following(mine: Option<&WalkAnswer>, tw: Option<&Walk>) -> bool {
    match (mine, tw) {
        (Some(m), Some(tw)) => m.at == Some(tw.at) && m.yes && m.go.is_some(),
        _ => false,
    }
}

/// What my own journey just did, as the party hears of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberStop {
    Stop,
    Balk,
    Done,
}

impl MemberStop {
    pub fn as_str(self) -> &'static str {
        match self {
            MemberStop::Stop => "stop",
            MemberStop::Balk => "balk",
            MemberStop::Done => "done",
        }
    }
}

/// `memberStopOf({was, journeying, ended, following, why})`.
pub fn member_stop_of(
    was: bool,
    journeying: bool,
    ended: bool,
    following: bool,
    why: Option<&str>,
) -> Option<MemberStop> {
    if !was && !following {
        return None;
    }
    if ended {
        return Some(MemberStop::Done);
    }
    if !(was && following && !journeying) {
        return None;
    }
    Some(if why.is_some_and(|w| WALK_BALKS.contains(&w)) { MemberStop::Balk } else { MemberStop::Stop })
}

/// A member's next step on the leader's walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberWalkStep {
    Ask,
    Start,
    Halt,
    Leave,
}

impl MemberWalkStep {
    pub fn as_str(self) -> &'static str {
        match self {
            MemberWalkStep::Ask => "ask",
            MemberWalkStep::Start => "start",
            MemberWalkStep::Halt => "halt",
            MemberWalkStep::Leave => "leave",
        }
    }
}

/// `memberWalkStep`'s inputs. `on_walk` defaults to `journeying` and `was` to `on_walk` in the JS; the caller says
/// them.
#[derive(Clone, Copy, Debug)]
pub struct MemberWalkQuery<'a> {
    pub tw: Option<&'a Walk>,
    pub mine: WalkAnswer,
    pub gathered: bool,
    pub journeying: bool,
    pub on_walk: bool,
    pub was: bool,
    pub free: bool,
    pub now: f64,
}

/// `memberWalkStep(q)`.
pub fn member_walk_step(q: &MemberWalkQuery) -> Option<MemberWalkStep> {
    let tw = q.tw?;
    let mine = &q.mine;
    if mine.at != Some(tw.at) {
        if q.now - tw.at > PARTY_WALK_ASK_MS {
            return None;
        }
        return (q.gathered && !q.journeying && q.free).then_some(MemberWalkStep::Ask);
    }
    if !mine.yes {
        return None;
    }
    if q.journeying && !q.on_walk {
        return Some(MemberWalkStep::Leave);
    }
    if let Some(h) = tw.h {
        if h >= mine.go.unwrap_or(f64::NEG_INFINITY) {
            return if !q.journeying {
                None
            } else if q.was {
                Some(MemberWalkStep::Halt)
            } else {
                Some(MemberWalkStep::Leave)
            };
        }
    }
    if tw.h.is_none() && Some(tw.go) != mine.go {
        return (q.free && (q.journeying || !mine.balk)).then_some(MemberWalkStep::Start);
    }
    None
}

/// `walkAskStands({tw, round, now, danger})`.
pub fn walk_ask_stands(tw: Option<&Walk>, round: Option<f64>, now: f64, danger: bool) -> bool {
    tw.is_some_and(|tw| Some(tw.at) == round && now - tw.at <= PARTY_WALK_ASK_MS && !danger)
}
