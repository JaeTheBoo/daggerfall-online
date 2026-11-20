//! The Sky-Ketch's deck, ported from `src/net/ketch/ketchDeck.js`: its parts in the deck's frame, the frame's move
//! into the dungeon's, the mast-lift's clock, the Sailwalk's course, the bridge's sections and rail, the hazards'
//! landings, and which part of the ship a point stands in. Both ends read it; the relay judges, the page draws.

use std::f64::consts::PI;
use std::sync::LazyLock;

use dfo_motor::jsmath::{atan2, cos, sin};
use serde::Serialize;
use serde_json::{json, Value};

use super::kit::hypot;
use crate::js::round;

/// The deck's frame's origin in the dungeon's (the Hour's `SD_REALM_ORIGIN`).
pub const KT_ORIGIN: [f64; 3] = [25.6, 0.0, 25.6];
/// A point in the deck's frame, in the dungeon's.
pub fn deck_to_dungeon(x: f64, y: f64, z: f64) -> [f64; 3] {
    [KT_ORIGIN[0] + x, KT_ORIGIN[1] + y, KT_ORIGIN[2] + z]
}
/// A point in the dungeon's frame, in the deck's.
pub fn dungeon_to_deck(x: f64, y: f64, z: f64) -> [f64; 3] {
    [x - KT_ORIGIN[0], y - KT_ORIGIN[1], z - KT_ORIGIN[2]]
}

/// A deck's rectangle: across `x0..x1`, along `z0..z1`, its top at `y`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct DeckBox {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub y: f64,
}
const fn deck_box(x0: f64, x1: f64, z0: f64, z1: f64, y: f64) -> DeckBox {
    DeckBox { x0, x1, z0, z1, y }
}
pub const KT_ANCHOR: DeckBox = deck_box(-9.0, 9.0, 0.0, 14.0, 0.0);
/// The bow's outline: `tip` either side of the keel at z 0, `beam` at z `at`.
pub const KT_BOW: (f64, f64, f64) = (4.0, 8.0, 6.0);
pub const KT_WAIST: DeckBox = deck_box(-13.0, 13.0, 14.0, 62.0, 0.0);
pub const KT_GALLERY: DeckBox = deck_box(-6.0, 6.0, 52.0, 110.0, -6.0);
pub const KT_LANDING: DeckBox = deck_box(-9.0, 9.0, 110.0, 128.0, -6.0);
pub const KT_HOLD: DeckBox = deck_box(-12.0, 12.0, 52.0, 132.0, -12.0);
pub const KT_CABIN: DeckBox = deck_box(-7.0, 7.0, 224.0, 236.0, 0.0);
/// The height a deck stands under the one above.
pub const KT_DECK_H: f64 = 6.0;

/// The bow's half-beam at `z`.
pub fn ketch_bow_half(z: f64) -> f64 {
    let (tip, beam, at) = KT_BOW;
    if z <= 0.0 {
        tip
    } else if z <= at {
        tip + ((beam - tip) * z) / at
    } else if z >= KT_ANCHOR.z1 {
        KT_ANCHOR.x1
    } else {
        beam + ((KT_ANCHOR.x1 - beam) * (z - at)) / (KT_ANCHOR.z1 - at)
    }
}

/// A spot on the deck with a facing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Spot {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}
/// A disc on the deck.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Disc {
    pub x: f64,
    pub z: f64,
    pub r: f64,
}
/// A hatch: its opening and its stair from `y0` to `y1`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Hatch {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub y0: f64,
    pub y1: f64,
}

/// Where a crew arrives (y 0, facing +z).
pub const KT_ARRIVE: Spot = Spot { x: 0.0, z: 6.0, yaw: 0.0 };
pub const KT_ANCHOR_LIFT: Disc = Disc { x: 0.0, z: 2.2, r: 1.8 };
pub const KT_HATCH: Hatch = Hatch { x0: -2.0, x1: 2.0, z0: 52.0, z1: 60.0, y0: 0.0, y1: -6.0 };
pub const KT_HOLD_HATCH: Hatch = Hatch { x0: -2.0, x1: 2.0, z0: 116.0, z1: 124.0, y0: -6.0, y1: -12.0 };
/// The waist's aft bulkhead: `(z, h)`.
pub const KT_QUARTER_WALL: (f64, f64) = (62.0, 8.0);

