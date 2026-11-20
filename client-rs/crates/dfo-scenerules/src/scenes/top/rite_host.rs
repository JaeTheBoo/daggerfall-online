//! The faithful's rite at its circle (`src/scenes/riteHost.js` `createRiteHost`), its rules as plain structs: the
//! hub's word of a broken rite and of a circle cleared, which of the day's faithful stand, each fall counted once,
//! whether to stand them now, the rite's word to its cell, and the opening's line. The stone, tents, flames, smoke and
//! the foes' bodies are the drawing thread's and the host's.
//!
//! CLIENT-DECIDES:
//! - src/scenes/riteHost.js:637 `chest`: with no home holding the stock, the casket's pieces are rolled here
//!   (`riteChestItems(level(), rolls)`, `Math.random` by default) and seeded once the rite is broken. The server needs
//!   the day, the character and its level, and should roll the chest itself.
//! - src/scenes/riteHost.js:510 `counted`: the falls this character saw (`riteMemory` - slain by career, the Summoner's fall) are
//!   kept in its own save and sent as the rite's word (`s`, `f`, `c`). The server needs the kills by the circle's tag
//!   (`riteKillTag`), which the game server already hears.

use std::collections::{BTreeMap, HashSet};

use dfo_events::gate::rite::{
    rite_faithful_of, rite_local_of, rite_roster_fell, rite_stands, rite_window, Faithful, RITE_CAREERS,
    RITE_FAITHFUL_MAX, RITE_WORD_MS,
};
use dfo_sysb::nr::rite_chest::RiteDay;
use dfo_wire::relay::limits::GATE_TOP_MAX;
use serde_json::{json, Value};

use crate::js::{is_safe_integer, number_to_string as num_str};

/// `RITE_SPRING_M`: the faithful are sprung by a player this near the circle; the opening's line is said this near.
pub const RITE_SPRING_M: f64 = 100.0;
/// `RITE_RESAY_MS`: a changed word is said once more this long after.
pub const RITE_RESAY_MS: f64 = 1000.0;
/// `RITE_ORPHAN_MS`: a peer quiet this long holds the faithful no longer.
pub const RITE_ORPHAN_MS: f64 = 10_000.0;
/// `RITE_RESTAND_MS`: the faithful are stood again no sooner than this.
pub const RITE_RESTAND_MS: f64 = 5000.0;
/// `RITE_TEXT.pass`.
pub const RITE_PASS: &str = "The faithful pass into the breach.";
const BROKEN_KEPT: usize = 8;

/// `circleKey(d, px, py)`.
pub fn circle_key(d: f64, px: f64, py: f64) -> String {
    format!("{}:{},{}", num_str(d), num_str(px), num_str(py))
}

/// `listOf`: "a, b and c".
fn list_of(xs: &[String]) -> String {
    match xs.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

/// `RITE_TEXT.broken({ near, by, n })`: the hub's word of this screen's circle.
pub fn rite_broken_line(near: &str, by: &[String], n: f64) -> String {
    let names: Vec<String> = by.iter().filter(|x| !x.is_empty()).take(GATE_TOP_MAX as usize).cloned().collect();
    let others = if is_safe_integer(n) { 0f64.max(n - names.len() as f64) } else { 0.0 };
    let by_words = if names.is_empty() {
        String::new()
    } else {
        let mut all = names;
        if others > 0.0 {
            all.push(format!("{} other{}", num_str(others), if others == 1.0 { "" } else { "s" }));
        }
        format!(", by {}", list_of(&all))
    };
    format!("The faithful's rite is broken near {near}{by_words}.")
}

/// Who broke a rite, as the hub said it.
#[derive(Clone, Debug, PartialEq)]
pub struct Broken {
    pub by: Vec<String>,
    pub n: f64,
}

/// The hub's words: the circles whose rite is broken and those whose faithful every one fell (with when, relay ms;
/// 0 unknown), the last few of each, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RiteWords {
    broken: Vec<(String, Broken)>,
    cleared: Vec<(String, f64)>,
}

fn keep_last<T>(rows: &mut Vec<(String, T)>, k: String, v: T) {
    rows.retain(|(key, _)| *key != k);
    rows.push((k, v));
    if rows.len() > BROKEN_KEPT {
        rows.remove(0);
    }
}

