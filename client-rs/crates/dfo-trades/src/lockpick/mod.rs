//! The tumblers: what a lock is made of and how hard each part is (`src/systems/lockpick/lockpickLaw.js`), and the
//! machine the lock's window feeds a frame at a time (`src/systems/lockpick/lockpickAct.js`). The lockpick item is [`item`]; the rule parts
//! of the host and the action graph's lockpicking are [`host`].
//!
//! DFU rolls the lock's chance once; here that chance is the lock's tolerance: how long the binding pin hangs at the
//! shear line, and how often a slip snaps the pick. Nothing reads a clock or a die: the caller hands both in.

pub mod host;
pub mod item;

use dfo_travel::foraging::attribute_band;
use dfo_travel::js::{to_int32, to_uint32, JsMath};

/// A lock has at least this many pins, at most `LOCK_PINS_MAX`, one more each `LOCK_PINS_STEP` of its value.
pub const LOCK_PINS_MIN: f64 = 2.0;
pub const LOCK_PINS_MAX: f64 = 6.0;
pub const LOCK_PINS_STEP: f64 = 4.0;
/// A lock of this value has one spool pin; of `SPOOL_TWO`, two.
pub const SPOOL_ONE: f64 = 8.0;
pub const SPOOL_TWO: f64 = 14.0;

/// The act's numbers (`LOCKPICK_ACT`), seconds unless named.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActNumbers {
    pub rise_s: f64,
    pub rise_jitter: f64,
    pub fall_s: f64,
    pub spring_s: f64,
    pub grace_s: f64,
    pub window_min_s: f64,
    pub window_max_s: f64,
    pub break_scale: f64,
    pub break_min: f64,
    pub break_max: f64,
    pub free_risk: f64,
    pub sense_skill: f64,
}
pub const LOCKPICK_ACT: ActNumbers = ActNumbers {
    rise_s: 0.2,
    rise_jitter: 0.45,
    fall_s: 0.32,
    spring_s: 0.22,
    grace_s: 0.03,
    window_min_s: 0.08,
    window_max_s: 0.6,
    break_scale: 0.55,
    break_min: 0.04,
    break_max: 0.6,
    free_risk: 0.35,
    sense_skill: 50.0,
};

/// The professions' four Agility bands (`src/net/professionLaw.js` ACT_BANDS), the acts' own.
pub const ACT_BANDS: [f64; 4] = [0.85, 1.0, 1.15, 1.3];

/// `Number(x) || 0`.
fn or0(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}
fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    lo.js_max(hi.js_min(x))
}
/// DFU's chance, held to 5..95; one that is not a finite number is the floor.
fn chance_of(chance: f64) -> f64 {
    clamp(if chance.is_finite() { chance } else { 5.0 }, 5.0, 95.0)
}

/// `pinsFor(lock)`: the pins a lock of `lock` has.
pub fn pins_for(lock: f64) -> f64 {
    clamp(LOCK_PINS_MIN + (0f64.js_max(or0(lock)) / LOCK_PINS_STEP).floor(), LOCK_PINS_MIN, LOCK_PINS_MAX)
}
/// `spoolsFor(lock)`: the spool pins among them.
pub fn spools_for(lock: f64) -> f64 {
    let l = or0(lock);
    if l >= SPOOL_TWO {
        2.0
    } else if l >= SPOOL_ONE {
        1.0
    } else {
        0.0
    }
}
/// `setWindowS(chance, band)`: the hang at the shear line for DFU's `chance`, by the Agility band (`None` is 1).
pub fn set_window_s(chance: f64, band: Option<f64>) -> f64 {
    let a = LOCKPICK_ACT;
    let b = band.unwrap_or(1.0);
    (a.window_min_s + ((a.window_max_s - a.window_min_s) * (chance_of(chance) - 5.0)) / 90.0)
        * if b > 0.0 { b } else { 1.0 }
}
/// `slipBreakChance(chance)`: the chance (0..1) a slip snaps the pick.
pub fn slip_break_chance(chance: f64) -> f64 {
    clamp(
        ((100.0 - chance_of(chance)) / 100.0) * LOCKPICK_ACT.break_scale,
        LOCKPICK_ACT.break_min,
        LOCKPICK_ACT.break_max,
    )
}
/// `lockBand(agility)`: the Agility band a lock is picked in.
pub fn lock_band(agility: f64) -> f64 {
    ACT_BANDS[attribute_band(or0(agility))]
}
/// `sensesBinding(skill)`: whether this Lockpicking tells the binding pin apart before lifting it.
pub fn senses_binding(skill: f64) -> bool {
    or0(skill) >= LOCKPICK_ACT.sense_skill
}