/// The mast-lift: its shaft, its cage and its round trip.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Lift {
    pub x: f64,
    pub z: f64,
    pub half: f64,
    pub r: f64,
    pub y0: f64,
    pub y1: f64,
    pub rise: f64,
    pub wait: f64,
}
pub const KT_LIFT: Lift = Lift { x: 9.0, z: 58.0, half: 3.0, r: 2.2, y0: -12.0, y1: 16.0, rise: 9.0, wait: 7.0 };
/// The cage's cycle (s).
pub const KT_LIFT_CYCLE: f64 = 2.0 * (KT_LIFT.rise + KT_LIFT.wait);
pub const KT_MAIN_MAST: Disc = Disc { x: KT_LIFT.x, z: KT_LIFT.z - 6.0, r: 0.85 };

/// The cage's top's height at shared second `t`; at its foot when the engine is unfed (`on` false).
pub fn lift_y_at(t: f64, on: bool) -> f64 {
    if !on || !t.is_finite() {
        return KT_LIFT.y0;
    }
    let (r, w, h) = (KT_LIFT.rise, KT_LIFT.wait, KT_LIFT.y1 - KT_LIFT.y0);
    let u = ((t % KT_LIFT_CYCLE) + KT_LIFT_CYCLE) % KT_LIFT_CYCLE;
    let ease = |k: f64| k * k * (3.0 - 2.0 * k);
    if u < w {
        KT_LIFT.y0
    } else if u < w + r {
        KT_LIFT.y0 + h * ease((u - w) / r)
    } else if u < 2.0 * w + r {
        KT_LIFT.y1
    } else {
        KT_LIFT.y1 - h * ease((u - 2.0 * w - r) / r)
    }
}

/// The main top: `(x, z, r, y)`.
pub const KT_MAIN_TOP: (f64, f64, f64, f64) = (KT_LIFT.x, KT_LIFT.z, 6.5, KT_LIFT.y1);
/// The yard from the main top out to the Sailwalk.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Yard {
    pub x0: f64,
    pub x1: f64,
    pub z: f64,
    #[serde(rename = "halfW")]
    pub half_w: f64,
    pub y: f64,
}
pub const KT_YARD: Yard = Yard { x0: KT_LIFT.x + 6.2, x1: 21.4, z: KT_LIFT.z, half_w: 1.1, y: KT_LIFT.y1 };
/// The bosun's line's post.
pub const KT_LINE: Disc = Disc { x: KT_LIFT.x, z: KT_LIFT.z + 4.8, r: 1.4 };

/// The Hour's step tops `(w, d)` and its riser.
pub const KT_STEP_DRIFT: (f64, f64) = (3.0, 2.4);
pub const KT_STEP_BEAT: (f64, f64) = (3.0, 2.6);
pub const KT_STEP_CRUMBLE: (f64, f64) = (2.6, 2.6);
pub const KT_STEP_RISER: f64 = 2.3;
const BEAT_HALF: f64 = 1.8;

/// The Sailwalk's line along x, its first top (`x, y, z, r`), its tops' radius and the last step's run to the end.
pub const KT_COURSE_X: f64 = 24.0;
pub const KT_COURSE_START: (f64, f64, f64, f64) = (24.0, KT_LIFT.y1, KT_LIFT.z, 3.0);
pub const KT_COURSE_CHECK_R: f64 = 3.0;
pub const KT_COURSE_TO_END: f64 = 2.4;

/// One step of the course (`src/net/eliteGates/egSpanLaw.js courseOf`'s).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    pub i: f64,
    pub kind: &'static str,
    pub span: f64,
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
/// A checkpoint top.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Checkpoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
}
/// The course laid: its steps, its three tops and its end (z) at the bridge's deck.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Course {
    pub steps: Vec<Step>,
    pub checkpoints: Vec<Checkpoint>,
    pub end: f64,
}

/// A piece of the spec: kind, gap, size, rise, and drift's amp, period, phase or a beat's offset.
struct Piece {
    kind: &'static str,
    gap: f64,
    size: (f64, f64),
    rise: f64,
    amp: f64,
    period: f64,
    phase: f64,
    beat: f64,
}

