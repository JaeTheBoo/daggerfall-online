//! Port of src/world/ships/carrackRig.js: the carrack's rig parts that stand still in their node's frame - her masts'
//! and bowsprit's measurements, her sails' numbers, her square sails' yards (worn in her archive), and her standing
//! rigging (the shrouds with their deadeyes, chainplates, ratlines and channels; the stays and the bobstay; the
//! flagstaff). The canvas, the running rope and the rig as Come Sail Away's nodes (buildCarrackRig, on the galleon's
//! skinned rigBench) are not here; nor the mizzen lateen's spars (galleonRig.js lateenSparsGeometry, not yet ported).

use super::bench::{add, box_, lerp3, norm, prism, rope, rope_with, scl, BoxOpts, Geometry, MeshBench, PrismOpts, V3};
use super::carrack::CARRACK_ARCHIVE;
use super::galleon::tile;
use super::galleon_art::tex;
use super::rig::{yard_geometry, YARD_R};

/// A mast of hers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mast {
    Fore,
    Main,
    Mizzen,
}

/// CARRACK_RIG: where her rig stands (the boat's frame, metres).
pub mod rig {
    pub const FORE_Z: f64 = 17.2475;
    pub const FORE_TOP: f64 = 16.7586;
    pub const MAIN_Z: f64 = 8.9293;
    pub const MAIN_TOP: f64 = 20.0783;
    pub const MIZZEN_Z: f64 = -1.279;
    pub const MIZZEN_TOP: f64 = 20.0783;
    pub const FOOT_Y: f64 = 1.6016;
    pub const FOOT_R: f64 = 0.8;
    pub const HEAD_R: f64 = 0.5116;
    pub const DECK_Y: f64 = 7.8082;
    pub const RAIL_Y: f64 = 8.6343;
    pub const RAIL_CAP: [f64; 2] = [5.807, 6.086];
    pub const BOWSPRIT_HEEL: [f64; 3] = [0.0, 8.4136, 22.714];
    pub const BOWSPRIT_END: [f64; 3] = [0.0, 10.818, 30.652];
    pub const BOWSPRIT_HEEL_R: f64 = 0.515;
    pub const BOWSPRIT_END_R: f64 = 0.369;
    pub const BOWSPRIT_UNDER_HEEL: [f64; 3] = [0.0, 8.028, 22.872];
    pub const BOWSPRIT_UNDER_END: [f64; 3] = [0.0, 10.531, 30.731];
    pub const STEM: [f64; 3] = [0.0, 2.2, 23.83];
    pub const FLAG_Y: f64 = 21.75;
}

/// A mast's axis station and head.
pub fn mast_at(m: Mast) -> (f64, f64) {
    match m {
        Mast::Fore => (rig::FORE_Z, rig::FORE_TOP),
        Mast::Main => (rig::MAIN_Z, rig::MAIN_TOP),
        Mast::Mizzen => (rig::MIZZEN_Z, rig::MIZZEN_TOP),
    }
}

/// A mast's corners' distance from its axis at height `y`.
pub fn mast_radius(m: Mast, y: f64) -> f64 {
    rig::FOOT_R + ((rig::HEAD_R - rig::FOOT_R) * (y - rig::FOOT_Y)) / (mast_at(m).1 - rig::FOOT_Y)
}

fn mast_side_face(m: Mast, y: f64, s: f64) -> V3 {
    let r = mast_radius(m, y);
    [s * 0.7694 * r, y, mast_at(m).0 - 0.25 * r]
}

/// bowspritUnder: a point on the bowsprit's underside `t` of the way from its heel to its end.
pub fn bowsprit_under(t: f64) -> V3 {
    lerp3(rig::BOWSPRIT_UNDER_HEEL, rig::BOWSPRIT_UNDER_END, t)
}

/// bowspritUnderAt: the bowsprit's underside at station `z`.
pub fn bowsprit_under_at(z: f64) -> V3 {
    let (a, b) = (rig::BOWSPRIT_UNDER_HEEL, rig::BOWSPRIT_UNDER_END);
    bowsprit_under((z - a[2]) / (b[2] - a[2]))
}

