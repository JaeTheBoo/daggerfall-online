//! The foes other clients own, as the world frame tells them (`onFoes`, `onOwnFoes`, and the game server's stream
//! under GS_FOE_OWNER): per record, its health as last sent (a drop is the hit flash's, systems/hitFlash.js
//! foeHitFlash), whether it stands as an elite (`z`) and a staff event's mini boss (the frame's `sb` and `rz` tags,
//! world/raidShared.js), its pulse's phase (systems/eliteFoes.js eliteGlow's), and its wind-up's glint (the record's
//! `wk`..`ws`, ai/puppetBlows.js applyBlowRecord onto a puppet's synthetic brain, read by ai/tactics.js foeGlint).
//!
//! A frame is the owner's (scenes/exteriorFoes.js applyFoes): one older than the owner's last (`n`) is not the world,
//! a full one (`full` 1) takes down every record of that owner it does not name, and a record of another species, or
//! one that says a dead foe lives, stands anew. The puppet's clock is the caller's, seconds (tacticsNow).

use std::collections::{BTreeMap, HashMap, HashSet};

use dfo_actors::ai::foe_blows::{BLOW_COLOR, IRON_COLOR};
use dfo_actors::ai::tactics::{foe_glint, BrainBlow, BrainState};
use dfo_actors::ai::tells::{blow, TELL_IRON_EXTRA};
use serde_json::Value;

/// wire.js FOE_SEQ_MAX, FOE_TYPE_MAX, FOE_HEALTH_MAX.
const FOE_SEQ_MAX: f64 = 1e9;
const FOE_TYPE_MAX: f64 = 65535.0;
const FOE_HEALTH_MAX: f64 = 1e5;
/// puppetBlows.js WIRE_KINDS and `wk`'s flags.
const WIRE_KINDS: [&str; 7] = ["lunge", "sweep", "slam", "ring", "charge", "leap", "aimed"];
const WIRE_IRON: i64 = 8;
const WIRE_FEINT: i64 = 16;
const WIRE_LANDED: i64 = 32;
/// staffEventLaw.js STAFF_BOSS_SIZE_MIN..MAX: a mini boss tag's size, per cent.
const STAFF_BOSS_SIZE: std::ops::RangeInclusive<i64> = 150..=300;
/// raidShared.js RAID_TAGS_MAX.
const RAID_TAGS_MAX: usize = 64;

/// One foe's tells for the frame (dfo-app `world::frame::FoeTells`; `id` its record number, which a puppet's `seq` is).
#[derive(Clone, Debug, PartialEq)]
pub struct FoeTell {
    /// The client that owns it.
    pub owner: String,
    pub id: u64,
    /// Its species (`t`), as last sent.
    pub kind: Option<u32>,
    /// Its health and its maximum as last sent (`h`, `k`).
    pub health: Option<f64>,
    pub max: Option<f64>,
    pub dead: bool,
    pub elite: bool,
    pub staff_boss: bool,
    /// eliteGlow's phase: `(seq * 1.7) % 6.28` in the open (exteriorFoes.js), `(mobileType * 1.7) % 6.28` in a dungeon.
    pub phase: f64,
    /// `[r, g, b, strength]`: an honest wind-up's glint now.
    pub glint: Option<[f64; 4]>,
}

/// A puppet's synthetic brain: the wind-up its owner's word stands, and the serial of the last one stood.
#[derive(Clone, Debug, Default)]
struct Brain {
    s: BrainState,
    /// The live blow's serial (`b.n`) and the last serial stood (`s.wn`).
    n: Option<i64>,
    wn: Option<i64>,
}

#[derive(Clone, Debug, Default)]
struct Foe {
    kind: Option<u32>,
    health: Option<f64>,
    max: Option<f64>,
    dead: bool,
    elite: bool,
    staff_boss: bool,
    brain: Option<Brain>,
}

#[derive(Clone, Debug, Default)]
struct Owner {
    n: Option<f64>,
    foes: BTreeMap<u64, Foe>,
}

/// The foes heard, by owner.
#[derive(Debug, Default)]
pub struct FoeBook {
    owners: HashMap<String, Owner>,
}

