//! The classic lane's hands on the wall (src/combat/climbHands.js `ClimbHands`): the two fists on the stone and the
//! reaching arm when the view turns off the wall, each a sprite rect on DFU's 320x200 design surface, read off the
//! climb's snapshot and the view. Pure: no renderer and no clock but the `dt` it is handed.
//!
//! The paintings' load and the screen quads (createClimbHands) are the host's: it draws `out.grips` and `out.reach`
//! with `GRIP_ART` and `REACH_ART`, mirrored where `flip` says.

// NaN must fall through these guards as the JS's `!(a > b)` does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
use dfo_motor::climb::feel::tremble;
use dfo_motor::climb::pose::{gait, shimmy_gait, wall_frame, Gait};
use dfo_motor::climb::{HoldMode, MoveKind};
use dfo_motor::jsmath::{atan2, cos, exp, hypot2, hypot3, max, min, sin, tan};
use dfo_motor::parkour::{PARKOUR_GRIP_LOW, PARKOUR_HANG_DROP, PARKOUR_LIP_FOLLOW};
use std::f64::consts::PI;

type V3 = [f64; 3];

const NATIVE_W: f64 = 320.0;
const NATIVE_H: f64 = 200.0;
const DEG: f64 = PI / 180.0;
/// DFU's own Video/FieldOfView (src/systems/settings/settingsDefaults.js), the lens a bare law sees through.
const DFU_FOV_DEG: f64 = 65.0;

// shortcut: private copies of src/player/climb/climbPose.js POSE and src/player/climb/climbFeel.js FEEL numbers that dfo-motor keeps crate-private;
// dedupe when dfo-motor exports them.
const POSE_IN_TAU: f64 = 0.05;
const POSE_OUT_TAU: f64 = 0.12;
const POSE_LIMB_TAU: f64 = 0.06;
const POSE_SWING_DAMP: f64 = 2.4;
const POSE_SWING_HZ: f64 = 0.9;
const POSE_SWING_BASE: f64 = 0.05;
const POSE_SWING_PER_SPEED: f64 = 0.035;
const POSE_SWING_MAX: f64 = 0.32;
const POSE_TREMBLE_HZ: f64 = 9.0;
const POSE_SETTLE_S: f64 = 0.18;
const POSE_SHIMMY_REACH: f64 = 0.8;
const POSE_CLIMB_DUTY: f64 = 0.62;
const POSE_WALLRUN_STEP: f64 = 0.45;
const FEEL_SWAY_HZ: f64 = 0.16;
const FEEL_SHIMMY_SPAN: f64 = 0.25;
const FEEL_REACH: f64 = 0.45;

/// A painting's file and its own pixels (the drawn boxes keep these aspects).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Art {
    pub file: &'static str,
    pub w: f64,
    pub h: f64,
}
pub const GRIP_ART: Art = Art { file: "art/climb-grip.png", w: 105.0, h: 152.0 };
pub const REACH_ART: Art = Art { file: "art/climb-reach.png", w: 183.0, h: 114.0 };

