//! The Unmoored Steps' frame (src/scenes/superDungeon/sdSteps.js `createSdSteps`'s `ride`, `pose` and `sdBreathBand`):
//! where each step's collider stands at the realm's clock (sunk while it is gone), a Crumble step touched by my foot, the
//! body carried with the step it stands on, the Warp's breath pushing it along x over the Crumble, the span it last stood
//! in and where the void casts it back to. Every screen moves the steps on the realm's anchored clock, so every client
//! stands each step in the same place; the body's moves feed the motor, whose numbers the server replays.
//!
//! The laws it reads: dfo-events `elite::span` (the Drift's swing, the Beat's clock), dfo-worldrules `sd::steps` (the
//! Crumble, the spans, the breath's reach, the void, the cast-back). The meshes, the looks (pendulums, plates, chunks,
//! ghosts, waystones, the vane), the sounds and `sdChunkWays`/`sdChunkMatrix` are the drawing thread's.

use dfo_events::elite::span::{eg_beat_at, eg_drift_dx, Step, EG_BEAT_SOLID_S};
use dfo_events::super_dungeon::brain::SD_REALM_ORIGIN;
use dfo_worldrules::sd::steps::{
    cast_back_to, crumble_after, in_breath, in_void, span_at, Checkpoint, SD_CRUMBLE_BACK, SD_CRUMBLE_DELAY,
    SD_GUST_EVERY, SD_GUST_FOR,
};

/// `SD_STEP_GONE_Y`: where a gone step's bucket waits (the realm's y), out of every reach.
pub const SD_STEP_GONE_Y: f64 = -400.0;
/// `SD_BREATH_BAND_M`: how far either side of a course's steps its breath reaches.
pub const SD_BREATH_BAND_M: f64 = 3.0;
/// `BREATH_DT_MAX`: the longest frame the breath pushes for (s).
pub const BREATH_DT_MAX: f64 = 0.1;
/// src/world/superDungeon/sdSteps.js `SD_GUST_SPEED`: the breath's sideways speed (m/s).
pub const SD_GUST_SPEED: f64 = 3.0;
/// `SD_CHECKS_KEY`: the checkpoints' collider bucket.
pub const SD_CHECKS_KEY: &str = "sd:steps:checks";

/// `sdStepKey(i)`: a step's collider bucket.
pub fn sd_step_key(i: f64) -> String {
    format!("sd:step:{}", dfo_js::num_str(i))
}

/// A course as the Steps read it (`{ steps, checkpoints, end }`); `span` is each step's span.
#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    pub steps: Vec<(Step, f64)>,
    pub checkpoints: Vec<Checkpoint>,
    pub end: f64,
}

/// `sdBreathBand(course)`: the breath's band across a course `[x0, x1]` (the realm's x); `None` for the Hour's own
/// course (`hour`), which breathes at every x.
pub fn sd_breath_band(course: &Course, hour: bool) -> Option<(f64, f64)> {
    if hour {
        return None;
    }
    let (mut a, mut b) = (f64::INFINITY, f64::NEG_INFINITY);
    for (s, _) in &course.steps {
        let w = if s.w.is_nan() { 0.0 } else { s.w };
        let amp = if s.amp.is_nan() { 0.0 } else { s.amp };
        let h = w / 2.0 + amp + SD_BREATH_BAND_M;
        a = dfo_motor::jsmath::min(a, s.x - h);
        b = dfo_motor::jsmath::max(b, s.x + h);
    }
    Some((a, b))
}

/// The breath at `t` (src/world/superDungeon/sdSteps.js `gustAt`'s push): the sideways speed now, 0 between gusts.
/// dfo-scene's `sd::steps_law::gust_at` holds the same; kept here so the rules crate stands off the renderer.
pub fn gust_push(t: f64) -> f64 {
    let n = (t / SD_GUST_EVERY).floor();
    let u = t - n * SD_GUST_EVERY;
    if u < SD_GUST_FOR {
        if n % 2.0 == 0.0 {
            SD_GUST_SPEED
        } else {
            -SD_GUST_SPEED
        }
    } else {
        0.0
    }
}

/// One step's frame state: its bucket's place now and last frame, whether it stood solid, and when my foot first stood
/// on it (a Crumble's).
#[derive(Clone, Debug, PartialEq)]
pub struct StepState {
    pub t: [f64; 3],
    pub was: [f64; 3],
    pub solid: bool,
    pub was_solid: bool,
    pub touched: Option<f64>,
}

/// The motor's body as the ride reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub grounded: bool,
    pub jumping: bool,
    /// The collider bucket it stands on.
    pub ground_key: Option<String>,
    /// Its feet, the dungeon's frame.
    pub pos: Option<[f64; 3]>,
}

