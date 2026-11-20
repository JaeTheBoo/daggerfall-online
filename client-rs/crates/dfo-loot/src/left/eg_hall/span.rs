//! THE TIMED SOLVER and the span law's readers (`src/net/eliteGates/egSpanLaw.js`): a course's chain of pairs
//! (`egSpanPairs`), whether a jump lands (`jumpLands`), each pair's windows, a road's crossings, THE TIMED SOLVER's proof
//! (`egSpanProof`), a road's course read back off its spec (`egCourseOf`) and Spirebridge's plank (`egBridgeOf`,
//! `egBridgeAhead`).

use serde_json::Value;

use super::route::Route;
use super::route_proof::{
    eg_leg_grip_owed, eg_leg_refusal, eg_leg_seconds, eg_route_legs, eg_route_roads, routed_with, Leg, RouteBuild,
    EG_CLIMB_MPS, EG_CLIMB_START_S, EG_FAST_CLIMB_X, EG_ROUTE_COURSE_SIDE_M, EG_ROUTE_PROOF_LAW, EG_STAIR_DOWN_X,
};
use super::{law_of, list, nan, num, text};
use crate::shared::js::to_fixed;
use crate::shared::{jsmath, round};

/// THE SPAN BUILD's run (m/s).
pub const EG_SPAN_RUN_MPS: f64 = (10.0 + 150.0) / 39.5 * 1.35;
/// THE FAST BUILD's run (m/s).
pub const EG_FAST_RUN_MPS: f64 = (100.0 + 150.0) / 39.5 * (1.35 + 100.0 / 200.0) * 1.1;
/// THE FAST BUILD's jump multiplier.
pub const EG_FAST_JUMP_X: f64 = 1.0 + (100.0 * 0.5) / 100.0 + 0.6 + 0.1 + 0.1;
/// THE CROSSING'S BOUND's slack.
pub const EG_CROSS_SLACK: f64 = 0.15;
/// The motor's jump speed (m/s).
pub const EG_JUMP_MPS: f64 = 4.5;
/// The motor's gravity.
pub const EG_JUMP_G: f64 = 20.0;
/// The jump's forward push.
pub const EG_JUMP_FWD: f64 = 0.05;
/// The capsule's radius (m).
pub const EG_BODY_R: f64 = 0.35;
/// A drop's gain on the widest gap (m a metre down).
pub const EG_DROP_GAIN: f64 = 0.45;
/// The Beat's cycle (s).
pub const EG_BEAT_CYCLE_S: f64 = 3.6;
/// The Beat's solid share (s).
pub const EG_BEAT_SOLID_S: f64 = 2.4;
/// The Crumble's delay (s).
pub const EG_CRUMBLE_DELAY_S: f64 = 0.7;
/// THE TIMED SOLVER's least window (s in any 12).
pub const EG_WINDOW_MIN: f64 = 0.5;
/// THE TIMED SOLVER's longest wait (s).
pub const EG_WAIT_MAX: f64 = 4.0;
/// THE TIMED SOLVER's horizon (s).
pub const EG_SOLVE_HORIZON_S: f64 = 36.0;
/// THE TIMED SOLVER's step (s).
pub const EG_SOLVE_STEP_S: f64 = 0.05;
/// The Crumble's slack (s).
pub const EG_CRUMBLE_SLACK_S: f64 = 0.15;
/// The Pendulum's reach either side (m).
pub const EG_PEND_REACH: f64 = 2.6;
/// The Pendulum's weight's half-width (m).
pub const EG_PEND_HALF: f64 = 0.5;
/// The clear time a Pendulum's gap leaves (s).
pub const EG_PEND_CLEAR_MIN: f64 = 0.8;
/// A Vent's platform's least width (m).
pub const EG_VENT_MIN_W: f64 = 4.0;
/// The Rail's least gap before and after its travel (m).
pub const EG_RAIL_CLEAR: f64 = 0.3;
/// The Drop's landing's least depth (m).
pub const EG_DROP_LAND_MIN: f64 = 6.0;
/// The moonbeams' walk (m/s).
pub const EG_MOON_MPS: f64 = 2.5;
/// A moonbeam's half (m).
pub const EG_MOON_HALF: f64 = 3.5;
/// A moonbeam every (s).
pub const EG_MOON_EVERY_S: f64 = 4.0;
/// A sinking flight's sink (m/s).
pub const EG_SINK_MPS: f64 = 0.5;
/// A sinking flight's longest wait (s).
pub const EG_SINK_WAIT_MAX: f64 = 2.0;
/// A sinking flight's leap is taken this long low (s).
pub const EG_SINK_ON_S: f64 = 1.0;
/// The slag's tell (s).
pub const EG_SLAG_TELL_S: f64 = 1.2;
/// The slag's molten time (s).
pub const EG_SLAG_MOLTEN_S: f64 = 6.0;
/// The slag's crust (s).
pub const EG_SLAG_CRUST_S: f64 = 10.0;
/// The slag's cycle (s).
pub const EG_SLAG_CYCLE_S: f64 = 20.0;
/// The slag's spouts.
pub const EG_SLAG_SPOUTS: f64 = 2.0;
/// A shaft's longest median crossing (s).
pub const EG_SHAFT_MAX_S: f64 = 15.0;
/// THE SET PIECES' MARGIN.
pub const EG_SET_MARGIN: f64 = 1.25;
/// The law from which the solver decides on THE LAW'S CLOCK.
pub const EG_SOLVE_LAW: f64 = 8.0;
/// The law from which a Pendulum is proven over the flight's whole line.
pub const EG_SOLVE_FLIGHT_LAW: f64 = 10.0;
/// The flight's instants.
pub const EG_SOLVE_FLIGHT_N: u32 = 24;
/// THE MEDIAN's bound over the fastest.
pub const EG_MEDIAN_X: f64 = 1.6;
/// The farthest leap past pieces at THE FAST BUILD (m).
pub const EG_FAST_LEAP_M: f64 = 30.0;
/// The hammers' period (ms).
pub const EG_HAMMER_PERIOD_MS: f64 = 5000.0;
/// The hammers' live time (ms).
pub const EG_HAMMER_LIVE_MS: f64 = 300.0;
/// How far ahead a Spirebridge's gap may begin (m).
pub const EG_SB_AHEAD_M: f64 = 6.0;
/// How far behind (m).
pub const EG_SB_BEHIND_M: f64 = 1.5;
/// How far across (m).
pub const EG_SB_SIDE_M: f64 = 4.0;
/// The plank's lap (m).
pub const EG_SB_LAP_M: f64 = 0.3;
/// The plank's least width (m).
pub const EG_SB_W_MIN: f64 = 1.6;
/// The plank's widest (m).
pub const EG_SB_W_MAX: f64 = 3.0;
/// The most a plank rises (cm).
pub const EG_SB_RISE_CM: f64 = 95.0;

const TAU: f64 = 2.0 * std::f64::consts::PI;
const CROSS_SAMPLES: usize = 72;
const CRUMBLE_KINDS: [&str; 2] = ["crumble", "bone"];
const SET_KITS: [&str; 3] = ["sinking", "moonpath", "forgeline"];
const SLAG_AFTER: [&str; 3] = ["still", "ledge", "drop"];

fn wrap_t(t: f64, p: f64) -> f64 {
    (t % p + p) % p
}

