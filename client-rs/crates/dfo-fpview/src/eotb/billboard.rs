//! Eye Of The Beholder's player billboard logic (src/player/eyeOfTheBeholder/eotbBillboard.js): which sprite table,
//! which record and mirror of the eight-way wheel, the facing and orientation, the frame clock's rates, the one-stroke
//! swing frames and the camera's auto-toggle table. The drawing is the body's.

use dfo_mw::jsmath::v8math;

/// The wheel: which record each of the eight orientations draws, and which of them are drawn flipped.
pub const RECORD_OFFSETS: [i32; 8] = [0, 1, 2, 3, 4, 3, 2, 1];
pub const MIRRORED: [bool; 8] = [false, true, true, true, false, false, false, false];
pub const ORIENTATIONS: i32 = 8;
pub const ANGLE_PER_ORIENTATION: f64 = 45.0;

pub const ARCHIVE_FOOT: i32 = 112364;
pub const ARCHIVE_HORSE: i32 = 112382;
pub const ARCHIVE_LYCAN: i32 = 112380;

/// DFU's LycanthropyTypes: the wereboar (2) takes 112381, every other value 112380.
pub fn lycan_archive(lycanthropy_type: i32) -> i32 {
    ARCHIVE_LYCAN + i32::from(lycanthropy_type == 2)
}

/// The 21 tables: (name, base record, the constructor's ignored frames argument, the clip length the mod runs).
pub const TABLES: [(&str, i32, i32, i32); 21] = [
    ("Idle", 0, 0, 1),
    ("Move", 5, 0, 4),
    ("Death", 10, 0, 2),
    ("IdleMelee", 15, 0, 1),
    ("MoveMelee", 20, 0, 2),
    ("AttackMelee", 25, 0, 6),
    ("IdleRanged", 30, 3, 1),
    ("MoveRanged", 35, 3, 2),
    ("AttackRanged", 40, 0, 4),
    ("IdleSpell", 45, 0, 2),
    ("MoveSpell", 50, 0, 2),
    ("AttackSpell", 55, 0, 4),
    ("IdleHorse", 0, 0, 1),
    ("MoveHorse", 5, 0, 8),
    ("GallopHorse", 10, 0, 8),
    ("IdleLycan", 0, 0, 1),
    ("MoveLycan", 5, 0, 4),
    ("IdleMeleeLycan", 15, 0, 1),
    ("MoveMeleeLycan", 20, 0, 2),
    ("AttackMeleeLycan", 25, 0, 3),
    ("DeathLycan", 10, 0, 2),
];

fn table(name: &str) -> Option<&'static (&'static str, i32, i32, i32)> {
    TABLES.iter().find(|t| t.0 == name)
}

/// A table's base record, or None for no such table.
pub fn table_base(name: &str) -> Option<i32> {
    table(name).map(|t| t.1)
}

/// TABLE_FRAMES: the clip length; 1 for an unknown table.
pub fn frame_count(name: &str) -> i32 {
    table(name).map_or(1, |t| t.3)
}

