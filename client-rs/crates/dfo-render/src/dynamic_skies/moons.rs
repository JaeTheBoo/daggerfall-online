//! The moons (src/systems/dynamicSkies/dynamicSkies.js ChangeLunarPhases, ApplyOrbitCalculations and the CPU twin of MoonFunctions.cginc):
//! each moon's phase and its progress through it, the orbits both take for a date, and where a moon stands on the
//! dome. The date comes from the classic minute clock (src/systems/gameDate.js dateFromClassicMinutes).

use super::material::Material;
use std::f64::consts::PI;

const DAYS_PER_MONTH: f64 = 30.0;
const MONTHS_PER_YEAR: f64 = 12.0;
const CLASSIC_EPOCH_IN_SECONDS: f64 = 12566016000.0;

/// src/systems/gameDate.js's date record (year, month and day counted from zero).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameDate {
    pub year: f64,
    pub month: f64,
    pub day: f64,
    pub hour: f64,
    pub minute: f64,
    pub second: f64,
}

/// src/systems/gameDate.js dateFromClassicMinutes.
pub fn date_from_classic_minutes(minutes: f64) -> GameDate {
    let time = CLASSIC_EPOCH_IN_SECONDS + minutes * 60.0;
    let dayclock = time % 86400.0;
    let mut dayno = (time / 86400.0).floor();
    let second = dayclock % 60.0;
    let minute = ((dayclock % 3600.0) / 60.0).floor();
    let hour = (dayclock / 3600.0).floor();
    let year = (dayno / 360.0).floor();
    dayno -= year * 360.0;
    let month = (dayno / DAYS_PER_MONTH).floor();
    let day = dayno - month * DAYS_PER_MONTH;
    GameDate { year, month, day, hour, minute, second }
}

fn day_of_year(d: &GameDate) -> f64 {
    d.month * DAYS_PER_MONTH + (d.day + 1.0)
}

/// src/systems/gameDate.js LUNAR_PHASES (None is -1).
pub const NONE: i32 = -1;
pub const NEW: i32 = 0;
pub const ONE_WAX: i32 = 1;
pub const HALF_WAX: i32 = 2;
pub const THREE_WAX: i32 = 3;
pub const FULL: i32 = 4;
pub const THREE_WANE: i32 = 5;
pub const HALF_WANE: i32 = 6;
pub const ONE_WANE: i32 = 7;

fn moon_ratio(d: &GameDate, masser: bool) -> f64 {
    (day_of_year(d) + d.year * MONTHS_PER_YEAR * DAYS_PER_MONTH + if masser { 3.0 } else { -1.0 }) % 32.0
}

/// src/systems/gameDate.js lunarPhase.
pub fn lunar_phase(d: &GameDate, masser: bool) -> i32 {
    if d.year < 0.0 {
        return NONE;
    }
    let r = moon_ratio(d, masser);
    match r {
        _ if r == 0.0 => FULL,
        _ if r == 16.0 => NEW,
        _ if r <= 5.0 => THREE_WANE,
        _ if r <= 10.0 => HALF_WANE,
        _ if r <= 15.0 => ONE_WANE,
        _ if r <= 22.0 => ONE_WAX,
        _ if r <= 28.0 => HALF_WAX,
        _ => THREE_WAX,
    }
}

/// LunarPhaseStates: a phase's X angle.
pub fn lunar_phase_x(phase: i32) -> Option<f64> {
    Some(match phase {
        NEW => 180.0,
        ONE_WAX => 135.0,
        HALF_WAX => 90.0,
        THREE_WAX => 45.0,
        FULL => 0.0,
        THREE_WANE => -45.0,
        HALF_WANE => -90.0,
        ONE_WANE => -135.0,
        _ => return None,
    })
}

/// GetLunarPhaseLength, in days.
pub fn lunar_phase_length(phase: i32) -> f64 {
    match phase {
        THREE_WANE | HALF_WANE | ONE_WANE => 5.0,
        ONE_WAX | HALF_WAX => 6.0,
        THREE_WAX => 3.0,
        _ => 1.0,
    }
}

/// GetPhaseDayOffset: the day within the phase, from the 32-day ratio.
pub fn phase_day_offset(r: f64) -> f64 {
    match r {
        _ if r == 0.0 || r == 16.0 => 0.0,
        _ if r <= 5.0 => r - 1.0,
        _ if r <= 10.0 => r - 6.0,
        _ if r <= 15.0 => r - 11.0,
        _ if r <= 22.0 => r - 17.0,
        _ if r <= 28.0 => r - 23.0,
        _ if r <= 31.0 => r - 29.0,
        _ => 0.0,
    }
}

/// GetNextLunarPhase.
pub fn next_lunar_phase(phase: i32) -> i32 {
    match phase {
        NEW..=THREE_WANE | HALF_WANE => phase + 1,
        ONE_WANE => NEW,
        _ => NONE,
    }
}

/// InterpolateAngle: the short way round.
pub fn interpolate_angle(start: f64, end: f64, t: f64) -> f64 {
    let mut delta = end - start;
    if delta > 180.0 {
        delta -= 360.0;
    } else if delta < -180.0 {
        delta += 360.0;
    }
    start + t * delta
}

/// One moon's phase, its progress through it and its X angle toward the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseState {
    pub phase: i32,
    pub progress: f64,
    pub interpolated_x: f64,
    pub moon_ratio: f64,
}

