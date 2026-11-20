//! One monster's or class foe's animation, ported from src/characters/mobile/mobileUnit.js (DFU's
//! DaggerfallMobileUnit and EnemyBasics tables): eight orientations over the fixed record layout (Move 0-4,
//! PrimaryAttack 5-9, Hurt 10-14, Idle 15-19, Spell/Ranged1 20-24, Ranged2 25-29), the back diagonals mirrored, the
//! per-state fps clock and the attack frame sequences with their -1 marker.

use crate::basics::{Basics, Behaviour};
use crate::size::RecordSizes;

pub const MOVE_ANIM_SPEED: f64 = 6.0;
/// A flyer's move and idle clock.
pub const FLY_ANIM_SPEED: f64 = 10.0;
pub const PRIMARY_ATTACK_ANIM_SPEED: f64 = 10.0;
pub const HURT_ANIM_SPEED: f64 = 4.0;
pub const IDLE_ANIM_SPEED: f64 = 4.0;
pub const RANGED_ATTACK_ANIM_SPEED: f64 = 10.0;

pub const MOBILE_RAT: u16 = 0;
pub const MOBILE_SLAUGHTERFISH: u16 = 11;
pub const MOBILE_GHOST: u16 = 18;
pub const MOBILE_GIANT_SCORPION: u16 = 20;
pub const MOBILE_WRAITH: u16 = 23;
pub const MOBILE_DAEDRA_SEDUCER: u16 = 29;

/// One orientation's record, its clock and whether it is drawn mirrored; `bounce` runs it forth and back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anim {
    pub record: u16,
    pub fps: f64,
    pub flip: bool,
    pub bounce: bool,
}

const fn a(record: u16, fps: f64, flip: bool) -> Anim {
    Anim {
        record,
        fps,
        flip,
        bounce: false,
    }
}
const fn b(record: u16, fps: f64, flip: bool) -> Anim {
    Anim {
        record,
        fps,
        flip,
        bounce: true,
    }
}

/// A table indexed by orientation 0..7: front, SW, W, NW, back, NE, E, SE.
pub type Anims = [Anim; 8];

/// The standard wheel: records base..base+4, the three back diagonals mirrored.
const fn wheel(base: u16, fps: f64) -> Anims {
    [
        a(base, fps, false),
        a(base + 1, fps, false),
        a(base + 2, fps, false),
        a(base + 3, fps, false),
        a(base + 4, fps, false),
        a(base + 3, fps, true),
        a(base + 2, fps, true),
        a(base + 1, fps, true),
    ]
}
/// The Seducer's winged and transform tables: one row eight times (player-facing only).
const fn row(record: u16) -> Anims {
    [a(record, MOVE_ANIM_SPEED, false); 8]
}

