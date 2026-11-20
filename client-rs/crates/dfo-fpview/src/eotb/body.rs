//! The Eye Of The Beholder sprite body's machine (src/player/eyeOfTheBeholder/eotbBody.js): the mod's
//! PlayerBillboard, that is its settings, the frame's state off the motion bag, UpdateOrientation and its
//! tenth-of-a-second gate, the walk loop and its footfalls, the one-shot clips (a blow, the loose and its held draw,
//! the cast, the claws, the death) and the delayed repaints; and where the sprite's quad and the torch light stand.
//!
//! What it paints is [`Shown`]; the textures, the batches, the lantern, the holsters and the glows are the host's, fed
//! by the pure parts in the sibling modules.

use super::billboard::{
    choose_table, death_table, facing_for, forward_frames, frame_count, frame_time, hold_draw_frames,
    is_footstep_frame, melee_anim_tick_time, melee_stroke_frames, mirror_flips, mirror_revert_time, orientation_for,
    signed_angle_y, speed_mod, state_for, string, table_move_speed, FacingInput, TableInput, DEATH_TICK,
    DELAYED_FRAMES, LYCAN_TICK, ORIENTATION_TIME, RANGED_TICK, SPELL_TICK,
};
use super::camera::SettingsGet;
use super::layered_armor::{is_layered_key, layered_archive, layered_gender_of, outfit_pieces};
use dfo_mw::jsmath::{hypot, v8math};
use serde_json::Value;

/// PlayerHeightChanger's standing height: the fallback when a frame carries no live height.
pub const STANDING_HEIGHT: f64 = 1.8;
/// The first-person billboard's depth behind the parent.
pub const FP_DEPTH: f64 = -0.25;
/// The head the first-person camera sits at, up from the feet.
pub const FP_HEAD: f64 = 0.9;
/// The mounted sprites fetched in a new look a frame.
pub const HORSE_PRELOAD_A_FRAME: usize = 3;
/// Feet carried further than this in one frame (horizontally, m) were placed, not walked.
pub const PLACE_JUMP_M: f64 = 8.0;
/// PlayFootstep's volume factor: third person twice FootstepVolumeScale, first person once.
pub const FOOTSTEP_THIRD_PERSON: f64 = 2.0;
pub const FOOTSTEP_FIRST_PERSON: f64 = 1.0;

/// UpdateMaterial's tints: the billboard shader's conceal mode and alpha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conceal {
    pub mode: i32,
    pub alpha: f64,
}
pub const MATERIAL_INVISIBLE: Conceal = Conceal { mode: 3, alpha: 0.4 };
pub const MATERIAL_SHADE: Conceal = Conceal { mode: 4, alpha: 0.6 };
pub const MATERIAL_BLENDING: Conceal = Conceal { mode: 3, alpha: 0.8 };

/// The concealment flags a frame carries.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Concealment {
    pub invisible: bool,
    pub shade: bool,
    pub blending: bool,
}

/// UpdateMaterial: invisible, then shade, then blending; else none.
pub fn material(c: Option<&Concealment>) -> Option<Conceal> {
    let c = c?;
    if c.invisible {
        Some(MATERIAL_INVISIBLE)
    } else if c.shade {
        Some(MATERIAL_SHADE)
    } else if c.blending {
        Some(MATERIAL_BLENDING)
    } else {
        None
    }
}

/// The mod's settings as the body reads them.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyLook {
    pub on_foot: i32,
    pub on_horse: i32,
    pub ready_stance: i32,
    pub graphic: bool,
    pub worn_armour: bool,
    pub layered_choice: i32,
    pub layered_gender: Option<&'static str>,
    pub turn_to_view: i32,
    pub attack_strings: i32,
    pub mirror_time: f64,
    pub visibility: i32,
    pub torch_offset: i32,
    pub sync_footsteps: bool,
    pub dont_hide_weapon: bool,
    pub dont_hide_horse: bool,
    pub scale: f64,
    pub walk_anim_speed_mod: f64,
    pub enabled: bool,
}

impl Default for BodyLook {
    fn default() -> Self {
        read_body_look(None, None)
    }
}