/// `lockSeed(key)`: FNV-1a over the key's UTF-16 units, so a lock binds the same way every visit, on every client.
pub fn lock_seed(key: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for c in key.encode_utf16() {
        h ^= u32::from(c);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}
/// mulberry32 over `seed`, as the JS's `stream`.
struct Stream(u32);
impl Stream {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}
/// `bindingOrder(n, seed)`: the order a lock's `n` pins bind in, a Fisher-Yates shuffle by its seed.
pub fn binding_order(n: f64, seed: f64) -> Vec<usize> {
    let len = to_int32(n).max(0) as usize;
    let mut order: Vec<usize> = (0..len).collect();
    let mut r = Stream(to_uint32(seed));
    for i in (1..len).rev() {
        let j = (r.next() * (i + 1) as f64).floor() as usize;
        order.swap(i, j);
    }
    order
}
/// `spoolPins(n, spools, seed)`: which pins are spools, never the first to bind.
pub fn spool_pins(n: f64, spools: f64, seed: f64) -> Vec<bool> {
    let order = binding_order(n, seed);
    let mut r = Stream(to_uint32(seed) ^ 0x9e37_79b9);
    let mut pool: Vec<usize> = order.iter().skip(1).copied().collect();
    let mut out = vec![false; order.len()];
    let most = spools.js_min(pool.len() as f64);
    let mut k = 0usize;
    while (k as f64) < most {
        let j = k + (r.next() * (pool.len() - k) as f64).floor() as usize;
        pool.swap(k, j);
        out[pool[k]] = true;
        k += 1;
    }
    out
}
/// `autoOpens(chance, roll01, exterior)`: DFU's own roll, each site's (a front door rolls 1..100, underground 0..99).
pub fn auto_opens(chance: f64, roll01: f64, exterior: bool) -> bool {
    f64::from(u8::from(exterior)) + (roll01 * 100.0).floor() < chance_of(chance)
}

/// A pin's phase: at rest, lifted (rising, hanging at the shear line, falling), bouncing free, set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Rest,
    Rise,
    Hang,
    Fall,
    Spring,
    Set,
}
impl Phase {
    /// The JS's `PIN` name.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Rest => "rest",
            Phase::Rise => "rise",
            Phase::Hang => "hang",
            Phase::Fall => "fall",
            Phase::Spring => "spring",
            Phase::Set => "set",
        }
    }
}

/// One pin: its phase and time in it, its place (0 at rest, 1 at the shear line), its lift's rise.
#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub phase: Phase,
    pub t: f64,
    pub y: f64,
    pub rise: f64,
    pub spool: bool,
    pub false_set: bool,
}

/// What `createLockpickAct` is made from: DFU's `chance` here (5..95), the lock's `seed`, the Agility `band`, the live
/// Lockpicking `skill`, and whether it is a building's front door.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LockSpec {
    pub lock: f64,
    pub chance: f64,
    pub seed: f64,
    pub band: f64,
    pub skill: f64,
    pub exterior: bool,
}

/// The tumblers (`createLockpickAct`'s state and its calls). Every call that rolls takes the die.
#[derive(Clone, Debug, PartialEq)]
pub struct LockpickAct {
    pub lock: f64,
    pub chance: f64,
    pub n: usize,
    pub order: Vec<usize>,
    pub pins: Vec<Pin>,
    pub window: f64,
    pub break_chance: f64,
    pub exterior: bool,
    pub sense: bool,
    /// The pin the pick stands under.
    pub pos: usize,
    /// How many pins are set: the binding pin is `order[next]`.
    pub next: usize,
    pub open: bool,
    pub done: bool,
    pub broken: u32,
    pub slips: u32,
    pub sets: u32,
    /// The last press's answer and its pin (-1 for the Auto attempt).
    pub last: Option<&'static str>,
    pub last_pin: i64,
}