/// A step of a course as the solver reads it (metres, seconds).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SStep {
    /// Its number in the hall's count.
    pub i: f64,
    /// Its kind.
    pub kind: String,
    /// Its section.
    pub span: f64,
    /// Its top's centre across.
    pub x: f64,
    /// Its top.
    pub y: f64,
    /// Its top's centre along.
    pub z: f64,
    /// Its top's width.
    pub w: f64,
    /// Its top's depth.
    pub d: f64,
    /// Its swing or travel.
    pub amp: f64,
    /// Its period (s).
    pub period: f64,
    /// Its phase.
    pub phase: f64,
    /// Its beat.
    pub beat: f64,
    /// The gap before it (`None` when unsaid).
    pub gap: Option<f64>,
    /// Its road (`None` when unsaid).
    pub road: Option<f64>,
    /// Its kit.
    pub kit: Option<String>,
    /// The ground after it (`None` when unsaid).
    pub after: Option<f64>,
    /// The ground after it's height.
    pub ya: Option<f64>,
    /// Its heading (0 or unsaid: +z).
    pub hd: f64,
}

impl SStep {
    /// Reads a spec's step.
    pub fn from_json(v: &Value) -> SStep {
        SStep {
            i: nan(v, "i"),
            kind: text(v, "kind").to_string(),
            span: nan(v, "span"),
            x: nan(v, "x"),
            y: nan(v, "y"),
            z: nan(v, "z"),
            w: nan(v, "w"),
            d: nan(v, "d"),
            amp: nan(v, "amp"),
            period: nan(v, "period"),
            phase: nan(v, "phase"),
            beat: nan(v, "beat"),
            gap: num(v, "gap"),
            road: num(v, "road"),
            kit: v.get("kit").and_then(Value::as_str).map(str::to_string),
            after: num(v, "after"),
            ya: num(v, "ya"),
            hd: num(v, "hd").unwrap_or(0.0),
        }
    }

    fn road0(&self) -> f64 {
        self.road.unwrap_or(0.0)
    }

    fn kit_is(&self, ks: &[&str]) -> bool {
        self.kit.as_deref().is_some_and(|k| ks.contains(&k))
    }
}

/// A spec's steps.
pub fn steps_of(spec: &Value) -> Vec<SStep> {
    list(spec, "steps").iter().map(SStep::from_json).collect()
}

const SIN_DEG: [f64; 91] = [
    0.0, 17452.0, 34899.0, 52336.0, 69756.0, 87156.0, 104528.0, 121869.0, 139173.0, 156434.0, 173648.0, 190809.0,
    207912.0, 224951.0, 241922.0, 258819.0, 275637.0, 292372.0, 309017.0, 325568.0, 342020.0, 358368.0, 374607.0,
    390731.0, 406737.0, 422618.0, 438371.0, 453990.0, 469472.0, 484810.0, 500000.0, 515038.0, 529919.0, 544639.0,
    559193.0, 573576.0, 587785.0, 601815.0, 615661.0, 629320.0, 642788.0, 656059.0, 669131.0, 681998.0, 694658.0,
    707107.0, 719340.0, 731354.0, 743145.0, 754710.0, 766044.0, 777146.0, 788011.0, 798636.0, 809017.0, 819152.0,
    829038.0, 838671.0, 848048.0, 857167.0, 866025.0, 874620.0, 882948.0, 891007.0, 898794.0, 906308.0, 913545.0,
    920505.0, 927184.0, 933580.0, 939693.0, 945519.0, 951057.0, 956305.0, 961262.0, 965926.0, 970296.0, 974370.0,
    978148.0, 981627.0, 984808.0, 987688.0, 990268.0, 992546.0, 994522.0, 996195.0, 997564.0, 998630.0, 999391.0,
    999848.0, 1000000.0,
];

fn sin_whole(k: f64) -> f64 {
    if k <= 90.0 {
        SIN_DEG[k as usize]
    } else if k <= 180.0 {
        SIN_DEG[(180.0 - k) as usize]
    } else if k <= 270.0 {
        -SIN_DEG[(k - 180.0) as usize]
    } else {
        -SIN_DEG[(360.0 - k) as usize]
    }
}

/// `egLawSin`: THE LAW'S SINE - the whole-degree table read between its degrees.
pub fn eg_law_sin(rad: f64) -> f64 {
    let deg = rad * (180.0 / std::f64::consts::PI);
    let d = deg - 360.0 * (deg / 360.0).floor();
    if !d.is_finite() {
        return f64::NAN;
    }
    let k = d.floor().min(359.0);
    let f = d - k;
    let (a, b) = (sin_whole(k), sin_whole(k + 1.0));
    (a + (b - a) * f) / 1e6
}

/// `egTriAt`: out and back at one speed.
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

/// `egSlagState`: spout `k`'s state at `t` and how far through it.
pub fn eg_slag_state(s: &SStep, k: f64, t: f64) -> (&'static str, f64) {
    let p = if s.period > 0.0 { s.period } else { EG_SLAG_CYCLE_S };
    let phase = if s.phase.is_nan() { 0.0 } else { s.phase };
    let u = wrap_t(t + phase + (k * p) / EG_SLAG_SPOUTS, p);
    if u < EG_SLAG_TELL_S {
        return ("tell", u / EG_SLAG_TELL_S);
    }
    if u < EG_SLAG_TELL_S + EG_SLAG_MOLTEN_S {
        return ("molten", (u - EG_SLAG_TELL_S) / EG_SLAG_MOLTEN_S);
    }
    if u < EG_SLAG_TELL_S + EG_SLAG_MOLTEN_S + EG_SLAG_CRUST_S {
        return ("crust", (u - EG_SLAG_TELL_S - EG_SLAG_MOLTEN_S) / EG_SLAG_CRUST_S);
    }
    let rest = p - EG_SLAG_TELL_S - EG_SLAG_MOLTEN_S - EG_SLAG_CRUST_S;
    ("gone", (u - EG_SLAG_TELL_S - EG_SLAG_MOLTEN_S - EG_SLAG_CRUST_S) / jsmath::max(1e-9, rest))
}

/// `egSlagLane`: the spout whose crust stands at `t`, or -1.
pub fn eg_slag_lane(s: &SStep, t: f64) -> f64 {
    for k in 0..2 {
        if eg_slag_state(s, f64::from(k), t).0 == "crust" {
            return f64::from(k);
        }
    }
    -1.0
}

fn slag_x(s: &SStep, k: f64) -> f64 {
    s.x + if k == 0.0 { -s.amp } else { s.amp }
}

/// `egMoonBeamZ`: the centre of the moonbeam nearest a Moon step at `t`.
pub fn eg_moon_beam_z(s: &SStep, t: f64) -> f64 {
    let every = EG_MOON_MPS * if s.period > 0.0 { s.period } else { EG_MOON_EVERY_S };
    let c0 = s.beat + EG_MOON_MPS * (t + s.phase);
    c0 + round((s.z - c0) / every) * every
}

/// Where a piece stands at a moment: its offset across, along, and whether it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At {
    /// Across.
    pub dx: f64,
    /// Along.
    pub dz: f64,
    /// Holds.
    pub solid: bool,
}

fn piece_at(s: &SStep, t: f64, law: bool) -> At {
    let sin = |x: f64| if law { eg_law_sin(x) } else { jsmath::sin(x) };
    let mut o = At { dx: 0.0, dz: 0.0, solid: true };
    match s.kind.as_str() {
        "drift" if s.period > 0.0 => o.dx = s.amp * sin((TAU * t) / s.period + s.phase),
        "rail" if s.period > 0.0 => o.dz = s.amp * sin((TAU * t) / s.period + s.phase),
        "beat" => o.solid = wrap_t(t - s.beat, EG_BEAT_CYCLE_S) < EG_BEAT_SOLID_S,
        "drum" => o.dz = eg_tri_at(s.amp, s.period, s.phase, t),
        "moon" => o.solid = (s.z - eg_moon_beam_z(s, t)).abs() <= EG_MOON_HALF,
        "slag" => {
            let k = eg_slag_lane(s, t);
            o.solid = k >= 0.0;
            o.dx = if k >= 0.0 { slag_x(s, k) - s.x } else { 0.0 };
        }
        _ => {}
    }
    o
}