fn course_spec() -> Vec<(Vec<Piece>, Option<f64>, bool)> {
    let plain = |kind, gap, size| Piece { kind, gap, size, rise: 0.0, amp: 0.0, period: 0.0, phase: 0.0, beat: 0.0 };
    let amps = [1.2, 1.6, 1.0, 1.8, 1.4, 2.0];
    let periods = [4.0, 5.0, 6.0, 4.5, 7.0, 5.5];
    let drift = [2.6, 2.8, 2.4, 3.0, 2.6, 2.8]
        .iter()
        .enumerate()
        .map(|(k, &gap)| Piece {
            amp: amps[k],
            period: periods[k],
            phase: k as f64 * 0.9,
            ..plain("drift", gap, KT_STEP_DRIFT)
        })
        .collect();
    let mut b = 0.0;
    let beats = [("beat", 2.6), ("beat", 2.8), ("riser", 0.0), ("beat", 2.6), ("beat", 2.8), ("beat", 2.6)]
        .iter()
        .map(|&(kind, gap)| {
            if kind == "riser" {
                Piece { rise: KT_STEP_RISER, ..plain(kind, gap, KT_STEP_BEAT) }
            } else {
                let beat = (b % 2.0) * BEAT_HALF;
                b += 1.0;
                Piece { beat, ..plain(kind, gap, KT_STEP_BEAT) }
            }
        })
        .collect();
    let crumble = [2.6, 2.4, 2.8, 2.6, 2.8, 2.6, 2.8].iter().map(|&g| plain("crumble", g, KT_STEP_CRUMBLE)).collect();
    vec![(drift, Some(2.6), false), (beats, Some(2.6), false), (crumble, None, true)]
}

/// The course laid (`KT_COURSE`), `courseOf` over the Ketch's spec.
pub static KT_COURSE: LazyLock<Course> = LazyLock::new(|| {
    let (sx, sy, sz, sr) = KT_COURSE_START;
    let mut steps = Vec::new();
    let mut checkpoints = vec![Checkpoint { x: sx, y: sy, z: sz, r: sr }];
    let (mut edge, mut y) = (sz + sr, sy);
    for (span, (pieces, check, descend)) in course_spec().into_iter().enumerate() {
        let drop = if descend { y / pieces.len() as f64 } else { 0.0 };
        for p in pieces {
            if p.rise != 0.0 {
                y += p.rise;
            }
            if descend {
                y = (y - drop).max(0.0);
            }
            let z = edge + p.gap + p.size.1 / 2.0;
            steps.push(Step {
                i: steps.len() as f64,
                kind: p.kind,
                span: span as f64,
                x: KT_COURSE_X,
                y,
                z,
                w: p.size.0,
                d: p.size.1,
                amp: p.amp,
                period: p.period,
                phase: p.phase,
                beat: p.beat,
            });
            edge = z + p.size.1 / 2.0;
        }
        if let Some(c) = check {
            let z = edge + c + KT_COURSE_CHECK_R;
            checkpoints.push(Checkpoint { x: KT_COURSE_X, y, z, r: KT_COURSE_CHECK_R });
            edge = z + KT_COURSE_CHECK_R;
        }
    }
    Course { steps, checkpoints, end: edge + KT_COURSE_TO_END }
});

/// The stern's round deck: centre, radius, the core that never falls, and its height.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Bridge {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub core: f64,
    pub y: f64,
}
pub const KT_BRIDGE: Bridge = Bridge { x: 0.0, z: 200.0, r: 24.0, core: 15.0, y: 0.0 };

