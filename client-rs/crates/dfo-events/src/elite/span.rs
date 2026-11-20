//! A span's moving pieces as the client predicts them, ported from `src/net/eliteGates/egSpanLaw.js`: where a drift,
//! rail, drum, beat, moon branch or slag crust stands at a moment and whether it holds, the pendulums, vents and slag
//! spouts, and a practice course's steps laid from its sections.
//!
//! The span solver and the bridge pairing (`egSpanPairs`, `egBridgeOf`, `egBridgeAhead`, `egCourseOf` on a routed hall)
//! need the hall generator's routes and are not ported.

use dfo_motor::jsmath;
use serde_json::Value;

/// The pendulum's reach either side.
pub const EG_PEND_REACH: f64 = 2.6;
/// The pendulum's half size.
pub const EG_PEND_HALF: f64 = 0.5;
/// A body's radius.
pub const EG_BODY_R: f64 = 0.35;
/// The least clearance a pendulum leaves.
pub const EG_PEND_CLEAR_MIN: f64 = 0.8;
/// A body's height under a pendulum.
pub const EG_PEND_BODY_H: f64 = 1.8;
/// A vent's radius.
pub const EG_VENT_R: f64 = 1.5;
/// How long a vent fires.
pub const EG_VENT_FIRE_S: f64 = 0.5;
/// A vent's tell.
pub const EG_VENT_TELL_S: f64 = 1.0;
/// A beat platform's cycle.
pub const EG_BEAT_CYCLE_S: f64 = 3.6;
/// How long a beat platform is solid each cycle.
pub const EG_BEAT_SOLID_S: f64 = 2.4;
/// How long it blinks before it goes.
pub const EG_BEAT_BLINK_S: f64 = 0.4;
/// How long a crumbling step holds after it is touched.
pub const EG_CRUMBLE_DELAY_S: f64 = 0.7;
/// The pieces that crumble.
pub const EG_CRUMBLE_KINDS: [&str; 2] = ["crumble", "bone"];
/// The height of a drop's wall.
pub const EG_DROP_WALL_H: f64 = 7.5;
/// The moon beam's pace.
pub const EG_MOON_MPS: f64 = 2.5;
/// The moon beam's half length.
pub const EG_MOON_HALF: f64 = 3.5;
/// A moon beam every so many seconds.
pub const EG_MOON_EVERY_S: f64 = 4.0;
/// The Sinking Stair's pace.
pub const EG_SINK_MPS: f64 = 0.5;
/// How far a sinking flight goes before it is gone.
pub const EG_SINK_GONE_M: f64 = 3.0;
/// How long a sinking flight holds a body.
pub const EG_SINK_ON_S: f64 = 1.0;
/// The slag's tell.
pub const EG_SLAG_TELL_S: f64 = 1.2;
/// How long the slag runs molten.
pub const EG_SLAG_MOLTEN_S: f64 = 6.0;
/// How long its crust holds.
pub const EG_SLAG_CRUST_S: f64 = 10.0;
/// The slag's cycle.
pub const EG_SLAG_CYCLE_S: f64 = 20.0;
/// The spouts of a slag crossing.
pub const EG_SLAG_SPOUTS: f64 = 2.0;
/// The slag's warning.
pub const EG_SLAG_WARN_S: f64 = 1.0;
/// A span's run, in metres a second.
pub const EG_SPAN_RUN_MPS: f64 = (10.0 + 150.0) / 39.5 * 1.35;

const TAU: f64 = 2.0 * std::f64::consts::PI;

fn wrap_t(t: f64, p: f64) -> f64 {
    (t % p + p) % p
}

/// A span's step as the spec carries it (metres; the clock in seconds).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    /// Its index.
    pub i: f64,
    /// Its kind.
    pub kind: String,
    /// Its centre.
    pub x: f64,
    /// Its height.
    pub y: f64,
    /// Its centre.
    pub z: f64,
    /// Its width.
    pub w: f64,
    /// Its depth.
    pub d: f64,
    /// How far it swings.
    pub amp: f64,
    /// Its period.
    pub period: f64,
    /// Its phase.
    pub phase: f64,
    /// Its beat.
    pub beat: f64,
    /// The gap before it.
    pub gap: f64,
}

impl Step {
    /// Reads a step from JSON (missing numbers read NaN, missing `phase`, `beat` and `gap` 0).
    pub fn from_json(v: &Value) -> Step {
        let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
        let z = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        Step {
            i: n("i"),
            kind: v.get("kind").and_then(Value::as_str).unwrap_or("").to_string(),
            x: n("x"),
            y: n("y"),
            z: n("z"),
            w: n("w"),
            d: n("d"),
            amp: n("amp"),
            period: n("period"),
            phase: n("phase"),
            beat: n("beat"),
            gap: z("gap"),
        }
    }
}

/// Where a piece stands at a moment (`egPieceAt`): its offset and whether it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PieceAt {
    /// Its offset across.
    pub dx: f64,
    /// Its offset along.
    pub dz: f64,
    /// It holds a body.
    pub solid: bool,
}

/// `egDriftDx`.
pub fn eg_drift_dx(s: &Step, t: f64) -> f64 {
    s.amp * jsmath::sin(TAU * t / s.period + s.phase)
}

/// `egBeatAt`: how far through its cycle a beat platform is.
pub fn eg_beat_at(s: &Step, t: f64) -> f64 {
    wrap_t(t - s.beat, EG_BEAT_CYCLE_S)
}

