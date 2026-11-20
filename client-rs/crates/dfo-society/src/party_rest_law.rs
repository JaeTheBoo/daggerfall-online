//! The party rest law (`src/systems/party/partyRestLaw.js`): how a party pose's stamps are read against the shared
//! clock, who is present, whose vote stands, whose night is carried, and the camp's one roller. The poses come off
//! the hub's party frames; this module decides only what this client shows and predicts.
//!
//! CLIENT-DECIDES: the camp's roller is elected by each client (the lowest account among the open camp,
//! partyRestLaw.js:335 `verdict`), and a carried night is slept or refused by the client (partyRestLaw.js:252
//! `carriedNightAction`). The relay should name the roller and own the night.
//!
//! The pose and seat types live here because every party law reads them.

use crate::party_walk::Walk;
use crate::social::MemberRow;
use dfo_sheet::jsval::{object, truthy};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A leader's travel round on their pose (`tv`): the destination pixel, the trip toggles, the round's stamp, and the
/// moment it set out.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TripVote {
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub o: Option<f64>,
    pub at: Option<f64>,
    pub go: Option<f64>,
}

/// A party pose as the laws read it. Every field may be missing (an older client, or a pose not sent yet).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PartyPose {
    /// The travel pixel.
    pub px: Option<f64>,
    pub py: Option<f64>,
    /// 0 outdoors, 1 in a dungeon, 2 in a building.
    #[serde(rename = "in")]
    pub inside: Option<f64>,
    pub loc: Option<String>,
    /// The feet in natives (MapsFile's X and Z, the height without the floating origin's shift).
    pub wx: Option<f64>,
    pub wy: Option<f64>,
    pub wz: Option<f64>,
    #[serde(deserialize_with = "object")]
    pub tv: Option<TripVote>,
    pub tr: Option<f64>,
    pub td: Option<f64>,
    pub ready: Option<bool>,
    pub ready_at: Option<f64>,
    pub rest_started_at: Option<f64>,
    pub vote_at: Option<f64>,
    pub rest_cancel_at: Option<f64>,
    pub rest_cancel_for: Option<String>,
    pub rest_enemy_at: Option<f64>,
    #[serde(deserialize_with = "truthy")]
    pub nr: bool,
    #[serde(deserialize_with = "truthy")]
    pub rs: bool,
    pub tw: Option<Walk>,
    pub ts: Option<f64>,
}

impl PartyPose {
    /// The pose a hub frame carries (an unreadable one reads as none).
    pub fn from_value(v: &serde_json::Value) -> Option<PartyPose> {
        if v.is_null() {
            return None;
        }
        serde_json::from_value(v.clone()).ok()
    }
}

/// A party seat as the laws read it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Member {
    pub acct: String,
    pub name: Option<String>,
    /// `false` when the hub keeps the seat of a member whose sockets are gone.
    pub online: Option<bool>,
    pub p: Option<PartyPose>,
}

impl Member {
    /// A seat off the social picture's row.
    pub fn from_row(m: &MemberRow) -> Member {
        Member {
            acct: m.row.acct.clone(),
            name: Some(m.row.name.clone()),
            online: Some(m.row.online),
            p: m.p.as_ref().and_then(PartyPose::from_value),
        }
    }

    /// `m.name || fallback`.
    pub fn name_or<'a>(&'a self, fallback: &'a str) -> &'a str {
        match self.name.as_deref() {
            Some(n) if !n.is_empty() => n,
            _ => fallback,
        }
    }
}

/// The party as the hub has it: its leader's account and its seats in the hub's order.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Party {
    pub leader: String,
    pub members: Vec<Member>,
}

/// How long a vote stands (ms).
pub const PARTY_READY_TIMEOUT_MS: f64 = 60_000.0;
/// How far ahead of the shared clock a stamp may read before it is no stamp (ms).
pub const STAMP_SLACK_MS: f64 = 5_000.0;

/// `stampOf(v, now, slack)`: the stamp while finite and no further ahead of `now` than `slack`, else 0.
pub fn stamp_of(v: Option<f64>, now: f64, slack: f64) -> f64 {
    match v {
        Some(v) if v.is_finite() && v <= now + slack => v,
        _ => 0.0,
    }
}