fn int(v: Option<&Value>) -> Option<i64> {
    v.and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && n.abs() <= 9.007_199_254_740_991e15).map(|n| n as i64)
}

/// The record's fields the tells read, each held to validFoeRecord's bound for it; None where one breaks it (the
/// record is refused whole).
// shortcut: only the fields read here are checked; a record the JS refuses for another field's fault is read here
struct Rec<'a> {
    i: u64,
    t: Option<u32>,
    d: Option<i64>,
    z: bool,
    h: Option<f64>,
    k: Option<f64>,
    raw: &'a Value,
}

fn rec(r: &Value) -> Option<Rec<'_>> {
    if !r.is_object() {
        return None;
    }
    let i = int(r.get("i")).filter(|i| *i >= 0 && (*i as f64) <= FOE_SEQ_MAX)? as u64;
    let t = match r.get("t") {
        Some(v) => Some(int(Some(v)).filter(|t| *t >= 0 && (*t as f64) <= FOE_TYPE_MAX)? as u32),
        None => None,
    };
    let bit = |k: &str| match r.get(k) {
        None => Some(None),
        Some(v) => int(Some(v)).filter(|b| *b == 0 || *b == 1).map(Some),
    };
    let d = bit("d")?;
    let z = bit("z")? == Some(1);
    let num = |k: &str, lo: f64| match r.get(k) {
        None => Some(None),
        Some(v) => v.as_f64().filter(|h| h.is_finite() && *h >= lo && *h <= FOE_HEALTH_MAX).map(Some),
    };
    let h = num("h", 0.0)?;
    let k = num("k", 1.0)?;
    // the wind-up's five go together or not at all
    if ["wk", "wy", "wl", "wo", "wp", "wn"].iter().any(|f| r.get(*f).is_some()) {
        int(r.get("wk")).filter(|w| (0..=127).contains(w) && (w & 7) <= 6)?;
        int(r.get("wn")).filter(|n| (0..=255).contains(n))?;
        r.get("wy").and_then(Value::as_f64).filter(|y| y.is_finite())?;
        int(r.get("wl")).filter(|l| (0..=3000).contains(l))?;
        let wo = r.get("wo").and_then(Value::as_array).filter(|a| a.len() == 3)?;
        if !wo.iter().all(|c| c.as_f64().is_some_and(f64::is_finite)) {
            return None;
        }
    }
    if let Some(ws) = r.get("ws") {
        int(Some(ws)).filter(|w| *w == 1 || *w == 2)?;
    }
    Some(Rec { i, t, d, z, h, k, raw: r })
}

/// raidShared.js validRaidTags' numbers (`[[i, key], ...]`) and validStaffBossTags' (`[[i, size%]]`, one at most):
/// a record is the event's mini boss when it is in both.
fn staff_bosses(data: &Value) -> HashSet<u64> {
    let raid_like = |k: &Value| {
        k.as_str()
            .is_some_and(|k| dfo_events::raid::law::raid_key_ok(k) || dfo_events::staff::law::staff_event_key_ok(k))
    };
    let number = |v: Option<&Value>| int(v).filter(|i| *i >= 0 && (*i as f64) <= FOE_SEQ_MAX).map(|i| i as u64);
    let mut raid = HashSet::new();
    for e in data.get("rz").and_then(Value::as_array).into_iter().flatten() {
        if raid.len() >= RAID_TAGS_MAX {
            break;
        }
        if let Some(a) = e.as_array().filter(|a| a.len() == 2) {
            if let (Some(i), true) = (number(a.first()), raid_like(&a[1])) {
                raid.insert(i);
            }
        }
    }
    let mut boss = HashSet::new();
    for e in data.get("sb").and_then(Value::as_array).into_iter().flatten() {
        if !boss.is_empty() {
            break;
        }
        if let Some(a) = e.as_array().filter(|a| a.len() == 2) {
            if let (Some(i), Some(sz)) = (number(a.first()), int(a.get(1))) {
                if STAFF_BOSS_SIZE.contains(&sz) {
                    boss.insert(i);
                }
            }
        }
    }
    boss.retain(|i| raid.contains(i));
    boss
}

