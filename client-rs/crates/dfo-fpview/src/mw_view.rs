//! The view seam (src/player/mwView.js): one wheel and one frame for the two third-person bodies - the Morrowind rig
//! where it can stand, Eye Of The Beholder's sprite where it cannot - the holds the map, the spyglass and the travel
//! view put on the body, and the Spire's camera ease and shaft-ledge bias.
//!
//! The arm (src/combat/fpArm.js) is reached through [`ViewArm`]. The sprite body, its cart and the Morrowind 3D horse
//! under the saddle are the host's: their ticks are not driven from here.

use crate::eotb::camera::{CamState, EotbCamera, EyeIn, EyeOut, Raycast};
use crate::mw_camera::{MwCamera, MwEyeIn, FOCAL_HEIGHT, MAX_DISTANCE, PITCH_LIMIT};
use dfo_mw::fp_tables::MW_UNITS_PER_METER;
use dfo_mw::jsmath::{hypot, v8math};

pub const SPIRE_CAMERA_EASE_S: f64 = 0.25;
/// The sprite camera's free distance in the Spire: hypot(0.5, 2).
pub fn spire_eotb_full_m() -> f64 {
    hypot(&[0.5, 2.0])
}
pub const SPIRE_SHAFT_PITCH: f64 = (20.0 * std::f64::consts::PI) / 180.0;
pub const SPIRE_SHAFT_RISE_M: f64 = 1.0;
pub const SPIRE_SHAFT_EASE_S: f64 = 0.5;
pub fn spire_shaft_face_in() -> f64 {
    v8math::cos((60.0 * std::f64::consts::PI) / 180.0)
}
pub fn spire_shaft_face_out() -> f64 {
    v8math::cos((75.0 * std::f64::consts::PI) / 180.0)
}
pub const DRAGON_VIEW_REACH_M: f64 = 40.0;

/// The Spire's ease: in at once, out at most `full` every SPIRE_CAMERA_EASE_S, never past `want`.
pub fn spire_camera_ease(prev: Option<f64>, want: f64, full: f64, dt: f64) -> f64 {
    let Some(prev) = prev.filter(|p| p.is_finite()) else { return want };
    if !(want > prev) {
        return want;
    }
    let step = (full.max(want) * dt.max(0.0)) / SPIRE_CAMERA_EASE_S;
    want.min(prev + step)
}

/// Whether a look at `yaw` faces `way` ([x, z]), with the hysteresis of `was`.
pub fn spire_shaft_facing(way: [f64; 2], yaw: f64, was: bool) -> bool {
    let c = v8math::sin(yaw) * way[0] + v8math::cos(yaw) * way[1];
    c >= if was { spire_shaft_face_out() } else { spire_shaft_face_in() }
}

/// The bias this frame: the whole bias every SPIRE_SHAFT_EASE_S toward `want`; none under reduced motion.
pub fn spire_shaft_ease(prev: f64, want: f64, dt: f64, still: bool) -> f64 {
    if still {
        return 0.0;
    }
    let step = (SPIRE_SHAFT_PITCH * dt.max(0.0)) / SPIRE_SHAFT_EASE_S;
    if prev < want {
        want.min(prev + step)
    } else {
        want.max(prev - step)
    }
}

/// The breach client's word on a shaft's ledge: the way down (unit [x, z]) or none, and reduced motion.
#[derive(Clone, Copy, Debug, Default)]
pub struct ShaftWord {
    pub way: Option<[f64; 2]>,
    pub still: bool,
}

/// The Spire's camera state: the ease's last distance and the shaft's bias.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spire {
    cam_dist: Option<f64>,
    shaft_bias: f64,
    shaft_facing: bool,
}