/// What a frame asks of the host.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RideOut {
    /// My foot first stood on this Crumble step (its index): its grind is heard.
    pub touched: Option<usize>,
    /// `body.carryBy(dx, dy, dz)`: the step under me moved.
    pub carry: Option<[f64; 3]>,
    /// The breath's push along x (m), moved through the collider (`move(pos, dx, 0, 0, height, stepUp)`), and its
    /// step-up flag (grounded and not jumping).
    pub push: Option<(f64, bool)>,
    /// The landing of a cast-back (the dungeon's frame).
    pub cast_back: Option<[f64; 3]>,
}

/// The Steps' frame state (`createSdSteps`): each step's, and the span my feet last stood in.
#[derive(Clone, Debug, PartialEq)]
pub struct SdStepsRide {
    pub course: Course,
    pub band: Option<(f64, f64)>,
    pub steps: Vec<StepState>,
    pub last_span: f64,
}

impl SdStepsRide {
    /// The Steps on a course; `hour` is whether it is the Hour's own (no breath band).
    pub fn new(course: Course, hour: bool) -> Self {
        let gone = [0.0, SD_STEP_GONE_Y, 0.0];
        let steps = course
            .steps
            .iter()
            .map(|_| StepState { t: gone, was: gone, solid: false, was_solid: false, touched: None })
            .collect();
        SdStepsRide { band: sd_breath_band(&course, hour), course, steps, last_span: -1.0 }
    }

    /// `pose(st)`: a step stood where the law has it at `t`.
    fn pose(&mut self, k: usize, t: f64) {
        let (s, _) = &self.course.steps[k];
        let st = &mut self.steps[k];
        st.was = st.t;
        st.was_solid = st.solid;
        let ax = if s.kind == "drift" { s.x + eg_drift_dx(s, t) } else { s.x };
        let (x, y, z) = (SD_REALM_ORIGIN[0] + ax, SD_REALM_ORIGIN[1] + s.y, SD_REALM_ORIGIN[2] + s.z);
        let mut solid = true;
        if s.kind == "beat" {
            solid = eg_beat_at(s, t) < EG_BEAT_SOLID_S;
        } else if s.kind == "crumble" {
            let mut since = -1.0;
            if let Some(at) = st.touched {
                since = t - at;
                if !(0.0..SD_CRUMBLE_DELAY + SD_CRUMBLE_BACK).contains(&since) {
                    st.touched = None;
                    since = -1.0;
                }
            }
            solid = crumble_after(Some(since)).whole;
        }
        st.solid = solid;
        st.t = [x, if solid { y } else { SD_STEP_GONE_Y }, z];
    }

    /// `ride(t, dt, body, live)`: one frame before the motor.
    pub fn ride(&mut self, t: f64, dt: f64, body: Option<&Body>, live: bool) -> RideOut {
        let mut out = RideOut::default();
        let on = body
            .filter(|b| b.grounded)
            .and_then(|b| b.ground_key.as_deref())
            .and_then(|key| (0..self.steps.len()).find(|&k| sd_step_key(self.course.steps[k].0.i) == key));
        if let Some(k) = on {
            if live && self.course.steps[k].0.kind == "crumble" && self.steps[k].touched.is_none() {
                self.steps[k].touched = Some(t);
                out.touched = Some(k);
            }
        }
        for k in 0..self.steps.len() {
            self.pose(k, t);
        }
        if let Some(k) = on {
            let st = &self.steps[k];
            if st.solid && st.was_solid {
                let d = [st.t[0] - st.was[0], st.t[1] - st.was[1], st.t[2] - st.was[2]];
                if d != [0.0; 3] {
                    out.carry = Some(d);
                }
            }
        }
        let Some(b) = body else { return out };
        let Some(pos) = b.pos.filter(|_| live) else { return out };
        let (ry, rz) = (pos[1] - SD_REALM_ORIGIN[1], pos[2] - SD_REALM_ORIGIN[2]);
        let span = f64::from(span_at(rz, &self.course.checkpoints));
        if b.grounded {
            self.last_span = on.map_or(span, |k| self.course.steps[k].1);
        }
        let push = gust_push(t);
        let rx = pos[0] - SD_REALM_ORIGIN[0];
        let on_line = self.band.is_none_or(|(a, z)| rx >= a && rx <= z);
        if push != 0.0 && on_line && in_breath(rz, &self.course.checkpoints, self.course.end) && dt > 0.0 {
            out.push = Some((push * dfo_motor::jsmath::min(dt, BREATH_DT_MAX), b.grounded && !b.jumping));
        }
        if in_void(ry) {
            out.cast_back = cast_back_to(self.last_span, &self.course.checkpoints)
                .map(|c| [c[0] + SD_REALM_ORIGIN[0], c[1] + SD_REALM_ORIGIN[1], c[2] + SD_REALM_ORIGIN[2]]);
        }
        out
    }
}
