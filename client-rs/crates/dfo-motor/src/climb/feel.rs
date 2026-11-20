//! The camera on the climb: `src/player/climb/climbFeel.js` `ClimbFeel`, the law (the view matrix it is applied to is
//! the renderer's).

use super::{sign, wrap, ClimbEvent, ClimbFrame, EventType, MoveKind};
use crate::jsmath::{atan2, exp, hypot, hypot3, max, min, sin, sqrt};
use std::f64::consts::PI;

const K_EYE: f64 = 140.0;
const K_ANGLE: f64 = 110.0;
const K_FOV: f64 = 60.0;
const DIP_BASE: f64 = 0.6;
const DIP_PER_SPEED: f64 = 0.16;
const DIP_MAX: f64 = 2.2;
const CATCH_PITCH_DEG: f64 = 4.0;
const SWAY_ROLL_DEG: f64 = 0.45;
const SWAY_Y: f64 = 0.006;
pub(crate) const SWAY_HZ: f64 = 0.16;
const TREMBLE_DEG: f64 = 0.7;
const TREMBLE_Y: f64 = 0.004;
const TREMBLE_HZ: f64 = 9.0;
/// A hand's reach along the lip (src/player/parkour.js PARKOUR_HAND_SPAN).
pub(crate) const SHIMMY_SPAN: f64 = 0.25;
const SHIMMY_ROLL_DEG: f64 = 1.6;
const SHIMMY_BOB: f64 = 0.012;
/// A hand's reach up the wall.
pub(crate) const REACH: f64 = 0.45;
const CLIMB_ROLL_DEG: f64 = 1.8;
const CLIMB_BOB: f64 = 0.02;
const MANTLE_LOOK_UP_DEG: f64 = 6.0;
const MANTLE_CREST_DEG: f64 = 9.0;
const VAULT_DIP_DEG: f64 = 7.0;
const LOWER_LOOK_DOWN_DEG: f64 = 14.0;
const LEAP_ROLL_DEG: f64 = 6.0;
const LEAP_UP_DEG: f64 = 7.0;
const WALLRUN_UP_DEG: f64 = 12.0;
const CORNER_ROLL_DEG: f64 = 3.0;
const LAUNCH_FOV: f64 = 7.0;
const VAULT_FOV: f64 = 3.0;
const WALLRUN_FOV: f64 = 4.0;
const TURN_TAU: f64 = 0.12;
const EJECT_TURN_S: f64 = 0.3;
/// src/player/parkour.js PARKOUR_GRIP_LOW: the grip this low is failing.
pub(crate) const GRIP_LOW: f64 = 0.25;

const DEG: f64 = PI / 180.0;

pub(crate) fn clamp01(t: f64) -> f64 {
    min(1.0, max(0.0, t))
}

/// src/player/climb/climbFeel.js bump: a sine bump over [a, b] of t.
pub fn bump(t: f64, a: f64, b: f64) -> f64 {
    if t <= a || t >= b {
        0.0
    } else {
        sin((PI * (t - a)) / (b - a))
    }
}

/// src/player/climb/climbFeel.js spring: one exact step of a critically damped spring toward `target`.
pub fn spring(x: f64, v: f64, target: f64, k: f64, dt: f64) -> (f64, f64) {
    let w = sqrt(k);
    let y = x - target;
    let e = exp(-w * dt);
    let c = v + w * y;
    (target + (y + c * dt) * e, (v - w * c * dt) * e)
}

/// src/player/climb/climbFeel.js tremble: three incommensurate sines, -1..1.
// the JS writes 6.283, not TAU
#[allow(clippy::approx_constant)]
pub fn tremble(t: f64) -> f64 {
    sin(t * 6.283) * 0.5 + sin(t * 15.71 + 1.3) * 0.3 + sin(t * 27.3 + 2.1) * 0.2
}

/// The move in flight as its event told the feel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FeelMove {
    pub kind: MoveKind,
    pub dur: f64,
    pub rise: f64,
    pub turn: f64,
    pub side: f64,
    pub speed: f64,
}

/// The frame's camera effects.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FeelOut {
    pub pitch: f64,
    pub roll: f64,
    pub eye: [f64; 3],
    pub fov: f64,
    pub yaw: f64,
}

/// src/player/climb/climbFeel.js ClimbFeel.
#[derive(Clone, Debug)]
pub struct ClimbFeel {
    pub t: f64,
    pub eye_y: f64,
    pub eye_v: f64,
    pub pitch_s: f64,
    pub pitch_v: f64,
    pub roll_s: f64,
    pub roll_v: f64,
    pub fov_s: f64,
    pub fov_v: f64,
    pub turn_left: f64,
    pub turn_tau: f64,
    pub climb_phase: f64,
    pub shimmy_phase: f64,
    pub shimmy_side: f64,
    pub bob_s: f64,
    pub bob_v: f64,
    pub prev: Option<[f64; 3]>,
    pub mv: Option<FeelMove>,
    pub out: FeelOut,
}