impl Spire {
    /// The ease laid on a lane's eye in place; `on` the Spire holds the camera.
    pub fn camera_frame(&mut self, out: &mut EyeOut, on: bool, full: f64, dt: f64) {
        let Some(f) = out.focal.filter(|_| on && out.third_person && out.distance > 1e-6) else {
            self.cam_dist = None;
            return;
        };
        let d = spire_camera_ease(self.cam_dist, out.distance, full, dt);
        self.cam_dist = Some(d);
        if d < out.distance {
            let k = d / out.distance;
            out.eye = [f[0] + (out.eye[0] - f[0]) * k, f[1] + (out.eye[1] - f[1]) * k, f[2] + (out.eye[2] - f[2]) * k];
            out.distance = d;
        }
    }
    /// The frame's camera pitch over a shaft's ledge.
    pub fn shaft_pitch(&mut self, word: Option<ShaftWord>, pitch: f64, yaw: f64, dt: f64, third: bool) -> f64 {
        let Some(w) = word.filter(|_| third) else {
            self.shaft_bias = 0.0;
            self.shaft_facing = false;
            return pitch;
        };
        self.shaft_facing = w.way.is_some_and(|way| spire_shaft_facing(way, yaw, self.shaft_facing));
        self.shaft_bias =
            spire_shaft_ease(self.shaft_bias, if self.shaft_facing { SPIRE_SHAFT_PITCH } else { 0.0 }, dt, w.still);
        if self.shaft_bias > 0.0 {
            (-PITCH_LIMIT).max(pitch - self.shaft_bias)
        } else {
            pitch
        }
    }
    /// The pivot floor risen by the bias's share of SPIRE_SHAFT_RISE_M.
    pub fn shaft_pivot(&self, floor: Option<f64>, pivot_y: f64) -> Option<f64> {
        if !(self.shaft_bias > 0.0) {
            return floor;
        }
        Some(
            floor
                .unwrap_or(f64::NEG_INFINITY)
                .max(pivot_y + (SPIRE_SHAFT_RISE_M * self.shaft_bias) / SPIRE_SHAFT_PITCH),
        )
    }
    /// The camera's own forward while the bias is laid.
    pub fn shaft_look(&self, out: &mut EyeOut, yaw: f64, pitch: f64) {
        if self.shaft_bias > 0.0 && out.third_person && out.focal.is_some() {
            let cp = v8math::cos(pitch);
            out.look = Some([v8math::sin(yaw) * cp, v8math::sin(pitch), v8math::cos(yaw) * cp]);
        }
    }
    pub fn shaft_bias(&self) -> f64 {
        self.shaft_bias
    }
}

/// The browser wheel's delta to a click: up (negative) is +1, toward the body.
pub fn wheel_clicks(delta_y: f64) -> i32 {
    if delta_y < 0.0 {
        1
    } else if delta_y > 0.0 {
        -1
    } else {
        0
    }
}

/// The first-person arm as the seam asks it (src/combat/fpArm.js).
pub trait ViewArm {
    fn can_third_person(&self) -> bool;
    fn upper_body_ready(&self) -> bool;
    /// BEAST-SELF: the arm stands aside for a beast with no Morrowind body.
    fn standing_in(&self) -> bool;
    /// "first" or "third"; false when the body refuses.
    fn set_view_mode(&mut self, mode: &str) -> bool;
    fn race_height_scale(&self) -> f64;
    /// "combat", "swimming" or None.
    fn shoulder_stance(&self) -> Option<&'static str>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Eotb,
    Mw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Held {
    lane: Option<Lane>,
    changed: bool,
}

/// One frame's inputs to [`MwView::frame`].
pub struct FrameIn<'a> {
    pub fp_eye: [f64; 3],
    pub feet: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub dt: f64,
    pub height_scale: Option<f64>,
    pub raycast: Option<Raycast<'a>>,
    pub spherecast: Option<crate::mw_camera::Spherecast<'a>>,
    pub eye_override: Option<[f64; 3]>,
    pub sea_reach: f64,
    pub pivot_floor: Option<f64>,
    /// DRAGON-POV: the rider's seat over the feet (m), 0 off a dragon.
    pub dragon: f64,
    pub seated: bool,
    /// The camera's player state (riding, weapon ready, ...), the rig's word merged with the host's.
    pub state: CamState,
    /// The player's shoulder choice (uiPrefs mwShoulderCam).
    pub shoulder: &'a str,
    /// The Spire holds the camera; and its shaft-ledge word.
    pub spire_camera: bool,
    pub spire_shaft: Option<ShaftWord>,
}

/// The seam: the two cameras and the holds.
pub struct MwView {
    pub mw: MwCamera,
    pub eotb: EotbCamera,
    pub spire: Spire,
    pending_clicks: i32,
    held_third: Option<Held>,
    held_first: Option<Held>,
    mounted: bool,
    on_dragon: bool,
    bench_seated: bool,
    stand_in_was: bool,
    beast_in_sprite: bool,
    /// The mod's Enabled switch and the sprite body's readiness (setEotbBodyReady).
    pub eotb_enabled: bool,
    pub eotb_body_ready: bool,
}