/// `egPieceAt`: where a piece stands at `t` on the screens' clock.
pub fn eg_piece_at(s: &SStep, t: f64) -> At {
    piece_at(s, t, false)
}

/// `egPieceAtLaw`: on THE LAW'S CLOCK.
pub fn eg_piece_at_law(s: &SStep, t: f64) -> At {
    piece_at(s, t, true)
}

fn pend_at(s: &SStep, t: f64, law: bool) -> [f64; 2] {
    let swing = if s.period > 0.0 {
        let a = (TAU * t) / s.period + s.phase;
        if law {
            eg_law_sin(a)
        } else {
            jsmath::sin(a)
        }
    } else {
        0.0
    };
    [s.x + EG_PEND_REACH * swing, s.z - s.d / 2.0 - s.gap.unwrap_or(0.0) / 2.0]
}

fn pend_hits(s: &SStep, t: f64, x: f64, y: f64, z: f64, law: bool) -> bool {
    let w = pend_at(s, t, law);
    (x - w[0]).abs() < EG_PEND_HALF + EG_BODY_R
        && (z - w[1]).abs() < EG_PEND_HALF + EG_BODY_R
        && y > s.y - 0.6
        && y < s.y + 2.2
}

/// `egJumpReach`: THE SPAN BUILD's widest gap landing `h` higher and its time in the air.
pub fn eg_jump_reach(h: f64) -> (f64, f64) {
    let disc = EG_JUMP_MPS * EG_JUMP_MPS - 2.0 * EG_JUMP_G * h;
    if disc < 0.0 {
        return (0.0, 0.0);
    }
    let run = EG_SPAN_RUN_MPS + EG_JUMP_MPS * EG_JUMP_FWD;
    let air = (EG_JUMP_MPS + disc.sqrt()) / EG_JUMP_G;
    let flat = run * ((2.0 * EG_JUMP_MPS) / EG_JUMP_G) + 2.0 * EG_BODY_R;
    let reach = run * air + 2.0 * EG_BODY_R;
    (if h < 0.0 { jsmath::min(reach, flat - EG_DROP_GAIN * h) } else { reach }, air)
}

/// `egFastReach`: THE FAST BUILD's.
pub fn eg_fast_reach(h: f64) -> (f64, f64) {
    let v = EG_JUMP_MPS * EG_FAST_JUMP_X;
    let disc = v * v - 2.0 * EG_JUMP_G * h;
    if disc < 0.0 {
        return (0.0, 0.0);
    }
    let air = (v + disc.sqrt()) / EG_JUMP_G;
    ((EG_FAST_RUN_MPS + EG_JUMP_MPS * EG_JUMP_FWD) * air + 2.0 * EG_BODY_R, air)
}

/// A build the solver crosses at: THE SPAN BUILD or THE FAST BUILD, on the screens' clock or THE LAW'S, the flight's
/// whole line judged or its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    /// THE FAST BUILD (else THE SPAN BUILD).
    pub fast: bool,
    /// THE LAW'S CLOCK (else the screens').
    pub law: bool,
    /// The flight's whole line over a Pendulum.
    pub flight: bool,
}

impl Build {
    /// The run (m/s).
    pub fn run(&self) -> f64 {
        if self.fast {
            EG_FAST_RUN_MPS
        } else {
            EG_SPAN_RUN_MPS
        }
    }

    /// The reach landing `h` higher and the time in the air.
    pub fn reach(&self, h: f64) -> (f64, f64) {
        if self.fast {
            eg_fast_reach(h)
        } else {
            eg_jump_reach(h)
        }
    }

    fn at(&self, s: &SStep, t: f64) -> At {
        piece_at(s, t, self.law)
    }

    fn hits(&self, s: &SStep, t: f64, x: f64, y: f64, z: f64) -> bool {
        if self.law {
            pend_hits(s, t, x, y, z, true)
        } else {
            y < s.y + 2.0 * EG_PEND_HALF && y + 1.8 > s.y && pend_hits(s, t, x, s.y, z, false)
        }
    }
}

/// The builds a hall of spec law `v` is proven at: `[span, fast]`.
pub fn builds_of(v: f64) -> [Build; 2] {
    let (law, flight) = (v >= EG_SOLVE_LAW, v >= EG_SOLVE_FLIGHT_LAW);
    [Build { fast: false, law, flight }, Build { fast: true, law, flight }]
}

/// One pair of a course's chain: what stands before (`a`, None still ground) and after (`b`), the ground's edge, and a
/// leap's own heights and landing edge.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    /// The step launched from.
    pub a: Option<SStep>,
    /// The step landed on.
    pub b: Option<SStep>,
    /// The still ground's edge.
    pub edge: f64,
    /// The launch height, when said.
    pub ay: Option<f64>,
    /// The landing height, when said.
    pub by: Option<f64>,
    /// The landing edge past pieces, when said.
    pub to: Option<f64>,
}

const HS: [f64; 4] = [0.0, 1.0, 0.0, -1.0];
const HC: [f64; 4] = [1.0, 0.0, -1.0, 0.0];

/// `egAlongOf`: a point in heading `hd`'s frame - `[across, along]`.
pub fn eg_along_of(hd: f64, x: f64, z: f64) -> [f64; 2] {
    let h = hd as usize % 4;
    let h1 = (h + 1) % 4;
    [x * HS[h1] + z * HC[h1], x * HS[h] + z * HC[h]]
}

/// `egStepLocal`: a step in its heading's own frame.
pub fn eg_step_local(s: &SStep) -> SStep {
    if s.hd == 0.0 || s.hd.is_nan() {
        return s.clone();
    }
    let [x, z] = eg_along_of(s.hd, s.x, s.z);
    let odd = s.hd % 2.0 == 1.0;
    SStep { x, z, w: if odd { s.d } else { s.w }, d: if odd { s.w } else { s.d }, ..s.clone() }
}

/// `egSpanPairs`: a course's chain (`one` - the law reads one line, spec law 9 on).
pub fn eg_span_pairs(steps: &[SStep], one: bool) -> Vec<Pair> {
    let st: Vec<SStep> = steps.iter().map(eg_step_local).collect();
    let meets = |a: Option<&SStep>, b: Option<&SStep>| -> bool {
        let (Some(a), Some(b)) = (a, b) else { return false };
        a.road0() == b.road0()
            && a.hd == b.hd
            && (a.z + a.d / 2.0 - (b.z - b.d / 2.0 - b.gap.unwrap_or(0.0))).abs() < 1e-6
            && (!one || (a.x - b.x).abs() <= EG_ROUTE_COURSE_SIDE_M)
    };
    let mut out = Vec::new();
    for k in 0..st.len() {
        let s = &st[k];
        let prev = if k > 0 { st.get(k - 1) } else { None };
        let next = st.get(k + 1);
        if s.road == Some(2.0) {
            continue;
        }
        if s.kind != "riser" {
            out.push(Pair {
                a: if meets(prev, Some(s)) { prev.cloned() } else { None },
                b: Some(s.clone()),
                edge: s.z - s.d / 2.0 - s.gap.unwrap_or(0.0),
                ay: None,
                by: None,
                to: None,
            });
        }
        if !meets(Some(s), next) {
            out.push(Pair {
                a: Some(s.clone()),
                b: None,
                edge: s.z + s.d / 2.0 + s.after.unwrap_or(0.0),
                ay: None,
                by: s.ya,
                to: None,
            });
        }
    }
    out
}

