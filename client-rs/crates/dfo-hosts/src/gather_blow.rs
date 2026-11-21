//! What a landed gathering blow does besides its sound (src/systems/gatherBlow.js): the view's dip (BLOW-SHAKE, the
//! enhanced skin's) and the chunks a worked vein sheds toward the striker, to fall at its foot, lie a moment and sink
//! away. The chunks are the striker's own world and decide nothing.
// `!(x > 0.0)` keeps the JS's NaN arm: a NaN is not past the line.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

/// A blow's feel: the springs' peaks (`pitch` degrees, `eye` metres, down negative) and the hands' dip (screen heights).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlowFeel {
    pub pitch: f64,
    pub eye: f64,
    pub hands_y: f64,
}

/// src/systems/gatherBlow.js GATHER_BLOW_FEEL, by the act's kind ("chop", "mine") and whether it was the clean one.
pub fn gather_blow_row(kind: &str, clean: bool) -> Option<BlowFeel> {
    let r = |pitch, eye, hands_y| Some(BlowFeel { pitch, eye, hands_y });
    match (kind, clean) {
        ("chop", false) => r(-0.45, -0.012, 0.022),
        ("chop", true) => r(-0.65, -0.018, 0.03),
        ("mine", false) => r(-0.5, -0.014, 0.025),
        ("mine", true) => r(-0.7, -0.02, 0.034),
        _ => None,
    }
}

/// src/systems/gatherBlow.js landedBlow: whether the blow just struck was a Clean Cut or a strike on the glint.
pub fn landed_clean(last: Option<&str>) -> bool {
    matches!(last, Some("clean") | Some("glint"))
}

/// src/systems/gatherBlow.js gatherBlowFeel: the feel to kick into the technique springs at `motion` (the player's technique
/// camera motion), or None on the classic skin, under reduced motion, at Off, or for an act that swings nothing.
pub fn gather_blow_feel(kind: &str, clean: bool, enhanced: bool, motion: f64, reduced: bool) -> Option<BlowFeel> {
    let row = gather_blow_row(kind, clean)?;
    if !enhanced || reduced || !(motion > 0.0) {
        return None;
    }
    Some(row)
}

/// src/systems/gatherBlow.js VEIN_CHUNKS.
pub const CHUNKS_PLAIN: usize = 3;
pub const CHUNKS_CLEAN: usize = 5;
pub const CHUNKS_LAST: usize = 7;
pub const CHUNK_SCALE: f64 = 0.32;
pub const CHUNK_FACE: f64 = 0.35;
pub const CHUNK_SPREAD: f64 = 0.12;
pub const CHUNK_OUT: [f64; 2] = [1.1, 2.4];
pub const CHUNK_UP: [f64; 2] = [1.4, 3.0];
pub const CHUNK_SIDE: f64 = 1.1;
pub const CHUNK_GRAVITY: f64 = 9.81;
pub const CHUNK_REST_S: f64 = 1.2;
pub const CHUNK_SINK_S: f64 = 0.35;
pub const CHUNK_FLY_MAX_S: f64 = 1.5;

/// src/systems/gatherBlow.js chunksFor.
pub fn chunks_for(last: bool, clean: bool) -> usize {
    if last {
        CHUNKS_LAST
    } else if clean {
        CHUNKS_CLEAN
    } else {
        CHUNKS_PLAIN
    }
}

/// A chunk: its place and velocity, its time aloft, how long it has lain (-1 while it flies), when and how high it
/// comes down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chunk {
    pub p: [f64; 3],
    pub v: [f64; 3],
    pub t: f64,
    pub rest: f64,
    pub land: f64,
    pub floor: f64,
}

/// src/systems/gatherBlow.js shedChunks: `n` chunks out of the struck face at `at`, toward `eye`. `ground` the ground's height
/// anywhere (None: the flat `floor`).
pub fn shed_chunks(
    at: [f64; 3],
    eye: [f64; 3],
    n: usize,
    rand: &mut impl FnMut() -> f64,
    floor: f64,
    ground: Option<&dyn Fn(f64, f64) -> f64>,
) -> Vec<Chunk> {
    let (mut dx, mut dz) = (eye[0] - at[0], eye[2] - at[2]);
    let l = dx.hypot(dz);
    if l > 1e-6 {
        dx /= l;
        dz /= l;
    } else {
        dx = 0.0;
        dz = 1.0;
    }
    let (sx, sz) = (-dz, dx);
    (0..n)
        .map(|_| {
            let across = (2.0 * rand() - 1.0) * CHUNK_SPREAD;
            let high = (2.0 * rand() - 1.0) * CHUNK_SPREAD;
            let o = CHUNK_OUT[0] + rand() * (CHUNK_OUT[1] - CHUNK_OUT[0]);
            let a = (2.0 * rand() - 1.0) * CHUNK_SIDE;
            let u = CHUNK_UP[0] + rand() * (CHUNK_UP[1] - CHUNK_UP[0]);
            let p = [at[0] + dx * CHUNK_FACE + sx * across, at[1] + high, at[2] + dz * CHUNK_FACE + sz * across];
            let v = [dx * o + sx * a, u, dz * o + sz * a];
            let (land, fl) = chunk_landing_of(p, v, floor, ground);
            Chunk { p, v, t: 0.0, rest: -1.0, land, floor: fl }
        })
        .collect()
}

