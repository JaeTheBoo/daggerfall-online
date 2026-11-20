//! The HUD's hurt flicker (`src/ui/hud/hudFlicker.js`, DFU's HUDFlickerController): the player's condition from their
//! health, and the red wash's alpha state machine. Its reversals roll; the roll is a look, never an outcome, so the
//! host hands in any [0, 1) source.

pub const INJURED_THRESHOLD: f64 = 0.4;
pub const WOUNDED_THRESHOLD: f64 = 0.2;
const MIN_CHANCE: f64 = -0.01;
const CHANCE_STEP: f64 = 0.008;

/// `playerCondition(health, maxHealth)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Dead,
    Wounded,
    Injured,
    Normal,
}

impl Condition {
    /// The JS's word for it.
    pub fn word(self) -> &'static str {
        match self {
            Condition::Dead => "Dead",
            Condition::Wounded => "Wounded",
            Condition::Injured => "Injured",
            Condition::Normal => "Normal",
        }
    }
}

/// `playerCondition(health, maxHealth)`: dead at none, wounded under a fifth, injured under two fifths.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dir {
    None,
    Decreasing,
    Increasing,
}

/// `HudFlicker`: one wash, fast (a hit's) or slow (the wounded pulse).
#[derive(Clone, Debug, PartialEq)]
pub struct HudFlicker {
    fast: bool,
    chance_reverse_state: f64,
    pub is_timed_out: bool,
    alpha_speed: f64,
    alpha_lower: f64,
    alpha_upper: f64,
    pub red_value: f64,
    pub alpha_value: f64,
    reversal_count: f64,
    reversal_count_threshold: f64,
    dir: Dir,
}

impl HudFlicker {
    /// `new HudFlicker(kind)`: `fast` for 'fast', else the slow one.
    pub fn new(fast: bool) -> HudFlicker {
        let mut f = HudFlicker {
            fast,
            chance_reverse_state: 0.0,
            is_timed_out: false,
            alpha_speed: 0.0,
            alpha_lower: 0.0,
            alpha_upper: 0.0,
            red_value: 0.0,
            alpha_value: 0.0,
            reversal_count: 0.0,
            reversal_count_threshold: 0.0,
            dir: Dir::Increasing,
        };
        f.init();
        f
    }

    /// `init()`: back to the start (the chance to reverse is kept).
    pub fn init(&mut self) {
        self.is_timed_out = false;
        if self.fast {
            (self.alpha_speed, self.alpha_lower, self.alpha_upper, self.red_value) = (7.0, 0.0, 0.4, 0.3984);
            self.reversal_count_threshold = 7.0;
        } else {
            (self.alpha_speed, self.alpha_lower, self.alpha_upper, self.red_value) = (0.2, 0.1, 0.4, 0.0);
            self.reversal_count_threshold = -1.0;
        }
        self.alpha_value = self.alpha_lower;
        self.reversal_count = 0.0;
        self.dir = Dir::Increasing;
    }

    fn reverse(&mut self) {
        self.dir = match self.dir {
            Dir::Increasing => Dir::Decreasing,
            Dir::Decreasing => Dir::Increasing,
            Dir::None => Dir::None,
        };
        if self.reversal_count != -1.0 {
            self.reversal_count += 1.0;
        }
    }

    fn randomly_reverse(&mut self, dt: f64, rolls: &mut dyn FnMut() -> f64) {
        if self.dir == Dir::None {
            return;
        }
        self.chance_reverse_state += CHANCE_STEP * dt;
        if rolls() < self.chance_reverse_state {
            self.chance_reverse_state = MIN_CHANCE;
            self.reverse();
        }
    }

    fn check_reverse(&mut self, dt: f64, rolls: &mut dyn FnMut() -> f64) {
        if (self.dir == Dir::Increasing && self.alpha_value >= self.alpha_upper)
            || (self.dir == Dir::Decreasing && self.alpha_value <= self.alpha_lower)
        {
            self.reverse();
        } else if self.alpha_value >= self.alpha_lower && self.alpha_value <= self.alpha_upper {
            self.randomly_reverse(dt, rolls);
        }
    }

    fn timed_out_now(&self) -> bool {
        self.reversal_count >= self.reversal_count_threshold && self.reversal_count_threshold != -1.0
    }

    fn set_alpha(&mut self, dt: f64, over: Option<f64>) {
        if let Some(v) = over {
            self.alpha_value = v;
            return;
        }
        if self.timed_out_now() || self.dir == Dir::None {
            self.alpha_value = 0.0;
        } else if self.dir == Dir::Decreasing {
            self.alpha_value -= self.alpha_speed * dt;
        } else {
            self.alpha_value += self.alpha_speed * dt;
        }
        self.alpha_value = self.alpha_value.max(0.0).min(self.alpha_upper);
    }

    /// `cycle(dt, rolls)`: one frame.
    pub fn cycle(&mut self, dt: f64, rolls: &mut dyn FnMut() -> f64) {
        if !self.is_timed_out {
            if self.timed_out_now() {
                self.is_timed_out = true;
            }
            self.check_reverse(dt, rolls);
            self.set_alpha(dt, None);
        } else {
            self.set_alpha(dt, Some(0.0));
        }
    }
}

/// One frame's reading for `HudFlickerController.nextCycle`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlickerFrame {
    pub health: f64,
    pub max_health: f64,
    pub health_lost: f64,
    pub dt: f64,
    pub enabled: bool,
    pub fade_in_progress: bool,
    pub parent_alpha: f64,
}

/// `HudFlickerController`: the two washes and the colour last drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct HudFlickerController {
    pub fast: HudFlicker,
    pub slow: HudFlicker,
    pub back_color: [f64; 4],
}

impl Default for HudFlickerController {
    fn default() -> Self {
        HudFlickerController { fast: HudFlicker::new(true), slow: HudFlicker::new(false), back_color: [0.0; 4] }
    }
}

impl HudFlickerController {
    /// `nextCycle(...)`: the wash's colour this frame, None when it draws none (off, fading, dead).
    pub fn next_cycle(&mut self, f: FlickerFrame, rolls: &mut dyn FnMut() -> f64) -> Option<[f64; 4]> {
        if !f.enabled || f.fade_in_progress || f.parent_alpha > 0.9 {
            return None;
        }
        let condition = player_condition(f.health, f.max_health);
        if f.health_lost > 0.0 && self.fast.is_timed_out {
            self.fast.init();
        }
        if -f.health_lost > 0.0 && condition != Condition::Wounded {
            self.slow.is_timed_out = true;
        }
        let back = match condition {
            Condition::Injured => {
                self.fast.cycle(f.dt, rolls);
                [self.fast.red_value, 0.0, 0.0, self.fast.alpha_value]
            }
            Condition::Wounded => {
                self.fast.cycle(f.dt, rolls);
                self.slow.is_timed_out = !self.fast.is_timed_out;
                self.slow.cycle(f.dt, rolls);
                if self.fast.is_timed_out {
                    [self.slow.red_value, 0.0, 0.0, self.slow.alpha_value]
                } else {
                    [self.fast.red_value, 0.0, 0.0, self.fast.alpha_value]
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
