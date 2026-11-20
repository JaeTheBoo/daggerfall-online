//! The motor's render eye (motor.js `eye`, eyeAt, feetAt, bodyFeetAt, _eyeLevel, _downEye, _smoothEyeFeet) and the
//! body's drawn yaw (_stepBodyYaw, bodyYawFor).
//!
//! The camera reads the feet lerped across the last physics step, their height low-passed so a stair is climbed by
//! the eye over a few frames. `EyeBody` is what these read of the motor; the full JS motor has stances (mount, sink,
//! knockdown, the climb's facing) the server's port does not, so they are fields here and `PlayerMotor::eye_body`
//! fills them at rest. `EyeView` is the state the reads and the per-frame hook keep.

use crate::jsmath::{atan2, cos, exp, max, min, sin};
use crate::motor::{
    HeightAction, PlayerMotor, CAPSULE_RADIUS, CROUCH_EYE_HEIGHT, EYE_HEIGHT, FIXED_DT,
    HEIGHT_TIMER_FAST, ODOMETER_MAX_SPEED, STEP_OFFSET,
};

/// The eye's height when mounted.
pub const RIDE_EYE_HEIGHT: f64 = 2.51;
pub const SWIM_HEIGHT: f64 = 0.30;
pub const SWIM_HORSE_DISPLACEMENT: f64 = 0.30;
pub const SWIM_EYE_HEIGHT: f64 = CAPSULE_RADIUS + SWIM_HEIGHT / 2.0;
pub const SWIM_RIDE_EYE_HEIGHT: f64 =
    CAPSULE_RADIUS + (SWIM_HEIGHT + SWIM_HORSE_DISPLACEMENT) / 2.0;
/// The eye's low-pass time constant over a step.
pub const STEP_SMOOTH_TAU: f64 = 0.06;
/// The body's turn to the climb's facing and back.
pub const BODY_TURN_TAU: f64 = 0.08;
/// The longest span one step covers at x1 before a span reads as a placement.
pub const SNAP_SPAN: f64 = 2.0;

/// The height actions the eye lerps across.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EyeAction {
    Crouch,
    Stand,
    Mount,
    Dismount,
    Sink,
    Unsink,
}

/// What the eye reads of the motor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeBody {
    pub pos: [f32; 3],
    pub prev_pos: [f32; 3],
    /// The step clock's fraction after the last update.
    pub alpha: f64,
    /// The length of the step the span covers (None: never stepped, read as FIXED_DT).
    pub span_step: Option<f64>,
    pub height_action: Option<EyeAction>,
    pub height_timer: f64,
    pub height_timer_max: f64,
    /// The sink/unsink rest eyes latched at the action's start.
    pub cam_from: f64,
    pub cam_to: f64,
    pub sunk: bool,
    pub riding: bool,
    pub crouching: bool,
    pub standing_height_adjustment: f64,
    /// A knockdown: seconds left, its length, the eye's drop.
    pub down_left: f64,
    pub down_for: f64,
    pub down_drop: f64,
    pub jumping: bool,
    pub falling: bool,
    /// A parkour move in flight or a hold on the wall: the eye follows the raw feet.
    pub held: bool,
    /// climbFacing: the yaw the body turns to on the climb, None off it.
    pub climb_facing: Option<f64>,
}

impl Default for EyeBody {
    fn default() -> Self {
        EyeBody {
            pos: [0.0; 3],
            prev_pos: [0.0; 3],
            alpha: 1.0,
            span_step: None,
            height_action: None,
            height_timer: 0.0,
            height_timer_max: HEIGHT_TIMER_FAST,
            cam_from: EYE_HEIGHT,
            cam_to: EYE_HEIGHT,
            sunk: false,
            riding: false,
            crouching: false,
            standing_height_adjustment: 0.0,
            down_left: 0.0,
            down_for: 0.0,
            down_drop: 0.0,
            jumping: false,
            falling: false,
            held: false,
            climb_facing: None,
        }
    }
}

/// _eyeLevel: the eye above the feet across the height actions.
pub fn eye_level(b: &EyeBody) -> f64 {
    let t = min(b.height_timer / b.height_timer_max, 1.0);
    match b.height_action {
        Some(EyeAction::Sink) | Some(EyeAction::Unsink) => b.cam_from + (b.cam_to - b.cam_from) * t,
        _ if b.sunk => {
            if b.riding {
                SWIM_RIDE_EYE_HEIGHT
            } else {
                SWIM_EYE_HEIGHT
            }
        }
        Some(EyeAction::Mount) => EYE_HEIGHT + (RIDE_EYE_HEIGHT - EYE_HEIGHT) * t,
        Some(EyeAction::Dismount) => RIDE_EYE_HEIGHT + (EYE_HEIGHT - RIDE_EYE_HEIGHT) * t,
        _ if b.riding => RIDE_EYE_HEIGHT,
        Some(EyeAction::Crouch) => EYE_HEIGHT + (CROUCH_EYE_HEIGHT - EYE_HEIGHT) * t,
        Some(EyeAction::Stand) if !b.crouching => {
            CROUCH_EYE_HEIGHT + (EYE_HEIGHT - CROUCH_EYE_HEIGHT) * t
        }
        _ if b.crouching => CROUCH_EYE_HEIGHT,
        _ => EYE_HEIGHT + b.standing_height_adjustment / 2.0,
    }
}

