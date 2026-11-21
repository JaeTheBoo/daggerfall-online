//! The Roll's tracker (pkg-winrows-netrows3): src/net/npcRollTracker.js `createRollTracker`, with the law it reads from
//! src/net/npcChapterLaw.js (`rollRep`, `rollDeltasOf`, `rollAdopt`, `rollMovesOf`, `rollMembersKey`). The client
//! decides nothing the service keeps: each tick may hand out one account ask (`/v1/chapters/roll` or
//! `/v1/chapters/claim`, accountClient.js accountRoll), and the service's answer is adopted as it says.
//!
//! The JS's async read/claim become [`RollTracker::tick`] (the ask, `busy` while it is out) and
//! [`RollTracker::heard`] (the answer). The entity's doors (`read`, `write`, `members`) are the caller's: `tick` takes
//! the standing held now and the memberships, and `heard` answers the values to write back.

use crate::account::door::Ask;
use dfo_ui_social::roll_notice::StandingMove;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// src/systems/guild/guildFactions.js MIN_REPUTATION / MAX_REPUTATION.
pub const MIN_REPUTATION: i64 = -100;
pub const MAX_REPUTATION: i64 = 100;
/// npcChapterLaw.js ROLL_FACTIONS: GUILD_FACTION_IDS, DIVINES and ORDERS (guildFactions.js), ascending.
pub const ROLL_FACTIONS: [i64; 22] =
    [21, 22, 24, 26, 27, 29, 33, 35, 40, 41, 42, 108, 368, 408, 409, 410, 411, 413, 414, 415, 416, 417];
/// npcChapterLaw.js ROLL_CLAIM_MS, ROLL_SEATS_MS, ROLL_RETRY_MS, ROLL_RETRY_MAX_MS.
pub const ROLL_CLAIM_MS: f64 = 60_000.0;
pub const ROLL_SEATS_MS: f64 = 600_000.0;
pub const ROLL_RETRY_MS: f64 = 30_000.0;
pub const ROLL_RETRY_MAX_MS: f64 = 900_000.0;
/// npcRollTracker.js ROLL_STOPS: the refusals that end the tracker for this page.
pub const ROLL_STOPS: [&str; 10] = [
    "chapters-closed",
    "lease",
    "no-realm-character",
    "no-data",
    "dead",
    "auth",
    "no-session",
    "body",
    "roll-seed",
    "roll-claim",
];

/// The twenty-two as `{ faction: rep }`.
pub type Reps = BTreeMap<i64, i64>;

/// A membership line a claim carries (npcChapterLaw.js rollMembersOf's `{ f, rank, d? }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub f: i64,
    pub rank: i64,
    pub dormant: bool,
}

/// What the tracker tells the windows (npcRollTracker.js's `onCeiling`, `onFull`, `onStop`, `onCapped`,
/// `onStanding`).
#[derive(Clone, Debug, PartialEq)]
pub enum RollEvent {
    Standing { changes: Vec<StandingMove>, first: bool },
    Ceiling(Vec<(i64, i64)>),
    Full(Vec<i64>),
    Capped(Vec<i64>),
    Stopped(String),
}

fn whole(v: Option<&Value>) -> i64 {
    v.and_then(Value::as_f64).filter(|x| x.is_finite()).map_or(0, |x| x.trunc() as i64)
}
/// npcChapterLaw.js rollRep.
pub fn roll_rep(v: i64) -> i64 {
    v.clamp(MIN_REPUTATION, MAX_REPUTATION)
}
fn reps_of(v: Option<&Value>) -> Reps {
    let mut out = Reps::new();
    if let Some(o) = v.and_then(Value::as_object) {
        for (k, x) in o {
            if let Ok(f) = k.parse::<i64>() {
                out.insert(f, whole(Some(x)));
            }
        }
    }
    out
}
fn reps_json(r: &Reps) -> Value {
    Value::Object(r.iter().map(|(f, v)| (f.to_string(), json!(v))).collect::<Map<_, _>>())
}

/// npcChapterLaw.js rollDeltasOf: the changed lines, only for a faction both sides hold.
pub fn deltas_of(current: &Reps, base: &Reps) -> Reps {
    ROLL_FACTIONS
        .iter()
        .filter_map(|f| {
            let d = roll_rep(*current.get(f)?) - roll_rep(*base.get(f)?);
            (d != 0).then_some((*f, d))
        })
        .collect()
}