/// Where a square sail hangs: from a mast, or under the bowsprit at `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hang {
    Mast(Mast),
    Bowsprit { z: f64 },
}

/// A square sail of hers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SquareSail {
    pub key: &'static str,
    pub size: &'static str,
    pub hang: Hang,
    pub yard_y: f64,
    pub drop: f64,
    pub head_w: f64,
    pub foot_w: f64,
    pub yard_span: f64,
    pub belly: f64,
    pub aback: f64,
}

/// Her square sails in the order Come Sail Away's walk finds them (the mizzen lateen after them: [`MIZZEN_LATEEN`]).
pub const SQUARE_SAILS: [SquareSail; 4] = [
    SquareSail {
        key: "Spritsail",
        size: "Small",
        hang: Hang::Bowsprit { z: 28.4 },
        yard_y: 9.35,
        drop: 3.0,
        head_w: 6.0,
        foot_w: 7.0,
        yard_span: 7.0,
        belly: 0.12,
        aback: 0.2,
    },
    SquareSail {
        key: "ForeCourse",
        size: "Large",
        hang: Hang::Mast(Mast::Fore),
        yard_y: 15.5,
        drop: 4.55,
        head_w: 10.2,
        foot_w: 11.4,
        yard_span: 11.4,
        belly: 0.15,
        aback: 0.18,
    },
    SquareSail {
        key: "MainCourse",
        size: "Large",
        hang: Hang::Mast(Mast::Main),
        yard_y: 15.2,
        drop: 3.75,
        head_w: 10.4,
        foot_w: 11.2,
        yard_span: 11.2,
        belly: 0.15,
        aback: 0.18,
    },
    SquareSail {
        key: "MainTopsail",
        size: "",
        hang: Hang::Mast(Mast::Main),
        yard_y: 18.9,
        drop: 3.25,
        head_w: 7.6,
        foot_w: 9.4,
        yard_span: 8.8,
        belly: 0.075,
        aback: 0.12,
    },
];

/// The mizzen lateen's numbers: yard ends `fore` and `aft`, `side` off the axis, foot, clew, yard radii, throat,
/// peak's in, belly and pin.
pub mod mizzen_lateen {
    pub const KEY: &str = "Mizzen";
    pub const FORE: [f64; 3] = [0.0, 12.55, 3.4];
    pub const AFT: [f64; 3] = [0.0, 21.3, -10.3];
    pub const SIDE: f64 = 0.85;
    pub const FOOT_Y: f64 = 12.4;
    pub const CLEW_Z: f64 = -9.6;
    pub const YARD_R: [f64; 2] = [0.19, 0.08];
    pub const THROAT: f64 = 1.2;
    pub const PEAK_IN: f64 = 0.4;
    pub const BELLY: f64 = 1.1;
    pub const PIN: f64 = 2.0;
}

/// How far before its mast's axis a square sail's yard hangs (the spritsail's under its slings).
pub fn yard_offset(s: &SquareSail) -> f64 {
    match s.hang {
        Hang::Bowsprit { .. } => 0.0,
        Hang::Mast(m) => mast_radius(m, s.yard_y) + 0.24,
    }
}

/// boomPivot: its mast's axis at its yard's height, the spritsail's under the bowsprit at its slings.
pub fn boom_pivot(s: &SquareSail) -> V3 {
    match s.hang {
        Hang::Bowsprit { z } => [0.0, s.yard_y, z],
        Hang::Mast(m) => [0.0, s.yard_y, mast_at(m).0],
    }
}

fn lift_head(s: &SquareSail) -> V3 {
    match s.hang {
        Hang::Bowsprit { z } => [0.0, bowsprit_under_at(z)[1] - s.yard_y, 0.0],
        Hang::Mast(m) => [0.0, mast_at(m).1 - 0.12 - s.yard_y, 0.0],
    }
}

/// A square sail's yard as buildCarrackRig hangs it, worn in her archive.
pub fn square_yard_geometry(s: &SquareSail) -> Option<Geometry> {
    let mut g = yard_geometry(s.yard_span, yard_offset(s), lift_head(s), YARD_R, true)?;
    for sub in &mut g.model.sub_meshes {
        sub.tex[0] = CARRACK_ARCHIVE;
    }
    Some(g)
}

