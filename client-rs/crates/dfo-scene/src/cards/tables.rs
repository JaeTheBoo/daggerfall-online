//! src/world/card/cardTables.js: where a card table seats its players - the chairs round its box, the eye a seated player looks from,
//! the table's own frame (its middle and its long axis), and which chair a player takes.

use crate::doors::transform_point;
use crate::makers::js::{atan2, hypot};
use crate::mat::Mat4;

use super::motion::V3;

/// A seat's width along the table's edge, metres.
pub const SEAT_SPACING: f64 = 0.75;
/// A side shorter than this seats nobody.
pub const SEAT_SIDE_MIN: f64 = 0.6;
/// How far below a seat's eye the probe looks for its floor.
pub const SEAT_FLOOR_PROBE: f64 = 2.0;
/// The highest a thing under a seat may stand and still be sat over.
pub const SEAT_SURFACE_MAX: f64 = 0.55;
/// A seat with another player's seated feet within this of it is theirs.
pub const SEAT_TAKEN_RADIUS: f64 = 0.3;
/// src/player/seatPose.js: the seated eye (the standing eye less the hips' drop) and the sitter's distance from the edge.
pub const SEATED_EYE_HEIGHT: f64 = 1.7 - 0.48;
pub const SEAT_OUT: f64 = 0.35;
/// src/net/card/cardLaw.js: the fewest and the most a hold'em table seats.
pub const HOLDEM_SEATS_MIN: usize = 2;
pub const HOLDEM_SEATS_MAX: usize = 6;

/// seatFloorOk: what the probe met `down` metres below a seat's eye is something to sit over (a miss and NaN fail).
pub fn seat_floor_ok(down: f64) -> bool {
    (SEATED_EYE_HEIGHT - SEAT_SURFACE_MAX..=SEAT_FLOOR_PROBE).contains(&down)
}

/// yawToward: the camera's yaw from (x, z) toward (tx, tz) (its forward is [sin(yaw), 0, cos(yaw)]).
pub fn yaw_toward(x: f64, z: f64, tx: f64, tz: f64) -> f64 {
    atan2(tx - x, tz - z)
}

/// A box (model or world).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: V3,
    pub max: V3,
}

/// The side a seat is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    PosX,
    NegX,
    PosZ,
    NegZ,
}

impl Side {
    pub fn name(self) -> &'static str {
        match self {
            Side::PosX => "+x",
            Side::NegX => "-x",
            Side::PosZ => "+z",
            Side::NegZ => "-z",
        }
    }
}

/// A seat spot in the box's space: the seat's point, the side's inward normal and the side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub lx: f64,
    pub lz: f64,
    pub nx: f64,
    pub nz: f64,
    pub side: Side,
}

/// seatSpots: the seats a box could hold, the +x, -x, +z and -z sides in turn, each from its low end.
pub fn seat_spots(b: &Aabb) -> Vec<Spot> {
    let ([x0, _, z0], [x1, _, z1]) = (b.min, b.max);
    let along = |len: f64| if len < SEAT_SIDE_MIN { 0 } else { ((len / SEAT_SPACING).floor() as i64).max(1) };
    let (nz_, nx_) = (along(z1 - z0), along(x1 - x0));
    let sides: [(Side, i64, f64, f64); 4] = [
        (Side::PosX, nz_, -1.0, 0.0),
        (Side::NegX, nz_, 1.0, 0.0),
        (Side::PosZ, nx_, 0.0, -1.0),
        (Side::NegZ, nx_, 0.0, 1.0),
    ];
    let mut spots = Vec::new();
    for (side, n, nx, nz) in sides {
        for k in 0..n {
            let t = (k as f64 + 0.5) / n as f64;
            let (lx, lz) = match side {
                Side::PosX => (x1 + SEAT_OUT, z0 + t * (z1 - z0)),
                Side::NegX => (x0 - SEAT_OUT, z0 + t * (z1 - z0)),
                Side::PosZ => (x0 + t * (x1 - x0), z1 + SEAT_OUT),
                Side::NegZ => (x0 + t * (x1 - x0), z0 - SEAT_OUT),
            };
            spots.push(Spot { lx, lz, nx, nz, side });
        }
    }
    spots
}

/// A table as the scene knows it: its world box, and its model's own box and matrix (without them, the world box
/// unturned).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Table {
    pub aabb: Aabb,
    pub model_box: Option<Aabb>,
    pub matrix: Option<Mat4>,
}

const IDENTITY: Mat4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// A kept seat: its point, floor and side, the sitter's feet, the table's top above them, the seated eye, the yaw
/// square to its side and the pitch down at the table's middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub x: f64,
    pub z: f64,
    pub floor_y: f64,
    pub side: Side,
    pub feet: V3,
    pub top: f64,
    pub eye: V3,
    pub yaw: f64,
    pub pitch: f64,
}

