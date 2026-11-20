//! `src/scenes/gsLedHost.js`: the page's own foes the game server holds. The page still stands, steps and draws
//! them; the server holds their sheets and health, rolls every melee blow on them and every blow they land, and says
//! when they die. The page asks the server to hold each plain foe as it stands (`stand` with `ld`), says where its
//! held foes are every LED_REPORT_MS (`led`), lets one go (`gone`), and lands what comes back (`stood`, the stream's
//! records, `blow`, `harm`).
//!
//! The foes are the app's: [`LedWorld`] answers what the host reads of a pool and a foe, by the app's own key for
//! each. What the JS keeps on a foe object (`_gs`, `_gsAsk`, `_gsOwn`...) the host keeps by that key.

use super::{in_room, Mode, RoomAt, Send};
use dfo_wire::gs::down::read_down;
use dfo_wire::gs::GS_LED_MAX;
use indexmap::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

/// `LED_REPORT_MS`: how often the page says where its held foes stand.
pub const LED_REPORT_MS: f64 = 200.0;
/// `LED_ASK_AGAIN_MS`: a refused foe is asked for again after this long, doubling each time.
pub const LED_ASK_AGAIN_MS: f64 = 2000.0;
/// `LED_ASK_AGAIN_MOST_MS`: to at most this.
pub const LED_ASK_AGAIN_MOST_MS: f64 = 30_000.0;
/// `LED_ASK_LOST_MS`: an ask with no answer this long is taken as refused.
pub const LED_ASK_LOST_MS: f64 = 5000.0;
/// `ledStandLaw.js` LED_STAND_M: the server stands a foe this near its asker's body at most.
pub const LED_STAND_M: f64 = 250.0;

/// A foe as the host reads it, by the app's key.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LedFoe {
    /// Its number in its pool (`pool.numberOf(f)`).
    pub number: i64,
    /// Its species.
    pub mobile: f64,
    /// Its feet and its yaw, on the page.
    pub feet: [f64; 3],
    /// Its yaw, when its brain has one.
    pub yaw: Option<f64>,
    /// It is dead.
    pub dead: bool,
    /// Another page stands it (`f.puppet || f._ownFrom != null`).
    pub puppet: bool,
    /// Of a kind the server holds (`ledKind`).
    pub kind: bool,
    /// Its ask waits: a world event's tag is awaited, or a grant is still owed.
    pub waits: bool,
    /// Female (`g`), at peace (`pc`), a wild stand (`wl`).
    pub female: bool,
    /// At peace with the player.
    pub peaceful: bool,
    /// A wild stand of its pool.
    pub wild: bool,
    /// The ask's grant (`ledGrant`), marks (`ledMarks`), terms (`ledTerms`) and event tag (`eventAsk`).
    pub grant: Map<String, Value>,
    /// The marks.
    pub marks: Map<String, Value>,
    /// The terms.
    pub terms: Map<String, Value>,
    /// The event tag.
    pub event: Map<String, Value>,
    /// A body the server carried from the last room (`_gsCarry`), and where it lies.
    pub carry: bool,
    /// Where its body lies, when it has one.
    pub corpse_at: Option<[f64; 3]>,
    /// It lies as a corpse.
    pub corpse: bool,
    /// Its body carries the server's list (`bodies.holds(f)`).
    pub body_held: bool,
    /// Its body was answered no list (`_gsBody === false`), or none was asked (`_gsBody == null`).
    pub body_refused: bool,
    /// No body word yet.
    pub body_unset: bool,
}

/// What the host reads of the pools.
pub trait LedWorld {
    /// The pools stepping where the player is (`ledPools()`).
    fn pools(&self) -> Vec<u32>;
    /// A pool's foes (`pool.list()`).
    fn list(&self, pool: u32) -> Vec<u64>;
    /// A foe, or None for one no longer standing anywhere.
    fn foe(&self, key: u64) -> Option<LedFoe>;
    /// The pool's puppet of `owner`'s ask `n` (`pool.puppetOf`).
    fn puppet_of(&mut self, pool: u32, owner: &str, n: i64, dead: bool) -> Option<u64>;
}