/// look(): the settings resolved, each with the body's own fallback; `own` the character's gender.
pub fn read_body_look(get: Option<SettingsGet>, own: Option<&str>) -> BodyLook {
    let g = |k: &str| get.and_then(|f| f(k)).filter(|v| !v.is_null());
    let num = |k: &str, d: f64| g(k).and_then(|v| v.as_f64()).unwrap_or(d);
    let int = |k: &str, d: i32| num(k, d as f64) as i32;
    let not_false = |k: &str| g(k) != Some(Value::Bool(false));
    let is_true = |k: &str| g(k) == Some(Value::Bool(true));
    let choice = g("Graphics.LayeredGear").and_then(|v| v.as_f64());
    let layered = |own| choice.filter(|c| c.fract() == 0.0).and_then(|c| layered_gender_of(c as i32, own));
    BodyLook {
        on_foot: int("Graphics.OnFoot", 0),
        on_horse: int("Graphics.OnHorse", 0),
        ready_stance: int("Graphics.ReadyStance", 2),
        graphic: not_false("Graphics.Enable"),
        worn_armour: layered(None).is_some(),
        layered_choice: choice.map_or(0, |c| c as i32),
        layered_gender: layered(own),
        turn_to_view: int("Graphics.TurnToView", 1),
        attack_strings: int("Graphics.AttackStrings", 3),
        mirror_time: num("Graphics.MirrorTime", 3.0),
        visibility: int("Graphics.FirstPersonBillboard", 1),
        torch_offset: int("Graphics.TorchOffset", 1),
        sync_footsteps: not_false("Animation.SyncFootsteps"),
        dont_hide_weapon: is_true("Compatibility.Don'tHideWeapon"),
        dont_hide_horse: is_true("Compatibility.Don'tHideHorse"),
        scale: num("Animation.BillboardScale", 1.0) + num("Animation.FineBillboardScale", 0.0),
        walk_anim_speed_mod: num("Animation.WalkCycleSpeed", 1.0),
        enabled: not_false("Enabled"),
    }
}

/// The hosts' motion bag (src/player/motor.js motionBagOf), as much as the body reads. Numbers as the JS has them (NaN
/// for unset where the JS reads `|| 0`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub forward: f64,
    pub strafe: f64,
    pub speed: f64,
    pub standing: Option<bool>,
    pub freeze: f64,
    pub riding: bool,
    /// `m.grounded !== false`: None counts as grounded.
    pub grounded: Option<bool>,
    pub running: bool,
    pub crouching: bool,
    pub sneaking: bool,
    pub levitating: bool,
    pub swimming: bool,
    pub on_exterior_water: bool,
    pub height: Option<f64>,
}

/// The frame's state as the machine reads it (bodyState's shape).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyState {
    pub died: bool,
    pub transformed: bool,
    pub riding: bool,
    pub stopped: bool,
    pub sheathed: bool,
    pub spellcasting: bool,
    pub using_bow: bool,
    pub tool_in_hand: bool,
    pub attacking: bool,
    pub swing_n: Option<i32>,
    pub cast_playing: bool,
    pub bow_drawback: bool,
    pub swing_held: bool,
    /// getMeleeWeaponAnimTime(liveSpeed, animCtx): the weapon's own swing time, the host's formula.
    pub melee_anim_time: f64,
    pub concealment: Option<Concealment>,
    pub forward: f64,
    pub strafe: f64,
    pub move_speed: f64,
    pub grounded: bool,
    pub running: bool,
    pub crouching: bool,
    pub sneaking: bool,
    pub levitating: bool,
    pub swimming: bool,
    pub floating: bool,
    pub on_exterior_water: bool,
    pub height: f64,
    /// Come Sail Away's boat heading while sailing (eotbCamera.sailing()).
    pub boat_forward: Option<[f64; 3]>,
}

impl Default for BodyState {
    fn default() -> Self {
        body_state(&Motion::default(), &BodyExtra::default())
    }
}

/// What the rig adds to the motion bag (the record weaponRig registers).
#[derive(Clone, Copy, Debug, Default)]
pub struct BodyExtra {
    pub died: bool,
    pub transformed: bool,
    pub riding: Option<bool>,
    pub stopped: Option<bool>,
    pub sheathed: Option<bool>,
    pub weapon_ready: bool,
    pub spellcasting: bool,
    pub using_bow: bool,
    pub attacking: bool,
    pub swing_n: Option<i32>,
    pub cast_playing: bool,
    pub bow_drawback: bool,
    pub swing_held: bool,
    pub melee_anim_time: f64,
    pub concealment: Option<Concealment>,
    pub boat_forward: Option<[f64; 3]>,
}