impl Default for MwView {
    fn default() -> Self {
        Self {
            mw: MwCamera::new(),
            eotb: EotbCamera::new(),
            spire: Spire::default(),
            pending_clicks: 0,
            held_third: None,
            held_first: None,
            mounted: false,
            on_dragon: false,
            bench_seated: false,
            stand_in_was: false,
            beast_in_sprite: false,
            eotb_enabled: true,
            eotb_body_ready: false,
        }
    }
}

impl MwView {
    pub fn new() -> Self {
        Self::default()
    }

    /// Is Eye Of The Beholder the lane: no Morrowind third person, the mod on, its body drawable.
    pub fn eotb_lane(&self, arm: &dyn ViewArm) -> bool {
        !arm.can_third_person() && self.eotb_enabled && self.eotb_body_ready
    }

    fn stand_in_edge(&mut self, arm: &dyn ViewArm, fp_eye: [f64; 3], feet: [f64; 3], yaw: f64, pitch: f64) {
        let now = arm.standing_in();
        if now {
            self.beast_in_sprite = self.beast_in_sprite || self.eotb_lane(arm);
        }
        if now == self.stand_in_was {
            return;
        }
        self.stand_in_was = now;
        if now {
            self.beast_in_sprite = self.eotb_lane(arm);
            if !self.beast_in_sprite {
                return;
            }
            let third = self.mw.third_person();
            self.eotb.toggle_offset(false);
            self.eotb.eye(&EyeIn {
                fp_eye,
                feet,
                yaw,
                pitch,
                dt: 0.0,
                raycast: None,
                pivot_floor: None,
                state: CamState::default(),
            });
            if third {
                self.eotb.toggle_offset(true);
            }
            return;
        }
        if self.beast_in_sprite && !self.mounted {
            let fp = !self.eotb.third_person();
            self.mw.restore(Some(fp), Some(self.mw.base_distance()));
        }
        self.beast_in_sprite = false;
    }

    /// The frame's eye, for whichever body answers.
    pub fn frame(&mut self, arm: &mut dyn ViewArm, f: &FrameIn) -> EyeOut {
        let mut pivot_floor = f.pivot_floor;
        let mut sea_reach = f.sea_reach;
        if f.dragon > 0.0 {
            pivot_floor = pivot_floor.or(Some(f.feet[1] + f.dragon));
            if sea_reach == 0.0 || sea_reach.is_nan() {
                sea_reach = DRAGON_VIEW_REACH_M;
            }
        }
        self.stand_in_edge(arm, f.fp_eye, f.feet, f.yaw, f.pitch);
        self.bench_seated = f.seated;
        self.mw.set_sea_reach(sea_reach);
        self.eotb.set_sea_reach(sea_reach);
        let mut pitch = f.pitch;
        if self.eotb_lane(arm) {
            self.pending_clicks = 0;
            self.eotb.tick(&f.state);
            pitch = self.spire.shaft_pitch(f.spire_shaft, pitch, f.yaw, f.dt, self.eotb.third_person());
            let floor = self.spire.shaft_pivot(pivot_floor, f.fp_eye[1]);
            let mut out = self.eotb.eye(&EyeIn {
                fp_eye: f.fp_eye,
                feet: f.feet,
                yaw: f.yaw,
                pitch,
                dt: f.dt,
                raycast: f.raycast,
                pivot_floor: floor,
                state: f.state,
            });
            self.spire.camera_frame(&mut out, f.spire_camera, spire_eotb_full_m(), f.dt);
            self.spire.shaft_look(&mut out, f.yaw, pitch);
            if let Some(e) = f.eye_override {
                out.eye = e;
            }
            return out;
        }
        // shortcut: the Morrowind 3D horse under the saddle (COATS3D) is not ported; a rider is always held in the
        // head as RIDE-POV holds one with no horse rig. Port it with src/world/horseRig.js.
        self.on_dragon = f.dragon > 0.0;
        self.mounted = f.state.riding && !self.on_dragon;
        if self.mounted {
            self.mw_into_head(arm);
            self.pending_clicks = 0;
        }
        let was_third = self.mw.third_person();
        if self.pending_clicks != 0 {
            self.mw.wheel(self.pending_clicks, arm.upper_body_ready());
            self.pending_clicks = 0;
        }
        let height_scale = f.height_scale.unwrap_or_else(|| arm.race_height_scale());
        self.mw.update(arm.upper_body_ready());
        if self.on_dragon && !was_third && self.mw.third_person() {
            self.mw.restore(Some(false), Some(MAX_DISTANCE));
        }
        if self.mw.third_person() {
            if !arm.set_view_mode("third") {
                self.mw.restore(Some(true), Some(self.mw.base_distance()));
                arm.set_view_mode("first");
            }
        } else {
            arm.set_view_mode("first");
        }
        self.mw.set_shoulder(f.shoulder);
        self.mw.step_shoulder(f.dt, arm.shoulder_stance());
        pitch = self.spire.shaft_pitch(f.spire_shaft, pitch, f.yaw, f.dt, self.mw.third_person());
        let floor = self.spire.shaft_pivot(pivot_floor, f.feet[1] + (FOCAL_HEIGHT * height_scale) / MW_UNITS_PER_METER);
        let mut out = self.mw.eye(&MwEyeIn {
            fp_eye: f.fp_eye,
            feet: f.feet,
            yaw: f.yaw,
            pitch,
            height_scale,
            raycast: f.raycast,
            spherecast: f.spherecast,
            pivot_floor: floor,
        });
        self.spire.camera_frame(&mut out, f.spire_camera, self.mw.base_distance() / MW_UNITS_PER_METER, f.dt);
        self.spire.shaft_look(&mut out, f.yaw, pitch);
        if let Some(e) = f.eye_override {
            out.eye = e;
        }
        out
    }