/// `egTriAt`: a triangle wave (a drum rolling back and forth).
pub fn eg_tri_at(amp: f64, period: f64, phase: f64, t: f64) -> f64 {
    if !(period > 0.0) {
        return 0.0;
    }
    let u = wrap_t(t + phase, period) / period;
    if u < 0.5 {
        -amp + 4.0 * amp * u
    } else {
        3.0 * amp - 4.0 * amp * u
    }
}

/// `egMoonBeamZ`: the moon beam nearest a branch.
pub fn eg_moon_beam_z(s: &Step, t: f64) -> f64 {
    let every = EG_MOON_MPS * if s.period > 0.0 { s.period } else { EG_MOON_EVERY_S };
    let c0 = s.beat + EG_MOON_MPS * (t + s.phase);
    c0 + crate::js::round((s.z - c0) / every) * every
}

/// A slag spout's state (`egSlagState`): "tell", "molten", "crust" or "gone", and how far through.
pub fn eg_slag_state(s: &Step, k: f64, t: f64) -> (&'static str, f64) {
    let p = if s.period > 0.0 { s.period } else { EG_SLAG_CYCLE_S };
    let phase = if s.phase.is_nan() { 0.0 } else { s.phase };
    let u = wrap_t(t + phase + k * p / EG_SLAG_SPOUTS, p);
    if u < EG_SLAG_TELL_S {
        ("tell", u / EG_SLAG_TELL_S)
    } else if u < EG_SLAG_TELL_S + EG_SLAG_MOLTEN_S {
        ("molten", (u - EG_SLAG_TELL_S) / EG_SLAG_MOLTEN_S)
    } else if u < EG_SLAG_TELL_S + EG_SLAG_MOLTEN_S + EG_SLAG_CRUST_S {
        ("crust", (u - EG_SLAG_TELL_S - EG_SLAG_MOLTEN_S) / EG_SLAG_CRUST_S)
    } else {
        let rest = 1e-9f64.max(p - EG_SLAG_TELL_S - EG_SLAG_MOLTEN_S - EG_SLAG_CRUST_S);
        ("gone", (u - EG_SLAG_TELL_S - EG_SLAG_MOLTEN_S - EG_SLAG_CRUST_S) / rest)
    }
}

/// `egSlagLane`: the spout whose crust holds now, or -1.
pub fn eg_slag_lane(s: &Step, t: f64) -> f64 {
    (0..2).find(|&k| eg_slag_state(s, f64::from(k), t).0 == "crust").map_or(-1.0, f64::from)
}

/// `egSlagX`: a spout's lane.
pub fn eg_slag_x(s: &Step, k: f64) -> f64 {
    s.x + if k == 0.0 { -s.amp } else { s.amp }
}

/// `egPieceAt`.
pub fn eg_piece_at(s: &Step, t: f64) -> PieceAt {
    let mut out = PieceAt { dx: 0.0, dz: 0.0, solid: true };
    match s.kind.as_str() {
        "drift" if s.period > 0.0 => out.dx = s.amp * jsmath::sin(TAU * t / s.period + s.phase),
        "rail" if s.period > 0.0 => out.dz = s.amp * jsmath::sin(TAU * t / s.period + s.phase),
        "beat" => out.solid = eg_beat_at(s, t) < EG_BEAT_SOLID_S,
        "drum" => out.dz = eg_tri_at(s.amp, s.period, s.phase, t),
        "moon" => out.solid = (s.z - eg_moon_beam_z(s, t)).abs() <= EG_MOON_HALF,
        "slag" => {
            let k = eg_slag_lane(s, t);
            out.solid = k >= 0.0;
            out.dx = if k >= 0.0 { eg_slag_x(s, k) - s.x } else { 0.0 };
        }
        _ => {}
    }
    out
}

/// `egPendAt`: a pendulum's weight at a moment.
pub fn eg_pend_at(s: &Step, t: f64) -> [f64; 2] {
    let swing = if s.period > 0.0 { jsmath::sin(TAU * t / s.period + s.phase) } else { 0.0 };
    [s.x + EG_PEND_REACH * swing, s.z - s.d / 2.0 - s.gap / 2.0]
}

/// `egPendHits`: a pendulum strikes a body `h` tall.
pub fn eg_pend_hits(s: &Step, t: f64, x: f64, y: f64, z: f64, h: f64) -> bool {
    if !(y < s.y + 2.0 * EG_PEND_HALF && y + h > s.y) {
        return false;
    }
    let w = eg_pend_at(s, t);
    (x - w[0]).abs() < EG_PEND_HALF + EG_BODY_R
        && (z - w[1]).abs() < EG_PEND_HALF + EG_BODY_R
        && s.y > s.y - 0.6
        && s.y < s.y + 2.2
}

/// A vent step's state (`egVentState`): how far through its tell, and whether it fires.
pub fn eg_vent_state(s: &Step, t: f64) -> (f64, bool) {
    if !(s.period > 0.0) {
        return (0.0, false);
    }
    let u = wrap_t(t + s.phase, s.period);
    let fire_at = s.period - EG_VENT_FIRE_S;
    if u >= fire_at {
        (1.0, true)
    } else if u >= fire_at - EG_VENT_TELL_S {
        ((u - (fire_at - EG_VENT_TELL_S)) / EG_VENT_TELL_S, false)
    } else {
        (0.0, false)
    }
}

/// `egInVentDisc`.
pub fn eg_in_vent_disc(s: &Step, x: f64, z: f64) -> bool {
    jsmath::hypot2(x - s.x, z - s.z) <= EG_VENT_R
}