fn truthy(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}
fn or0(x: f64) -> f64 {
    if truthy(x) {
        x
    } else {
        0.0
    }
}

/// bodyState: the frame's state from the rig's record and the motion bag.
pub fn body_state(m: &Motion, s: &BodyExtra) -> BodyState {
    let moving = truthy(m.forward) || truthy(m.strafe);
    let standing = m.standing.unwrap_or(!moving);
    BodyState {
        died: s.died,
        transformed: s.transformed,
        riding: s.riding.unwrap_or(m.riding),
        stopped: s.stopped.unwrap_or(standing || or0(m.freeze) > 0.0),
        sheathed: s.sheathed.unwrap_or(!s.weapon_ready),
        spellcasting: s.spellcasting,
        using_bow: s.using_bow,
        tool_in_hand: false,
        attacking: s.attacking,
        swing_n: s.swing_n,
        cast_playing: s.cast_playing,
        bow_drawback: s.bow_drawback,
        swing_held: s.swing_held,
        melee_anim_time: s.melee_anim_time,
        concealment: s.concealment,
        forward: or0(m.forward),
        strafe: or0(m.strafe),
        move_speed: table_move_speed(truthy(m.forward), truthy(m.strafe), or0(m.speed)),
        grounded: m.grounded != Some(false),
        running: m.running,
        crouching: m.crouching,
        sneaking: m.sneaking,
        levitating: m.levitating,
        swimming: m.swimming,
        floating: m.levitating || m.swimming,
        on_exterior_water: m.on_exterior_water,
        height: m.height.filter(|h| h.is_finite() && *h > 0.0).unwrap_or(STANDING_HEIGHT),
        boat_forward: s.boat_forward,
    }
}

/// What UpdateBillboard last painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub table: &'static str,
    pub orientation: i32,
    pub frame: i32,
    pub mirror: bool,
    /// The paint's mirror differs from the wheel's own (spriteFor's `flip`).
    pub flip: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipKind {
    Forward,
    Hold,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Run,
    Draw,
    Hold,
    Release,
}

/// The one-shot in flight.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub table: &'static str,
    pub frames: Vec<i32>,
    pub interval: f64,
    pub freeze: bool,
    pub kind: ClipKind,
    pub i: usize,
    pub timer: f64,
    pub phase: Phase,
}

/// A repaint queued by UpdateBillboardDelayed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pending {
    pub frame: i32,
    pub orientation: i32,
    pub table: &'static str,
    pub left: i32,
}

/// The frame's camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyCam {
    pub pos: [f64; 3],
    pub forward: [f64; 3],
    pub yaw: f64,
    pub feet: [f64; 3],
}

/// One tick's camera inputs (each kept from the last tick where None).
#[derive(Clone, Copy, Debug, Default)]
pub struct CamIn {
    pub feet: Option<[f64; 3]>,
    pub camera_pos: Option<[f64; 3]>,
    pub yaw: Option<f64>,
    pub camera_forward: Option<[f64; 3]>,
}

fn norm2(v: [f64; 3]) -> [f64; 3] {
    let l = hypot(&[v[0], v[2]]);
    if l > 0.0 {
        [v[0] / l, 0.0, v[2] / l]
    } else {
        [0.0, 0.0, 0.0]
    }
}

/// The sprite body's PlayerBillboard machine.
#[derive(Clone, Debug)]
pub struct BodyMachine {
    pub cfg: BodyLook,
    pub last: BodyState,
    pub cam: BodyCam,
    pub active: bool,
    pub fp: bool,
    pub frame_current: i32,
    pub frame_timer: f64,
    pub state_current: &'static str,
    pub state_last: Option<&'static str>,
    pub last_orientation: i32,
    pub orientation_chosen: i32,
    force_orient: bool,
    pub last_move_direction: Option<[f64; 3]>,
    pub current_angle: f64,
    pub orientation_timer: f64,
    pub clip: Option<Clip>,
    pub animating: bool,
    pub died: bool,
    pub mirror_count: i32,
    pub mirror_timer: f64,
    pub stroke_count: i32,
    pub footstep_alt: bool,
    pub has_played_footstep: bool,
    pub was_grounded: bool,
    /// DisableVanillaFootsteps ran: the body owns the stride.
    pub vanilla_disabled: bool,
    pub shown: Option<Shown>,
    pub pending: Vec<Pending>,
    /// A step played this tick, and its volume factor.
    pub fell: bool,
    pub fell_volume: f64,
    clip_swing: Option<i32>,
    /// UpdateOrientation passed its gate this tick in third person: the torch is placed (torch_point).
    pub torch_due: bool,
}

