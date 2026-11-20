//! The body on the wall: `src/player/climb/climbPose.js` `ClimbPose` and `climbRigInput` - where each hand and foot
//! goes, in the world, and how the body leans, swings and fits under its hands. The skeleton's solve is the renderer's.

use super::feel::{bump, clamp01, GRIP_LOW, REACH, SHIMMY_SPAN, SWAY_HZ};
use super::{sign, ClimbFrame, ClimbMove, HoldMode, MoveKind};
use crate::jsmath::{cos, exp, floor, hypot2, hypot3, max, min, sin};
use std::f64::consts::PI;

type V3 = [f64; 3];

/// parkour.js PARKOUR_BODY_RADIUS, PARKOUR_UP_GAP (= PARKOUR_HANG_GAP), PARKOUR_LIP_FOLLOW.
const BODY_RADIUS: f64 = 0.35;
const UP_GAP: f64 = 0.04;
const LIP_FOLLOW: f64 = 0.15;

const FACE_BACK: f64 = BODY_RADIUS + UP_GAP;
const IN_TAU: f64 = 0.05;
const OUT_TAU: f64 = 0.12;
const LIMB_TAU: f64 = 0.06;
const HANDS_APART: f64 = 0.42;
const WRIST_OVER: f64 = 0.025;
const WRIST_OUT: f64 = 0.035;
const FINGER_DIP: f64 = 0.18;
const LIP_CURL: f64 = 0.35;
const FACE_CURL: f64 = 0.75;
const SHRUG_HANG: f64 = 0.4;
const SHRUG_CLIMB: f64 = 0.25;
const SHIMMY_REACH: f64 = 0.8;
const SHIMMY_FOOT_REACH: f64 = 0.6;
const HAND_LIFT: f64 = 0.06;
const HAND_AWAY: f64 = 0.05;
const HANG_IN: f64 = 0.07;
const HANG_FIT_DOWN: f64 = 0.16;
const FLOOR_CLEAR: f64 = 0.02;
const HANG_FIT_UP: f64 = 0.06;
const HANG_LEAN: f64 = 0.06;
const HANG_LEG: f64 = 0.96;
const HANG_FOOT_UP: f64 = 0.14;
const HANG_FOOT_OFF: f64 = 0.11;
const FEET_APART: f64 = 0.24;
const SWAY_PITCH: f64 = 0.025;
const SWAY_ROLL: f64 = 0.02;
const SWING_BASE: f64 = 0.05;
const SWING_PER_SPEED: f64 = 0.035;
const SWING_MAX: f64 = 0.32;
const SWING_HZ: f64 = 0.9;
const SWING_DAMP: f64 = 2.4;
const CLIMB_DUTY: f64 = 0.62;
const CLIMB_HAND_UP: f64 = 1.88;
const CLIMB_HAND_APART: f64 = 0.46;
const CLIMB_FOOT_UP: f64 = 0.34;
const CLIMB_FOOT_APART: f64 = 0.28;
const CLIMB_FOOT_OFF: f64 = 0.1;
const CLIMB_IN: f64 = 0.13;
const CLIMB_LEAN: f64 = 0.1;
const SETTLE_S: f64 = 0.18;
const MANTLE_PRESS_IN: f64 = 0.07;
const MANTLE_KNEE_IN: f64 = 0.22;
const MANTLE_LEAN: f64 = 0.5;
const VAULT_TUCK: f64 = 0.12;
const LEAP_REACH_FIT: f64 = 0.12;
const FLIGHT_REACH: f64 = 0.55;
const FLIGHT_RISE: f64 = 0.45;
const WALLRUN_STEP: f64 = 0.45;
const LOWER_SQUAT: f64 = 0.35;
const TREMBLE: f64 = 0.012;
const TREMBLE_HZ: f64 = 9.0;
const SCRABBLE: f64 = 0.09;
const SCRABBLE_HZ: f64 = 1.7;

const UP: V3 = [0.0, 1.0, 0.0];

fn smooth(t: f64) -> f64 {
    let u = clamp01(t);
    u * u * (3.0 - 2.0 * u)
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn norm(a: V3) -> V3 {
    let l = hypot3(a[0], a[1], a[2]);
    if l > 1e-12 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0, 0.0, 0.0]
    }
}
fn ease(v: f64, target: f64, tau: f64, dt: f64) -> f64 {
    if tau > 0.0 {
        v + (target - v) * (1.0 - exp(-dt / tau))
    } else {
        target
    }
}
/// `s === 'R' ? 1 : -1`.
fn lat_of(right: bool) -> f64 {
    if right {
        1.0
    } else {
        -1.0
    }
}

/// climbPose.js wallFrame: the wall's frame from its normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallFrame {
    pub n: V3,
    pub into: V3,
    pub right: V3,
}

pub fn wall_frame(normal: V3) -> WallFrame {
    let n = norm([normal[0], 0.0, normal[2]]);
    WallFrame {
        n,
        into: [-n[0], 0.0, -n[2]],
        right: [-n[2], 0.0, n[0]],
    }
}

/// A gait's answer: the stone held, the next, how far through the reach, and the cycle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    pub anchor: f64,
    pub next: f64,
    pub swing: f64,
    pub cycle: f64,
}

/// climbPose.js gait.
pub fn gait(travel: f64, stride: f64, phase: f64, duty: f64) -> Gait {
    let u = travel / stride - phase;
    let k = floor(u);
    let f = u - k;
    let centre = (k + duty / 2.0 + phase) * stride;
    if f < duty {
        return Gait {
            anchor: centre,
            next: centre,
            swing: 0.0,
            cycle: k,
        };
    }
    Gait {
        anchor: centre,
        next: centre + stride,
        swing: (f - duty) / (1.0 - duty),
        cycle: k,
    }
}

