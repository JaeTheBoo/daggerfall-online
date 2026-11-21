//! One Delve site's foes (src/scenes/delve/delveHold.js `createHoldFoes`): this page's machine stands them while the
//! room names it (`me.fm`), counts the wave's downed and the captain's fall off the pool, and fills the word the room
//! judges (`o`, `kw`, `kn`, `wc`, `cf`). The room decides the encounter; the machine only stands and counts.
//!
//! The JS stands a foe with an awaited spawn and counts it in flight (`pending`) until it stands. Here a spawn stands
//! at once, so nothing is ever in flight and `pending` is always 0 between calls.

use std::collections::HashMap;

use dfo_events::delve::law::DelveSite;
use dfo_mobiles::basics::{basics, Behaviour};
use dfo_scenerules::scenes::delve::hold_stand_places;
use serde_json::Value;

type V3 = [f64; 3];

/// delveHold.js HOLD_STAND_TRIES: a foe asked of the table this often before its place stays empty.
pub const HOLD_STAND_TRIES: usize = 3;
/// delveHold.js HOLD_RESTAND_MS: a captain gone without its fall is stood again after this long.
pub const HOLD_RESTAND_MS: f64 = 2_000.0;
/// sceneMount.js PLACE_FOE_DEFAULTS.separationDistance: a foe stands this far over its spot.
const SEPARATION_M: f64 = 1.25;

/// A foe's mark (`f._delve`): its site, the attempt that stood it, its wave, whether it is the captain, and the
/// source it poured from or whether it drifted in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamp {
    pub i: f64,
    pub g: u64,
    pub w: f64,
    pub cap: bool,
    pub src: Option<usize>,
    pub drift: bool,
}

/// The pool a site's foes stand in (delveHost.js `foeHost`).
pub trait HoldHost {
    /// A mobile of the dungeon's table (chooseRandomEnemy), below 0 for none.
    fn pick(&mut self) -> i64;
    /// One foe stood at `at` facing `yaw` (radians), with its mark: its number in the pool, None if it did not stand.
    fn spawn(&mut self, mobile: i64, at: V3, yaw: f64, stamp: &Stamp) -> Option<u64>;
    fn remove(&mut self, n: u64);
    /// Foe `n` as the pool holds it: Some(false) alive, Some(true) down, None gone without its fall (let go).
    fn state(&self, n: u64) -> Option<bool>;
    /// The encounter clock (ms).
    fn now(&self) -> f64;
}

/// One site's foes.
pub struct HoldFoes {
    site: DelveSite,
    gen: u64,
    wave: f64,
    stood: f64,
    traits: f64,
    asked_at: f64,
    live: f64,
    kn: f64,
    cap_live: bool,
    cap_down: bool,
    drift_live: f64,
    src_live: HashMap<usize, f64>,
    /// Every foe this machine stood, by its pool number.
    mine: Vec<(u64, Stamp)>,
}

impl HoldFoes {
    pub fn new(site: DelveSite) -> HoldFoes {
        HoldFoes {
            site,
            gen: 0,
            wave: 0.0,
            stood: 0.0,
            traits: 0.0,
            asked_at: f64::NEG_INFINITY,
            live: 0.0,
            kn: 0.0,
            cap_live: false,
            cap_down: false,
            drift_live: 0.0,
            src_live: HashMap::new(),
            mine: Vec::new(),
        }
    }

    fn stand_one(&mut self, host: &mut dyn HoldHost, pos: V3, stamp: Stamp) -> Option<u64> {
        for _ in 0..HOLD_STAND_TRIES {
            let t = host.pick();
            if t < 0 {
                return None;
            }
            let fly = u16::try_from(t).ok().and_then(basics).is_some_and(|b| matches!(b.behaviour, Behaviour::Flying));
            let at = [pos[0], pos[1] + SEPARATION_M + if fly { 1.5 } else { 0.0 }, pos[2]];
            let yaw = (self.site.x - pos[0]).atan2(self.site.z - pos[2]);
            if let Some(n) = host.spawn(t, at, yaw, &stamp) {
                self.mine.push((n, stamp));
                return Some(n);
            }
        }
        None
    }

