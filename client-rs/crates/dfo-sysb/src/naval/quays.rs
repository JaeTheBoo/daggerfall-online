//! The quays a ship docks at (src/systems/naval/quays.js): a berth's frame, where a gangway meets her and its foot on
//! the quay, the berth a ship of mine warps in to and her warping. The quay's dressing and plan (`planQuay`,
//! `pierDress`, `pierOutline`, `lanternLights`: the piles, bollards, cargo and lamps) are the drawing's.

use dfo_motor::jsmath::{atan2, cos, exp, hypot2, max, min, sin, tan};

use super::ship_life::{alongside, berth_size, BERTH_HULL};

pub const QUAY_GAP: f64 = 0.8;
pub const QUAY_WIDTH: f64 = 4.5;
pub const QUAY_DECK_UP: f64 = 1.6;
pub const QUAY_ENDS: f64 = 3.0;
pub const LANTERN_UP: f64 = 3.2;
pub const LANTERN_ARM: f64 = 0.45;
pub const LANTERN_DROP: f64 = 0.35;
pub const DOCK_WAY: f64 = 2.0;
pub const DOCK_REACH_M: f64 = 25.0;
pub const DOCK_ANGLE: f64 = 40.0;
pub const DOCK_EASE: f64 = 0.5;
pub const WARP_SPEED: f64 = 2.0;
pub const FAST_M: f64 = 1.5;
pub const FAST_DEG: f64 = 6.0;
pub const GANGWAY_REACH: f64 = 3.0;
pub const GANGWAY_ASHORE: f64 = 1.5;
pub const GANGWAY_FACING: f64 = 0.7;
pub const GANGWAY_SLOPE: f64 = 30.0;
pub const GANGWAY_CLEAR: f64 = 2.0;
pub const GANGWAY_BACK: f64 = 1.0;
pub const GANGWAY_LANE: f64 = 1.6;
pub const QUAY_KERB_W: f64 = 0.3;
pub const QUAY_KERB_H: f64 = 0.15;
/// Where a gangway meets each hull, `[x, y]` in her frame at her waist (`GANGWAY_SIDE`).
pub const GANGWAY_SIDE: [[f64; 2]; 5] = [[0.95, 0.7], [1.9, 2.26], [5.45, 6.7], [9.2, 10.75], [6.21, 8.31]];
/// The hulls no quay takes (`DOCK_REFUSED`): the Large Galley.
pub const DOCK_REFUSED: [i64; 1] = [3];

const TAU: f64 = std::f64::consts::PI * 2.0;
const DEG: f64 = std::f64::consts::PI / 180.0;
fn wrap(a: f64) -> f64 {
    let a = a % TAU;
    if a > std::f64::consts::PI {
        a - TAU
    } else if a < -std::f64::consts::PI {
        a + TAU
    } else {
        a
    }
}

/// Where a gangway meets `hull` (`gangwaySide`), the port's own builds standing.
pub fn gangway_side(hull: i64) -> [f64; 2] {
    usize::try_from(hull).ok().and_then(|h| GANGWAY_SIDE.get(h)).copied().unwrap_or(GANGWAY_SIDE[0])
}

/// A berth as the quays read it: her place, her yaw and the shore's normal (`[x, z]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Berth {
    pub pos: [f64; 2],
    pub yaw: f64,
    pub normal: [f64; 2],
}

/// A berth's frame (`quayFrame`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuayFrame {
    pub origin: [f64; 2],
    pub theta: f64,
    pub z_sign: f64,
    pub half_width: f64,
    pub z0: f64,
    pub z1: f64,
}

/// `quayFrame(berth, hull)`.
pub fn quay_frame(b: &Berth, hull: i64) -> QuayFrame {
    let [nx, nz] = b.normal;
    let theta = atan2(nz, -nx);
    let fz = sin(b.yaw) * nz - cos(b.yaw) * nx;
    let z_sign = if fz >= 0.0 { 1.0 } else { -1.0 };
    let s = berth_size(hull);
    let (z_aft, z_bow) = if z_sign > 0.0 { (s.aft_z, s.bow_z) } else { (-s.bow_z, -s.aft_z) };
    QuayFrame { origin: b.pos, theta, z_sign, half_width: s.half_width, z0: min(z_aft, z_bow), z1: max(z_aft, z_bow) }
}

/// A point of the berth's frame in the scene (`quayToScene`).
pub fn quay_to_scene(f: &QuayFrame, lx: f64, lz: f64) -> [f64; 2] {
    let (c, s) = (cos(f.theta), sin(f.theta));
    [f.origin[0] + lx * c + lz * s, f.origin[1] - lx * s + lz * c]
}

/// A scene point in the berth's frame (`sceneToQuay`).
pub fn scene_to_quay(f: &QuayFrame, x: f64, z: f64) -> [f64; 2] {
    let (c, s) = (cos(f.theta), sin(f.theta));
    let (dx, dz) = (x - f.origin[0], z - f.origin[1]);
    [dx * c - dz * s, dx * s + dz * c]
}