    /// The wheel: the same notch to whichever body answers. Answers whether it was taken.
    pub fn wheel(&mut self, arm: &dyn ViewArm, delta_y: f64) -> bool {
        let clicks = wheel_clicks(delta_y);
        if clicks == 0 {
            return false;
        }
        if self.eotb_lane(arm) {
            return self.eotb.wheel(clicks);
        }
        if self.mw.mode() == "first" && clicks < 0 && (!arm.can_third_person() || self.mounted) {
            return false;
        }
        self.pending_clicks += clicks;
        true
    }
    pub fn pending_clicks(&self) -> i32 {
        self.pending_clicks
    }

    fn mw_into_head(&mut self, arm: &mut dyn ViewArm) -> bool {
        if !self.mw.third_person() {
            return false;
        }
        self.mw.restore(Some(true), Some(self.mw.base_distance()));
        arm.set_view_mode("first");
        true
    }

    /// MAP-POV: into the head now. Answers whether the view moved.
    pub fn first_person(&mut self, arm: &mut dyn ViewArm) -> bool {
        if let Some(h) = self.held_first.as_mut() {
            h.changed = false;
        }
        if self.eotb_lane(arm) {
            if !self.eotb.third_person() {
                return false;
            }
            self.eotb.toggle_offset(false);
            return true;
        }
        self.mw_into_head(arm)
    }

    pub fn can_toggle_perspective(&self, arm: &dyn ViewArm) -> bool {
        if self.held_third.is_some() || self.held_first.is_some() {
            return false;
        }
        if self.eotb_lane(arm) || self.mw.third_person() {
            return true;
        }
        arm.can_third_person() && !self.mounted
    }

    /// VIEW-TOGGLE: one press, the other view.
    pub fn toggle_perspective(&mut self, arm: &mut dyn ViewArm) -> bool {
        if !self.can_toggle_perspective(arm) {
            return false;
        }
        if self.eotb_lane(arm) {
            let t = self.eotb.third_person();
            self.eotb.toggle_offset(!t);
            return true;
        }
        if self.mw.third_person() {
            return self.mw_into_head(arm);
        }
        self.mw.restore(Some(false), Some(self.mw.base_distance()));
        arm.set_view_mode("third");
        true
    }

