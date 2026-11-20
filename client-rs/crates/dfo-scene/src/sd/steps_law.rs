//! What the Steps' meshes read of sdSteps.js (the course's law, the other thread's): the slabs' sizes, the riser, the
//! gusts' timing, and the Hour's course laid out (src/net/eliteGates/egSpanLaw.js courseOf over SD_COURSE_SPEC, the Hour's plain course: no
//! spire road, no ground runs). The rules (cast back, crumble, spans) stay the rule thread's.

use super::SD_ARENA;

/// sdHall.js SD_FIRST_STEP: the first island of the Steps (x, z, r).
pub const SD_FIRST_STEP: (f64, f64, f64) = (0.0, 72.0, 3.0);

pub const SD_STEP_THICK: f64 = 0.6;
/// A slab's top: w across x, d along z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub w: f64,
    pub d: f64,
}
pub const SD_DRIFT_SIZE: Size = Size { w: 3.0, d: 2.4 };
pub const SD_BEAT_SIZE: Size = Size { w: 3.0, d: 2.6 };
pub const SD_CRUMBLE_SIZE: Size = Size { w: 2.6, d: 2.6 };
pub const SD_RISER_H: f64 = 2.3;
pub const SD_BEAT_CYCLE: f64 = 3.6;
pub const SD_BEAT_SOLID: f64 = 2.4;
pub const SD_BEAT_HALF: f64 = SD_BEAT_CYCLE / 2.0;
pub const SD_BEAT_BLINK: f64 = 0.4;
pub const SD_CRUMBLE_DELAY: f64 = 0.7;
pub const SD_CRUMBLE_BACK: f64 = 5.0;
pub const SD_GUST_EVERY: f64 = 6.0;
pub const SD_GUST_FOR: f64 = 1.0;
pub const SD_GUST_SPEED: f64 = 3.0;
pub const SD_GUST_WARN: f64 = 1.0;

/// A step's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Drift,
    Beat,
    Riser,
    Crumble,
}

/// A step of the course (courseOf's record).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub i: usize,
    pub kind: Kind,
    pub span: usize,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
    pub d: f64,
    pub amp: f64,
    pub period: f64,
    pub phase: f64,
    pub beat: f64,
}

/// A checkpoint: a disc at (x, y, z), radius r.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Checkpoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
}

/// SD_COURSE: the steps in the order they are crossed, the checkpoints A, B and C, and where the course ends.
#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    pub steps: Vec<Step>,
    pub checkpoints: Vec<Checkpoint>,
    pub end: f64,
}

const DRIFT_GAPS: [f64; 9] = [2.6, 2.8, 2.4, 3.0, 2.6, 3.2, 2.8, 2.6, 2.6];
const DRIFT_AMPS: [f64; 8] = [1.2, 1.6, 1.0, 1.8, 1.4, 2.0, 1.6, 1.2];
const DRIFT_PERIODS: [f64; 8] = [4.0, 5.0, 6.0, 4.5, 7.0, 5.5, 6.5, 5.0];
const BEAT_PLAN: [(Kind, f64); 9] = [
    (Kind::Beat, 2.6),
    (Kind::Beat, 2.8),
    (Kind::Beat, 2.6),
    (Kind::Riser, 0.0),
    (Kind::Beat, 2.6),
    (Kind::Beat, 2.8),
    (Kind::Riser, 0.0),
    (Kind::Beat, 2.6),
    (Kind::Beat, 2.8),
];
const BEAT_TO_C: f64 = 2.6;
const CRUMBLE_GAPS: [f64; 8] = [2.6, 2.4, 2.8, 2.6, 2.8, 2.6, 2.8, 2.6];
const CRUMBLE_TO_ARENA: f64 = 2.4;
const CHECK_R: f64 = 3.0;