impl BodyMachine {
    pub fn new(cfg: BodyLook) -> Self {
        BodyMachine {
            cfg,
            last: BodyState::default(),
            cam: BodyCam { pos: [0.0; 3], forward: [0.0, 0.0, 1.0], yaw: 0.0, feet: [0.0; 3] },
            active: false,
            fp: false,
            frame_current: 0,
            frame_timer: 0.0,
            state_current: "Idle",
            state_last: None,
            last_orientation: 0,
            orientation_chosen: 0,
            force_orient: false,
            last_move_direction: None,
            current_angle: 0.0,
            orientation_timer: 0.0,
            clip: None,
            animating: false,
            died: false,
            mirror_count: 0,
            mirror_timer: 0.0,
            stroke_count: 0,
            footstep_alt: false,
            has_played_footstep: false,
            was_grounded: false,
            vanilla_disabled: false,
            shown: None,
            pending: Vec::new(),
            fell: false,
            fell_volume: 1.0,
            clip_swing: None,
            torch_due: false,
        }
    }

    /// attach: another rig's blows count from its own start.
    pub fn attach(&mut self) {
        self.clip_swing = None;
    }

    /// ToggleBillboard: the active state and Initialize when it goes active; `fp` the first-person billboard.
    pub fn toggle(&mut self, active: bool, fp: bool) -> bool {
        self.fp = fp;
        self.active = active;
        if !active {
            self.pending.clear();
        }
        if active {
            self.initialize();
        }
        active
    }

    /// A placing's facing: the next UpdateOrientation repaints it.
    pub fn face_yaw(&mut self, yaw: f64) {
        if !yaw.is_finite() {
            return;
        }
        self.last_move_direction = Some([v8math::sin(yaw), 0.0, v8math::cos(yaw)]);
        self.force_orient = true;
    }

    /// The floating origin moved the world: the feet move with it.
    pub fn rebase(&mut self, delta: [f64; 3]) {
        for (f, d) in self.cam.feet.iter_mut().zip(delta) {
            *f += d;
        }
    }

    fn update_billboard(&mut self, frame: i32, orientation: i32, table: &'static str) {
        let n = frame_count(table);
        let frame = frame.min(n - 1).max(0);
        let wheel = state_for(table, orientation).map(|s| s.mirror).unwrap_or(false);
        let mut mirror = wheel;
        if mirror_flips(self.cfg.attack_strings, table, orientation, self.mirror_count) {
            mirror = !mirror;
        }
        if self.fp && (self.cfg.visibility == 1 || self.cfg.visibility == 2) && self.last.riding {
            mirror = !mirror;
        }
        self.shown = Some(Shown { table, orientation, frame, mirror, flip: mirror != wheel });
        self.frame_current = frame;
        self.last_orientation = orientation;
    }

    fn update_billboard_delayed(&mut self, frame: i32, orientation: i32, table: &'static str) {
        self.pending.push(Pending { frame, orientation, table, left: DELAYED_FRAMES });
    }

    fn run_delayed(&mut self) {
        let mut i = 0;
        while i < self.pending.len() {
            self.pending[i].left -= 1;
            if self.pending[i].left > 0 {
                i += 1;
                continue;
            }
            let p = self.pending.remove(i);
            if self.clip.as_ref().is_some_and(|c| p.table != c.table) {
                continue;
            }
            self.update_billboard(p.frame, p.orientation, p.table);
        }
    }

    fn start_clip(
        &mut self,
        table: &'static str,
        frames: Vec<i32>,
        interval: f64,
        freeze: bool,
        kind: ClipKind,
    ) -> bool {
        let first = frames.first().copied();
        let phase = if kind == ClipKind::Hold { Phase::Draw } else { Phase::Run };
        self.clip = Some(Clip { table, frames, interval, freeze, kind, i: 0, timer: 0.0, phase });
        match (kind, first) {
            (_, Some(f)) => self.update_billboard(f, self.last_orientation, table),
            (ClipKind::Hold, None) => self.hold_phase(),
            (ClipKind::Forward, None) => self.end_clip(),
        }
        self.clip.is_some()
    }