/// npcChapterLaw.js rollAdopt: `(local, base)`.
pub fn adopt(current: &Reps, base: &Reps, sent: &Reps, roll: &Reps) -> (Reps, Reps) {
    let (mut local, mut next) = (Reps::new(), Reps::new());
    for f in ROLL_FACTIONS {
        let held = roll_rep(roll.get(&f).copied().unwrap_or(0));
        next.insert(f, held);
        let Some(cur) = current.get(&f) else { continue };
        let since = base.get(&f).map_or(0, |b| roll_rep(*cur) - roll_rep(*b) - sent.get(&f).copied().unwrap_or(0));
        local.insert(f, roll_rep(held + since));
    }
    (local, next)
}

/// npcChapterLaw.js rollMovesOf.
pub fn moves_of(
    last: Option<&Reps>,
    last_owed: &Reps,
    next: &Reps,
    next_owed: &Reps,
    paid: Option<&Reps>,
) -> Vec<StandingMove> {
    let mut out = Vec::new();
    for f in ROLL_FACTIONS {
        let Some(n) = next.get(&f) else { continue };
        let now = roll_rep(*n);
        let owed = next_owed.get(&f).copied().unwrap_or(0).max(0);
        let p = paid.map_or(0, |p| p.get(&f).copied().unwrap_or(0).max(0));
        let Some(last) = last else {
            if p > 0 {
                out.push(StandingMove { f, delta: None, paid: Some(p), now, owed });
            }
            continue;
        };
        let Some(was) = last.get(&f).map(|w| roll_rep(*w)) else { continue };
        let owed_was = last_owed.get(&f).copied().unwrap_or(0).max(0);
        let together = now + owed - (was + owed_was);
        if paid.is_none() {
            if together != 0 {
                out.push(StandingMove { f, delta: Some(together), paid: None, now, owed });
            } else if now != was {
                out.push(StandingMove { f, delta: None, paid: Some(now - was), now, owed });
            }
            continue;
        }
        let delta = if together != 0 { together } else { now - was - p };
        if delta != 0 || p > 0 {
            let delta = (delta != 0).then_some(delta);
            out.push(StandingMove { f, delta, paid: (p > 0).then_some(p), now, owed });
        }
    }
    out
}

/// npcChapterLaw.js rollMembersKey.
pub fn members_key(list: Option<&[Member]>) -> Option<String> {
    list.map(|l| {
        l.iter()
            .map(|m| format!("{}:{}{}", m.f, m.rank, if m.dormant { "d" } else { "" }))
            .collect::<Vec<_>>()
            .join(",")
    })
}
fn members_json(list: Option<&[Member]>) -> Value {
    match list {
        None => Value::Null,
        Some(l) => l
            .iter()
            .map(|m| {
                if m.dormant {
                    json!({ "f": m.f, "rank": m.rank, "d": 1 })
                } else {
                    json!({ "f": m.f, "rank": m.rank })
                }
            })
            .collect(),
    }
}

#[derive(Clone, Debug)]
struct Claim {
    rid: String,
    deltas: Reps,
    members: Option<Vec<Member>>,
}

#[derive(Clone, Debug)]
enum Out {
    First { values: Reps },
    Claim { claim: Claim, from: Reps, gen: u64 },
}

/// npcRollTracker.js createRollTracker's state.
// shortcut: the save's record (`kept`/`keep`, rollKeptOf/rollUnheardOf) is not read or written: the realm checkpoint
// belongs to the realm session (pkg-screens); a first read adopts over the page's start. Wire kept/keep when that
// session lends its save record.
#[derive(Debug)]
pub struct RollTracker {
    base: Option<Reps>,
    values0: Option<Reps>,
    pending: Option<Claim>,
    stopped: Option<String>,
    stopped_lease: Option<String>,
    out: Option<Out>,
    next_at: f64,
    wait: f64,
    last_sent_at: f64,
    heard_at: f64,
    ask_gen: u64,
    done_gen: u64,
    held_key: Option<String>,
    last_owed: Reps,
    first_said: bool,
    rids: u64,
    /// The memberships the active book holds, as the last tick read them (`rollMembershipsOf`).
    pub memberships: Vec<i64>,
}

