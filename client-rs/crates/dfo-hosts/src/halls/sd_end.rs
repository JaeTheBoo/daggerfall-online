//! src/scenes/superDungeon/sdEnd.js: an Abyss Dungeon's end, the Rift and the Return, as the hall sees them.
//!
//! - The Rift: a brass astrolabe on its edge. Its outer gear ticks a tooth a second on the realm's clock, its hour-ring
//!   ratchets an hour back on each toll of its bell, its studs count how long its Hour stands, its iris's aperture is
//!   its state (dfo-scene `sd::dungeon::rift_look`), three shards orbit it. Its light, its halo, its window and the
//!   light on the floor are read off the same numbers.
//! - The Return: a pale arch beside it, its keystone's hand ticking forward; in the Hour, the way home, which rises and
//!   assembles in its parts where the Remnant fell and is pressed alone.
//! - The step into either (the feet entering it this frame, forgotten across a gap or a jump) and the press, handed to
//!   the host as a [`Step`]; the host's answer comes back through [`SdEnd::answer_rift`].
//!
//! Meshes come from dfo-scene `sd::rift`; this holds where they stand. Whether a step is taken is the server's.

use dfo_events::super_dungeon::sound::RIFT_BELL_SECONDS;
use dfo_scene::sd::dungeon::{
    in_sd_portal, RiftLook, SD_RETURN_REACH_M, SD_RETURN_SIZE, SD_RIFT_OPEN_LOOK, SD_RIFT_REACH_M,
};
use dfo_scene::sd::look::{SD_LIGHT, SD_TICK_EASE_S};
use dfo_scene::sd::rift::{
    return_dial_at, return_spring_at, rift_centre_y, SD_RETURN_ARCH, SD_RIFT_PARTS, SD_RIFT_STUDS,
};
use std::f64::consts::PI;

use super::remnant_rig::{mul4, M4};

/// The way home's words: its plaque, what is said as it carries a player out, and as it rises.
pub const SD_HOME_TITLE: &str = "The Way Home";
pub const SD_HOME_TO: &str = "To the Abyss Dungeon's door";
pub const SD_HOME_TAKEN: &str = "The way home carries you out of the Hour, to the Abyss Dungeon's door.";
pub const SD_HOME_RISES: &str = "The way home stands open.";
/// src/world/superDungeon/sdDungeon.js SD_END_TEXT: the Rift's and the Return's plaques.
pub const SD_END_RIFT: &str = "The Rift";
pub const SD_END_RIFT_TO: &str = "To the Shattered Hour";
pub const SD_END_RET: &str = "The Return";
pub const SD_END_RET_TO: &str = "To the way in";
/// How long the way home takes to rise (ms), and how long after it began it is still said and tolled.
pub const SD_HOME_RISE_MS: f64 = 1500.0;
pub const SD_HOME_SAY_MS: f64 = SD_HOME_RISE_MS + 1000.0;
/// The way home's size in the Hour over the Hollow's Return's.
pub const SD_HOME_SCALE: f64 = 1.5;
/// Its parts' windows through the rise (shares of SD_HOME_RISE_MS): the jambs, the lancet's halves, the keystone; the
/// halves' swing (rad) and the keystone's drop (m).
pub const ASSEMBLY_JAMBS: [f64; 2] = [0.0, 0.45];
pub const ASSEMBLY_ARCHES: [f64; 2] = [0.3, 0.75];
pub const ASSEMBLY_KEY: [f64; 2] = [0.65, 0.95];
pub const ASSEMBLY_SWING: f64 = 1.2;
pub const ASSEMBLY_DROP: f64 = 1.2;
/// The keys the activation ray stands them under.
pub const SD_RIFT_KEY: &str = "sdrift:0";
pub const SD_RETURN_KEY: &str = "sdreturn:0";
/// A step forgotten across a gap (ms) or a jump (m).
pub const SD_STEP_GAP_MS: f64 = 2000.0;
pub const SD_STEP_JUMP_M: f64 = 1.5;
/// How often a Rift standing without its bell asks for it again (ms).
pub const SD_BELL_ASK_MS: f64 = 1000.0;
/// The iris's ease (s); the hour-ring's jolt (s) and overshoot; the way back's exhale (ms); the toll's swell and fade
/// (s); a refusal's ember (s); a step's ripple (s); the reveal's ask (ms), reach (m) and flare (s).
pub const SD_IRIS_EASE_S: f64 = 0.6;
pub const SD_RATCHET_S: f64 = 0.25;
pub const SD_RATCHET_OVER: f64 = 0.08;
pub const SD_EXHALE_MS: f64 = 1200.0;
pub const SD_TOLL_SWELL: f64 = 0.15;
pub const SD_TOLL_FADE_S: f64 = 1.2;
pub const SD_REFUSE_S: f64 = 1.0;
pub const SD_RIPPLE_S: f64 = 1.5;
pub const SD_REVEAL_ASK_MS: f64 = 250.0;
pub const SD_REVEAL_M: f64 = 30.0;
pub const SD_REVEAL_S: f64 = 0.6;
/// The hand-plate stays alight this long after the ray last found the Return (ms).
pub const SD_PLATE_HOLD_MS: f64 = 150.0;
/// How far either side of its plane the Rift is pressed (m).
pub const SD_RIFT_PRESS_M: f64 = 0.35;
/// The Rift's light: ahead of its face (a share of its size), its reach (its size's times, at most max_reach), its
/// gain; the Return's moon and reach; the way home's column while it assembles.
pub const LIGHT_AHEAD: f64 = 0.55;
pub const LIGHT_REACH: f64 = 3.0;
pub const LIGHT_MAX_REACH: f64 = 21.0;
pub const LIGHT_GAIN: f64 = 0.8;
pub const LIGHT_RET: f64 = 0.6;
pub const LIGHT_RET_REACH: f64 = 4.5;
pub const LIGHT_COLUMN: f64 = 1.4;
/// src/player/activate.js RAY_DISTANCE and DEFAULT_ACTIVATION_DISTANCE.
pub const RAY_DISTANCE: f64 = 3072.0 * 0.025;
pub const DEFAULT_ACTIVATION_DISTANCE: f64 = 128.0 * 0.025;