/// A harbour's key as a number for the cargo's stream, FNV-1a over UTF-16 units (`keyHash`).
pub fn key_hash(key: &str) -> u32 {
    key.encode_utf16().fold(0x811c_9dc5u32, |h, c| (h ^ u32::from(c)).wrapping_mul(0x0100_0193))
}

/// A lantern's glass in the berth's frame for a post at `(lx, lz)` (`lanternHead`).
pub fn lantern_head(lx: f64, lz: f64, deck: f64) -> [f64; 3] {
    [lx - LANTERN_ARM, deck + LANTERN_UP - LANTERN_DROP, lz]
}
/// A jetty lamp's glass (`jettyLanternHead`).
pub fn jetty_lantern_head(lx: f64, lz: f64, side: f64, deck: f64) -> [f64; 3] {
    [lx, deck + LANTERN_UP - LANTERN_DROP, lz + side * LANTERN_ARM]
}

/// A berth a ship may warp in to (`dockFor`'s list): its harbour's key, its index, the harbour's hull, its name and
/// whether it is free.
#[derive(Debug, Clone, PartialEq)]
pub struct DockBerth {
    pub key: String,
    pub index: f64,
    pub berth: Berth,
    pub hull: Option<i64>,
    pub name: Option<String>,
    pub free: bool,
}

/// THE BERTH A SHIP OF MINE WARPS IN TO (`dockFor`'s answer).
#[derive(Debug, Clone, PartialEq)]
pub struct Dock {
    pub key: String,
    pub index: f64,
    pub name: Option<String>,
    pub pos: [f64; 2],
    pub yaw: f64,
    pub d: f64,
}

/// `dockFor(ship, berths)`: `pos` her `[x, y, z]`.
pub fn dock_for(pos: [f64; 3], yaw: f64, hull: i64, berths: &[DockBerth]) -> Option<Dock> {
    if DOCK_REFUSED.contains(&hull) {
        return None;
    }
    let mut best: Option<Dock> = None;
    for b in berths.iter().filter(|b| b.free) {
        let at = alongside(b.berth.pos, b.berth.normal, hull, b.hull.unwrap_or(BERTH_HULL));
        let d = hypot2(at[0] - pos[0], at[1] - pos[2]);
        if d > DOCK_REACH_M || best.as_ref().is_some_and(|x| d >= x.d) {
            continue;
        }
        let ahead = wrap(yaw - b.berth.yaw).abs() <= std::f64::consts::PI / 2.0;
        let y = if ahead { b.berth.yaw } else { wrap(b.berth.yaw + std::f64::consts::PI) };
        if wrap(yaw - y).abs() > DOCK_ANGLE * DEG {
            continue;
        }
        best = Some(Dock { key: b.key.clone(), index: b.index, name: b.name.clone(), pos: at, yaw: y, d });
    }
    best
}

/// Whether she lies made fast at `dock` (`madeFast`).
pub fn made_fast(yaw: f64, dock: Option<&Dock>) -> bool {
    dock.is_some_and(|d| d.d <= FAST_M && wrap(yaw - d.yaw).abs() <= FAST_DEG * DEG)
}

/// One step of her warping in (`warpStep`): `(pos, yaw)`.
pub fn warp_step(pos: [f64; 2], yaw: f64, dock: &Dock, dt: f64) -> ([f64; 2], f64) {
    let t = max(0.0, dt);
    let (dx, dz) = (dock.pos[0] - pos[0], dock.pos[1] - pos[1]);
    let d = hypot2(dx, dz);
    let ease = 1.0 - exp(-DOCK_EASE * t);
    let step = min(WARP_SPEED * t, d * ease);
    let k = if d > 1e-9 { step / d } else { 1.0 };
    ([pos[0] + dx * k, pos[1] + dz * k], wrap(yaw + wrap(dock.yaw - yaw) * max(k, ease)))
}

/// Which of her sides lies to the quay: +1 starboard, -1 port (`quaySide`).
pub fn quay_side(yaw: f64, landward: [f64; 2]) -> f64 {
    let (sx, sz) = (cos(yaw), -sin(yaw));
    if sx * landward[0] + sz * landward[1] >= 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// A gangway's foot on the quay (`gangwayFoot`): `(x, y)`, y over the sea's top.
pub fn gangway_foot(head_x: f64, head_y: f64, x0: f64, x1: f64) -> (f64, f64) {
    if head_y <= QUAY_DECK_UP + QUAY_KERB_H {
        return (x0, QUAY_DECK_UP + QUAY_KERB_H);
    }
    let run = (head_y - QUAY_DECK_UP) / tan(GANGWAY_SLOPE * DEG);
    (min(x1 - GANGWAY_BACK, max(x0 + GANGWAY_CLEAR, head_x + run)), QUAY_DECK_UP)
}

/// The berth's landward direction in the scene (`landwardOf`).
pub fn landward_of(b: &Berth) -> [f64; 2] {
    [-b.normal[0], -b.normal[1]]
}
