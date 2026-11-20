//! Where a tavern's card table stands (`src/world/placedCardTable.js`): the room's floor walked from its entrance on a
//! half-metre grid, and the first spot, by the walk's own steps and three metres or more from the door, where the
//! table and the clear ring round it fit on walked floor, keep off doors, people and tables already stood, and leave
//! the walk a way round. The host stands the table there.

use crate::doors::transform_point;
use crate::makers::js::round;
use crate::mat::trs;
use std::collections::HashMap;

/// The card tables a tavern stands: the chips table, then the gold one.
pub const TAVERN_CARD_TABLES: usize = 2;
/// The walk's cell (metres).
pub const PLACE_CELL: f64 = 0.5;
/// The grid's x and z off Daggerfall's 1/40 m lattice.
pub const PLACE_GRID_OFF: [f64; 2] = [1.0 / 320.0, 1.0 / 640.0];
/// How far from the entrance the walk looks (metres, each way).
pub const PLACE_REACH_M: f64 = 16.0;
/// The nearest to the entrance, by the walk's steps, the table may stand (metres).
pub const PLACE_FROM_DOOR_M: f64 = 3.0;
/// The seat's distance out (src/player/seatPose.js SEAT_OUT).
const SEAT_OUT: f64 = 0.35;
/// The clear floor round the table's edge: the seat and a seated body behind it (metres).
pub const PLACE_RING_M: f64 = SEAT_OUT + 0.4;
/// The lane, in cells, the ring leaves round it, and how far past it the way round may go.
pub const PLACE_LANE_CELLS: i32 = 1;
pub const PLACE_ROUND_CELLS: i32 = 2;
/// A body's radius, and the heights over the floor it must be clear at (knees, head).
pub const PLACE_BODY_R: f64 = 0.2875;
pub const PLACE_CLEAR_HEIGHTS: [f64; 2] = [0.6, 1.5];
/// How far a cell's floor may sit from the entrance's and still be its storey.
pub const PLACE_STOREY_SLACK: f64 = 0.2125;
/// The height over the floor a cell's floor is looked for from (a head's).
pub const PLACE_PROBE_M: f64 = 1.9125;
/// A thing further than this over or under the entrance's floor is on another storey.
pub const PLACE_AVOID_DY: f64 = 2.5;

/// The room as the walk asks it.
pub trait RoomProbe {
    /// The floor's height straight down from a point, or None within reach.
    fn floor(&self, x: f64, y: f64, z: f64) -> Option<f64>;
    /// Whether nothing of the room is within `r` of a point.
    fn open(&self, x: f64, y: f64, z: f64, r: f64) -> bool;
}

/// What the table keeps clear of: a point and its radius (a door, a person, a flat, a marker), or a box's
/// half-extents (a table already stood, with its ring).
#[derive(Clone, Copy, Debug)]
pub enum Avoid {
    Round { at: [f64; 3], r: f64 },
    Boxed { at: [f64; 3], rx: f64, rz: f64 },
}

/// Where the table stands: its model's translation and turn, its footprint's middle and its ring's half-extents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableSpot {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw_deg: f64,
    pub cx: f64,
    pub cz: f64,
    pub hx: f64,
    pub hz: f64,
}

struct Way {
    yaw_deg: f64,
    hx: f64,
    hz: f64,
    ri: i32,
    rk: i32,
    ti: i32,
    tk: i32,
    mx: f64,
    mz: f64,
}