    fn stamp(&self, w: f64, cap: bool) -> Stamp {
        Stamp { i: self.site.i, g: self.gen, w, cap, src: None, drift: false }
    }

    fn stand_wave(&mut self, host: &mut dyn HoldHost, w: f64, n: usize) {
        self.wave = w;
        self.stood = 0.0;
        for p in hold_stand_places(&self.site, n) {
            if self.stand_one(host, p, self.stamp(w, false)).is_some() && self.wave == w {
                self.stood += 1.0;
            }
        }
    }

    // shortcut: the captain's boss traits (bossTraits.js giveBossTraits) and the elite mark are not laid on the pool's
    // foe (OwnFoe carries neither yet); its blows are the game server's rolls once held.
    fn stand_captain(&mut self, host: &mut dyn HoldHost) {
        self.asked_at = host.now();
        let at = hold_stand_places(&self.site, 1)[0];
        self.stand_one(host, at, self.stamp(0.0, true));
    }

    /// The ledger's events: a wave, the captain, the attempt failed or won.
    pub fn on(&mut self, host: &mut dyn HoldHost, ev: &Value) {
        let n = |k: &str| ev.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        match ev.get("k").and_then(Value::as_str) {
            Some("wave") => self.stand_wave(host, n("w"), n("wz").max(0.0) as usize),
            Some("captain") => {
                self.traits = n("traits");
                self.stand_captain(host);
            }
            Some("failed" | "won") => self.crumble(host),
            _ => {}
        }
    }

    /// Every living foe of this site's goes, and its counts with them.
    pub fn crumble(&mut self, host: &mut dyn HoldHost) {
        self.gen += 1;
        (self.wave, self.stood, self.traits, self.live, self.kn, self.drift_live) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (self.cap_live, self.cap_down) = (false, false);
        self.src_live.clear();
        for (n, _) in std::mem::take(&mut self.mine) {
            if host.state(n) == Some(false) {
                host.remove(n);
            }
        }
    }

    /// The pool read once: this attempt's living foes, the wave's downed, the captain's state, and a captain gone
    /// without its fall stood again.
    pub fn frame(&mut self, host: &mut dyn HoldHost) {
        (self.live, self.kn, self.drift_live) = (0.0, 0.0, 0.0);
        (self.cap_live, self.cap_down) = (false, false);
        self.src_live.clear();
        let gen = self.gen;
        // a foe of an older attempt that is gone counts for nothing again
        self.mine.retain(|(n, s)| s.g == gen || host.state(*n).is_some());
        for (n, s) in &self.mine {
            if s.g != gen {
                continue;
            }
            let Some(dead) = host.state(*n) else { continue };
            let alive = !dead;
            if alive && s.src.is_some() {
                *self.src_live.entry(s.src.unwrap_or(0)).or_default() += 1.0;
            } else if alive && s.drift {
                self.drift_live += 1.0;
            } else if alive {
                if s.cap {
                    self.cap_live = true;
                } else if s.w == self.wave {
                    self.live += 1.0;
                }
            } else if s.cap {
                self.cap_down = true;
            } else if s.w == self.wave {
                self.kn += 1.0;
            }
        }
        let restand = host.now() - self.asked_at >= HOLD_RESTAND_MS;
        if self.traits != 0.0 && !self.cap_down && !self.cap_live && restand {
            self.stand_captain(host);
        }
    }

    /// This machine's word: `[o, kw, kn, wc, cf]` - it stands the foes; the wave's downed and its clear (each of its
    /// foes down or gone, none still coming); the captain's fall.
    pub fn word(&self) -> [f64; 5] {
        let clear = self.wave > 0.0 && self.stood > 0.0 && self.live == 0.0;
        [1.0, self.wave, self.kn, if clear { self.wave } else { 0.0 }, if self.cap_down { 1.0 } else { 0.0 }]
    }