type V3 = [f64; 3];
const ID: M4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
fn t_m(x: f64, y: f64, z: f64) -> M4 {
    let mut m = ID;
    m[12] = x;
    m[13] = y;
    m[14] = z;
    m
}
/// About y, taking +z to (sin a, 0, cos a).
fn ry(a: f64) -> M4 {
    let (c, s) = (a.cos(), a.sin());
    [c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0]
}
/// About z, clockwise as the front (-z) sees it.
fn rz(a: f64) -> M4 {
    let (c, s) = (a.cos(), a.sin());
    [c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
}
fn rx(a: f64) -> M4 {
    let (c, s) = (a.cos(), a.sin());
    [1.0, 0.0, 0.0, 0.0, 0.0, c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0]
}
/// base * T(0, cy, 0) * Rz(theta): a part turned about the ring's centre.
fn about(base: &M4, cy: f64, theta: f64) -> M4 {
    mul4(&mul4(base, &t_m(0.0, cy, 0.0)), &rz(theta))
}
/// A share `k` of the rise through window `w`, eased.
fn stage(k: f64, w: [f64; 2]) -> f64 {
    let c = clamp01((k - w[0]) / (w[1] - w[0]));
    c * c * (3.0 - 2.0 * c)
}
fn tone_color(tone: &str, hollow: bool) -> [f64; 3] {
    match tone {
        "red" => SD_LIGHT.red,
        "ember" => SD_LIGHT.ember,
        _ if hollow => SD_LIGHT.moon,
        _ => SD_LIGHT.gold,
    }
}
fn tint(c: [f64; 3], g: f64) -> [f64; 3] {
    [c[0] * g, c[1] * g, c[2] * g]
}

/// What the host is handed: the feet stepped into the Rift or the Return this frame (or a press on either).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Rift,
    Return,
}

/// A sound the end asks of dfo-audio: the Rift's bell looped where it stands (dfo-events `super_dungeon::sound`), or
/// one toll of it a fourth higher (the reveal, the way home rising).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EndSound {
    StartBell(V3),
    Toll(V3),
    StopBell,
}

/// A press target for the activation ray: its key, a world box and, for the Rift, the box turned with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub key: String,
    pub min: V3,
    pub max: V3,
    /// The Rift's own box: its stand's matrix and its extent in that frame (min xyz, max xyz).
    pub obb: Option<(M4, [f64; 6])>,
    pub yields: bool,
    pub distance: f64,
    pub reach: f64,
}

/// The Rift as stood: its matrices this frame and the numbers its look reads.
#[derive(Clone, Debug)]
pub struct Rift {
    pub at: V3,
    pub size: f64,
    pub face: V3,
    pub yaw: f64,
    pub cy: f64,
    /// The stand (foot, turned to face) and the ring's centre over it.
    pub base: M4,
    pub centre: M4,
    /// The world's directions into the ring's frame.
    pub to_local: [f64; 9],
    /// The floor light's edge along eight bearings, and the farthest.
    pub radii: [f64; 8],
    pub reach: f64,
    pub gear: M4,
    pub ring: M4,
    pub shards: [M4; 3],
    /// The studs lit and going as the look says them: the mesh is rebuilt when these change, with dfo-scene
    /// `build_rift_studs(size, lit.min(SD_RIFT_STUDS), ember.min(SD_RIFT_STUDS - lit))` (see [`stud_counts`]).
    pub studs: (u32, u32),
    pub studs_changed: bool,
    /// The iris's aperture now; true on a frame its vertices moved (dfo-scene `iris_positions`).
    pub aperture: f64,
    pub iris_moved: bool,
    /// The brass's tone ("cold" and "red" swap the lit atlas; anything else wears it).
    pub tone: &'static str,
    pub gear_angle: f64,
    pub ring_angle: f64,
    pub hollow: bool,
    turn: f64,
    iris_t: f64,
    toll_at: f64,
    tolls: f64,
    ring0: f64,
    reveal_at: f64,
    revealed: bool,
    reveal_ask_at: f64,
    refused_at: f64,
    stepped_at: f64,
    exhale_at: f64,
}

/// The Return (or the way home) as stood.
#[derive(Clone, Debug)]
pub struct Return {
    pub at: V3,
    pub yaw: f64,
    pub scale: f64,
    pub base: M4,
    pub window: M4,
    pub hand: M4,
    /// The way home's five parts (jambs, the lancet's halves, the keystone) while it assembles, else None.
    pub parts: Option<[M4; 5]>,
    /// Whether the parts show (the whole hidden) this frame, and the hand.
    pub parts_shown: bool,
    pub hand_shown: bool,
    /// The hand-plate alight (the ray found it a moment ago).
    pub plate_lit: bool,
    /// Its foot as far as it has risen (the jambs', while it assembles).
    pub lift: f64,
    /// Whether it stands whole.
    pub up: bool,
    hover_at: f64,
    rises_at: f64,
    pressed: bool,
}