/// The gangway from the course's end to the bridge's rim.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Gangway {
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub w: f64,
    pub y: f64,
}
pub static KT_GANGWAY: LazyLock<Gangway> = LazyLock::new(|| {
    let (ax, az) = (KT_COURSE_X, KT_COURSE.end);
    let (dx, dz) = (KT_BRIDGE.x - ax, KT_BRIDGE.z - az);
    let d = hypot(dx, dz);
    let k = d - KT_BRIDGE.r + 1.2;
    Gangway { ax, az: az - 1.2, bx: ax + (dx / d) * k, bz: az + (dz / d) * k, w: 3.0, y: 0.0 }
});
/// How far along the gangway the bosun's line sets its rider down.
pub const KT_LINE_LAND_M: f64 = 2.5;
pub static KT_LINE_LAND: LazyLock<Spot> = LazyLock::new(|| {
    let g = *KT_GANGWAY;
    let (dx, dz) = (g.bx - g.ax, g.bz - g.az);
    let d = hypot(dx, dz);
    Spot { x: g.ax + (dx / d) * KT_LINE_LAND_M, z: g.az + (dz / d) * KT_LINE_LAND_M, yaw: atan2(dx, dz) }
});
pub const KT_HELM: Spot = Spot { x: 0.0, z: 214.0, yaw: PI };
pub const KT_HELM_PEDESTAL_R: f64 = 0.7;
pub const KT_WARDEN_HOME: Spot = Spot { x: KT_HELM.x, z: KT_HELM.z - 2.8, yaw: KT_HELM.yaw };
/// The console: its box `(x0, x1, z0, z1)` and height.
pub const KT_CONSOLE: (f64, f64, f64, f64, f64) = (-2.0, 2.0, 217.0, 219.5, 1.6);
/// The four resonators on the outer ring's quarters.
pub static KT_RESONATORS: LazyLock<[[f64; 2]; 4]> = LazyLock::new(|| {
    [0, 1, 2, 3].map(|k| {
        let a = PI / 8.0 + (f64::from(k) * PI) / 2.0;
        [KT_BRIDGE.x + sin(a) * 19.0, KT_BRIDGE.z + cos(a) * 19.0]
    })
});
pub const KT_BRIDGE_CRADLES: [[f64; 2]; 2] = [[-4.0, 189.0], [4.0, 189.0]];
pub const KT_FORK_RING: [f64; 2] = [6.0, 13.0];
pub const KT_SECTIONS: f64 = 8.0;

/// The outer ring's section a point stands on (0..7), or -1 off the ring.
pub fn section_at(x: f64, z: f64) -> f64 {
    let (dx, dz) = (x - KT_BRIDGE.x, z - KT_BRIDGE.z);
    let d = hypot(dx, dz);
    if !d.is_nan() && !(KT_BRIDGE.core..=KT_BRIDGE.r + 0.5).contains(&d) {
        return -1.0;
    }
    let a = atan2(-dx, -dz) + PI;
    (a / (PI / 4.0)).floor() % KT_SECTIONS
}

pub const KT_GUN_ZS: [f64; 5] = [64.0, 72.0, 80.0, 88.0, 96.0];
pub const KT_GUN_DEPTH: f64 = 1.1;
/// The cabin's door: `(x0, x1, z)`.
pub const KT_CABIN_DOOR: (f64, f64, f64) = (-1.8, 1.8, 224.0);
pub const KT_RAIL_R: f64 = KT_BRIDGE.r - 0.2;

/// A gap in the bridge's rail: its bearing and half-width (radians).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RailGap {
    pub at: f64,
    pub half: f64,
}
pub static KT_RAIL_GAPS: LazyLock<[RailGap; 2]> = LazyLock::new(|| {
    let (b, g) = (KT_BRIDGE, *KT_GANGWAY);
    let half = |w: f64| (w / KT_RAIL_R).min(1.0).asin();
    let way = atan2(g.bx - b.x, g.bz - b.z);
    let door = atan2((KT_CABIN_DOOR.0 + KT_CABIN_DOOR.1) / 2.0 - b.x, KT_CABIN_DOOR.2 - b.z);
    [
        RailGap { at: way, half: half(g.w / 2.0 + 0.3) },
        RailGap { at: door, half: half((KT_CABIN_DOOR.1 - KT_CABIN_DOOR.0) / 2.0 + 0.3) },
    ]
});

/// `src/world/mat4.js wrapAngle`: into (-PI, PI].
pub fn wrap_angle(a: f64) -> f64 {
    let mut r = a % (2.0 * PI);
    if r > PI {
        r -= 2.0 * PI;
    }
    if r <= -PI {
        r += 2.0 * PI;
    }
    r
}

/// The runs of a section's rail from bearing `a0` to `a1`: the arc less the gaps, each gap at its bearing nearest the
/// arc's middle.
pub fn rail_runs(a0: f64, a1: f64, gaps: &[RailGap]) -> Vec<[f64; 2]> {
    let mid = (a0 + a1) / 2.0;
    let mut cut: Vec<[f64; 2]> = Vec::new();
    for g in gaps {
        let c = mid + wrap_angle(g.at - mid);
        let (lo, hi) = (c - g.half, c + g.half);
        if hi > a0 && lo < a1 {
            cut.push([a0.max(lo), a1.min(hi)]);
        }
    }
    dfo_js::sort_by(&mut cut, |p, q| p[0] - q[0]);
    let (mut out, mut at) = (Vec::new(), a0);
    for [lo, hi] in cut {
        if lo > at + 1e-6 {
            out.push([at, lo]);
        }
        at = at.max(hi);
    }
    if a1 > at + 1e-6 {
        out.push([at, a1]);
    }
    out
}