/// lunarPhaseState: one moon's half of ChangeLunarPhases.
pub fn lunar_phase_state(d: &GameDate, masser: bool) -> PhaseState {
    let phase = lunar_phase(d, masser);
    let day = 86400.0;
    let second_of_day = d.hour * 3600.0 + d.minute * 60.0 + d.second.trunc();
    let r = moon_ratio(d, masser);
    let progress = (phase_day_offset(r) * day + second_of_day) / (lunar_phase_length(phase) * day);
    let interpolated_x = match (lunar_phase_x(phase), lunar_phase_x(next_lunar_phase(phase))) {
        (Some(x), Some(nx)) => interpolate_angle(x, nx, progress),
        _ => 0.0,
    };
    PhaseState { phase, progress, interpolated_x, moon_ratio: r }
}

/// applyLunarPhases: ChangeLunarPhases and ApplyOrbitCalculations for a date, written into the material.
pub fn apply_lunar_phases(m: &mut Material, d: &GameDate) -> (PhaseState, PhaseState) {
    let ma = lunar_phase_state(d, true);
    let se = lunar_phase_state(d, false);
    let orbit_speed = 0.0000725;
    let mut ma_offset = ma.interpolated_x + 180.0;
    let mut se_offset = se.interpolated_x + 180.0;
    if ma.phase == ONE_WANE {
        ma_offset += 15.0 * ma.progress;
    } else if ma.phase == NEW {
        ma_offset -= 5.0;
    }
    if se.phase == ONE_WANE {
        se_offset += 20.0 * se.progress;
    } else if se.phase == NEW {
        se_offset -= 5.0;
    }
    let deg = PI / 180.0;
    let mut ma_z = -20.0 * (deg * ma.interpolated_x).sin();
    let mut se_z = -30.0 * (deg * se.interpolated_x).sin();
    if ma.phase == ONE_WANE {
        ma_z += 15.0 * ma.progress;
    }
    if se.phase == ONE_WANE {
        se_z += 20.0 * se.progress;
    }
    m.set_v("_MoonOrbitAngle", &[270.0, 90.0, ma_z, 0.0]);
    m.set_f("_MoonOrbitSpeed", orbit_speed);
    m.set_f("_MoonOrbitOffset", ma_offset);
    m.set_v("_SecundaOrbitAngle", &[270.0, 90.0, se_z, 0.0]);
    m.set_f("_SecundaOrbitSpeed", orbit_speed);
    m.set_f("_SecundaOrbitOffset", se_offset);
    m.set_v("_MoonPhase", &[ma.interpolated_x, 0.0, 0.0, 0.0]);
    m.set_v("_SecundaPhase", &[se.interpolated_x, 0.0, 0.0, 0.0]);
    (ma, se)
}

type V3 = [f64; 3];

fn norm3(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let l = if l == 0.0 { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}
fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot3(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// RotateWorldPosition: the cginc's float3x3 written in rows, rows dot position.
pub fn rotate_world_position(p: V3, rot: V3) -> V3 {
    let (sx, cx) = rot[0].sin_cos();
    let (sy, cy) = rot[1].sin_cos();
    let (sz, cz) = rot[2].sin_cos();
    let r0 = [cy * cz, -cy * sz, sy];
    let r1 = [cx * sz + sx * sy * cz, cx * cz - sx * sy * sz, -sx * cy];
    let r2 = [sx * sz - cx * sy * cz, sx * cz + cx * sy * sz, cx * cy];
    [dot3(r0, p), dot3(r1, p), dot3(r2, p)]
}

/// ElipsePosition.
pub fn ellipse_position(maj_min: [f64; 2], angle: f64) -> V3 {
    norm3([maj_min[0] * angle.cos(), 0.0, maj_min[1] * angle.sin()])
}

/// GetOrbitPosition.
pub fn orbit_position(offset_angles: &[f64], maj_min: [f64; 2], angle: f64) -> V3 {
    let d = PI / 180.0;
    rotate_world_position(
        ellipse_position(maj_min, angle),
        [offset_angles[0] * d, offset_angles[1] * d, offset_angles[2] * d],
    )
}

/// RotateArbitraryAxis: the axis-angle matrix, rows again.
pub fn rotate_arbitrary_axis(v: V3, angle_deg: f64, axis: V3) -> V3 {
    let r = (angle_deg * PI) / 180.0;
    let (s, c) = r.sin_cos();
    let t = 1.0 - c;
    let [ax, ay, az] = axis;
    let r0 = [c + ax * ax * t, ax * ay * t - az * s, ax * az * t + ay * s];
    let r1 = [ay * ax * t + az * s, c + ay * ay * t, ay * az * t - ax * s];
    let r2 = [az * ax * t - ay * s, az * ay * t + ax * s, c + az * az * t];
    [dot3(r0, v), dot3(r1, v), dot3(r2, v)]
}

/// moonDirection: where a moon is, as the fragment shader places it. `which` is "Moon" (Masser) or "Secunda".
pub fn moon_direction(m: &Material, which: &str, world_time: f64) -> V3 {
    let angle = world_time * m.f(&format!("_{which}OrbitSpeed"));
    let maj_min = [m.f(&format!("_{which}SemiMajAxis")), m.f(&format!("_{which}SemiMinAxis"))];
    let orbit = m.v(&format!("_{which}OrbitAngle")).to_vec();
    let current = orbit_position(&orbit, maj_min, angle);
    let prev = orbit_position(&orbit, maj_min, angle - 1.0);
    let up = norm3(cross3(current, prev));
    norm3(rotate_arbitrary_axis(current, m.f(&format!("_{which}OrbitOffset")), up))
}