/// The window, the floor light and the Bay's window as the pass draws them (src/render/superDungeon/sdRiftPass.js).
#[derive(Clone, Debug, PartialEq)]
pub struct EndLook {
    pub window: Option<RiftWindow>,
    pub floor: Option<RiftFloor>,
    pub bay: Option<BayWindow>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RiftWindow {
    pub model: M4,
    pub to_local: [f64; 9],
    pub radius: f64,
    pub light: f64,
    pub ember: f64,
    /// The step's ripple: on (0/1) and its seconds.
    pub ripple: [f64; 2],
    pub hollow: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RiftFloor {
    pub model: M4,
    pub reach: f64,
    pub radii: [f64; 8],
    pub crater: f64,
    pub gear: f64,
    pub pulse: f64,
    pub color: [f64; 3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct BayWindow {
    pub model: M4,
    pub hour: f64,
    pub clouds: f64,
    pub fade: f64,
}
/// A halo (src/render/superDungeon/sdHalo.js) or a light: where, how big or how far, its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub at: V3,
    pub size: f64,
    pub color: [f64; 3],
}

/// An end's options: the Rift's press key and plaque, whether it is walked into, whether its press yields.
#[derive(Clone, Debug)]
pub struct EndOptions {
    pub rift_key: String,
    pub rift_title: String,
    pub rift_to: String,
    pub ret_title: String,
    pub ret_to: String,
    pub walk_in: bool,
    pub rift_yields: bool,
}
impl Default for EndOptions {
    fn default() -> Self {
        Self {
            rift_key: SD_RIFT_KEY.into(),
            rift_title: SD_END_RIFT.into(),
            rift_to: SD_END_RIFT_TO.into(),
            ret_title: SD_END_RET.into(),
            ret_to: SD_END_RET_TO.into(),
            walk_in: true,
            rift_yields: false,
        }
    }
}

/// An Abyss Dungeon's end on this screen.
pub struct SdEnd {
    pub opts: EndOptions,
    pub rift: Option<Rift>,
    pub ret: Option<Return>,
    bell: bool,
    bell_asked_at: f64,
    bell_at: f64,
    was_rift: Option<bool>,
    was_ret: Option<bool>,
    last: Option<(V3, f64)>,
    sounds: Vec<EndSound>,
}

impl SdEnd {
    pub fn new(opts: EndOptions) -> Self {
        Self {
            opts,
            rift: None,
            ret: None,
            bell: false,
            bell_asked_at: f64::NEG_INFINITY,
            bell_at: f64::NEG_INFINITY,
            was_rift: None,
            was_ret: None,
            last: None,
            sounds: Vec::new(),
        }
    }

    /// The sounds asked since the last call.
    pub fn take_sounds(&mut self) -> Vec<EndSound> {
        std::mem::take(&mut self.sounds)
    }
    /// dfo-audio answers a StartBell: whether the bell now sounds (its loop's start, for the ring's tolls).
    pub fn bell_started(&mut self, ok: bool, t: f64) {
        self.bell = ok;
        if ok {
            self.bell_at = t;
        }
    }

    fn ask_bell(&mut self, t: f64) {
        if let Some(r) = &self.rift {
            self.sounds.push(EndSound::StartBell([r.at[0], r.at[1] + r.cy, r.at[2]]));
        }
        self.bell_asked_at = t;
    }

    /// Stand the Rift (its foot, size and face) and the Return at `ret_at`, once. `ray` is the collider's clear distance
    /// (origin, direction, max), which finds the floor light's edge. `hollow`: the way back seen from the Hour.
    #[allow(clippy::too_many_arguments)]
    pub fn stand(
        &mut self,
        t: f64,
        at: V3,
        size: f64,
        face: Option<V3>,
        ret_at: Option<V3>,
        ray: &dyn Fn(V3, V3, f64) -> Option<f64>,
        hollow: bool,
    ) -> bool {
        if self.rift.is_some() {
            return false;
        }
        let face = face.unwrap_or([0.0, 0.0, 1.0]);
        let yaw = face[0].atan2(face[2]);
        let cy = rift_centre_y(size);
        let base = mul4(&t_m(at[0], at[1], at[2]), &ry(yaw));
        let centre = mul4(&base, &t_m(0.0, cy, 0.0));
        let (c, s) = (yaw.cos(), yaw.sin());
        let r = size / 2.0;
        let mut radii = [0.0; 8];
        for (k, rad) in radii.iter_mut().enumerate() {
            let a = (k as f64 / 8.0) * PI * 2.0;
            let (lx, lz) = (a.cos(), a.sin());
            let dir = [lx * c + lz * s, 0.0, -lx * s + lz * c];
            let d = ray([at[0], at[1] + 0.3, at[2]], dir, 3.0 * size);
            *rad = (r * 0.95).max((3.0 * size).min(d.map_or(1.6 * size, |d| d - 0.1)));
        }
        self.rift = Some(Rift {
            at,
            size,
            face,
            yaw,
            cy,
            base,
            centre,
            to_local: [c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c],
            radii,
            reach: radii.iter().copied().fold(0.0, f64::max),
            gear: centre,
            ring: centre,
            shards: [centre; 3],
            studs: (u32::MAX, u32::MAX),
            studs_changed: false,
            aperture: SD_RIFT_OPEN_LOOK.aperture,
            iris_moved: false,
            tone: "",
            gear_angle: 0.0,
            ring_angle: 0.0,
            hollow,
            turn: if hollow { -1.0 } else { 1.0 },
            iris_t: t,
            toll_at: f64::NEG_INFINITY,
            tolls: 0.0,
            ring0: 0.0,
            reveal_at: f64::NEG_INFINITY,
            revealed: false,
            reveal_ask_at: 0.0,
            refused_at: f64::NEG_INFINITY,
            stepped_at: f64::NEG_INFINITY,
            exhale_at: f64::NEG_INFINITY,
        });
        if let Some(p) = ret_at {
            self.ret = Some(stand_ret(p, yaw, 1.0, false, f64::NEG_INFINITY, false));
        }
        self.ask_bell(t);
        true
    }

    /// The way home stood alone where the Remnant fell, pressed alone; `age` how long ago it began to rise (ms).
    pub fn stand_return(&mut self, t: f64, at: V3, age: f64, yaw: f64, scale: Option<f64>) -> bool {
        if self.ret.is_some() {
            return false;
        }
        let ago = if age.is_finite() { age.max(0.0) } else { f64::INFINITY };
        let scale = scale.unwrap_or(if self.rift.as_ref().is_some_and(|r| r.hollow) { SD_HOME_SCALE } else { 1.0 });
        self.ret = Some(stand_ret(at, yaw, scale, ago < SD_HOME_RISE_MS, t - ago, true));
        self.was_ret = None;
        if ago < SD_HOME_SAY_MS {
            self.sounds.push(EndSound::Toll([at[0], at[1] + SD_RETURN_SIZE.1 / 2.0, at[2]]));
        }
        true
    }

    /// The Return goes out for good (the boss fell); its press target drops at once.
    pub fn return_out(&mut self) {
        self.ret = None;
        self.was_ret = None;
    }

    /// What the hall sees happen: a refused press, a step through, an arrival through the way back.
    pub fn pulse(&mut self, kind: &str, t: f64) {
        let Some(r) = &mut self.rift else { return };
        match kind {
            "refused" => r.refused_at = t,
            "step" => r.stepped_at = t,
            "exhale" => r.exhale_at = t,
            _ => {}
        }
    }

    /// The host's answer to a Rift step or press: Some(true) taken (or nothing said), Some(false) not taken (a step
    /// under way: the walk-in stays armed), None no answer. A taken step ripples the window, or refuses by the look.
    pub fn answer_rift(&mut self, took: Option<bool>, look: &RiftLook, t: f64) {
        if took == Some(false) {
            self.was_rift = Some(false);
        }
        if took.is_some_and(|x| x) {
            self.pulse(if look.state == "open" { "step" } else { "refused" }, t);
        }
    }

    /// One frame at `t` (ms): the parts turned and the light read; the step into either. `clock` the realm's anchored
    /// seconds (None: `t`'s), `eye` and `ray` ask the reveal.
    pub fn frame(
        &mut self,
        t: f64,
        clock: Option<f64>,
        look: &RiftLook,
        feet: Option<V3>,
        eye: Option<V3>,
        ray: &dyn Fn(V3, V3, f64) -> Option<f64>,
    ) -> Option<Step> {
        if self.rift.is_some() && !self.bell && t - self.bell_asked_at >= SD_BELL_ASK_MS {
            self.ask_bell(t);
        }
        if self.rift.is_some() {
            self.frame_rift(t, clock.unwrap_or(t / 1000.0), look, eye, ray);
        }
        if let Some(r) = &mut self.ret {
            frame_ret(r, t);
        }
        let Some(feet) = feet else {
            self.was_rift = None;
            self.was_ret = None;
            self.last = None;
            return None;
        };
        let gap = match self.last {
            None => true,
            Some((p, at)) => {
                let (dx, dy, dz) = (feet[0] - p[0], feet[1] - p[1], feet[2] - p[2]);
                t - at > SD_STEP_GAP_MS || dx * dx + dy * dy + dz * dz > SD_STEP_JUMP_M * SD_STEP_JUMP_M
            }
        };
        self.last = Some((feet, t));
        let in_rift = self
            .rift
            .as_ref()
            .is_some_and(|r| self.opts.walk_in && in_sd_portal(feet, r.at, SD_RIFT_REACH_M.min(r.size / 4.0), r.size));
        let in_ret = self
            .ret
            .as_ref()
            .is_some_and(|r| !r.pressed && in_sd_portal(feet, r.at, SD_RETURN_REACH_M, SD_RETURN_SIZE.1));
        let entered_rift = in_rift && self.was_rift == Some(false) && !gap;
        let entered_ret = in_ret && self.was_ret == Some(false) && !gap;
        self.was_rift = Some(in_rift);
        self.was_ret = Some(in_ret);
        if entered_rift {
            Some(Step::Rift)
        } else if entered_ret {
            Some(Step::Return)
        } else {
            None
        }
    }

    fn frame_rift(&mut self, t: f64, s: f64, l: &RiftLook, eye: Option<V3>, ray: &dyn Fn(V3, V3, f64) -> Option<f64>) {
        let bell_at = self.bell_at;
        let r = self.rift.as_mut().expect("stood");
        let pitch = (PI * 2.0) / SD_RIFT_PARTS.teeth as f64;
        let refused = (t - r.refused_at) / 1000.0;
        let jerk = if (0.0..0.3).contains(&refused) { -pitch * (1.0 - refused / 0.3) } else { 0.0 };
        let sx = s * l.tick_hz;
        let si = sx.floor();
        let se = 1f64.min((sx - si) / SD_TICK_EASE_S);
        r.gear_angle = (if l.tick_hz > 0.0 { (si + se * se * (3.0 - 2.0 * se)) * pitch + jerk } else { jerk }) * r.turn;
        r.gear = about(&r.base, r.cy, r.gear_angle);
        // the hour-ring: an hour back on each toll of its bell, a jolt with a small overshoot
        let since = if bell_at.is_finite() { (t - bell_at) / 1000.0 - 0.05 } else { s };
        let tolls = (since / RIFT_BELL_SECONDS).floor();
        let into = since - tolls * RIFT_BELL_SECONDS;
        if l.tick_hz > 0.0 && tolls != r.tolls {
            r.tolls = tolls;
            r.toll_at = t - into * 1000.0;
        }
        let e = clamp01(into / SD_RATCHET_S);
        let jolt = if e < 1.0 { 1.0 - (1.0 - e) * (1.0 - e) * (1.0 + SD_RATCHET_OVER * 6.0 * e) } else { 1.0 };
        if l.tick_hz > 0.0 {
            r.ring0 = -(tolls - 1.0 + jolt) * (PI / 6.0) * r.turn;
        }
        let ex = (t - r.exhale_at) / SD_EXHALE_MS;
        let xe = if ex > 0.0 && ex < 1.0 { ex * ex * (3.0 - 2.0 * ex) } else { 0.0 };
        r.ring_angle = r.ring0 - xe * PI * 2.0 * r.turn;
        r.ring = about(&r.base, r.cy, r.ring_angle);
        // the studs, rebuilt only as their counts change
        r.studs_changed = (l.studs, l.ember) != r.studs;
        if r.studs_changed {
            r.studs = (l.studs, l.ember);
        }
        // the iris, eased to its state's aperture
        r.iris_moved = false;
        if (r.aperture - l.aperture).abs() > 1e-4 {
            let dt = 0.1f64.min(0f64.max((t - r.iris_t) / 1000.0));
            let step = dt / SD_IRIS_EASE_S;
            r.aperture = if (l.aperture - r.aperture).abs() <= step {
                l.aperture
            } else {
                r.aperture + (l.aperture - r.aperture).signum() * step
            };
            r.iris_moved = true;
        }
        r.iris_t = t;
        // the shards: orbiting the rim on tilted paths, tumbling
        let orbit = (SD_RIFT_PARTS.shard_orbit * r.size) / 2.0;
        for (k, m) in r.shards.iter_mut().enumerate() {
            let kf = k as f64;
            let spin = s * (0.05 + 0.02 * kf) * if k == 1 { -1.0 } else { 1.0 } * PI * 2.0 + (kf * PI * 2.0) / 3.0;
            *m = mul4(
                &mul4(&mul4(&mul4(&r.centre, &rx((kf - 1.0) * 0.42)), &rz(spin)), &t_m(0.0, orbit, 0.0)),
                &rx(s * (0.6 + 0.2 * kf)),
            );
        }
        r.tone = l.tone;
        // the reveal: the first clear sight of it, once a visit, tolled
        if !r.hollow && !r.revealed && t >= r.reveal_ask_at && l.state == "open" {
            if let Some(eye) = eye {
                r.reveal_ask_at = t + SD_REVEAL_ASK_MS;
                let (dx, dy, dz) = (r.at[0] - eye[0], r.at[1] + r.cy - eye[1], r.at[2] - eye[2]);
                let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                if dist < SD_REVEAL_M && dist > 1.0 {
                    let hit = ray(eye, [dx / dist, dy / dist, dz / dist], dist);
                    if hit.is_none_or(|h| h >= dist - r.size * 0.6) {
                        r.revealed = true;
                        r.reveal_at = t;
                        self.sounds.push(EndSound::Toll([r.at[0], r.at[1] + r.cy, r.at[2]]));
                    }
                }
            }
        }
    }

    /// The press targets, as either stands or goes.
    pub fn targets(&self) -> Vec<Target> {
        let mut out = Vec::new();
        if let Some(r) = &self.rift {
            let rr = r.size / 2.0;
            let top = r.cy + rr;
            let d = SD_RIFT_PRESS_M;
            let b = &r.base;
            let hx = b[0].abs() * rr + b[8].abs() * d;
            let hz = b[2].abs() * rr + b[10].abs() * d;
            out.push(Target {
                key: self.opts.rift_key.clone(),
                min: [r.at[0] - hx, r.at[1], r.at[2] - hz],
                max: [r.at[0] + hx, r.at[1] + top, r.at[2] + hz],
                obb: Some((r.base, [-rr, 0.0, -d, rr, top, d])),
                yields: self.opts.rift_yields,
                distance: RAY_DISTANCE,
                reach: DEFAULT_ACTIVATION_DISTANCE,
            });
        }
        if let Some(r) = &self.ret {
            let half = (SD_RETURN_SIZE.0 / 2.0) * r.scale;
            out.push(Target {
                key: SD_RETURN_KEY.into(),
                min: [r.at[0] - half, r.at[1], r.at[2] - half],
                max: [r.at[0] + half, r.at[1] + SD_RETURN_SIZE.1 * r.scale, r.at[2] + half],
                obb: None,
                yields: false,
                distance: RAY_DISTANCE,
                reach: DEFAULT_ACTIVATION_DISTANCE,
            });
        }
        out
    }

    /// The plaque's words for `key`: its title and rows (`count` the Rift's second row, how long its Hour stands). A
    /// Return found by the ray lights its hand-plate.
    pub fn hover_name(&mut self, key: &str, count: Option<&str>, t: f64) -> Option<(String, Vec<String>)> {
        if key == self.opts.rift_key && self.rift.is_some() {
            let mut subs = vec![self.opts.rift_to.clone()];
            subs.extend(count.map(str::to_owned));
            return Some((self.opts.rift_title.clone(), subs));
        }
        if key == SD_RETURN_KEY {
            if let Some(r) = &mut self.ret {
                r.hover_at = t;
                return Some((self.opts.ret_title.clone(), vec![self.opts.ret_to.clone()]));
            }
        }
        None
    }

    /// A press on either: the step it hands the host (a Rift press's answer comes back through `answer_rift`).
    pub fn press(&self, key: &str) -> Option<Step> {
        if key == self.opts.rift_key && self.rift.is_some() {
            Some(Step::Rift)
        } else if key == SD_RETURN_KEY && self.ret.is_some() {
            Some(Step::Return)
        } else {
            None
        }
    }

    fn light_now(&self, l: &RiftLook, t: f64) -> f64 {
        let Some(r) = &self.rift else { return 0.0 };
        let since_toll = if r.toll_at.is_finite() { (t - r.toll_at) / 1000.0 } else { f64::INFINITY };
        let swell = if since_toll < SD_TOLL_FADE_S { SD_TOLL_SWELL * (1.0 - since_toll / SD_TOLL_FADE_S) } else { 0.0 };
        let since_reveal = (t - r.reveal_at) / 1000.0;
        let flare =
            if (0.0..SD_REVEAL_S).contains(&since_reveal) { 0.6 * (1.0 - since_reveal / SD_REVEAL_S) } else { 0.0 };
        l.light * (1.0 + swell + flare)
    }

    /// What the window pass draws: the Rift's window (when the Hour's sky is there to show, or it is the way back),
    /// its floor light, the Return's window home at the world's `hour`.
    pub fn look(&self, l: &RiftLook, t: f64, has_sky: bool, hour: f64) -> Option<EndLook> {
        if self.rift.is_none() && self.ret.is_none() {
            return None;
        }
        let mut out = EndLook { window: None, floor: None, bay: None };
        if let Some(r) = &self.rift {
            let light = self.light_now(l, t);
            let refused = (t - r.refused_at) / 1000.0;
            let ember = if (0.0..SD_REFUSE_S).contains(&refused) {
                1.0 - refused / SD_REFUSE_S
            } else if l.tone == "ember" {
                0.35
            } else {
                0.0
            };
            let stepped = (t - r.stepped_at) / 1000.0;
            let rippling = (0.0..SD_RIPPLE_S).contains(&stepped);
            if l.aperture > 0.01 && (has_sky || r.hollow) {
                out.window = Some(RiftWindow {
                    model: r.centre,
                    to_local: r.to_local,
                    radius: SD_RIFT_PARTS.window * r.size / 2.0,
                    light,
                    ember,
                    ripple: [if rippling { 1.0 } else { 0.0 }, if rippling { stepped } else { SD_RIPPLE_S }],
                    hollow: r.hollow,
                });
            }
            if light > 0.01 {
                let since = if r.toll_at.is_finite() { (t - r.toll_at) / 1000.0 } else { f64::INFINITY };
                out.floor = Some(RiftFloor {
                    model: r.base,
                    reach: r.reach,
                    radii: r.radii,
                    crater: SD_RIFT_PARTS.crater1 * r.size / 2.0,
                    gear: r.gear_angle,
                    pulse: if since < 3.0 { since * 5.0 } else { -1.0 },
                    color: tint(tone_color(l.tone, false), light),
                });
            }
        }
        if let Some(r) = self.ret.as_ref().filter(|r| r.up) {
            out.bay = Some(BayWindow { model: r.window, hour, clouds: t / 1000.0, fade: 0.0 });
        }
        Some(out)
    }

    /// The halos the frame adds: the Rift's heart, the Return's keystone.
    pub fn halos(&self, l: &RiftLook, t: f64) -> Vec<Glow> {
        let mut out = Vec::new();
        if let Some(r) = &self.rift {
            let k = self.light_now(l, t) * 0.25f64.max(l.aperture);
            if k > 0.01 {
                out.push(Glow {
                    at: [r.at[0], r.at[1] + r.cy, r.at[2]],
                    size: r.size * 0.32,
                    color: tint(tone_color(l.tone, false), 0.55 * k),
                });
            }
        }
        if let Some(r) = self.ret.as_ref().filter(|r| r.up) {
            let d = return_dial_at(SD_RETURN_SIZE.1);
            let b = &r.base;
            out.push(Glow {
                at: [b[12] + b[8] * d[2], b[13] + d[1], b[14] + b[10] * d[2]],
                size: 0.35,
                color: tint(SD_LIGHT.moon, 0.35),
            });
        }
        out
    }

    /// The lights they cast: the Rift's before its face in its state's colour, the Return's moon (the column's while it
    /// assembles). `size` is each light's range.
    pub fn lights(&self, l: &RiftLook, t: f64) -> Vec<Glow> {
        let mut out = Vec::new();
        if let Some(r) = &self.rift {
            let k = self.light_now(l, t);
            if k > 0.01 {
                let (b, a) = (&r.base, -LIGHT_AHEAD * r.size);
                out.push(Glow {
                    at: [b[12] + b[8] * a, r.at[1] + r.cy, b[14] + b[10] * a],
                    size: LIGHT_MAX_REACH.min(LIGHT_REACH * r.size),
                    color: tint(tone_color(l.tone, r.hollow), k * LIGHT_GAIN),
                });
            }
        }
        if let Some(r) = &self.ret {
            let b = &r.base;
            out.push(Glow {
                at: [b[12] - b[8] * 0.6, r.at[1] + 1.4 * r.scale, b[14] - b[10] * 0.6],
                size: LIGHT_RET_REACH * if r.up { 1.0 } else { r.scale },
                color: tint(SD_LIGHT.moon, if r.up { LIGHT_RET } else { LIGHT_COLUMN }),
            });
        }
        out
    }

    /// Gone with the dungeon: everything taken down, the bell faded out.
    pub fn clear(&mut self) {
        self.rift = None;
        self.ret = None;
        if self.bell {
            self.sounds.push(EndSound::StopBell);
        }
        self.bell = false;
        self.bell_asked_at = f64::NEG_INFINITY;
        self.bell_at = f64::NEG_INFINITY;
    }
}

/// The studs' mesh counts for a look's (lit, going): never past the ring's SD_RIFT_STUDS.
pub fn stud_counts(lit: u32, ember: u32) -> (u32, u32) {
    let n = SD_RIFT_STUDS as u32;
    (lit.min(n), ember.min(n.saturating_sub(lit)))
}

fn stand_ret(at: V3, yaw: f64, scale: f64, parts: bool, rises_at: f64, pressed: bool) -> Return {
    let base = mul4(&t_m(at[0], at[1], at[2]), &ry(yaw));
    Return {
        at,
        yaw,
        scale,
        base,
        window: base,
        hand: base,
        parts: parts.then_some([base; 5]),
        parts_shown: parts,
        hand_shown: true,
        plate_lit: false,
        lift: 0.0,
        up: !pressed,
        hover_at: f64::NEG_INFINITY,
        rises_at,
        pressed,
    }
}

fn frame_ret(r: &mut Return, t: f64) {
    let k = if r.pressed { clamp01((t - r.rises_at) / SD_HOME_RISE_MS) } else { 1.0 };
    r.up = k >= 1.0;
    let mut base = mul4(&t_m(r.at[0], r.at[1], r.at[2]), &ry(r.yaw));
    if r.scale != 1.0 {
        for i in [0, 2, 8, 10] {
            base[i] *= r.scale;
        }
        base[5] = r.scale;
    }
    r.base = base;
    r.parts_shown = r.parts.is_some() && k < 1.0;
    if r.parts.is_some() {
        assemble(r, k);
    }
    r.plate_lit = t - r.hover_at < SD_PLATE_HOLD_MS;
    r.hand_shown = !(r.parts.is_some() && k < ASSEMBLY_KEY[1]);
    let d = return_dial_at(SD_RETURN_SIZE.1);
    let hs = t / 1000.0;
    let hi = hs.floor();
    let he = 1f64.min((hs - hi) / SD_TICK_EASE_S);
    let turn = ((hi + he * he * (3.0 - 2.0 * he)) * (PI * 2.0)) / 60.0;
    r.hand = mul4(&mul4(&r.base, &t_m(d[0], d[1], d[2])), &rz(turn));
    r.window = mul4(&r.base, &t_m(0.0, SD_RETURN_SIZE.1 / 2.0 - 0.02, 0.0));
}

/// The way home's parts at share `k` of its rise: the jambs up out of the floor, the lancet's halves swung in about
/// their springings, the keystone's clock dropped into place.
fn assemble(r: &mut Return, k: f64) {
    let [sx, sy] = return_spring_at(SD_RETURN_SIZE.0, SD_RETURN_SIZE.1);
    let done = k >= 1.0;
    r.lift = if done { 0.0 } else { -SD_RETURN_SIZE.1 * 0.7 * (1.0 - stage(k, ASSEMBLY_JAMBS)) };
    let (base, lift0) = (r.base, r.lift);
    let Some(parts) = &mut r.parts else { return };
    if done {
        return;
    }
    for (i, m) in parts.iter_mut().enumerate() {
        let (mut px, mut py, mut a, mut lift) = (0.0, 0.0, 0.0, 0.0);
        if i < 2 {
            lift = lift0;
        } else if i < 4 {
            px = if i == 2 { -sx } else { sx };
            py = sy;
            a = (if i == 2 { 1.0 } else { -1.0 }) * ASSEMBLY_SWING * (1.0 - stage(k, ASSEMBLY_ARCHES));
        } else {
            lift = ASSEMBLY_DROP * (1.0 - stage(k, ASSEMBLY_KEY));
        }
        let (c, s) = (a.cos(), a.sin());
        let mut l = ID;
        l[0] = c;
        l[1] = s;
        l[4] = -s;
        l[5] = c;
        l[12] = px - c * px + s * py;
        l[13] = py + lift - s * px - c * py;
        *m = mul4(&base, &l);
    }
}

/// The Return's opening for its window (src/render/superDungeon/sdRiftPass.js archFan): the arch's inner edge about the
/// opening's middle.
pub fn return_outline() -> Vec<[f64; 2]> {
    let (w, h) = SD_RETURN_SIZE;
    let a = &SD_RETURN_ARCH;
    let hw = w / 2.0 - a.jamb;
    let spring = h * a.spring;
    let top = h - a.jamb * 1.2;
    let n = a.segs;
    let left: Vec<[f64; 2]> = (0..=n)
        .map(|j| {
            let t = j as f64 / n as f64;
            [-hw + hw * ((t * PI) / 2.0).sin(), spring + (top - spring) * (1.0 - ((t * PI) / 2.0).cos()).powf(0.9)]
        })
        .collect();
    let mut pts = vec![[-hw, 0.08]];
    pts.extend(&left);
    pts.extend(left[..left.len() - 1].iter().rev().map(|p| [-p[0], p[1]]));
    pts.push([hw, 0.08]);
    pts.push([-hw, 0.08]);
    pts.into_iter().map(|p| [p[0], p[1] - h / 2.0]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn same(got: &[f64], want: &Value, what: &str) {
        let want: Vec<f64> = want.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect();
        assert_eq!(got.len(), want.len(), "{what}");
        for (g, w) in got.iter().zip(&want) {
            assert!((g - w).abs() <= 1e-5 * (1.0 + w.abs()), "{what}: {got:?} vs {want:?}");
        }
    }
    fn no_ray(_: V3, _: V3, _: f64) -> Option<f64> {
        None
    }

    /// A scripted end pinned from a Node run of src/scenes/superDungeon/sdEnd.js (testdata/sd_end.mjs): the matrices of every part, the look,
    /// the halos and the lights, and the steps handed to the host.
    #[test]
    fn matches_the_js() {
        let frames: Value = serde_json::from_str(include_str!("testdata/sd_end.json")).unwrap();
        let mut end = SdEnd::new(EndOptions::default());
        let ray = |o: V3, d: V3, _: f64| -> Option<f64> { (d[0] > 0.5).then_some(4.0 + o[1]) };
        assert!(end.stand(1000.0, [10.0, 0.0, 20.0], 7.0, Some([0.6, 0.0, 0.8]), Some([13.0, 0.0, 20.0]), &ray, false));
        end.frame(1000.0, None, &SD_RIFT_OPEN_LOOK, None, None, &no_ray);
        let mut steps = Vec::new();
        for f in frames["frames"].as_array().unwrap() {
            let t = f["t"].as_f64().unwrap();
            let feet = f["feet"].as_array().map(|a| [0, 1, 2].map(|i| a[i].as_f64().unwrap()));
            let look = if t >= 9000.0 { dfo_scene::sd::dungeon::SD_RIFT_CLOSED } else { SD_RIFT_OPEN_LOOK };
            if t == 7000.0 {
                end.pulse("refused", t);
            }
            if t == 12000.0 {
                end.stand_return(t, [-5.0, 0.0, 3.0], 0.0, 0.4, Some(1.5));
                end.frame(t, None, &look, None, None, &no_ray);
            }
            if t == 11000.0 {
                end.return_out();
            }
            if let Some(s) = end.frame(t, None, &look, feet, Some([10.0, 1.5, 0.0]), &no_ray) {
                if s == Step::Rift {
                    end.answer_rift(Some(true), &look, t);
                }
                steps.push(format!("{t}:{s:?}"));
            }
            let r = end.rift.as_ref().unwrap();
            same(&[r.gear, r.ring, r.shards[0], r.shards[2]].concat(), &f["rift"], &format!("rift {t}"));
            assert!((r.aperture - f["aperture"].as_f64().unwrap()).abs() < 1e-9, "aperture {t}");
            match (&end.ret, f["ret"].as_array()) {
                (Some(r), Some(_)) => {
                    let mut m = [r.base, r.hand].concat();
                    if let Some(p) = r.parts {
                        m.extend(p.concat());
                    }
                    same(&m, &f["ret"], &format!("ret {t}"));
                }
                (None, None) => {}
                _ => panic!("ret {t}"),
            }
            let glows: Vec<f64> = end
                .halos(&look, t)
                .iter()
                .chain(&end.lights(&look, t))
                .flat_map(|g| [g.at.to_vec(), vec![g.size], g.color.to_vec()].concat())
                .collect();
            same(&glows, &f["glows"], &format!("glows {t}"));
            let lk = end.look(&look, t, true, 12.0).unwrap();
            let floor: Vec<f64> = lk
                .floor
                .iter()
                .flat_map(|f| [vec![f.reach, f.gear, f.pulse], f.color.to_vec(), f.radii.to_vec()].concat())
                .collect();
            same(&floor, &f["floor"], &format!("floor {t}"));
            let win: Vec<f64> =
                lk.window.iter().flat_map(|w| [w.light, w.ember, w.ripple[0], w.ripple[1], w.radius]).collect();
            same(&win, &f["window"], &format!("window {t}"));
        }
        let want: Vec<String> =
            frames["steps"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect();
        assert_eq!(steps, want);
        assert_eq!(return_outline().len(), 2 * SD_RETURN_ARCH.segs + 4);
    }
}