pub const KT_VAULT: (f64, f64) = (3.0, 231.0);
pub const KT_STERN_LIFT: Disc = Disc { x: -3.5, z: 230.5, r: 1.6 };

/// The Watch's spots: where spheres drop, sentries post, the Watch-Captain comes up.
pub const KT_WATCH_SPHERES: [[f64; 2]; 12] = [
    [-11.0, 20.0],
    [11.0, 20.0],
    [-11.0, 30.0],
    [11.0, 30.0],
    [-11.0, 40.0],
    [11.0, 40.0],
    [-11.0, 50.0],
    [11.0, 50.0],
    [-6.0, 56.0],
    [2.5, 56.0],
    [0.0, 30.0],
    [0.0, 42.0],
];
pub const KT_WATCH_SENTRIES: [[f64; 2]; 6] =
    [[-10.0, 58.0], [10.0, 50.0], [-4.0, 58.0], [3.0, 58.0], [-7.0, 52.0], [4.0, 52.0]];
pub const KT_WATCH_CAPTAIN: [f64; 2] = [0.0, 54.0];
/// The waist's capstans `(x, z, r, h)` and hatch covers `(x, z, w, d, h)`.
pub const KT_WAIST_CAPSTANS: [(f64, f64, f64, f64); 2] = [(-5.5, 38.0, 1.2, 1.3), (5.5, 38.0, 1.2, 1.3)];
pub const KT_WAIST_COVERS: [(f64, f64, f64, f64, f64); 3] =
    [(-8.0, 26.0, 3.0, 2.2, 1.0), (8.0, 26.0, 3.0, 2.2, 1.0), (0.0, 46.0, 3.4, 2.4, 1.0)];
pub const KT_WARDEN_POSTS: [[f64; 2]; 2] = [[-4.0, 118.0], [4.0, 118.0]];
pub const KT_WARDEN_WAKE_Z: f64 = 98.0;
/// The engine's drum: `(x, z, r, h)`.
pub const KT_ENGINE: (f64, f64, f64, f64) = (0.0, 64.0, 3.0, 5.0);
pub const KT_SOCKET_R: f64 = 4.6;
/// The engine's seven sockets on a ring about it.
pub static KT_SOCKETS: LazyLock<[[f64; 2]; 7]> = LazyLock::new(|| {
    [-120.0, -80.0, -40.0, 0.0, 40.0, 80.0, 120.0].map(|deg: f64| {
        let a = (deg * PI) / 180.0;
        [KT_ENGINE.0 + sin(a) * KT_SOCKET_R, KT_ENGINE.1 + cos(a) * KT_SOCKET_R]
    })
});
pub const KT_CRADLES: [[f64; 2]; 6] =
    [[-7.0, 112.0], [7.0, 112.0], [-7.0, 119.0], [7.0, 119.0], [-7.0, 126.0], [7.0, 126.0]];
pub const KT_VENTS: [[f64; 2]; 4] = [[-11.5, 76.0], [11.5, 76.0], [-11.5, 100.0], [11.5, 100.0]];
/// The reach a hand takes, sets or picks up a cell at.
pub const KT_REACH: f64 = 2.6;
/// How many cells the engine eats for a crew of `n`.
pub fn engine_needs(n: f64) -> f64 {
    7f64.min(5.0 + (super::kit::int32(n).clamp(1.0, 8.0) / 2.0).ceil())
}

/// A hazard's numbers: wind-up and span (ms), its share and base, its element and name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HazardKind {
    pub cycle: f64,
    pub wu: f64,
    pub sp: f64,
    pub p: f64,
    pub b: f64,
    pub el: Option<&'static str>,
    pub nm: &'static str,
}
/// The Gallery's hammers: six rows of three lanes, each a disc `r`.
pub const KT_HAMMER_ROWS: [f64; 6] = [68.0, 74.0, 80.0, 86.0, 92.0, 98.0];
pub const KT_HAMMER_LANES: [f64; 3] = [-4.0, 0.0, 4.0];
pub const KT_HAMMER_R: f64 = 1.9;
pub const KT_HAMMER: HazardKind =
    HazardKind { cycle: 3.0, wu: 1000.0, sp: 450.0, p: 0.22, b: 8.0, el: None, nm: "Gallery Hammer" };