/// CHANNELS: each channel's shroud feet, the shrouds' head, its inner face and its chainplates' reach.
struct Channel {
    feet: &'static [f64],
    head_y: f64,
    in_x: f64,
    plate_x: &'static [f64],
}
const FORE_CHANNEL: Channel =
    Channel { feet: &[10.75, 11.4, 12.05], head_y: 16.1, in_x: 6.1075, plate_x: &[6.1698, 6.1744, 6.179] };
const MAIN_CHANNEL: Channel =
    Channel { feet: &[1.2, 1.8, 2.4, 3.0], head_y: 19.3, in_x: 6.0858, plate_x: &[6.1022, 6.1064, 6.1107, 6.1149] };
const TOP_Y: f64 = 8.4;
const THICK: f64 = 0.14;
const WIDTH: f64 = 0.52;
const DEADEYE_R: f64 = 0.11;
const DEADEYE_H: f64 = 0.22;
const CHAIN_DROP: f64 = 0.42;

fn channel(m: Mast) -> &'static Channel {
    if m == Mast::Fore {
        &FORE_CHANNEL
    } else {
        &MAIN_CHANNEL
    }
}

/// A shroud: its head on its mast's side face, its foot on its deadeye, its chainplate's foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shroud {
    pub mast: Mast,
    pub side: f64,
    pub head: V3,
    pub foot: V3,
    pub deadeye: V3,
    pub plate: V3,
}

/// shroudLines.
pub fn shroud_lines() -> Vec<Shroud> {
    let mut lines = Vec::new();
    for s in [-1.0, 1.0] {
        for mast in [Mast::Main, Mast::Fore] {
            let c = channel(mast);
            let xd = c.in_x + WIDTH - DEADEYE_R;
            for (k, &z) in c.feet.iter().enumerate() {
                lines.push(Shroud {
                    mast,
                    side: s,
                    head: mast_side_face(mast, c.head_y, s),
                    foot: [s * xd, TOP_Y + DEADEYE_H, z],
                    deadeye: [s * xd, TOP_Y, z],
                    plate: [s * c.plate_x[k], TOP_Y - THICK - CHAIN_DROP, z],
                });
            }
        }
    }
    lines
}

/// A ratline: a rung across two neighbouring shrouds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rung {
    pub mast: Mast,
    pub side: f64,
    pub a: V3,
    pub b: V3,
}

/// ratlineLines: a rung every 0.42 m between each neighbouring pair of a mast's shrouds.
pub fn ratline_lines() -> Vec<Rung> {
    let lines = shroud_lines();
    let mut out = Vec::new();
    for mast in [Mast::Main, Mast::Fore] {
        for s in [-1.0, 1.0] {
            let set: Vec<&Shroud> = lines.iter().filter(|l| l.mast == mast && l.side == s).collect();
            for k in 0..set.len().saturating_sub(1) {
                let (a, b) = (set[k], set[k + 1]);
                let at = |l: &Shroud, y: f64| lerp3(l.foot, l.head, (y - l.foot[1]) / (l.head[1] - l.foot[1]));
                let mut y = 9.05;
                while y < a.head[1].min(b.head[1]) - 1.6 {
                    out.push(Rung { mast, side: s, a: at(a, y), b: at(b, y) });
                    y += 0.42;
                }
            }
        }
    }
    out
}

/// stayLines: (head, foot, radius) of the forestay, the main stay, the mizzen stay and the bobstay.
pub fn stay_lines() -> [(V3, V3, f64); 4] {
    let (fore_head, main_head, main_foot, mizzen_head, mizzen_foot) = (16.6, 19.9, 13.4, 19.9, 14.1);
    let (heel, end) = (rig::BOWSPRIT_HEEL, rig::BOWSPRIT_END);
    let end_top = add(end, scl(norm([0.0, end[2] - heel[2], -(end[1] - heel[1])]), rig::BOWSPRIT_END_R));
    [
        ([0.0, fore_head, rig::FORE_Z + mast_radius(Mast::Fore, fore_head)], end_top, 0.045),
        (
            [0.0, main_head, rig::MAIN_Z + mast_radius(Mast::Main, main_head)],
            [0.0, main_foot, rig::FORE_Z - 0.809 * mast_radius(Mast::Fore, main_foot)],
            0.05,
        ),
        (
            [0.0, mizzen_head, rig::MIZZEN_Z + mast_radius(Mast::Mizzen, mizzen_head)],
            [0.0, mizzen_foot, rig::MAIN_Z - 0.809 * mast_radius(Mast::Main, mizzen_foot)],
            0.04,
        ),
        (bowsprit_under_at(27.0), rig::STEM, 0.04),
    ]
}