/// `egSpanPairs(spec)`.
pub fn eg_span_pairs_of(spec: &Value) -> Vec<Pair> {
    eg_span_pairs(&steps_of(spec), law_of(spec) >= EG_ROUTE_PROOF_LAW)
}

/// `jumpLands`: does build `b`'s jump on `pair` launched at `t` land?
pub fn jump_lands(pair: &Pair, t: f64, bd: Build) -> bool {
    let mut pa = At { dx: 0.0, dz: 0.0, solid: true };
    let mut pb = At { dx: 0.0, dz: 0.0, solid: true };
    let (a, b) = (pair.a.as_ref(), pair.b.as_ref());
    if let Some(a) = a {
        pa = bd.at(a, t);
        if !pa.solid {
            return false;
        }
    }
    let ay = pair.ay.unwrap_or_else(|| a.map_or_else(|| b.map_or(0.0, |b| b.y), |a| a.y))
        - if a.is_some_and(|a| a.kind == "sink") { EG_SINK_MPS * EG_SINK_ON_S } else { 0.0 };
    let by = pair.by.unwrap_or_else(|| b.map_or_else(|| a.map_or(0.0, |a| a.y), |b| b.y));
    let (reach, air) = bd.reach(by - ay);
    if !(reach > 0.0) {
        return false;
    }
    if let Some(b) = b {
        pb = bd.at(b, t + air);
        if !pb.solid {
            return false;
        }
        if b.kind == "slag"
            && eg_slag_state(b, eg_slag_lane(b, t + air), t + air + b.d / bd.run() + EG_CRUMBLE_SLACK_S).0 != "crust"
        {
            return false;
        }
    }
    let lz = a.map_or(pair.edge, |a| a.z + pa.dz + a.d / 2.0);
    let (lx0, lx1) =
        a.map_or((f64::NEG_INFINITY, f64::INFINITY), |a| (a.x + pa.dx - a.w / 2.0, a.x + pa.dx + a.w / 2.0));
    let nz0 = b.map_or(pair.to.unwrap_or(pair.edge), |b| b.z + pb.dz - b.d / 2.0);
    let nz1 = b.map_or(f64::INFINITY, |b| b.z + pb.dz + b.d / 2.0);
    let (nx0, nx1) =
        b.map_or((f64::NEG_INFINITY, f64::INFINITY), |b| (b.x + pb.dx - b.w / 2.0, b.x + pb.dx + b.w / 2.0));
    if nz1 < lz + 0.5 {
        return false;
    }
    let dz = jsmath::max(0.0, nz0 - lz);
    let dx = jsmath::max(0.0, jsmath::max(nx0, lx0) - jsmath::min(nx1, lx1));
    if dx * dx + dz * dz > reach * reach {
        return false;
    }
    if let Some(b) = b.filter(|b| b.kind == "pend") {
        let xs = jsmath::max(nx0, jsmath::min(lx1, b.x));
        let mid = t + air / 2.0;
        if bd.flight {
            let v = bd.run() + EG_JUMP_MPS * EG_JUMP_FWD;
            for d0 in [0.0, EG_BODY_R] {
                for k in 0..=EG_SOLVE_FLIGHT_N {
                    let u = (air * f64::from(k)) / f64::from(EG_SOLVE_FLIGHT_N);
                    if bd.hits(b, t + u, xs, ay + EG_JUMP_MPS * u - 0.5 * EG_JUMP_G * u * u, lz + d0 + v * u) {
                        return false;
                    }
                }
            }
        } else if bd.hits(b, mid, xs, b.y, pend_at(b, mid, bd.law)[1]) {
            return false;
        }
    }
    true
}

/// A pair's windows: the share open, the least open in any 12 s, the longest wait, the longest open stretch (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Windows {
    /// Open time over the horizon.
    pub open: f64,
    /// The least open in any 12 s.
    pub worst12: f64,
    /// The longest closed stretch.
    pub wait: f64,
    /// The longest open stretch.
    pub clear_run: f64,
}

/// `egPairWindows`.
pub fn eg_pair_windows(pair: &Pair, b: Build) -> Windows {
    let n = round(EG_SOLVE_HORIZON_S / EG_SOLVE_STEP_S) as usize;
    let mut ok = vec![0u32; n];
    let mut open = 0u32;
    for (k, o) in ok.iter_mut().enumerate() {
        if jump_lands(pair, k as f64 * EG_SOLVE_STEP_S, b) {
            *o = 1;
            open += 1;
        }
    }
    let w12 = round(12.0 / EG_SOLVE_STEP_S) as usize;
    let (mut sum, mut worst) = (0i64, f64::INFINITY);
    for k in 0..n {
        sum += i64::from(ok[k]);
        if k >= w12 {
            sum -= i64::from(ok[k - w12]);
        }
        if k + 1 >= w12 {
            worst = worst.min(sum as f64);
        }
    }
    let (mut wait, mut clear, mut run0, mut run1) = (0usize, 0usize, 0usize, 0usize);
    for k in 0..2 * n {
        if ok[k % n] == 1 {
            run1 += 1;
            run0 = 0;
            clear = clear.max(run1.min(n));
        } else {
            run0 += 1;
            run1 = 0;
            wait = wait.max(run0.min(n));
        }
    }
    Windows {
        open: f64::from(open) * EG_SOLVE_STEP_S,
        worst12: worst * EG_SOLVE_STEP_S,
        wait: wait as f64 * EG_SOLVE_STEP_S,
        clear_run: clear as f64 * EG_SOLVE_STEP_S,
    }
}

fn launch_z(p: &Pair) -> f64 {
    p.a.as_ref().map_or(p.edge, |a| a.z + a.d / 2.0)
}

fn road_of_pair(p: &Pair) -> f64 {
    p.b.as_ref().or(p.a.as_ref()).map_or(0.0, SStep::road0)
}

fn wait_for(p: &Pair, at: f64, b: Build) -> f64 {
    let mut w = 0.0;
    while w < EG_SOLVE_HORIZON_S && !jump_lands(p, at + w, b) {
        w += EG_SOLVE_STEP_S;
    }
    w
}

/// A road's crossing: `(fast, median, n)` (s; `n` its pairs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cross {
    /// The fastest over start phases.
    pub fast: f64,
    /// The median.
    pub median: f64,
    /// The pairs crossed.
    pub n: usize,
}

