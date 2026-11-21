//! `src/scenes/world.js`'s band chase, which lives inline in the world host's boot closure: the bands about the
//! traveller (`travelViewBands`, its `tvBandSeen`), the bands chasing me (`_bandChase`), the bands spent for their life
//! (`_bandSpent`, `_bandSpentAt`, `bandSpend`, `bandDrop`), each band's make once (`_bandMake`, `bandMake`'s keep) and
//! place (`_bandPos`, `bandPlace`), a peer's chase as their word said (`_bandPeer`, `bandPeerChase`, `bandHear`, with
//! `chaseYields`: a chase two players share goes to the lower id), the bands that noticed me (`wildBands`, dfo-arena
//! `wild::alert::WildAlert`), what a life's turn prunes (`bandPrune`), my word on the cell's frame (`bandWord`), a
//! load's reset, and the frame itself (`bandFrame`).
//!
//! The sea raiders ride the same chase (`tvRaid`): `travelViewRaiders`, `seaRaidSpend`, `seaRaidPeerChase`,
//! `seaRaidHear`, `seaRaidHeld`, `seaRaidWord` and `raidFrame`. A cell's spent word (`overworldLedgerHeard`'s `sp`)
//! spends both, and `overworldLedgerFrame` lets a spent id of a life gone go ([`said_spent_stale`]).
//!
//! The host's reads (the view, the feet, the clocks, the make's roll, the stand, the sea) come in through [`BandDoor`]
//! and [`RaidDoor`]. The leaf rules are other crates': dfo-rulesc `systems::travel::bands` (src/systems/travel/travelBands.js:
//! bandChaseStep, validBandWord, bandNearMe, bandLifeOf, bandWordOf, the numbers), dfo-events `raid::sea`
//! (src/systems/seaRaiders.js) and dfo-sysb `naval::naval_raiders::chase_yields`.

use dfo_arena::wild::alert::{AlertStep, WildAlert};
use dfo_events::raid::sea::{
    chase_step as raider_chase_step, raider_life_of, raider_near_me, raider_sight, raider_word_of, valid_raider_word,
    Native, NATIVE_PIXEL, RAIDERS_WIRE_MAX, RAIDER_CONTACT_M, RAIDER_CONTACT_PLAY_M, RAIDER_LIFE_MS, RAIDER_WORD_MS,
};
use dfo_rulesc::systems::travel::bands::{
    band_chase_step, band_life_of, band_near_me, band_pixel_of, band_sight, chase_word_of, valid_band_word, ChaseWhat,
    BANDS_WIRE_MAX, BAND_CONTACT_M, BAND_LIFE_MS, BAND_STAND_M, BAND_STAND_RETRY_MS, BAND_STAND_TRIES, BAND_WORD_MS,
    NATIVE_PER_M,
};
use dfo_sysb::naval::naval_raiders::chase_yields;
use indexmap::{IndexMap, IndexSet};
use serde_json::Value;

/// `Math.max(a, b)`: NaN wins.
fn jmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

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

/// A peer's word heard (`bandHear`, `seaRaidHear`): kept unless a fresh cell word for it says better (a region's word,
/// held longer than `word_ms`, gives way to one). Whether it was kept.
#[allow(clippy::too_many_arguments)]
fn hear_peer(
    peer: &mut IndexMap<String, PeerWord>,
    id: &str,
    e: &Value,
    from: &str,
    hold: f64,
    aged: f64,
    now: f64,
    word_ms: f64,
) -> bool {
    if let Some(cur) = peer.get(id) {
        if hold > word_ms && cur.hold <= word_ms && now - cur.at < cur.hold {
            return false;
        }
    }
    let (x, z) = (e[1].as_f64().unwrap_or(f64::NAN), e[2].as_f64().unwrap_or(f64::NAN));
    peer.insert(id.to_string(), PeerWord { x, z, at: now - aged, from: from.to_string(), hold });
    true
}