/// What the led host tells the game.
#[derive(Debug, Clone, PartialEq)]
pub enum LedEvent {
    /// The server holds foes in this room or not (`setDungeonServed`, `setLedHost`, `setServedFoeCasts`).
    Served {
        /// Live.
        live: bool,
        /// Live in a dungeon.
        dungeon: bool,
    },
    /// The server holds the foe as `i` (its `_encId` where its pool names encounters); `own` when the ask was mine.
    Hold {
        /// The foe.
        key: u64,
        /// The server's number.
        i: i64,
        /// My own foe.
        own: bool,
    },
    /// The foe is the page's own again: it takes the server's health whole when held again.
    LetGo(u64),
    /// A held foe's record: its health, its death (by another player's blow or mine), the server's wrath, ward and
    /// what lingers (`servedTraits`, `pool.sync`, `setServedLingering`; `countServedKill` for my blow on a puppet).
    Sync {
        /// The foe.
        key: u64,
        /// The stream's record.
        record: Value,
        /// Another player's blow felled it.
        by_other: bool,
        /// Mine did.
        mine: bool,
    },
    /// A foe that fell on this page alone: its body is no roll of the server's (`bodies.lives`).
    Lives(u64),
    /// A body with no place in this cell: it lies in the cell behind (`bodies.away`).
    Away(u64),
    /// My held foe died by the server's word: its body takes the server's list (`bodies.fell`).
    Fell(u64),
    /// The body is forgotten (`bodies.forget`).
    Forget(u64),
    /// The server's verdict on my swing at a held foe, played (`landServedBlow`); `land` the damage the pool lands
    /// on my own foe. The game answers whether it played it.
    Blow {
        /// The foe.
        key: u64,
        /// The frame.
        frame: Value,
        /// Damage to land on my own foe.
        land: Option<f64>,
    },
    /// A held foe's melee blow at my player, rolled by the server, landed once (`pool.blow`).
    Harm {
        /// The foe.
        key: u64,
        /// The frame.
        frame: Value,
    },
    /// A held foe's blow at another, the server's verdict (`gsMaulHost.js`).
    Maul(Value),
    /// A `loot` frame for my held foes' bodies (`gsBodyHost.js`).
    Loot(Value),
}

/// What the page knows at a pump or an ask.
pub struct LedPump<'a> {
    /// The page's clock, ms.
    pub now: f64,
    /// The world's mode.
    pub mode: Mode,
    /// The room's frame, or None while it has none.
    pub frame: Option<&'a RoomAt<'a>>,
    /// The player's body on the page.
    pub body: Option<[f64; 3]>,
    /// The room was told where the body stands, LED_BODY_MS ago.
    pub body_told: bool,
}

#[derive(Debug, Clone, Default)]
struct Kept {
    gs: Option<i64>,
    ask: Option<i64>,
    pool: Option<u32>,
    own: bool,
    dead_by_server: bool,
    marks: String,
    event: Option<String>,
    carry_no: Option<u32>,
}

/// `modeOfRoom`.
fn mode_of_room(room: Option<&str>) -> Option<Mode> {
    let r = room?;
    if r.starts_with("interior:") {
        Some(Mode::Interior)
    } else if crate::rooms::is_cell_room(r) {
        Some(Mode::Exterior)
    } else if r.starts_with("dungeon:") {
        Some(Mode::Dungeon)
    } else {
        None
    }
}

fn int(v: Option<&Value>) -> Option<i64> {
    v.and_then(Value::as_f64)
        .filter(|n| n.fract() == 0.0 && n.abs() < 9.0e15)
        .map(|n| n as i64)
}

fn text(m: &Map<String, Value>) -> String {
    crate::js::stringify(&Value::Object(m.clone()))
}

/// The led host for one socket.
#[derive(Debug, Clone, Default)]
pub struct LedHost {
    live: bool,
    room_mode: Option<Mode>,
    kept: HashMap<u64, Kept>,
    waits: HashMap<u64, (u32, f64)>,
    asked: IndexMap<i64, u64>,
    held: IndexMap<i64, u64>,
    reported_at: Option<f64>,
    unanswered: IndexMap<i64, f64>,
    lost: IndexSet<i64>,
    welcomes: u32,
    led_ids: HashSet<i64>,
}

