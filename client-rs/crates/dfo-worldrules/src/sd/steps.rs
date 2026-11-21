//! src/world/superDungeon/sdSteps.js's rules: the void that casts a body back and what that costs, a Crumble step after a
//! foot touched it, the Warp's breath seen, which span a body is over, and where a cast-back stands it.
//!
//! Left out: the course laid out, the slabs' sizes and the gusts (dfo-scene's `sd::steps_law`: `sd_course`, `gust_at`,
//! `steps_free`), and src/net/eliteGates/egSpanLaw.js's platform clock it re-exports (`stepAt`, `beatStands`, `beatBlinks`, `beatWarned`:
//! dfo-events' `elite::span`). The checkpoints are the Hour's course's, as the JS lays them.

/// Below this (the realm's y) the Hour casts a body back; and the share of its health that costs.
pub const SD_VOID_Y: f64 = -30.0;
pub const SD_CAST_BACK_LOSS: f64 = 0.15;
/// The Crumble: a touched step falls this long after (s), is whole again this long after it fell, and falls so fast.
pub const SD_CRUMBLE_DELAY: f64 = 0.7;
pub const SD_CRUMBLE_BACK: f64 = 5.0;
pub const SD_CRUMBLE_FALL_G: f64 = 9.8;
/// The Warp's gusts: every this long (s), for this long, and the wind rising this long before.
pub const SD_GUST_EVERY: f64 = 6.0;
pub const SD_GUST_FOR: f64 = 1.0;
pub const SD_GUST_WARN: f64 = 1.0;

/// A checkpoint: its centre (the realm's frame) and radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Checkpoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
}
/// `SD_CHECKPOINTS`: A (the first step), B (before the Beat), C (before the Crumble), as the course lays them.
pub const SD_CHECKPOINTS: [Checkpoint; 3] = [
    Checkpoint { x: 0.0, y: 0.0, z: 72.0, r: 3.0 },
    Checkpoint { x: 0.0, y: 0.0, z: 121.80000000000003, r: 3.0 },
    Checkpoint { x: 0.0, y: 4.6, z: 172.60000000000022, r: 3.0 },
];
/// `SD_COURSE_END`: where the course ends, the arena's near edge.
pub const SD_COURSE_END: f64 = 220.00000000000043;

/// src/net/superDungeon/sdBrain.js `SD_ARENA`: the arena's centre and radius (the realm's frame).
pub const SD_ARENA: (f64, f64, f64) = (0.0, 246.0, 26.0);
/// src/world/superDungeon/sdHall.js `SD_FIRST_STEP`: the first step's centre and radius.
const FIRST_STEP: (f64, f64, f64) = (0.0, 72.0, 3.0);
/// `SD_STEPS_FREE`: the band the edge lets go of, from just inside the first step's far edge to just inside the arena.
pub const SD_STEPS_FREE_Z0: f64 = FIRST_STEP.1 + FIRST_STEP.2 - 0.4;
pub const SD_STEPS_FREE_Z1: f64 = SD_ARENA.1 - SD_ARENA.2 + 0.4;
pub const SD_STEPS_FREE_HALF_W: f64 = 40.0;

/// One of the edge's floors (src/world/superDungeon/sdRealm.js realmClamp's shapes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Floor {
    /// A band along z about x, `half_w` either side.
    Band { x: f64, z0: f64, z1: f64, half_w: f64 },
    /// A disc.
    Disc { x: f64, z: f64, r: f64 },
}
/// `SD_STEPS_FLOORS`: the Steps' band and the arena.
pub const SD_STEPS_FLOORS: [Floor; 2] = [
    Floor::Band { x: 0.0, z0: SD_STEPS_FREE_Z0, z1: SD_STEPS_FREE_Z1, half_w: SD_STEPS_FREE_HALF_W },
    Floor::Disc { x: SD_ARENA.0, z: SD_ARENA.1, r: SD_ARENA.2 },
];

/// `spanAt`: the span a z falls in (0 the Drift, 1 the Beat, 2 the Crumble) by the checkpoints' near edges; -1 before
/// A's.
pub fn span_at(z: f64, checkpoints: &[Checkpoint]) -> i32 {
    for (k, c) in checkpoints.iter().enumerate().rev() {
        if z >= c.z - c.r {
            return k as i32;
        }
    }
    -1
}

/// A Crumble step after a touch: how far it has fallen, whether it stands whole, whether it shakes (its warning).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crumble {
    pub drop: f64,
    pub whole: bool,
    pub shaking: bool,
}

/// `crumbleAfter`: a Crumble step `since` seconds after a foot first touched it (None: untouched).
pub fn crumble_after(since: Option<f64>) -> Crumble {
    let Some(since) = since.filter(|s| !(*s < 0.0 || *s >= SD_CRUMBLE_DELAY + SD_CRUMBLE_BACK)) else {
        return Crumble { drop: 0.0, whole: true, shaking: false };
    };
    if since < SD_CRUMBLE_DELAY {
        return Crumble { drop: 0.0, whole: true, shaking: true };
    }
    let f = since - SD_CRUMBLE_DELAY;
    Crumble { drop: 0.5 * SD_CRUMBLE_FALL_G * f * f, whole: false, shaking: false }
}

/// `breathSeen`: from the instant the wind rises through the gust, the way that gust blows (+1 or -1 along x, 0 when
/// none is due) and how far through that span it is.
pub fn breath_seen(t: f64) -> (f64, f64) {
    let n = dfo_motor::jsmath::floor((t + SD_GUST_WARN) / SD_GUST_EVERY);
    let u = t + SD_GUST_WARN - n * SD_GUST_EVERY;
    let span = SD_GUST_WARN + SD_GUST_FOR;
    if u < span {
        (if n % 2.0 == 0.0 { 1.0 } else { -1.0 }, u / span)
    } else {
        (0.0, 0.0)
    }
}

/// `inBreath`: whether a body at realm z feels the Warp's breath - over the Crumble alone, from C's far edge to the
/// course's end. A course with no third checkpoint has no breath.
pub fn in_breath(z: f64, checkpoints: &[Checkpoint], end: f64) -> bool {
    checkpoints.get(2).is_some_and(|c| z > c.z + c.r && z < end)
}

/// `inVoid`: whether a body (the realm's y) has fallen past the course into the void.
pub fn in_void(y: f64) -> bool {
    y < SD_VOID_Y
}

/// `castBackTo`: where a body cast back stands - its span's checkpoint's centre, the span held to the course's.
/// None where the JS reads no checkpoint (a fractional or NaN span, no checkpoints).
pub fn cast_back_to(span: f64, checkpoints: &[Checkpoint]) -> Option<[f64; 3]> {
    let last = checkpoints.len() as f64 - 1.0;
    let i = dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(last, span));
    if i.is_nan() || i < 0.0 || i.fract() != 0.0 {
        return None;
    }
    checkpoints.get(i as usize).map(|c| [c.x, c.y, c.z])
}