/// `egRoadCross` on a course's steps (`v` the spec's `v`; `one` its pairs' line law).
pub fn road_cross(steps: &[SStep], one: bool, v: f64, road: f64, from: f64) -> Cross {
    let [b] = [builds_of(v)[0]];
    let pairs: Vec<Pair> =
        eg_span_pairs(steps, one).into_iter().filter(|p| road_of_pair(p) == road && launch_z(p) >= from).collect();
    if pairs.is_empty() {
        return Cross { fast: 0.0, median: 0.0, n: 0 };
    }
    let z0 = launch_z(&pairs[0]);
    let mut times = Vec::with_capacity(CROSS_SAMPLES);
    for k in 0..CROSS_SAMPLES {
        let t0 = (k as f64 * EG_SOLVE_HORIZON_S) / CROSS_SAMPLES as f64;
        let mut waited = 0.0;
        for p in &pairs {
            let at = t0 + (launch_z(p) - z0) / EG_SPAN_RUN_MPS + waited;
            waited += wait_for(p, at, b);
        }
        let last = &pairs[pairs.len() - 1];
        times.push((launch_z(last) - z0) / EG_SPAN_RUN_MPS + waited);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Cross { fast: times[0], median: times[CROSS_SAMPLES >> 1], n: pairs.len() }
}

/// `egRoadCross(spec, road, from)`.
pub fn eg_road_cross(spec: &Value, road: f64, from: f64) -> Cross {
    road_cross(&steps_of(spec), law_of(spec) >= EG_ROUTE_PROOF_LAW, nan(spec, "v"), road, from)
}

fn fast_chain(path: &[Pair], zn: &[f64], b: Build, t0: f64) -> f64 {
    let m = path.len();
    let run = EG_FAST_RUN_MPS;
    let y_of = |p: &Pair| p.a.as_ref().map_or_else(|| p.b.as_ref().map_or(0.0, |b| b.y), |a| a.y);
    let y_to =
        |p: &Pair| p.b.as_ref().map_or_else(|| p.by.unwrap_or_else(|| p.a.as_ref().map_or(0.0, |a| a.y)), |b| b.y);
    let mut e = vec![f64::INFINITY; m + 1];
    e[0] = t0;
    for k in 0..m {
        if e[k] == f64::INFINITY {
            continue;
        }
        for j in k..m {
            let (pk, pj) = (&path[k], &path[j]);
            if j > k
                && (road_of_pair(pj) != road_of_pair(pk)
                    || pj.b.as_ref().map_or(pj.edge, |b| b.z - b.d / 2.0) - zn[k] > EG_FAST_LEAP_M)
            {
                break;
            }
            let leap;
            let lp = if j == k {
                pk
            } else {
                leap = Pair {
                    a: pk.a.clone(),
                    b: pj.b.clone(),
                    edge: pk.edge,
                    to: Some(pj.edge),
                    ay: Some(y_of(pk)),
                    by: Some(y_to(pj)),
                };
                &leap
            };
            let w = wait_for(lp, e[k], b);
            if w >= EG_SOLVE_HORIZON_S {
                continue;
            }
            let at = e[k] + w + (zn[j + 1] - zn[k]) / run;
            if at < e[j + 1] {
                e[j + 1] = at;
            }
        }
    }
    e[m]
}

const ROUTE_SPAN: RouteBuild = RouteBuild {
    run: EG_SPAN_RUN_MPS,
    climb: EG_CLIMB_MPS,
    start: EG_CLIMB_START_S,
    rest: true,
    down: 1.0,
    g: EG_JUMP_G,
    slow_mantle: true,
};
const ROUTE_FAST: RouteBuild = RouteBuild {
    run: EG_FAST_RUN_MPS,
    climb: EG_FAST_RUN_MPS * EG_FAST_CLIMB_X,
    start: 0.0,
    rest: false,
    down: EG_STAIR_DOWN_X,
    g: EG_JUMP_G,
    slow_mantle: false,
};

/// A routed road's leg as the solver crosses it.
#[derive(Clone, Debug)]
pub struct Solved {
    /// The leg.
    pub g: Leg,
    /// A span leg's chain.
    pub pairs: Vec<Pair>,
    /// Where each pair launches and the last lands.
    pub zn: Vec<f64>,
    /// Where the leg's course begins along its heading.
    pub z0: f64,
    /// Its seconds unwaited at THE SPAN BUILD.
    pub span: f64,
    /// ...and at THE FAST BUILD.
    pub fast: f64,
    /// The grip a climb leaves spent (s).
    pub owed: f64,
}

/// `solvedLegs`: a routed road's legs as the solver crosses them.
pub fn solved_legs(legs: &[Leg]) -> Vec<Solved> {
    legs.iter()
        .map(|g| {
            let pairs = if g.kind == "span" && !g.steps.is_empty() {
                let st: Vec<SStep> = g.steps.iter().map(SStep::from_json).collect();
                eg_span_pairs(&st, false)
            } else {
                vec![]
            };
            let zn = match pairs.last() {
                Some(last) => {
                    let mut z: Vec<f64> = pairs.iter().map(launch_z).collect();
                    z.push(last.b.as_ref().map_or(last.edge, |b| b.z + b.d / 2.0));
                    z
                }
                None => vec![],
            };
            let hd = g.steps.first().and_then(|s| num(s, "hd")).unwrap_or(0.0);
            let z0 = if hd != 0.0 && !hd.is_nan() { eg_along_of(hd, g.from[0], g.from[2])[1] } else { g.z0 };
            Solved {
                g: g.clone(),
                pairs,
                zn,
                z0,
                span: eg_leg_seconds(g, &ROUTE_SPAN),
                fast: eg_leg_seconds(g, &ROUTE_FAST),
                owed: eg_leg_grip_owed(g),
            }
        })
        .collect()
}

fn span_leg_at(l: &Solved, t: f64, b: Build) -> f64 {
    let mut waited = 0.0;
    for p in &l.pairs {
        let at = t + (launch_z(p) - l.z0) / EG_SPAN_RUN_MPS + waited;
        waited += wait_for(p, at, b);
    }
    l.span + waited
}

fn route_cross_at(legs: &[Solved], t0: f64, b: Build) -> f64 {
    let (mut t, mut owed, mut since) = (t0, 0.0, t0);
    for l in legs {
        if l.g.kind == "climb" && owed - (t - since) > 0.0 {
            t += owed - (t - since);
        }
        t += if l.pairs.is_empty() { l.span } else { span_leg_at(l, t, b) };
        if l.g.kind == "climb" {
            owed = l.owed;
            since = t;
        }
    }
    t - t0
}

fn fast_leg_at(l: &Solved, t: f64, b: Build) -> f64 {
    if l.pairs.is_empty() {
        return l.fast;
    }
    let run = EG_FAST_RUN_MPS;
    let m = l.pairs.len();
    let e = fast_chain(&l.pairs, &l.zn, b, t + jsmath::max(0.0, l.zn[0] - l.z0) / run);
    if e == f64::INFINITY {
        f64::INFINITY
    } else {
        e - t + jsmath::max(0.0, l.g.len - (l.zn[m] - l.z0)) / run
    }
}

fn route_fast_at(legs: &[Solved], t0: f64, b: Build) -> f64 {
    let mut t = t0;
    for l in legs {
        let s = fast_leg_at(l, t, b);
        if s == f64::INFINITY {
            return f64::INFINITY;
        }
        t += s;
    }
    t - t0
}

/// `egRouteCross` over a routed road's solved legs.
pub fn route_cross(legs: &[Solved], v: f64) -> Cross {
    let [b, _] = builds_of(v);
    let n = legs.iter().map(|l| l.pairs.len()).sum();
    let mut times: Vec<f64> = (0..CROSS_SAMPLES)
        .map(|k| route_cross_at(legs, (k as f64 * EG_SOLVE_HORIZON_S) / CROSS_SAMPLES as f64, b))
        .collect();
    times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Cross { fast: times[0], median: times[CROSS_SAMPLES >> 1], n }
}

/// A hall's routing, compiled once: the route, whether it is routed, and both roads' legs.
pub struct Routing {
    /// The route.
    pub route: Route,
    /// Proven over its route.
    pub routed: bool,
    /// Both roads' legs (empty when not routed).
    pub legs: [Vec<Leg>; 2],
}

impl Routing {
    /// The routing of `spec`.
    pub fn of(spec: &Value) -> Routing {
        let route = Route::of(spec);
        let routed = routed_with(spec, &route);
        let legs = if routed { eg_route_legs(spec, &route) } else { [vec![], vec![]] };
        Routing { route, routed, legs }
    }
}

/// `egRouteCross(spec, road)`: over THE ROUTE when routed, else the course's crossing.
pub fn eg_route_cross(spec: &Value, road: f64) -> Cross {
    let r = Routing::of(spec);
    if !r.routed {
        return eg_road_cross(spec, road, f64::NEG_INFINITY);
    }
    let v = num(spec, "v").or_else(|| num(spec, "law")).unwrap_or(f64::NAN);
    route_cross(&solved_legs(&r.legs[if road == 1.0 { 1 } else { 0 }]), v)
}

/// `egFastCross(spec, road)`: a road's fastest crossing at THE FAST BUILD (s).
pub fn eg_fast_cross(spec: &Value, road: f64) -> f64 {
    let r = Routing::of(spec);
    if r.routed {
        let legs = solved_legs(&r.legs[if road == 1.0 { 1 } else { 0 }]);
        let v = num(spec, "v").or_else(|| num(spec, "law")).unwrap_or(f64::NAN);
        let b = builds_of(v)[1];
        let floor: f64 = legs.iter().map(|l| l.fast).sum();
        let mut best = f64::INFINITY;
        let mut q = 0;
        while q < CROSS_SAMPLES && best > floor + 1e-9 {
            best = best.min(route_fast_at(&legs, (q as f64 * EG_SOLVE_HORIZON_S) / CROSS_SAMPLES as f64, b));
            q += 1;
        }
        return if best == f64::INFINITY { floor } else { best };
    }
    let fork = road == 1.0 && spec.get("fork").is_some_and(|f| f.is_object());
    let fz = spec.get("fork").map_or(f64::NAN, |f| nan(f, "z"));
    let path: Vec<Pair> = eg_span_pairs_of(spec)
        .into_iter()
        .filter(|p| {
            if fork {
                road_of_pair(p) == 1.0 || (road_of_pair(p) == 0.0 && launch_z(p) < fz - 0.01)
            } else {
                road_of_pair(p) == road
            }
        })
        .collect();
    let mut zn: Vec<f64> = path.iter().map(launch_z).collect();
    zn.push(path.last().map_or(0.0, |l| l.b.as_ref().map_or(l.edge, |b| b.z + b.d / 2.0)));
    let end_z = spec.get("end").and_then(|e| num(e, "z")).or_else(|| num(spec, "len")).unwrap_or(0.0);
    let len = jsmath::max(0.0, end_z - spec.get("arrive").and_then(|a| num(a, "z")).unwrap_or(0.0));
    let across = if fork {
        let f = &spec["fork"];
        (2.0 * (nan(f, "lowX") - nan(f, "x")).abs()) / EG_FAST_RUN_MPS
    } else {
        0.0
    };
    let b = builds_of(nan(spec, "v"))[1];
    let floor = len / EG_FAST_RUN_MPS + across;
    let m = path.len();
    let at = |t0: f64| -> f64 {
        if m == 0 {
            return len / EG_FAST_RUN_MPS + across;
        }
        let em = fast_chain(&path, &zn, b, t0);
        if em == f64::INFINITY {
            f64::INFINITY
        } else {
            em - t0 + jsmath::max(0.0, len - (zn[m] - zn[0])) / EG_FAST_RUN_MPS + across
        }
    };
    let mut best = f64::INFINITY;
    let mut q = 0;
    while q < CROSS_SAMPLES && best > floor + 1e-9 {
        best = best.min(at((q as f64 * EG_SOLVE_HORIZON_S) / CROSS_SAMPLES as f64));
        q += 1;
    }
    if best == f64::INFINITY {
        floor
    } else {
        best
    }
}

fn rails_meet(a: &SStep, b: &SStep, bd: Build) -> bool {
    let n = round(EG_SOLVE_HORIZON_S / EG_SOLVE_STEP_S) as usize;
    for k in 0..n {
        let t = k as f64 * EG_SOLVE_STEP_S;
        let (pa, pb) = (bd.at(a, t), bd.at(b, t));
        if b.z + pb.dz - b.d / 2.0 - (a.z + pa.dz + a.d / 2.0) < EG_RAIL_CLEAR - 1e-9 {
            return true;
        }
    }
    false
}

fn hammer_live(phase: f64, ms: f64) -> bool {
    let p = EG_HAMMER_PERIOD_MS;
    let u = ((ms + round(phase * 1000.0)) % p + p) % p;
    u >= p - EG_HAMMER_LIVE_MS
}

/// `egForgeLineClear`: the Forge Line crossed clear of its hammers from every start.
pub fn eg_forge_line_clear(spec: &Value, f: &Value, bd: Build) -> bool {
    let (z0, z1, froad) = (nan(f, "z0"), nan(f, "z1"), num(f, "road").unwrap_or(0.0));
    let all = steps_of(spec);
    let rails: Vec<&SStep> = all
        .iter()
        .filter(|s| s.kit.as_deref() == Some("forgeline") && s.z >= z0 && s.z <= z1 && s.road0() == froad)
        .collect();
    if rails.is_empty() {
        return true;
    }
    let hazards = list(spec, "hazards");
    let ham: Vec<Option<f64>> = rails
        .iter()
        .map(|s| {
            hazards
                .iter()
                .find(|h| text(h, "kind") == "hammerline" && (nan(h, "z") - s.z).abs() < 0.01)
                .map(|h| num(h, "phase").unwrap_or(0.0))
        })
        .collect();
    let is_rail =
        |p: &Option<SStep>| p.as_ref().is_some_and(|q| q.hd == 0.0 && rails.iter().any(|r| r.i == q.i && **r == *q));
    let pairs: Vec<Pair> = eg_span_pairs(&all, law_of(spec) >= EG_ROUTE_PROOF_LAW)
        .into_iter()
        .filter(|p| is_rail(&p.b) || is_rail(&p.a))
        .collect();
    if pairs.len() != rails.len() + 1 {
        return false;
    }
    let dt_ms = round(EG_SOLVE_STEP_S * 1000.0);
    let nn = 2 * round(EG_SOLVE_HORIZON_S / EG_SOLVE_STEP_S) as usize;
    let launch: Vec<Vec<bool>> =
        pairs.iter().map(|p| (0..nn).map(|i| jump_lands(p, (i as f64 * dt_ms) / 1000.0, bd)).collect()).collect();
    let flight: Vec<usize> = pairs
        .iter()
        .map(|p| {
            let ay = p.a.as_ref().map_or_else(|| p.b.as_ref().map_or(0.0, |b| b.y), |a| a.y);
            let by = p.b.as_ref().map_or_else(|| p.by.unwrap_or_else(|| p.a.as_ref().map_or(0.0, |a| a.y)), |b| b.y);
            jsmath::ceil((bd.reach(by - ay).1 * 1000.0) / dt_ms) as usize
        })
        .collect();
    let clear = |k: usize, i: usize| k == 0 || ham[k - 1].is_none_or(|ph| !hammer_live(ph, i as f64 * dt_ms));
    for q in 0..CROSS_SAMPLES {
        let s0 = round((q as f64 * EG_SOLVE_HORIZON_S) / CROSS_SAMPLES as f64 / EG_SOLVE_STEP_S) as usize;
        let mut on = vec![vec![false; nn]; rails.len() + 1];
        on[0][s0] = true;
        let mut across = false;
        let mut i = s0;
        while i < nn && !across {
            let mut k = 0;
            while k <= rails.len() && !across {
                if on[k][i] && clear(k, i) {
                    if i + 1 < nn {
                        on[k][i + 1] = true;
                    }
                    if launch[k][i] {
                        let j = i + flight[k];
                        if k == rails.len() {
                            across = true;
                        } else if j < nn {
                            on[k + 1][j] = true;
                        }
                    }
                }
                k += 1;
            }
            i += 1;
        }
        if !across {
            return false;
        }
    }
    true
}

/// THE TIMED SOLVER's verdict: whether the hall stands, and why not.
#[derive(Clone, Debug, PartialEq)]
pub struct Proof {
    /// It stands.
    pub ok: bool,
    /// Each failure.
    pub why: Vec<String>,
}

fn n2(x: f64) -> String {
    to_fixed(x, 2)
}

/// `egSpanProof(spec, median)`.
pub fn eg_span_proof(spec: &Value, median: bool) -> Proof {
    eg_span_proof_with(spec, median, &Routing::of(spec))
}

/// `egSpanProof` with the hall's routing compiled.
pub fn eg_span_proof_with(spec: &Value, median: bool, rt: &Routing) -> Proof {
    let mut why = Vec::new();
    let v = nan(spec, "v");
    let [b, _] = builds_of(v);
    let law8 = v >= EG_SOLVE_LAW;
    let law10 = v >= EG_SOLVE_FLIGHT_LAW;
    let steps = steps_of(spec);
    let is = |x: f64| crate::shared::js::number_to_string(x);
    for s in &steps {
        if s.kind == "vent" && jsmath::min(s.w, s.d) < EG_VENT_MIN_W {
            why.push(format!("{}: a Vent's platform under {} m", is(s.i), EG_VENT_MIN_W));
        }
        if s.kind == "drop" && s.d < EG_DROP_LAND_MIN {
            why.push(format!("{}: a Drop's landing under {} m", is(s.i), EG_DROP_LAND_MIN));
        }
        if CRUMBLE_KINDS.contains(&s.kind.as_str()) && s.d / EG_SPAN_RUN_MPS + EG_CRUMBLE_SLACK_S > EG_CRUMBLE_DELAY_S {
            why.push(format!("{}: a Crumble too deep to cross before it falls", is(s.i)));
        }
        let next_of = |s: &SStep| {
            if s.i >= 0.0 && s.i.trunc() == s.i {
                steps.get(s.i as usize + 1)
            } else {
                None
            }
        };
        let meets_of = |s: &SStep, n: &SStep| {
            n.road0() == s.road0() && (n.z - n.d / 2.0 - n.gap.unwrap_or(0.0) - (s.z + s.d / 2.0)).abs() < 1e-6
        };
        if s.kind == "rail" || s.kind == "drum" {
            let next = next_of(s);
            let meets = next.is_some_and(|n| meets_of(s, n));
            let after = if meets { next.and_then(|n| n.gap).unwrap_or(0.0) } else { f64::INFINITY };
            let moving = law10 && meets && next.is_some_and(|n| n.kind == "rail" || n.kind == "drum");
            let closes = format!("{}: a Rail's travel closes on what stands beside it", is(s.i));
            if s.amp > jsmath::min(s.gap.unwrap_or(0.0), if moving { f64::INFINITY } else { after }) - EG_RAIL_CLEAR {
                why.push(closes.clone());
            }
            if moving && next.is_some_and(|n| rails_meet(s, n, b)) {
                why.push(format!("{closes} - travelling"));
            }
        }
        if s.kind == "slag" {
            if let Some(n) = next_of(s).filter(|n| meets_of(s, n)) {
                if !SLAG_AFTER.contains(&n.kind.as_str()) {
                    why.push(format!("{}: a slag crust left onto a {}", is(s.i), n.kind));
                }
            }
        }
    }
    for pair in eg_span_pairs(&steps, law_of(spec) >= EG_ROUTE_PROOF_LAW) {
        let w = eg_pair_windows(&pair, b);
        let at = match (&pair.b, &pair.a) {
            (Some(bb), _) => is(bb.i),
            (None, a) => format!("{}>ground", a.as_ref().map_or("undefined".into(), |a| is(a.i))),
        };
        let k = if law8
            && (pair.a.as_ref().is_some_and(|a| a.kit_is(&SET_KITS))
                || pair.b.as_ref().is_some_and(|b| b.kit_is(&SET_KITS)))
        {
            EG_SET_MARGIN
        } else {
            1.0
        };
        if w.worst12 < EG_WINDOW_MIN * k {
            why.push(format!(
                "{at}: a window of {} s in some 12 s{}",
                n2(w.worst12),
                if k > 1.0 { ", under a set piece's margin" } else { "" }
            ));
        } else if w.wait > EG_WAIT_MAX / k {
            why.push(format!(
                "{at}: a wait of {} s{}",
                n2(w.wait),
                if k > 1.0 { ", past a set piece's margin" } else { "" }
            ));
        }
        if pair.b.as_ref().is_some_and(|b| b.kind == "pend") && w.clear_run < EG_PEND_CLEAR_MIN {
            why.push(format!("{at}: a Pendulum's gap clear only {} s", n2(w.clear_run)));
        }
        if pair.a.as_ref().is_some_and(|a| CRUMBLE_KINDS.contains(&a.kind.as_str()))
            && w.wait > EG_CRUMBLE_DELAY_S - EG_CRUMBLE_SLACK_S
        {
            why.push(format!("{at}: a wait on a Crumble"));
        }
        if pair.a.as_ref().is_some_and(|a| a.kind == "sink") && w.wait > EG_SINK_WAIT_MAX / k {
            why.push(format!("{at}: a wait of {} s on a sinking flight", n2(w.wait)));
        }
    }
    if law8 {
        if let Some(t) = spec.get("tube").filter(|t| crate::shared::js::truthy(Some(t))) {
            let mps = nan(t, "mps");
            if EG_SPAN_RUN_MPS < EG_SET_MARGIN * mps {
                why.push(format!(
                    "the Collapsing Tube falls at {} m/s, past the span build's run over its margin",
                    crate::shared::js::template_string(t.get("mps"))
                ));
            }
        }
        for f in list(spec, "frags") {
            if text(f, "play") == "forgeline" && !eg_forge_line_clear(spec, f, b) {
                why.push(format!(
                    "the Forge Line at {} m: no crossing clear of its hammers from some start",
                    crate::shared::js::template_string(f.get("z0"))
                ));
            }
        }
    }
    let roads = if rt.routed { eg_route_roads(&rt.legs) } else { vec![0, 1] };
    if rt.routed {
        for &road in &roads {
            for g in &rt.legs[road as usize] {
                let w = eg_leg_refusal(g);
                if !w.is_empty() {
                    why.push(format!("road {road}, link {}: {w}", g.i));
                }
            }
        }
    }
    if why.is_empty() && median {
        let vv = num(spec, "v").or_else(|| num(spec, "law")).unwrap_or(f64::NAN);
        for &road in &roads {
            let c = if rt.routed {
                route_cross(&solved_legs(&rt.legs[road as usize]), vv)
            } else {
                road_cross(&steps, law_of(spec) >= EG_ROUTE_PROOF_LAW, v, f64::from(road), f64::NEG_INFINITY)
            };
            if c.n > 0 && c.fast > 0.0 && c.median > EG_MEDIAN_X * c.fast {
                why.push(format!(
                    "road {road}: a median crossing of {} s past {} x its fastest {} s",
                    to_fixed(c.median, 1),
                    EG_MEDIAN_X,
                    to_fixed(c.fast, 1)
                ));
            }
        }
    }
    if why.is_empty() {
        for f in list(spec, "frags") {
            if text(f, "cls") != "shaft" {
                continue;
            }
            let (froad, fz0, fz1, fx) = (num(f, "road").unwrap_or(0.0), nan(f, "z0"), nan(f, "z1"), nan(f, "x"));
            let own: Vec<SStep> = steps
                .iter()
                .filter(|s| {
                    s.road0() == froad
                        && s.z > fz0
                        && s.z < fz1
                        && (!rt.routed || (s.x - fx).abs() <= EG_ROUTE_COURSE_SIDE_M)
                })
                .cloned()
                .collect();
            let c = road_cross(&own, v >= EG_ROUTE_PROOF_LAW, v, froad, f64::NEG_INFINITY);
            if c.n > 0 && c.median > EG_SHAFT_MAX_S {
                why.push(format!("a shaft crossed in {} s, past {} s", to_fixed(c.median, 1), EG_SHAFT_MAX_S));
            }
        }
    }
    Proof { ok: why.is_empty(), why }
}

/// A road's course as the Steps' readers take it (`egCourseOf`): its steps, its checkpoints, its end.
#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    /// The road.
    pub road: f64,
    /// Its steps (the spec's own).
    pub steps: Vec<Value>,
    /// Its checkpoints `[x, y, z, r]`.
    pub checkpoints: Vec<[f64; 4]>,
    /// Where it meets its goal.
    pub end: f64,
}