/// climbPose.js shimmyGait.
pub fn shimmy_gait(travel: f64, stride: f64, centre: f64, width: f64) -> Gait {
    let v = (travel - (centre - width / 2.0)) / stride;
    let j = floor(v);
    let f = (v - j) * stride;
    if f < width {
        return Gait {
            anchor: j * stride,
            next: (j + 1.0) * stride,
            swing: f / width,
            cycle: j,
        };
    }
    Gait {
        anchor: (j + 1.0) * stride,
        next: (j + 1.0) * stride,
        swing: 0.0,
        cycle: j,
    }
}

/// A limb's slot in the frame's answer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limb {
    pub at: Option<V3>,
    pub fingers: Option<V3>,
    pub palm: Option<V3>,
    pub toe: Option<V3>,
    pub w: f64,
    pub pole: Option<V3>,
    pub curl: f64,
    pub shrug: f64,
    pub hang: f64,
    pub release_at_reach: bool,
}

/// The frame's pose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PoseOut {
    pub w: f64,
    pub offset: V3,
    pub fit_up: f64,
    pub fit_down: f64,
    pub swing_pitch: f64,
    pub swing_roll: f64,
    pub lean_pitch: f64,
    pub lean_roll: f64,
    /// Left, right.
    pub hands: [Limb; 2],
    pub feet: [Limb; 2],
    pub look_at: Option<V3>,
    pub look_w: f64,
    pub frame: Option<WallFrame>,
}

/// A limb's reach finishing when the body stops mid-reach.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Settle {
    pub v: f64,
    pub prev: f64,
    pub cycle: Option<f64>,
}

/// The pose's mode last frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseMode {
    Hang,
    Climb,
    Move,
    Flight,
}

/// The hands' points and the wall held when a move began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveStart {
    pub l: Option<V3>,
    pub r: Option<V3>,
    pub normal: Option<V3>,
}

/// climbPose.js climbRigInput's answer: the climb's snapshot for one body.
#[derive(Clone, Debug)]
pub struct RigInput<'a> {
    pub feet: V3,
    pub yaw: f64,
    pub track: Option<V3>,
    pub floor_gap: f64,
    pub mode: Option<HoldMode>,
    pub classic: bool,
    pub normal: Option<V3>,
    pub lip_y: Option<f64>,
    pub mv: Option<&'a ClimbMove>,
    pub grip: f64,
    /// A leap's flight: its way and the body's vertical speed.
    pub flight: Option<(V3, f64)>,
}

/// climbPose.js climbRigInput: the own body's climb this frame, or None off the wall, out of a move and a flight.
pub fn climb_rig_input<'a>(m: &ClimbFrame<'a>, view_yaw: f64) -> Option<RigInput<'a>> {
    let mv = m.mv;
    let on_wall = m.on_wall;
    let classic = !on_wall && mv.is_none() && m.classic;
    let flight = if !on_wall && mv.is_none() {
        m.flight_dir.map(|d| (d, m.vel_y))
    } else {
        None
    };
    if !on_wall && mv.is_none() && !classic && flight.is_none() {
        return None;
    }
    let yaw = m.body_yaw_for(view_yaw);
    let normal = m.wall_normal.or(if classic {
        Some([-sin(yaw), 0.0, -cos(yaw)])
    } else {
        None
    });
    Some(RigInput {
        feet: m.feet,
        yaw,
        track: Some(m.track),
        floor_gap: m.floor_gap,
        mode: if on_wall {
            Some(if m.hanging {
                HoldMode::Hang
            } else {
                HoldMode::Climb
            })
        } else if classic {
            Some(HoldMode::Climb)
        } else {
            None
        },
        classic,
        normal,
        lip_y: if on_wall { m.lip_y } else { None },
        mv,
        grip: if m.grip.is_finite() { m.grip } else { 1.0 },
        flight,
    })
}

/// climbPose.js ClimbPose.
#[derive(Clone, Debug)]
pub struct ClimbPose {
    pub t: f64,
    pub w: f64,
    pub prev_feet: Option<V3>,
    pub travel: f64,
    pub travel_dir: [f64; 2],
    pub still: f64,
    pub swing_amp: f64,
    pub swing_t: f64,
    /// The move in flight as first seen, its clock kept current.
    pub move_ref: Option<ClimbMove>,
    pub move_start: Option<MoveStart>,
    pub last_normal: Option<V3>,
    /// L, R, FL, FR.
    pub settle: [Settle; 4],
    pub hang_lip: Option<f64>,
    pub prev_mode: Option<PoseMode>,
    /// The limbs' eased targets: L, R, FL, FR.
    pub cur: [Option<V3>; 4],
    pub out: PoseOut,
}

impl Default for ClimbPose {
    fn default() -> Self {
        Self::new()
    }
}

/// `c.feet` swapped for another body point (`{ ...c, feet }`): only the feet differ.
#[derive(Clone, Copy)]
struct At {
    feet: V3,
}