fn mid(b: &Aabb) -> V3 {
    [(b.min[0] + b.max[0]) / 2.0, (b.min[1] + b.max[1]) / 2.0, (b.min[2] + b.max[2]) / 2.0]
}

/// cardTableSeats: the spots the host's probe `clear(from, to)` keeps, at most HOLDEM_SEATS_MAX taken round the sides
/// in turn; none when fewer than HOLDEM_SEATS_MIN are kept.
pub fn card_table_seats(table: &Table, mut clear: impl FnMut(V3, V3) -> bool) -> Vec<Seat> {
    let aabb = table.aabb;
    let b = table.model_box.unwrap_or(aabb);
    let m = table.matrix.unwrap_or(IDENTITY);
    let (floor_y, top_y) = (aabb.min[1], aabb.max[1]);
    let mid_l = mid(&b);
    let mid_w = transform_point(&m, mid_l);
    let mut kept = Vec::new();
    for s in seat_spots(&b) {
        let p = transform_point(&m, [s.lx, mid_l[1], s.lz]);
        let q = transform_point(&m, [s.lx + s.nx, mid_l[1], s.lz + s.nz]);
        let eye = [p[0], floor_y + SEATED_EYE_HEIGHT, p[2]];
        if !clear([mid_w[0], eye[1], mid_w[2]], eye) {
            continue;
        }
        kept.push(Seat {
            x: p[0],
            z: p[2],
            floor_y,
            side: s.side,
            feet: [p[0], floor_y, p[2]],
            top: top_y - floor_y,
            eye,
            yaw: yaw_toward(p[0], p[2], q[0], q[2]),
            pitch: atan2(top_y - eye[1], hypot(&[mid_w[0] - eye[0], mid_w[2] - eye[2]])),
        });
    }
    if kept.len() < HOLDEM_SEATS_MIN {
        return Vec::new();
    }
    if kept.len() <= HOLDEM_SEATS_MAX {
        return kept;
    }
    // Round the sides in turn (in the order each side first appears), so six are not all on one edge.
    let mut queues: Vec<(Side, Vec<usize>)> = Vec::new();
    for (i, s) in kept.iter().enumerate() {
        match queues.iter_mut().find(|q| q.0 == s.side) {
            Some(q) => q.1.push(i),
            None => queues.push((s.side, vec![i])),
        }
    }
    let mut out = Vec::new();
    let mut k = 0;
    while out.len() < HOLDEM_SEATS_MAX {
        for q in &queues {
            if let Some(&i) = q.1.get(k) {
                if out.len() < HOLDEM_SEATS_MAX {
                    out.push(i);
                }
            }
        }
        k += 1;
    }
    kept.into_iter().enumerate().filter(|(i, _)| out.contains(i)).map(|(_, s)| s).collect()
}

/// The table's own frame: the middle of its top, the yaw its long side runs along, half its length and breadth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub centre: V3,
    pub axis_yaw: f64,
    pub half_long: f64,
    pub half_short: f64,
}

/// tableFrame: the frame from the table's own box turned by its matrix.
pub fn table_frame(table: &Table) -> Frame {
    let b = table.model_box.unwrap_or(table.aabb);
    let m = table.matrix.unwrap_or(IDENTITY);
    let md = mid(&b);
    let (lx, lz) = (b.max[0] - b.min[0], b.max[2] - b.min[2]);
    let c = transform_point(&m, md);
    let along = if lx >= lz {
        transform_point(&m, [md[0] + 1.0, md[1], md[2]])
    } else {
        transform_point(&m, [md[0], md[1], md[2] + 1.0])
    };
    Frame {
        centre: [c[0], table.aabb.max[1], c[2]],
        axis_yaw: yaw_toward(c[0], c[2], along[0], along[2]),
        half_long: lx.max(lz) / 2.0,
        half_short: lx.min(lz) / 2.0,
    }
}

/// takenSeats: the seats with one of `feet` within SEAT_TAKEN_RADIUS on the ground.
pub fn taken_seats(seats: &[Seat], feet: &[V3]) -> Vec<usize> {
    (0..seats.len())
        .filter(|&i| feet.iter().any(|f| hypot(&[f[0] - seats[i].x, f[2] - seats[i].z]) <= SEAT_TAKEN_RADIUS))
        .collect()
}

/// nearestFreeSeat: the nearest seat to (x, z) not in `taken`, or None.
pub fn nearest_free_seat(seats: &[Seat], x: f64, z: f64, taken: &[usize]) -> Option<usize> {
    let (mut best, mut best_d) = (None, f64::INFINITY);
    for (i, s) in seats.iter().enumerate() {
        if taken.contains(&i) {
            continue;
        }
        let d = hypot(&[s.x - x, s.z - z]);
        if d < best_d {
            best = Some(i);
            best_d = d;
        }
    }
    best
}