impl Default for ClimbFeel {
    fn default() -> Self {
        Self::new()
    }
}

impl ClimbFeel {
    pub fn new() -> Self {
        ClimbFeel {
            t: 0.0,
            eye_y: 0.0,
            eye_v: 0.0,
            pitch_s: 0.0,
            pitch_v: 0.0,
            roll_s: 0.0,
            roll_v: 0.0,
            fov_s: 0.0,
            fov_v: 0.0,
            turn_left: 0.0,
            turn_tau: TURN_TAU,
            climb_phase: 0.0,
            shimmy_phase: 0.0,
            shimmy_side: 0.0,
            bob_s: 0.0,
            bob_v: 0.0,
            prev: None,
            mv: None,
            out: FeelOut::default(),
        }
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// One render frame; `yaw` the view's heading. Answers the frame's effects.
    pub fn update(&mut self, dt: f64, m: &ClimbFrame, yaw: f64) -> FeelOut {
        let dt = min(max(dt, 0.0), 0.25);
        self.t += dt;
        self.out.yaw = 0.0;
        for e in m.events {
            self.event(e, yaw);
        }
        let live = m.mv;
        if live.is_none() {
            self.mv = None;
        }
        let mv = match (self.mv, live) {
            (Some(f), Some(l)) => Some((f, l.t)),
            _ => None,
        };
        let p = m.track;
        let (mut dx, mut dy, mut dz) = (0.0, 0.0, 0.0);
        if let Some(prev) = self.prev {
            if m.on_wall || mv.is_some() {
                dx = p[0] - prev[0];
                dy = p[1] - prev[1];
                dz = p[2] - prev[2];
            }
        }
        self.prev = Some(p);
        if hypot3(dx, dy, dz) > 1.0 {
            (dx, dy, dz) = (0.0, 0.0, 0.0);
        }
        let (mut pitch_t, mut roll_t, mut bob, mut fov_t) = (0.0, 0.0, 0.0, 0.0);
        if let Some((mv, t)) = mv {
            match mv.kind {
                MoveKind::Mantle => {
                    pitch_t =
                        MANTLE_LOOK_UP_DEG * DEG * bump(t, 0.0, 0.5) - MANTLE_CREST_DEG * DEG * bump(t, 0.35, 1.0);
                }
                MoveKind::Vault => {
                    pitch_t = -VAULT_DIP_DEG * DEG * bump(t, 0.15, 0.95);
                    fov_t = VAULT_FOV * bump(t, 0.0, 1.0);
                }
                MoveKind::Lower => {
                    pitch_t = -LOWER_LOOK_DOWN_DEG * DEG * bump(t, 0.0, 0.75);
                }
                MoveKind::Leap => {
                    roll_t = LEAP_ROLL_DEG * DEG * mv.side * bump(t, 0.0, 1.0);
                    pitch_t = (if mv.rise > 0.3 { LEAP_UP_DEG } else { 0.0 }) * DEG * bump(t, 0.0, 0.8);
                }
                MoveKind::Wallrun => {
                    pitch_t = WALLRUN_UP_DEG * DEG * bump(t, 0.0, 1.2);
                    fov_t = WALLRUN_FOV * bump(t, 0.0, 1.0);
                }
                MoveKind::Corner => {
                    // `mv.turn || 0`: a NaN turns nothing
                    let turn = if mv.turn.is_nan() { 0.0 } else { mv.turn };
                    roll_t = CORNER_ROLL_DEG * DEG * sign(turn) * bump(t, 0.0, 1.0);
                }
                _ => {}
            }
        } else if m.on_wall {
            if m.hanging {
                let along = along_of(m, dx, dz);
                if along.abs() > 1e-5 {
                    self.shimmy_phase += along.abs() / SHIMMY_SPAN;
                    self.shimmy_side = sign(along);
                    let s = sin(PI * self.shimmy_phase).abs();
                    roll_t = SHIMMY_ROLL_DEG * DEG * self.shimmy_side * s;
                    bob = SHIMMY_BOB * s;
                } else {
                    roll_t = SWAY_ROLL_DEG * DEG * sin(2.0 * PI * SWAY_HZ * self.t);
                    bob = SWAY_Y * sin(2.0 * PI * SWAY_HZ * 1.37 * self.t);
                }
            } else {
                let travel = hypot3(dx, dy, dz);
                if travel > 1e-5 {
                    self.climb_phase += travel / REACH;
                }
                let ph = self.climb_phase;
                roll_t = CLIMB_ROLL_DEG * DEG * sin(PI * ph);
                bob = CLIMB_BOB * sin(2.0 * PI * ph);
            }
        }
        let mut shake = 0.0;
        if m.on_wall && m.grip.is_finite() {
            let k = clamp01((GRIP_LOW - m.grip) / GRIP_LOW);
            if k > 0.0 {
                shake = TREMBLE_DEG * DEG * k * tremble(self.t * TREMBLE_HZ);
                bob += TREMBLE_Y * k * tremble(self.t * TREMBLE_HZ * 1.3 + 7.0);
            }
        }
        (self.eye_y, self.eye_v) = spring(self.eye_y, self.eye_v, 0.0, K_EYE, dt);
        (self.pitch_s, self.pitch_v) = spring(self.pitch_s, self.pitch_v, pitch_t, K_ANGLE, dt);
        (self.roll_s, self.roll_v) = spring(self.roll_s, self.roll_v, roll_t, K_ANGLE, dt);
        (self.fov_s, self.fov_v) = spring(self.fov_s, self.fov_v, fov_t, K_FOV, dt);
        if self.turn_left != 0.0 && !self.turn_left.is_nan() {
            let step = if self.turn_left.abs() < 1e-4 {
                self.turn_left
            } else {
                self.turn_left * (1.0 - exp(-dt / self.turn_tau))
            };
            self.out.yaw = step;
            self.turn_left -= step;
        }
        self.out.pitch = self.pitch_s;
        self.out.roll = self.roll_s + shake;
        (self.bob_s, self.bob_v) = spring(self.bob_s, self.bob_v, bob, K_EYE, dt);
        self.out.eye = [0.0, self.eye_y + self.bob_s, 0.0];
        self.out.fov = self.fov_s;
        self.out
    }

    fn event(&mut self, e: &ClimbEvent, yaw: f64) {
        match e.ty {
            EventType::Move => {
                let Some(kind) = e.kind else { return };
                let way = e.way.unwrap_or([0.0, 0.0]);
                let n = e.normal;
                let side = n.map_or(0.0, |n| sign(-n[2] * way[0] + n[0] * way[1]));
                let dur = e.dur.unwrap_or(f64::NAN);
                self.mv = Some(FeelMove {
                    kind,
                    dur,
                    rise: e.rise.unwrap_or(0.0),
                    turn: e.turn.unwrap_or(0.0),
                    side,
                    speed: if kind == MoveKind::Leap {
                        if dur > 0.0 {
                            hypot(&[e.rise.unwrap_or(0.0), way[0], way[1]]) / dur
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    },
                });
                if kind == MoveKind::Catch || kind == MoveKind::Reach {
                    self.dip(e.speed.unwrap_or(0.0));
                }
                if kind == MoveKind::Lower {
                    if let Some(n) = n {
                        self.turn_to(atan2(-n[0], -n[2]), yaw, max(0.05, dur / 5.0));
                    }
                }
                if kind == MoveKind::Corner {
                    if let Some(turn) = e.turn.filter(|t| *t != 0.0 && !t.is_nan()) {
                        self.turn_left += turn;
                        self.turn_tau = max(0.04, dur / 5.0);
                    }
                }
                if kind == MoveKind::Leap || kind == MoveKind::Wallrun {
                    self.fov_v += LAUNCH_FOV * 6.0;
                }
                if kind == MoveKind::Vault {
                    self.fov_v += VAULT_FOV * 6.0;
                }
            }
            EventType::Launch => {
                self.fov_v += LAUNCH_FOV * 8.0;
                if let Some(d) = e.dir {
                    self.turn_to(atan2(d[0], d[2]), yaw, EJECT_TURN_S / 3.0);
                }
            }
            EventType::Hold => {
                self.climb_phase = 0.0;
                self.shimmy_phase = 0.0;
                if let Some(mv) = self.mv.filter(|m| m.kind == MoveKind::Leap) {
                    self.dip(mv.speed);
                }
            }
            _ => {}
        }
    }

    fn dip(&mut self, speed: f64) {
        let v = min(DIP_MAX, DIP_BASE + DIP_PER_SPEED * speed);
        self.eye_v -= v;
        self.pitch_v -= CATCH_PITCH_DEG * DEG * 8.0 * (v / DIP_MAX);
    }

    fn turn_to(&mut self, target: f64, yaw: f64, tau: f64) {
        self.turn_left += wrap(target - (yaw + self.turn_left));
        self.turn_tau = tau;
    }
}

/// The motion along the held wall, positive to its right facing it.
fn along_of(m: &ClimbFrame, dx: f64, dz: f64) -> f64 {
    m.wall_normal.map_or(0.0, |n| -n[2] * dx + n[0] * dz)
}