    fn hold_phase(&mut self) {
        let lo = self.last_orientation;
        let held = self.last.swing_held;
        let c = self.clip.as_mut().unwrap();
        c.phase = Phase::Hold;
        let table = c.table;
        if !held {
            c.phase = Phase::Release;
            c.i = 0;
            c.frames = forward_frames(frame_count(table));
            c.timer = 0.0;
        }
        self.update_billboard(0, lo, table);
    }

    fn end_clip(&mut self) {
        let c = self.clip.take().unwrap();
        let strings = self.cfg.attack_strings;
        if c.kind == ClipKind::Forward && (strings == string::MIRROR || strings == string::MIXED) {
            if c.table == "AttackMelee" || c.table == "AttackMeleeLycan" {
                self.mirror_timer = 0.0;
                self.mirror_count += 1;
            } else {
                self.mirror_count = 0;
            }
        }
        if !c.freeze {
            self.update_orientation(true);
        }
    }

    fn advance_clip(&mut self, dt: f64) {
        let Some(c) = self.clip.as_mut() else { return };
        if c.phase == Phase::Hold {
            self.hold_phase();
            return;
        }
        c.timer += dt;
        if c.timer < c.interval {
            return;
        }
        c.timer = 0.0;
        c.i += 1;
        if c.i < c.frames.len() {
            let (f, t) = (c.frames[c.i], c.table);
            self.update_billboard(f, self.last_orientation, t);
            return;
        }
        if c.kind == ClipKind::Hold && c.phase == Phase::Draw {
            self.hold_phase();
            return;
        }
        self.end_clip();
    }

    fn play_melee_attack(&mut self) -> bool {
        if self.last.riding || self.clip.is_some() {
            return false;
        }
        let n = frame_count("AttackMelee");
        let blow = match self.last.swing_n {
            Some(b) => b,
            None => {
                self.stroke_count += 1;
                self.stroke_count - 1
            }
        };
        let frames = melee_stroke_frames(n, blow);
        let tick = melee_anim_tick_time(self.last.melee_anim_time, frames.len() as f64);
        self.start_clip("AttackMelee", frames, tick, false, ClipKind::Forward)
    }

    fn play_simple(&mut self, table: &'static str, frames: Vec<i32>, tick: f64, kind: ClipKind) -> bool {
        if self.last.riding || self.clip.is_some() {
            return false;
        }
        self.start_clip(table, frames, tick, false, kind)
    }

    fn play_death(&mut self) {
        if self.last.riding {
            return;
        }
        self.clip = None;
        let table = death_table(self.last.transformed);
        self.start_clip(table, forward_frames(frame_count(table)), DEATH_TICK, true, ClipKind::Forward);
    }

    fn update_orientation(&mut self, force: bool) {
        if ORIENTATION_TIME > 0.0 {
            if self.orientation_timer > ORIENTATION_TIME {
                self.orientation_timer = 0.0;
            } else {
                return;
            }
        }
        let cam = self.cam;
        let to_camera = norm2([cam.pos[0] - cam.feet[0], 0.0, cam.pos[2] - cam.feet[2]]);
        let (sy, cy) = (v8math::sin(cam.yaw), v8math::cos(cam.yaw));
        let (f, s) = (self.last.forward, self.last.strafe);
        let move_dir = if f != 0.0 || s != 0.0 { [s * cy + f * sy, 0.0, -s * sy + f * cy] } else { [0.0; 3] };
        let input = FacingInput {
            turn_to_view: self.cfg.turn_to_view,
            floating: self.last.floating,
            animating: self.clip.is_some(),
            sheathed: self.last.sheathed,
            spellcasting: self.last.spellcasting,
            stopped: self.last.stopped,
            boat_forward: self.last.boat_forward,
        };
        let facing = facing_for(&input, Some(move_dir), self.last_move_direction, cam.forward);
        self.last_move_direction = Some(facing);
        self.current_angle = signed_angle_y(to_camera, facing);
        let o = orientation_for(facing, to_camera);
        self.orientation_chosen = o;
        if o != self.last_orientation || force || self.force_orient || self.shown.is_none() {
            self.force_orient = false;
            if let Some(c) = &self.clip {
                let table = c.table;
                let frame = match self.shown {
                    Some(sh) if sh.table == table => sh.frame,
                    _ => self.frame_current,
                };
                self.update_billboard(frame, o, table);
            } else {
                self.update_billboard_delayed(self.frame_current, o, self.state_current);
            }
        }
        if !self.fp && (self.cfg.torch_offset == 1 || self.cfg.torch_offset == 2) {
            self.torch_due = true;
        }
    }

