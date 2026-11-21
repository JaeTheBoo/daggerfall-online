//! The storm overhead's strike count (src/world/weather.js `LightningPlayer`, as far as its `strikes` go): the sea's
//! ventures read a new strike under the Aether storm (`seaVentures.step(lightning?.strikes ?? 0)`). The player stands
//! while the shown weather is thunder and is dropped when it is not, as src/scenes/world.js keeps `lightning`.
//!
//! Only the schedule is ported: the flash's sun strobe and its clip class are the storm lights' (dfo-hosts lightning).

/// `src/formats/umRandom.js` UMRandom (Unity.Mathematics.Random).
#[derive(Clone, Debug)]
struct UmRandom(u32);

impl UmRandom {
    fn new(seed: u32) -> Self {
        let mut r = UmRandom(if seed == 0 { 1 } else { seed });
        r.next_state();
        r
    }
    fn next_state(&mut self) -> u32 {
        let t = self.0;
        let mut s = t;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.0 = s;
        t
    }
    fn next_float(&mut self) -> f64 {
        f64::from(f32::from_bits(0x3f80_0000 | (self.next_state() >> 9))) - 1.0
    }
    /// `_int`: random.Next semantics, `max` exclusive.
    fn int(&mut self, min: f64, max: f64) -> f64 {
        min + (self.next_float() * (max - min)).floor()
    }
}

/// `LightningPlayer`'s schedule: a 4-35 s wait, then a run of flash slots; each run is one strike.
#[derive(Clone, Debug)]
pub struct LightningPlayer {
    rng: UmRandom,
    wait: f64,
    slots: f64,
    running: bool,
    slots_done: f64,
    lit_half: bool,
    /// Strikes so far.
    pub strikes: u32,
}

impl LightningPlayer {
    /// `new LightningPlayer(seed)`; world.js seeds it with `?wseed` or 1.
    pub fn new(seed: u32) -> Self {
        let mut rng = UmRandom::new(seed);
        let wait = rng.int(4.0, 35.0);
        LightningPlayer { rng, wait, slots: 0.0, running: false, slots_done: 0.0, lit_half: false, strikes: 0 }
    }

    /// `tick(dt)`: one rendered frame.
    pub fn tick(&mut self, dt: f64) {
        self.wait -= dt;
        if !self.running {
            if self.wait > 0.0 {
                return;
            }
            let pick = self.rng.next_float();
            let (min, max) = if pick < 1.0 / 3.0 {
                (4.0, 8.0)
            } else if pick < 2.0 / 3.0 {
                (5.0, 10.0)
            } else {
                (20.0, 30.0)
            };
            self.slots = self.rng.int(min, max);
            self.running = true;
            self.strikes += 1;
            self.slots_done = 0.0;
            self.lit_half = false;
            self.wait = self.rng.int(4.0, 35.0);
        }
        if self.lit_half {
            self.lit_half = false;
            self.slots_done += 1.0;
        } else if self.rng.next_float() < 0.6 {
            self.lit_half = true;
        } else {
            self.slots_done += 1.0;
        }
        if self.slots_done >= self.slots {
            self.running = false;
        }
    }
}

/// world.js's `lightning`: stood while the shown weather is thunder, kept across frames, dropped when it clears.
#[derive(Clone, Debug, Default)]
pub struct Strikes(Option<LightningPlayer>);

impl Strikes {
    /// One frame under `weather`; answers the strikes so far (`lightning?.strikes ?? 0`).
    pub fn frame(&mut self, weather: &str, dt: f64) -> f64 {
        if weather == "thunder" {
            self.0.get_or_insert_with(|| LightningPlayer::new(1)).tick(dt);
        } else {
            self.0 = None;
        }
        self.0.as_ref().map_or(0.0, |l| l.strikes.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_storm_strikes_within_its_first_wait_and_clears() {
        let mut s = Strikes::default();
        let mut n = 0.0;
        for _ in 0..(36 * 60) {
            n = s.frame("thunder", 1.0 / 60.0);
        }
        assert!(n >= 1.0, "one wait is at most 35 s");
        assert_eq!(s.frame("clear", 1.0 / 60.0), 0.0);
    }

    #[test]
    fn strikes_land_on_the_js_frames() {
        // node: new LightningPlayer(1), ticked 1/60 s; the first wait, then each frame a strike lands on.
        let mut p = LightningPlayer::new(1);
        assert_eq!(p.wait, 4.0);
        let mut at = Vec::new();
        for i in 0..(60 * 200) {
            let s = p.strikes;
            p.tick(1.0 / 60.0);
            if p.strikes != s {
                at.push(i);
            }
        }
        assert_eq!(at, [240, 601, 2102, 3963, 5344, 5944, 7865, 9786, 10506, 11406]);
    }
}
