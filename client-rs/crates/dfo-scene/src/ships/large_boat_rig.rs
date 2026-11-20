//! Port of src/world/ships/largeBoatRig.js: the large boat's rig parts that stand still in their node's frame - her
//! seven sail plans' numbers, her stays and the bobstay, the topmast over her masthead, each gaff's spars, each square
//! sail's yard, and plan 4's gaff topsail's poses. The canvas, the running rope and the plans as Come Sail Away's nodes
//! (buildLargeBoatRig, on the galleon's skinned rigBench) are not here; nor the lateen's spars (galleonRig.js
//! lateenSparsGeometry, not yet ported).

use super::bench::{add, len, lerp3, norm, prism, rope, scl, sub, Geometry, MeshBench, PrismOpts, V3};
use super::galleon::tile;
use super::galleon_art::tex;
use super::large_boat_art::LARGE_BOAT_ARCHIVE;
use super::rig::yard_geometry;
use crate::makers::js::{cos, sin, PI};

/// How many sail plans the mod's large boat carries.
pub const VARIANT_COUNT: usize = 7;

/// LARGE_BOAT_RIG: where her rig stands (the boat's frame, metres).
pub mod rig {
    pub const MAST_X: f64 = -0.0171;
    pub const MAST_Z: f64 = -0.5993;
    pub const MAST_FOOT_Y: f64 = 0.8116;
    pub const MAST_TOP_Y: f64 = 6.3471;
    pub const MAST_FOOT_R: f64 = 0.2611;
    pub const MAST_HEAD_R: f64 = 0.167;
    pub const TOPMAST_FOOT_Y: f64 = 5.4;
    pub const TOPMAST_TOP_Y: f64 = 9.45;
    pub const TOPMAST_FOOT_R: f64 = 0.12;
    pub const TOPMAST_HEAD_R: f64 = 0.07;
    pub const BOWSPRIT_END: [f64; 3] = [-0.0167, 2.7698, 7.5382];
    pub const BOWSPRIT_TOP_RISE: f64 = 0.2842;
    pub const BOWSPRIT_UNDER: [[f64; 3]; 2] = [[-0.0175, 1.9657, 5.5743], [-0.0171, 2.4535, 7.5833]];
    pub const STEM: [f64; 3] = [0.0, 0.6, 5.225];
    pub const GUNWALE_Y: f64 = 2.2488;
    pub const STERN_CAP_Y: f64 = 2.5939;
}

/// Her mast's (and above its head the topmast's) corners' reach from its axis at height `y`.
pub fn mast_radius(y: f64) -> f64 {
    use rig::*;
    if y > MAST_TOP_Y {
        return TOPMAST_FOOT_R
            + ((TOPMAST_HEAD_R - TOPMAST_FOOT_R) * (y - TOPMAST_FOOT_Y)) / (TOPMAST_TOP_Y - TOPMAST_FOOT_Y);
    }
    MAST_FOOT_R + ((MAST_HEAD_R - MAST_FOOT_R) * (y - MAST_FOOT_Y)) / (MAST_TOP_Y - MAST_FOOT_Y)
}

/// A lateen's numbers (galleonRig.js's poses read them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lateen {
    pub fore: V3,
    pub aft: V3,
    pub side: f64,
    pub foot_y: f64,
    pub clew_y: f64,
    pub clew_z: f64,
    pub yard_r: [f64; 2],
    pub throat: f64,
    pub peak_in: f64,
    pub belly: f64,
    pub pin: f64,
}

/// A gaff sail's numbers: its boom's and throat's heights, its peak (y over the boom, z), its clew and boom's length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gaff {
    pub boom_y: f64,
    pub throat_y: f64,
    pub peak: [f64; 2],
    pub clew_z: f64,
    pub boom_len: f64,
}

