//! headBobber.js: DFU's HeadBobber. The eye sways and rises as the body walks, dips on a landing, and the look
//! nods; the nod is a per-frame offset on the look, taken back off before the next is put on.

use super::{Look, DEG};
use crate::jsmath::{cos, max, min, sin};
use std::f64::consts::PI;

/// footsteps.js WALK_STEP_INTERVAL.
pub const WALK_STEP_INTERVAL: f64 = 2.5;
/// bobSpeed = WalkStepInterval / 2.
pub const BOB_SPEED: f64 = WALK_STEP_INTERVAL / 2.0;
pub const END_TIMER_MAX: f64 = 0.5;
pub const BOUNCE_MAX: f64 = 0.17;
pub const BOUNCE_TIMER_MAX: f64 = 0.1;

/// GetBobbingStyle's answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BobStyle {
    Crouching,
    Walking,
    Running,
    Horse,
    Swimming,
}

impl BobStyle {
    /// SetParamsForBobbingStyle: [bobX, bobY, nodX, nodY].
    pub fn params(self) -> [f64; 4] {
        match self {
            BobStyle::Crouching => [0.08, 0.07, 0.5, 0.2],
            BobStyle::Walking => [0.045, 0.062, 0.25, 0.1],
            BobStyle::Running => [0.09, 0.11, 0.6, 0.15],
            BobStyle::Horse => [0.03, 0.115, 0.2, 0.1],
            BobStyle::Swimming => [0.0, 0.0, 0.0, 0.0],
        }
    }
}

/// GetBobbingStyle, in its priority order.
pub fn bobbing_style(swimming: bool, running: bool, crouching: bool, riding: bool) -> BobStyle {
    if swimming {
        BobStyle::Swimming
    } else if running {
        BobStyle::Running
    } else if crouching {
        BobStyle::Crouching
    } else if riding {
        BobStyle::Horse
    } else {
        BobStyle::Walking
    }
}

/// Mathf.Lerp clamps t to [0, 1].
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * min(max(t, 0.0), 1.0)
}

/// One frame's state for the bobber. `enabled` is the Controls/HeadBobbing setting the JS reads itself.
#[derive(Clone, Copy, Debug)]
pub struct BobFrame {
    pub enabled: bool,
    pub health: f64,
    pub paused: bool,
    pub climbing: bool,
    pub grounded: bool,
    pub swimming: bool,
    pub running: bool,
    pub crouching: bool,
    pub riding: bool,
    pub levitating: bool,
    pub velocity: f64,
    pub moving: bool,
}

impl Default for BobFrame {
    /// The JS defaults, with the setting at its shipped True.
    fn default() -> Self {
        BobFrame {
            enabled: true,
            health: 1.0,
            paused: false,
            climbing: false,
            grounded: true,
            swimming: false,
            running: false,
            crouching: false,
            riding: false,
            levitating: false,
            velocity: 0.0,
            moving: false,
        }
    }
}

/// HeadBobber.
#[derive(Clone, Debug)]
pub struct HeadBobber {
    pub timer: f64,
    pub begin_transition_timer: f64,
    pub end_transition_timer: f64,
    pub is_stopping: bool,
    pub ready_to_bounce: bool,
    pub bounce_timer_down: f64,
    pub bounce_timer_up: f64,
    /// The eye's local offset from rest: [right, up], metres.
    pub offset: [f64; 2],
    /// Last frame's nod [pitchDownDeg, yawDeg], taken back first.
    pub nod: [f64; 2],
    pub style: BobStyle,
}

impl Default for HeadBobber {
    fn default() -> Self {
        HeadBobber {
            timer: PI / 2.0,
            begin_transition_timer: 0.0,
            end_transition_timer: 0.0,
            is_stopping: false,
            ready_to_bounce: false,
            bounce_timer_down: 0.0,
            bounce_timer_up: 0.0,
            offset: [0.0, 0.0],
            nod: [0.0, 0.0],
            style: BobStyle::Walking,
        }
    }
}

/// What one update answers: the eye offset, and the timer the hands' stride reads (`out.bobTimer`; None with the
/// setting off).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BobOut {
    pub offset: [f64; 2],
    pub bob_timer: Option<f64>,
}