/// src/combat/climbHands.js HANDS: the layout and the motion, in design pixels, seconds and degrees.
pub mod hands {
    pub const GRIP_H: f64 = 150.0;
    pub const GRIP_APART: f64 = 93.0;
    pub const GRIP_AT: f64 = 0.35;
    pub const BOTTOM_SLACK: f64 = 34.0;
    pub const REACH_W: f64 = 190.0;
    pub const REACH_X_IN: f64 = 4.0;
    pub const REACH_SLACK: f64 = 16.0;
    pub const GAIT_PX: f64 = 110.0;
    pub const SHIMMY_LIFT: f64 = 12.0;
    pub const FROM_BELOW: f64 = 90.0;
    pub const RING: f64 = 14.0;
    pub const MANTLE_SINK: f64 = 45.0;
    pub const MANTLE_PRESS: f64 = 22.0;
    pub const MANTLE_APART: f64 = 26.0;
    pub const VAULT_PLANT: f64 = 52.0;
    pub const VAULT_SINK: f64 = 34.0;
    pub const VAULT_APART: f64 = 12.0;
    pub const LOWER_LOW: f64 = 60.0;
    pub const LEAP_DROP: f64 = 70.0;
    pub const LEAP_LEAD: f64 = 26.0;
    pub const LEAP_FULL: f64 = 0.5;
    pub const CORNER_REACH: f64 = 22.0;
    pub const CORNER_LIFT: f64 = 12.0;
    pub const WALLRUN_PUMP: f64 = 16.0;
    pub const SWAY_Y: f64 = 2.2;
    pub const SWAY_X: f64 = 1.2;
    pub const SWAY_TAU: f64 = 0.25;
    pub const TREMBLE: f64 = 2.4;
    pub const LOOK_FROM_DEG: f64 = 40.0;
    pub const LOOK_FULL_DEG: f64 = 75.0;
    pub const LOOK_TAU: f64 = 0.09;
    pub const LOOK_BACK_DEG: f64 = 170.0;
    pub const SEARCH_X: f64 = 5.0;
    pub const SEARCH_Y: f64 = 4.0;
    pub const SEARCH_HZ: f64 = 0.6;
    pub const WAY_TAU: f64 = 0.12;
    pub const DOWN_FROM_DEG: f64 = 50.0;
    pub const DOWN_FULL_DEG: f64 = 80.0;
}
use hands as H;

/// A sprite out of the view under the bottom edge: a fist's height and its sleeve's slack.
const OUT: f64 = H::GRIP_H + H::BOTTOM_SLACK;

/// JS `Math.min(1, Math.max(0, x))`: NaN stays NaN.
fn clamp01(x: f64) -> f64 {
    if x.is_nan() {
        x
    } else {
        x.clamp(0.0, 1.0)
    }
}
fn smooth(x: f64) -> f64 {
    let s = clamp01(x);
    s * s * (3.0 - 2.0 * s)
}
fn bump(x: f64) -> f64 {
    sin(PI * clamp01(x))
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// JS Math.sign.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
/// src/world/mat4.js wrapAngle: an angle into (-PI, PI].
pub fn wrap_angle(a: f64) -> f64 {
    let mut r = a % (2.0 * PI);
    if r > PI {
        r -= 2.0 * PI;
    }
    if r <= -PI {
        r += 2.0 * PI;
    }
    r
}

/// Each hand's offset pair, L then R.
type Pair = [[f64; 2]; 2];
const SIDES: [usize; 2] = [0, 1];
const R: usize = 1;

/// A move in flight as the snapshot carries it. `id` stands for the JS object's identity: a new move is a new id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandsMove {
    pub id: u64,
    pub kind: MoveKind,
    pub t: Option<f64>,
    pub from: Option<V3>,
    pub to: Option<V3>,
    pub up: Option<V3>,
    pub speed: Option<f64>,
    pub dur: f64,
    pub split: Option<f64>,
    pub exit: bool,
    /// The move's hang's wall normal, and the wall it ends on.
    pub hang_normal: Option<V3>,
    pub wall_normal: Option<V3>,
}

/// The climb's snapshot as the hands read it (src/player/climb/climbPose.js climbRigInput's fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandsClimb {
    pub classic: bool,
    pub mode: Option<HoldMode>,
    pub mv: Option<HandsMove>,
    pub normal: Option<V3>,
    pub track: Option<V3>,
    pub feet: Option<V3>,
    pub lip_y: Option<f64>,
    /// NaN for none (the JS's undefined), as `yaw`.
    pub grip: f64,
    pub yaw: f64,
}
impl Default for HandsClimb {
    fn default() -> Self {
        HandsClimb {
            classic: false,
            mode: None,
            mv: None,
            normal: None,
            track: None,
            feet: None,
            lip_y: None,
            grip: f64::NAN,
            yaw: f64::NAN,
        }
    }
}

/// The view the hands are laid out for: its yaw and pitch (NaN for none) and the world's lens (DESIGN_LENS when None).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandsView {
    pub yaw: f64,
    pub pitch: f64,
    pub lens: Option<Lens>,
}
impl Default for HandsView {
    fn default() -> Self {
        HandsView { yaw: f64::NAN, pitch: f64::NAN, lens: None }
    }
}