/// A square sail's numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Square {
    pub yard_y: f64,
    pub drop: f64,
    pub head_w: f64,
    pub foot_w: f64,
    pub yard_span: f64,
    pub belly: f64,
    pub aback: f64,
    pub yard_r: [f64; 2],
}

/// Which stay a staysail sets on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StayKind {
    Fore,
    Top,
    Bob,
}

/// A staysail's numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stay {
    pub stay: StayKind,
    pub head_down: f64,
    pub tack_up: f64,
    pub clew: V3,
    pub belly: f64,
}

/// A sail by its kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SailKind {
    Lateen(Lateen),
    Gaff(Gaff),
    Square(Square),
    Stay(Stay),
    /// Plan 4's gaff topsail over its gaff (`under`) to `head_y`.
    GaffTopsail {
        under: Gaff,
        head_y: f64,
    },
}

/// A sail of a plan: the mod's node `name`, its boom's node `boom` (a staysail has none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sail {
    pub name: &'static str,
    pub boom: Option<&'static str>,
    pub kind: SailKind,
}

/// A plan: whether it stands on the topmast, its sails in the mod's order.
pub struct Plan {
    pub top: bool,
    pub sails: &'static [Sail],
}

const LATEEN: SailKind = SailKind::Lateen(Lateen {
    fore: [0.0, 2.75, 4.5],
    aft: [0.0, 7.3, -5.3],
    side: 0.33,
    foot_y: 2.72,
    clew_y: 3.75,
    clew_z: -5.0,
    yard_r: [0.095, 0.045],
    throat: 0.6,
    peak_in: 0.25,
    belly: 0.75,
    pin: 1.0,
});
const fn small_gaff(throat_y: f64, peak_y: f64) -> Gaff {
    Gaff { boom_y: 3.75, throat_y, peak: [peak_y - 3.75, -3.5], clew_z: -3.6, boom_len: 3.9 }
}
const LARGE_GAFF: Gaff = Gaff { boom_y: 3.75, throat_y: 6.55, peak: [7.7 - 3.75, -4.2], clew_z: -4.4, boom_len: 4.6 };
const LARGE_SQUARE: Square = Square {
    yard_y: 5.75,
    drop: 2.35,
    head_w: 6.0,
    foot_w: 6.6,
    yard_span: 6.6,
    belly: 0.12,
    aback: 0.12,
    yard_r: [0.1, 0.05],
};
const SMALL_SQUARE: Square = Square {
    yard_y: 8.8,
    drop: 1.5,
    head_w: 3.1,
    foot_w: 3.5,
    yard_span: 3.5,
    belly: 0.08,
    aback: 0.08,
    yard_r: [0.07, 0.04],
};
const SMALL_STAY: Stay =
    Stay { stay: StayKind::Fore, head_down: 1.4, tack_up: 0.6, clew: [0.0, 2.75, 2.7], belly: 0.55 };
const LARGE_STAY: Stay =
    Stay { stay: StayKind::Top, head_down: 1.1, tack_up: 0.35, clew: [0.0, 2.75, 1.4], belly: 0.75 };

const fn sail(name: &'static str, boom: Option<&'static str>, kind: SailKind) -> Sail {
    Sail { name, boom, kind }
}