/// `egCourseOf(spec, road)`: the course on a road, or None where the hall lays none.
pub fn eg_course_of(spec: &Value, road: f64) -> Option<Course> {
    let road_of = |s: &Value| num(s, "road").unwrap_or(0.0);
    let steps: Vec<Value> = list(spec, "steps").iter().filter(|s| road_of(s) == road).cloned().collect();
    let mut isles: Vec<&Value> = list(spec, "islands").iter().filter(|q| road_of(q) == road).collect();
    let start = if road == 0.0 {
        spec.get("arrive").filter(|a| crate::shared::js::truthy(Some(a)))
    } else if isles.is_empty() {
        None
    } else {
        Some(isles.remove(0))
    };
    let start = start?;
    if road != 0.0 && steps.is_empty() {
        return None;
    }
    let at = |q: &Value| [nan(q, "x"), num(q, "y").unwrap_or(0.0), nan(q, "z"), nan(q, "r")];
    let end_v = spec.get("end").filter(|e| crate::shared::js::truthy(Some(e)));
    let end = if Routing::of(spec).routed {
        match end_v {
            Some(e) => Route::of(spec).along_at(nan(e, "x"), nan(e, "y"), nan(e, "z"), road) - nan(e, "r"),
            None => Route::of(spec).len_of(road),
        }
    } else if road != 0.0 {
        let last = &steps[steps.len() - 1];
        nan(last, "z") + nan(last, "d") / 2.0
    } else {
        match end_v {
            Some(e) => nan(e, "z") - nan(e, "r"),
            None => nan(spec, "len"),
        }
    };
    let mut checkpoints = vec![at(start)];
    checkpoints.extend(isles.iter().map(|q| at(q)));
    Some(Course { road, steps, checkpoints, end })
}