    /// TV1: the body held out of the head for the travel view, and handed back.
    pub fn hold_third(&mut self, arm: &mut dyn ViewArm, on: bool) -> bool {
        if on {
            if let Some(h) = self.held_third {
                return h.lane.is_some();
            }
            if self.held_first.is_some() {
                self.hold_first(arm, false);
            }
            if self.eotb_lane(arm) {
                let was = self.eotb.third_person();
                if !was {
                    self.eotb.toggle_offset(true);
                }
                self.held_third = Some(Held { lane: Some(Lane::Eotb), changed: !was });
                return true;
            }
            if arm.can_third_person() && !self.mounted {
                let was = self.mw.third_person();
                if !was {
                    self.mw.restore(Some(false), Some(self.mw.base_distance()));
                    arm.set_view_mode("third");
                }
                self.held_third = Some(Held { lane: Some(Lane::Mw), changed: !was });
                return true;
            }
            self.held_third = Some(Held { lane: None, changed: false });
            return false;
        }
        let Some(h) = self.held_third.take() else { return false };
        if h.changed && h.lane == Some(Lane::Eotb) && self.eotb.third_person() {
            self.eotb.toggle_offset(false);
        } else if h.changed && h.lane == Some(Lane::Mw) {
            self.mw_into_head(arm);
        }
        true
    }

    /// SPYGLASS: the body held in the head, and handed back.
    pub fn hold_first(&mut self, arm: &mut dyn ViewArm, on: bool) -> bool {
        if on {
            if self.held_first.is_some() {
                return true;
            }
            if self.held_third.is_some() {
                return false;
            }
            let lane = if self.eotb_lane(arm) { Lane::Eotb } else { Lane::Mw };
            let changed = self.first_person(arm);
            self.held_first = Some(Held { lane: Some(lane), changed });
            return true;
        }
        let Some(h) = self.held_first.take() else { return false };
        if h.changed {
            self.toggle_perspective(arm);
        }
        true
    }

    pub fn held_first(&self) -> bool {
        self.held_first.is_some()
    }
    /// None: no hold; Some(None): held with no body to show.
    pub fn held_third(&self) -> Option<Option<Lane>> {
        self.held_third.map(|h| h.lane)
    }
    pub fn hold_changed(&self) -> bool {
        self.held_third.is_some_and(|h| h.changed)
    }
    pub fn third_person(&self, arm: &dyn ViewArm) -> bool {
        self.held_third.is_some()
            || if self.eotb_lane(arm) {
                self.eotb.third_person()
            } else {
                arm.can_third_person() && self.mw.third_person()
            }
    }
    /// The camera a save records: never the view a hold borrowed.
    pub fn save_camera(&self) -> crate::mw_camera::MwCameraPose {
        let s = self.mw.state();
        if self.held_first.is_some_and(|h| h.changed && h.lane == Some(Lane::Mw)) {
            return crate::mw_camera::MwCameraPose { first_person: false, ..s };
        }
        if self.held_third.is_some_and(|h| h.changed && h.lane == Some(Lane::Mw)) {
            return crate::mw_camera::MwCameraPose { first_person: true, ..s };
        }
        s
    }
    /// A door's transition rows, on the sprite lane only.
    pub fn transition(&mut self, arm: &dyn ViewArm, kind: &str) -> bool {
        if !self.eotb_lane(arm) {
            return false;
        }
        let decides = self.eotb.transition_decides(kind);
        if let Some(h) = self.held_third.as_mut().filter(|h| h.lane == Some(Lane::Eotb) && decides) {
            h.changed = false;
        }
        if let Some(h) = self.held_first.as_mut().filter(|h| h.lane == Some(Lane::Eotb) && decides) {
            h.changed = false;
        }
        self.eotb.transition(kind);
        true
    }
    pub fn load_pose(&mut self, pose: Option<crate::mw_camera::MwCameraPose>, inside: bool) {
        self.held_first = None;
        if let Some(p) = pose {
            self.mw.restore(Some(p.first_person), Some(p.base_distance));
        }
        self.eotb.on_load(inside);
    }
    pub fn new_game(&mut self, inside: bool) {
        self.held_first = None;
        self.eotb.on_new_game(inside);
    }
    /// What the first-person surfaces hide: everything under the travel view's hold; on the Morrowind lane in third
    /// person, and on a wagon's bench, the first-person horse. `sprite_hides` the sprite body's own (eotbBody hides).
    pub fn hides(&self, arm: &dyn ViewArm, sprite_hides: [bool; 3]) -> [bool; 3] {
        if self.held_third.is_some() {
            return [true; 3];
        }
        let lane = self.eotb_lane(arm);
        let h = if lane { sprite_hides } else { [false; 3] };
        if (!lane && self.mw.third_person()) || self.bench_seated {
            return [h[0], true, h[2]];
        }
        h
    }
}
