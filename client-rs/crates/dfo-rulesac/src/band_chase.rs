//! `src/scenes/world.js`'s band chase, which lives inline in the world host's boot closure: the bands chasing me
//! (`_bandChase`), the bands spent for their life (`_bandSpent`, `_bandSpentAt`, `bandSpend`, `bandDrop`), each band's
//! make once (`_bandMake`, `bandMake`) and place (`_bandPos`, `bandPlace`), a peer's chase as their word said
//! (`_bandPeer`, `bandPeerChase`, `bandHear`, with `chaseYields`: a chase two players share goes to the lower id), the
//! bands that noticed me (`wildBands`, dfo-arena `wild::alert::WildAlert`), what a life's turn prunes (`bandPrune`), my
//! word on the cell's frame (`bandWord`), a cell's spent word (`overworldLedgerHeard`'s `sp`) and the frame itself
//! (`bandFrame`). The host's reads (the view, the feet, the make's roll, the stand) come in through [`BandDoor`].
//!
//! The leaf rules are other crates': dfo-rulesc `systems::travel::bands` (bandChaseStep, validBandWord, bandNearMe,
//! bandLifeOf, bandWordOf, the numbers) and dfo-sysb `naval::naval_raiders::chase_yields`.

use dfo_arena::wild::alert::{AlertStep, WildAlert};
use dfo_rulesc::systems::travel::bands::{
    band_chase_step, band_life_of, band_near_me, band_pixel_of, chase_word_of, valid_band_word, ChaseWhat,
    BANDS_WIRE_MAX, BAND_CONTACT_M, BAND_STAND_M, BAND_STAND_RETRY_MS, BAND_STAND_TRIES, BAND_WORD_MS, NATIVE_PER_M,
};
use dfo_sysb::naval::naval_raiders::chase_yields;
use indexmap::{IndexMap, IndexSet};
use serde_json::Value;

/// A band or a raider as the chase books hold it: its id, and (a raider's) where it sails.
pub trait Chasee: Clone {
    fn chase_id(&self) -> &str;
    /// Where it stands now in native units (a raider's `x`, `z`); a band's place is the book's.
    fn chase_at(&self) -> (f64, f64) {
        (0.0, 0.0)
    }
}

impl Chasee for dfo_rulesc::systems::travel::bands::Band {
    fn chase_id(&self) -> &str {
        &self.id
    }
}

/// A JSON band or raider (`{ id, x, z }`), as the JS hands them round.
impl Chasee for Value {
    fn chase_id(&self) -> &str {
        self.get("id").and_then(Value::as_str).unwrap_or("")
    }
    fn chase_at(&self) -> (f64, f64) {
        let n = |k: &str| self.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
        (n("x"), n("z"))
    }
}

/// A chase of me: `{ band, pos, gainAt, best, dist, tries, retryAt, yaw }`.
#[derive(Clone, Debug, PartialEq)]
pub struct BandChase<B> {
    pub band: B,
    pub pos: (f64, f64),
    pub gain_at: f64,
    pub best: f64,
    pub dist: f64,
    pub tries: f64,
    pub retry_at: f64,
    /// The bearing read at the first contact, kept.
    pub yaw: Option<f64>,
}

/// A peer's chase as their word said it: `{ x, z, at, from, hold }`.
#[derive(Clone, Debug, PartialEq)]
pub struct PeerWord {
    pub x: f64,
    pub z: f64,
    pub at: f64,
    pub from: String,
    pub hold: f64,
}

/// `peerChase(id)` (bandPeerChase, seaRaidPeerChase): a peer's word while it is fresh at `perf_now`; a stale one goes.
pub fn peer_chase(peer: &mut IndexMap<String, PeerWord>, id: &str, perf_now: f64) -> Option<PeerWord> {
    let p = peer.get(id)?;
    if perf_now - p.at > p.hold {
        peer.shift_remove(id);
        return None;
    }
    Some(p.clone())
}

/// `bandSpend` / `seaRaidSpend`'s list: `id` first in the spent-here list, at most `max`.
fn spent_here(list: &mut Vec<String>, id: &str, max: usize) {
    list.retain(|s| s != id);
    list.insert(0, id.to_string());
    list.truncate(max);
}

/// What a contact's journey roll said (`journeyMet()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Met {
    /// The traveller's won roll: the band loses the trail.
    Avoided,
    /// A won roll's grace still running: the chase runs on and asks again.
    Ignored,
    /// Met: the band stands.
    Met,
}