impl ClimbPose {
    pub fn new() -> Self {
        ClimbPose {
            t: 0.0,
            w: 0.0,
            prev_feet: None,
            travel: 0.0,
            travel_dir: [0.0, 1.0],
            still: 0.0,
            swing_amp: 0.0,
            swing_t: 0.0,
            move_ref: None,
            move_start: None,
            last_normal: None,
            settle: [Settle::default(); 4],
            hang_lip: None,
            prev_mode: None,
            cur: [None; 4],
            out: PoseOut::default(),
        }
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// One frame of the climb's snapshot (None off the wall). Answers the pose.
    pub fn update(&mut self, dt: f64, c: Option<&RigInput>) -> &PoseOut {
        let dt = if dt.is_nan() { 0.0 } else { dt };
        let dt = min(max(dt, 0.0), 0.1);
        self.t += dt;
        let on = c.is_some_and(|c| c.mode.is_some() || c.mv.is_some() || c.flight.is_some());
        self.w = ease(
            self.w,
            if on { 1.0 } else { 0.0 },
            if on { IN_TAU } else { OUT_TAU },
            dt,
        );
        if self.w < 1e-3 && !on {
            self.reset();
            return &self.out;
        }
        self.out.w = self.w;
        let c = match c {
            Some(c) if on => c,
            _ => {
                if self
                    .move_ref
                    .as_ref()
                    .is_some_and(|m| m.kind == MoveKind::Vault && m.t >= 1.0)
                {
                    self.out.hands[0].w = 0.0;
                    self.out.hands[1].w = 0.0;
                }
                return &self.out;
            }
        };
        let feet = c.track.unwrap_or(c.feet);
        let mut d = [0.0, 0.0, 0.0];
        if let Some(pf) = self.prev_feet {
            d = sub(feet, pf);
        }
        if hypot3(d[0], d[1], d[2]) > 1.0 {
            d = [0.0, 0.0, 0.0];
        }
        self.prev_feet = Some(feet);
        let out = &mut self.out;
        out.hands = [Limb::default(); 2];
        out.feet = [Limb::default(); 2];
        out.offset = [0.0, 0.0, 0.0];
        (out.fit_up, out.fit_down) = (0.0, 0.0);
        (out.swing_pitch, out.swing_roll) = (0.0, 0.0);
        (out.lean_pitch, out.lean_roll) = (0.0, 0.0);
        (out.look_at, out.look_w) = (None, 0.0);
        self.swing_t += dt;
        let ring = self.swing_amp
            * exp(-SWING_DAMP * self.swing_t)
            * cos(2.0 * PI * SWING_HZ * self.swing_t);
        let mode = if c.mv.is_some() {
            Some(PoseMode::Move)
        } else {
            match c.mode {
                Some(HoldMode::Hang) => Some(PoseMode::Hang),
                Some(HoldMode::Climb) => Some(PoseMode::Climb),
                None if c.flight.is_some() => Some(PoseMode::Flight),
                None => None,
            }
        };
        if let Some(m) = c.mv {
            self.do_move(c, m, d);
        } else if c.mode == Some(HoldMode::Hang) {
            self.hang(dt, c, d);
        } else if c.mode == Some(HoldMode::Climb) {
            self.climb(dt, c, d);
        } else if c.flight.is_some() {
            self.flight(c);
        }
        if c.mode == Some(HoldMode::Hang) || c.mv.is_some_and(|m| m.hang.is_some()) {
            self.out.swing_pitch += ring;
        }
        let fail = if c.mode.is_some() && c.grip.is_finite() {
            clamp01((GRIP_LOW - c.grip) / GRIP_LOW)
        } else {
            0.0
        };
        if fail > 0.0 {
            self.failing(fail);
        }
        self.ease_limbs(dt);
        if c.mv.is_none() {
            self.move_ref = None;
            self.move_start = None;
        }
        if let Some(f) = self.out.frame {
            self.last_normal = Some(f.n);
        }
        self.prev_mode = mode;
        &self.out
    }

    // ---- the hang and the shimmy ----

    fn lip_point(at: At, fr: &WallFrame, lip_y: f64, along: f64) -> V3 {
        let back = FACE_BACK;
        [
            at.feet[0] + fr.into[0] * back + fr.right[0] * along,
            lip_y,
            at.feet[2] + fr.into[2] * back + fr.right[2] * along,
        ]
    }

    fn hand_on_lip(
        h: &mut Limb,
        at: At,
        fr: &WallFrame,
        lip_y: f64,
        along: f64,
        right: bool,
        lift: f64,
    ) {
        let p = Self::lip_point(at, fr, lip_y, along);
        h.at = Some(add(
            p,
            add(
                scale(UP, WRIST_OVER + lift * HAND_LIFT),
                scale(fr.n, WRIST_OUT + lift * HAND_AWAY),
            ),
        ));
        h.fingers = Some(norm(add(fr.into, scale(UP, -FINGER_DIP))));
        h.palm = Some([0.0, -1.0, 0.0]);
        h.curl = LIP_CURL * (1.0 - lift);
        h.shrug = SHRUG_HANG;
        h.w = 1.0;
        let lat = lat_of(right);
        h.pole = Some(norm(add(
            add(scale(fr.right, 0.75 * lat), scale(fr.n, 0.45)),
            scale(UP, -0.25),
        )));
    }

    fn hang(&mut self, dt: f64, c: &RigInput, d: V3) {
        let fr = wall_frame(c.normal.unwrap_or([0.0; 3]));
        self.out.frame = Some(fr);
        let mut along = d[0] * fr.right[0] + d[2] * fr.right[2];
        // `c.lipY - this.hangLip`: a null reads as 0
        let lip = c.lip_y.unwrap_or(0.0);
        if self.prev_mode != Some(PoseMode::Hang)
            || !((lip - self.hang_lip.unwrap_or(0.0)).abs() <= LIP_FOLLOW)
        {
            self.travel = 0.0;
            along = 0.0;
            self.settle = [Settle::default(); 4];
        }
        self.hang_lip = c.lip_y;
        self.travel += along;
        let moving = along.abs() > 1e-5;
        self.still = if moving { 0.0 } else { self.still + dt };
        let span = SHIMMY_SPAN;
        let stride = 2.0 * span;
        let half = HANDS_APART / 2.0;
        let at = At { feet: c.feet };
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let g = shimmy_gait(
                self.travel,
                stride,
                if right { span / 2.0 } else { 1.5 * span },
                SHIMMY_REACH * span,
            );
            let sw = self.settled(i, g, moving, dt);
            let a = lerp(g.anchor, g.next, smooth(sw)) - self.travel;
            Self::hand_on_lip(
                &mut self.out.hands[i],
                at,
                &fr,
                lip,
                a + lat * half,
                right,
                bump(sw, 0.0, 1.0),
            );
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let g = shimmy_gait(
                self.travel,
                stride,
                if right { 0.65 * span } else { 1.65 * span },
                SHIMMY_FOOT_REACH * span,
            );
            let sw = self.settled(2 + i, g, moving, dt);
            let a = lerp(g.anchor, g.next, smooth(sw)) - self.travel + (lat * FEET_APART) / 2.0;
            Self::foot_on_face(
                &mut self.out.feet[i],
                at,
                &fr,
                a,
                c.feet[1] + HANG_FOOT_UP + 0.05 * bump(sw, 0.0, 1.0),
                HANG_FOOT_OFF + 0.06 * bump(sw, 0.0, 1.0),
                lat,
            );
            self.out.feet[i].hang = HANG_LEG - 0.06 * bump(sw, 0.0, 1.0);
        }
        let out = &mut self.out;
        out.offset = scale(fr.into, HANG_IN);
        out.fit_up = HANG_FIT_UP;
        out.fit_down = fit_down(c, HANG_FIT_DOWN);
        out.lean_pitch = HANG_LEAN;
        if !moving {
            out.swing_pitch += SWAY_PITCH * sin(2.0 * PI * SWAY_HZ * 1.37 * self.t);
            out.swing_roll += SWAY_ROLL * sin(2.0 * PI * SWAY_HZ * self.t);
        } else {
            out.swing_roll += 0.04 * sign(along) * sin((PI * self.travel) / SHIMMY_SPAN).abs();
        }
        out.look_at = Some(Self::lip_point(at, &fr, lip, 0.0));
        out.look_w = 0.6;
    }