/// The heading that faces into a wall whose face points out along `normal`.
pub fn wall_yaw_of(normal: V3) -> f64 {
    atan2(-normal[0], -normal[2])
}

/// climbHandsWanted: the motor's hold (a hang or the free climb) or a move in flight; DFU's own climb draws none.
pub fn climb_hands_wanted(c: Option<&HandsClimb>) -> bool {
    match c {
        None => false,
        Some(c) if c.classic => false,
        Some(c) => c.mv.is_some() || c.mode.is_some(),
    }
}

/// How far the view is turned off the wall's face (radians, + to the right), or 0 with no wall.
pub fn look_off_wall(c: &HandsClimb, view_yaw: f64) -> f64 {
    match c.normal {
        Some(n) if view_yaw.is_finite() => wrap_angle(view_yaw - wall_yaw_of(n)),
        _ => 0.0,
    }
}

/// How far a move goes along the wall it began on (metres, + to the right facing it) to `to`.
pub fn move_across(m: &HandsMove, normal: Option<V3>, to: Option<V3>) -> f64 {
    let (Some(from), Some(normal), Some(to)) = (m.from, normal, to) else { return 0.0 };
    let fr = wall_frame(normal);
    (to[0] - from[0]) * fr.right[0] + (to[2] - from[2]) * fr.right[2]
}

/// The way a move goes along the wall it began on: +1 right, -1 left, 0 straight in or up.
pub fn move_side(m: &HandsMove, normal: Option<V3>) -> f64 {
    let a = move_across(m, normal, m.up.or(m.to));
    if a.abs() > 1e-4 {
        sign(a)
    } else {
        0.0
    }
}

/// A lens on the design surface: the point (x, y) is the eye's ray ((x - cx) / hx * tan_x, (cy - y) / hy * tan_y, 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub tan_x: f64,
    pub tan_y: f64,
    pub cx: f64,
    pub cy: f64,
    pub hx: f64,
    pub hy: f64,
}

/// DFU's own lens over the whole surface.
pub fn design_lens() -> Lens {
    let fov = DFU_FOV_DEG * DEG;
    Lens {
        tan_x: tan(fov / 2.0) * (NATIVE_W / NATIVE_H),
        tan_y: tan(fov / 2.0),
        cx: NATIVE_W / 2.0,
        cy: NATIVE_H / 2.0,
        hx: NATIVE_W / 2.0,
        hy: NATIVE_H / 2.0,
    }
}

/// A rect in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PxRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// climbLens: the frame's world lens on the design surface. `size` is the layer's width and height, `ui_at` its place
/// under a pillarbox, `world` the strip the world was drawn into in canvas pixels (src/player/tapRay.js worldRectPx, the host's),
/// `fov` vertical radians, `aspect` the projection's own when it says one. None for no size.
pub fn climb_lens(
    size: [f64; 2],
    ui_at: [f64; 2],
    world: PxRect,
    fov: f64,
    aspect: Option<f64>,
    offset_height: f64,
) -> Option<Lens> {
    let (w, h) = (size[0], size[1]);
    if !(w > 0.0) || !(h > 0.0) || !(fov > 0.0) {
        return None;
    }
    if !(world.w > 0.0) || !(world.h > 0.0) {
        return None;
    }
    let (sx, sy, tan_y) = (w / NATIVE_W, h / NATIVE_H, tan(fov / 2.0));
    Some(Lens {
        tan_x: tan_y * aspect.filter(|a| *a > 0.0).unwrap_or(world.w / world.h),
        tan_y,
        cx: (world.x - ui_at[0] + world.w / 2.0) / sx,
        cy: (world.y - ui_at[1] + world.h / 2.0 + offset_height) / sy,
        hx: world.w / 2.0 / sx,
        hy: world.h / 2.0 / sy,
    })
}

