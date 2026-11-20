//! `src/player/moveAxes.js`: DFU's InputManager movement axes - with MovementAcceleration the keys push each axis
//! toward +/-1 at 9.8/s and friction decays an axis no key holds; without it the axis is the held difference. A
//! stick's throw replaces its axis's keys. Riding's limits clamp the answer.

use crate::shared::jsmath;

/// `MOVE_ACCELERATION_CONST`.
pub const MOVE_ACCELERATION_CONST: f64 = 9.8;

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    jsmath::min(jsmath::max(v, lo), hi)
}

/// What is held this frame. `analog` is the stick (x strafe right +, y forward +).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub forwards: bool,
    pub backwards: bool,
    pub left: bool,
    pub right: bool,
    pub autorun: bool,
    pub analog: Option<[f64; 2]>,
}

/// The riding limits (`setAxisLimitsProvider`'s answer); a None field reads 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisLimits {
    pub neg_vertical: Option<f64>,
    pub neg_horizontal: Option<f64>,
    pub pos_horizontal: Option<f64>,
}

/// The motor's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    pub forward: f64,
    pub strafe: f64,
}

/// `MoveAxes`: the two axes kept between frames.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoveAxes {
    pub horizontal: f64,
    pub vertical: f64,
}

impl MoveAxes {
    fn limited(&self, limits: Option<AxisLimits>) -> Axes {
        let a = Axes { forward: self.vertical, strafe: self.horizontal };
        let Some(l) = limits else { return a };
        Axes {
            forward: clamp(a.forward, -l.neg_vertical.unwrap_or(1.0), 1.0),
            strafe: clamp(a.strafe, -l.neg_horizontal.unwrap_or(1.0), l.pos_horizontal.unwrap_or(1.0)),
        }
    }

    /// `update(dt, held, { acceleration })` under `limits`.
    pub fn update(&mut self, dt: f64, held: &Held, acceleration: bool, limits: Option<AxisLimits>) -> Axes {
        let num = |v: f64| if v.is_nan() { 0.0 } else { v };
        let (ax, ay) = held.analog.map_or((0.0, 0.0), |a| (clamp(num(a[0]), -1.0, 1.0), clamp(num(a[1]), -1.0, 1.0)));
        let b = |x: bool| if x { 1.0 } else { 0.0 };
        if !acceleration {
            self.horizontal = if ax != 0.0 { ax } else { b(held.right) - b(held.left) };
            self.vertical = if ay != 0.0 {
                ay
            } else if held.forwards || held.backwards {
                b(held.forwards) - b(held.backwards)
            } else if held.autorun {
                1.0
            } else {
                0.0
            };
            return self.limited(limits);
        }
        let (mut pos_h, mut neg_h, mut pos_v, mut neg_v) = (false, false, false, false);
        let force = |axis: f64, scale: f64| clamp(axis + MOVE_ACCELERATION_CONST * scale * dt, -1.0, 1.0);
        let toward = |axis: f64, target: f64| {
            axis + clamp(target - axis, -MOVE_ACCELERATION_CONST * dt, MOVE_ACCELERATION_CONST * dt)
        };
        if held.autorun {
            self.vertical = force(self.vertical, 1.0);
            pos_v = true;
        }
        if ax != 0.0 {
            self.horizontal = toward(self.horizontal, ax);
            if ax > 0.0 {
                pos_h = true;
            } else {
                neg_h = true;
            }
        } else {
            if held.right {
                self.horizontal = force(self.horizontal, 1.0);
                pos_h = true;
            }
            if held.left {
                self.horizontal = force(self.horizontal, -1.0);
                neg_h = true;
            }
        }
        if ay != 0.0 {
            self.vertical = toward(self.vertical, ay);
            if ay > 0.0 {
                pos_v = true;
            } else {
                neg_v = true;
            }
        } else {
            if held.forwards {
                self.vertical = force(self.vertical, 1.0);
                pos_v = true;
            }
            if held.backwards {
                self.vertical = force(self.vertical, -1.0);
                neg_v = true;
            }
        }
        let step = MOVE_ACCELERATION_CONST * dt;
        if !pos_v && self.vertical > 0.0 {
            self.vertical = clamp(self.vertical - step, 0.0, self.vertical);
        }
        if !neg_v && self.vertical < 0.0 {
            self.vertical = clamp(self.vertical + step, self.vertical, 0.0);
        }
        if !pos_h && self.horizontal > 0.0 {
            self.horizontal = clamp(self.horizontal - step, 0.0, self.horizontal);
        }
        if !neg_h && self.horizontal < 0.0 {
            self.horizontal = clamp(self.horizontal + step, self.horizontal, 0.0);
        }
        self.limited(limits)
    }
}