fn stamp(v: Option<f64>, now: f64) -> f64 {
    stamp_of(v, now, STAMP_SLACK_MS)
}

/// `memberPresent(m)`: the hub has not marked the seat offline, and a pose has arrived for it.
pub fn member_present(m: Option<&Member>) -> bool {
    m.is_some_and(|m| m.p.is_some() && m.online != Some(false))
}

/// `latestStamp(members, key, mine, now)`: the newest stamp `key` reads off the members' poses, and `mine`.
pub fn latest_stamp(members: &[Member], key: impl Fn(&PartyPose) -> Option<f64>, mine: Option<f64>, now: f64) -> f64 {
    let mut latest = mine.filter(|v| v.is_finite()).unwrap_or(0.0);
    for m in members {
        latest = dfo_sheet::js::max(latest, stamp(m.p.as_ref().and_then(&key), now));
    }
    latest
}

/// `voteStands(p, now, lastStartedAt, timeout)`: `ready` said, cast within `timeout`, and after the last rest that
/// started here.
pub fn vote_stands(p: Option<&PartyPose>, now: f64, last_started_at: Option<f64>, timeout: f64) -> bool {
    let Some(p) = p else { return false };
    if p.ready != Some(true) {
        return false;
    }
    let at = stamp(p.ready_at, now);
    if at <= 0.0 || now - at > timeout {
        return false;
    }
    at > last_started_at.filter(|v| v.is_finite()).unwrap_or(0.0)
}

/// The cancel markers as they stand when a rest begins, by account (`snapshotCancels`).
pub type CancelSeen = HashMap<String, Option<f64>>;

/// `snapshotCancels(members)`.
pub fn snapshot_cancels(members: &[Member]) -> CancelSeen {
    let mut seen = CancelSeen::new();
    for m in members {
        if !m.acct.is_empty() {
            seen.insert(m.acct.clone(), m.p.as_ref().and_then(|p| p.rest_cancel_at));
        }
    }
    seen
}

/// `cancelRequestFor(members, me, seen)`: the first member whose pose asks `me` to stop with a marker `seen` does not
/// hold for them; `seen` advances so one request fires once.
pub fn cancel_request_for<'a>(members: &'a [Member], me: &str, seen: &mut CancelSeen) -> Option<&'a Member> {
    for m in members {
        let Some(p) = &m.p else { continue };
        if p.rest_cancel_for.as_deref() != Some(me) {
            continue;
        }
        let Some(at) = p.rest_cancel_at else { continue };
        // a marker compared with the sender's own last one, by value (NaN never equals)
        if seen.get(&m.acct).copied().flatten() == Some(at) {
            continue;
        }
        seen.insert(m.acct.clone(), Some(at));
        return Some(m);
    }
    None
}

/// `mirrorKey(row)`: `acct:restStartedAt`, or none for a pose without a positive finite stamp.
pub fn mirror_key(row: Option<&Member>) -> Option<String> {
    let row = row?;
    let at = row.p.as_ref()?.rest_started_at?;
    (at.is_finite() && at > 0.0).then(|| format!("{}:{}", row.acct, dfo_sheet::js::number_to_string(at)))
}

/// `cooldownStamp(members, mine, now)`: the latest `restStartedAt` a newer `voteAt` has not superseded, and `mine`.
pub fn cooldown_stamp(members: &[Member], mine: Option<f64>, now: f64) -> f64 {
    let mut latest = mine.filter(|v| v.is_finite()).unwrap_or(0.0);
    for m in members {
        let p = m.p.as_ref();
        let t = stamp(p.and_then(|p| p.rest_started_at), now);
        if stamp(p.and_then(|p| p.vote_at), now) > t {
            continue;
        }
        latest = dfo_sheet::js::max(latest, t);
    }
    latest
}

/// `restsAlone(m)`: the member's pose says `nr`.
pub fn rests_alone(m: Option<&Member>) -> bool {
    m.and_then(|m| m.p.as_ref()).is_some_and(|p| p.nr)
}