/// The floor's height under (x, z): the highest disc, band or lane holding it.
fn floor_at(spec: &Value, x: f64, z: f64) -> Option<f64> {
    let mut y: Option<f64> = None;
    let mut take = |v: f64| {
        if y.is_none_or(|y| v > y) {
            y = Some(v);
        }
    };
    for d in list(spec, "discs") {
        let (dx, dz, r) = (x - nan(d, "x"), z - nan(d, "z"), nan(d, "r"));
        if dx * dx + dz * dz <= r * r {
            take(num(d, "y").unwrap_or(0.0));
        }
    }
    for b in list(spec, "bands") {
        if z >= nan(b, "z0") && z <= nan(b, "z1") && (x - nan(b, "x")).abs() <= nan(b, "halfW") {
            take(num(b, "y").unwrap_or(0.0));
        }
    }
    for l in list(spec, "lanes") {
        let (ax, az, bx, bz, hw) = (nan(l, "ax"), nan(l, "az"), nan(l, "bx"), nan(l, "bz"), nan(l, "hw"));
        let (dx, dz) = (bx - ax, bz - az);
        let l2 = dx * dx + dz * dz;
        let u = if l2 > 0.0 { jsmath::max(0.0, jsmath::min(1.0, ((x - ax) * dx + (z - az) * dz) / l2)) } else { 0.0 };
        let (ex, ez) = (x - (ax + dx * u), z - (az + dz * u));
        if ex * ex + ez * ez <= hw * hw {
            take(num(l, "y").unwrap_or(0.0));
        }
    }
    y
}

