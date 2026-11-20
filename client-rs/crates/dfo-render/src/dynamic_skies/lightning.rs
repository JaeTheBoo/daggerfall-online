//! LightningFlash.cs (src/systems/dynamicSkies/dynamicSkies.js LightningFlash): a point light over the player, half the times an ambient effect
//! plays under a Thunder sky, a third of those a double flash. Coroutines overlap as in Unity: a later flash re-rolls
//! the light and the earliest routine to end switches it off. The rng is the sky's, passed in.

/// The light for the point-light channel: colour times intensity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlashLight {
    pub at: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
}

#[derive(Clone, Debug)]
struct Routine {
    t: f64,
    /// (light on, seconds) steps.
    steps: Vec<(bool, f64)>,
    /// -1 until its first frame.
    step: i32,
    player_pos: [f64; 3],
}

#[derive(Clone, Debug)]
pub struct LightningFlash {
    pub flash_duration: f64,
    pub time_scale: f64,
    pub at: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
    pub intensity: f64,
    pub enabled: bool,
    routines: Vec<Routine>,
}

impl Default for LightningFlash {
    fn default() -> Self {
        // BLBSkybox.Start sets the duration 0.2
        LightningFlash {
            flash_duration: 0.2,
            time_scale: 1.0,
            at: [0.0; 3],
            range: 0.0,
            color: [1.0; 3],
            intensity: 0.0,
            enabled: false,
            routines: Vec::new(),
        }
    }
}

impl LightningFlash {
    /// StartFlash: whether a flash was rolled.
    pub fn start_flash(&mut self, rng: &mut dyn FnMut() -> f64, player_pos: [f64; 3]) -> bool {
        if rng() < 0.5 / self.time_scale {
            let steps = if rng() < 0.33 / self.time_scale {
                let half = (self.flash_duration * self.time_scale) / 2.0;
                vec![(true, half), (false, 0.1 * self.time_scale), (true, half)]
            } else {
                vec![(true, self.flash_duration * self.time_scale)]
            };
            self.routines.push(Routine { t: 0.0, steps, step: -1, player_pos });
            return true;
        }
        false
    }

    fn flash_once(&mut self, rng: &mut dyn FnMut() -> f64, p: [f64; 3]) {
        let mut range = |min: f64, max: f64| min + rng() * (max - min);
        self.color = [range(0.8, 1.0), range(0.8, 1.0), range(0.8, 1.0)];
        self.intensity = range(0.5, 1.5);
        self.range = range(500.0, 1000.0);
        self.at = [p[0] + range(-10.0, 10.0), p[1] + range(20.0, 40.0), p[2] + range(-10.0, 10.0)];
        self.enabled = true;
    }

    /// Advance the routines a frame. A routine's first frame turns the light on and is not charged against the
    /// duration (a flash always shows for a frame). `player_pos` is read live at each flash.
    pub fn tick(&mut self, rng: &mut dyn FnMut() -> f64, dt: f64, player_pos: Option<[f64; 3]>) -> Option<FlashLight> {
        let mut routines = std::mem::take(&mut self.routines);
        for r in routines.iter_mut() {
            if r.step == -1 {
                r.step = 0;
                r.t = 0.0;
                self.enter(rng, r, player_pos);
                continue;
            }
            r.t += dt;
            while (r.step as usize) < r.steps.len() && r.t >= r.steps[r.step as usize].1 {
                r.t -= r.steps[r.step as usize].1;
                if r.steps[r.step as usize].0 {
                    self.enabled = false; // "Turn off the light"
                }
                r.step += 1;
                if (r.step as usize) < r.steps.len() {
                    self.enter(rng, r, player_pos);
                }
            }
        }
        routines.retain(|r| r.step < r.steps.len() as i32);
        self.routines = routines;
        if !self.enabled {
            return None;
        }
        let i = self.intensity;
        Some(FlashLight { at: self.at, range: self.range, color: self.color.map(|c| c * i) })
    }

    fn enter(&mut self, rng: &mut dyn FnMut() -> f64, r: &Routine, live: Option<[f64; 3]>) {
        if r.steps[r.step as usize].0 {
            self.flash_once(rng, live.unwrap_or(r.player_pos));
        }
    }

    /// InteriorTransitionEvent's teardown: StopAllCoroutines and the light off.
    pub fn stop_all(&mut self) {
        self.routines.clear();
        self.enabled = false;
    }
}