fn arc_y(p: [f64; 3], v: [f64; 3], t: f64) -> f64 {
    p[1] + v[1] * t - 0.5 * CHUNK_GRAVITY * t * t
}

const LAND_STEPS: u32 = 64;
const LAND_HALVINGS: u32 = 24;

/// src/systems/gatherBlow.js chunkLandingOf: (seconds aloft, height it lies at), onto the flat `floor` or where the arc first
/// meets `ground`; at most CHUNK_FLY_MAX_S aloft.
pub fn chunk_landing_of(p: [f64; 3], v: [f64; 3], floor: f64, ground: Option<&dyn Fn(f64, f64) -> f64>) -> (f64, f64) {
    let (g, tm) = (CHUNK_GRAVITY, CHUNK_FLY_MAX_S);
    let Some(ground) = ground else {
        let disc = v[1] * v[1] + 2.0 * g * (p[1] - floor);
        let t = if disc > 0.0 { (v[1] + disc.sqrt()) / g } else { 0.0 };
        return if t < tm { (t, floor) } else { (tm, arc_y(p, v, tm)) };
    };
    let over = |t: f64| arc_y(p, v, t) - ground(p[0] + v[0] * t, p[2] + v[2] * t);
    if !(over(0.0) > 0.0) {
        return (0.0, p[1].max(ground(p[0], p[2])));
    }
    let mut a = 0.0;
    for k in 1..=LAND_STEPS {
        let mut b = (tm * k as f64) / LAND_STEPS as f64;
        if !(over(b) > 0.0) {
            for _ in 0..LAND_HALVINGS {
                let m = (a + b) / 2.0;
                if over(m) > 0.0 {
                    a = m;
                } else {
                    b = m;
                }
            }
            return (b, ground(p[0] + v[0] * b, p[2] + v[2] * b));
        }
        a = b;
    }
    (tm, arc_y(p, v, tm))
}

/// src/systems/gatherBlow.js stepChunk: one chunk's frame, landing at the very moment within the step. False once it has lain
/// and sunk away.
pub fn step_chunk(c: &mut Chunk, dt: f64) -> bool {
    let gone = CHUNK_REST_S + CHUNK_SINK_S;
    if !(dt > 0.0) {
        return c.rest < gone;
    }
    if c.rest < 0.0 {
        let g = CHUNK_GRAVITY;
        let left = c.land - c.t;
        let s = if left <= dt { left.max(0.0) } else { dt };
        c.p[0] += c.v[0] * s;
        c.p[2] += c.v[2] * s;
        c.p[1] += c.v[1] * s - 0.5 * g * s * s;
        c.v[1] -= g * s;
        if left > dt {
            c.t += s;
            return true;
        }
        c.t = c.land;
        c.p[1] = c.floor;
        c.rest = dt - s;
        return c.rest < gone;
    }
    c.rest += dt;
    c.rest < gone
}

/// src/systems/gatherBlow.js chunkSink: how far a lying chunk has sunk, of its height `h`.
pub fn chunk_sink(c: &Chunk, h: f64) -> f64 {
    if c.rest < CHUNK_REST_S {
        0.0
    } else {
        ((c.rest - CHUNK_REST_S) / CHUNK_SINK_S).min(1.0) * h
    }
}

/// src/systems/gatherBlow.js chunkBox: the box `[x0, y0, z0, x1, y1, z1]` a burst's chunks can reach.
pub fn chunk_box(at: [f64; 3], floor: f64, h: f64, w: f64) -> [f64; 6] {
    let g = CHUNK_GRAVITY;
    let drop = (at[1] + CHUNK_SPREAD - floor).max(0.0);
    let flight = CHUNK_FLY_MAX_S.min((CHUNK_UP[1] + (CHUNK_UP[1] * CHUNK_UP[1] + 2.0 * g * drop).sqrt()) / g);
    let r = CHUNK_FACE + CHUNK_SPREAD + CHUNK_OUT[1].hypot(CHUNK_SIDE) * flight + w / 2.0;
    let rise = CHUNK_SPREAD + (CHUNK_UP[1] * CHUNK_UP[1]) / (2.0 * g);
    [at[0] - r, floor.min(at[1]) - h, at[2] - r, at[0] + r, at[1] + rise + h, at[2] + r]
}