impl RiteWords {
    /// `onBroken(w)`: the hub's word (`src/net/wire.js validRiteOut`) - broken, or (`k` "cl") cleared.
    pub fn on_broken(&mut self, w: &Value) {
        let safe = |k: &str| w.get(k).and_then(Value::as_f64).filter(|x| is_safe_integer(*x));
        let (Some(d), Some(px), Some(py)) = (safe("d"), safe("px"), safe("py")) else { return };
        let k = circle_key(d, px, py);
        if w.get("k") == Some(&json!("cl")) {
            let at = safe("at").filter(|a| *a > 0.0).unwrap_or(0.0);
            keep_last(&mut self.cleared, k, at);
            return;
        }
        let by: Vec<String> = w
            .get("by")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()).map(String::from).collect())
            .unwrap_or_default();
        let n = safe("n").map_or(by.len() as f64, |n| n.max(by.len() as f64));
        keep_last(&mut self.broken, k, Broken { by, n });
    }
    /// `brokenHere` by key.
    pub fn broken(&self, key: &str) -> Option<&Broken> {
        self.broken.iter().find(|(k, _)| k == key).map(|(_, b)| b)
    }
    /// `isBroken(day, px, py)`.
    pub fn is_broken(&self, day: f64, px: f64, py: f64) -> bool {
        self.broken(&circle_key(day, px, py)).is_some()
    }
    /// `clearedHere` by key.
    pub fn cleared(&self, key: &str) -> bool {
        self.cleared.iter().any(|(k, _)| k == key)
    }
    /// `isCleared(day, px, py, ownEyes)`: the hub's word, or (`own_eyes`) what this character saw (`seen`, riteSeen),
    /// the Summoner's fall the broken word counting as seen.
    pub fn is_cleared(&self, day: f64, px: f64, py: f64, own_eyes: bool, seen: Option<&RiteDay>) -> bool {
        let k = circle_key(day, px, py);
        if self.cleared(&k) {
            return true;
        }
        if !own_eyes {
            return false;
        }
        seen.is_some_and(|m| rite_roster_fell(day, Some(&slain_of(m)), m.fell != 0.0 || self.broken(&k).is_some()))
    }
    /// `clearedAt(day, px, py)`: when the hub said it (relay ms), or NaN.
    pub fn cleared_at(&self, day: f64, px: f64, py: f64) -> f64 {
        let k = circle_key(day, px, py);
        self.cleared.iter().find(|(key, _)| *key == k).map(|(_, a)| *a).filter(|a| *a > 0.0).unwrap_or(f64::NAN)
    }
}

/// A day's memory's slain, as `riteRosterFell` reads them.
pub fn slain_of(m: &RiteDay) -> BTreeMap<String, f64> {
    m.slain.iter().filter_map(|(k, v)| v.as_f64().map(|n| (k.clone(), n))).collect()
}

/// `survivors()`: which of the day's faithful stand (each with its place in the roster) - every one this character has
/// not seen fall; never the Summoner once he fell or the rite broke; none once the hub says every one fell.
pub fn survivors(day: f64, mem: &RiteDay, broken: bool, cleared: bool) -> Vec<(Faithful, usize)> {
    if cleared {
        return Vec::new();
    }
    let mut left = slain_of(mem);
    let mut out = Vec::new();
    for (i, m) in rite_faithful_of(day).into_iter().enumerate() {
        if m.summoner {
            if mem.fell == 0.0 && !broken {
                out.push((m, i));
            }
            continue;
        }
        if let Some(n) = left.get_mut(&num_str(m.career)).filter(|n| **n > 0.0) {
            *n -= 1.0;
            continue;
        }
        out.push((m, i));
    }
    out
}

/// One foe as `tend` reads it: its own number (a copy's `puppet:seq`), its career and role, whether it stands on this
/// circle's site, fell with a body, is a peer's copy, was struck, and has a target.
#[derive(Clone, Debug, PartialEq)]
pub struct RiteFoe {
    pub key: String,
    pub career: f64,
    pub role: Option<bool>,
    pub own_site: bool,
    pub dead: bool,
    pub corpse: bool,
    pub puppet: bool,
    pub struck: bool,
}

/// What `maybeStand` asks of the host.
#[derive(Clone, Debug, PartialEq)]
pub enum StandCall {
    /// Nothing now.
    Wait,
    /// Stand these (roster places); `forget_peer` their quiet owner forgotten first.
    Stand { todo: Vec<usize>, forget_peer: bool },
}

/// The circle's own state between frames.
#[derive(Clone, Debug, PartialEq)]
pub struct RiteCircle {
    pub day: f64,
    pub px: f64,
    pub py: f64,
    pub key: String,
    pub spawned: bool,
    pub stand_at: f64,
    pub pending: u32,
    pub retry: Vec<usize>,
    pub own_live: u32,
    pub pup_live: u32,
    counted: HashSet<String>,
    pub passed: bool,
    word_at: f64,
    said_key: f64,
    resay_at: f64,
}