/// `JSON.stringify(v)` with the JS's own number text (a whole number has no `.0`).
fn js_stringify(v: &Value) -> String {
    match v {
        Value::Number(n) => {
            n.as_f64().map_or_else(|| n.to_string(), |x| if x.is_finite() { dfo_js::num_str(x) } else { "null".into() })
        }
        Value::Array(a) => format!("[{}]", a.iter().map(js_stringify).collect::<Vec<_>>().join(",")),
        Value::Object(o) => {
            format!(
                "{{{}}}",
                o.iter()
                    .map(|(k, v)| format!("{}:{}", Value::String(k.clone()), js_stringify(v)))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
        _ => v.to_string(),
    }
}

/// `bandWord` / `seaRaidWord`: whether my word must ride the cell's frame; with `frame` it is written there as `key`.
fn word_on(
    frame: Option<&mut Value>,
    full: bool,
    held: bool,
    spent_any: bool,
    word_key: &mut String,
    field: &str,
    word: impl FnOnce() -> Value,
) -> bool {
    if !held && !spent_any {
        if word_key.is_empty() {
            return false;
        }
        if let Some(f) = frame {
            f[field] = Value::Array(Vec::new());
            word_key.clear();
        }
        return true;
    }
    let word = word();
    let key = js_stringify(&word);
    if !full && !held && key == *word_key {
        return false;
    }
    if let Some(f) = frame {
        f[field] = word;
        *word_key = key;
    }
    true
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

/// What the band chase asks of the world host.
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
    /// `playerTravelPixel()`: my map pixel (x, y).
    fn pixel(&self) -> (f64, f64);
    /// `bandsNear({ at, ms, night, ok: bandOk })`: the bands about the band pixel `at`.
    fn bands_near(&mut self, at: (f64, f64), ms: f64, night: bool) -> Vec<B>;
    /// `bandNight(ms)`: whether the life's middle is night.
    fn night_at(&mut self, ms: f64) -> bool;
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
    fn room(&mut self, mk: Option<&M>) -> bool;
    /// `journeyMet()` at a contact.
    fn journey_met(&mut self) -> Met;
    /// `bandYaw(pos)`: the bearing the band came from.
    fn yaw(&mut self, pos: (f64, f64)) -> f64;
    /// `bandStand(mk, yaw, dist)`: whether its foes stood.
    fn stand(&mut self, mk: Option<&M>, yaw: f64, dist: f64) -> bool;
    /// `owSaySpent(id)`: the cell keeps a spent band or raider.
    fn say_spent(&mut self, id: &str);
}

/// `tvBandSeen`: the bands about the traveller, read once a band pixel and a life.
#[derive(Clone, Debug)]
pub struct BandsSeen<B> {
    pub at: Option<(f64, f64)>,
    pub life: f64,
    /// The life's night, read once (`None` until the first read).
    pub night: Option<bool>,
    pub list: Vec<B>,
}

/// The world host's band book.
#[derive(Clone, Debug)]
pub struct BandBook<B, M> {
    pub seen: BandsSeen<B>,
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
            seen: BandsSeen { at: None, life: -1.0, night: None, list: Vec::new() },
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
    /// A load's reset: nothing seen, chased, spent, made, kept, heard or noticed (the word key and clock run on).
    pub fn reset(&mut self) {
        self.seen = BandsSeen { at: None, life: -1.0, night: None, list: Vec::new() };
        self.chase.clear();
        self.spent.clear();
        self.make.clear();
        self.pos.clear();
        self.peer.clear();
        self.spent_at.clear();
        self.wild.prune(|_| false);
    }

    /// `travelViewBands()`: the bands about my band pixel, read again when it or the life changes (a new life prunes
    /// first, and its night is read once, at its middle).
    pub fn view(&mut self, door: &mut dyn BandDoor<B, M>) -> Vec<B> {
        let px = door.pixel();
        let at = band_pixel_of(px.0, px.1);
        let ms = door.band_ms();
        let life = (ms / BAND_LIFE_MS).floor();
        if !(self.seen.at == Some(at) && self.seen.life == life) {
            if self.seen.life != life {
                self.prune(life);
            }
            let night = match self.seen.night {
                Some(n) if self.seen.life == life => n,
                _ => door.night_at(life * BAND_LIFE_MS + BAND_LIFE_MS / 2.0),
            };
            let list = door.bands_near(at, ms, night);
            self.seen = BandsSeen { at: Some(at), life, night: Some(night), list };
        }
        self.seen.list.clone()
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

    /// `bandHear(from, raw, hold, aged)`: a peer's band word. `pixel` is my map pixel (`playerTravelPixel()`),
    /// `band_ms` the shared clock, `my_id` my account id (`online?.id ?? ''`).
    #[allow(clippy::too_many_arguments)]
    pub fn hear(
        &mut self,
        from: &str,
        raw: &Value,
        hold: f64,
        aged: f64,
        perf_now: f64,
        pixel: (f64, f64),
        band_ms: f64,
        my_id: &str,
    ) {
        let at = band_pixel_of(pixel.0, pixel.1);
        let life = (band_ms / BAND_LIFE_MS).floor();
        for e in valid_band_word(raw).as_array().into_iter().flatten() {
            let id = e[0].as_str().unwrap_or("");
            if !band_near_me(id, at, life) {
                continue;
            }
            if e[3].as_f64() == Some(2.0) {
                self.heard_spent(id);
                continue;
            }
            if !hear_peer(&mut self.peer, id, e, from, hold, aged, perf_now, BAND_WORD_MS) {
                continue;
            }
            if self.chase.contains_key(id) && chase_yields(my_id, from) {
                self.chase.shift_remove(id);
                self.wild.forget(&id.to_string());
            }
        }
    }

    /// `bandWord(frame, full)`: whether my band word must ride the cell's frame; with `frame` it is written there as
    /// `bd`.
    pub fn word(&mut self, frame: Option<&mut Value>, full: bool) -> bool {
        let chases: Vec<(String, (f64, f64))> = self.chase.iter().map(|(id, c)| (id.clone(), c.pos)).collect();
        let spent = &self.spent_at;
        word_on(frame, full, !chases.is_empty(), !spent.is_empty(), &mut self.word_key, "bd", || {
            chase_word_of(&chases, spent)
        })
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
        let listed = self.view(door);
        let sight = band_sight(self.seen.night.unwrap_or(false));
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
                    if met == Some(Met::Avoided) {
                        self.chase.shift_remove(&id);
                        self.spend(&id, &mut |i| door.say_spent(i));
                        continue;
                    }
                    let c = self.chase.get_mut(&id).expect("chase kept");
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
            let step = AlertStep {
                dist_m: d,
                reach_m: sight,
                stealth,
                scaled_dt: sdt,
                now: now / 1000.0,
                ..AlertStep::default()
            };
            if !self.wild.step(&id, step, &mut || door.roll()).alerted {
                continue;
            }
            if self.make_of(b, |b| door.roll_make(b)).is_none() {
                self.spent.insert(id);
                continue;
            }
            let chase = BandChase {
                band: b.clone(),
                pos: p,
                gain_at: self.clock,
                best: d,
                dist: d,
                tries: 0.0,
                retry_at: 0.0,
                yaw: None,
            };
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
        raider_life_of(id) < raid_life - 1.0
    }
}

/// `overworldLedgerHeard({ k: 'sp', ids })`: the cell's spent bands and raiders, spent here.
pub fn ledger_heard_spent<B: Chasee, M: Clone, R: Chasee>(
    ids: &[String],
    bands: &mut BandBook<B, M>,
    raids: &mut RaidBook<R>,
) {
    for id in ids {
        if id.starts_with('b') {
            bands.heard_spent(id);
        } else {
            raids.heard_spent(id);
        }
    }
}

/// A raider's chase of me: `{ raider, pos, best, bestAt }`.
#[derive(Clone, Debug, PartialEq)]
pub struct RaidChase<R> {
    pub raider: R,
    pub pos: (f64, f64),
    pub best: f64,
    pub best_at: f64,
}

/// What the raiders' chase asks of the world host.
pub trait RaidDoor<R> {
    /// Dead, the death screen up, the game paused, or a world being moved: a chase holds.
    fn holds(&self) -> bool;
    /// The raiders' quarry: the mod on, enhanced, walking and spawned outdoors, on their own boat's helm or deck.
    fn at_sea(&self) -> bool;
    /// `navalRaidersOn()`: the sea fight's ships are the raiders.
    fn naval_on(&self) -> bool;
    /// `raidShips(atSea)`: the sea fight stands its raider ships.
    fn raid_ships(&mut self, at_sea: bool);
    /// `naval.raiderHeld()`, each where it sails in native x, z.
    fn naval_held(&self) -> Vec<(String, (f64, f64))>;
    /// `worldTimeScale()`.
    fn scale(&self) -> f64;
    /// `!!travelView?.active`.
    fn view_up(&self) -> bool;
    /// `state.worldCoords(player.pos)`: native x, z.
    fn feet(&self) -> (f64, f64);
    /// `isNight(minuteNow())`.
    fn night(&self) -> bool;
    /// `performance.now()`.
    fn perf_now(&self) -> f64;
    /// `raidNowMs()`: the shared clock.
    fn raid_ms(&self) -> f64;
    /// `playerTravelPixel()`.
    fn pixel(&self) -> (f64, f64);
    /// `raidersNear({ at, ms, open, sea })`.
    fn raiders_near(&mut self, at: (f64, f64), ms: f64) -> Vec<R>;
    /// `tvRaidSea(x, z)`: a native point on the raiders' water.
    fn sea(&mut self, x: f64, z: f64) -> bool;
    /// `raidContact()`: alongside, the mod's own raid.
    fn contact(&mut self);
    /// `owSaySpent(id)`.
    fn say_spent(&mut self, id: &str);
}

/// How often (real ms) the sails about the traveller are read again.
pub const TV_RAID_LIST_MS: f64 = 500.0;

/// The world host's raider book (`tvRaid`).
#[derive(Clone, Debug)]
pub struct RaidBook<R> {
    pub list: Vec<R>,
    /// When the list was read (`performance.now()`).
    pub at: f64,
    pub chase: IndexMap<String, RaidChase<R>>,
    pub spent: IndexSet<String>,
    /// The chases' patience clock (ms, at the world's scale).
    pub clock: f64,
    pub life: f64,
    pub peer: IndexMap<String, PeerWord>,
    /// The raiders spent here, newest first.
    pub spent_at: Vec<String>,
    /// `_seaRaidWordKey`.
    pub word_key: String,
}

impl<R> Default for RaidBook<R> {
    fn default() -> Self {
        RaidBook {
            list: Vec::new(),
            at: f64::NEG_INFINITY,
            chase: IndexMap::new(),
            spent: IndexSet::new(),
            clock: 0.0,
            life: -1.0,
            peer: IndexMap::new(),
            spent_at: Vec::new(),
            word_key: String::new(),
        }
    }
}

impl<R: Chasee> RaidBook<R> {
    /// `travelViewRaiders()`: the raiders about the traveller, read again each [`TV_RAID_LIST_MS`]; a new life lets
    /// the last life's spent ones go (a chase's own stays) and what was said or heard of lives gone.
    // a NaN life keeps its id, as the JS's `!(a < b)` does
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn view(&mut self, door: &mut dyn RaidDoor<R>) -> Vec<R> {
        let t = door.perf_now();
        if t - self.at < TV_RAID_LIST_MS {
            return self.list.clone();
        }
        self.at = t;
        let ms = door.raid_ms();
        let life = (ms / RAIDER_LIFE_MS).floor();
        if life != self.life {
            self.life = life;
            let chase = &self.chase;
            self.spent.retain(|id| chase.contains_key(id));
            self.spent_at.retain(|id| !(raider_life_of(id) < life - 1.0));
            self.peer.retain(|id, _| !(raider_life_of(id) < life - 1.0));
        }
        let at = door.pixel();
        self.list = door.raiders_near(at, ms);
        self.list.clone()
    }

    /// `seaRaidSpend(id)`: gone for its life, kept by the cell (`say`), and said on my frames.
    pub fn spend(&mut self, id: &str, say: &mut dyn FnMut(&str)) {
        self.spent.insert(id.to_string());
        say(id);
        spent_here(&mut self.spent_at, id, RAIDERS_WIRE_MAX);
    }

    /// A spent word heard: spent here, its chase and its peer's word gone.
    pub fn heard_spent(&mut self, id: &str) {
        self.spent.insert(id.to_string());
        self.chase.shift_remove(id);
        self.peer.shift_remove(id);
    }

    /// `seaRaidHear(from, raw, hold, aged)`: a peer's raider word (`bandHear`'s, on my own map pixel).
    #[allow(clippy::too_many_arguments)]
    pub fn hear(
        &mut self,
        from: &str,
        raw: &Value,
        hold: f64,
        aged: f64,
        perf_now: f64,
        pixel: (f64, f64),
        raid_ms: f64,
        my_id: &str,
    ) {
        let life = (raid_ms / RAIDER_LIFE_MS).floor();
        for e in valid_raider_word(raw).as_array().into_iter().flatten() {
            let id = e[0].as_str().unwrap_or("");
            if !raider_near_me(id, pixel.0, pixel.1, life) {
                continue;
            }
            if e[3].as_f64() == Some(2.0) {
                self.heard_spent(id);
                continue;
            }
            if !hear_peer(&mut self.peer, id, e, from, hold, aged, perf_now, RAIDER_WORD_MS) {
                continue;
            }
            if self.chase.contains_key(id) && chase_yields(my_id, from) {
                self.chase.shift_remove(id);
            }
        }
    }

    /// `seaRaidHeld()`: the raiders I hold as my word says them - the Overworld's chases, or the sea fight's ships.
    pub fn held(&self, door: &dyn RaidDoor<R>) -> Vec<(String, (f64, f64))> {
        if !door.naval_on() {
            return self.chase.iter().map(|(id, c)| (id.clone(), c.pos)).collect();
        }
        door.naval_held()
    }

    /// `seaRaidWord(frame, full)`: `bandWord`'s, as `sr`.
    pub fn word(&mut self, door: &dyn RaidDoor<R>, frame: Option<&mut Value>, full: bool) -> bool {
        let held: Vec<(String, Native)> =
            self.held(door).into_iter().map(|(id, (x, z))| (id, Native { x, z })).collect();
        let spent = &self.spent_at;
        word_on(frame, full, !held.is_empty(), !spent.is_empty(), &mut self.word_key, "sr", || {
            raider_word_of(&held, spent)
        })
    }

    /// `raidFrame(dt)`: at sea, a sail sighted under the view gives chase; each chase steps, is lost or comes
    /// alongside (spent either way, and said). Ashore every chase is given up.
    /// CLIENT-DECIDES: src/scenes/world.js:29683 (a raider alongside makes the mod's raid).
    pub fn frame(&mut self, door: &mut dyn RaidDoor<R>, dt: f64) {
        if door.holds() {
            return;
        }
        let at = door.at_sea();
        if door.naval_on() {
            self.chase.clear();
            door.raid_ships(at);
            return;
        }
        if !at {
            let ids: Vec<String> = self.chase.keys().cloned().collect();
            for id in &ids {
                self.spend(id, &mut |i| door.say_spent(i));
            }
            self.chase.clear();
            return;
        }
        let scale = door.scale();
        self.clock += dt * 1000.0 * jmax(1.0, scale);
        let up = door.view_up();
        let here = door.feet();
        let per_m = NATIVE_PIXEL / 819.2;
        if up && self.chase.is_empty() {
            let sight = raider_sight(door.night());
            for r in self.view(door) {
                let id = r.chase_id().to_string();
                if self.spent.contains(&id)
                    || self.chase.contains_key(&id)
                    || peer_chase(&mut self.peer, &id, door.perf_now()).is_some()
                {
                    continue;
                }
                let (x, z) = r.chase_at();
                if dfo_motor::jsmath::hypot2(x - here.0, z - here.1) / per_m > sight {
                    continue;
                }
                self.chase.insert(id, RaidChase { raider: r, pos: (x, z), best: f64::INFINITY, best_at: self.clock });
                break;
            }
        }
        let ids: Vec<String> = self.chase.keys().cloned().collect();
        for id in ids {
            let c = &self.chase[&id];
            let contact = if up { RAIDER_CONTACT_M } else { RAIDER_CONTACT_PLAY_M };
            let quarry = Native { x: here.0, z: here.1 };
            let pos = Native { x: c.pos.0, z: c.pos.1 };
            let step =
                raider_chase_step(pos, quarry, dt, scale, contact, self.clock, c.best, c.best_at, &mut |x, z| {
                    door.sea(x, z)
                });
            let c = self.chase.get_mut(&id).expect("chase kept");
            c.pos = (step.pos.x, step.pos.z);
            c.best = step.best;
            c.best_at = step.best_at;
            if step.state == "chase" {
                continue;
            }
            self.chase.shift_remove(&id);
            self.spend(&id, &mut |i| door.say_spent(i));
            if step.state == "contact" {
                door.contact();
            }
        }
    }
}