impl Brain {
    /// landPuppetBlow's part the glint reads: the blow is gone and the brain engages.
    fn land(&mut self) {
        self.s.blow = None;
        self.s.state = "engage".into();
        self.n = None;
    }

    /// puppetBlowTurn's: stepped at `now`, a wind-up at or past its landing lands on this clock.
    fn turn(&mut self, now: f64) {
        self.s.seen = Some(now);
        if self.s.state == "windup" && self.s.blow.as_ref().is_some_and(|b| now >= b.land) {
            self.land();
        }
    }

    /// applyBlowRecord's wind-up and stagger, as far as the glint reads them.
    fn apply(&mut self, r: &Value, now: f64) {
        self.s.seen = Some(now);
        let wk = int(r.get("wk"));
        let kind = wk.map(|w| WIRE_KINDS[(w & 7) as usize]);
        let windup = self.s.state == "windup" && self.s.blow.is_some();
        let wy = r.get("wy").and_then(Value::as_f64).is_some_and(f64::is_finite);
        let wl = r.get("wl").and_then(Value::as_f64).filter(|l| l.is_finite());
        let ws = int(r.get("ws"));
        match (kind, wk, wl) {
            (Some(kind), Some(wk), Some(wl)) if r.get("wo").is_some() && wy => {
                let landed_there = wk & WIRE_LANDED != 0;
                let n = int(r.get("wn"));
                if windup && self.n == n {
                    if landed_there {
                        self.land();
                    }
                } else {
                    if windup {
                        self.land();
                    }
                    if !landed_there && n != self.wn {
                        let iron = wk & WIRE_IRON != 0;
                        let left = (wl / 1000.0).max(0.001);
                        let nominal = blow(kind).map_or(0.0, |b| b.windup) + if iron { TELL_IRON_EXTRA } else { 0.0 };
                        let total = nominal.max(left);
                        let start = now + left - total;
                        self.s.blow = Some(BrainBlow {
                            start,
                            land: start + total,
                            guard: if iron { "iron" } else { "poise" }.into(),
                            feint: wk & WIRE_FEINT != 0,
                            color: Some(if iron { IRON_COLOR } else { BLOW_COLOR }),
                            ..BrainBlow::default()
                        });
                        self.s.state = "windup".into();
                        self.n = n;
                        self.wn = n;
                    }
                }
            }
            _ if windup && self.s.blow.as_ref().is_some_and(|b| now < b.land - 0.05) => self.land(),
            _ => {}
        }
        match ws {
            Some(1) if self.s.state != "windup" => self.s.state = "staggered".into(),
            Some(2) if self.s.state != "windup" => self.s.state = "overreach".into(),
            Some(1 | 2) => {}
            _ if self.s.state == "staggered" || self.s.state == "overreach" => self.s.state = "engage".into(),
            _ => {}
        }
    }
}

impl FoeBook {
    /// A word the relay told (`relay::Event::Feature`) at the puppets' clock `now`, seconds: whether it was a foes
    /// frame (`onFoes`, `onOwnFoes`: the owner's id and its frame).
    pub fn heard(&mut self, on: &str, args: &[Value], now: f64) -> bool {
        if on != "onFoes" && on != "onOwnFoes" {
            return false;
        }
        if let (Some(owner), Some(data)) = (args.first().and_then(Value::as_str), args.get(1)) {
            self.frame(owner, data, now);
        }
        true
    }