impl LedHost {
    /// A host holding nothing.
    pub fn new() -> Self {
        Self::default()
    }
    /// The server holds foes in this room.
    pub fn live(&self) -> bool {
        self.live
    }
    /// The held foes by the server's number.
    pub fn held_foes(&self) -> &IndexMap<i64, u64> {
        &self.held
    }
    /// My asks by their number.
    pub fn asked(&self) -> &IndexMap<i64, u64> {
        &self.asked
    }
    /// When a refused foe is asked for again, and how often it was refused.
    pub fn wait_of(&self, key: u64) -> Option<(u32, f64)> {
        self.waits.get(&key).copied()
    }

    /// What the host keeps on a foe: the server's number, its ask's number, and whether it is my own held foe.
    pub fn kept_of(&self, key: u64) -> (Option<i64>, Option<i64>, bool) {
        self.kept
            .get(&key)
            .map_or((None, None, false), |k| (k.gs, k.ask, k.own))
    }

    fn here(&self, mode: Mode) -> bool {
        self.live && self.room_mode == Some(mode)
    }

    /// `door.held`: the server holds this foe.
    pub fn held(&self, key: u64) -> bool {
        self.live
            && self
                .kept
                .get(&key)
                .and_then(|k| k.gs)
                .is_some_and(|i| self.held.get(&i) == Some(&key))
    }
    /// The server's number of a held foe.
    pub fn number_of(&self, key: u64) -> Option<i64> {
        self.held(key)
            .then(|| self.kept.get(&key).and_then(|k| k.gs))
            .flatten()
    }

    fn hold(&mut self, key: u64, i: i64, pool: Option<u32>, own: bool, out: &mut Vec<LedEvent>) {
        let k = self.kept.entry(key).or_default();
        if let Some(old) = k.gs.filter(|g| *g != i) {
            self.held.shift_remove(&old);
        }
        k.gs = Some(i);
        k.pool = pool;
        k.own = own;
        self.held.insert(i, key);
        out.push(LedEvent::Hold { key, i, own });
    }

    fn let_go(&mut self, key: u64, out: &mut Vec<LedEvent>) {
        if let Some(k) = self.kept.remove(&key) {
            if let Some(i) = k.gs.filter(|i| self.held.get(i) == Some(&key)) {
                self.held.shift_remove(&i);
            }
            if let Some(n) = k.ask.filter(|n| self.asked.get(n) == Some(&key)) {
                self.asked.shift_remove(&n);
            }
            // the carry's room number is the foe's, not the hold's
            if k.carry_no.is_some() {
                self.kept.insert(
                    key,
                    Kept {
                        carry_no: k.carry_no,
                        ..Kept::default()
                    },
                );
            }
        }
        out.push(LedEvent::LetGo(key));
    }

    fn refused(&mut self, key: u64, now: f64) {
        let tries = self.waits.get(&key).map_or(0, |w| w.0) + 1;
        let wait = (LED_ASK_AGAIN_MS * 2f64.powi(tries as i32 - 1)).min(LED_ASK_AGAIN_MOST_MS);
        self.waits.insert(key, (tries, now + wait));
    }

    fn forget(&mut self, out: &mut Vec<LedEvent>) {
        self.unanswered.clear();
        self.lost.clear();
        let keys: Vec<u64> = self
            .held
            .values()
            .chain(self.asked.values())
            .copied()
            .collect();
        for key in keys {
            self.let_go(key, out);
        }
        self.held.clear();
        self.asked.clear();
        self.led_ids.clear();
        self.waits.clear();
    }

    /// The welcome's word for `room`: a new room on the server, so every foe is the page's own until asked again.
    pub fn welcome(&mut self, on: bool, room: Option<&str>) -> Vec<LedEvent> {
        let mut out = Vec::new();
        self.forget(&mut out);
        self.welcomes += 1;
        self.room_mode = mode_of_room(room);
        self.live = on && self.room_mode.is_some();
        out.push(LedEvent::Served {
            live: self.live,
            dungeon: self.live && self.room_mode == Some(Mode::Dungeon),
        });
        out
    }