/// What `bandFrame` asks of the world host.
pub trait BandDoor<B, M> {
    /// `worldMoveBusy()`: a world being moved (no sight, no chase, no stand).
    fn move_busy(&self) -> bool;
    /// `!!travelView?.active`.
    fn view_up(&self) -> bool;
    /// Dead, the death screen up, or the game paused: a chase holds.
    fn holds(&self) -> bool;
    /// No chase can run (not enhanced, not the exterior, not walking or spawned, the camps off, spawns prevented,
    /// swimming, afloat, or in a town's rect): every chase is dropped.
    fn chase_off(&self) -> bool;
    /// `bandNowMs()`: the shared clock's ms.
    fn band_ms(&self) -> f64;
    /// `state.worldCoords(player.pos)`: the feet in native x, z.
    fn feet(&self) -> (f64, f64);
    /// `worldTimeScale()`.
    fn scale(&self) -> f64;
    /// `travelViewBands()`: the bands about the traveller.
    fn listed(&mut self) -> Vec<B>;
    /// `bandSight(tvBandSeen.night)`: metres.
    fn sight(&self) -> f64;
    /// `wildStealth()`.
    fn stealth(&self) -> f64;
    /// `performance.now()`.
    fn perf_now(&self) -> f64;
    /// The wilderness notice die (`createWildAlert`'s `rng`).
    fn roll(&mut self) -> f64;
    /// `bandMake`'s roll (rollGroupComposition at the band's birthplace): the make, or `None` for no members.
    fn roll_make(&mut self, b: &B) -> Option<M>;
    /// `wanderAt(b, ms, bandOk)`: a wanderer's place.
    fn wander(&mut self, b: &B, ms: f64) -> (f64, f64);
    /// `bandRoom(mk)`: the foe pool has room for the band.
    fn room(&self, mk: Option<&M>) -> bool;
    /// `journeyMet()` at a contact.
    fn journey_met(&mut self) -> Met;
    /// `bandYaw(pos)`: the bearing the band came from.
    fn yaw(&self, pos: (f64, f64)) -> f64;
    /// `bandStand(mk, yaw, dist)`: whether its foes stood.
    fn stand(&mut self, mk: Option<&M>, yaw: f64, dist: f64) -> bool;
    /// `owSaySpent(id)`: the cell keeps a spent band.
    fn say_spent(&mut self, id: &str);
}

/// The world host's band book.
#[derive(Clone, Debug)]
pub struct BandBook<B, M> {
    pub chase: IndexMap<String, BandChase<B>>,
    pub wild: WildAlert<String>,
    pub spent: IndexSet<String>,
    pub make: IndexMap<String, Option<M>>,
    /// A wanderer's place, kept a quarter second: `(ms, x, z)`.
    pub pos: IndexMap<String, (f64, f64, f64)>,
    pub peer: IndexMap<String, PeerWord>,
    /// The bands spent here, newest first.
    pub spent_at: Vec<String>,
    /// `_bandWordKey`: the word last written.
    pub word_key: String,
    /// `_bandClock`: the chases' own clock (ms), run only on the frames they step.
    pub clock: f64,
}

impl<B, M> Default for BandBook<B, M> {
    fn default() -> Self {
        BandBook {
            chase: IndexMap::new(),
            wild: WildAlert::default(),
            spent: IndexSet::new(),
            make: IndexMap::new(),
            pos: IndexMap::new(),
            peer: IndexMap::new(),
            spent_at: Vec::new(),
            word_key: String::new(),
            clock: 0.0,
        }
    }
}

impl<B: Chasee, M: Clone> BandBook<B, M> {
    /// A load's reset: no chase, nothing spent, made, kept, heard or noticed (the word key and clock run on).
    pub fn reset(&mut self) {
        self.chase.clear();
        self.spent.clear();
        self.make.clear();
        self.pos.clear();
        self.peer.clear();
        self.spent_at.clear();
        self.wild.prune(|_| false);
    }

    /// `bandPrune(life)`: a life turned over - what is kept of the bands two lives gone goes (a chase's own stays).
    pub fn prune(&mut self, life: f64) {
        let old = |id: &str| band_life_of(id) < life - 1.0;
        let chase = &self.chase;
        self.make.retain(|id, _| !(old(id) && !chase.contains_key(id)));
        self.pos.retain(|id, _| !(old(id) && !chase.contains_key(id)));
        self.peer.retain(|id, _| !(old(id) && !chase.contains_key(id)));
        self.wild.prune(|id| band_life_of(id) >= life - 1.0 || chase.contains_key(id));
        self.spent.retain(|id| !old(id));
        self.spent_at.retain(|id| !old(id));
    }