    fn settled(&mut self, key: usize, g: Gait, moving: bool, dt: f64) -> f64 {
        let st = &mut self.settle[key];
        let sw = g.swing;
        if sw <= 0.0 {
            st.v = 0.0;
            st.cycle = None;
            return 0.0;
        }
        if st.cycle != Some(g.cycle) {
            st.cycle = Some(g.cycle);
            st.v = sw;
            st.prev = sw;
        }
        if !moving {
            st.v = if st.v >= 0.5 {
                min(1.0, st.v + dt / SETTLE_S)
            } else {
                max(0.0, st.v - dt / SETTLE_S)
            };
        } else if sw >= st.prev {
            st.v = if st.prev < 1.0 {
                st.v + ((1.0 - st.v) * (sw - st.prev)) / (1.0 - st.prev)
            } else {
                sw
            };
        } else {
            st.v = if st.prev > 0.0 {
                (st.v * sw) / st.prev
            } else {
                sw
            };
        }
        st.prev = sw;
        st.v
    }

    fn foot_on_face(f: &mut Limb, at: At, fr: &WallFrame, along: f64, y: f64, off: f64, lat: f64) {
        let back = FACE_BACK;
        f.at = Some([
            at.feet[0] + fr.into[0] * back + fr.right[0] * along + fr.n[0] * off,
            y,
            at.feet[2] + fr.into[2] * back + fr.right[2] * along + fr.n[2] * off,
        ]);
        f.toe = Some(norm(add(fr.into, scale(UP, -0.45))));
        f.pole = Some(norm(add(
            add(scale(fr.into, 0.9), scale(fr.right, 0.3 * lat)),
            scale(UP, 0.1),
        )));
        f.hang = 0.0;
        f.w = 1.0;
    }

    // ---- the free climb ----