    /// The socket closed or left the room: every foe is the page's own again.
    pub fn stop(&mut self) -> Vec<LedEvent> {
        let mut out = Vec::new();
        self.live = false;
        self.room_mode = None;
        self.forget(&mut out);
        out.push(LedEvent::Served {
            live: false,
            dungeon: false,
        });
        out
    }

    /// `door.stand`: an own foe of `pool` just stood, and the server is asked to hold it. Whether it was asked.
    pub fn stand(
        &mut self,
        key: u64,
        pool: u32,
        at: &LedPump,
        world: &dyn LedWorld,
        send: Send,
    ) -> bool {
        let Some(f) = world.foe(key) else {
            return false;
        };
        if f.waits {
            return false;
        }
        let k = self.kept.get(&key);
        let eligible = !f.puppet && !f.dead && f.kind;
        let due = at.now >= self.waits.get(&key).map_or(0.0, |w| w.1);
        if !self.here(at.mode)
            || !eligible
            || k.and_then(|k| k.ask).is_some()
            || !at.body_told
            || !due
        {
            return false;
        }
        let Some(p) = in_room(at.frame, f.feet) else {
            return false;
        };
        // the server stands a foe near its asker's body alone: one farther waits, and is asked for as the player nears
        if let Some(me) = at.body {
            let b = in_room(at.frame, me).unwrap_or(p);
            if (p[0] - b[0]).hypot(p[2] - b[2]) > LED_STAND_M {
                return false;
            }
        }
        let n = f.number;
        if self.asked.contains_key(&n) {
            return false;
        }
        let mut frame = Map::new();
        frame.insert("t".into(), json!("stand"));
        frame.extend(f.grant.clone());
        frame.insert("n".into(), json!(n));
        frame.insert("m".into(), crate::js::num(f.mobile));
        frame.insert("p".into(), json!(p.map(crate::js::num)));
        frame.insert("y".into(), crate::js::num(f.yaw.unwrap_or(0.0)));
        frame.insert("g".into(), json!(if f.female { 1 } else { 0 }));
        if f.peaceful {
            frame.insert("pc".into(), json!(1));
        }
        frame.insert("ld".into(), json!(1));
        frame.extend(f.marks.clone());
        frame.extend(f.terms.clone());
        if f.wild {
            frame.insert("wl".into(), json!(1));
        }
        frame.extend(f.event.clone());
        if !send(&Value::Object(frame)) {
            return false;
        }
        let k = self.kept.entry(key).or_default();
        k.event = Some(text(&f.event));
        k.marks = text(&f.marks);
        k.ask = Some(n);
        k.pool = Some(pool);
        self.asked.insert(n, key);
        true
    }

    /// `door.swing`: a held foe's blow at my player came due; the server is asked to roll it.
    pub fn swing(&self, key: u64, send: Send) -> bool {
        self.number_of(key)
            .is_some_and(|i| send(&json!({"t": "swing", "i": i})))
    }

    /// `door.struck` / `door.sent`: my swing reached a held foe; the blow goes up unrolled.
    ///
    /// shortcut: the swing's number and terms (gsBlowHost.js sendServedSwing) are the blow host's, not ported; the
    /// frame goes as sendServedSwing sends one with no swing kept.
    pub fn hit(&self, key: u64, send: Send) -> bool {
        self.number_of(key)
            .is_some_and(|i| send(&json!({"t": "hit", "i": i, "xs": 1, "kind": "melee", "dmg": 0})))
    }

    fn carry(&mut self, key: u64, pool: u32, f: &LedFoe, at: &LedPump, send: Send) -> bool {
        let unasked = self.kept.get(&key).and_then(|k| k.ask).is_none();
        let p = if self.here(at.mode) && unasked && at.body_told {
            in_room(at.frame, f.corpse_at.unwrap_or(f.feet))
        } else {
            None
        };
        let Some(p) = p.filter(|_| !self.asked.contains_key(&f.number)) else {
            return false;
        };
        let n = f.number;
        let k = self.kept.entry(key).or_default();
        k.ask = Some(n);
        k.pool = Some(pool);
        self.asked.insert(n, key);
        if send(
            &json!({"t": "stand", "n": n, "m": crate::js::num(f.mobile), "p": p.map(crate::js::num), "ld": 1, "cy": 1}),
        ) {
            return true;
        }
        // the frame never left: the body is asked for again at the next report
        self.asked.shift_remove(&n);
        if let Some(k) = self.kept.get_mut(&key) {
            k.ask = None;
        }
        false
    }