/// Hammer (row `ri`, lane `li`)'s phase in its cycle (s).
pub fn hammer_phase(ri: f64, li: f64) -> f64 {
    (ri * 0.5 + li * 1.0) % KT_HAMMER.cycle
}
/// The steam lanes across the corridor, `w` wide.
pub const KT_STEAM_Z: [f64; 2] = [103.0, 107.0];
pub const KT_STEAM_W: f64 = 2.4;
pub const KT_STEAM: HazardKind =
    HazardKind { cycle: 4.0, wu: 900.0, sp: 1200.0, p: 0.14, b: 6.0, el: Some("fire"), nm: "Steam" };
/// The arc-coils in the hold, `w` wide between posts `post` either side.
pub const KT_ARCS_Z: [f64; 3] = [84.0, 95.0, 106.0];
pub const KT_ARCS_W: f64 = 1.8;
pub const KT_ARCS_POST: f64 = 11.6;
pub const KT_ARCS: HazardKind =
    HazardKind { cycle: 5.0, wu: 800.0, sp: 1400.0, p: 0.12, b: 6.0, el: Some("shock"), nm: "Arc-Coil" };

/// One hazard landing: `k` its kind, `i` its number on the ship, `s` its stamps, `at` (ms) and its numbers.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hazard {
    pub k: &'static str,
    pub i: f64,
    pub s: Vec<Value>,
    pub at: f64,
    pub wu: f64,
    pub p: f64,
    pub b: f64,
    pub el: Option<&'static str>,
    pub nm: &'static str,
    pub sp: f64,
    pub y: f64,
}

fn r2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}
/// `src/net/eliteGates/egShape.js shDisc`.
pub fn sh_disc(x: f64, z: f64, r: f64) -> Value {
    json!(["d", r2(x), r2(z), r2(r)])
}
/// `src/net/eliteGates/egShape.js shLane`.
pub fn sh_lane(ax: f64, az: f64, bx: f64, bz: f64, w: f64) -> Value {
    json!(["l", r2(ax), r2(az), r2(bx), r2(bz), r2(w)])
}

/// The gallery's and the hold's hazard landings in `(t0, t1]` (shared seconds), by time then number. A span that
/// is not finite answers none (the JS would loop for ever).
pub fn hazards_between(t0: f64, t1: f64, gallery: bool, hold: bool) -> Vec<Hazard> {
    let mut out = Vec::new();
    if !(t1 > t0) || !t0.is_finite() || !t1.is_finite() {
        return out;
    }
    let each = |cycle: f64, phase: f64, f: &mut dyn FnMut(f64)| {
        let k0 = ((t0 - phase) / cycle - 1e-9).ceil();
        let k1 = ((t1 - phase) / cycle + 1e-9).floor();
        let mut k = k0;
        while k <= k1 {
            let at = phase + k * cycle;
            if at > t0 && at <= t1 {
                f(at);
            }
            k += 1.0;
        }
    };
    let push = |out: &mut Vec<Hazard>, h: HazardKind, k, i, s, at: f64, y| {
        out.push(Hazard {
            k,
            i,
            s: vec![s],
            at: round(at * 1000.0),
            wu: h.wu,
            p: h.p,
            b: h.b,
            el: h.el,
            nm: h.nm,
            sp: h.sp,
            y,
        })
    };
    if gallery {
        for (ri, &z) in KT_HAMMER_ROWS.iter().enumerate() {
            for (li, &x) in KT_HAMMER_LANES.iter().enumerate() {
                let i = (ri * 3 + li) as f64;
                each(KT_HAMMER.cycle, hammer_phase(ri as f64, li as f64), &mut |at| {
                    push(&mut out, KT_HAMMER, "hammer", i, sh_disc(x, z, KT_HAMMER_R), at, KT_GALLERY.y)
                });
            }
        }
        for (j, &z) in KT_STEAM_Z.iter().enumerate() {
            each(KT_STEAM.cycle, (j as f64 * KT_STEAM.cycle) / 2.0, &mut |at| {
                let s = sh_lane(KT_GALLERY.x0, z, KT_GALLERY.x1, z, KT_STEAM_W);
                push(&mut out, KT_STEAM, "steam", 32.0 + j as f64, s, at, KT_GALLERY.y)
            });
        }
    }
    if hold {
        for (j, &z) in KT_ARCS_Z.iter().enumerate() {
            each(KT_ARCS.cycle, (j as f64 * KT_ARCS.cycle) / 3.0, &mut |at| {
                let s = sh_lane(-KT_ARCS_POST, z, KT_ARCS_POST, z, KT_ARCS_W);
                push(&mut out, KT_ARCS, "arc", 64.0 + j as f64, s, at, KT_HOLD.y)
            });
        }
    }
    dfo_js::sort_by(&mut out, |a, b| {
        let d = a.at - b.at;
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            a.i - b.i
        }
    });
    out
}

