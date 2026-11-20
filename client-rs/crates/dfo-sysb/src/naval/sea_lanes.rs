//! The packet lanes (src/systems/naval/seaLanes.js): a port's roadstead, the lanes between ports, each lane's packets
//! on the shared clock and a packet's pursuit of her leg. The way's search over the map's water (`lanePixels`,
//! `holdsLine`, `straighten`, `subWay`, `wayOffSea`, `laneWay`) reads the kernel's sea and is not ported here.

use dfo_motor::jsmath::{floor, hypot2, max, min};
use dfo_sea::captain::{ShipClass, SHIP_CLASSES};
use dfo_society::lw_seed::hash32;

use crate::js::{mulberry32, round, to_uint32};

pub const ROADSTEAD_PX: i64 = 3;
pub const LANE_NEIGHBOURS: usize = 2;
pub const LANE_MAX_PX: f64 = 30.0;
pub const LANE_PATH_PX: f64 = 60.0;
pub const LANE_SEARCH: f64 = 20000.0;
pub const LANE_STRAIGHT_STEPS: f64 = 4.0;
pub const LANE_CRUISE: f64 = 0.7;
pub const LANE_DWELL_S: f64 = 600.0;
pub const LANE_HEADWAY_S: f64 = 1800.0;
pub const LANE_PACKETS_MAX: f64 = 400.0;
pub const LANE_NAVY: f64 = 0.25;
pub const LANE_LEVEL: f64 = 10.0;
pub const LANE_SALT: f64 = 0x1a4e5 as f64;
pub const LANE_LINEAGE: usize = 24;
pub const KERNEL_RETRIES: f64 = 12.0;
pub const SUB_CELL: f64 = 1.0 / 8.0;
pub const SUB_REACH: f64 = 1.0;
/// Metres a native unit (819.2 m a pixel of NATIVE_PIXEL units).
pub const M_PER_NATIVE: f64 = 819.2 / 32768.0;
const LARGE_GALLEY: i64 = 3;

/// The merchant and navy classes a packet draws from (navalShips.js SHIP_CLASSES): id, `minLevel`, `weight`.
const POOL: [(&str, &str, i64, f64); 7] = [
    ("merchantCoaster", "merchant", 1, 5.0),
    ("merchantGalleon", "merchant", 3, 3.0),
    ("merchantCarrack", "merchant", 5, 2.0),
    ("navyCutter", "navy", 1, 3.0),
    ("navyGalley", "navy", 6, 2.0),
    ("fishingSkiff", "merchant", 999, 0.0),
    ("fishingSmack", "merchant", 999, 0.0),
];

fn class_by_id(id: &str) -> Option<&'static ShipClass> {
    SHIP_CLASSES.iter().find(|c| c.id == id)
}

/// `classFor` for a packet's two factions: the class `level` has reached, drawn by weight with `r` in [0, 1).
pub fn lane_class_for(faction: &str, level: f64, r: f64) -> Option<&'static ShipClass> {
    let level = max(1.0, f64::from(crate::js::to_int32(level)));
    let all: Vec<_> = POOL.iter().filter(|c| c.1 == faction).collect();
    let mut list: Vec<_> = all.iter().filter(|c| c.2 as f64 <= level).copied().collect();
    if list.is_empty() {
        list = all.into_iter().take(1).collect();
    }
    let total = list.iter().fold(0.0, |s, c| s + c.3);
    let mut x = max(0.0, min(0.999999, r)) * total;
    for c in &list {
        x -= c.3;
        if x < 0.0 {
            return class_by_id(c.0);
        }
    }
    list.last().and_then(|c| class_by_id(c.0))
}

/// A port as the lanes see it.
#[derive(Clone, Debug, PartialEq)]
pub struct LanePort {
    pub id: f64,
    pub name: String,
    pub px: i64,
    pub py: i64,
    pub region: Option<f64>,
    /// A canal harbour's own reach (px) and neighbour count.
    pub reach: Option<f64>,
    pub neighbours: Option<usize>,
    pub road: Option<(i64, i64)>,
}