pub const MOVE_ANIMS: Anims = wheel(0, MOVE_ANIM_SPEED);
pub const PRIMARY_ATTACK_ANIMS: Anims = wheel(5, PRIMARY_ATTACK_ANIM_SPEED);
pub const HURT_ANIMS: Anims = wheel(10, HURT_ANIM_SPEED);
pub const IDLE_ANIMS: Anims = wheel(15, IDLE_ANIM_SPEED);
pub const RANGED_ATTACK1_ANIMS: Anims = wheel(20, RANGED_ATTACK_ANIM_SPEED);
pub const RANGED_ATTACK2_ANIMS: Anims = wheel(25, RANGED_ATTACK_ANIM_SPEED);
/// The rat's idle: its flips invert the standard idle's (DFU's own quirk).
pub const RAT_IDLE_ANIMS: Anims = [
    a(15, IDLE_ANIM_SPEED, false),
    a(16, IDLE_ANIM_SPEED, true),
    a(17, IDLE_ANIM_SPEED, true),
    a(18, IDLE_ANIM_SPEED, true),
    a(19, IDLE_ANIM_SPEED, false),
    a(18, IDLE_ANIM_SPEED, false),
    a(17, IDLE_ANIM_SPEED, false),
    a(16, IDLE_ANIM_SPEED, false),
];
/// The ghost's and wraith's move (also their idle).
pub const GHOST_WRAITH_MOVE_ANIMS: Anims = [
    a(0, MOVE_ANIM_SPEED, false),
    a(1, MOVE_ANIM_SPEED, false),
    a(2, MOVE_ANIM_SPEED, true),
    a(3, MOVE_ANIM_SPEED, false),
    a(4, MOVE_ANIM_SPEED, false),
    a(3, MOVE_ANIM_SPEED, true),
    a(2, MOVE_ANIM_SPEED, false),
    a(1, MOVE_ANIM_SPEED, true),
];
pub const GHOST_WRAITH_ATTACK_ANIMS: Anims = [
    a(5, PRIMARY_ATTACK_ANIM_SPEED, false),
    a(6, PRIMARY_ATTACK_ANIM_SPEED, false),
    a(7, PRIMARY_ATTACK_ANIM_SPEED, true),
    a(8, PRIMARY_ATTACK_ANIM_SPEED, false),
    a(9, PRIMARY_ATTACK_ANIM_SPEED, false),
    a(8, PRIMARY_ATTACK_ANIM_SPEED, true),
    a(7, PRIMARY_ATTACK_ANIM_SPEED, false),
    a(6, PRIMARY_ATTACK_ANIM_SPEED, true),
];
/// The slaughterfish's move (also its idle), bouncing.
pub const SLAUGHTERFISH_MOVE_ANIMS: Anims = [
    b(0, MOVE_ANIM_SPEED, false),
    b(1, MOVE_ANIM_SPEED, false),
    b(2, MOVE_ANIM_SPEED, false),
    b(3, MOVE_ANIM_SPEED, false),
    b(4, MOVE_ANIM_SPEED, false),
    b(3, MOVE_ANIM_SPEED, true),
    b(2, MOVE_ANIM_SPEED, true),
    b(1, MOVE_ANIM_SPEED, true),
];
/// The female thief's idle (texture 483): record 11 on the front diagonals.
pub const FEMALE_THIEF_IDLE_ANIMS: Anims = [
    a(15, IDLE_ANIM_SPEED, false),
    a(11, IDLE_ANIM_SPEED, false),
    a(17, IDLE_ANIM_SPEED, false),
    a(18, IDLE_ANIM_SPEED, false),
    a(19, IDLE_ANIM_SPEED, false),
    a(18, IDLE_ANIM_SPEED, true),
    a(17, IDLE_ANIM_SPEED, true),
    a(11, IDLE_ANIM_SPEED, true),
];
pub const SEDUCER_TRANSFORM1_ANIMS: Anims = row(23);
pub const SEDUCER_TRANSFORM2_ANIMS: Anims = row(22);
pub const SEDUCER_IDLE_MOVE_ANIMS: Anims = row(21);
pub const SEDUCER_ATTACK_ANIMS: Anims = row(20);

/// The animation state the server hands the mobile. Transform1/2 are the Daedra Seducer's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Move,
    Attack,
    Hurt,
    Spell,
    Ranged,
    Transform1,
    Transform2,
}

impl State {
    /// The JS's name for the state.
    pub fn name(self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Move => "move",
            State::Attack => "attack",
            State::Hurt => "hurt",
            State::Spell => "spell",
            State::Ranged => "ranged",
            State::Transform1 => "transform1",
            State::Transform2 => "transform2",
        }
    }
}