fn in_box(b: &DeckBox, x: f64, z: f64) -> bool {
    x >= b.x0 && x <= b.x1 && z >= b.z0 && z <= b.z1
}
fn near(y: f64, at: f64) -> bool {
    (y - at).abs() <= 2.5
}

/// The part of the ship a point (the deck's frame) stands in: 'anchor', 'waist', 'gallery', 'landing', 'hold',
/// 'top', 'sailwalk', 'gangway', 'bridge', 'cabin', 'lift', or None (the open sky).
pub fn deck_zone_at(x: f64, y: f64, z: f64) -> Option<&'static str> {
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return None;
    }
    if (x - KT_LIFT.x).abs() <= KT_LIFT.half
        && (z - KT_LIFT.z).abs() <= KT_LIFT.half
        && y > KT_LIFT.y0 - 1.0
        && y < KT_LIFT.y1 - 1.0
    {
        return Some("lift");
    }
    if near(y, 0.0) {
        if in_box(&KT_ANCHOR, x, z) {
            return Some("anchor");
        }
        if in_box(&KT_WAIST, x, z) {
            return Some("waist");
        }
        if hypot(x - KT_BRIDGE.x, z - KT_BRIDGE.z) <= KT_BRIDGE.r + 0.5 {
            return Some("bridge");
        }
        if in_box(&KT_CABIN, x, z) {
            return Some("cabin");
        }
        if gangway_holds(x, z, 0.5) {
            return Some("gangway");
        }
    }
    if near(y, KT_GALLERY.y) && (in_box(&KT_GALLERY, x, z) || in_box(&KT_LANDING, x, z)) {
        return Some(if in_box(&KT_LANDING, x, z) { "landing" } else { "gallery" });
    }
    if near(y, KT_HOLD.y) && in_box(&KT_HOLD, x, z) {
        return Some("hold");
    }
    let (tx, tz, tr, ty) = KT_MAIN_TOP;
    if near(y, ty)
        && (hypot(x - tx, z - tz) <= tr + 0.5
            || ((KT_YARD.x0 - 0.5..=KT_YARD.x1 + 0.5).contains(&x) && (z - KT_YARD.z).abs() <= KT_YARD.half_w + 0.5))
    {
        return Some("top");
    }
    if (x - KT_COURSE_X).abs() <= 6.0
        && z >= KT_COURSE_START.2 - KT_COURSE_START.3
        && z <= KT_COURSE.end + 1.0
        && y > -4.0
    {
        return Some("sailwalk");
    }
    None
}

/// Does the gangway hold (x, z), `pad` m about?
pub fn gangway_holds(x: f64, z: f64, pad: f64) -> bool {
    let g = *KT_GANGWAY;
    let (dx, dz) = (g.bx - g.ax, g.bz - g.az);
    let l = dx * dx + dz * dz;
    let t = if l > 0.0 { (((x - g.ax) * dx + (z - g.az) * dz) / l).clamp(0.0, 1.0) } else { 0.0 };
    hypot(x - (g.ax + dx * t), z - (g.az + dz * t)) <= g.w / 2.0 + pad
}

/// Does the bridge hold (x, z), `pad` m about?
pub fn on_bridge(x: f64, z: f64, pad: f64) -> bool {
    x.is_finite() && z.is_finite() && hypot(x - KT_BRIDGE.x, z - KT_BRIDGE.z) <= KT_BRIDGE.r + pad
}

/// The floor height of a zone (the deck's y).
pub fn zone_floor_y(zone: &str) -> f64 {
    match zone {
        "gallery" | "landing" => KT_GALLERY.y,
        "hold" => KT_HOLD.y,
        "top" => KT_MAIN_TOP.3,
        _ => 0.0,
    }
}