    fn speed_mod(&self) -> f64 {
        speed_mod(self.last.running, self.last.crouching, self.last.sneaking)
    }

    fn play_footstep(&mut self) {
        if self.last.levitating {
            return;
        }
        if self.last.riding && !self.last.on_exterior_water {
            return;
        }
        if self.last.swimming {
            self.has_played_footstep = true;
            return;
        }
        self.fell = true;
        self.fell_volume = if self.fp { FOOTSTEP_FIRST_PERSON } else { FOOTSTEP_THIRD_PERSON };
        self.footstep_alt = !self.footstep_alt;
        self.has_played_footstep = true;
    }

    fn loop_idle_billboard(&mut self, dt: f64) {
        let n = frame_count(self.state_current);
        if n > 1 {
            let m = self.speed_mod();
            if self.cfg.sync_footsteps && !self.last.stopped && self.last.grounded && !self.animating {
                if is_footstep_frame(self.frame_current, self.last.riding) {
                    if !self.has_played_footstep {
                        self.play_footstep();
                    }
                } else {
                    self.has_played_footstep = false;
                }
            }
            if self.frame_timer > frame_time(self.last.riding, self.cfg.walk_anim_speed_mod) * m {
                self.frame_current = if self.frame_current < n - 1 { self.frame_current + 1 } else { 0 };
                if self.frame_current > n - 1 {
                    self.frame_current = 0;
                }
                self.update_billboard_delayed(self.frame_current, self.orientation_chosen, self.state_current);
                self.frame_timer = 0.0;
            } else {
                self.frame_timer += dt;
            }
        }
        let l = &self.last;
        self.state_current = choose_table(&TableInput {
            transformed: l.transformed,
            riding: l.riding,
            stopped: l.stopped,
            sheathed: l.sheathed && !l.tool_in_hand,
            spellcasting: l.spellcasting,
            using_bow: l.using_bow,
            move_speed: l.move_speed,
            ready_stance: self.cfg.ready_stance,
        });
        if self.state_last != Some(self.state_current) || (self.animating && self.clip.is_none()) {
            self.update_billboard_delayed(self.frame_current, self.orientation_chosen, self.state_current);
        }
        if self.clip.is_some() && !self.animating {
            self.animating = true;
        } else if self.clip.is_none() && self.animating {
            self.animating = false;
        }
        self.state_last = Some(self.state_current);
    }

    fn update(&mut self, dt: f64) {
        if ORIENTATION_TIME > 0.0 && self.orientation_timer <= ORIENTATION_TIME {
            self.orientation_timer += dt;
        }
        let strings = self.cfg.attack_strings;
        if strings == string::MIRROR || strings == string::MIXED {
            let t = mirror_revert_time(self.cfg.mirror_time, self.fp);
            if self.mirror_count > 0 && self.clip.is_none() && t > 0.0 {
                if self.mirror_timer > t {
                    self.mirror_count = 0;
                    self.mirror_timer = 0.0;
                    self.update_billboard_delayed(self.frame_current, self.orientation_chosen, self.state_current);
                    return;
                }
                self.mirror_timer += dt;
            }
        }
    }

    fn late_update(&mut self, dt: f64) {
        if self.died {
            if self.last.died {
                return;
            }
            self.initialize();
        }
        if self.last.died {
            self.died = true;
            self.play_death();
            return;
        }
        self.update_orientation(false);
        if self.clip.is_none() {
            if self.last.attacking {
                let fresh = self.last.swing_n.is_none() || self.last.swing_n != self.clip_swing;
                if self.last.transformed {
                    if fresh
                        && self.play_simple(
                            "AttackMeleeLycan",
                            forward_frames(frame_count("AttackMeleeLycan")),
                            LYCAN_TICK,
                            ClipKind::Forward,
                        )
                    {
                        self.clip_swing = self.last.swing_n;
                    }
                } else if !self.last.using_bow {
                    if fresh && self.play_melee_attack() {
                        self.clip_swing = self.last.swing_n;
                    }
                } else if self.last.bow_drawback {
                    self.play_simple(
                        "AttackRanged",
                        hold_draw_frames(frame_count("AttackRanged")),
                        RANGED_TICK,
                        ClipKind::Hold,
                    );
                } else {
                    self.play_simple(
                        "AttackRanged",
                        forward_frames(frame_count("AttackRanged")),
                        RANGED_TICK,
                        ClipKind::Forward,
                    );
                }
            }
            if self.last.cast_playing {
                self.play_simple(
                    "AttackSpell",
                    forward_frames(frame_count("AttackSpell")),
                    SPELL_TICK,
                    ClipKind::Forward,
                );
            }
        }
        self.loop_idle_billboard(dt);
        if self.cfg.sync_footsteps {
            let grounded = self.last.grounded;
            if grounded && !self.was_grounded {
                self.play_footstep();
            }
            self.was_grounded = grounded;
        }
    }