impl HeadBobber {
    /// One Update: takes last frame's nod off `cam`, puts this frame's on, and answers the eye offset.
    pub fn update(&mut self, dt: f64, cam: &mut Look, f: &BobFrame) -> BobOut {
        cam.pitch += self.nod[0] * DEG;
        cam.yaw -= self.nod[1] * DEG;
        self.nod = [0.0, 0.0];
        let mut bob_timer = if f.enabled { Some(self.timer) } else { None };
        if !f.enabled || f.health < 1.0 || f.paused || f.climbing || !f.grounded {
            return BobOut {
                offset: self.offset,
                bob_timer,
            };
        }
        self.style = bobbing_style(f.swimming, f.running, f.crouching, f.riding);
        let [bob_x, bob_y, nod_x, nod_y] = self.style.params();
        let (mut pos_x, mut pos_y) = (0.0, 0.0);
        let (mut rot_x, mut rot_y) = (0.0, 0.0);
        let time_increment = f.velocity * BOB_SPEED * dt;
        let plot_path = |t: f64| [cos(t) * bob_x, (sin(t) * bob_y).abs()];
        let plot_rotation = |t: f64| [(sin(t) * nod_x).abs(), -sin(t) * nod_y];
        if f.moving {
            if self.end_transition_timer > 0.0 {
                self.end_transition_timer = 0.0;
                self.timer = PI;
            }
            self.timer += time_increment;
            self.begin_transition_timer += time_increment;
            [pos_x, pos_y] = plot_path(self.timer);
            [rot_x, rot_y] = plot_rotation(self.timer);
            if self.begin_transition_timer <= PI {
                let t = (self.timer % PI) / PI;
                pos_x = lerp(0.0, pos_x, t);
                pos_y = lerp(0.0, pos_y, t);
            }
            self.is_stopping = true;
            self.end_transition_timer = 0.0;
        } else if self.is_stopping && self.end_transition_timer <= END_TIMER_MAX {
            if self.timer > 0.0 {
                self.timer = max(self.timer - time_increment, 0.0);
            }
            self.begin_transition_timer = 0.0;
            self.end_transition_timer += dt;
            let t = self.end_transition_timer / END_TIMER_MAX;
            pos_x = lerp(self.offset[0], 0.0, t);
            pos_y = lerp(self.offset[1], 0.0, t);
            [rot_x, rot_y] = plot_rotation(self.timer);
        } else if self.is_stopping {
            self.end_transition_timer = 0.0;
            self.timer = PI;
            self.is_stopping = false;
        }
        if self.timer > PI * 2.0 {
            self.timer = 0.0;
        }
        bob_timer = Some(self.timer);
        pos_y = self.simple_bouncing(dt, pos_y, f);
        self.offset = [pos_x, pos_y];
        self.nod = [rot_x, rot_y];
        cam.pitch -= rot_x * DEG;
        cam.yaw += rot_y * DEG;
        BobOut {
            offset: self.offset,
            bob_timer,
        }
    }

    /// ApplySimpleBouncing: the landing's dip and rise, on the y alone.
    fn simple_bouncing(&mut self, dt: f64, pos_y: f64, f: &BobFrame) -> f64 {
        if f.climbing || f.levitating {
            return pos_y;
        }
        let (up_speed, down_speed) = if f.swimming { (0.4, 0.1) } else { (1.0, 1.0) };
        if (!f.grounded || f.swimming) && !self.ready_to_bounce {
            self.ready_to_bounce = true;
            self.bounce_timer_up = 0.0;
            self.bounce_timer_down = 0.0;
        } else if self.ready_to_bounce && (f.grounded || f.swimming) {
            if self.bounce_timer_down < BOUNCE_TIMER_MAX {
                self.bounce_timer_down += dt * down_speed;
                let t = self.bounce_timer_down / BOUNCE_TIMER_MAX;
                return lerp(0.0, -BOUNCE_MAX, t);
            } else if self.bounce_timer_up < BOUNCE_TIMER_MAX {
                self.bounce_timer_up += dt * up_speed;
                let t = self.bounce_timer_up / BOUNCE_TIMER_MAX;
                return lerp(-BOUNCE_MAX, 0.0, t);
            } else {
                self.ready_to_bounce = false;
            }
        }
        pos_y
    }
}