/// `report()`: open or not, picks snapped, pins set, slips survived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    pub open: bool,
    pub broken: u32,
    pub sets: u32,
    pub slips: u32,
}

impl LockpickAct {
    pub fn new(s: LockSpec) -> Self {
        let a = LOCKPICK_ACT;
        let n = pins_for(s.lock) as usize;
        let order = binding_order(n as f64, s.seed);
        let spool = spool_pins(n as f64, spools_for(s.lock), s.seed);
        let pins = (0..n)
            .map(|i| Pin { phase: Phase::Rest, t: 0.0, y: 0.0, rise: a.rise_s, spool: spool[i], false_set: false })
            .collect();
        LockpickAct {
            lock: s.lock,
            chance: s.chance,
            n,
            order,
            pins,
            window: set_window_s(s.chance, Some(s.band)),
            break_chance: slip_break_chance(s.chance),
            exterior: s.exterior,
            sense: senses_binding(s.skill),
            pos: 0,
            next: 0,
            open: false,
            done: false,
            broken: 0,
            slips: 0,
            sets: 0,
            last: None,
            last_pin: -1,
        }
    }

    /// The binding pin now, or -1 once open.
    pub fn binding(&self) -> i64 {
        if self.next < self.n {
            self.order[self.next] as i64
        } else {
            -1
        }
    }

    fn drop_all(&mut self) {
        for p in &mut self.pins {
            p.phase = Phase::Rest;
            p.t = 0.0;
            p.y = 0.0;
            p.false_set = false;
        }
        self.next = 0;
    }

    fn place(p: &Pin) -> f64 {
        let a = LOCKPICK_ACT;
        match p.phase {
            Phase::Rise => 1f64.js_min(p.t / p.rise),
            Phase::Hang | Phase::Set => 1.0,
            Phase::Fall => 0f64.js_max(1.0 - p.t / a.fall_s),
            Phase::Spring => {
                let h = p.t / a.spring_s;
                0f64.js_max(if h < 0.5 { h * 2.0 } else { 2.0 - h * 2.0 }) * 0.85
            }
            Phase::Rest => 0.0,
        }
    }

    fn in_window(p: &Pin) -> bool {
        let g = LOCKPICK_ACT.grace_s;
        p.phase == Phase::Hang || (p.phase == Phase::Rise && p.t >= p.rise - g) || (p.phase == Phase::Fall && p.t <= g)
    }

    fn answer(&mut self, what: &'static str, i: i64) -> Option<&'static str> {
        self.last = Some(what);
        self.last_pin = i;
        Some(what)
    }

    fn rest(p: &mut Pin) {
        p.phase = Phase::Rest;
        p.t = 0.0;
        p.y = 0.0;
    }

    fn slip(&mut self, i: usize, rng: &mut dyn FnMut() -> f64) -> Option<&'static str> {
        Self::rest(&mut self.pins[i]);
        if rng() < self.break_chance {
            self.broken += 1;
            self.drop_all();
            return self.answer("break", i as i64);
        }
        self.slips += 1;
        if self.next > 0 {
            let back = self.order[self.next - 1];
            Self::rest(&mut self.pins[back]);
            self.next -= 1;
        }
        for q in &mut self.pins {
            if q.phase != Phase::Set {
                q.false_set = false;
            }
        }
        self.answer("slip", i as i64)
    }