impl Default for RollTracker {
    fn default() -> Self {
        Self {
            base: None,
            values0: None,
            pending: None,
            stopped: None,
            stopped_lease: None,
            out: None,
            next_at: 0.0,
            wait: ROLL_RETRY_MS,
            last_sent_at: f64::NEG_INFINITY,
            heard_at: f64::NEG_INFINITY,
            ask_gen: 0,
            done_gen: 0,
            held_key: None,
            last_owed: Reps::new(),
            first_said: false,
            rids: 0,
            memberships: Vec::new(),
        }
    }
}

impl RollTracker {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn stopped(&self) -> Option<&str> {
        self.stopped.as_deref()
    }
    pub fn held(&self) -> bool {
        self.base.is_some()
    }
    /// CHAP2a `refresh`: the Roll moved on the service; the next tick claims.
    pub fn refresh(&mut self) {
        if self.stopped.is_none() && self.base.is_some() {
            self.ask_gen += 1;
        }
    }

    // CLIENT-DECIDES: the claim id. The JS draws twelve random bytes (rollRid); a page counter mixed with the clock
    // keeps it unique per page.
    fn rid(&mut self, now: f64) -> String {
        self.rids += 1;
        format!("{:016x}{:08x}", now.max(0.0) as u64, self.rids)
    }

    /// `tick`: the ask due now, or None. `values` the twenty-two as the entity holds them (None before its store
    /// stands), `members` its memberships (None with no book).
    pub fn tick(
        &mut self,
        now: f64,
        character: Option<&str>,
        lease: Option<&str>,
        values: Option<&Reps>,
        members: Option<&[Member]>,
    ) -> Option<Ask> {
        self.memberships = members.map_or_else(Vec::new, |l| l.iter().filter(|m| !m.dormant).map(|m| m.f).collect());
        if self.stopped.as_deref() == Some("lease") && lease.is_some() && lease != self.stopped_lease.as_deref() {
            self.stopped = None;
            self.next_at = 0.0;
        }
        if self.stopped.is_some() || self.out.is_some() || now < self.next_at {
            return None;
        }
        let (id, ls, values) = (character?, lease?, values?);
        self.values0.get_or_insert_with(|| values.clone());
        if self.base.is_none() {
            self.out = Some(Out::First { values: values.clone() });
            let seed = json!({ "factions": reps_json(values), "members": members_json(members) });
            return Some(ask("rollRead", "/v1/chapters/roll", json!({ "character": id, "lease": ls, "seed": seed })));
        }
        let claim = self.due(now, values, members)?;
        let from = self.base.clone().unwrap_or_default();
        self.last_sent_at = now;
        let body = json!({ "character": id, "lease": ls, "rid": claim.rid, "deltas": reps_json(&claim.deltas),
            "members": members_json(claim.members.as_deref()) });
        self.out = Some(Out::Claim { claim, from, gen: self.ask_gen });
        Some(ask("rollClaim", "/v1/chapters/claim", body))
    }

    fn due(&mut self, now: f64, cur: &Reps, members: Option<&[Member]>) -> Option<Claim> {
        if let Some(p) = &self.pending {
            return Some(p.clone());
        }
        let deltas = deltas_of(cur, self.base.as_ref()?);
        let key = members_key(members);
        let asked = self.ask_gen > self.done_gen;
        if !asked && deltas.is_empty() && (key.is_none() || key == self.held_key) && now - self.heard_at < ROLL_SEATS_MS
        {
            return None;
        }
        if !asked && now - self.last_sent_at < ROLL_CLAIM_MS {
            return None;
        }
        let c = Claim { rid: self.rid(now), deltas, members: members.map(<[Member]>::to_vec) };
        self.pending = Some(c.clone());
        Some(c)
    }

    fn fail(&mut self, error: &str, lease: Option<&str>, now: f64, ev: &mut Vec<RollEvent>) {
        if ROLL_STOPS.contains(&error) {
            self.stopped = Some(error.to_string());
            self.stopped_lease = lease.map(str::to_string);
            ev.push(RollEvent::Stopped(error.to_string()));
            return;
        }
        if error == "roll-unseeded" {
            self.base = None;
            self.pending = None;
        }
        self.next_at = now + self.wait;
        self.wait = (self.wait * 2.0).min(ROLL_RETRY_MAX_MS);
    }