    fn initialize(&mut self) {
        self.died = false;
        self.clip = None;
        self.mirror_count = 0;
        self.mirror_timer = 0.0;
        self.state_current = self.state_last.unwrap_or("Idle");
        self.vanilla_disabled = self.cfg.sync_footsteps;
        self.update_orientation(true);
    }

    /// One frame: Update, the delayed repaints, the clip, LateUpdate - Unity's order. `state` the frame's
    /// (body_state's), `cam` the view seam's camera. Answers the table and frame.
    pub fn tick(&mut self, dt: f64, state: BodyState, cam: &CamIn) -> (&'static str, i32) {
        self.last = state;
        self.fell = false;
        self.torch_due = false;
        let was = self.cam.feet;
        if let Some(f) = cam.feet {
            self.cam.feet = f;
        }
        if let Some(p) = cam.camera_pos {
            self.cam.pos = p;
        }
        if let Some(y) = cam.yaw.filter(|y| y.is_finite()) {
            self.cam.yaw = y;
            self.cam.forward = [v8math::sin(y), 0.0, v8math::cos(y)];
        }
        if let Some(f) = cam.camera_forward {
            self.cam.forward = f;
        }
        if let Some(f) = cam.feet {
            let still = self.last.forward == 0.0 && self.last.strafe == 0.0;
            if still && hypot(&[f[0] - was[0], f[2] - was[2]]) > PLACE_JUMP_M {
                self.face_yaw(v8math::atan2(self.cam.forward[0], self.cam.forward[2]));
            }
        }
        if self.fp {
            let ft = self.cam.feet;
            self.cam.pos = [ft[0], ft[1] + FP_HEAD, ft[2]];
        }
        if !self.active {
            return (self.state_current, self.frame_current);
        }
        self.update(dt);
        self.run_delayed();
        self.advance_clip(dt);
        self.late_update(dt);
        (self.state_current, self.frame_current)
    }

    /// The material this frame (the batch's conceal).
    pub fn material(&self) -> Option<Conceal> {
        material(self.last.concealment.as_ref())
    }

    /// The torch's world point this frame (TorchOffset, third person): Selfie (2) half way from the head to the
    /// camera; Billboard (1) 0.45 up the sprite (`placed`, place()'s answer) and half a metre along the facing.
    pub fn torch_point(&self, placed: Option<[f64; 3]>) -> Option<[f64; 3]> {
        if !self.torch_due {
            return None;
        }
        let (c, f) = (self.cam, self.cam.feet);
        if self.cfg.torch_offset == 2 {
            let head = [f[0], f[1] + FP_HEAD, f[2]];
            return Some([
                head[0] + (c.pos[0] - head[0]) * 0.5,
                head[1] + (c.pos[1] - head[1]) * 0.5,
                head[2] + (c.pos[2] - head[2]) * 0.5,
            ]);
        }
        let p = placed?;
        let d = norm2(self.last_move_direction.unwrap_or([0.0; 3]));
        Some([p[0] + d[0] * 0.5, p[1] + 0.45, p[2] + d[2] * 0.5])
    }

    /// The sprite's quad base for the frame (UpdateBillboard's placement, bottom-anchored): `xml` the record's
    /// spriteOffset (scale, x, y), `size_h` the sprite's height in metres.
    pub fn place(&self, xml: (f64, f64, f64), size_h: f64) -> Option<[f64; 3]> {
        let shown = self.shown?;
        let (scale, xx, xy) = xml;
        let h = self.last.height;
        let (sy, cy) = (v8math::sin(self.cam.yaw), v8math::cos(self.cam.yaw));
        let (right, fwd) = ([cy, 0.0, -sy], [sy, 0.0, cy]);
        let x = xx / scale * if shown.mirror { -1.0 } else { 1.0 };
        let y_off = xy / scale;
        let y = if self.last.on_exterior_water {
            y_off - size_h * 0.5
        } else if self.last.crouching {
            y_off + size_h * 0.5 - h
        } else {
            y_off + size_h * 0.5 - h * 0.5
        };
        let z = if self.fp && self.cfg.visibility > 0 { FP_DEPTH } else { 0.0 };
        let f = self.cam.feet;
        let origin = [f[0], f[1] + h * 0.5, f[2]];
        let base = y - size_h * 0.5;
        Some([origin[0] + right[0] * x + fwd[0] * z, origin[1] + base, origin[2] + right[2] * x + fwd[2] * z])
    }
}