/// PLANS: the seven plans in the mod's order.
pub const PLANS: [Plan; VARIANT_COUNT] = [
    Plan { top: false, sails: &[sail("SkiffLargeLateenSail", Some("SkiffLateenBoom"), LATEEN)] },
    Plan {
        top: false,
        sails: &[
            sail("SkiffSmallGaffSail2", Some("SkiffSmallGaffBoom"), SailKind::Gaff(small_gaff(5.75, 6.1))),
            sail("SkiffSmallStaySail", None, SailKind::Stay(SMALL_STAY)),
        ],
    },
    Plan {
        top: false,
        sails: &[
            sail("SkiffSmallGaffSail2", Some("SkiffSmallGaffBoom"), SailKind::Gaff(small_gaff(5.15, 5.5))),
            sail("SkiffLargeSquareSail", Some("SkiffLargeSquareBoom"), SailKind::Square(LARGE_SQUARE)),
            sail("SkiffSmallStaySail", None, SailKind::Stay(SMALL_STAY)),
        ],
    },
    Plan {
        top: true,
        sails: &[
            sail("SkiffSmallSquareSail", Some("SkiffSmallSquareBoom"), SailKind::Square(SMALL_SQUARE)),
            sail("SkiffLargeLateenSail", Some("SkiffLateenBoom"), LATEEN),
        ],
    },
    Plan {
        top: true,
        sails: &[
            sail("SkiffLargeStaySail (1)", None, SailKind::Stay(LARGE_STAY)),
            sail(
                "SkiffSmallGaffSail1",
                Some("SkiffSmallGaffBoom (1)"),
                SailKind::GaffTopsail { under: small_gaff(5.75, 6.1), head_y: 8.7 },
            ),
            sail("SkiffSmallGaffSail2", Some("SkiffSmallGaffBoom (1)"), SailKind::Gaff(small_gaff(5.75, 6.1))),
        ],
    },
    Plan {
        top: true,
        sails: &[
            sail("SkiffLargeGaffSail", Some("SkiffLargeGaffBoom"), SailKind::Gaff(LARGE_GAFF)),
            sail("SkiffSmallSquareSail", Some("SkiffSmallSquareBoom"), SailKind::Square(SMALL_SQUARE)),
            sail("SkiffSmallStaySail", None, SailKind::Stay(SMALL_STAY)),
        ],
    },
    Plan {
        top: true,
        sails: &[
            sail("SkiffLargeSquareSail", Some("SkiffLargeSquareBoom"), SailKind::Square(LARGE_SQUARE)),
            sail("SkiffSmallSquareSail", Some("SkiffSmallSquareBoom"), SailKind::Square(SMALL_SQUARE)),
        ],
    },
];

/// The forestay's foot short of the bowsprit's end.
pub const FORESTAY_IN: f64 = 0.35;

/// A stay: its head, its foot and its radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StayLine {
    pub head: V3,
    pub foot: V3,
    pub r: f64,
}

/// stayLines: the forestay, the topmast stay and the bobstay.
pub fn stay_line(k: StayKind) -> StayLine {
    use rig::*;
    match k {
        StayKind::Fore => StayLine {
            head: [MAST_X, MAST_TOP_Y - 0.2, MAST_Z + mast_radius(MAST_TOP_Y - 0.2)],
            foot: [BOWSPRIT_END[0], BOWSPRIT_END[1] - FORESTAY_IN * BOWSPRIT_TOP_RISE, BOWSPRIT_END[2] - FORESTAY_IN],
            r: 0.022,
        },
        StayKind::Top => StayLine {
            head: [MAST_X, TOPMAST_TOP_Y - 0.12, MAST_Z + mast_radius(TOPMAST_TOP_Y - 0.12)],
            foot: BOWSPRIT_END,
            r: 0.02,
        },
        StayKind::Bob => StayLine { head: lerp3(BOWSPRIT_UNDER[0], BOWSPRIT_UNDER[1], 0.82), foot: STEM, r: 0.02 },
    }
}

/// A staysail's corners on its stay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StayCorners {
    pub tack: V3,
    pub clew: V3,
    pub head: V3,
}

/// staysailCorners: its head `head_down` down the stay, its tack `tack_up` up from its foot, its luff 4 cm under it.
pub fn staysail_corners(sail: &Stay) -> StayCorners {
    let s = stay_line(sail.stay);
    let along = norm(sub(s.foot, s.head));
    let l = len(sub(s.foot, s.head));
    let under_it = [0.0, -along[2], along[1]];
    let on_luff = |d: f64| add(add(s.head, scl(along, d)), scl(under_it, 0.04));
    StayCorners { tack: on_luff(l - sail.tack_up), clew: sail.clew, head: on_luff(sail.head_down) }
}