/// `restsApart(m, mineTogether)`: they rest (`rs`), and alone, or my rest is alone.
pub fn rests_apart(m: Option<&Member>, mine_together: bool) -> bool {
    m.and_then(|m| m.p.as_ref()).is_some_and(|p| p.rs) && (rests_alone(m) || !mine_together)
}

pub const REST_APART_TEXT: &str = "A party member is resting separately nearby. Rest farther away.";

/// `partyRestsTogether(mineOn, party, iLead)`.
pub fn party_rests_together(mine_on: bool, party: Option<&Party>, i_lead: bool) -> bool {
    if !mine_on {
        return false;
    }
    let Some(party) = party else { return true };
    if i_lead {
        return true;
    }
    !rests_alone(party.members.iter().find(|m| m.acct == party.leader))
}

/// Where the settings map puts the "Rest with my party" switch (`optionPath('card:peerSprites')`, held to the JS by
/// the fixture).
pub const PEER_SPRITES_PATH: &str = "Settings \u{203a} Gameplay \u{203a} Other players";

/// `restAloneText(mineOn)`.
pub fn rest_alone_text(mine_on: bool) -> String {
    if mine_on {
        "Your leader rests on their own, so everyone rests for themselves.".to_string()
    } else {
        format!("You rest on your own. Turn on \"Rest with my party\" ({PEER_SPRITES_PATH}) to rest with them.")
    }
}

/// How long a moved night stamp is a night to answer (ms).
pub const PARTY_NIGHT_FRESH_MS: f64 = 30_000.0;
/// The least time between two answered moves of one member's night stamp (ms).
pub const PARTY_NIGHT_GAP_MS: f64 = 60_000.0;

/// `nightMoved(high, at, now, isNight, freshMs)`: a stamp over the mark, fresh, and a night's (asked last).
pub fn night_moved(high: f64, at: f64, now: f64, is_night: impl FnOnce(f64) -> bool, fresh_ms: f64) -> bool {
    at != 0.0 && !at.is_nan() && at > high && now - at <= fresh_ms && is_night(at)
}

#[derive(Clone, Copy, Debug)]
struct NightMark {
    high: f64,
    answered: f64,
}

/// `createNightWatch`: per member, the high-water mark of their night stamps and when a move was last answered.
#[derive(Clone, Debug)]
pub struct NightWatch {
    fresh_ms: f64,
    gap_ms: f64,
    marks: HashMap<String, NightMark>,
}

impl Default for NightWatch {
    fn default() -> Self {
        NightWatch::new(PARTY_NIGHT_FRESH_MS, PARTY_NIGHT_GAP_MS)
    }
}

impl NightWatch {
    pub fn new(fresh_ms: f64, gap_ms: f64) -> NightWatch {
        NightWatch { fresh_ms, gap_ms, marks: HashMap::new() }
    }

    /// `moved(acct, posed, at, now, isNight, due)`: whether `acct`'s stamp is a move to answer now. The first sight
    /// is a baseline; `due` (my own night is due) is asked only of a move the gap holds back.
    pub fn moved(
        &mut self,
        acct: &str,
        posed: bool,
        at: f64,
        now: f64,
        is_night: impl FnOnce(f64) -> bool,
        due: impl FnOnce() -> bool,
    ) -> bool {
        if !posed {
            return false;
        }
        let Some(rec) = self.marks.get_mut(acct) else {
            self.marks.insert(acct.to_string(), NightMark { high: at, answered: f64::NEG_INFINITY });
            return false;
        };
        let mv =
            night_moved(rec.high, at, now, is_night, self.fresh_ms) && (now - rec.answered >= self.gap_ms || due());
        if at > rec.high {
            rec.high = at;
        }
        if mv {
            rec.answered = now;
        }
        mv
    }

    /// `keep(members)`: forget every member not seated.
    pub fn keep(&mut self, members: &[Member]) {
        self.marks.retain(|acct, _| members.iter().any(|m| &m.acct == acct));
    }