    /// One foe poured from source `j` at `at`.
    pub fn pour(&mut self, host: &mut dyn HoldHost, j: usize, at: V3) {
        self.stand_one(host, at, Stamp { src: Some(j), ..self.stamp(0.0, false) });
    }

    /// One foe drifting in at `at`.
    pub fn drift(&mut self, host: &mut dyn HoldHost, at: V3) {
        self.stand_one(host, at, Stamp { drift: true, ..self.stamp(0.0, false) });
    }

    /// A source's own foes alive.
    pub fn source_live(&self, j: usize) -> f64 {
        self.src_live.get(&j).copied().unwrap_or(0.0)
    }

    /// The drifting foes alive.
    pub fn drift_live(&self) -> f64 {
        self.drift_live
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The fixture's pool: each foe alive, down or gone; the picks in turn.
    struct Pool {
        foes: Vec<Option<bool>>,
        picks: Vec<i64>,
        k: usize,
        now: f64,
        spawns: Vec<Value>,
    }

    impl HoldHost for Pool {
        fn pick(&mut self) -> i64 {
            self.k += 1;
            self.picks[(self.k - 1) % self.picks.len()]
        }
        fn spawn(&mut self, mobile: i64, at: V3, yaw: f64, s: &Stamp) -> Option<u64> {
            self.spawns.push(json!([mobile, at, yaw, s.w, s.cap, s.src, s.drift]));
            self.foes.push(Some(false));
            Some(self.foes.len() as u64 - 1)
        }
        fn remove(&mut self, n: u64) {
            self.foes[n as usize] = None;
        }
        fn state(&self, n: u64) -> Option<bool> {
            self.foes[n as usize]
        }
        fn now(&self) -> f64 {
            self.now
        }
    }

    fn close(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-9,
            (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| close(a, b)),
            _ => a == b,
        }
    }

    /// conformance/delve-hold.fixture.mjs drives createHoldFoes through the same steps; each step's word, state and
    /// the spawns asked of the pool must match.
    #[test]
    fn matches_the_js() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/delve-hold/hold.json");
        let Ok(text) = std::fs::read_to_string(p) else { return };
        let fx: Value = serde_json::from_str(&text).unwrap();
        let s = &fx["site"];
        let f = |k: &str| s[k].as_f64().unwrap();
        let site = DelveSite {
            i: f("i"),
            kind: s["kind"].as_str().unwrap().into(),
            x: f("x"),
            y: f("y"),
            z: f("z"),
            r: f("r"),
            tier: s["tier"].as_str().unwrap().into(),
            vault: None,
        };
        let picks = fx["picks"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
        let mut pool = Pool { foes: Vec::new(), picks, k: 0, now: 0.0, spawns: Vec::new() };
        let mut h = HoldFoes::new(site);
        for (i, step) in fx["steps"].as_array().unwrap().iter().enumerate() {
            let (op, arg) = (step[0].as_str().unwrap(), &step[1]);
            match op {
                "on" => h.on(&mut pool, arg),
                "down" => pool.foes[arg.as_u64().unwrap() as usize] = Some(true),
                "gone" => pool.foes[arg.as_u64().unwrap() as usize] = None,
                "now" => pool.now = arg.as_f64().unwrap(),
                "pour" => h.pour(&mut pool, arg[0].as_u64().unwrap() as usize, [arg[1][0].as_f64().unwrap(), 0.0, 0.0]),
                "drift" => h.drift(&mut pool, [arg[0].as_f64().unwrap(), 0.0, arg[1].as_f64().unwrap()]),
                "crumble" => h.crumble(&mut pool),
                _ => panic!("{op}"),
            }
            h.frame(&mut pool);
            let got = json!([h.word(), h.source_live(0), h.drift_live(), pool.foes.len()]);
            assert!(close(&got, &step[2]), "step {i} {op}: {got} vs {}", step[2]);
        }
        assert!(close(&Value::Array(pool.spawns), &fx["spawns"]), "the spawns asked");
    }
}