/// Her standing rigging, a mesh a piece.
pub struct Standing {
    pub main_shrouds: Option<Geometry>,
    pub fore_shrouds: Option<Geometry>,
    pub stays: Option<Geometry>,
    pub flagstaff: Option<Geometry>,
}

/// standingRiggingGeometry.
pub fn standing_rigging_geometry() -> Standing {
    let lines = shroud_lines();
    let rungs = ratline_lines();
    let shrouds = |mast: Mast| {
        let mut b = MeshBench::new(CARRACK_ARCHIVE);
        for l in lines.iter().filter(|q| q.mast == mast) {
            rope(&mut b, tex::ROPE, &[l.foot, l.head], 0.032);
            prism(&mut b, tex::TRIM, l.deadeye, l.foot, DEADEYE_R, DEADEYE_R, 6, PrismOpts::smooth());
            prism(&mut b, tex::IRON, add(l.deadeye, [0.0, 0.05, 0.0]), l.plate, 0.03, 0.03, 4, PrismOpts::default());
        }
        for r in rungs.iter().filter(|q| q.mast == mast) {
            rope_with(&mut b, tex::ROPE, &[r.a, r.b], 0.014, 3, 0.5);
        }
        let c = channel(mast);
        let z0 = c.feet.iter().copied().fold(f64::INFINITY, f64::min) - 0.35;
        let z1 = c.feet.iter().copied().fold(f64::NEG_INFINITY, f64::max) + 0.35;
        let o = BoxOpts { tile: tile::TRIM, ..BoxOpts::default() };
        for s in [-1.0, 1.0] {
            box_(
                &mut b,
                tex::TRIM,
                [s * (c.in_x + WIDTH / 2.0), TOP_Y - THICK / 2.0, (z0 + z1) / 2.0],
                [WIDTH / 2.0, THICK / 2.0, (z1 - z0) / 2.0],
                &o,
            );
        }
        b.finish()
    };
    let mut stays = MeshBench::new(CARRACK_ARCHIVE);
    for (head, foot, r) in stay_lines() {
        rope(&mut stays, tex::ROPE, &[head, foot], r);
    }
    let mut flag = MeshBench::new(CARRACK_ARCHIVE);
    prism(
        &mut flag,
        tex::SPAR,
        [0.0, rig::MAIN_TOP - 0.05, rig::MAIN_Z],
        [0.0, rig::FLAG_Y + 0.15, rig::MAIN_Z],
        0.09,
        0.05,
        6,
        PrismOpts { smooth: true, tile_v: 2.0, ..PrismOpts::default() },
    );
    Standing {
        main_shrouds: shrouds(Mast::Main),
        fore_shrouds: shrouds(Mast::Fore),
        stays: stays.finish(),
        flagstaff: flag.finish(),
    }
}

/// The running rope's belays (starboard; the port its mirror).
pub mod belays {
    use super::rig::RAIL_Y;
    pub const SPRIT_BRACE: [f64; 3] = [2.5, 9.29, 21.0];
    pub const FORE_BRACE: [f64; 3] = [5.95, RAIL_Y, 7.4];
    pub const FORE_SHEET: [f64; 3] = [5.95, RAIL_Y, 13.5];
    pub const MAIN_BRACE: [f64; 3] = [5.95, RAIL_Y, -2.0];
    pub const MAIN_TOP_BRACE: [f64; 3] = [5.95, RAIL_Y, -2.6];
    pub const MAIN_SHEET: [f64; 3] = [5.95, RAIL_Y, 5.2];
}