/// pinToView: where the eye finds a point of the level, square picture once the view turned `turn` and pitched `pitch`.
/// None for a point behind the eye or pitched past straight up or down.
pub fn pin_to_view(x: f64, y: f64, lens: &Lens, turn: f64, pitch: f64) -> Option<[f64; 2]> {
    let a = ((x - lens.cx) / lens.hx) * lens.tan_x;
    let b = ((lens.cy - y) / lens.hy) * lens.tan_y;
    let z = a * sin(turn) + cos(turn);
    if !(z > 1e-3) {
        return None;
    }
    let up = atan2(b, z) - pitch;
    if !(up.abs() < PI / 2.0 - 1e-3) {
        return None;
    }
    Some([
        lens.cx + ((a * cos(turn) - sin(turn)) / z / lens.tan_x) * lens.hx,
        lens.cy - (tan(up) / lens.tan_y) * lens.hy,
    ])
}

/// One sprite: which hand (0 L, 1 R), its rect in design pixels, and whether the painting is mirrored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandSprite {
    pub side: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub flip: bool,
}

/// The frame's sprites.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct HandsOut {
    pub present: f64,
    pub grips: Vec<HandSprite>,
    pub reach: Option<HandSprite>,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct Settle {
    v: f64,
    prev: f64,
    cycle: Option<f64>,
}

/// What places the hands: a move (its id) or the hold's mode.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Src {
    Move(u64),
    Mode(Option<HoldMode>),
}

/// The law (src/combat/climbHands.js ClimbHands).
#[derive(Clone, Debug)]
pub struct ClimbHands {
    pub present: f64,
    t: f64,
    prev: Option<V3>,
    src: Option<Src>,
    lip_y: Option<f64>,
    travel: f64,
    travel_dir: [f64; 2],
    settle: [Settle; 2],
    move_start: Option<Pair>,
    move_normal: Option<V3>,
    base: Option<Pair>,
    carry: Pair,
    ring_t: f64,
    ring_a: f64,
    ring_armed: bool,
    sway_w: f64,
    drawn: Pair,
    face_yaw: Option<f64>,
    look: f64,
    side: usize,
    arm: f64,
    let_go: [f64; 2],
    pub out: HandsOut,
}

impl Default for ClimbHands {
    fn default() -> Self {
        Self::new()
    }
}

impl ClimbHands {
    pub fn new() -> Self {
        ClimbHands {
            present: 0.0,
            t: 0.0,
            prev: None,
            src: None,
            lip_y: None,
            travel: 0.0,
            travel_dir: [0.0, 1.0],
            settle: [Settle::default(); 2],
            move_start: None,
            move_normal: None,
            base: None,
            carry: [[0.0; 2]; 2],
            ring_t: f64::INFINITY,
            ring_a: 0.0,
            ring_armed: false,
            sway_w: 0.0,
            drawn: [[0.0; 2]; 2],
            face_yaw: None,
            look: 0.0,
            side: R,
            arm: 0.0,
            let_go: [0.0; 2],
            out: HandsOut::default(),
        }
    }

    /// Back to rest: the hands off the wall and out of the view.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// One frame: the climb's snapshot (or None) and the view; `out` holds the frame's sprites.
    pub fn update(&mut self, dt: f64, c: Option<&HandsClimb>, view: &HandsView) -> &HandsOut {
        let dt = (if dt.is_finite() { dt } else { 0.0 }).clamp(0.0, 0.1);
        self.t += dt;
        let want = climb_hands_wanted(c);
        let tau = if want { POSE_IN_TAU } else { POSE_OUT_TAU };
        let goal = if want { 1.0 } else { 0.0 };
        self.present += (goal - self.present) * (1.0 - exp(-dt / tau));
        if (self.present - goal).abs() < 0.005 {
            self.present = goal;
        }
        if !want && self.present <= 0.0 {
            self.reset();
            return &self.out;
        }
        let p = c.and_then(|c| c.track.or(c.feet));
        let mut d = [0.0; 3];
        if let (Some(p), Some(q)) = (p, self.prev) {
            d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
        }
        if hypot3(d[0], d[1], d[2]) > 1.0 {
            d = [0.0; 3];
        }
        self.prev = p;
        if want {
            self.place(dt, c.unwrap(), d, view);
        }
        self.layout(view)
    }