    fn climb(&mut self, dt: f64, c: &RigInput, d: V3) {
        let fr = wall_frame(c.normal.unwrap_or([0.0; 3]));
        self.out.frame = Some(fr);
        let a = d[0] * fr.right[0] + d[2] * fr.right[2];
        let u = d[1];
        let step = hypot2(a, u);
        if step > 1e-5 {
            self.travel += step;
            self.travel_dir = [a / step, u / step];
        }
        let moving = step > 1e-5;
        self.still = if moving { 0.0 } else { self.still + dt };
        let stride = 2.0 * REACH;
        let [ta, tu] = self.travel_dir;
        let back = FACE_BACK;
        let on_face = |along_r: f64, y: f64, off: f64| -> V3 {
            [
                c.feet[0] + fr.into[0] * back + fr.right[0] * along_r + fr.n[0] * off,
                y,
                c.feet[2] + fr.into[2] * back + fr.right[2] * along_r + fr.n[2] * off,
            ]
        };
        let place = |me: &mut Self, key: usize, phase: f64, rest_a: f64, rest_y: f64| {
            let g = gait(me.travel, stride, phase, CLIMB_DUTY);
            let sw = me.settled(key, g, moving, dt);
            let from = g.anchor - me.travel;
            let to = g.next - me.travel;
            let k = smooth(sw);
            let rel = lerp(from, to, k);
            (
                rest_a + ta * rel,
                c.feet[1] + rest_y + tu * rel,
                bump(sw, 0.0, 1.0),
            )
        };
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let (along, y, lift) = place(
                self,
                i,
                if right { 0.0 } else { 0.5 },
                (lat * CLIMB_HAND_APART) / 2.0,
                CLIMB_HAND_UP,
            );
            let h = &mut self.out.hands[i];
            h.at = Some(on_face(along, y, 0.05 + HAND_AWAY * 1.6 * lift));
            h.fingers = Some(norm(add(UP, scale(fr.into, 0.35))));
            h.palm = Some(fr.into);
            h.curl = FACE_CURL * (1.0 - 0.7 * lift);
            h.shrug = SHRUG_CLIMB;
            h.w = 1.0;
            h.pole = Some(norm(add(
                add(scale(fr.right, 0.6 * lat), scale(UP, -0.65)),
                scale(fr.n, 0.3),
            )));
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let (along, y, lift) = place(
                self,
                2 + i,
                if right { 0.75 } else { 0.25 },
                (lat * CLIMB_FOOT_APART) / 2.0,
                CLIMB_FOOT_UP,
            );
            let f = &mut self.out.feet[i];
            Self::foot_on_face(
                f,
                At { feet: c.feet },
                &fr,
                along,
                y + 0.06 * lift,
                CLIMB_FOOT_OFF + 0.08 * lift,
                lat,
            );
            f.pole = Some(norm(add(
                add(scale(fr.into, 0.25), scale(fr.right, 0.9 * lat)),
                scale(UP, 0.25),
            )));
        }
        let out = &mut self.out;
        out.offset = scale(fr.into, CLIMB_IN);
        out.lean_pitch = CLIMB_LEAN;
        out.swing_roll = 0.035 * sin((PI * self.travel) / REACH);
        let (l, r) = (out.hands[0].at, out.hands[1].at);
        let hi = match (l, r) {
            (Some(l), Some(r)) if l[1] > r[1] => Some(l),
            _ => r,
        };
        out.look_at = hi;
        out.look_w = 0.5;
    }

    // ---- a move in flight ----

    fn do_move(&mut self, c: &RigInput, m: &ClimbMove, _d: V3) {
        if self.move_ref.as_ref().map(|r| r.id) != Some(m.id) {
            self.move_start = Some(MoveStart {
                l: self.cur[0],
                r: self.cur[1],
                normal: self.last_normal,
            });
            if matches!(m.kind, MoveKind::Catch | MoveKind::Reach | MoveKind::Leap) {
                self.swing_amp = min(
                    SWING_MAX,
                    SWING_BASE + SWING_PER_SPEED * m.speed.unwrap_or(0.0),
                );
                self.swing_t = 0.0;
            }
        }
        // the JS keeps the motor's own object: its clock is the live one
        self.move_ref = Some(m.clone());
        let t = clamp01(m.t);
        match m.kind {
            MoveKind::Catch | MoveKind::Reach => self.hang_end(c, m, t, 0.45),
            MoveKind::Leap => self.leap(c, m, t),
            MoveKind::Corner => self.corner(c, m, t),
            MoveKind::Lower => self.lower(c, m, t),
            MoveKind::Vault => self.vault(c, m, t),
            MoveKind::Wallrun => self.wallrun(c, m, t),
            MoveKind::Mantle => self.mantle(c, m, t),
        }
    }

    fn hang_end(&mut self, c: &RigInput, m: &ClimbMove, t: f64, reach: f64) {
        let fr = wall_frame(m.hang.map(|h| h.0).or(c.normal).unwrap_or([0.0, 0.0, 1.0]));
        let out = &mut self.out;
        out.frame = Some(fr);
        let lip = hang_lip(m, c);
        let end = At {
            feet: m.to.unwrap_or(c.feet),
        };
        for (i, right) in [(0, false), (1, true)] {
            Self::hand_on_lip(
                &mut out.hands[i],
                end,
                &fr,
                lip,
                (lat_of(right) * HANDS_APART) / 2.0,
                right,
                0.0,
            );
            out.hands[i].w = smooth(t / reach) * 0.5 + 0.5;
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            Self::foot_on_face(
                &mut out.feet[i],
                end,
                &fr,
                (lat * FEET_APART) / 2.0,
                c.feet[1] + HANG_FOOT_UP,
                HANG_FOOT_OFF + 0.15 * (1.0 - t),
                lat,
            );
            out.feet[i].w = smooth(t);
        }
        out.offset = scale(fr.into, HANG_IN * t);
        out.fit_up = HANG_FIT_UP;
        out.fit_down = fit_down(c, HANG_FIT_DOWN);
        out.lean_pitch = HANG_LEAN;
        out.look_at = Some(Self::lip_point(end, &fr, lip, 0.0));
        out.look_w = 0.6;
    }

    /// The edge a move climbs over: its frame, height and point.
    fn edge_of(up: V3, to: V3) -> (WallFrame, V3) {
        let into = norm([to[0] - up[0], 0.0, to[2] - up[2]]);
        let n = [-into[0], 0.0, -into[2]];
        let back = BODY_RADIUS + UP_GAP;
        let y = up[1] - UP_GAP;
        (
            wall_frame(n),
            [up[0] + into[0] * back, y, up[2] + into[2] * back],
        )
    }

    fn mantle(&mut self, c: &RigInput, m: &ClimbMove, t: f64) {
        let (Some(up), Some(to)) = (m.up, m.to) else {
            return;
        };
        let (fr, edge) = Self::edge_of(up, to);
        let start = self.move_start;
        let out = &mut self.out;
        out.frame = Some(fr);
        let split = clamp01(m.split.unwrap_or(0.5));
        let over = if t <= split {
            0.0
        } else {
            (t - split) / max(1e-6, 1.0 - split)
        };
        let clamber = m.exit;
        let half = HANDS_APART / 2.0;
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let h = &mut out.hands[i];
            let grip = add(edge, scale(fr.right, lat * half));
            let press = add(
                add(edge, scale(fr.into, MANTLE_PRESS_IN)),
                scale(fr.right, lat * half * 1.1),
            );
            let k = smooth(over / 0.35);
            h.at = Some(add(
                lerp3(add(grip, scale(fr.n, WRIST_OUT)), press, k),
                scale(UP, WRIST_OVER),
            ));
            h.fingers = Some(norm(add(fr.into, scale(UP, -FINGER_DIP * (1.0 - k)))));
            h.palm = Some([0.0, -1.0, 0.0]);
            h.curl = LIP_CURL * (1.0 - k);
            h.shrug = SHRUG_HANG * (1.0 - smooth(over));
            h.pole = Some(norm(add(
                add(scale(fr.right, 0.7 * lat), scale(fr.n, 0.5 + 0.4 * k)),
                scale(UP, 0.2 * k - 0.2),
            )));
            let held = start.is_some_and(|s| if right { s.r } else { s.l }.is_some());
            let take = if held {
                1.0
            } else {
                smooth(t / max(0.08, split * 0.4))
            };
            let let_go = if clamber {
                1.0 - smooth((over - 0.45) / 0.3)
            } else {
                1.0 - smooth((over - 0.6) / 0.35)
            };
            h.w = take * let_go;
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let lead = right;
            let f = &mut out.feet[i];
            if t <= split {
                let rise = t / max(1e-6, split);
                let step = sin(PI * (rise * 2.0 + if lead { 0.0 } else { 0.5 })).abs();
                Self::foot_on_face(
                    f,
                    At { feet: c.feet },
                    &fr,
                    (lat * FEET_APART) / 2.0,
                    c.feet[1] + 0.25 + 0.15 * step,
                    HANG_FOOT_OFF + 0.05 * step,
                    lat,
                );
                f.w = 0.85;
            } else {
                let k = smooth((over - if lead { 0.05 } else { 0.45 }) / 0.4);
                let on_top = add(
                    add(
                        edge,
                        scale(fr.into, MANTLE_KNEE_IN + if lead { 0.0 } else { 0.1 }),
                    ),
                    add(scale(fr.right, (lat * FEET_APART) / 2.0), scale(UP, 0.1)),
                );
                Self::foot_on_face(
                    f,
                    At { feet: c.feet },
                    &fr,
                    (lat * FEET_APART) / 2.0,
                    c.feet[1] + 0.25,
                    HANG_FOOT_OFF,
                    lat,
                );
                f.at = f.at.map(|a| lerp3(a, on_top, k));
                f.toe = f
                    .toe
                    .map(|a| norm(lerp3(a, add(fr.into, scale(UP, -0.1)), k)));
                f.pole = f
                    .pole
                    .map(|a| norm(lerp3(a, add(fr.into, scale(UP, 0.6)), k)));
                f.w = (1.0 - smooth((over - 0.75) / 0.25)) * 0.9;
            }
        }
        out.offset = scale(fr.into, HANG_IN * (1.0 - smooth(over)));
        out.fit_up = 0.04;
        out.fit_down = if t < split {
            fit_down(c, HANG_FIT_DOWN) * (1.0 - t / split)
        } else {
            0.0
        };
        let crest = if t <= split {
            smooth((t / max(1e-6, split) - 0.6) / 0.4) * 0.5
        } else {
            0.5 + 0.5 * bump(over, 0.0, 1.15)
        };
        out.lean_pitch = HANG_LEAN + MANTLE_LEAN * crest * (1.0 - smooth((over - 0.7) / 0.3));
        out.look_at = Some(add(edge, scale(fr.into, 0.6 * smooth(over))));
        out.look_w = 0.5 * (1.0 - smooth(over));
    }

    fn vault(&mut self, c: &RigInput, m: &ClimbMove, t: f64) {
        let (Some(up), Some(to)) = (m.up, m.to) else {
            return;
        };
        let (fr, edge) = Self::edge_of(up, to);
        let out = &mut self.out;
        out.frame = Some(fr);
        let half = (HANDS_APART / 2.0) * 0.9;
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let h = &mut out.hands[i];
            h.at = Some(add(
                add(edge, scale(fr.into, 0.08)),
                add(scale(fr.right, lat * half), scale(UP, WRIST_OVER)),
            ));
            h.fingers = Some(norm(add(fr.into, scale(fr.right, 0.2 * lat))));
            h.palm = Some([0.0, -1.0, 0.0]);
            h.curl = 0.15;
            h.pole = Some(norm(add(scale(fr.n, 0.8), scale(fr.right, 0.3 * lat))));
            h.w = smooth(t / 0.12) * (1.0 - smooth((t - 0.55) / 0.25));
            h.release_at_reach = true;
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let f = &mut out.feet[i];
            let tuck = bump(t, 0.12, 0.92);
            f.at = Some(add(
                c.feet,
                add(
                    add(scale(fr.into, 0.18 * tuck), scale(fr.right, lat * 0.13)),
                    scale(UP, 0.12 + VAULT_TUCK * 4.0 * tuck),
                ),
            ));
            f.toe = Some(norm(add(fr.into, scale(UP, -0.35))));
            f.pole = Some(norm(add(fr.into, scale(UP, 0.9))));
            f.w = tuck;
        }
        out.lean_pitch = 0.45 * bump(t, 0.0, 1.0);
        out.look_at = Some(add(edge, scale(fr.into, 1.2)));
        out.look_w = 0.4;
    }

    fn lower(&mut self, c: &RigInput, m: &ClimbMove, t: f64) {
        let fr = wall_frame(m.hang.map(|h| h.0).or(c.normal).unwrap_or([0.0, 0.0, 1.0]));
        let out = &mut self.out;
        out.frame = Some(fr);
        let lip = hang_lip(m, c);
        let end = At {
            feet: m.to.unwrap_or(c.feet),
        };
        let from = m.from.unwrap_or(c.feet);
        let to = m.to.unwrap_or(c.feet);
        let k = smooth(t);
        let drawn_y = lerp(from[1], to[1], k) - LOWER_SQUAT * bump(t, 0.0, 0.55);
        out.offset = add(
            [0.0, drawn_y - c.feet[1], 0.0],
            scale(fr.into, HANG_IN * smooth((t - 0.5) / 0.5)),
        );
        for (i, right) in [(0, false), (1, true)] {
            Self::hand_on_lip(
                &mut out.hands[i],
                end,
                &fr,
                lip,
                (lat_of(right) * HANDS_APART) / 2.0,
                right,
                0.0,
            );
            out.hands[i].w = smooth((t - 0.04) / 0.22);
            out.hands[i].shrug = SHRUG_HANG * smooth((t - 0.4) / 0.4);
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let f = &mut out.feet[i];
            let planted = add(
                from,
                add(
                    scale(fr.right, (lat * FEET_APART) / 2.0),
                    scale(fr.into, 0.05),
                ),
            );
            Self::foot_on_face(
                f,
                At {
                    feet: [c.feet[0], drawn_y, c.feet[2]],
                },
                &fr,
                (lat * FEET_APART) / 2.0,
                drawn_y + HANG_FOOT_UP,
                HANG_FOOT_OFF,
                lat,
            );
            let over = smooth((t - 0.32) / 0.3);
            f.at = f.at.map(|a| lerp3(planted, a, over));
            f.toe = f.toe.map(|a| norm(lerp3(fr.into, a, over)));
            f.pole = f
                .pole
                .map(|a| norm(lerp3(add(fr.into, scale(UP, 0.4)), a, over)));
            f.hang = if over >= 1.0 { HANG_LEG } else { 0.0 };
            f.w = 1.0;
        }
        out.fit_up = 0.0;
        out.fit_down = fit_down(c, HANG_FIT_DOWN) * smooth((t - 0.6) / 0.4);
        out.lean_pitch = 0.3 * bump(t, 0.0, 0.7) + HANG_LEAN * smooth((t - 0.6) / 0.4);
        out.look_at = Some(add(
            Self::lip_point(end, &fr, lip, 0.0),
            scale(UP, -1.2 * bump(t, 0.0, 0.8)),
        ));
        out.look_w = 0.6;
    }

    fn corner(&mut self, c: &RigInput, m: &ClimbMove, t: f64) {
        let was = wall_frame(
            self.move_start
                .and_then(|s| s.normal)
                .or(c.normal)
                .or(m.hang.map(|h| h.0))
                .unwrap_or([0.0, 0.0, 1.0]),
        );
        let now = wall_frame(m.hang.map(|h| h.0).or(c.normal).unwrap_or([0.0, 0.0, 1.0]));
        let out = &mut self.out;
        out.frame = Some(now);
        let lip = hang_lip(m, c);
        let toward = m.up.or(m.to);
        let way = match (toward, m.from) {
            (Some(tw), Some(fr0)) => {
                let s = sign((tw[0] - fr0[0]) * was.right[0] + (tw[2] - fr0[2]) * was.right[2]);
                // `|| 1`: a zero or NaN way is the right's
                if s == 0.0 || s.is_nan() {
                    1.0
                } else {
                    s
                }
            }
            _ => 1.0,
        };
        let start_c = At {
            feet: m.from.unwrap_or(c.feet),
        };
        let end_c = At {
            feet: m.to.unwrap_or(c.feet),
        };
        let half = HANDS_APART / 2.0;
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let lead = lat == way;
            let k = smooth(if lead { t / 0.55 } else { (t - 0.4) / 0.6 });
            let mut a = Limb::default();
            let mut b = Limb::default();
            Self::hand_on_lip(&mut a, start_c, &was, lip, lat * half, right, 0.0);
            Self::hand_on_lip(&mut b, end_c, &now, lip, lat * half, right, 0.0);
            let (aa, ba) = (a.at.unwrap_or_default(), b.at.unwrap_or_default());
            let (af, bf) = (a.fingers.unwrap_or_default(), b.fingers.unwrap_or_default());
            let (ap, bp) = (a.pole.unwrap_or_default(), b.pole.unwrap_or_default());
            let h = &mut out.hands[i];
            *h = b;
            h.at = Some(add(
                lerp3(aa, ba, k),
                add(
                    scale(UP, HAND_LIFT * bump(k, 0.0, 1.0)),
                    scale(norm(add(was.n, now.n)), HAND_AWAY * bump(k, 0.0, 1.0)),
                ),
            ));
            h.fingers = Some(norm(lerp3(af, bf, k)));
            h.pole = Some(norm(lerp3(ap, bp, k)));
            h.w = 1.0;
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            Self::foot_on_face(
                &mut out.feet[i],
                At { feet: c.feet },
                if t < 0.5 { &was } else { &now },
                (lat * FEET_APART) / 2.0,
                c.feet[1] + HANG_FOOT_UP,
                HANG_FOOT_OFF + 0.06 * bump(t, 0.0, 1.0),
                lat,
            );
        }
        out.offset = scale(norm(lerp3(was.into, now.into, t)), HANG_IN);
        out.fit_up = HANG_FIT_UP;
        out.fit_down = fit_down(c, HANG_FIT_DOWN);
        out.lean_pitch = HANG_LEAN;
        out.look_at = Some(Self::lip_point(end_c, &now, lip, 0.0));
        out.look_w = 0.6;
    }

    fn leap(&mut self, c: &RigInput, m: &ClimbMove, t: f64) {
        let fr = wall_frame(m.hang.map(|h| h.0).or(c.normal).unwrap_or([0.0, 0.0, 1.0]));
        let out = &mut self.out;
        out.frame = Some(fr);
        let lip = hang_lip(m, c);
        let end = At {
            feet: m.to.unwrap_or(c.feet),
        };
        for (i, right) in [(0, false), (1, true)] {
            let h = &mut out.hands[i];
            Self::hand_on_lip(
                h,
                end,
                &fr,
                lip,
                (lat_of(right) * HANDS_APART) / 2.0,
                right,
                0.0,
            );
            h.w = if t < 0.18 {
                1.0 - 0.6 * smooth(t / 0.18)
            } else {
                0.4 + 0.6 * smooth((t - 0.18) / 0.62)
            };
            h.curl = LIP_CURL * smooth((t - 0.8) / 0.2);
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            Self::foot_on_face(
                &mut out.feet[i],
                At { feet: c.feet },
                &fr,
                (lat * FEET_APART) / 2.0,
                c.feet[1] + HANG_FOOT_UP,
                HANG_FOOT_OFF + 0.25 * bump(t, 0.1, 0.9),
                lat,
            );
            out.feet[i].w = 1.0 - 0.7 * bump(t, 0.1, 0.9);
        }
        out.fit_up = LEAP_REACH_FIT * bump(t, 0.2, 1.2);
        out.fit_down = fit_down(c, HANG_FIT_DOWN) * smooth((t - 0.8) / 0.2);
        out.lean_pitch = HANG_LEAN;
        out.look_at = Some(Self::lip_point(end, &fr, lip, 0.0));
        out.look_w = 0.7;
    }

    fn wallrun(&mut self, c: &RigInput, m: &ClimbMove, t: f64) {
        let n = m
            .hang
            .map(|h| h.0)
            .or(m.wall)
            .or(c.normal)
            .unwrap_or([0.0, 0.0, 1.0]);
        let fr = wall_frame(n);
        let out = &mut self.out;
        out.frame = Some(fr);
        let from_y = m.from.map_or(c.feet[1], |f| f[1]);
        let rise = c.feet[1] - from_y;
        let ph = rise / WALLRUN_STEP;
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let g = gait(rise, 2.0 * WALLRUN_STEP, if right { 0.0 } else { 0.5 }, 0.5);
            let k = smooth(g.swing);
            let y = from_y + lerp(g.anchor, g.next, k) + 0.3;
            Self::foot_on_face(
                &mut out.feet[i],
                At { feet: c.feet },
                &fr,
                (lat * FEET_APART) / 2.0,
                y,
                0.08 + 0.12 * bump(k, 0.0, 1.0),
                lat,
            );
            out.feet[i].w =
                1.0 - smooth((t - 0.75) / 0.25) * if m.hang.is_some() { 0.6 } else { 0.0 };
        }
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let h = &mut out.hands[i];
            if let Some((_, lip_y)) = m.hang {
                let end = At {
                    feet: m.to.unwrap_or(c.feet),
                };
                Self::hand_on_lip(
                    h,
                    end,
                    &fr,
                    lip_y.unwrap_or(0.0),
                    (lat * HANDS_APART) / 2.0,
                    right,
                    0.0,
                );
            } else {
                let back = FACE_BACK;
                h.at = Some([
                    c.feet[0]
                        + fr.into[0] * back
                        + (fr.right[0] * lat * CLIMB_HAND_APART) / 2.0
                        + fr.n[0] * 0.05,
                    c.feet[1] + CLIMB_HAND_UP,
                    c.feet[2]
                        + fr.into[2] * back
                        + (fr.right[2] * lat * CLIMB_HAND_APART) / 2.0
                        + fr.n[2] * 0.05,
                ]);
                h.fingers = Some(norm(add(UP, scale(fr.into, 0.35))));
                h.palm = Some(fr.into);
                h.curl = FACE_CURL;
                h.pole = Some(norm(add(scale(fr.right, 0.6 * lat), scale(UP, -0.6))));
            }
            h.w = 0.2
                * sin(PI * (ph + if lat > 0.0 { 0.0 } else { 0.5 })).abs()
                * (1.0 - smooth((t - 0.55) / 0.3))
                + smooth((t - 0.55) / 0.4);
        }
        out.offset = scale(fr.into, 0.06);
        out.lean_pitch = -0.08 + 0.15 * smooth((t - 0.6) / 0.4);
        out.fit_up = if m.hang.is_some() {
            LEAP_REACH_FIT
        } else {
            0.0
        };
        out.fit_down = 0.0;
        out.look_at = Some(add(c.feet, add(scale(fr.into, 0.6), scale(UP, 2.4))));
        out.look_w = 0.5;
    }

    fn flight(&mut self, c: &RigInput) {
        let Some((d, vy)) = c.flight else { return };
        let dir = norm([d[0], 0.0, d[2]]);
        let fr = wall_frame([-dir[0], 0.0, -dir[2]]);
        let out = &mut self.out;
        out.frame = Some(fr);
        let descending = smooth(-vy / 3.0);
        for (i, right) in [(0, false), (1, true)] {
            let lat = lat_of(right);
            let h = &mut out.hands[i];
            h.at = Some(add(
                c.feet,
                add(
                    add(scale(dir, FLIGHT_REACH), scale(fr.right, lat * 0.24)),
                    scale(UP, 1.45 + FLIGHT_RISE),
                ),
            ));
            h.fingers = Some(norm(add(dir, scale(UP, 0.4))));
            h.palm = Some(norm(add(scale(dir, 1.0), scale(UP, -0.3))));
            h.curl = 0.25;
            h.pole = Some(norm(add(scale(fr.right, 0.6 * lat), scale(UP, -0.7))));
            h.w = 0.35 + 0.45 * descending;
        }
        out.look_at = Some(add(c.feet, add(scale(dir, 2.0), scale(UP, 1.2))));
        out.look_w = 0.4;
    }

    // ---- the grip failing and the easing ----

    // the JS writes 6.283, not TAU
    #[allow(clippy::approx_constant)]
    fn failing(&mut self, k: f64) {
        let t = self.t;
        let tr = |ph: f64| {
            sin(t * TREMBLE_HZ * 6.283 + ph) * 0.6 + sin(t * TREMBLE_HZ * 15.7 + ph * 2.3) * 0.4
        };
        for (i, right) in [(0, false), (1, true)] {
            let h = &mut self.out.hands[i];
            if let Some(at) = h.at {
                h.at = Some(add(
                    at,
                    [
                        TREMBLE * k * tr(if right { 0.0 } else { 1.7 }),
                        TREMBLE * k * tr(if right { 2.1 } else { 3.3 }),
                        TREMBLE * k * tr(if right { 4.2 } else { 0.6 }),
                    ],
                ));
            }
            let f = &mut self.out.feet[i];
            if let Some(at) = f.at {
                let slip = max(
                    0.0,
                    sin(2.0 * PI * SCRABBLE_HZ * t + if right { 0.0 } else { PI }),
                );
                f.at = Some(add(at, [0.0, -SCRABBLE * k * slip * slip, 0.0]));
            }
        }
    }

    fn ease_limbs(&mut self, dt: f64) {
        for key in 0..4 {
            let slot = if key < 2 {
                &mut self.out.hands[key]
            } else {
                &mut self.out.feet[key - 2]
            };
            let Some(at) = slot.at else {
                self.cur[key] = None;
                continue;
            };
            let mut at = at;
            if let Some(prev) = self.cur[key] {
                if hypot3(prev[0] - at[0], prev[1] - at[1], prev[2] - at[2]) > 0.15 {
                    let k = 1.0 - exp(-dt / LIMB_TAU);
                    at = lerp3(prev, at, k);
                    slot.at = Some(at);
                }
            }
            self.cur[key] = Some(at);
        }
    }
}

/// `m.hang?.lipY ?? c.lipY`, a null read as 0 where the JS sums it.
fn hang_lip(m: &ClimbMove, c: &RigInput) -> f64 {
    m.hang.and_then(|h| h.1).or(c.lip_y).unwrap_or(0.0)
}

/// climbPose.js _fitDown: the most the body may be let down, less what the floor leaves.
fn fit_down(c: &RigInput, most: f64) -> f64 {
    let gap = if c.floor_gap.is_finite() {
        c.floor_gap - FLOOR_CLEAR
    } else {
        f64::INFINITY
    };
    max(0.0, min(most, gap))
}