/// A sail's pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Port,
    Starboard,
    Center,
    Stowed,
}

/// galleonRig.js GRID.gaff: a gaff sail's canvas grid (columns, rows).
pub const GRID_GAFF: [usize; 2] = [8, 7];

/// gaffTopsailPose: plan 4's gaff topsail in its boom's frame, row 0 its head.
pub fn gaff_topsail_pose(under: &Gaff, head_y: f64, pose: Pose) -> Vec<V3> {
    let [nu, nv] = GRID_GAFF;
    let g = under;
    let luff_z = -(mast_radius(head_y - 1.0) + 0.08);
    let cap_r = rig::MAST_HEAD_R + 0.03;
    let throat = [0.0, g.throat_y - g.boom_y + 0.12, -(cap_r + 0.06)];
    let peak = [0.0, g.peak[0] + 0.1, g.peak[1] + 0.35];
    let head1 = [0.0, head_y - g.boom_y, luff_z];
    let head2 = [0.0, head_y - g.boom_y - 0.28, luff_z - 0.4];
    let mut out = Vec::with_capacity(nu * nv);
    for j in 0..nv {
        for i in 0..nu {
            let u = i as f64 / (nu - 1) as f64;
            let v = 1.0 - j as f64 / (nv - 1) as f64; // its head's row first
            let foot_at = lerp3(throat, peak, u);
            let head_at = lerp3(head1, head2, u);
            let mut p = lerp3(foot_at, head_at, v);
            let arch = sin(PI * u) * sin(PI * (0.1 + 0.85 * v)) * (1.0 - 0.6 * v);
            match pose {
                Pose::Port => p[0] -= 0.45 * arch,
                Pose::Starboard => p[0] += 0.45 * arch,
                Pose::Center => p[0] += 0.05 * arch,
                Pose::Stowed => {
                    let luff = lerp3(throat, head1, v);
                    p = lerp3(luff, p, 0.08 + 0.04 * sin(u * PI * 3.0));
                    p[0] += 0.06 * sin(u * 7.0 + v * 3.0);
                }
            }
            out.push(p);
        }
    }
    out
}

fn spar() -> PrismOpts {
    PrismOpts { tile_v: tile::SPAR[1], smooth: true, ..PrismOpts::default() }
}

/// gaffSparsGeometry: a gaff sail's boom and gaff in its boom's frame, their jaws, and the peak halyard up to `head_y`
/// (none where it is None).
pub fn gaff_spars_geometry(sail: &Gaff, head_y: Option<f64>) -> Option<Geometry> {
    let mut b = MeshBench::new(LARGE_BOAT_ARCHIVE);
    let mast_r = mast_radius(sail.boom_y);
    let z0 = -(mast_r + 0.03);
    prism(&mut b, tex::SPAR, [0.0, 0.12, z0], [0.0, 0.12, -sail.boom_len], 0.075, 0.055, 8, spar());
    let throat = [0.0, sail.throat_y - sail.boom_y, -(mast_radius(sail.throat_y) + 0.03)];
    let peak = [0.0, sail.peak[0], sail.peak[1]];
    prism(&mut b, tex::SPAR, throat, peak, 0.06, 0.04, 8, spar());
    for (y, r) in [(0.12, mast_r), (throat[1], mast_radius(sail.throat_y))] {
        let ring: Vec<V3> = (0..=8)
            .map(|k| {
                let a = (k as f64 / 8.0) * PI * 2.0;
                [sin(a) * (r + 0.03), y, cos(a) * (r + 0.03)]
            })
            .collect();
        rope(&mut b, tex::ROPE, &ring, 0.022);
    }
    if let Some(h) = head_y {
        rope(&mut b, tex::ROPE, &[peak, [0.0, h - sail.boom_y, 0.0]], 0.016);
    }
    b.finish()
}