/// _downEye: a knockdown's drop, down over its first 0.15 s and up over its last 0.3 s.
pub fn down_eye(b: &EyeBody) -> f64 {
    if !(b.down_left > 0.0) {
        return 0.0;
    }
    let into = b.down_for - b.down_left;
    b.down_drop * min(min(1.0, into / 0.15), b.down_left / 0.3)
}

/// _snapSpan2: the squared span past which the feet were placed, not stepped.
pub fn snap_span2(span_step: Option<f64>) -> f64 {
    let s = max(
        SNAP_SPAN,
        ODOMETER_MAX_SPEED * span_step.unwrap_or(FIXED_DT),
    );
    s * s
}

/// The span lerp's parts: (dx, dy, dz, placed).
fn span(b: &EyeBody) -> ([f64; 3], bool) {
    let p = b.pos.map(|v| v as f64);
    let q = b.prev_pos.map(|v| v as f64);
    let (dx, dy, dz) = (p[0] - q[0], p[1] - q[1], p[2] - q[2]);
    (
        [dx, dy, dz],
        dx * dx + dy * dy + dz * dz > snap_span2(b.span_step),
    )
}

/// The render eye's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeView {
    /// The low-passed interpolated feet height; None until primed.
    pub eye_feet_y: Option<f64>,
    /// The harness's off switch for the low-pass.
    pub eye_smoothing: bool,
    /// The body's own yaw while it is not the view's.
    pub body_yaw: Option<f64>,
    /// Off the wall, the body's decaying offset from the view.
    pub body_yaw_off: Option<f64>,
    /// The head bob's eye offset, world space.
    pub bob_offset: [f64; 3],
    /// Where the body is drawn instead of its capsule (a wagon's seat).
    pub draw_feet: Option<[f64; 3]>,
    /// The way the body is drawn facing instead (a wagon's bench).
    pub draw_yaw: Option<f64>,
}

impl Default for EyeView {
    fn default() -> Self {
        EyeView {
            eye_feet_y: None,
            eye_smoothing: true,
            body_yaw: None,
            body_yaw_off: None,
            bob_offset: [0.0; 3],
            draw_feet: None,
            draw_yaw: None,
        }
    }
}

impl EyeView {
    /// motor.js `eye`: the simulation's eye, bobbed.
    pub fn eye(&self, b: &EyeBody) -> [f64; 3] {
        let o = &self.bob_offset;
        [
            b.pos[0] as f64 + o[0],
            b.pos[1] as f64 + eye_level(b) + o[1],
            b.pos[2] as f64 + o[2],
        ]
    }

    /// eyeAt: the render eye at `alpha` across the last step (pass `b.alpha` for the frame's own). A placement
    /// answers `eye` and primes the low-pass afresh.
    pub fn eye_at(&mut self, b: &EyeBody, alpha: f64) -> [f64; 3] {
        let ([dx, dy, dz], placed) = span(b);
        if placed {
            self.eye_feet_y = None;
            return self.eye(b);
        }
        let q = b.prev_pos.map(|v| v as f64);
        let a = max(0.0, min(1.0, alpha));
        let o = &self.bob_offset;
        let feet_y = match self.eye_feet_y {
            Some(y) if alpha == b.alpha => y,
            _ => q[1] + dy * a,
        };
        [
            q[0] + dx * a + o[0],
            feet_y + eye_level(b) + o[1] - down_eye(b),
            q[2] + dz * a + o[2],
        ]
    }

    /// feetAt: eyeAt's positional half, without the eye level or the bob.
    pub fn feet_at(&mut self, b: &EyeBody, alpha: f64) -> [f64; 3] {
        let ([dx, dy, dz], placed) = span(b);
        if placed {
            self.eye_feet_y = None;
            return b.pos.map(|v| v as f64);
        }
        let q = b.prev_pos.map(|v| v as f64);
        let a = max(0.0, min(1.0, alpha));
        let feet_y = match self.eye_feet_y {
            Some(y) if alpha == b.alpha => y,
            _ => q[1] + dy * a,
        };
        [q[0] + dx * a, feet_y, q[2] + dz * a]
    }

    /// bodyFeetAt: the span lerp alone, where the body is drawn.
    pub fn body_feet_at(&self, b: &EyeBody, alpha: f64) -> [f64; 3] {
        if let Some(f) = self.draw_feet {
            return f;
        }
        let ([dx, dy, dz], placed) = span(b);
        if placed {
            return b.pos.map(|v| v as f64);
        }
        let q = b.prev_pos.map(|v| v as f64);
        let a = max(0.0, min(1.0, alpha));
        [q[0] + dx * a, q[1] + dy * a, q[2] + dz * a]
    }

