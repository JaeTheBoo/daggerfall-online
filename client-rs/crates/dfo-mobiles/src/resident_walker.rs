//! A living-world townsperson's body on the street (src/characters/residentWalker.js): DFU's walker billboard - the
//! move wheel (records 0-4, mirrored, 4 fps), the idle record (5, the watch's 15, 1 fps) - worn on a yaw of its own.
//! Where the resident stands is the day's (the server's); this only picks the picture. Standing, a resident keeps the
//! way they face on the wheel's stand frame, and now and then stirs: a glance aside or a shift of weight, on the
//! body's own xorshift stream. Armed, they wear their class's eight-way sprite; keeping their place, a still picture.

use crate::basics::Basics;
use crate::person::{
    MOVE_FLIPS, MOVE_RECORDS, PERSON_GUARD_IDLE_RECORD, PERSON_IDLE_FPS, PERSON_IDLE_RECORD, PERSON_MOVE_FPS,
};
use crate::size::RecordSizes;
use crate::traveller_sprites::FlatAnim;
use crate::unit::{mobile_orientation, Intent, MobileUnit, Pick};

/// The stand's frame on the front and back records.
pub const STAND_FRAME: i64 = 0;
/// Seconds between stirs, drawn in this range.
pub const IDLE_EVERY_S: [f64; 2] = [3.0, 7.0];
pub const IDLE_GLANCE_S: f64 = 1.6;
pub const IDLE_GLANCE_YAW: f64 = 0.85;
pub const IDLE_SHIFT_FPS: f64 = 3.0;
pub const IDLE_SHIFT_FRAMES: [i64; 3] = [1, 2, 1];
pub const SIDE_STAND_FRAME: i64 = 1;
pub const SIDE_SHIFT_FRAMES: [i64; 2] = [3, 3];
pub const GUARD_SHIFT_FRAMES: [i64; 2] = [2, 2];
/// The records a shift plays its own frames on (front and back).
pub const SHIFT_RECORDS: [u16; 2] = [0, 4];