/// Spirebridge's plank over a gap (metres, the hall's frame).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plank {
    /// The gap's number in the chain.
    pub g: usize,
    /// Its road.
    pub road: f64,
    /// Its line across.
    pub x: f64,
    /// Its width.
    pub w: f64,
    /// Its near end.
    pub z0: f64,
    /// Its far end.
    pub z1: f64,
    /// Its near height.
    pub y0: f64,
    /// Its far height.
    pub y1: f64,
}

/// `egBridgeOf`: the plank over gap `g` of the chain `p`, or None.
pub fn eg_bridge_of(spec: &Value, g: usize, p: &[Pair]) -> Option<Plank> {
    let pr = p.get(g)?;
    let (a, b) = (pr.a.as_ref(), pr.b.as_ref());
    let on = b.or(a)?;
    if on.road0() == 2.0 || on.hd != 0.0 {
        return None;
    }
    let za = a.map_or(pr.edge, |a| a.z + a.d / 2.0);
    let zb = b.map_or(pr.edge, |b| b.z - b.d / 2.0);
    if !(zb - za > 0.05) {
        return None;
    }
    let y0 = match a {
        Some(a) => a.y,
        None => {
            let b = b?;
            floor_at(spec, b.x, za - EG_SB_LAP_M).unwrap_or(b.y)
        }
    };
    let y1 = match b {
        Some(b) => b.y,
        None => {
            let a = a?;
            floor_at(spec, a.x, zb + EG_SB_LAP_M).unwrap_or(a.y)
        }
    };
    if (y1 - y0).abs() * 100.0 > EG_SB_RISE_CM + 1e-6 {
        return None;
    }
    Some(Plank {
        g,
        road: on.road0(),
        x: on.x,
        w: jsmath::max(EG_SB_W_MIN, jsmath::min(EG_SB_W_MAX, on.w)),
        z0: za - EG_SB_LAP_M,
        z1: zb + EG_SB_LAP_M,
        y0,
        y1,
    })
}

/// `egBridgeY`: the plank's top at `z`.
pub fn eg_bridge_y(br: &Plank, z: f64) -> f64 {
    let l = br.z1 - br.z0;
    let u = if l > 0.0 { jsmath::max(0.0, jsmath::min(1.0, (z - br.z0) / l)) } else { 0.0 };
    br.y0 + (br.y1 - br.y0) * u
}

/// `egBridgeAhead`: the next gap ahead a plank spans, or -1.
pub fn eg_bridge_ahead(spec: &Value, x: f64, z: f64) -> i64 {
    let p = eg_span_pairs_of(spec);
    let (mut best, mut bz) = (-1i64, f64::INFINITY);
    for g in 0..p.len() {
        let Some(br) = eg_bridge_of(spec, g, &p) else { continue };
        if (x - br.x).abs() > EG_SB_SIDE_M {
            continue;
        }
        let (near, far) = (br.z0 + EG_SB_LAP_M, br.z1 - EG_SB_LAP_M);
        if far <= z + EG_BODY_R || near < z - EG_SB_BEHIND_M || near > z + EG_SB_AHEAD_M {
            continue;
        }
        if near < bz {
            bz = near;
            best = g as i64;
        }
    }
    best
}

/// `egOnBridge`: feet on the plank.
pub fn eg_on_bridge(br: Option<&Plank>, x: f64, y: f64, z: f64, up: f64, down: f64, pad: f64) -> bool {
    let Some(br) = br else { return false };
    if (x - br.x).abs() > br.w / 2.0 + pad || z < br.z0 - pad || z > br.z1 + pad {
        return false;
    }
    let top = eg_bridge_y(br, z);
    y <= top + up && y >= top - down
}