    /// `bandMake(b)`: the band's make, rolled once (`roll`) and kept.
    pub fn make_of(&mut self, b: &B, roll: impl FnOnce(&B) -> Option<M>) -> Option<M> {
        if let Some(m) = self.make.get(b.chase_id()) {
            return m.clone();
        }
        let mk = roll(b);
        self.make.insert(b.chase_id().to_string(), mk.clone());
        mk
    }

    /// `bandPlace(b, ms)`: its chase's place, a peer's fresh chase's, or its wander's (kept a quarter second).
    pub fn place(&mut self, b: &B, ms: f64, perf_now: f64, wander: impl FnOnce(&B, f64) -> (f64, f64)) -> (f64, f64) {
        let id = b.chase_id();
        if let Some(c) = self.chase.get(id) {
            return c.pos;
        }
        if let Some(p) = peer_chase(&mut self.peer, id, perf_now) {
            return (p.x, p.z);
        }
        if let Some(&(at, x, z)) = self.pos.get(id) {
            if ms - at < 250.0 {
                return (x, z);
            }
        }
        let (x, z) = wander(b, ms);
        self.pos.insert(id.to_string(), (ms, x, z));
        (x, z)
    }

    /// `bandSpend(id)`: gone for its life, kept by the cell (`say`), and said on my frames.
    pub fn spend(&mut self, id: &str, say: &mut dyn FnMut(&str)) {
        self.spent.insert(id.to_string());
        say(id);
        spent_here(&mut self.spent_at, id, BANDS_WIRE_MAX);
    }

    /// `bandDrop()`: every chase ended at once, spent.
    pub fn drop_all(&mut self, say: &mut dyn FnMut(&str)) {
        let ids: Vec<String> = self.chase.keys().cloned().collect();
        for id in &ids {
            self.spend(id, say);
        }
        self.chase.clear();
    }

    /// A spent word heard (a peer's flag 2, a cell's `sp`): spent here, its chase and its peer's word gone.
    pub fn heard_spent(&mut self, id: &str) {
        self.spent.insert(id.to_string());
        self.chase.shift_remove(id);
        self.peer.shift_remove(id);
    }

    /// `bandHear(from, raw, hold, aged)`: a peer's band word. `me` is my map pixel (`playerTravelPixel()`), `life`
    /// the bands' life now, `my_id` my account id (`online?.id ?? ''`).
    #[allow(clippy::too_many_arguments)]
    pub fn hear(
        &mut self,
        from: &str,
        raw: &Value,
        hold: f64,
        aged: f64,
        perf_now: f64,
        me: (f64, f64),
        life: f64,
        my_id: &str,
    ) {
        let at = band_pixel_of(me.0, me.1);
        for e in valid_band_word(raw).as_array().into_iter().flatten() {
            let id = e[0].as_str().unwrap_or("");
            if !band_near_me(id, at, life) {
                continue;
            }
            if e[3].as_f64() == Some(2.0) {
                self.heard_spent(id);
                continue;
            }
            if let Some(cur) = self.peer.get(id) {
                if hold > BAND_WORD_MS && cur.hold <= BAND_WORD_MS && perf_now - cur.at < cur.hold {
                    continue;
                }
            }
            let (x, z) = (e[1].as_f64().unwrap_or(0.0), e[2].as_f64().unwrap_or(0.0));
            self.peer.insert(id.to_string(), PeerWord { x, z, at: perf_now - aged, from: from.to_string(), hold });
            if self.chase.contains_key(id) && chase_yields(my_id, from) {
                self.chase.shift_remove(id);
                self.wild.forget(&id.to_string());
            }
        }
    }

    /// `bandWord(frame, full)`: whether my band word must ride the cell's frame; with `frame` it is written there as
    /// `bd`.
    pub fn word(&mut self, frame: Option<&mut Value>, full: bool) -> bool {
        if self.chase.is_empty() && self.spent_at.is_empty() {
            if self.word_key.is_empty() {
                return false;
            }
            if let Some(f) = frame {
                f["bd"] = Value::Array(Vec::new());
                self.word_key.clear();
            }
            return true;
        }
        let chases: Vec<(String, (f64, f64))> = self.chase.iter().map(|(id, c)| (id.clone(), c.pos)).collect();
        let word = chase_word_of(&chases, &self.spent_at);
        let key = serde_json::to_string(&word).unwrap_or_default();
        if !full && self.chase.is_empty() && key == self.word_key {
            return false;
        }
        if let Some(f) = frame {
            f["bd"] = word;
            self.word_key = key;
        }
        true
    }