    /// One frame of `dt` seconds (held to 0..0.25): every moving pin goes on.
    pub fn tick(&mut self, dt: f64) {
        if self.done {
            return;
        }
        let a = LOCKPICK_ACT;
        let step = 0f64.js_max(0.25f64.js_min(or0(dt)));
        let window = self.window;
        for p in &mut self.pins {
            if p.phase == Phase::Rest || p.phase == Phase::Set {
                p.y = Self::place(p);
                continue;
            }
            p.t += step;
            if p.phase == Phase::Rise && p.t >= p.rise {
                p.t -= p.rise;
                p.phase = Phase::Hang;
            }
            if p.phase == Phase::Hang && p.t >= window {
                p.t -= window;
                p.phase = Phase::Fall;
            }
            if p.phase == Phase::Fall && p.t >= a.fall_s {
                p.t = 0.0;
                p.phase = Phase::Rest;
            }
            if p.phase == Phase::Spring && p.t >= a.spring_s {
                p.t = 0.0;
                p.phase = Phase::Rest;
            }
            p.y = Self::place(p);
        }
    }

    /// The pick moved one pin by the sign of `d`, held to the lock.
    pub fn move_by(&mut self, d: f64) -> usize {
        if !self.done {
            let s = or0(d);
            let sign = if s > 0.0 {
                1.0
            } else if s < 0.0 {
                -1.0
            } else {
                0.0
            };
            self.pos = 0f64.js_max(((self.n - 1) as f64).js_min(self.pos as f64 + sign)) as usize;
        }
        self.pos
    }

    /// The pick put under pin `i` (a whole number inside the lock).
    pub fn aim(&mut self, i: f64) -> usize {
        if !self.done && i.fract() == 0.0 && i >= 0.0 && i < self.n as f64 {
            self.pos = i as usize;
        }
        self.pos
    }

    /// The press under the pick: `lift`, `springy`, `set`, `false-set`, `open`, `already`, `slip` or `break`; `None`
    /// once the attempt is over.
    pub fn press(&mut self, rng: &mut dyn FnMut() -> f64) -> Option<&'static str> {
        if self.done {
            return None;
        }
        let a = LOCKPICK_ACT;
        let i = self.pos;
        let binding = self.binding();
        let phase = self.pins[i].phase;
        if phase == Phase::Set {
            return self.answer("already", i as i64);
        }
        if phase == Phase::Rest {
            if i as i64 == binding {
                let p = &mut self.pins[i];
                p.phase = Phase::Rise;
                p.t = 0.0;
                p.rise = a.rise_s * (1.0 + a.rise_jitter * (2.0 * rng() - 1.0));
                return self.answer("lift", i as i64);
            }
            if rng() < self.break_chance * a.free_risk {
                self.broken += 1;
                self.drop_all();
                return self.answer("break", i as i64);
            }
            let p = &mut self.pins[i];
            p.phase = Phase::Spring;
            p.t = 0.0;
            return self.answer("springy", i as i64);
        }
        if i as i64 != binding || !Self::in_window(&self.pins[i]) {
            return self.slip(i, rng);
        }
        let p = &mut self.pins[i];
        if p.spool && !p.false_set {
            p.false_set = true;
            Self::rest(p);
            return self.answer("false-set", i as i64);
        }
        p.phase = Phase::Set;
        p.t = 0.0;
        p.y = 1.0;
        self.next += 1;
        self.sets += 1;
        if self.next >= self.n {
            self.open = true;
            self.done = true;
            return self.answer("open", i as i64);
        }
        self.answer("set", i as i64)
    }

    /// The Auto attempt, DFU's roll: `open`, or `break` (every set pin down).
    pub fn auto(&mut self, rng: &mut dyn FnMut() -> f64) -> Option<&'static str> {
        if self.done {
            return None;
        }
        if auto_opens(self.chance, rng(), self.exterior) {
            for p in &mut self.pins {
                p.phase = Phase::Set;
                p.t = 0.0;
                p.y = 1.0;
            }
            self.next = self.n;
            self.open = true;
            self.done = true;
            return self.answer("open", -1);
        }
        self.broken += 1;
        self.drop_all();
        self.answer("break", -1)
    }

    /// The attempt over: the picks gone, or the player walked away.
    pub fn cancel(&mut self) {
        self.done = true;
    }

    pub fn report(&self) -> Report {
        Report { open: self.open, broken: self.broken, sets: self.sets, slips: self.slips }
    }
}