/// standFrameOf.
pub fn stand_frame_of(rec: u16, guard: bool) -> i64 {
    if SHIFT_RECORDS.contains(&rec) || guard {
        STAND_FRAME
    } else {
        SIDE_STAND_FRAME
    }
}
/// shiftFramesOf: the shift's frames on `rec`, None for the watch on a side record.
pub fn shift_frames_of(rec: u16, guard: bool) -> Option<&'static [i64]> {
    let front = SHIFT_RECORDS.contains(&rec);
    match (guard, front) {
        (true, true) => Some(&GUARD_SHIFT_FRAMES),
        (true, false) => None,
        (false, true) => Some(&IDLE_SHIFT_FRAMES),
        (false, false) => Some(&SIDE_SHIFT_FRAMES),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkState {
    Idle,
    Move,
    Stand,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stir {
    Glance,
    Shift,
}
/// A still picture stood as: an NPC flat's archive and record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StillLook {
    pub archive: u16,
    pub record: u16,
    pub frame_count: i64,
}

/// One resident's billboard.
#[derive(Clone, Debug)]
pub struct ResidentWalker {
    pub archive: u16,
    pub guard: bool,
    /// Whether the day has it walking this frame.
    pub moving: bool,
    /// The way it faces, a world yaw (0 is +z).
    pub yaw: f64,
    /// The walk wheel's cadence as a share of the walk's (a run is twice).
    pub pace: f64,
    /// The talk seed the street set (None: still in the pool).
    pub talk_seed: Option<u32>,
    /// One of a circle or an incident at their spot: they never glance away.
    pub attending: bool,
    pub state: WalkState,
    pub stir: Option<Stir>,
    pub own_archive: u16,
    pub class_archive: u16,
    pub cls: Option<u16>,
    pub armed: bool,
    pub still_look: Option<StillLook>,
    pub still_role: Option<String>,
    unit: Option<MobileUnit>,
    still_anim: Option<FlatAnim>,
    frame: i64,
    timer: f64,
    stir_t: f64,
    stir_next: f64,
    stir_side: f64,
    stir_rng: u32,
    stir_of: Option<u32>,
}

impl ResidentWalker {
    /// `nth` the count of bodies made so far, this one included (the JS's module counter): two bodies made together
    /// never stir as one.
    pub fn new(archive: u16, guard: bool, nth: u32) -> ResidentWalker {
        ResidentWalker {
            archive,
            guard,
            moving: false,
            yaw: 0.0,
            pace: 1.0,
            talk_seed: None,
            attending: false,
            state: WalkState::Idle,
            stir: None,
            own_archive: archive,
            class_archive: archive,
            cls: None,
            armed: false,
            still_look: None,
            still_role: None,
            unit: None,
            still_anim: None,
            frame: 0,
            timer: 0.0,
            stir_t: 0.0,
            stir_next: 0.0,
            stir_side: 1.0,
            stir_rng: (nth.wrapping_mul(0x9e3779b1) ^ archive as u32),
            stir_of: None,
        }
    }

    /// The way the body is drawn facing: its yaw, turned by a glance under way.
    pub fn shown_yaw(&self) -> f64 {
        if self.stir == Some(Stir::Glance) && !self.attending {
            self.yaw + self.stir_side * IDLE_GLANCE_YAW
        } else {
            self.yaw
        }
    }

    fn stir_draw(&mut self) -> f64 {
        if let Some(s) = self.talk_seed.filter(|&s| Some(s) != self.stir_of) {
            self.stir_of = Some(s);
            self.stir_rng = s ^ 0x57a11d;
        }
        if self.stir_rng == 0 {
            self.stir_rng = 1;
        }
        let mut x = self.stir_rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.stir_rng = x;
        x as f64 / 4294967296.0
    }

    fn stand_life(&mut self, dt: f64) {
        if self.stir_next <= 0.0 {
            self.stir_next = IDLE_EVERY_S[0] + self.stir_draw() * (IDLE_EVERY_S[1] - IDLE_EVERY_S[0]);
        }
        if let Some(st) = self.stir {
            self.stir_t += dt;
            let len = if st == Stir::Glance { IDLE_GLANCE_S } else { IDLE_SHIFT_FRAMES.len() as f64 / IDLE_SHIFT_FPS };
            if self.stir_t >= len {
                self.stir = None;
                self.stir_t = 0.0;
                self.stir_next = 0.0;
            }
            return;
        }
        self.stir_next -= dt;
        if self.stir_next > 0.0 {
            return;
        }
        self.stir = Some(if self.stir_draw() < 0.5 && !self.attending { Stir::Glance } else { Stir::Shift });
        self.stir_side = if self.stir_draw() < 0.5 { -1.0 } else { 1.0 };
        self.stir_t = 0.0;
    }

    fn stand_frame(&self, n: i64, rec: u16) -> i64 {
        let stand = stand_frame_of(rec, self.guard);
        match shift_frames_of(rec, self.guard) {
            Some(frames) if self.stir == Some(Stir::Shift) && n >= 4 => {
                let i = ((frames.len() - 1) as f64).min((self.stir_t * IDLE_SHIFT_FPS).floor()) as usize;
                frames[i] % n
            }
            _ => stand.min(n - 1),
        }
    }

    /// A resident's own outfit (the body dressed as another resident).
    pub fn set_identity(&mut self, archive: u16, guard: bool) {
        self.archive = archive;
        self.guard = guard;
        self.own_archive = archive;
        self.class_archive = archive;
        self.unit = None;
        self.armed = false;
        self.cls = None;
        self.still_look = None;
        self.still_role = None;
        self.still_anim = None;
    }

    /// Into their gear (the class sprite: its mobile, row, archive, sizes and sex) or, None, out of it.
    pub fn arm(&mut self, look: Option<(u16, Basics, u16, RecordSizes, bool)>) {
        if let Some((mobile_type, basics, archive, sizes, female)) = look {
            self.unit = Some(MobileUnit::new(mobile_type, basics, sizes, female));
            self.class_archive = archive;
            self.cls = Some(mobile_type);
            self.armed = true;
        } else if self.armed {
            self.unit = None;
            self.class_archive = self.own_archive;
            self.cls = None;
            self.armed = false;
        }
        if self.still_look.is_none() {
            self.archive = self.class_archive;
        }
        self.frame = 0;
        self.timer = 0.0;
    }

    /// Standing as a still picture (its kind `role`), or, None, themselves again.
    pub fn still(&mut self, look: Option<StillLook>, role: Option<&str>) {
        self.still_role = look.and(role.map(str::to_string));
        if let Some(l) = look {
            self.still_look = Some(l);
            self.still_anim = Some(FlatAnim::new(l.archive, l.frame_count));
            self.archive = l.archive;
        } else if self.still_look.is_some() {
            self.still_look = None;
            self.still_anim = None;
            self.archive = self.class_archive;
        }
        self.frame = 0;
        self.timer = 0.0;
    }

    /// One frame of the billboard: `wants_to_stop` the street's politeness gate (stands it to face the player);
    /// `frame_count(record, archive)` the archive's frames on a record.
    pub fn update(
        &mut self,
        dt: f64,
        feet: [f64; 3],
        camera: [f64; 3],
        wants_to_stop: bool,
        frame_count: &dyn Fn(u16, u16) -> i64,
    ) -> Pick {
        if let (Some(l), Some(anim)) = (self.still_look, self.still_anim.as_mut()) {
            return Pick { record: l.record, frame: anim.tick(dt) as i32, flip: false };
        }
        if let (true, Some(unit)) = (self.armed, self.unit.as_mut()) {
            let intent = Intent { moving: self.moving && !wants_to_stop, ..Intent::default() };
            return unit.update(dt, intent, self.yaw, feet, camera);
        }
        let st = if wants_to_stop {
            WalkState::Idle
        } else if self.moving {
            WalkState::Move
        } else {
            WalkState::Stand
        };
        if st != self.state {
            self.state = st;
            self.frame = 0;
            self.timer = 0.0;
            self.stir = None;
            self.stir_t = 0.0;
            self.stir_next = 0.0;
        }
        if st == WalkState::Stand {
            self.stand_life(dt);
        }
        let fps = if st == WalkState::Idle { PERSON_IDLE_FPS } else { PERSON_MOVE_FPS * self.pace };
        self.timer += dt;
        while self.timer >= 1.0 / fps {
            self.timer -= 1.0 / fps;
            self.frame += 1;
        }
        if st == WalkState::Idle {
            let rec = if self.guard { PERSON_GUARD_IDLE_RECORD } else { PERSON_IDLE_RECORD };
            let n = frame_count(rec, self.archive).max(1);
            return Pick { record: rec, frame: (self.frame % n) as i32, flip: false };
        }
        let o = mobile_orientation(if st == WalkState::Stand { self.shown_yaw() } else { self.yaw }, feet, camera);
        let rec = MOVE_RECORDS[o];
        let n = frame_count(rec, self.archive).max(1);
        let frame = if st == WalkState::Stand { self.stand_frame(n, rec) } else { self.frame % n };
        Pick { record: rec, frame: frame as i32, flip: MOVE_FLIPS[o] }
    }
}
