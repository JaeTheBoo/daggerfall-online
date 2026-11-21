//! One rider's flight on the tamed dragon (`src/systems/dragon/dragonFlight.js`): jump held takes it up, the ground
//! lands it, and a winded dragon glides down.

pub const TAKEOFF_HOLD_S: f64 = 0.4;
pub const DRAGON_FLY_SPEED: f64 = 25.0;
pub const LEVITATE_PACE: f64 = 4.0;
pub const DRAGON_LAND_AFTER_S: f64 = 0.6;
pub const DRAGON_GLIDE_SINK: f64 = 0.35;

/// What the motor says a step.
#[derive(Clone, Copy, Debug, Default)]
pub struct FlightInput {
    pub mounted: bool,
    /// None: not said (outdoors).
    pub outdoors: Option<bool>,
    pub jump: bool,
    pub grounded: bool,
    pub winded: bool,
}

/// `createDragonFlight`'s state.
#[derive(Clone, Debug, Default)]
pub struct DragonFlight {
    aloft: bool,
    held: f64,
    air: f64,
    winded: bool,
}

impl DragonFlight {
    pub fn new() -> Self {
        Self::default()
    }
    /// `land`: down; answers whether it was aloft.
    pub fn land(&mut self) -> bool {
        let was = self.aloft;
        self.aloft = false;
        self.held = 0.0;
        self.air = 0.0;
        was
    }
    /// `step`: one step of the motor - "took-off", "landed" or None.
    pub fn step(&mut self, dt: f64, s: FlightInput) -> Option<&'static str> {
        self.winded = s.winded;
        if !s.mounted || s.outdoors == Some(false) {
            return self.land().then_some("landed");
        }
        if self.aloft {
            self.air += dt;
            if s.grounded && self.air >= DRAGON_LAND_AFTER_S {
                self.land();
                return Some("landed");
            }
            return None;
        }
        self.held = if s.jump { self.held + dt } else { 0.0 };
        if self.held < TAKEOFF_HOLD_S || self.winded {
            return None;
        }
        self.aloft = true;
        self.held = 0.0;
        self.air = 0.0;
        Some("took-off")
    }
    /// `lift`: into the air whatever the jump and the breath; false if aloft.
    pub fn lift(&mut self) -> bool {
        if self.aloft {
            return false;
        }
        self.aloft = true;
        self.held = 0.0;
        self.air = 0.0;
        true
    }
    pub fn aloft(&self) -> bool {
        self.aloft
    }
    /// `flyMult`: the levitating pace times this while aloft.
    pub fn fly_mult(&self) -> f64 {
        if self.aloft {
            DRAGON_FLY_SPEED / LEVITATE_PACE
        } else {
            1.0
        }
    }
    /// `sink`: the glide down aloft, none unless winded.
    pub fn sink(&self) -> f64 {
        if self.aloft && self.winded {
            DRAGON_GLIDE_SINK
        } else {
            0.0
        }
    }
}