    fn place(&mut self, dt: f64, c: &HandsClimb, mut d: V3, view: &HandsView) {
        let m = c.mv.as_ref();
        let lip = c.lip_y.filter(|l| l.is_finite());
        let lip_jump =
            m.is_none() && matches!((lip, self.lip_y), (Some(a), Some(b)) if (a - b).abs() > PARKOUR_LIP_FOLLOW);
        self.lip_y = lip;
        let src = match m {
            Some(m) => Src::Move(m.id),
            None => Src::Mode(c.mode),
        };
        let changed = self.src != Some(src) || lip_jump;
        if changed {
            self.src = Some(src);
            if let Some(m) = m {
                self.move_start = if self.present >= 0.5 { self.base } else { None };
                self.move_normal = c.normal.or(m.hang_normal);
                self.ring_armed = false;
            } else {
                self.travel = 0.0;
                self.travel_dir = [0.0, 1.0];
                self.settle = [Settle::default(); 2];
                d = [0.0; 3];
            }
        }
        let mut base = match m {
            Some(m) => self.mv(m, c),
            None if c.mode == Some(HoldMode::Hang) => self.hang(dt, c, d),
            None => self.climb(dt, c, d),
        };
        let k = exp(-dt / POSE_LIMB_TAU);
        for s in SIDES {
            for i in 0..2 {
                self.carry[s][i] = if changed {
                    match self.base {
                        Some(b) if self.present > 0.0 => b[s][i] - base[s][i],
                        _ => 0.0,
                    }
                } else {
                    self.carry[s][i] * k
                };
                base[s][i] += self.carry[s][i];
            }
        }
        self.base = Some(base);
        let mut off = base;
        if self.ring_t.is_finite() {
            self.ring_t += dt;
            let ring = -H::RING
                * self.ring_a
                * exp(-POSE_SWING_DAMP * self.ring_t)
                * sin(2.0 * PI * POSE_SWING_HZ * self.ring_t);
            for s in SIDES {
                off[s][1] += ring;
            }
            if self.ring_t > 4.0 {
                self.ring_t = f64::INFINITY;
            }
        }
        let still = m.is_none() && c.mode == Some(HoldMode::Hang) && hypot2(d[0], d[2]) < 1e-5;
        self.sway_w += ((if still { 1.0 } else { 0.0 }) - self.sway_w) * (1.0 - exp(-dt / H::SWAY_TAU));
        if self.sway_w > 1e-4 {
            let sway_x = self.sway_w * H::SWAY_X * sin(2.0 * PI * FEEL_SWAY_HZ * self.t);
            let sway_y = self.sway_w * H::SWAY_Y * sin(2.0 * PI * FEEL_SWAY_HZ * 1.37 * self.t);
            for s in SIDES {
                off[s][0] += sway_x;
                off[s][1] += sway_y;
            }
        }
        let fail = if c.mode.is_some() && c.grip.is_finite() {
            clamp01((PARKOUR_GRIP_LOW - c.grip) / PARKOUR_GRIP_LOW)
        } else {
            0.0
        };
        if fail > 0.0 {
            let ft = self.t * POSE_TREMBLE_HZ;
            off[0][0] += H::TREMBLE * fail * tremble(ft);
            off[0][1] += H::TREMBLE * fail * tremble(ft * 1.3 + 7.0);
            off[1][0] += H::TREMBLE * fail * tremble(ft + 3.1);
            off[1][1] += H::TREMBLE * fail * tremble(ft * 1.3 + 11.0);
        }
        self.drawn = off;
        let wall = c.normal.or(m.and_then(|m| m.hang_normal)).or(m.and_then(|m| m.wall_normal));
        self.face_yaw = if c.yaw.is_finite() { Some(c.yaw) } else { wall.map(wall_yaw_of) };
        let turn = look_off_wall(c, view.yaw);
        let deep = if m.is_none() {
            smooth((turn.abs() / DEG - H::LOOK_FROM_DEG) / (H::LOOK_FULL_DEG - H::LOOK_FROM_DEG))
        } else {
            0.0
        };
        let kl = 1.0 - exp(-dt / H::LOOK_TAU);
        self.look += (deep - self.look) * kl;
        if (self.look - deep).abs() < 0.002 {
            self.look = deep;
        }
        let to_side = if turn.abs() > H::LOOK_BACK_DEG * DEG {
            self.side
        } else if turn >= 0.0 {
            R
        } else {
            0
        };
        if to_side != self.side && self.arm < 0.2 {
            self.side = to_side;
        }
        let arm_t = if to_side == self.side { self.look } else { 0.0 };
        self.arm += (arm_t - self.arm) * kl;
        if (self.arm - arm_t).abs() < 0.002 {
            self.arm = arm_t;
        }
        for s in SIDES {
            let t = if s == self.side { self.look } else { 0.0 };
            self.let_go[s] += (t - self.let_go[s]) * kl;
            if (self.let_go[s] - t).abs() < 0.002 {
                self.let_go[s] = t;
            }
        }
    }