    /// `bandFrame(now, dt)`: a wanderer that notices me (under the view) chases; a chase closes, stands its foes at
    /// contact, or gives up. `now` is the frame's ms, `dt` its seconds.
    /// CLIENT-DECIDES: src/scenes/world.js:29455 (the notice roll that starts a chase) and :29443 (a band spent once
    /// it stood or ran out of tries).
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn frame(&mut self, door: &mut dyn BandDoor<B, M>, now: f64, dt: f64) {
        if door.move_busy() {
            return;
        }
        let up = door.view_up();
        if !up && self.chase.is_empty() {
            return;
        }
        if door.holds() {
            return;
        }
        if door.chase_off() {
            self.drop_all(&mut |id| door.say_spent(id));
            return;
        }
        let ms = door.band_ms();
        let feet = door.feet();
        self.clock += dt * 1000.0;
        let listed = door.listed();
        let sight = door.sight();
        let ids: Vec<String> = self.chase.keys().cloned().collect();
        for id in ids {
            let Some(c) = self.chase.get_mut(&id) else { continue };
            let contact = if up { BAND_CONTACT_M } else { BAND_STAND_M };
            let s = band_chase_step(c.pos, feet, dt, door.scale(), contact, c.gain_at, self.clock, c.best);
            c.pos = s.pos;
            c.best = s.best;
            c.gain_at = s.gain_at;
            c.dist = s.dist;
            match s.what {
                Some(ChaseWhat::Lost) => {
                    self.chase.shift_remove(&id);
                    self.spend(&id, &mut |i| door.say_spent(i));
                }
                Some(ChaseWhat::Contact) if !(c.retry_at > now) => {
                    let band = c.band.clone();
                    let mk = self.make_of(&band, |b| door.roll_make(b));
                    let met = if door.room(mk.as_ref()) { Some(door.journey_met()) } else { None };
                    let c = self.chase.get_mut(&id).expect("chase kept");
                    if met == Some(Met::Avoided) {
                        self.chase.shift_remove(&id);
                        self.spend(&id, &mut |i| door.say_spent(i));
                        continue;
                    }
                    if met == Some(Met::Ignored) {
                        c.retry_at = now + BAND_STAND_RETRY_MS;
                        continue;
                    }
                    let yaw = match c.yaw {
                        Some(y) => y,
                        None => door.yaw(c.pos),
                    };
                    c.yaw = Some(yaw);
                    let dist = c.dist;
                    let stood = door.stand(mk.as_ref(), yaw, dist);
                    let c = self.chase.get_mut(&id).expect("chase kept");
                    let done = stood || {
                        c.tries += 1.0;
                        c.tries >= BAND_STAND_TRIES
                    };
                    if done {
                        self.chase.shift_remove(&id);
                        self.spend(&id, &mut |i| door.say_spent(i));
                    } else {
                        c.retry_at = now + BAND_STAND_RETRY_MS;
                    }
                }
                _ => {}
            }
        }
        let sdt = dt * door.scale();
        let stealth = door.stealth();
        for b in &listed {
            let id = b.chase_id().to_string();
            if self.spent.contains(&id) || self.chase.contains_key(&id) {
                continue;
            }
            if !up || self.chase.len() >= 2 || peer_chase(&mut self.peer, &id, door.perf_now()).is_some() {
                continue;
            }
            let perf = door.perf_now();
            let p = self.place(b, ms, perf, |b, ms| door.wander(b, ms));
            let d = dfo_motor::jsmath::hypot2(p.0 - feet.0, p.1 - feet.1) / NATIVE_PER_M;
            let step = AlertStep { dist_m: d, reach_m: sight, stealth, scaled_dt: sdt, now: now / 1000.0, ..AlertStep::default() };
            if !self.wild.step(&id, step, &mut || door.roll()).alerted {
                continue;
            }
            if self.make_of(b, |b| door.roll_make(b)).is_none() {
                self.spent.insert(id);
                continue;
            }
            let chase =
                BandChase { band: b.clone(), pos: p, gain_at: self.clock, best: d, dist: d, tries: 0.0, retry_at: 0.0, yaw: None };
            self.chase.insert(id, chase);
        }
    }
}

/// `overworldLedgerFrame`'s owed spent ids: whether `id` (a band's `b...`, else a raider's) is of a life gone, so it is
/// owed no more.
pub fn said_spent_stale(id: &str, band_life: f64, raid_life: f64) -> bool {
    if id.starts_with('b') {
        band_life_of(id) < band_life - 1.0
    } else {
        dfo_events::raid::sea::raider_life_of(id) < raid_life - 1.0
    }
}