/// GetStateAnims in DFU's branch order. `None` for a transform the mobile does not carry.
pub fn state_anims(
    state: State,
    mobile_type: u16,
    basics: &Basics,
    female_thief: bool,
    winged: bool,
) -> Option<&'static Anims> {
    let ghost = mobile_type == MOBILE_GHOST || mobile_type == MOBILE_WRAITH;
    let winged = mobile_type == MOBILE_DAEDRA_SEDUCER && winged;
    Some(match state {
        State::Transform1 => {
            return basics
                .has_seducer_transform1
                .unwrap_or(false)
                .then_some(&SEDUCER_TRANSFORM1_ANIMS)
        }
        State::Transform2 => {
            return basics
                .has_seducer_transform2
                .unwrap_or(false)
                .then_some(&SEDUCER_TRANSFORM2_ANIMS)
        }
        State::Move if ghost => &GHOST_WRAITH_MOVE_ANIMS,
        State::Move if winged => &SEDUCER_IDLE_MOVE_ANIMS,
        State::Move if mobile_type == MOBILE_SLAUGHTERFISH => &SLAUGHTERFISH_MOVE_ANIMS,
        State::Move => &MOVE_ANIMS,
        State::Attack if ghost => &GHOST_WRAITH_ATTACK_ANIMS,
        State::Attack if winged => &SEDUCER_ATTACK_ANIMS,
        State::Attack => &PRIMARY_ATTACK_ANIMS,
        State::Spell if winged => &SEDUCER_ATTACK_ANIMS,
        State::Spell if basics.has_spell_animation.unwrap_or(false) => &RANGED_ATTACK1_ANIMS,
        State::Spell => &PRIMARY_ATTACK_ANIMS,
        State::Ranged
            if basics.has_ranged_attack1.unwrap_or(true)
                && !basics.has_ranged_attack2.unwrap_or(false) =>
        {
            &RANGED_ATTACK1_ANIMS
        }
        State::Ranged => &RANGED_ATTACK2_ANIMS,
        State::Hurt if winged => &SEDUCER_IDLE_MOVE_ANIMS,
        State::Hurt => &HURT_ANIMS,
        State::Idle if ghost => &GHOST_WRAITH_MOVE_ANIMS,
        State::Idle if winged => &SEDUCER_IDLE_MOVE_ANIMS,
        State::Idle if female_thief => &FEMALE_THIEF_IDLE_ANIMS,
        State::Idle if mobile_type == MOBILE_RAT => &RAT_IDLE_ANIMS,
        State::Idle if mobile_type == MOBILE_SLAUGHTERFISH => &SLAUGHTERFISH_MOVE_ANIMS,
        State::Idle if !basics.has_idle.unwrap_or(false) => &MOVE_ANIMS,
        State::Idle => &IDLE_ANIMS,
    })
}

/// JS Math.round: halves round up, toward +infinity.
fn js_round(x: f64) -> f64 {
    let r = x.floor();
    if x - r >= 0.5 {
        r + 1.0
    } else {
        r
    }
}

/// UpdateOrientation: the signed angle between the mobile-to-camera direction and the facing, orientation =
/// -round(angle / 45) wrapped to 0..7. Facing is the player motor's: forward = (sin yaw, 0, cos yaw).
pub fn mobile_orientation(yaw: f64, feet: [f64; 3], camera: [f64; 3]) -> usize {
    let (dx, dz) = (camera[0] - feet[0], camera[2] - feet[2]);
    let l = dx.hypot(dz);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    let (dir_x, dir_z) = (dx / l, dz / l);
    let (fwd_x, fwd_z) = (yaw.sin(), yaw.cos());
    let dot = (dir_x * fwd_x + dir_z * fwd_z).clamp(-1.0, 1.0);
    let mut angle = dot.acos() * 180.0 / std::f64::consts::PI;
    let cross_y = dir_z * fwd_x - dir_x * fwd_z;
    // -Math.sign(crossY) || 1: only a positive cross turns the angle; zero (or NaN) reads as 1.
    if cross_y > 0.0 {
        angle = -angle;
    }
    let o = -js_round(angle / 45.0) as i64;
    o.rem_euclid(8) as usize
}