    fn layout(&mut self, view: &HandsView) -> &HandsOut {
        let out = &mut self.out;
        out.present = self.present;
        out.grips.clear();
        out.reach = None;
        let side = self.side;
        let pitch = if view.pitch.is_finite() { view.pitch } else { 0.0 };
        let gone = smooth((-pitch / DEG - H::DOWN_FROM_DEG) / (H::DOWN_FULL_DEG - H::DOWN_FROM_DEG)) * OUT;
        let gh = H::GRIP_H;
        let gw = (gh * GRIP_ART.w) / GRIP_ART.h;
        let enter = (1.0 - smooth(self.present)) * OUT;
        let pinned = self.face_yaw.is_some() && view.yaw.is_finite();
        let turn = if pinned { wrap_angle(view.yaw - self.face_yaw.unwrap()) } else { 0.0 };
        let tilt = if pinned { pitch } else { 0.0 };
        let lens = view.lens.unwrap_or_else(design_lens);
        let grip_y = NATIVE_H - gh + H::BOTTOM_SLACK + H::GRIP_AT * gh;
        for s in SIDES {
            let lat = if s == R { 1.0 } else { -1.0 };
            let grip_x = NATIVE_W / 2.0 + lat * H::GRIP_APART + self.drawn[s][0];
            // JS `turn || tilt`: NaN and 0 are both false
            let at = if (turn != 0.0 && !turn.is_nan()) || (tilt != 0.0 && !tilt.is_nan()) {
                pin_to_view(grip_x, grip_y, &lens, turn, tilt)
            } else {
                Some([grip_x, grip_y])
            };
            let Some(at) = at else { continue };
            let x = at[0] - gw / 2.0;
            let mut y = NATIVE_H - gh + H::BOTTOM_SLACK + self.drawn[s][1] + max(at[1] - grip_y, -H::BOTTOM_SLACK);
            y = max(y, NATIVE_H - gh);
            y += enter + gone + smooth(self.let_go[s]) * OUT;
            if y >= NATIVE_H || x >= NATIVE_W || x + gw <= 0.0 {
                continue;
            }
            out.grips.push(HandSprite { side: s, x, y, w: gw, h: gh, flip: s == R });
        }
        if self.arm > 0.001 {
            let rw = H::REACH_W;
            let rh = (rw * REACH_ART.h) / REACH_ART.w;
            let sx = H::SEARCH_X * sin(2.0 * PI * H::SEARCH_HZ * self.t);
            let sy = H::SEARCH_Y * sin(2.0 * PI * H::SEARCH_HZ * 1.6 * self.t + 0.7);
            let xl = H::REACH_X_IN + sx;
            let x = if side == R { NATIVE_W - xl - rw } else { xl };
            let y = max(
                NATIVE_H - rh,
                NATIVE_H - rh + H::REACH_SLACK + sy + (1.0 - smooth(self.arm)) * (rh + H::REACH_SLACK) + enter + gone,
            );
            if y < NATIVE_H {
                out.reach = Some(HandSprite { side, x, y, w: rw, h: rh, flip: side == R });
            }
        }
        &self.out
    }