/// topmastGeometry: the topmast over her masthead, its iron cap and its truck, in her frame.
pub fn topmast_geometry() -> Option<Geometry> {
    use rig::*;
    let mut b = MeshBench::new(LARGE_BOAT_ARCHIVE);
    let (x, z) = (MAST_X, MAST_Z);
    prism(&mut b, tex::SPAR, [x, TOPMAST_FOOT_Y, z], [x, TOPMAST_TOP_Y, z], TOPMAST_FOOT_R, TOPMAST_HEAD_R, 8, spar());
    let cap = MAST_HEAD_R + 0.03;
    prism(&mut b, tex::IRON, [x, MAST_TOP_Y - 0.06, z], [x, MAST_TOP_Y + 0.1, z], cap, cap, 8, PrismOpts::smooth());
    prism(&mut b, tex::TRIM, [x, TOPMAST_TOP_Y, z], [x, TOPMAST_TOP_Y + 0.06, z], 0.1, 0.1, 8, PrismOpts::smooth());
    b.finish()
}

/// staysGeometry: a plan's stays (`which`) and the bobstay.
pub fn stays_geometry(which: &[StayKind]) -> Option<Geometry> {
    let mut b = MeshBench::new(LARGE_BOAT_ARCHIVE);
    for &k in which.iter().chain(&[StayKind::Bob]) {
        let s = stay_line(k);
        rope(&mut b, tex::ROPE, &[s.head, s.foot], s.r);
    }
    b.finish()
}

/// A plan's stays: the topmast stay alone under a large staysail, both on the topmast, else the forestay.
pub fn plan_stays(plan: &Plan) -> &'static [StayKind] {
    let on_top = plan.sails.iter().any(|s| matches!(s.kind, SailKind::Stay(Stay { stay: StayKind::Top, .. })));
    if on_top {
        &[StayKind::Top]
    } else if plan.top {
        &[StayKind::Fore, StayKind::Top]
    } else {
        &[StayKind::Fore]
    }
}

/// A square sail's yard as buildLargeBoatRig hangs it, worn in her archive (no footropes).
pub fn square_yard_geometry(s: &Square) -> Option<Geometry> {
    use rig::*;
    let d = mast_radius(s.yard_y) + 0.17;
    let lift = [0.0, (if s.yard_y > MAST_TOP_Y { TOPMAST_TOP_Y - 0.1 } else { MAST_TOP_Y - 0.12 }) - s.yard_y, 0.0];
    let mut g = yard_geometry(s.yard_span, d, lift, s.yard_r, false)?;
    for sub in &mut g.model.sub_meshes {
        sub.tex[0] = LARGE_BOAT_ARCHIVE;
    }
    Some(g)
}

/// The peak halyard's head for a plan's gaff: none where a square topsail sweeps the topmast, else its masthead.
pub fn gaff_halyard_head(plan: &Plan) -> Option<f64> {
    let topsail = plan.sails.iter().any(|s| matches!(s.kind, SailKind::Square(q) if q.yard_y > rig::MAST_TOP_Y));
    if topsail {
        return None;
    }
    Some(if plan.top { rig::TOPMAST_TOP_Y - 0.1 } else { rig::MAST_TOP_Y - 0.12 })
}

/// The running rope's belays (starboard; the port its mirror).
pub const BELAY_SQUARE_BRACE: V3 = [1.735, rig::STERN_CAP_Y, -3.6];
pub const BELAY_STAY_SHEET: V3 = [1.7, rig::GUNWALE_Y, 1.6];

/// sailKey: a sail's key in plan `v`: the mod's name without "Skiff", without "Sail", letters and digits only.
pub fn sail_key(v: usize, name: &str) -> String {
    let s = name.strip_prefix("Skiff").unwrap_or(name).replace("Sail", "");
    format!("V{v}{}", s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>())
}
