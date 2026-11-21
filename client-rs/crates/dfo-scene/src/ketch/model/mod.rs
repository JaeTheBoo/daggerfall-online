//! `src/world/ketch/ketchModel.js`: the sky-ketch made whole. The static ship (`ship`), the parts that move or come
//! and go (`parts`), the anchor-lift lowered and the land below. Every place a body stands is the deck law's
//! (src/net/ketch/ketchDeck.js, the rules thread's): it comes in as a [`Deck`], read from the law's own numbers. The dress
//! (a rail's height, a lamp's place) is this module's.

mod parts;
mod ship;

pub use parts::{build_ketch_anchor_lift, build_ketch_ground, build_ketch_parts, AnchorLift, Leaves, Part, Parts};
pub use ship::{build_ketch_ship, Ship};

use serde::Deserialize;

use super::kit::{deck_to_dungeon, BoxOpts, Kit};
use crate::makers::js::{atan2, hypot, PI};
use crate::makers::js::{cos, sin};
use crate::ships::bench::V3;

// ── the deck law, as input ──────────────────────────────────────────────────────────────────────────────────────

/// A deck's rectangle: across x0..x1, along z0..z1, its top at y.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Rect {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub y: f64,
}
/// A hatch's opening and its stair from y0 at z0 to y1 at z1.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Hatch {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub y0: f64,
    pub y1: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct QuarterWall {
    pub z: f64,
    pub h: f64,
}
/// A point on the deck with a radius (the anchor-lift, the bosun's line's post, the stern lift).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Ring {
    pub x: f64,
    pub z: f64,
    pub r: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Xz {
    pub x: f64,
    pub z: f64,
}
/// The mast-lift: its tower's axis and half side, its cage's radius, the hold's floor to the main top.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Lift {
    pub x: f64,
    pub z: f64,
    pub half: f64,
    pub r: f64,
    pub y0: f64,
    pub y1: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct MainTop {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub y: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Yard {
    pub x0: f64,
    pub x1: f64,
    pub z: f64,
    #[serde(rename = "halfW")]
    pub half_w: f64,
    pub y: f64,
}
/// A floor of the Sailwalk (a checkpoint, the start).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Check {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Course {
    pub checkpoints: Vec<Check>,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct CourseSpec {
    pub x: f64,
    pub start: Check,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Gangway {
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub w: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Bridge {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub core: f64,
    pub y: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Console {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub h: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct CabinDoor {
    pub x0: f64,
    pub x1: f64,
    pub z: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Capstan {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub h: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Cover {
    pub x: f64,
    pub z: f64,
    pub w: f64,
    pub d: f64,
    pub h: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct WaistCover {
    pub capstans: Vec<Capstan>,
    pub covers: Vec<Cover>,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Engine {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub h: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Hammer {
    pub rows: Vec<f64>,
    pub lanes: Vec<f64>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Steam {
    pub z: Vec<f64>,
    pub w: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Arcs {
    pub z: Vec<f64>,
    pub w: f64,
    pub post: f64,
}
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Bow {
    pub tip: f64,
    pub beam: f64,
    pub at: f64,
}
/// A gap in the bridge's rail: its bearing and half-width.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Gap {
    pub at: f64,
    pub half: f64,
}

/// The deck law's numbers the made level reads (src/net/ketch/ketchDeck.js, each under its JS name).
#[derive(Clone, Debug, Deserialize)]
pub struct Deck {
    #[serde(rename = "KT_ANCHOR")]
    pub anchor: Rect,
    #[serde(rename = "KT_WAIST")]
    pub waist: Rect,
    #[serde(rename = "KT_GALLERY")]
    pub gallery: Rect,
    #[serde(rename = "KT_LANDING")]
    pub landing: Rect,
    #[serde(rename = "KT_HOLD")]
    pub hold: Rect,
    #[serde(rename = "KT_HATCH")]
    pub hatch: Hatch,
    #[serde(rename = "KT_HOLD_HATCH")]
    pub hold_hatch: Hatch,
    #[serde(rename = "KT_QUARTER_WALL")]
    pub quarter_wall: QuarterWall,
    #[serde(rename = "KT_ANCHOR_LIFT")]
    pub anchor_lift: Ring,
    #[serde(rename = "KT_LIFT")]
    pub lift: Lift,
    #[serde(rename = "KT_MAIN_TOP")]
    pub main_top: MainTop,
    #[serde(rename = "KT_YARD")]
    pub yard: Yard,
    #[serde(rename = "KT_LINE")]
    pub line: Ring,
    #[serde(rename = "KT_LINE_LAND")]
    pub line_land: Xz,
    #[serde(rename = "KT_RAIL_R")]
    pub rail_r: f64,
    #[serde(rename = "KT_RAIL_GAPS")]
    pub rail_gaps: Vec<Gap>,
    #[serde(rename = "KT_GUN_ZS")]
    pub gun_zs: Vec<f64>,
    #[serde(rename = "KT_GUN_DEPTH")]
    pub gun_depth: f64,
    #[serde(rename = "KT_COURSE")]
    pub course: Course,
    #[serde(rename = "KT_COURSE_SPEC")]
    pub course_spec: CourseSpec,
    #[serde(rename = "KT_GANGWAY")]
    pub gangway: Gangway,
    #[serde(rename = "KT_BRIDGE")]
    pub bridge: Bridge,
    #[serde(rename = "KT_HELM")]
    pub helm: Xz,
    #[serde(rename = "KT_CONSOLE")]
    pub console: Console,
    #[serde(rename = "KT_RESONATORS")]
    pub resonators: Vec<[f64; 2]>,
    #[serde(rename = "KT_BRIDGE_CRADLES")]
    pub bridge_cradles: Vec<[f64; 2]>,
    #[serde(rename = "KT_SECTIONS")]
    pub sections: u32,
    #[serde(rename = "KT_CABIN")]
    pub cabin: Rect,
    #[serde(rename = "KT_CABIN_DOOR")]
    pub cabin_door: CabinDoor,
    #[serde(rename = "KT_VAULT")]
    pub vault: Xz,
    #[serde(rename = "KT_STERN_LIFT")]
    pub stern_lift: Ring,
    #[serde(rename = "KT_WAIST_COVER")]
    pub waist_cover: WaistCover,
    #[serde(rename = "KT_WARDEN_POSTS")]
    pub warden_posts: Vec<[f64; 2]>,
    #[serde(rename = "KT_ENGINE")]
    pub engine: Engine,
    #[serde(rename = "KT_SOCKETS")]
    pub sockets: Vec<[f64; 2]>,
    #[serde(rename = "KT_CRADLES")]
    pub cradles: Vec<[f64; 2]>,
    #[serde(rename = "KT_VENTS")]
    pub vents: Vec<[f64; 2]>,
    #[serde(rename = "KT_HAMMER")]
    pub hammer: Hammer,
    #[serde(rename = "KT_STEAM")]
    pub steam: Steam,
    #[serde(rename = "KT_ARCS")]
    pub arcs: Arcs,
    #[serde(rename = "KT_DECK_H")]
    pub deck_h: f64,
    #[serde(rename = "KT_MAIN_MAST")]
    pub main_mast: Ring,
    #[serde(rename = "KT_BOW")]
    pub bow: Bow,
}

/// src/world/mat4.js wrapAngle: an angle into (-pi, pi].
fn wrap_angle(a: f64) -> f64 {
    let mut r = a % (2.0 * PI);
    if r > PI {
        r -= 2.0 * PI;
    }
    if r <= -PI {
        r += 2.0 * PI;
    }
    r
}

impl Deck {
    /// src/net/ketch/ketchDeck.js sectionAt: the bridge's outer section under (x, z), or None.
    pub fn section_at(&self, x: f64, z: f64) -> Option<u32> {
        let b = &self.bridge;
        let (dx, dz) = (x - b.x, z - b.z);
        let d = hypot(&[dx, dz]);
        if d < b.core || d > b.r + 0.5 {
            return None;
        }
        let a = atan2(-dx, -dz) + PI;
        Some((a / (PI / 4.0)).floor() as u32 % self.sections)
    }

    /// src/net/ketch/ketchDeck.js railRuns: a section's rail from bearing a0 to a1, less the gaps (each at its bearing nearest the
    /// arc's middle).
    pub fn rail_runs(&self, a0: f64, a1: f64) -> Vec<[f64; 2]> {
        let mid = (a0 + a1) / 2.0;
        let mut cut: Vec<[f64; 2]> = Vec::new();
        for g in &self.rail_gaps {
            let c = mid + wrap_angle(g.at - mid);
            let (lo, hi) = (c - g.half, c + g.half);
            if hi > a0 && lo < a1 {
                cut.push([a0.max(lo), a1.min(hi)]);
            }
        }
        dfo_js::sort_by(&mut cut, |p, q| p[0] - q[0]);
        let mut out = Vec::new();
        let mut at = a0;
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
}

// ── the dress's numbers ─────────────────────────────────────────────────────────────────────────────────────────

/// A floor's thickness (its underside is the ceiling of the room below).
pub const KT_FLOOR_T: f64 = 0.3;
/// The bulwarks' height and thickness.
pub const KT_BULWARK_H: f64 = 1.4;
pub const KT_BULWARK_T: f64 = 0.35;
/// The rigging nets' top over a deck, and the lid over the netted decks (the collider's alone).
pub const KT_NET_TOP: f64 = 7.0;
pub const KT_LID_Y: f64 = KT_NET_TOP;
/// A rail's height, and the nets over the high decks (m above their deck).
pub const KT_RAIL_H: f64 = 1.1;
pub const KT_HIGH_NET: f64 = 3.4;
/// The hull's outline's keel, bilge, fin and rub-rail (deck y).
pub const KT_HULL_BILGE: f64 = -14.0;
pub const KT_HULL_KEEL: f64 = -20.0;
pub const KT_HULL_FIN: f64 = -25.0;
pub const KT_HULL_RUB: f64 = -2.0;
/// The lift's cage: its floor's half side, its walls' height, its roof's peak over them.
pub const KT_CAGE_HALF: f64 = 2.6;
pub const KT_CAGE_H: f64 = 2.8;
pub const KT_CAGE_PEAK: f64 = 4.4;
/// The cage's floor stands this far over its own zero.
pub const KT_CAGE_LIFT_M: f64 = 0.02;
/// The shaft's wall thickness; its door's height (the door is 2 m either side of the lift's z).
pub const KT_SHAFT_T: f64 = 0.3;
pub const KT_SHAFT_DOOR_H: f64 = 3.2;
/// How far aft of its mast each mast's fan of vanes and its spar stand.
pub const KT_VANE_DZ: f64 = 1.2;
/// The ground under the keel (deck y), its tile, how far it runs.
pub const KT_GROUND_Y: f64 = -260.0;
pub const KT_GROUND_TILE: f64 = 420.0;
pub const KT_GROUND_HALF: f64 = 3200.0;
/// The ketch's station over the fields: the deck's origin from the city's centre, metres east and north.
pub const KT_STATION: [f64; 2] = [700.0, -140.0];
/// The city below: its walls' reach, its towers and houses, its seed.
pub const KT_CITY_R: f64 = 400.0;
pub const KT_CITY_TOWERS: u32 = 24;
pub const KT_CITY_HOUSES: u32 = 340;
pub const KT_CITY_SEED: u32 = 0x6b1c;
/// The lamps: colours (below decks warmer), reach, glass's half side.
pub const KT_LAMP_COLOR: [f64; 3] = [1.0, 0.8, 0.5];
pub const KT_LAMP_BELOW: [f64; 3] = [1.0, 0.7, 0.4];
pub const KT_LAMP_RANGE: f64 = 11.0;
pub const KT_LAMP_RANGE_BELOW: f64 = 9.0;
pub const KT_LAMP_GLASS: f64 = 0.16;
/// The lamps that hang (KT_HUNG_LAMPS).
const HL_ROW_DZ: f64 = 1.8;
const HL_WAY_ON_Z: f64 = 62.5;
const HL_CRADLE_X: f64 = 7.0;
const HL_MIDDLE_Z: [f64; 3] = [112.0, 126.0, 100.0];
const HL_ENGINE: f64 = 4.5;
const HL_LANDING_X: f64 = 5.0;
const HL_LANDING_Z: [f64; 2] = [114.0, 124.0];
const HL_DROP: f64 = 1.7;
const HL_HOLD_DROP: f64 = 0.8;
/// The anchor-lift's crown over its own floor, and its chain let out to the fields.
pub const KT_LIFT_CROWN: f64 = 3.0;
pub const KT_SKY_CHAIN: f64 = -KT_GROUND_Y - KT_LIFT_CROWN;
/// The lodestone's stone over its foot, its half-height, its turn (radians a second).
pub const KT_LODESTONE_LIFT: f64 = 1.1;
pub const KT_LODESTONE_R: f64 = 0.4;
pub const KT_LODESTONE_SPIN: f64 = 0.35;

/// KT_HOUSE: the engine house aft of the quarter wall (its walls' inset, its z span, its eaves and ridge).
#[derive(Clone, Copy, Debug)]
pub struct House {
    pub x: f64,
    pub z0: f64,
    pub z1: f64,
    pub eave: f64,
    pub ridge: f64,
}
/// A mast: its foot, its head, its radius and its vanes (lo, hi, reach).
#[derive(Clone, Copy, Debug)]
pub struct Mast {
    pub x: f64,
    pub z: f64,
    pub y0: f64,
    pub y1: f64,
    pub r: f64,
    pub vanes: [f64; 3],
}
/// The jackstay over the Sailwalk's line: its x, its fore and aft ends ([y, z]).
#[derive(Clone, Copy, Debug)]
pub struct Jackstay {
    pub x: f64,
    pub fore: [f64; 2],
    pub aft: [f64; 2],
}

impl Deck {
    pub fn house(&self) -> House {
        House { x: 11.0, z0: self.quarter_wall.z + 0.6, z1: 170.0, eave: 8.0, ridge: 12.5 }
    }
    /// KT_MASTS: the main beside the lift's tower, the mizzen aft on the engine house.
    pub fn masts(&self) -> [Mast; 2] {
        let m = &self.main_mast;
        [
            Mast { x: m.x, z: m.z, y0: 0.0, y1: 52.0, r: m.r, vanes: [24.0, 48.0, 26.0] },
            Mast {
                x: 0.0,
                z: 140.0,
                y0: self.house().ridge,
                y1: 42.0,
                r: 0.65,
                vanes: [22.0, 38.0, self.course_spec.start.x],
            },
        ]
    }
    pub fn jackstay(&self) -> Jackstay {
        let [a, b] = self.masts();
        Jackstay {
            x: self.course_spec.start.x,
            fore: [(a.vanes[0] + a.vanes[1]) / 2.0, a.z + KT_VANE_DZ],
            aft: [(b.vanes[0] + b.vanes[1]) / 2.0, b.z + KT_VANE_DZ],
        }
    }
    /// jackstayY: the jackstay's height over a z between its ends.
    pub fn jackstay_y(&self, z: f64) -> f64 {
        let j = self.jackstay();
        let (a, b) = (j.fore, j.aft);
        a[0] + ((b[0] - a[0]) * (z - a[1])) / (b[1] - a[1])
    }
    /// KT_LODESTONE's foot on the console (deck metres).
    pub fn lodestone_foot(&self) -> V3 {
        let c = &self.console;
        [(c.x0 + c.x1) / 2.0, self.bridge.y + c.h, (c.z0 + c.z1) / 2.0]
    }
    /// The city's centre in deck metres.
    pub fn city_centre(&self) -> [f64; 2] {
        [-KT_STATION[0], -KT_STATION[1]]
    }

    /// hullRunSolid: is a run of the hull's outline solid below her deck (every run but the one the anchor-lift's
    /// cage rises past).
    pub fn hull_run_solid(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        let l = &self.anchor_lift;
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let den = dx * dx + dz * dz;
        let den = if den == 0.0 { 1.0 } else { den };
        let t = (((l.x - a[0]) * dx + (l.z - a[1]) * dz) / den).clamp(0.0, 1.0);
        hypot(&[a[0] + dx * t - l.x, a[1] + dz * t - l.z]) > l.r + 1.0
    }

    /// ketchHullOutline: the hull's outline (deck [x, z], anticlockwise from above), `steps` an arc.
    pub fn hull_outline(&self, steps: u32) -> Vec<[f64; 2]> {
        let (an, w, b, cb) = (&self.anchor, &self.waist, &self.bridge, &self.cabin);
        let mut out = vec![[-4.0, 0.0], [4.0, 0.0], [8.0, 6.0], [an.x1, an.z1], [w.x1, w.z0]];
        let join_a = atan2(w.x1, -(b.r * b.r - w.x1 * w.x1).sqrt());
        let cabin_a = atan2(cb.x1, (b.r * b.r - cb.x1 * cb.x1).sqrt());
        let arc = |out: &mut Vec<[f64; 2]>, a0: f64, a1: f64| {
            for k in 0..=steps {
                let a = a0 + ((a1 - a0) * k as f64) / steps as f64;
                out.push([b.x + sin(a) * b.r, b.z + cos(a) * b.r]);
            }
        };
        arc(&mut out, join_a, cabin_a);
        out.extend([[cb.x1, cb.z1], [cb.x0, cb.z1]]);
        arc(&mut out, -cabin_a, -join_a);
        out.extend([[w.x0, w.z0], [an.x0, an.z1], [-8.0, 6.0]]);
        out
    }

    /// ketchAftDeck: the deck from the engine house's aft wall to the bridge's disc, a fan's hub first.
    pub fn aft_deck(&self, n: u32) -> Vec<[f64; 2]> {
        let (b, x, z0) = (&self.bridge, self.waist.x1, self.house().z1);
        let a = libm::asin(x / b.r);
        let mut pts = vec![[0.0, z0], [x, z0]];
        for k in 0..=n {
            let t = PI - a + (2.0 * a * k as f64) / n as f64;
            pts.push([b.x + sin(t) * b.r, b.z + cos(t) * b.r]);
        }
        pts.push([-x, z0]);
        pts
    }

    /// ketchLampSpots: the lamps' places on her open decks, below decks and in the cabin.
    pub fn lamp_spots(&self) -> LampSpots {
        let (w, qw, mt, cs, b, cb, e) = (
            &self.waist,
            &self.quarter_wall,
            &self.main_top,
            &self.course_spec,
            &self.bridge,
            &self.cabin,
            &self.engine,
        );
        let mut up = Vec::new();
        let mut below = Vec::new();
        for z in [20.0, 32.0, 44.0, 56.0] {
            for x in [w.x0 + KT_BULWARK_T + 0.2, w.x1 - KT_BULWARK_T - 0.2] {
                up.push(Spot { p: [x, 2.3, z], ceil: None });
            }
        }
        for p in [[-3.2, 3.6, qw.z - 0.4], [3.2, 3.6, qw.z - 0.4], [-6.0, 2.3, 8.0], [6.0, 2.3, 8.0]] {
            up.push(Spot { p, ceil: None });
        }
        let g_ceil = -KT_FLOOR_T;
        let h_ceil = self.gallery.y - KT_FLOOR_T;
        let hang = |p: V3, c: f64| Spot { p, ceil: Some(c) };
        for z in std::iter::once(HL_WAY_ON_Z).chain(self.hammer.rows.iter().map(|r| r + HL_ROW_DZ)) {
            below.push(hang([0.0, g_ceil - HL_DROP, z], g_ceil));
        }
        for z in HL_LANDING_Z {
            for sx in [-1.0, 1.0] {
                below.push(hang([sx * HL_LANDING_X, g_ceil - HL_HOLD_DROP, z], g_ceil));
            }
        }
        for &[x, z] in &self.cradles {
            below.push(hang([sign(x) * HL_CRADLE_X, h_ceil - HL_HOLD_DROP, z], h_ceil));
        }
        for z in HL_MIDDLE_Z {
            below.push(hang([0.0, h_ceil - HL_HOLD_DROP, z], h_ceil));
        }
        for sx in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                below.push(hang([e.x + sx * HL_ENGINE, h_ceil - HL_HOLD_DROP, e.z + sz * HL_ENGINE], h_ceil));
            }
        }
        up.push(Spot { p: [mt.x - 4.2, mt.y + 2.4, mt.z - 4.2], ceil: None });
        up.push(Spot { p: [mt.x + 4.2, mt.y + 2.4, mt.z + 4.2], ceil: None });
        up.push(Spot { p: [cs.start.x, cs.start.y + 2.4, cs.start.z + 2.4], ceil: None });
        for k in 0..8 {
            let a = (k as f64 + 0.5) * (PI / 4.0);
            up.push(Spot { p: [b.x + sin(a) * (b.core - 0.6), 2.6, b.z + cos(a) * (b.core - 0.6)], ceil: None });
        }
        let cabin =
            vec![Spot { p: [-4.0, 3.6, cb.z0 + 3.0], ceil: None }, Spot { p: [4.0, 3.6, cb.z1 - 3.0], ceil: None }];
        LampSpots { up, below, cabin }
    }

    /// ketchLights: the lamps as the light list takes them, in the dungeon's frame at each lamp's glass.
    pub fn lights(&self) -> Vec<Light> {
        let s = self.lamp_spots();
        let l = |sp: &Spot, color, range, zone| Light { p: deck_to_dungeon(sp.p), range, color, zone };
        let mut out: Vec<Light> = s.up.iter().map(|p| l(p, KT_LAMP_COLOR, KT_LAMP_RANGE, "deck")).collect();
        out.extend(s.below.iter().map(|p| l(p, KT_LAMP_BELOW, KT_LAMP_RANGE_BELOW, "below")));
        out.extend(s.cabin.iter().map(|p| l(p, KT_LAMP_BELOW, KT_LAMP_RANGE_BELOW, "cabin")));
        out
    }

    /// ketchCheckpointChains: a checkpoint's three chains ([foot, head]) up to the jackstay over it.
    pub fn checkpoint_chains(&self, c: &Check) -> Vec<[V3; 2]> {
        let head = [self.jackstay().x, self.jackstay_y(c.z), c.z];
        (0..3)
            .map(|k| {
                let a = (k as f64 / 3.0) * PI * 2.0 + PI / 2.0;
                [[c.x + sin(a) * (c.r - 0.3), c.y + 0.1, c.z + cos(a) * (c.r - 0.3)], head]
            })
            .collect()
    }

    /// ketchGangwaySill: the gangway's sill, its corners ([x, z]).
    pub fn gangway_sill(&self) -> Vec<[f64; 2]> {
        let w = &self.gangway;
        let l = hypot(&[w.bx - w.ax, w.bz - w.az]);
        let (ux, uz) = ((w.bx - w.ax) / l, (w.bz - w.az) / l);
        let h = w.w / 2.0 + 0.1;
        let at = |s: f64, u: f64| [w.ax - uz * s * h + ux * u, w.az + ux * s * h + uz * u];
        vec![at(1.0, -0.3), at(1.0, 0.1), at(-1.0, 0.1), at(-1.0, -0.3)]
    }

    /// bosunLineAt: the bosun's line's path at `t` (0 its post, 1 the gangway's head), a deck point.
    pub fn bosun_line_at(&self, t: f64) -> V3 {
        let a = [self.line.x, self.main_top.y + 3.1, self.line.z];
        let b = [self.line_land.x, 3.0, self.line_land.z];
        let k = t.clamp(0.0, 1.0);
        [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k - 6.0 * sin(PI * k), a[2] + (b[2] - a[2]) * k]
    }
}

/// `Math.sign` for the signs the deck's numbers take.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// A lamp's glass (deck [x, y, z]) and, for one that hangs, its ceiling's y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub p: V3,
    pub ceil: Option<f64>,
}
/// The lamps' places by the room they light.
#[derive(Clone, Debug)]
pub struct LampSpots {
    pub up: Vec<Spot>,
    pub below: Vec<Spot>,
    pub cabin: Vec<Spot>,
}
/// A lamp's light: the dungeon's frame, its reach and colour, the zone it lights ('deck', 'below' or 'cabin').
#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub p: V3,
    pub range: f64,
    pub color: [f64; 3],
    pub zone: &'static str,
}

/// lamp: its glass box under its cap, on its bracket's post, or (one that hangs) on its rod up to the ceiling.
fn lamp(k: &mut Kit, s: &Spot) {
    use super::art::rec as r;
    let (g, p) = (KT_LAMP_GLASS, s.p);
    let none = BoxOpts::default();
    k.cuboid(Some(r::LAMP), p[0] - g, p[0] + g, p[1] - g, p[1] + g, p[2] - g, p[2] + g, none);
    let (g3, y) = (g * 1.3, p[1] + g);
    k.cuboid(Some(r::BRASS), p[0] - g3, p[0] + g3, y, y + 0.06, p[2] - g3, p[2] + g3, none);
    match s.ceil {
        Some(c) => {
            let o = BoxOpts { skip: &["top"], ..none };
            k.cuboid(Some(r::BRASS), p[0] - 0.03, p[0] + 0.03, p[1] + g + 0.06, c, p[2] - 0.03, p[2] + 0.03, o)
        }
        None => {
            let o = BoxOpts { skip: &["bottom"], ..none };
            k.cuboid(Some(r::BRASS), p[0] - 0.03, p[0] + 0.03, p[1] - g - 0.5, p[1] - g, p[2] - 0.03, p[2] + 0.03, o)
        }
    }
}