    /// ClimbPose._settled: a limb's reach finishing on the clock when the body stops mid-reach.
    fn settled(&mut self, key: usize, g: &Gait, moving: bool, dt: f64) -> f64 {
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
            st.v = if st.v >= 0.5 { min(1.0, st.v + dt / POSE_SETTLE_S) } else { max(0.0, st.v - dt / POSE_SETTLE_S) };
        } else if sw >= st.prev {
            st.v = if st.prev < 1.0 { st.v + ((1.0 - st.v) * (sw - st.prev)) / (1.0 - st.prev) } else { sw };
        } else {
            st.v = if st.prev > 0.0 { (st.v * sw) / st.prev } else { sw };
        }
        st.prev = sw;
        st.v
    }

    fn hang(&mut self, dt: f64, c: &HandsClimb, d: V3) -> Pair {
        let fr = wall_frame(c.normal.unwrap_or([0.0, 0.0, 1.0]));
        let along = d[0] * fr.right[0] + d[2] * fr.right[2];
        self.travel += along;
        let moving = along.abs() > 1e-5;
        let span = FEEL_SHIMMY_SPAN;
        let stride = 2.0 * span;
        let mut out = [[0.0; 2]; 2];
        for s in SIDES {
            let g = shimmy_gait(
                self.travel,
                stride,
                if s == R { span / 2.0 } else { 1.5 * span },
                POSE_SHIMMY_REACH * span,
            );
            let sw = self.settled(s, &g, moving, dt);
            let at_lip = lerp(g.anchor, g.next, smooth(sw)) - self.travel;
            out[s] = [at_lip * H::GAIT_PX, -H::SHIMMY_LIFT * bump(sw)];
        }
        out
    }

    fn climb(&mut self, dt: f64, c: &HandsClimb, d: V3) -> Pair {
        let fr = wall_frame(c.normal.unwrap_or([0.0, 0.0, 1.0]));
        let a = d[0] * fr.right[0] + d[2] * fr.right[2];
        let u = d[1];
        let step = hypot2(a, u);
        if step > 1e-5 {
            let k = 1.0 - exp(-dt / H::WAY_TAU);
            self.travel_dir = [
                self.travel_dir[0] + (a / step - self.travel_dir[0]) * k,
                self.travel_dir[1] + (u / step - self.travel_dir[1]) * k,
            ];
            self.travel += step;
        }
        let moving = step > 1e-5;
        let [ta, tu] = self.travel_dir;
        let mut out = [[0.0; 2]; 2];
        for s in SIDES {
            let g = gait(self.travel, 2.0 * FEEL_REACH, if s == R { 0.0 } else { 0.5 }, POSE_CLIMB_DUTY);
            let sw = self.settled(s, &g, moving, dt);
            let rel = lerp(g.anchor - self.travel, g.next - self.travel, smooth(sw));
            out[s] = [ta * rel * H::GAIT_PX, -tu * rel * H::GAIT_PX];
        }
        out
    }

    fn land(&mut self, speed: f64) {
        if self.ring_armed {
            return;
        }
        self.ring_armed = true;
        self.ring_t = 0.0;
        self.ring_a = 0.5 + 0.5 * clamp01((POSE_SWING_BASE + POSE_SWING_PER_SPEED * speed) / POSE_SWING_MAX);
    }

    fn mv(&mut self, m: &HandsMove, c: &HandsClimb) -> Pair {
        let t = clamp01(m.t.unwrap_or(0.0));
        let start = self.move_start;
        let from = |s: usize| start.map_or([0.0, H::FROM_BELOW], |p| p[s]);
        let mut out = [[0.0; 2]; 2];
        match m.kind {
            MoveKind::Catch | MoveKind::Reach => {
                let k = smooth(t / 0.45);
                for s in SIDES {
                    out[s] = [lerp(from(s)[0], 0.0, k), lerp(from(s)[1], 0.0, k)];
                }
                if t >= 0.45 {
                    self.land(m.speed.unwrap_or(0.0));
                }
            }
            MoveKind::Leap => {
                let across = max(-1.0, min(1.0, move_across(m, self.move_normal, m.to) / H::LEAP_FULL));
                let push = smooth(t / 0.18);
                let reach = smooth((t - 0.18) / 0.62);
                let lead = across * H::LEAP_LEAD * bump((t - 0.18) / 0.62);
                for s in SIDES {
                    let f = from(s);
                    out[s] = if t < 0.18 {
                        [lerp(f[0], 0.0, push), lerp(f[1], H::LEAP_DROP, push)]
                    } else {
                        [lead, lerp(H::LEAP_DROP, 0.0, reach)]
                    };
                }
                if t >= 0.8 {
                    let way = match (m.to, m.from) {
                        (Some(a), Some(b)) => hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2]),
                        _ => 0.0,
                    };
                    self.land(if m.dur > 0.0 { way / m.dur } else { 0.0 });
                }
            }
            MoveKind::Mantle => {
                let split = clamp01(m.split.unwrap_or(0.5));
                let over = if t <= split { 0.0 } else { (t - split) / max(1e-6, 1.0 - split) };
                let rise = match (m.to, m.from) {
                    (Some(a), Some(b)) => a[1] - b[1],
                    _ => PARKOUR_HANG_DROP,
                };
                let edge = H::MANTLE_SINK * clamp01((PARKOUR_HANG_DROP - rise) / 1.2);
                let sink = H::MANTLE_SINK * clamp01(rise / PARKOUR_HANG_DROP) * smooth(t / max(1e-6, split));
                let take = if start.is_some() { 1.0 } else { smooth(t / max(0.08, split * 0.4)) };
                let press = smooth(over / 0.35);
                let let_go = if m.exit { smooth((over - 0.45) / 0.3) } else { smooth((over - 0.6) / 0.35) };
                for s in SIDES {
                    let lat = if s == R { 1.0 } else { -1.0 };
                    let f = from(s);
                    let y0 = if start.is_some() { f[1] } else { lerp(f[1], edge, take) };
                    let x0 = if start.is_some() { f[0] * (1.0 - smooth(t / max(1e-6, split))) } else { 0.0 };
                    out[s] = [x0 + lat * H::MANTLE_APART * press, y0 + sink + H::MANTLE_PRESS * press + OUT * let_go];
                }
            }
            MoveKind::Vault => {
                let plant = smooth(t / 0.12);
                let pass = smooth((t - 0.12) / 0.43);
                let let_go = smooth((t - 0.55) / 0.25);
                for s in SIDES {
                    let lat = if s == R { 1.0 } else { -1.0 };
                    let f = from(s);
                    out[s] = [
                        lerp(f[0], 0.0, plant) + lat * H::VAULT_APART * pass,
                        lerp(f[1], H::VAULT_PLANT, plant) + H::VAULT_SINK * pass + OUT * let_go,
                    ];
                }
            }
            MoveKind::Lower => {
                let on_edge = smooth((t - 0.04) / 0.22);
                let drop = smooth((t - 0.32) / 0.68);
                for s in SIDES {
                    let f = from(s);
                    out[s] =
                        [lerp(f[0], 0.0, on_edge) * (1.0 - drop), lerp(lerp(f[1], H::LOWER_LOW, on_edge), 0.0, drop)];
                }
            }
            MoveKind::Corner => {
                let way = match move_side(m, self.move_normal) {
                    w if w == 0.0 || w.is_nan() => 1.0,
                    w => w,
                };
                for s in SIDES {
                    let lead = (if s == R { 1.0 } else { -1.0 }) == way;
                    let k = if lead { smooth(t / 0.55) } else { smooth((t - 0.4) / 0.6) };
                    let f = from(s);
                    out[s] = [
                        lerp(f[0], 0.0, k) + way * H::CORNER_REACH * bump(k),
                        lerp(f[1], 0.0, k) - H::CORNER_LIFT * bump(k),
                    ];
                }
            }
            MoveKind::Wallrun => {
                let feet_y = c.feet.map(|f| f[1]);
                let rose = feet_y.unwrap_or(0.0) - m.from.map(|f| f[1]).or(feet_y).unwrap_or(0.0);
                let up = smooth((t - 0.55) / 0.4);
                let pumping = 1.0 - smooth((t - 0.55) / 0.3);
                for s in SIDES {
                    let f = from(s);
                    let pump = sin(PI * (rose / POSE_WALLRUN_STEP + if s == R { 0.0 } else { 0.5 })).abs() * pumping;
                    out[s] = [lerp(f[0], 0.0, up), lerp(f[1], 0.0, up) - H::WALLRUN_PUMP * pump];
                }
            }
        }
        out
    }
}