    /// _smoothEyeFeet: once per render frame, the interpolated feet height low-passed over STEP_SMOOTH_TAU and kept
    /// within STEP_OFFSET of it; a jump, a fall or a hold follows the raw height.
    pub fn smooth_eye_feet(&mut self, b: &EyeBody, frame_dt: f64) {
        let raw = b.prev_pos[1] as f64 + (b.pos[1] as f64 - b.prev_pos[1] as f64) * b.alpha;
        let prior = match self.eye_feet_y {
            Some(y) if self.eye_smoothing && !b.jumping && !b.falling && !b.held => y,
            _ => {
                self.eye_feet_y = Some(raw);
                return;
            }
        };
        let k = 1.0 - exp(-frame_dt / STEP_SMOOTH_TAU);
        let mut y = prior + (raw - prior) * k;
        if y - raw > STEP_OFFSET {
            y = raw + STEP_OFFSET;
        } else if raw - y > STEP_OFFSET {
            y = raw - STEP_OFFSET;
        }
        self.eye_feet_y = Some(y);
    }

    /// _stepBodyYaw: the body eased toward the climb's facing, and handed back to the view after by a decaying
    /// offset.
    pub fn step_body_yaw(&mut self, dt: f64, view_yaw: f64, face: Option<f64>) {
        if face.is_none() && self.body_yaw.is_none() && self.body_yaw_off.is_none() {
            return;
        }
        let k = 1.0 - exp(-max(0.0, dt) / BODY_TURN_TAU);
        let wrap = |a: f64| atan2(sin(a), cos(a));
        if let Some(face) = face {
            let from = self
                .body_yaw
                .unwrap_or_else(|| view_yaw + self.body_yaw_off.unwrap_or(0.0));
            self.body_yaw = Some(from + wrap(face - from) * k);
            self.body_yaw_off = None;
            return;
        }
        if let Some(by) = self.body_yaw.take() {
            self.body_yaw_off = Some(wrap(by - view_yaw));
        }
        // the offset is always set by here: the early return took the case with neither
        let off = self.body_yaw_off.unwrap_or(0.0) * (1.0 - k);
        self.body_yaw_off = if off.abs() < 1e-3 { None } else { Some(off) };
    }

    /// bodyYawFor: the yaw the body is drawn at for a view at `view_yaw`.
    pub fn body_yaw_for(&self, view_yaw: f64) -> f64 {
        self.draw_yaw
            .or(self.body_yaw)
            .unwrap_or(match self.body_yaw_off {
                None => view_yaw,
                Some(off) => view_yaw + off,
            })
    }
}

impl PlayerMotor {
    /// The eye's view of this motor: its stance, ride, sink, knockdown and the climb or parkour hold.
    pub fn eye_body(&self) -> EyeBody {
        EyeBody {
            pos: self.pos,
            prev_pos: self.prev_pos,
            alpha: self.alpha,
            span_step: self.span_step,
            height_action: self.height_action.map(|h| match h {
                HeightAction::Crouch => EyeAction::Crouch,
                HeightAction::Stand => EyeAction::Stand,
                HeightAction::Sink => EyeAction::Sink,
                HeightAction::Unsink => EyeAction::Unsink,
                HeightAction::Mount => EyeAction::Mount,
                HeightAction::Dismount => EyeAction::Dismount,
            }),
            cam_from: self.client.cam_from,
            cam_to: self.client.cam_to,
            sunk: self.client.sunk,
            down_left: self.client.down_left,
            down_for: self.client.down_for,
            down_drop: self.client.down_drop,
            riding: self.riding(),
            climb_facing: self.climb_facing(),
            held: self.pk.mv.is_some() || self.pk.wall.is_some(),
            height_timer: self.height_timer,
            height_timer_max: self.height_timer_max,
            crouching: self.crouching,
            standing_height_adjustment: self.standing_height_adjustment,
            jumping: self.jumping,
            falling: self.falling,
        }
    }

    /// eyeAt at the frame's own alpha.
    pub fn eye_at(&mut self) -> [f64; 3] {
        let b = self.eye_body();
        self.view.eye_at(&b, b.alpha)
    }

    /// feetAt at the frame's own alpha.
    pub fn feet_at(&mut self) -> [f64; 3] {
        let b = self.eye_body();
        self.view.feet_at(&b, b.alpha)
    }

    /// bodyFeetAt at the frame's own alpha.
    pub fn body_feet_at(&self) -> [f64; 3] {
        let b = self.eye_body();
        self.view.body_feet_at(&b, b.alpha)
    }

    /// bodyYawFor.
    pub fn body_yaw_for(&self, view_yaw: f64) -> f64 {
        self.view.body_yaw_for(view_yaw)
    }

    /// The end of motor.js update: the eye's low-pass and the body's yaw, once per render frame.
    pub(crate) fn after_update_view(&mut self, frame_dt: f64, yaw: f64) {
        let b = self.eye_body();
        self.view.smooth_eye_feet(&b, frame_dt);
        self.view.step_body_yaw(frame_dt, yaw, b.climb_facing);
    }
}
