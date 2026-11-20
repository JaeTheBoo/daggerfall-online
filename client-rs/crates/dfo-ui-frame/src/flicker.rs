//! The red pulse over the screen at low health (`src/ui/hud/hudFlicker.js`, DFU's HUDFlickerController): a fast
//! flicker that times out after seven reversals while Injured, and a slow one under it while Wounded. Each frame
//! answers the colour the host lays over the world; `rolls` is the random draw (the JS's `Math.random`).

pub const INJURED_THRESHOLD: f64 = 0.4;
pub const WOUNDED_THRESHOLD: f64 = 0.2;
const MIN_CHANCE: f64 = -0.01;
const CHANCE_STEP: f64 = 0.008;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    None,
    Down,
    Up,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlickerKind {
    Fast,
    Slow,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HudFlicker {
    pub kind: FlickerKind,
    pub alpha: f64,
    pub red: f64,
    pub timed_out: bool,
    chance: f64,
    speed: f64,
    lower: f64,
    upper: f64,
    reversals: i32,
    threshold: i32,
    dir: Dir,
}

impl HudFlicker {
    pub fn new(kind: FlickerKind) -> Self {
        let mut f = HudFlicker {
            kind,
            alpha: 0.0,
            red: 0.0,
            timed_out: false,
            chance: 0.0,
            speed: 0.0,
            lower: 0.0,
            upper: 0.0,
            reversals: 0,
            threshold: 0,
            dir: Dir::Up,
        };
        f.init();
        f
    }

    pub fn init(&mut self) {
        self.timed_out = false;
        let (speed, lower, upper, red, threshold) = match self.kind {
            FlickerKind::Fast => (7.0, 0.0, 0.4, 0.3984, 7),
            FlickerKind::Slow => (0.2, 0.1, 0.4, 0.0, -1),
        };
        (self.speed, self.lower, self.upper, self.red, self.threshold) = (speed, lower, upper, red, threshold);
        self.alpha = lower;
        self.reversals = 0;
        self.dir = Dir::Up;
    }

    fn reverse(&mut self) {
        self.dir = match self.dir {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::None => Dir::None,
        };
        if self.reversals != -1 {
            self.reversals += 1;
        }
    }

    fn check_reverse(&mut self, dt: f64, rolls: &mut dyn FnMut() -> f64) {
        if (self.dir == Dir::Up && self.alpha >= self.upper) || (self.dir == Dir::Down && self.alpha <= self.lower) {
            self.reverse();
        } else if self.alpha >= self.lower && self.alpha <= self.upper && self.dir != Dir::None {
            self.chance += CHANCE_STEP * dt;
            if rolls() < self.chance {
                self.chance = MIN_CHANCE;
                self.reverse();
            }
        }
    }

    fn set_alpha(&mut self, dt: f64) {
        let out = self.reversals >= self.threshold && self.threshold != -1;
        if out || self.dir == Dir::None {
            self.alpha = 0.0;
        } else if self.dir == Dir::Down {
            self.alpha -= self.speed * dt;
        } else {
            self.alpha += self.speed * dt;
        }
        self.alpha = self.alpha.max(0.0).min(self.upper);
    }

    pub fn cycle(&mut self, dt: f64, rolls: &mut dyn FnMut() -> f64) {
        if self.timed_out {
            self.alpha = 0.0;
            return;
        }
        if self.reversals >= self.threshold && self.threshold != -1 {
            self.timed_out = true;
        }
        self.check_reverse(dt, rolls);
        self.set_alpha(dt);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Dead,
    Wounded,
    Injured,
    Normal,
}

/// `playerCondition`.
pub fn player_condition(health: f64, max_health: f64) -> Condition {
    if health <= 0.0 {
        return Condition::Dead;
    }
    let pct = if max_health > 0.0 { health / max_health } else { 0.0 };
    if pct < WOUNDED_THRESHOLD {
        Condition::Wounded
    } else if pct < INJURED_THRESHOLD {
        Condition::Injured
    } else {
        Condition::Normal
    }
}

/// One frame's reading of the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlickerFrame {
    pub health: f64,
    pub max_health: f64,
    pub health_lost: f64,
    pub dt: f64,
    pub enabled: bool,
    pub fade_in_progress: bool,
    pub parent_alpha: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HudFlickerController {
    pub fast: HudFlicker,
    pub slow: HudFlicker,
    pub back_color: [f64; 4],
}

impl Default for HudFlickerController {
    fn default() -> Self {
        HudFlickerController {
            fast: HudFlicker::new(FlickerKind::Fast),
            slow: HudFlicker::new(FlickerKind::Slow),
            back_color: [0.0; 4],
        }
    }
}

impl HudFlickerController {
    /// `nextCycle`: the colour over the screen this frame, `None` while off, fading, under a dark parent or dead.
    pub fn next_cycle(&mut self, f: FlickerFrame, rolls: &mut dyn FnMut() -> f64) -> Option<[f64; 4]> {
        if !f.enabled || f.fade_in_progress || f.parent_alpha > 0.9 {
            return None;
        }
        let condition = player_condition(f.health, f.max_health);
        if f.health_lost > 0.0 && self.fast.timed_out {
            self.fast.init();
        }
        if -f.health_lost > 0.0 && condition != Condition::Wounded {
            self.slow.timed_out = true;
        }
        let back = match condition {
            Condition::Injured => {
                self.fast.cycle(f.dt, rolls);
                [self.fast.red, 0.0, 0.0, self.fast.alpha]
            }
            Condition::Wounded => {
                self.fast.cycle(f.dt, rolls);
                self.slow.timed_out = !self.fast.timed_out;
                self.slow.cycle(f.dt, rolls);
                if self.fast.timed_out {
                    [self.slow.red, 0.0, 0.0, self.slow.alpha]
                } else {
                    [self.fast.red, 0.0, 0.0, self.fast.alpha]
                }
            }
            _ => [0.0; 4],
        };
        if condition == Condition::Dead {
            return None;
        }
        self.back_color = back;
        Some(self.back_color)
    }
}