    pub fn clear(&mut self) {
        self.marks.clear();
    }

    /// `highOf(acct)`.
    pub fn high_of(&self, acct: &str) -> Option<f64> {
        self.marks.get(acct).map(|r| r.high)
    }
}

/// What a moved night asks of me (`carriedNightAction`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NightAction {
    Carry,
    Busy,
    Town,
    Far,
}

impl NightAction {
    pub fn as_str(self) -> &'static str {
        match self {
            NightAction::Carry => "carry",
            NightAction::Busy => "busy",
            NightAction::Town => "town",
            NightAction::Far => "far",
        }
    }
}

/// The inputs of `carriedNightAction`; `busy` and `town` are asked lazily, in that order.
pub struct CarriedNight<B: FnOnce() -> bool, T: FnOnce() -> bool> {
    pub with_party: bool,
    pub rester_alone: bool,
    pub exempt: bool,
    pub dead: bool,
    pub near: bool,
    pub here: bool,
    pub busy: B,
    pub town: T,
}

/// `carriedNightAction(q)`.
pub fn carried_night_action<B: FnOnce() -> bool, T: FnOnce() -> bool>(q: CarriedNight<B, T>) -> Option<NightAction> {
    if !q.with_party || q.rester_alone || q.exempt || q.dead {
        return None;
    }
    if !q.near {
        return q.here.then_some(NightAction::Far);
    }
    if (q.busy)() {
        return Some(NightAction::Busy);
    }
    Some(if (q.town)() { NightAction::Town } else { NightAction::Carry })
}

fn rank_of(k: Option<&str>) -> i32 {
    match k {
        Some("rough") => 0,
        Some("camp") => 1,
        Some("bed") => 2,
        _ => -1,
    }
}

/// `carriedRestKind(own, theirs)`: the better of my spot's rest kind and the rester's; an unknown kind yields.
pub fn carried_rest_kind<'a>(own: Option<&'a str>, theirs: Option<&'a str>) -> Option<&'a str> {
    let (o, t) = (rank_of(own), rank_of(theirs));
    if o < 0 {
        return if t < 0 { None } else { theirs };
    }
    if t > o {
        theirs
    } else {
        own
    }
}

/// How long a member waits on the camp's roller before rolling their own night (ms).
pub const CAMP_WAIT_MS: f64 = 15_000.0;
/// How old a camp mate's open mark may be and still name a rest in progress (ms).
pub const CAMP_OPEN_FRESH_MS: f64 = 40_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct CampSnap {
    at: f64,
    enemy: Option<f64>,
}

fn camp_snap(m: &Member, now: f64) -> CampSnap {
    let p = m.p.as_ref();
    CampSnap {
        at: stamp(p.and_then(|p| p.rest_started_at), now),
        enemy: p.and_then(|p| p.rest_enemy_at).filter(|v| v.is_finite()),
    }
}

/// Whose night my rest's is now (`verdict`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub enum CampVerdict {
    /// A mate's ambush broke the camp's rest.
    Enemy { acct: String, name: Option<String> },
    /// A mate's night landed: sleep it as theirs.
    Night { acct: String, name: Option<String>, kind: String },
    /// The camp's roller is still resting: wait on them.
    Wait { acct: String, name: Option<String> },
    /// Roll my own night.
    Roll,
}

/// `createCampWatch`: one rest window's view of its camp. `kind_of` answers a night stamp's rest kind, `camp_of` a
/// stamp's camp mark (restAct.js nightKindOf and campMarkOf, the caller's).
pub struct CampWatch<K: Fn(f64) -> Option<String>, C: Fn(f64) -> Option<String>> {
    kind_of: K,
    camp_of: C,
    wait_ms: f64,
    fresh_ms: f64,
    base: Option<HashMap<String, CampSnap>>,
    first_ask: Option<f64>,
}

impl<K: Fn(f64) -> Option<String>, C: Fn(f64) -> Option<String>> CampWatch<K, C> {
    pub fn new(kind_of: K, camp_of: C, wait_ms: f64, fresh_ms: f64) -> Self {
        CampWatch { kind_of, camp_of, wait_ms, fresh_ms, base: None, first_ask: None }
    }