const STEPS: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// placedTableSpot: where a table of `bx` (its model's box, [min, max]) stands in the room, walked from `start` (the
/// entrance), or None when the room has no such floor.
pub fn placed_table_spot(
    bx: [[f64; 3]; 2],
    start: [f64; 3],
    probe: &dyn RoomProbe,
    avoid: &[Avoid],
) -> Option<TableSpot> {
    let (sx, sz) = (start[0] + PLACE_GRID_OFF[0], start[2] + PLACE_GRID_OFF[1]);
    let floor0 = probe.floor(sx, start[1] + 1.0, sz)?;
    let n = (PLACE_REACH_M / PLACE_CELL).round() as i32;
    let side = 2 * n + 1;
    let at = |i: i32| (i - n) as f64 * PLACE_CELL;
    let cells = (side * side) as usize;
    let mut walk = vec![0i8; cells];
    let mut floor_of = vec![0f64; cells];
    let mut walkable = |i: i32, k: i32| -> bool {
        if i < 0 || k < 0 || i >= side || k >= side {
            return false;
        }
        let c = (k * side + i) as usize;
        if walk[c] == 0 {
            let (x, z) = (sx + at(i), sz + at(k));
            let fy = probe.floor(x, floor0 + PLACE_PROBE_M, z);
            let ok = fy.is_some_and(|fy| (fy - floor0).abs() <= PLACE_STOREY_SLACK)
                && PLACE_CLEAR_HEIGHTS.iter().all(|h| probe.open(x, floor0 + h, z, PLACE_BODY_R));
            walk[c] = if ok { 1 } else { -1 };
            if ok {
                floor_of[c] = fy.unwrap();
            }
        }
        walk[c] == 1
    };
    let mut first = -1i32;
    'ring: for r in 0..=2i32 {
        for dk in -r..=r {
            for di in -r..=r {
                if di.abs().max(dk.abs()) == r && walkable(n + di, n + dk) {
                    first = (n + dk) * side + (n + di);
                    break 'ring;
                }
            }
        }
    }
    if first < 0 {
        return None;
    }
    let mut dist = vec![-1i32; cells];
    dist[first as usize] = 0;
    let mut order = vec![first];
    let mut q = 0;
    while q < order.len() {
        let c = order[q];
        q += 1;
        let (i, k) = (c % side, c / side);
        for [di, dk] in STEPS {
            let (ni, nk) = (i + di, k + dk);
            if !walkable(ni, nk) {
                continue;
            }
            let nc = (nk * side + ni) as usize;
            if dist[nc] >= 0 {
                continue;
            }
            dist[nc] = dist[c as usize] + 1;
            order.push(nc as i32);
        }
    }
    let [[x0, y0, z0], [x1, _, z1]] = bx;
    let mid = [(x0 + x1) / 2.0, (z0 + z1) / 2.0];
    let ways: Vec<Way> = [0.0, 90.0]
        .into_iter()
        .map(|yaw_deg| {
            let (ax, az) =
                if yaw_deg != 0.0 { ((z1 - z0) / 2.0, (x1 - x0) / 2.0) } else { ((x1 - x0) / 2.0, (z1 - z0) / 2.0) };
            let (hx, hz) = (ax + PLACE_RING_M, az + PLACE_RING_M);
            let m = transform_point(&trs([0.0; 3], 0.0, yaw_deg, 0.0, [1.0; 3]), [mid[0], 0.0, mid[1]]);
            Way {
                yaw_deg,
                hx,
                hz,
                ri: ((hx - PLACE_BODY_R) / PLACE_CELL).ceil().max(0.0) as i32,
                rk: ((hz - PLACE_BODY_R) / PLACE_CELL).ceil().max(0.0) as i32,
                ti: (ax / PLACE_CELL).floor() as i32,
                tk: (az / PLACE_CELL).floor() as i32,
                mx: m[0],
                mz: m[2],
            }
        })
        .collect();
    let at_of = |a: &Avoid| match *a {
        Avoid::Round { at, .. } | Avoid::Boxed { at, .. } => at,
    };
    let near: Vec<&Avoid> = avoid.iter().filter(|a| (at_of(a)[1] - floor0).abs() <= PLACE_AVOID_DY).collect();
    let from_door = (PLACE_FROM_DOOR_M / PLACE_CELL).ceil() as i32;
    let stood: Vec<[i32; 4]> = near
        .iter()
        .filter_map(|a| match **a {
            Avoid::Boxed { at, rx, rz } => {
                let ri = ((rx - PLACE_BODY_R) / PLACE_CELL).ceil().max(0.0) as i32 + PLACE_LANE_CELLS;
                let rk = ((rz - PLACE_BODY_R) / PLACE_CELL).ceil().max(0.0) as i32 + PLACE_LANE_CELLS;
                let ai = (round((at[0] - sx) / PLACE_CELL) as i32).saturating_add(n);
                let ak = (round((at[2] - sz) / PLACE_CELL) as i32).saturating_add(n);
                Some([ai.saturating_sub(ri), ai.saturating_add(ri), ak.saturating_sub(rk), ak.saturating_add(rk)])
            }
            Avoid::Round { .. } => None,
        })
        .collect();
    let (mut before, mut after, mut seen) = (vec![0i32; cells], vec![0i32; cells], vec![0i32; cells]);
    let mut stamp = 0;
    // Labels the walked cells of the window that `out` leaves in pieces, each its piece's first cell.
    let mut pieces = |lab: &mut [i32], [i0, i1, k0, k1]: [i32; 4], out: &dyn Fn(i32, i32) -> bool| {
        stamp += 1;
        for ck in k0..=k1 {
            for ci in i0..=i1 {
                let c0 = (ck * side + ci) as usize;
                if dist[c0] < 0 || seen[c0] == stamp || out(ci, ck) {
                    continue;
                }
                seen[c0] = stamp;
                lab[c0] = c0 as i32;
                let mut q = vec![c0 as i32];
                let mut h = 0;
                while h < q.len() {
                    let c = q[h];
                    h += 1;
                    let (qi, qk) = (c % side, c / side);
                    for [di, dk] in STEPS {
                        let (ni, nk) = (qi + di, qk + dk);
                        if ni < i0 || nk < k0 || ni > i1 || nk > k1 {
                            continue;
                        }
                        let nc = (nk * side + ni) as usize;
                        if dist[nc] < 0 || seen[nc] == stamp || out(ni, nk) {
                            continue;
                        }
                        seen[nc] = stamp;
                        lab[nc] = c0 as i32;
                        q.push(nc as i32);
                    }
                }
            }
        }
    };
    let mut in_the_way = |i: i32, k: i32, w: &Way| -> bool {
        let (li, lk) = (w.ri + PLACE_LANE_CELLS, w.rk + PLACE_LANE_CELLS);
        let out = move |ci: i32, ck: i32| (ci - i).abs() <= li && (ck - k).abs() <= lk;
        if out(first % side, first / side) {
            return true;
        }
        let m = PLACE_ROUND_CELLS;
        let [mut i0, mut i1, mut k0, mut k1] = [i - li, i + li, k - lk, k + lk];
        for &[a0, a1, b0, b1] in &stood {
            if a0 > i1 + m || a1 < i0 - m || b0 > k1 + m || b1 < k0 - m {
                continue;
            }
            [i0, i1, k0, k1] = [i0.min(a0), i1.max(a1), k0.min(b0), k1.max(b1)];
        }
        let win = [(i0 - m).max(0), (i1 + m).min(side - 1), (k0 - m).max(0), (k1 + m).min(side - 1)];
        pieces(&mut before, win, &|_, _| false);
        pieces(&mut after, win, &out);
        let mut joined: HashMap<i32, i32> = HashMap::new();
        for ck in win[2]..=win[3] {
            for ci in win[0]..=win[1] {
                let c = (ck * side + ci) as usize;
                if dist[c] < 0 || out(ci, ck) {
                    continue;
                }
                match joined.get(&before[c]) {
                    None => {
                        joined.insert(before[c], after[c]);
                    }
                    Some(&was) if was != after[c] => return true,
                    _ => {}
                }
            }
        }
        false
    };
    for &c in &order {
        if dist[c as usize] < from_door {
            continue;
        }
        let (i, k) = (c % side, c / side);
        let (cx, cz) = (sx + at(i), sz + at(k));
        for w in &ways {
            let covered = (-w.rk..=w.rk).all(|dk| {
                (-w.ri..=w.ri).all(|di| {
                    let (ii, kk) = (i + di, k + dk);
                    ii >= 0 && kk >= 0 && ii < side && kk < side && dist[(kk * side + ii) as usize] >= 0
                })
            });
            if !covered {
                continue;
            }
            let blocked = near.iter().any(|a| {
                let (p, rx, rz) = match **a {
                    Avoid::Round { at, r } => (at, r, r),
                    Avoid::Boxed { at, rx, rz } => (at, rx, rz),
                };
                (p[0] - cx).abs() < w.hx + rx && (p[2] - cz).abs() < w.hz + rz
            });
            if blocked || in_the_way(i, k, w) {
                continue;
            }
            let mut fy = f64::NEG_INFINITY;
            for dk in -w.tk..=w.tk {
                for di in -w.ti..=w.ti {
                    fy = fy.max(floor_of[((k + dk) * side + (i + di)) as usize]);
                }
            }
            return Some(TableSpot {
                x: cx - w.mx,
                y: fy - y0,
                z: cz - w.mz,
                yaw_deg: w.yaw_deg,
                cx,
                cz,
                hx: w.hx,
                hz: w.hz,
            });
        }
    }
    None
}