    /// The server's answer to an ask: the foe's number, or none (the foe stays the page's).
    pub fn stood(
        &mut self,
        frame: &Value,
        now: f64,
        world: &dyn LedWorld,
        send: Send,
    ) -> (bool, Vec<LedEvent>) {
        let mut out = Vec::new();
        let n = int(frame.get("n"));
        let i = int(frame.get("i")).filter(|i| *i > 0);
        let Some(key) = n.and_then(|n| self.asked.get(&n).copied()) else {
            // an answer to an ask taken for lost: the server lets that copy go, or it would stand unled
            if n.is_some_and(|n| self.lost.shift_remove(&n)) {
                if let Some(i) = i.filter(|i| !self.held.contains_key(i)) {
                    send(&json!({"t": "gone", "i": i}));
                }
            }
            return (false, out);
        };
        let n = n.unwrap_or_default();
        let dead = world.foe(key).is_none_or(|f| f.dead);
        if let Some(i) = i {
            let pool = self.kept.get(&key).and_then(|k| k.pool);
            self.hold(key, i, pool, true, &mut out);
            // a body the server carried here lies dead by the server's word: its list is laid on it again
            if dead {
                self.kept.entry(key).or_default().dead_by_server = true;
            }
            self.waits.remove(&key);
            return (true, out);
        }
        self.asked.shift_remove(&n);
        let welcomes = self.welcomes;
        let k = self.kept.entry(key).or_default();
        k.ask = None;
        if dead {
            // this room has no body for it: it is asked for again in the next room
            k.carry_no = Some(welcomes);
            if self.room_mode == Some(Mode::Exterior) {
                out.push(LedEvent::Away(key));
            }
            return (true, out);
        }
        self.refused(key, now);
        (true, out)
    }