/// A world point in PlayerTorch's offset words (left, up, forward off the feet in the yaw frame).
pub fn torch_offset(p: [f64; 3], feet: [f64; 3], yaw: f64) -> [f64; 3] {
    let (sy, cy) = (v8math::sin(yaw), v8math::cos(yaw));
    let (dx, dz) = (p[0] - feet[0], p[2] - feet[2]);
    [-(dx * cy - dz * sy), p[1] - feet[1], dx * sy + dz * cy]
}

/// The hands a worn-armour look holds, for the outfit pictures kept (releaseOutfits).
pub struct OutfitHands<'a> {
    pub outfit: Option<&'a str>,
    pub weapon: Option<&'a str>,
    pub offhand: Option<&'a str>,
}

/// releaseOutfits' rule: does a cached worn-armour picture (`archive`, its record's code before `_`) stand for the
/// look drawn now? Every hand the weapon now shows (empty, the weapon, the art's own) and a pair either way round.
pub fn outfit_stands(archive: i32, code: &str, drawn_archive: i32, lk: &OutfitHands) -> bool {
    if archive != drawn_archive {
        return false;
    }
    let (worn, cast) = match code.split_once('@') {
        Some((w, c)) => (w, Some(c)),
        None => (code, None),
    };
    let held = cast.map(|c| {
        let b = c.as_bytes();
        let n = b.len();
        if n >= 2 && b[n - 1].is_ascii_digit() && b[n - 2] == b'!' {
            &c[..n - 2]
        } else if n >= 3 && b[n - 1].is_ascii_digit() && b[n - 2].is_ascii_digit() && b[n - 3] == b'!' {
            &c[..n - 3]
        } else {
            c
        }
    });
    let outfit = lk.outfit.unwrap_or("");
    let plain =
        remove_first(outfit, |s| s.len() >= 2 && s.as_bytes()[0] == b'~' && s.as_bytes()[1].is_ascii_digit(), 2);
    let slung = |o: &str| {
        remove_first(
            o,
            |s| {
                let b = s.as_bytes();
                b.len() >= 3
                    && b[0] == b'^'
                    && b[1].is_ascii_lowercase()
                    && (b[2].is_ascii_lowercase() || b[2].is_ascii_digit())
            },
            3,
        )
    };
    let worn_ok = [lk.outfit.map(str::to_string), Some(plain)]
        .iter()
        .any(|o| o.as_deref().is_some_and(|o| worn == o) || worn == slung(o.as_deref().unwrap_or("")));
    if !worn_ok {
        return false;
    }
    // String(held): an absent cast reads "undefined", which no hand holds.
    let held_s = held.unwrap_or("undefined");
    match held_s.split_once('+') {
        None => held.is_none() || held_s == "0" || lk.weapon == Some(held_s),
        Some((a, b)) => {
            let pair = |x: &str| !x.is_empty() && (lk.weapon == Some(x) || lk.offhand == Some(x));
            pair(a) && pair(b)
        }
    }
}

/// `s.replace(/re/, '')`: the first match (found by `at`, `len` long) taken out.
fn remove_first(s: &str, at: impl Fn(&str) -> bool, len: usize) -> String {
    for i in 0..s.len() {
        if s.is_char_boundary(i) && at(&s[i..]) {
            return format!("{}{}", &s[..i], &s[i + len..]);
        }
    }
    s.to_string()
}

/// Is a sprite key a worn-armour one drawn in this body's archive?
pub fn layered_archive_of(key: &str) -> Option<i32> {
    is_layered_key(key).then(|| layered_archive(key.split(':').nth(1).unwrap_or("")))
}

/// The worn shield a look's outfit slings on the back when sheathed (drawBackShield's code).
pub fn back_shield_code(outfit: &str) -> Option<String> {
    outfit_pieces(outfit)?.shield
}