/// `roadsteadOf`: the nearest open-sea pixel within ROADSTEAD_PX of the port, ring by ring; `roomy` prefers the one
/// with the most open sea about it.
pub fn roadstead_of(px: i64, py: i64, open: &dyn Fn(i64, i64) -> bool, roomy: bool) -> Option<(i64, i64)> {
    let room = |x: i64, y: i64| {
        let mut n = 0;
        for j in -1..=1 {
            for i in -1..=1 {
                if (i != 0 || j != 0) && open(x + i, y + j) {
                    n += 1;
                }
            }
        }
        n
    };
    for r in 1..=ROADSTEAD_PX {
        let (mut best, mut bd, mut br) = (None, i64::MAX, -1);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let (x, y) = (px + dx, py + dy);
                if !open(x, y) {
                    continue;
                }
                let d = dx * dx + dy * dy;
                let n = if roomy { room(x, y) } else { 0 };
                if n > br || (n == br && d < bd) {
                    (br, bd, best) = (n, d, Some((x, y)));
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// A lane between two ports, `a` the lower id; each port carries its roadstead.
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub key: String,
    pub a: LanePort,
    pub b: LanePort,
}

/// `laneNetwork`: each port with a roadstead to its nearest within reach, each pair once.
pub fn lane_network(
    ports: &[LanePort],
    open: &dyn Fn(i64, i64) -> bool,
    max_px: f64,
    roomy: bool,
    far_px: f64,
) -> Vec<Lane> {
    let mut sea: Vec<LanePort> = ports.to_vec();
    sea.sort_by(|p, q| p.id.partial_cmp(&q.id).unwrap_or(std::cmp::Ordering::Equal));
    let sea: Vec<LanePort> = sea
        .into_iter()
        .filter_map(|mut p| {
            p.road = Some(roadstead_of(p.px, p.py, open, roomy)?);
            Some(p)
        })
        .collect();
    let mut out: Vec<Lane> = Vec::new();
    for (pi, p) in sea.iter().enumerate() {
        let reach = max(max_px, p.reach.unwrap_or(0.0));
        let pr = p.road.unwrap_or_default();
        let mut by: Vec<(&LanePort, f64)> = sea
            .iter()
            .enumerate()
            .filter(|(qi, _)| *qi != pi)
            .map(|(_, q)| {
                let qr = q.road.unwrap_or_default();
                (q, hypot2((qr.0 - pr.0) as f64, (qr.1 - pr.1) as f64))
            })
            .filter(|x| x.1 > 0.0)
            .collect();
        by.sort_by(|x, y| {
            let k = x.1 - y.1;
            let k = if k != 0.0 { k } else { x.0.id - y.0.id };
            k.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        let reached: Vec<_> = by.iter().filter(|x| x.1 <= reach).collect();
        let pool = if reached.is_empty() { by.iter().filter(|x| x.1 <= far_px).collect() } else { reached };
        for (q, _) in pool.into_iter().take(p.neighbours.unwrap_or(LANE_NEIGHBOURS)) {
            let (a, b) = if p.id < q.id { (p, *q) } else { (*q, p) };
            let key = format!("{}-{}", crate::js::number_to_string(a.id), crate::js::number_to_string(b.id));
            if !out.iter().any(|l| l.key == key) {
                out.push(Lane { key, a: a.clone(), b: b.clone() });
            }
        }
    }
    out
}

/// `laneSeed`: the lane's own seed (its two ports').
pub fn lane_seed(a_id: f64, b_id: f64) -> u32 {
    hash32(&[f64::from(to_uint32(a_id)), f64::from(to_uint32(b_id)), LANE_SALT])
}

/// A lane's packet as `packetOf` draws her.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packet {
    pub seed: u32,
    pub cls: Option<&'static ShipClass>,
    pub speed: f64,
    pub phase: f64,
}

/// `packetOf`: the lane's `k`th packet of `count`.
pub fn packet_of(a_id: f64, b_id: f64, k: f64, count: f64) -> Packet {
    let ls = lane_seed(a_id, b_id);
    let seed = hash32(&[f64::from(ls), f64::from(to_uint32(k)), LANE_SALT]);
    let mut r = mulberry32(seed);
    let faction = if r() < LANE_NAVY { "navy" } else { "merchant" };
    let mut cls = lane_class_for(faction, LANE_LEVEL, r());
    if cls.is_some_and(|c| c.hull == LARGE_GALLEY) {
        cls = lane_class_for(faction, 1.0, r());
    }
    Packet {
        seed,
        cls,
        speed: cls.map_or(4.0, |c| c.speed) * LANE_CRUISE,
        phase: (mulberry32(ls)() + k / max(1.0, count)) % 1.0,
    }
}

/// A lane's way: its points (native `[x, z]`) from `a` to `b` and its length (m).
#[derive(Clone, Debug, PartialEq)]
pub struct LaneWay {
    pub pts: Vec<[f64; 2]>,
    pub len: f64,
}

/// A packet where the shared clock has her (`packetAt`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub struct PacketAt {
    pub id: String,
    pub k: f64,
    pub voyage: f64,
    pub seeds: Vec<u32>,
    pub packet: Packet,
    pub region: f64,
    /// `true` sailing, `false` lying at a port.
    pub sailing: bool,
    /// Sailing: whether she sails from `a` to `b`. Lying: whether she lies at `b` (`port_is_b`), home `a`.
    pub outward: bool,
    pub port_is_b: Option<bool>,
    pub at: [f64; 2],
    pub dir: [f64; 2],
    pub until: Option<f64>,
}

fn along(pts: &[[f64; 2]], s: f64) -> ([f64; 2], [f64; 2]) {
    let mut left = max(0.0, s);
    for i in 1..pts.len() {
        let (a, b) = (pts[i - 1], pts[i]);
        let seg = hypot2(b[0] - a[0], b[1] - a[1]) * M_PER_NATIVE;
        if left <= seg || i == pts.len() - 1 {
            let k = if seg > 0.0 { min(1.0, left / seg) } else { 1.0 };
            return ([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k], [b[0] - a[0], b[1] - a[1]]);
        }
        left -= seg;
    }
    (pts.last().copied().unwrap_or([f64::NAN, f64::NAN]), [0.0, 0.0])
}

/// `packetsAt`'s count: how many packets a lane of `way_len` metres sails.
pub fn packets_count(a_id: f64, b_id: f64, way_len: f64) -> f64 {
    let first = packet_of(a_id, b_id, 0.0, 1.0);
    let leg = way_len / max(0.1, first.speed);
    min(LANE_PACKETS_MAX, max(1.0, round(2.0 * (leg + LANE_DWELL_S) / LANE_HEADWAY_S)))
}

/// `packetAt`: the lane's `k`th packet of `count` at shared time `ms`. `None` for a way with no points.
pub fn packet_at(lane: &Lane, way: &LaneWay, ms: f64, k: f64, count: f64) -> Option<PacketAt> {
    if way.pts.is_empty() {
        return None;
    }
    let p = packet_of(lane.a.id, lane.b.id, k, count);
    let leg = way.len / max(0.1, p.speed);
    let period = 2.0 * (leg + LANE_DWELL_S);
    let t = ms / 1000.0 + p.phase * period;
    let voyage = floor(t / period);
    let tau = t - voyage * period;
    let seeds = (0..LANE_LINEAGE)
        .map(|j| hash32(&[f64::from(p.seed), f64::from(to_uint32(voyage - j as f64)), LANE_SALT]))
        .collect();
    let id = format!("L{}.{}.{}", lane.key, crate::js::number_to_string(k), crate::js::number_to_string(voyage));
    let rev: Vec<[f64; 2]> = way.pts.iter().rev().copied().collect();
    let start = voyage * period - p.phase * period;
    let mut out = PacketAt {
        id,
        k,
        voyage,
        seeds,
        packet: p,
        region: lane.a.region.unwrap_or(-1.0),
        sailing: true,
        outward: true,
        port_is_b: None,
        at: [0.0, 0.0],
        dir: [0.0, 0.0],
        until: None,
    };
    let lie = |out: &mut PacketAt, pts: &[[f64; 2]], outward: bool, until: f64| {
        out.sailing = false;
        out.outward = outward;
        out.port_is_b = Some(outward);
        out.at = pts.last().copied().unwrap_or_default();
        out.until = Some(until);
    };
    if tau < leg {
        (out.at, out.dir) = along(&way.pts, tau * p.speed);
    } else if tau < leg + LANE_DWELL_S {
        lie(&mut out, &way.pts, true, start + leg + LANE_DWELL_S);
    } else if tau < 2.0 * leg + LANE_DWELL_S {
        out.outward = false;
        (out.at, out.dir) = along(&rev, (tau - leg - LANE_DWELL_S) * p.speed);
    } else {
        lie(&mut out, &rev, false, start + period);
    }
    Some(out)
}

/// `pursue`: the point `ahead` on along `leg` from its point nearest `(x, z)`, and how far that point lies from the
/// leg's end, as `(x, z, left)`; `None` for no leg.
pub fn pursue(leg: &[[f64; 2]], x: f64, z: f64, ahead: f64) -> Option<(f64, f64, f64)> {
    match leg.len() {
        0 => return None,
        1 => return Some((leg[0][0], leg[0][1], 0.0)),
        _ => {}
    }
    let len = |i: usize| hypot2(leg[i][0] - leg[i - 1][0], leg[i][1] - leg[i - 1][1]);
    let (mut best, mut seg, mut t) = (f64::INFINITY, 1, 0.0);
    for i in 1..leg.len() {
        let (ax, az) = (leg[i - 1][0], leg[i - 1][1]);
        let (dx, dz) = (leg[i][0] - ax, leg[i][1] - az);
        let l2 = dx * dx + dz * dz;
        let k = if l2 > 0.0 { max(0.0, min(1.0, ((x - ax) * dx + (z - az) * dz) / l2)) } else { 0.0 };
        let (ex, ez) = (x - (ax + dx * k), z - (az + dz * k));
        let d = ex * ex + ez * ez;
        if d < best {
            (best, seg, t) = (d, i, k);
        }
    }
    let mut left = len(seg) * (1.0 - t);
    for i in seg + 1..leg.len() {
        left += len(i);
    }
    let mut need = max(0.0, ahead);
    let mut k = t;
    for i in seg..leg.len() {
        let l = len(i);
        let rest = l * (1.0 - k);
        if l > 0.0 && need <= rest {
            let kk = k + need / l;
            let (a, b) = (leg[i - 1], leg[i]);
            return Some((a[0] + (b[0] - a[0]) * kk, a[1] + (b[1] - a[1]) * kk, left));
        }
        need -= rest;
        k = 0.0;
    }
    let e = leg[leg.len() - 1];
    Some((e[0], e[1], left))
}