    /// My rest's channel opened: every mate's stamps as they stand now.
    pub fn open(&mut self, members: &[Member], now: f64) {
        let mut base = HashMap::new();
        for m in members {
            if !m.acct.is_empty() {
                base.insert(m.acct.clone(), camp_snap(m, now));
            }
        }
        self.base = Some(base);
        self.first_ask = None;
    }

    pub fn is_open(&self) -> bool {
        self.base.is_some()
    }

    pub fn close(&mut self) {
        self.base = None;
        self.first_ask = None;
    }

    /// `verdict({me, members, inCamp, now})`: none with no watch open. A foe's break outranks a night, a night the
    /// wait; the wait ends `wait_ms` after the first ask. Accounts order as strings (byte order: the hub's ids are
    /// ASCII).
    pub fn verdict(
        &mut self,
        me: &str,
        members: &[Member],
        in_camp: impl Fn(&Member) -> bool,
        now: f64,
    ) -> Option<CampVerdict> {
        let base = self.base.as_mut()?;
        let first_ask = *self.first_ask.get_or_insert(now);
        let mut night = None;
        let mut leader: Option<&Member> = None;
        for m in members {
            if m.acct.is_empty() || rests_alone(Some(m)) || !in_camp(m) {
                continue;
            }
            let cur = camp_snap(m, now);
            let Some(was) = base.get(&m.acct).copied() else {
                base.insert(m.acct.clone(), cur);
                continue;
            };
            if cur.enemy.is_some() && cur.enemy != was.enemy {
                return Some(CampVerdict::Enemy { acct: m.acct.clone(), name: m.name.clone() });
            }
            let kind = if cur.at > was.at && now - cur.at <= self.fresh_ms { (self.kind_of)(cur.at) } else { None };
            if let Some(kind) = kind.filter(|k| !k.is_empty()) {
                if night.is_none() {
                    night = Some(CampVerdict::Night { acct: m.acct.clone(), name: m.name.clone(), kind });
                }
            }
            let rs = m.p.as_ref().is_some_and(|p| p.rs);
            if rs
                && (self.camp_of)(cur.at).as_deref() == Some("open")
                && now - cur.at <= self.fresh_ms
                && m.acct.as_str() < me
                && leader.is_none_or(|l| m.acct < l.acct)
            {
                leader = Some(m);
            }
        }
        if night.is_some() {
            return night;
        }
        match leader {
            Some(l) if now - first_ask < self.wait_ms => {
                Some(CampVerdict::Wait { acct: l.acct.clone(), name: l.name.clone() })
            }
            _ => Some(CampVerdict::Roll),
        }
    }
}

/// `campClear(p, feet, min)`: a spawn spot at least `min` metres on the ground plane from every camp mate's feet.
pub fn camp_clear(x: f64, z: f64, feet: &[Option<[f64; 3]>], min: f64) -> bool {
    let m2 = min * min;
    for f in feet.iter().flatten() {
        let (dx, dz) = (f[0] - x, f[2] - z);
        if dx * dx + dz * dz < m2 {
            return false;
        }
    }
    true
}

/// One pass of an ambush's placement (`campPasses`): the camp's band kept from every mate's feet, then the ground's
/// own test alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampPass {
    Banded,
    Plain,
}

impl CampPass {
    /// The pass's open-space test: `env_hit` is the placement's own `overlapSphere` answer.
    pub fn overlap(self, env_hit: bool, x: f64, z: f64, feet: &[Option<[f64; 3]>], min: f64) -> bool {
        env_hit || (self == CampPass::Banded && !camp_clear(x, z, feet, min))
    }
}

/// `campPasses(env, feet, min)`: the banded pass then the plain one; no mates, the plain one.
pub fn camp_passes(feet: &[Option<[f64; 3]>]) -> Vec<CampPass> {
    if feet.is_empty() {
        vec![CampPass::Plain]
    } else {
        vec![CampPass::Banded, CampPass::Plain]
    }
}