impl RiteCircle {
    /// `enter(s)`: the day's circle at pixel (px, py).
    pub fn new(day: f64, px: f64, py: f64) -> Self {
        RiteCircle {
            day,
            px,
            py,
            key: circle_key(day, px, py),
            spawned: false,
            stand_at: f64::NEG_INFINITY,
            pending: 0,
            retry: Vec::new(),
            own_live: 0,
            pup_live: 0,
            counted: HashSet::new(),
            passed: false,
            word_at: f64::NEG_INFINITY,
            said_key: -1.0,
            resay_at: f64::INFINITY,
        }
    }
    /// `stand(t, todo)`: the roster places to spawn now (each pending until it lands); none stands for nobody.
    pub fn stand(&mut self, t: f64, todo: Vec<usize>) -> Vec<usize> {
        self.stand_at = t;
        if todo.is_empty() {
            self.spawned = true;
        }
        self.pending += todo.len() as u32;
        todo
    }
    /// One spawn landed (`ok`) or failed, `open` the circle still here and the breach unopened. Answers whether the
    /// site is let go (`unsprang`: none stood).
    pub fn landed(&mut self, i: usize, ok: bool, open: bool) -> bool {
        self.pending -= 1;
        if !ok && open {
            self.retry.push(i);
        }
        if ok && open {
            self.spawned = true;
        }
        self.pending == 0 && !self.spawned && open
    }
    /// `counted(f, ...)`: one of the faithful seen dead with a body, once.
    fn counted(&mut self, f: &RiteFoe, summoner: bool, holds: bool, mem: &mut RiteDay) {
        if !self.counted.insert(f.key.clone()) {
            return;
        }
        if summoner {
            if holds {
                mem.fell = 1.0;
            }
            return;
        }
        if RITE_CAREERS.contains(&f.career) {
            let k = num_str(f.career);
            let n = mem.slain.get(&k).and_then(Value::as_f64).unwrap_or(0.0);
            mem.slain.insert(k, json!(f64::from(RITE_FAITHFUL_MAX).min(n + 1.0)));
        }
    }
    /// `tend(holds)`'s count: my own standing, the peers' copies, the struck mark and each fall with a body counted.
    pub fn tend(&mut self, foes: &[RiteFoe], holds: bool, mem: &mut RiteDay) {
        let (mut own, mut pup) = (0, 0);
        for f in foes.iter().filter(|f| f.own_site) {
            let summoner = f.role.unwrap_or(f.career == dfo_events::gate::rite::RITE_SUMMONER_CAREER);
            if mem.struck == 0.0 && f.struck {
                mem.struck = 1.0;
            }
            if f.dead {
                if f.corpse {
                    self.counted(f, summoner, holds, mem);
                }
                continue;
            }
            if f.puppet {
                pup += 1;
            } else {
                own += 1;
            }
        }
        self.own_live = own;
        self.pup_live = pup;
        if own > 0 {
            self.spawned = true;
        }
    }
    /// `maybeStand(t)`: whether to stand the faithful now.
    pub fn maybe_stand(
        &mut self,
        t: f64,
        peer_sprang: bool,
        peer_held_ago: f64,
        cleared: bool,
        mem: &RiteDay,
        broken: bool,
    ) -> StandCall {
        if self.pup_live > 0 || peer_sprang || cleared {
            self.retry.clear();
        }
        if self.pending > 0 || self.pup_live > 0 || t - self.stand_at < RITE_RESTAND_MS {
            return StandCall::Wait;
        }
        if !self.retry.is_empty() && !peer_sprang {
            let roster = rite_faithful_of(self.day);
            let todo: Vec<usize> = std::mem::take(&mut self.retry)
                .into_iter()
                .filter(|&i| !roster[i].summoner || (mem.fell == 0.0 && !broken))
                .collect();
            return StandCall::Stand { todo: self.stand(t, todo), forget_peer: false };
        }
        if self.own_live > 0 {
            return StandCall::Wait;
        }
        let mut forget_peer = false;
        if peer_sprang {
            if !(peer_held_ago >= RITE_ORPHAN_MS) {
                return StandCall::Wait;
            }
            forget_peer = true;
            self.spawned = false;
        }
        if self.spawned {
            return StandCall::Wait;
        }
        let todo = survivors(self.day, mem, broken, cleared).into_iter().map(|(_, i)| i).collect();
        StandCall::Stand { todo: self.stand(t, todo), forget_peer }
    }
    /// `word(t)`: the rite's word to its cell (`{ d, px, py, s, f, c }`) when due; `send` answers whether it went.
    pub fn word(&mut self, t: f64, mem: &RiteDay, broken: bool, send: impl FnOnce(Value) -> bool) {
        let s = if mem.struck != 0.0 { 1.0 } else { 0.0 };
        let f = if mem.fell != 0.0 { 1.0 } else { 0.0 };
        let c = if rite_roster_fell(self.day, Some(&slain_of(mem)), mem.fell != 0.0 || broken) { 1.0 } else { 0.0 };
        let k = s * 4.0 + f * 2.0 + c;
        let changed = k != self.said_key;
        if !changed && t - self.word_at < RITE_WORD_MS && t < self.resay_at {
            return;
        }
        if !send(json!({ "d": self.day, "px": self.px, "py": self.py, "s": s, "f": f, "c": c })) {
            return;
        }
        self.resay_at = if changed && k > 0.0 { t + RITE_RESAY_MS } else { f64::INFINITY };
        self.word_at = t;
        self.said_key = k;
    }
    /// `pass(d)`: the opening - `standing` my faithful still up, `d` my distance. Answers whether its line is said.
    pub fn pass(&mut self, standing: u32, d: f64, mem: &mut RiteDay) -> bool {
        self.passed = true;
        if standing > 0 && mem.passed == 0.0 && d <= RITE_SPRING_M {
            mem.passed = 1.0;
            return true;
        }
        false
    }
}