/// sdSteps.js SD_COURSE: src/net/eliteGates/egSpanLaw.js courseOf(SD_COURSE_SPEC), the Hour's course.
pub fn sd_course() -> Course {
    let (sx, sz, sr) = SD_FIRST_STEP;
    let mut steps: Vec<Step> = Vec::new();
    let mut checkpoints = vec![Checkpoint { x: sx, y: 0.0, z: sz, r: sr }];
    let (mut edge, mut y) = (sz + sr, 0.0);
    let mut put = |kind, span, size: Size, gap: f64, amp, period, phase, beat, y: f64, edge: &mut f64| {
        let z = *edge + gap + size.d / 2.0;
        let i = steps.len();
        steps.push(Step { i, kind, span, x: 0.0, y, z, w: size.w, d: size.d, amp, period, phase, beat });
        *edge = z + size.d / 2.0;
    };
    // The Drift (span 0), then B.
    for k in 0..8 {
        put(
            Kind::Drift,
            0,
            SD_DRIFT_SIZE,
            DRIFT_GAPS[k],
            DRIFT_AMPS[k],
            DRIFT_PERIODS[k],
            k as f64 * 0.9,
            0.0,
            y,
            &mut edge,
        );
    }
    let check = |edge: &mut f64, y: f64, gap: f64, cps: &mut Vec<Checkpoint>| {
        let z = *edge + gap + CHECK_R;
        cps.push(Checkpoint { x: 0.0, y, z, r: CHECK_R });
        *edge = z + CHECK_R;
    };
    check(&mut edge, y, DRIFT_GAPS[8], &mut checkpoints);
    // The Beat (span 1), its risers lifting the course; then C.
    let mut beat = 0u32;
    for (kind, gap) in BEAT_PLAN {
        if kind == Kind::Riser {
            y += SD_RISER_H;
            put(kind, 1, SD_BEAT_SIZE, gap, 0.0, 0.0, 0.0, 0.0, y, &mut edge);
        } else {
            let b = (beat % 2) as f64 * SD_BEAT_HALF;
            beat += 1;
            put(kind, 1, SD_BEAT_SIZE, gap, 0.0, 0.0, 0.0, b, y, &mut edge);
        }
    }
    check(&mut edge, y, BEAT_TO_C, &mut checkpoints);
    // The Crumble (span 2), each a step down to the arena's floor.
    let drop = y / CRUMBLE_GAPS.len() as f64;
    for gap in CRUMBLE_GAPS {
        y = (y - drop).max(0.0);
        put(Kind::Crumble, 2, SD_CRUMBLE_SIZE, gap, 0.0, 0.0, 0.0, 0.0, y, &mut edge);
    }
    Course { steps, checkpoints, end: edge + CRUMBLE_TO_ARENA }
}

/// sdSteps.js gustAt: the Warp's breath at `t`: (push along x in m/s, whether its wind is rising).
pub fn gust_at(t: f64) -> (f64, bool) {
    let n = (t / SD_GUST_EVERY).floor();
    let u = t - n * SD_GUST_EVERY;
    let sign = if n % 2.0 == 0.0 { 1.0 } else { -1.0 };
    (if u < SD_GUST_FOR { sign * SD_GUST_SPEED } else { 0.0 }, u >= SD_GUST_EVERY - SD_GUST_WARN)
}

/// The steps' free band (z0, z1): from inside the first step's far edge to inside the arena's near edge.
pub fn steps_free() -> (f64, f64) {
    (SD_FIRST_STEP.1 + SD_FIRST_STEP.2 - 0.4, SD_ARENA.z - SD_ARENA.r + 0.4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sd::SD_STEPS;

    #[test]
    fn course_runs_from_the_first_step_to_the_arena() {
        let c = sd_course();
        assert_eq!(c.steps.len(), 8 + 9 + 8);
        assert_eq!(c.checkpoints.len(), 3);
        assert!(c.steps.windows(2).all(|w| w[1].z > w[0].z));
        assert_eq!(c.steps.last().unwrap().y, 0.0);
        assert!(c.end > SD_STEPS.0 && c.end < SD_ARENA.z);
    }
}