/// Which archive a table draws from: foot, horse or lycanthrope.
pub fn table_archive(name: &str, on_foot: i32, on_horse: i32, lycanthropy_type: i32) -> i32 {
    if name.ends_with("Horse") {
        ARCHIVE_HORSE + on_horse
    } else if name.ends_with("Lycan") {
        lycan_archive(lycanthropy_type)
    } else {
        ARCHIVE_FOOT + on_foot
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BillboardState {
    pub record: i32,
    pub mirror: bool,
    pub frames: i32,
}

pub fn wheel_index(orientation: i32) -> usize {
    orientation.rem_euclid(ORIENTATIONS) as usize
}

/// One state of one table: its record and whether it is flipped, off the wheel.
pub fn state_for(name: &str, orientation: i32) -> Option<BillboardState> {
    let t = table(name)?;
    let i = wheel_index(orientation);
    Some(BillboardState { record: t.1 + RECORD_OFFSETS[i], mirror: MIRRORED[i], frames: t.2 })
}

/// Mathf.RoundToInt: halves to even.
pub fn round_to_int(v: f64) -> f64 {
    let f = v.floor();
    if v - f != 0.5 {
        return dfo_mw::jsmath::js_round(v);
    }
    if f % 2.0 == 0.0 {
        f
    } else {
        f + 1.0
    }
}

/// Vector3.SignedAngle(from, to, up) on [x, z]: degrees from the first to the second, clockwise seen from above; 0
/// when either is zero.
pub fn signed_angle_y(from: [f64; 3], to: [f64; 3]) -> f64 {
    if (from[0] == 0.0 && from[2] == 0.0) || (to[0] == 0.0 && to[2] == 0.0) {
        return 0.0;
    }
    let a = v8math::atan2(from[0], from[2]);
    let b = v8math::atan2(to[0], to[2]);
    let mut d = (b - a) * (180.0 / std::f64::consts::PI);
    while d > 180.0 {
        d -= 360.0;
    }
    while d <= -180.0 {
        d += 360.0;
    }
    d
}

/// UpdateOrientation's snap: the angle from the camera to the facing, in eighths, negated.
pub fn orientation_for(facing: [f64; 3], to_camera: [f64; 3]) -> i32 {
    let angle = signed_angle_y(to_camera, facing);
    let o = -round_to_int(angle / ANGLE_PER_ORIENTATION);
    (o as i32).rem_euclid(ORIENTATIONS)
}

/// The facing a frame portrays: the bearing to the camera turned back by the picture's angle, in (-pi, pi]; None
/// with no line of sight.
pub fn portrayed_yaw(orientation: i32, to_camera: [f64; 3]) -> Option<f64> {
    if to_camera[0] == 0.0 && to_camera[2] == 0.0 {
        return None;
    }
    let y = v8math::atan2(to_camera[0], to_camera[2])
        - (orientation as f64 * ANGLE_PER_ORIENTATION * std::f64::consts::PI) / 180.0;
    Some(v8math::atan2(v8math::sin(y), v8math::cos(y)))
}

/// UpdateOrientation's facing inputs.
#[derive(Clone, Copy, Debug)]
pub struct FacingInput {
    pub turn_to_view: i32,
    pub floating: bool,
    pub animating: bool,
    pub sheathed: bool,
    pub spellcasting: bool,
    pub stopped: bool,
    /// Come Sail Away's boat heading while sailing.
    pub boat_forward: Option<[f64; 3]>,
}

impl Default for FacingInput {
    fn default() -> Self {
        Self {
            turn_to_view: 2,
            floating: false,
            animating: false,
            sheathed: true,
            spellcasting: false,
            stopped: true,
            boat_forward: None,
        }
    }
}

/// UpdateOrientation's facing, flattened (y 0).
pub fn facing_for(
    s: &FacingInput,
    move_dir: Option<[f64; 3]>,
    last_move_direction: Option<[f64; 3]>,
    camera_forward: [f64; 3],
) -> [f64; 3] {
    let zero = |v: Option<[f64; 3]>| v.is_none_or(|v| v[0] == 0.0 && v[2] == 0.0);
    let mut mv = move_dir.unwrap_or([0.0; 3]);
    if zero(move_dir) {
        mv = if zero(last_move_direction) { camera_forward } else { last_move_direction.unwrap() };
    }
    let moving = || if s.stopped { last_move_direction.unwrap_or([0.0; 3]) } else { mv };
    let mut facing = camera_forward;
    if !s.floating {
        if s.turn_to_view > 2 {
            facing = camera_forward;
        } else if s.turn_to_view > 1 {
            facing = if s.animating || !s.sheathed || s.spellcasting { camera_forward } else { moving() };
        } else if s.turn_to_view > 0 {
            facing = if s.animating { camera_forward } else { moving() };
        } else {
            facing = moving();
        }
    }
    if let Some(b) = s.boat_forward {
        facing = b;
    }
    [facing[0], 0.0, facing[2]]
}

pub const FRAME_TIME_ON_FOOT: f64 = 0.25;
pub const FRAME_TIME_RIDING: f64 = 0.0625;

/// get_frameTime: seconds a frame.
pub fn frame_time(riding: bool, walk_anim_speed_mod: f64) -> f64 {
    (if riding { FRAME_TIME_RIDING } else { FRAME_TIME_ON_FOOT }) * (2.0 - walk_anim_speed_mod)
}

/// LoopIdleBillboard's speed modifier: a run halves the frame, a crouch and a sneak each double it.
pub fn speed_mod(running: bool, crouching: bool, sneaking: bool) -> f64 {
    let mut m = 1.0;
    if running {
        m *= 0.5;
    }
    if crouching {
        m *= 2.0;
    }
    if sneaking {
        m *= 2.0;
    }
    m
}

/// The frames of the walk that land a foot.
pub fn is_footstep_frame(frame: i32, riding: bool) -> bool {
    frame % (if riding { 4 } else { 2 }) == 0
}

pub const GALLOP_SPEED: f64 = 10.0;

/// |MoveDirection.xz| as the table reads it.
pub fn table_move_speed(forward: bool, strafe: bool, speed: f64) -> f64 {
    if forward || strafe {
        speed * if forward && strafe { std::f64::consts::FRAC_1_SQRT_2 } else { 1.0 }
    } else {
        0.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TableInput {
    pub transformed: bool,
    pub riding: bool,
    pub stopped: bool,
    pub sheathed: bool,
    pub spellcasting: bool,
    pub using_bow: bool,
    pub move_speed: f64,
    pub ready_stance: i32,
}

impl Default for TableInput {
    fn default() -> Self {
        Self {
            transformed: false,
            riding: false,
            stopped: true,
            sheathed: true,
            spellcasting: false,
            using_bow: false,
            move_speed: 0.0,
            ready_stance: 2,
        }
    }
}

/// LoopIdleBillboard's table.
pub fn choose_table(s: &TableInput) -> &'static str {
    if s.transformed {
        if s.stopped {
            return if s.sheathed { "IdleLycan" } else { "IdleMeleeLycan" };
        }
        return "MoveLycan";
    }
    if s.stopped {
        if s.riding {
            return "IdleHorse";
        }
        if s.ready_stance > 0 {
            if s.spellcasting {
                return "IdleSpell";
            }
            if !s.sheathed {
                return if s.using_bow { "IdleRanged" } else { "IdleMelee" };
            }
        }
        return "Idle";
    }
    if s.riding {
        return if s.move_speed > GALLOP_SPEED { "GallopHorse" } else { "MoveHorse" };
    }
    if s.ready_stance > 1 {
        if s.spellcasting {
            return "MoveSpell";
        }
        if !s.sheathed {
            return if s.using_bow { "MoveRanged" } else { "MoveMelee" };
        }
    }
    "Move"
}

pub fn death_table(transformed: bool) -> &'static str {
    if transformed {
        "DeathLycan"
    } else {
        "Death"
    }
}

/// The sprite key the bundle ships: `<archive>_<record>-<frame>`.
pub fn sprite_key(archive: i32, record: i32, frame: i32) -> String {
    format!("{archive}_{record}-{frame}")
}

/// Graphics.AttackStrings: None 0, Mirror 1, PingPong 2, Mixed 3.
pub mod string {
    pub const NONE: i32 = 0;
    pub const MIRROR: i32 = 1;
    pub const PING_PONG: i32 = 2;
    pub const MIXED: i32 = 3;
}

/// GetMeleeAnimTickTime: the weapon's frame time times its five frames over the clip's.
pub fn melee_anim_tick_time(anim_time: f64, frames: f64) -> f64 {
    (anim_time * 5.0) / frames
}

pub const RANGED_TICK: f64 = 0.125;
pub const SPELL_TICK: f64 = 0.125;
pub const LYCAN_TICK: f64 = 0.125;
pub const DEATH_TICK: f64 = 0.5;

/// A blow plays one stroke: an even blow the first half of the clip, an odd one the second.
pub fn melee_stroke_frames(n: i32, blow: i32) -> Vec<i32> {
    let len = n.max(0);
    let half = len >> 1;
    if half < 1 {
        return forward_frames(len);
    }
    let from = if blow.rem_euclid(2) != 0 { half } else { 0 };
    let count = if from != 0 { len - half } else { half };
    (0..count).map(|i| from + i).collect()
}

pub fn forward_frames(n: i32) -> Vec<i32> {
    (0..n.max(0)).collect()
}

/// PlayAnimationHoldCoroutine's draw: n-2 down to 0.
pub fn hold_draw_frames(n: i32) -> Vec<i32> {
    (0..(n - 1).max(0)).map(|i| n - 2 - i).collect()
}

pub const MIRROR_TABLES: [&str; 12] = [
    "Idle",
    "IdleLycan",
    "Move",
    "MoveMelee",
    "MoveSpell",
    "MoveLycan",
    "IdleMelee",
    "IdleSpell",
    "IdleMeleeLycan",
    "AttackMelee",
    "AttackSpell",
    "AttackMeleeLycan",
];

/// UpdateBillboard's Mirror string: only the front and back, only while the count is odd.
pub fn mirror_flips(attack_strings: i32, table: &str, orientation: i32, mirror_count: i32) -> bool {
    if attack_strings != string::MIRROR && attack_strings != string::MIXED {
        return false;
    }
    if !MIRROR_TABLES.contains(&table) {
        return false;
    }
    if orientation != 0 && orientation != 4 {
        return false;
    }
    mirror_count % 2 == 1
}

pub fn mirror_revert_time(mirror_time: f64, first_person: bool) -> f64 {
    if first_person {
        0.1
    } else {
        mirror_time
    }
}

pub const DELAYED_FRAMES: i32 = 3;
pub const ORIENTATION_TIME: f64 = 0.1;

/// AutoTogglePerspective's rows, in the settings' order.
pub const AUTO_TOGGLE_ROWS: [&str; 7] =
    ["OnFoot", "OnFootMelee", "OnFootRanged", "OnFootSpell", "OnHorse", "OnHorseReady", "OnLycan"];

/// AutoTogglePerspective's options: 0 leaves the view, 1 first person, 2 third.
pub mod auto_toggle {
    pub const DONT_CHANGE: i32 = 0;
    pub const FIRST_PERSON: i32 = 1;
    pub const THIRD_PERSON: i32 = 2;
}

/// The five `is*Previous` flags LateUpdate keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToggleFlags {
    pub transformed: bool,
    pub riding: bool,
    pub spellcasting: bool,
    pub sheathed: bool,
    pub ranged: bool,
}

/// LateUpdate's table: three "just changed" blocks and a fan-out; the rows to apply, in order.
pub fn auto_toggle_rows(now: &ToggleFlags, prev: Option<&ToggleFlags>, forced: bool) -> Vec<&'static str> {
    let p = prev.copied().unwrap_or_default();
    let mut rows = Vec::new();
    let mut changed = forced;
    if now.transformed {
        if p.transformed != now.transformed {
            rows.push("OnLycan");
        }
    } else if p.transformed != now.transformed {
        changed = true;
    }
    if now.riding {
        if p.riding != now.riding {
            rows.push("OnHorse");
        }
    } else if p.riding != now.riding {
        changed = true;
    }
    if now.spellcasting {
        if p.spellcasting != now.spellcasting {
            rows.push("OnFootSpell");
        }
    } else if p.spellcasting != now.spellcasting {
        changed = true;
    }
    let fan = || {
        if !now.sheathed {
            if now.riding {
                "OnHorseReady"
            } else if now.ranged {
                "OnFootRanged"
            } else {
                "OnFootMelee"
            }
        } else if now.riding {
            "OnHorse"
        } else {
            "OnFoot"
        }
    };
    if changed {
        rows.push(fan());
    } else if !now.sheathed {
        if p.sheathed != now.sheathed || p.ranged != now.ranged {
            rows.push(fan());
        }
    } else if p.sheathed != now.sheathed {
        rows.push(fan());
    }
    rows
}