    /// The server's `foes` frame: an asked foe's record names its asker and ask (`ao`, `an`): mine is held by it,
    /// another's is my puppet of it. Each held foe then takes the server's health and a death it called.
    pub fn foes(
        &mut self,
        data: &Value,
        mode: Mode,
        self_id: Option<&str>,
        world: &mut dyn LedWorld,
    ) -> (bool, Vec<LedEvent>) {
        let mut out = Vec::new();
        let Some(x) = data
            .get("x")
            .and_then(Value::as_array)
            .filter(|_| self.here(mode))
        else {
            return (false, out);
        };
        for r in x {
            let ld = r.get("ld").and_then(Value::as_f64) == Some(1.0);
            let ri = int(r.get("i"));
            if ld {
                if let Some(i) = ri {
                    self.led_ids.insert(i);
                }
            }
            let an = int(r.get("an"));
            let ao = r
                .get("ao")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty());
            if let (true, Some(an), Some(ao)) = (ld, an, ao) {
                let mine = Some(ao) == self_id;
                let mut found = None;
                if mine {
                    found = self
                        .asked
                        .get(&an)
                        .and_then(|k| Some((*k, self.kept.get(k)?.pool?)));
                } else {
                    let dead = r.get("d").and_then(Value::as_f64) == Some(1.0);
                    for p in world.pools() {
                        if let Some(k) = world.puppet_of(p, ao, an, dead) {
                            found = Some((k, p));
                            break;
                        }
                    }
                }
                if let (Some((key, pool)), Some(i)) = (found, ri) {
                    if self.kept.get(&key).and_then(|k| k.gs) != Some(i) {
                        self.hold(key, i, Some(pool), mine, &mut out);
                    }
                }
            }
            let Some(key) = ri.and_then(|i| self.held.get(&i).copied()) else {
                continue;
            };
            let Some(f) = world.foe(key) else {
                continue;
            };
            // a copy my foe has outgrown is on its way out: its health and its death are not this foe's
            if self.outgrown(key, &f) {
                continue;
            }
            let d = r.get("d").and_then(Value::as_f64) == Some(1.0);
            let v = r.get("v").and_then(Value::as_str).filter(|v| !v.is_empty());
            let (by_other, mine) = match (d, v) {
                (true, Some(v)) => (Some(v) != self_id, Some(v) == self_id),
                _ => (false, false),
            };
            out.push(LedEvent::Sync {
                key,
                record: r.clone(),
                by_other,
                mine,
            });
            if d {
                self.kept.entry(key).or_default().dead_by_server = true;
            }
            // a foe that fell on this page alone, where the server's copy stands
            if f.dead && !d {
                out.push(LedEvent::Lives(key));
            }
        }
        (true, out)
    }

    fn outgrown(&self, key: u64, f: &LedFoe) -> bool {
        let Some(k) = self.kept.get(&key) else {
            return false;
        };
        k.own && !f.dead && (!f.kind || text(&f.marks) != k.marks)
    }

    fn retagged(&self, key: u64, f: &LedFoe) -> bool {
        self.kept.get(&key).is_some_and(|k| {
            k.own && !f.dead && k.event.as_ref().is_some_and(|e| *e != text(&f.event))
        })
    }

    /// The `foes` frame without its held foes' records, for the dungeon's own stream.
    pub fn rest(&self, data: &Value, mode: Mode) -> Value {
        let Some(x) = data.get("x").and_then(Value::as_array) else {
            return data.clone();
        };
        if !self.here(mode) || self.led_ids.is_empty() {
            return data.clone();
        }
        let kept: Vec<Value> = x
            .iter()
            .filter(|r| int(r.get("i")).is_none_or(|i| !self.led_ids.contains(&i)))
            .cloned()
            .collect();
        if kept.len() == x.len() {
            return data.clone();
        }
        let mut d = data.clone();
        d["x"] = Value::Array(kept);
        d
    }

    /// One `blow` frame on a held foe: the event to play, and whether the JS's answer stands without the game's
    /// (a verdict that names no swing, shaft or cast, or damage done). None when no held foe takes it.
    pub fn blow(
        &self,
        frame: &Value,
        mode: Mode,
        world: &dyn LedWorld,
    ) -> Option<(LedEvent, bool)> {
        if read_down(frame) != Some(true)
            || frame.get("xs").and_then(Value::as_f64) != Some(1.0)
            || !self.here(mode)
        {
            return None;
        }
        let key = *self.held.get(&int(frame.get("i"))?)?;
        let k = self.kept.get(&key)?;
        k.pool?;
        let d = frame.get("d").and_then(Value::as_f64).unwrap_or(0.0);
        let told = ["q", "sh", "sp"]
            .iter()
            .all(|n| frame.get(*n).is_none_or(Value::is_null));
        let dead = world.foe(key).is_none_or(|f| f.dead);
        let land = (!told && d > 0.0 && k.own && !dead).then_some(d);
        Some((
            LedEvent::Blow {
                key,
                frame: frame.clone(),
                land,
            },
            told || d > 0.0,
        ))
    }

    /// One `maul` frame, while the server holds foes here.
    pub fn maul(&self, frame: &Value, mode: Mode) -> Option<LedEvent> {
        self.here(mode).then(|| LedEvent::Maul(frame.clone()))
    }

    /// One `loot` frame, for my held foes' bodies.
    pub fn loot(&self, frame: &Value, mode: Mode) -> Option<LedEvent> {
        (self.here(mode) && read_down(frame) == Some(true)).then(|| LedEvent::Loot(frame.clone()))
    }

    /// One `harm` frame: a held foe's melee blow at my player.
    pub fn harm(&self, frame: &Value, mode: Mode, world: &dyn LedWorld) -> Option<LedEvent> {
        if read_down(frame) != Some(true)
            || frame.get("xs").and_then(Value::as_f64) != Some(1.0)
            || !self.here(mode)
        {
            return None;
        }
        let key = *self.held.get(&int(frame.get("i"))?)?;
        self.kept.get(&key)?.pool?;
        let spelled = ["sp", "bk"]
            .iter()
            .any(|n| frame.get(*n).is_some_and(|v| !v.is_null()));
        let arrow = frame.get("k").and_then(Value::as_str) == Some("arrow");
        if world.foe(key).is_none_or(|f| f.dead) || spelled || arrow {
            return None;
        }
        Some(LedEvent::Harm {
            key,
            frame: frame.clone(),
        })
    }

    fn drop_lost(&mut self, now: f64, world: &dyn LedWorld) {
        self.unanswered.retain(|n, _| self.asked.contains_key(n));
        let asked: Vec<(i64, u64)> = self.asked.iter().map(|(n, k)| (*n, *k)).collect();
        for (n, key) in asked {
            // an ask that was answered waits no more
            if self.kept.get(&key).and_then(|k| k.gs).is_some() {
                self.unanswered.shift_remove(&n);
                continue;
            }
            let since = *self.unanswered.entry(n).or_insert(now);
            if now - since < LED_ASK_LOST_MS {
                continue;
            }
            self.unanswered.shift_remove(&n);
            self.asked.shift_remove(&n);
            self.lost.insert(n);
            if let Some(k) = self.kept.get_mut(&key) {
                k.ask = None;
            }
            if world.foe(key).is_some_and(|f| !f.dead) {
                self.refused(key, now);
            }
        }
    }

    /// Each frame of the page: every LED_REPORT_MS the stepping pools' unheld foes are asked for, and the server is
    /// told where my held foes stand and which ones this page took down. Answers how many it reported.
    pub fn pump(
        &mut self,
        at: &LedPump,
        world: &dyn LedWorld,
        send: Send,
    ) -> (usize, Vec<LedEvent>) {
        let mut out = Vec::new();
        if !self.here(at.mode) || at.frame.is_none() {
            return (0, out);
        }
        if self.reported_at.is_some_and(|r| at.now - r < LED_REPORT_MS) {
            return (0, out);
        }
        self.reported_at = Some(at.now);
        self.drop_lost(at.now, world);
        for pool in world.pools() {
            for key in world.list(pool) {
                let Some(f) = world.foe(key) else {
                    continue;
                };
                if f.puppet || self.kept.get(&key).and_then(|k| k.gs).is_some() {
                    continue;
                }
                if !f.dead {
                    self.stand(key, pool, at, world, send);
                } else if f.carry
                    && self.kept.get(&key).and_then(|k| k.carry_no) != Some(self.welcomes)
                {
                    self.carry(key, pool, &f, at, send);
                }
            }
        }
        let mut rows = Vec::new();
        let held: Vec<(i64, u64)> = self.held.iter().map(|(i, k)| (*i, *k)).collect();
        for (i, key) in held {
            let f = world.foe(key);
            let k = self.kept.get(&key).cloned().unwrap_or_default();
            // tagged for a world event since its ask: the server's copy would tell its kill to no ledger
            if f.as_ref().is_some_and(|f| self.retagged(key, f)) {
                send(&json!({"t": "gone", "i": i}));
                self.let_go(key, &mut out);
                continue;
            }
            // a puppet that lies dead by the server's word: its body takes the server's list
            if f.as_ref()
                .is_some_and(|f| f.dead && f.corpse && k.dead_by_server && f.body_unset)
            {
                out.push(LedEvent::Fell(key));
            }
            let in_pool = k.pool.is_some_and(|p| world.list(p).contains(&key));
            let gone = match &f {
                None => true,
                Some(f) => !in_pool || (f.dead && !f.body_held && (k.own || f.body_refused)),
            };
            if gone {
                // my own foe fell or was taken down here: the server forgets it; a puppet's is its owner's to say
                if k.own {
                    send(&json!({"t": "gone", "i": i}));
                }
                out.push(LedEvent::Forget(key));
                self.let_go(key, &mut out);
            } else if f.as_ref().is_some_and(|f| self.outgrown(key, f)) {
                // promoted after its ask: the server's copy is not this foe any more
                send(&json!({"t": "gone", "i": i}));
                self.let_go(key, &mut out);
            } else if let Some(f) = f.filter(|f| k.own && !f.dead) {
                let p = in_room(at.frame, f.feet).unwrap_or(f.feet);
                rows.push(json!([
                    i,
                    crate::js::num(p[0]),
                    crate::js::num(p[1]),
                    crate::js::num(p[2]),
                    crate::js::num(f.yaw.unwrap_or(0.0))
                ]));
            }
        }
        for chunk in rows.chunks(GS_LED_MAX) {
            send(&json!({"t": "led", "f": chunk}));
        }
        (rows.len(), out)
    }
}