/// mobilePortrayedYaw: the facing that shows `orientation` to a camera at `camera` (the middle of its bucket).
pub fn portrayed_yaw(orientation: usize, feet: [f64; 3], camera: [f64; 3]) -> f64 {
    let y = (camera[0] - feet[0]).atan2(camera[2] - feet[2])
        + orientation as f64 * std::f64::consts::PI / 4.0;
    y.sin().atan2(y.cos())
}

/// rollAttackFrames: one d100 roll walks the chance ladder 2..5; the remainder plays the first sequence.
pub fn roll_attack_frames(basics: &Basics, roll100: i32) -> Vec<i32> {
    let mut r = roll100;
    let ladder = [
        (
            basics.chance_for_attack2,
            &basics.primary_attack_anim_frames2,
        ),
        (
            basics.chance_for_attack3,
            &basics.primary_attack_anim_frames3,
        ),
        (
            basics.chance_for_attack4,
            &basics.primary_attack_anim_frames4,
        ),
        (
            basics.chance_for_attack5,
            &basics.primary_attack_anim_frames5,
        ),
    ];
    for (chance, frames) in ladder {
        let chance = chance.unwrap_or(0);
        if let Some(f) = frames.as_ref().filter(|_| r <= chance) {
            return f.clone();
        }
        r -= chance;
    }
    basics
        .primary_attack_anim_frames
        .clone()
        .unwrap_or_else(|| vec![0, 1, 2, 3, 4])
}

/// What the server says the mobile is doing this update. The four one-shot words are edges: true on the update the
/// action starts. `attack_roll` (1..100) picks the attack sequence when `striking` starts one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Intent {
    pub moving: bool,
    pub striking: bool,
    pub hurting: bool,
    pub casting: bool,
    pub ranged_striking: bool,
    pub attack_roll: i32,
}

/// The record, frame and mirror flag to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    pub record: u16,
    pub frame: i32,
    pub flip: bool,
}

/// One mobile's animation: the state machine, the fps clock and the frame it shows.
#[derive(Clone, Debug)]
pub struct MobileUnit {
    pub mobile_type: u16,
    /// The mobile's own copy of its row (DFU's summary.Enemy struct): the Seducer's transform rewrites it.
    pub basics: Basics,
    pub female: bool,
    state: State,
    orientation: usize,
    frame: i32,
    /// EnemyAttack's FrameSpeedDivisor (a drained-speed foe animates slower); 1 is none.
    pub frame_speed_divisor: f64,
    pub special_transformation_completed: bool,
    sizes: RecordSizes,
    timer: f64,
    reversed: bool,
    attack_frames: Vec<i32>,
    iter: usize,
}

impl MobileUnit {
    /// `sizes` is the mobile's archive (Basics::archive) read through RecordSizes::from_texture.
    pub fn new(mobile_type: u16, basics: Basics, sizes: RecordSizes, female: bool) -> MobileUnit {
        MobileUnit {
            mobile_type,
            basics,
            female,
            state: State::Idle,
            orientation: 0,
            frame: 0,
            frame_speed_divisor: 1.0,
            special_transformation_completed: false,
            sizes,
            timer: 0.0,
            reversed: false,
            attack_frames: Vec::new(),
            iter: 0,
        }
    }

    /// SetSpecialTransformationCompleted: the winged Seducer flies, has no idle and casts over frames 0-3.
    pub fn set_special_transformation_completed(&mut self) {
        if self.mobile_type == MOBILE_DAEDRA_SEDUCER {
            let e = &mut self.basics;
            e.behaviour = Behaviour::Flying;
            e.corpse_texture = Some(crate::basics::Corpse {
                archive: 400,
                record: 5,
            });
            e.has_idle = Some(false);
            e.has_spell_animation = Some(true);
            e.spell_anim_frames = Some(vec![0, 1, 2, 3]);
        }
        self.special_transformation_completed = true;
    }