/// What the rite's frame asks of the host, in its order.
#[derive(Clone, Debug, PartialEq)]
pub enum RiteDo {
    /// The circle's own foes dropped.
    Drop,
    /// The sprang flag cleared (the circle gone).
    Unsprang,
    /// A peer's stand forgotten.
    Forget,
    /// The faithful sprang this frame.
    Sprang,
    /// One of the day's faithful stood: its roster index and career.
    Spawn { index: usize, career: f64 },
    /// A line said (a broken rite's).
    Say(String),
    /// A line said near the circle (the faithful passing).
    Near(&'static str),
    /// The rite's word to its cell.
    Send(Value),
}

/// One frame's reads: whether a rite may stand here at all (`on`), the circle's foes as the host sees them, my feet
/// (`[x, y, z]`, None for none), and a peer's stand (sprang, and how long ago it held).
pub struct RiteFrame<'a> {
    pub on: bool,
    pub foes: &'a [RiteFoe],
    pub feet: Option<[f64; 3]>,
    pub peer_sprang: bool,
    pub peer_held_ago: f64,
}

/// The rite as the host keeps it: the circle while it stands, the days' memory, the hub's words, the day and the
/// circle's pixel, and the town the lines name.
pub struct RiteHost {
    pub c: Option<RiteCircle>,
    pub mem: RiteDay,
    pub words: RiteWords,
    pub day: f64,
    pub px: f64,
    pub py: f64,
    pub near: String,
}

impl RiteHost {
    /// The host's frame (src/scenes/riteHost.js `update`) at time `t`: the circle made or dropped, the foes tended, the faithful
    /// stood, the broken line said once, the pass at the window's end, and the word sent within reach.
    pub fn frame(&mut self, t: f64, f: &RiteFrame) -> Vec<RiteDo> {
        let mut out = Vec::new();
        let (day, px, py) = (self.day, self.px, self.py);
        if !f.on || !rite_stands(day, t, None) {
            if self.c.take().is_some() {
                out.push(RiteDo::Drop);
                out.push(RiteDo::Unsprang);
            }
            return out;
        }
        let c = self.c.get_or_insert_with(|| RiteCircle::new(day, px, py));
        let [lx, lz] = rite_local_of(day);
        let d = f.feet.map_or(f64::INFINITY, |p| dfo_motor::jsmath::hypot2(p[0] - lx, p[2] - lz));
        let (from, to) = rite_window(day);
        let holds = t >= from && t < to;
        let broken = self.words.broken(&c.key).cloned();
        let cleared = self.words.cleared(&c.key);
        let mem = self.mem.memory(day);
        if d <= 200.0 {
            c.tend(f.foes, holds, mem);
        }
        if c.own_live > 0 && cleared {
            out.push(RiteDo::Drop);
            c.own_live = 0;
        }
        if holds && d <= RITE_SPRING_M {
            if let StandCall::Stand { todo, forget_peer } =
                c.maybe_stand(t, f.peer_sprang, f.peer_held_ago, cleared, mem, broken.is_some())
            {
                if forget_peer {
                    out.push(RiteDo::Forget);
                }
                if !todo.is_empty() {
                    out.push(RiteDo::Sprang);
                }
                let roster = rite_faithful_of(day);
                for index in todo {
                    out.push(RiteDo::Spawn { index, career: roster[index].career });
                }
            }
        }
        if let Some(b) = broken.as_ref().filter(|_| holds && mem.said_broken == 0.0) {
            mem.said_broken = 1.0;
            out.push(RiteDo::Say(rite_broken_line(&self.near, &b.by, b.n)));
        }
        if !holds && t >= to && !c.passed {
            let standing = f.foes.iter().filter(|v| v.own_site && !v.dead).count() as u32;
            out.push(RiteDo::Drop);
            if c.pass(standing, d, mem) {
                out.push(RiteDo::Near(RITE_PASS));
            }
        }
        if holds && d <= 55.0 {
            c.word(t, mem, broken.is_some(), |w| {
                out.push(RiteDo::Send(w));
                true
            });
        }
        out
    }
}