    /// The service's answer (`{ ok, data }` or `{ ok: false, error }`) to the ask `tick` handed out, with the standing
    /// held now (`read()`). Answers the values to write on the entity (`write`, None: nothing to write) and the events.
    pub fn heard(
        &mut self,
        answer: &Value,
        lease: Option<&str>,
        current: Option<&Reps>,
        now: f64,
    ) -> (Option<Reps>, Vec<RollEvent>) {
        let mut ev = Vec::new();
        let Some(out) = self.out.take() else { return (None, ev) };
        if answer.get("ok") != Some(&Value::Bool(true)) {
            let e = answer.get("error").and_then(Value::as_str).unwrap_or("server").to_string();
            self.fail(&e, lease, now, &mut ev);
            return (None, ev);
        }
        let data = answer.get("data").unwrap_or(&Value::Null);
        let paid = data.get("paid").filter(|p| p.is_object()).map(|p| reps_of(Some(p)));
        match out {
            Out::First { values } => {
                let Some(roll) = data.get("roll").filter(|r| r.is_object()) else {
                    self.fail("roll-seed", None, now, &mut ev);
                    return (None, ev);
                };
                let from = if data.get("seeded") == Some(&Value::Bool(true)) {
                    values
                } else {
                    self.values0.clone().unwrap_or(values)
                };
                let w = self.adopt(&from, &Reps::new(), roll, current, paid.as_ref(), now, &mut ev);
                (Some(w), ev)
            }
            Out::Claim { claim, from, gen } => {
                self.pending = None;
                self.done_gen = self.done_gen.max(gen);
                let owed_before = self.last_owed.clone();
                let roll = data.get("roll").unwrap_or(&Value::Null);
                let w = self.adopt(&from, &claim.deltas, roll, current, paid.as_ref(), now, &mut ev);
                if let Some(m) = &claim.members {
                    self.held_key = members_key(Some(m));
                }
                let credited = reps_of(data.get("credited"));
                let cut: Vec<i64> = claim
                    .deltas
                    .iter()
                    .filter(|(f, d)| **d > 0 && credited.get(f).copied().unwrap_or(**d) < **d)
                    .map(|(f, _)| *f)
                    .collect();
                let owed = |f: i64| self.last_owed.get(&f).copied().unwrap_or(0);
                let grew = |f: i64| {
                    let p = paid.as_ref().map_or(0, |p| p.get(&f).copied().unwrap_or(0).max(0));
                    owed(f) - (owed_before.get(&f).copied().unwrap_or(0) - p).max(0)
                };
                let paced: Vec<i64> =
                    if paid.is_some() { cut.iter().copied().filter(|f| grew(*f) > 0).collect() } else { cut.clone() };
                if !paced.is_empty() {
                    // rollNoticeHost.js onCeiling reads standingOwedOf(f) beside each line
                    ev.push(RollEvent::Ceiling(paced.iter().map(|f| (*f, owed(*f))).collect()));
                }
                if paid.is_some() {
                    let lost: Vec<i64> = cut
                        .iter()
                        .copied()
                        .filter(|f| {
                            claim.deltas[f] - credited.get(f).copied().unwrap_or(claim.deltas[f]) > grew(*f).max(0)
                        })
                        .collect();
                    if !lost.is_empty() {
                        ev.push(RollEvent::Full(lost));
                    }
                }
                (Some(w), ev)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn adopt(
        &mut self,
        from: &Reps,
        sent: &Reps,
        roll: &Value,
        current: Option<&Reps>,
        paid: Option<&Reps>,
        now: f64,
        ev: &mut Vec<RollEvent>,
    ) -> Reps {
        let factions = reps_of(roll.get("factions"));
        let (local, next) = adopt(current.unwrap_or(from), from, sent, &factions);
        let owed: Reps = reps_of(roll.get("owed")).into_iter().filter(|(_, v)| *v > 0).collect();
        let changes = moves_of(self.base.as_ref(), &self.last_owed, &next, &owed, paid);
        self.base = Some(next);
        self.last_owed = owed;
        self.held_key = roll.get("members").and_then(Value::as_array).map(|l| {
            l.iter()
                .map(|m| {
                    format!(
                        "{}:{}{}",
                        whole(m.get("f")),
                        whole(m.get("rank")),
                        if whole(m.get("d")) == 1 { "d" } else { "" }
                    )
                })
                .collect::<Vec<_>>()
                .join(",")
        });
        self.wait = ROLL_RETRY_MS;
        self.next_at = now;
        self.heard_at = now;
        // shortcut: rollBookCap (the book held at 7) and the seats are not applied: the Rust client holds no
        // membership book yet; read them when one stands.
        ev.push(RollEvent::Standing { changes, first: !self.first_said });
        self.first_said = true;
        local
    }
}

fn ask(route: &'static str, path: &str, body: Value) -> Ask {
    // accountClient.js accountRoll: waitedPost under the kept session
    // shortcut: the wait (ACCOUNT_ACT_WAIT_MS) left to the driver's own; set it when the driver honours it.
    let mut a = Ask::new(route, "POST", path.to_string(), crate::account::door::Door::Session { wait_ms: None });
    a.body = Some(body);
    a
}

// pkg-winrows-realmrows: the save's columns the tracker reads (NetWorld::roll_values / roll_members)
/// npcRollTracker.js rollValuesOf over the save's `factionRep` snapshot (save.js snapshotFactionRep `{ ids, rep }`):
/// the twenty-two the snapshot holds, each rollRep'd. None with no snapshot.
pub fn roll_values_of_save(v: &Value) -> Option<Reps> {
    let (ids, rep) = (v.get("ids")?.as_array()?, v.get("rep")?.as_array()?);
    let mut out = Reps::new();
    for (id, r) in ids.iter().zip(rep) {
        let Some(f) = id.as_i64() else { continue };
        if ROLL_FACTIONS.contains(&f) {
            out.insert(f, roll_rep(whole(Some(r))));
        }
    }
    Some(out)
}

/// guildFactions.js GUILD_FACTION_IDS, DIVINES, ORDERS by name (npcChapterLaw.js rollFactionOfGuild).
pub fn roll_faction_of_guild(name: &str) -> Option<i64> {
    const GUILDS: [(&str, i64); 4] =
        [("FightersGuild", 41), ("MagesGuild", 40), ("ThievesGuild", 42), ("DarkBrotherhood", 108)];
    const DIVINES: [(&str, i64); 8] = [
        ("Akatosh", 26),
        ("Arkay", 21),
        ("Dibella", 29),
        ("Julianos", 27),
        ("Kynareth", 35),
        ("Mara", 24),
        ("Stendarr", 33),
        ("Zenithar", 22),
    ];
    const ORDERS: [(&str, i64); 10] = [
        ("Horn", 411),
        ("Dragon", 368),
        ("Flame", 410),
        ("Hawk", 417),
        ("Owl", 413),
        ("Rose", 409),
        ("Wheel", 415),
        ("Candle", 408),
        ("Raven", 414),
        ("Scarab", 416),
    ];
    let find = |t: &[(&str, i64)], k: &str| t.iter().find(|(n, _)| *n == k).map(|(_, f)| *f);
    if let Some(f) = find(&GUILDS, name) {
        return Some(f);
    }
    let (kind, which) = name.split_once(':')?;
    match kind {
        "Temple" => find(&DIVINES, which),
        "Order" => find(&ORDERS, which),
        _ => None,
    }
}

/// npcChapterLaw.js rollMembersOf over the save's `guildMemberships` (both books, or a plain mortal book): one line a
/// guild faction, the higher rank, ascending; dormant when only the inactive book holds it. None with no store.
pub fn roll_members_of_save(store: &Value, vampire: bool) -> Option<Vec<Member>> {
    let obj = store.as_object()?;
    let both = obj.contains_key("mortal") && obj.contains_key("vampire");
    let books: Vec<&Value> = if both { vec![&store["mortal"], &store["vampire"]] } else { vec![store] };
    let active = if both { usize::from(vampire) } else { 0 };
    let mut ranks: BTreeMap<i64, (i64, bool)> = BTreeMap::new();
    for (i, book) in books.iter().enumerate() {
        let Some(book) = book.as_object() else { continue };
        for m in book.values() {
            let Some(f) = m.get("guild").and_then(Value::as_str).and_then(roll_faction_of_guild) else { continue };
            let rank = m.get("rank").and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= 0.0);
            let Some(rank) = rank.map(|x| x.trunc() as i64) else { continue };
            let e = ranks.entry(f).or_insert((0, false));
            e.0 = e.0.max(rank.min(9));
            e.1 |= i == active;
        }
    }
    Some(ranks.into_iter().map(|(f, (rank, awake))| Member { f, rank, dormant: !awake }).collect())
}

#[cfg(test)]
mod realmrows_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn save_columns_read() {
        let v = roll_values_of_save(&json!({"ids": [41, 1, 26], "rep": [5, 9, 1000]})).unwrap();
        assert_eq!(v.get(&41), Some(&5));
        assert!(!v.contains_key(&1));
        assert_eq!(v.get(&26), Some(&MAX_REPUTATION));
        let m = roll_members_of_save(
            &json!({"mortal": {"a": {"guild": "MagesGuild", "rank": 3}}, "vampire": {"b": {"guild": "Temple:Arkay", "rank": 12}}}),
            false,
        )
        .unwrap();
        assert_eq!(m, vec![Member { f: 21, rank: 9, dormant: true }, Member { f: 40, rank: 3, dormant: false }]);
        assert_eq!(roll_members_of_save(&json!(null), false), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reps(l: &[(i64, i64)]) -> Reps {
        l.iter().copied().collect()
    }

    #[test]
    fn first_read_then_claim_on_a_move() {
        let mut t = RollTracker::new();
        assert!(t.tick(0.0, Some("c"), None, Some(&reps(&[(40, 10)])), None).is_none(), "no lease, no ask");
        let a = t.tick(0.0, Some("c"), Some("L"), Some(&reps(&[(40, 10)])), None).unwrap();
        assert_eq!(a.path, "/v1/chapters/roll");
        assert!(t.tick(1.0, Some("c"), Some("L"), Some(&reps(&[(40, 10)])), None).is_none(), "busy");
        let (w, ev) =
            t.heard(&json!({ "ok": true, "data": { "roll": { "factions": { "40": 12 } } } }), Some("L"), None, 1.0);
        assert_eq!(w.unwrap()[&40], 12);
        assert!(matches!(&ev[..], [RollEvent::Standing { first: true, .. }]));
        // nothing moved, seats fresh: nothing due
        assert!(t.tick(2.0, Some("c"), Some("L"), Some(&reps(&[(40, 12)])), None).is_none());
        let a = t.tick(70_000.0, Some("c"), Some("L"), Some(&reps(&[(40, 15)])), None).unwrap();
        assert_eq!(a.path, "/v1/chapters/claim");
        assert_eq!(a.body.as_ref().unwrap()["deltas"], json!({ "40": 3 }));
        let ans = json!({ "ok": true, "data": { "roll": { "factions": { "40": 14 }, "owed": { "40": 1 } }, "credited": { "40": 2 }, "paid": {} } });
        let (w, ev) = t.heard(&ans, Some("L"), Some(&reps(&[(40, 15)])), 70_001.0);
        assert_eq!(w.unwrap()[&40], 14);
        assert!(ev.contains(&RollEvent::Ceiling(vec![(40, 1)])));
    }

    #[test]
    fn a_stop_ends_it_and_a_new_lease_wakes_it() {
        let mut t = RollTracker::new();
        t.tick(0.0, Some("c"), Some("L"), Some(&Reps::new()), None).unwrap();
        let (_, ev) = t.heard(&json!({ "ok": false, "error": "lease" }), Some("L"), None, 0.0);
        assert_eq!(ev, vec![RollEvent::Stopped("lease".into())]);
        assert!(t.tick(1.0, Some("c"), Some("L"), Some(&Reps::new()), None).is_none());
        assert!(t.tick(1.0, Some("c"), Some("M"), Some(&Reps::new()), None).is_some());
    }

    #[test]
    fn law_matches_the_js() {
        assert_eq!(deltas_of(&reps(&[(40, 5), (999, 3)]), &reps(&[(40, 2), (999, 0)])), reps(&[(40, 3)]));
        let (local, base) = adopt(&reps(&[(40, 8)]), &reps(&[(40, 2)]), &reps(&[(40, 3)]), &reps(&[(40, 10)]));
        assert_eq!((local[&40], base[&40], base.len()), (13, 10, 22));
        let m = moves_of(Some(&reps(&[(40, 1)])), &Reps::new(), &reps(&[(40, 4)]), &Reps::new(), None);
        assert_eq!(m[0].delta, Some(3));
        let l = [Member { f: 40, rank: 2, dormant: false }, Member { f: 41, rank: 1, dormant: true }];
        assert_eq!(members_key(Some(&l)).as_deref(), Some("40:2,41:1d"));
    }
}