    /// The animation state; the server moves it through `update`'s intents and `start_transformation`.
    pub fn state(&self) -> State {
        self.state
    }

    /// The Seducer's transform, when the server starts it.
    pub fn start_transformation(&mut self) {
        self.change(State::Transform1);
    }

    fn is_one_shot(&self) -> bool {
        !matches!(self.state, State::Idle | State::Move)
    }

    fn pauses_actions(&self) -> bool {
        matches!(self.state, State::Transform1 | State::Transform2)
    }

    fn anims(&self) -> Option<&'static Anims> {
        let female_thief = self.basics.female_texture == 483 && self.female;
        state_anims(
            self.state,
            self.mobile_type,
            &self.basics,
            female_thief,
            self.special_transformation_completed,
        )
    }

    fn change(&mut self, state: State) {
        self.change_rolled(state, 1);
    }

    /// ApplyEnemyStateChange and ApplyEnemyState: seed the new state's frame.
    fn change_rolled(&mut self, state: State, roll100: i32) {
        let pair =
            |x: State, y: State| (self.state == x && state == y) || (self.state == y && state == x);
        // The JS's d100 is always 1..100; a 0 would pick the second attack sequence every time.
        let roll100 = roll100.clamp(1, 100);
        let keep_frame = !self.basics.has_idle.unwrap_or(false) && pair(State::Idle, State::Move);
        self.state = state;
        if !keep_frame {
            self.frame = 0;
            self.reversed = false;
        }
        let seed = |frames: Option<&Vec<i32>>| frames.cloned().unwrap_or_else(|| vec![0]);
        match state {
            State::Attack => {
                self.attack_frames = roll_attack_frames(&self.basics, roll100);
                self.frame = self.attack_frames[0];
                self.iter = 1;
                // A sequence may start on its hit frame: skip to the next.
                if self.frame == -1 {
                    self.frame = self.next_attack_frame().unwrap_or(0);
                }
            }
            State::Spell => {
                self.attack_frames = seed(self.basics.spell_anim_frames.as_ref());
                self.frame = self.attack_frames[0].max(0);
                self.iter = 1;
                self.reversed = false;
            }
            State::Ranged => {
                self.attack_frames = seed(self.basics.ranged_attack_anim_frames.as_ref());
                self.frame = self.attack_frames[0].max(0);
                self.iter = 1;
            }
            State::Transform1 | State::Transform2 => {
                let one = state == State::Transform1;
                self.basics.behaviour = if one {
                    Behaviour::Flying
                } else {
                    Behaviour::General
                };
                self.attack_frames = seed(if one {
                    self.basics.seducer_transform1_frames.as_ref()
                } else {
                    self.basics.seducer_transform2_frames.as_ref()
                });
                self.frame = self.attack_frames[0].max(0);
                self.iter = 1;
                self.reversed = false;
            }
            _ => {}
        }
        if self.anims().is_none() {
            self.state = State::Idle;
            self.frame = 0;
            self.reversed = false;
        }
    }

    fn next_attack_frame(&mut self) -> Option<i32> {
        let f = self.attack_frames.get(self.iter).copied();
        if f.is_some() {
            self.iter += 1;
        }
        f
    }

    fn frame_count(&self, record: u16) -> i32 {
        self.sizes.frame_count(record)
    }

    /// One update: the server's intent, then the orientation against the camera, then the fps clock.
    pub fn update(
        &mut self,
        dt: f64,
        intent: Intent,
        yaw: f64,
        feet: [f64; 3],
        camera: [f64; 3],
    ) -> Pick {
        // A non-finite dt would never leave the clock's loop below.
        let dt = if dt.is_finite() { dt } else { 0.0 };
        let st = self.state;
        if self.is_one_shot() && self.pauses_actions() {
            // A transforming Seducer takes no intent.
        } else if intent.striking && st != State::Attack {
            self.change_rolled(State::Attack, intent.attack_roll);
        } else if intent.ranged_striking && st != State::Ranged && st != State::Attack {
            self.change(State::Ranged);
        } else if intent.casting && st != State::Spell && st != State::Attack {
            self.change(State::Spell);
        } else if intent.hurting && st != State::Hurt && st != State::Attack {
            self.change(State::Hurt);
        } else if matches!(st, State::Idle | State::Move) {
            let want = if intent.moving {
                State::Move
            } else {
                State::Idle
            };
            if want != st {
                self.change(want);
            }
        }

        // A new orientation rescales the frame to the new record's count (the Ancient Lich's back diagonals have 8
        // frames where the rest have 4).
        let anims = self.anims().expect("idle always has a table");
        let o = mobile_orientation(yaw, feet, camera);
        if o != self.orientation {
            let old_n = self.frame_count(anims[self.orientation].record);
            let n = self.frame_count(anims[o].record);
            if old_n > 0 {
                self.frame = ((self.frame as f64 * n as f64) / old_n as f64).floor() as i32;
            }
            self.orientation = o;
        }

        let mut a = anims[self.orientation];
        let mut fps = if self.basics.behaviour == Behaviour::Flying
            && matches!(self.state, State::Move | State::Idle)
        {
            FLY_ANIM_SPEED
        } else {
            a.fps
        };
        let div = self.frame_speed_divisor;
        if div > 1.0 {
            fps /= div;
            if fps < 4.0 {
                fps = 4.0;
            }
        }
        self.timer += dt;
        let step_every = 1.0 / fps;
        while self.timer >= step_every {
            self.timer -= step_every;
            let before = self.state;
            self.step_frame(a);
            // A one-shot that ends here switches the table at once.
            if self.state != before {
                a = self.anims().expect("idle always has a table")[self.orientation];
            }
        }
        // OrientEnemy: the scorpion's flips are inverted.
        let flip = if self.mobile_type == MOBILE_GIANT_SCORPION {
            !a.flip
        } else {
            a.flip
        };
        Pick {
            record: a.record,
            frame: self.frame,
            flip,
        }
    }

    fn step_frame(&mut self, a: Anim) {
        let n = self.frame_count(a.record).max(1);
        if matches!(self.state, State::Attack | State::Ranged) {
            let Some(mut f) = self.next_attack_frame() else {
                self.change(State::Idle);
                return;
            };
            if f == -1 {
                match self.next_attack_frame() {
                    Some(g) => f = g,
                    None => {
                        self.change(State::Idle);
                        return;
                    }
                }
            }
            self.frame = f.min(n - 1);
            return;
        }
        self.frame = if self.reversed {
            self.frame - 1
        } else {
            self.frame + 1
        };
        if self.frame >= n || (self.reversed && self.frame <= 0) {
            if self.is_one_shot() {
                let next = match self.state {
                    State::Transform1 => State::Transform2,
                    State::Transform2 => {
                        self.set_special_transformation_completed();
                        State::Idle
                    }
                    _ => State::Idle,
                };
                self.change(next);
                return;
            }
            if a.bounce && !self.reversed {
                self.frame = (n - 2).max(0);
                self.reversed = true;
            } else {
                self.frame = 0;
                self.reversed = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_round_rounds_halves_up() {
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.6), -3.0);
    }

    #[test]
    fn a_camera_in_front_sees_orientation_zero_and_behind_four() {
        let feet = [0.0, 0.0, 0.0];
        assert_eq!(mobile_orientation(0.0, feet, [0.0, 0.0, 5.0]), 0);
        assert_eq!(mobile_orientation(0.0, feet, [0.0, 0.0, -5.0]), 4);
        for o in 0..8 {
            let cam = [3.0, 1.0, -4.0];
            assert_eq!(
                mobile_orientation(portrayed_yaw(o, feet, cam), feet, cam),
                o
            );
        }
    }
}