    /// One owner's frame (`{n?, full?, f: [records], sb?, rz?}`): the game server's stream under GS_FOE_OWNER comes
    /// in here too.
    pub fn frame(&mut self, owner: &str, data: &Value, now: f64) {
        let Some(list) = data.get("f").and_then(Value::as_array) else { return };
        if owner.is_empty() {
            return;
        }
        let o = self.owners.entry(owner.to_string()).or_default();
        if let Some(n) = data.get("n").and_then(Value::as_f64).filter(|n| n.is_finite()) {
            if o.n.is_some_and(|was| n <= was) {
                return;
            }
            o.n = Some(n);
        }
        let bosses = staff_bosses(data);
        let mut seen = HashSet::new();
        for raw in list {
            let Some(r) = rec(raw) else { continue };
            seen.insert(r.i);
            let stale =
                o.foes.get(&r.i).is_some_and(|f| (r.t.is_some() && r.t != f.kind) || (r.d == Some(0) && f.dead));
            if stale {
                o.foes.remove(&r.i);
            }
            let f = o.foes.entry(r.i).or_default();
            if r.t.is_some() {
                f.kind = r.t;
            }
            if r.h.is_some() {
                f.health = r.h;
            }
            if r.k.is_some() {
                f.max = r.k;
            }
            if let Some(d) = r.d {
                f.dead = d == 1;
            }
            // a puppet stands as an elite, or as the event's mini boss, and stays one
            f.elite |= r.z;
            f.staff_boss |= bosses.contains(&r.i);
            let blows = r.raw.get("wk").is_some() || r.raw.get("ws").is_some() || f.brain.is_some();
            if r.d != Some(1) && blows {
                f.brain.get_or_insert_with(Brain::default).apply(r.raw, now);
            }
        }
        if data.get("full").and_then(Value::as_f64) == Some(1.0) {
            o.foes.retain(|i, _| seen.contains(i));
        }
    }

    /// Everything heard let go (the player left the place).
    pub fn clear(&mut self) {
        self.owners.clear();
    }

    /// The tells at `now` (the puppets' clock, seconds; each brain stepped as puppetBlowTurn steps it), `in_cell` the
    /// open world's numbering of the pulse's phase (else a dungeon's), `reduced` the viewer's reduced motion.
    // the JS's own 6.28, not TAU
    #[allow(clippy::approx_constant)]
    pub fn tells(&mut self, now: f64, in_cell: bool, reduced: bool) -> Vec<FoeTell> {
        let mut out = Vec::new();
        let mut owners: Vec<_> = self.owners.iter_mut().collect();
        owners.sort_by(|a, b| a.0.cmp(b.0));
        for (owner, o) in owners {
            for (&id, f) in o.foes.iter_mut() {
                let seq = if in_cell { id as f64 } else { f.kind.map_or(f64::NAN, f64::from) };
                let glint = f.brain.as_mut().and_then(|b| {
                    b.turn(now);
                    foe_glint(Some(&b.s), now, reduced)
                });
                out.push(FoeTell {
                    owner: owner.clone(),
                    id,
                    kind: f.kind,
                    health: f.health,
                    max: f.max,
                    dead: f.dead,
                    elite: f.elite,
                    staff_boss: f.staff_boss,
                    phase: (seq * 1.7) % 6.28,
                    glint,
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_frame_stands_its_records_and_a_full_one_takes_the_rest_down() {
        let mut b = FoeBook::default();
        b.heard(
            "onFoes",
            &[json!("p1"), json!({"n": 2, "f": [{"i": 3, "t": 5, "h": 40, "z": 1}, {"i": 4, "t": 6}]})],
            0.0,
        );
        b.heard("onFoes", &[json!("p1"), json!({"n": 1, "f": [{"i": 3, "h": 1}]})], 0.0);
        let t = b.tells(0.0, true, false);
        assert_eq!((t.len(), t[0].health, t[0].elite), (2, Some(40.0), true), "an older frame is not the world");
        b.heard("onFoes", &[json!("p1"), json!({"n": 3, "full": 1, "f": [{"i": 3, "h": 30}]})], 0.0);
        assert_eq!(b.tells(0.0, true, false).len(), 1);
    }

    #[test]
    fn a_wind_up_glints_until_it_lands_and_a_feint_never() {
        let mut b = FoeBook::default();
        let w = json!({"i": 1, "t": 5, "wk": 0, "wy": 0.5, "wl": 700, "wo": [0, 0, 0], "wn": 9});
        b.frame("p1", &json!({"f": [w]}), 10.0);
        let g = b.tells(10.0, true, false)[0].glint.expect("a lunge winds up");
        assert_eq!(&g[..3], &BLOW_COLOR);
        assert!(b.tells(10.71, true, false)[0].glint.is_none(), "landed on this clock");
        let f = json!({"i": 1, "wk": 16, "wy": 0.5, "wl": 700, "wo": [0, 0, 0], "wn": 10});
        b.frame("p1", &json!({"f": [f]}), 11.0);
        assert!(b.tells(11.0, true, false)[0].glint.is_none());
    }
}
