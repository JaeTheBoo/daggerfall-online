//! `src/world/ships/galleonRig.js`: the galleon's rig parts that stand still in their node's frame - her yards, her
//! gaff and its boom, and her standing rigging (shrouds, deadeyes, chainplates, ratlines, channels, stays,
//! backstays, flagstaff). The canvas and the running rope are skinned and are not here.

use super::bench::{add, box_, lerp3, prism, rope, rope_with, BoxOpts, Geometry, MeshBench, PrismOpts, V3};
use super::galleon::{tex, tile, GALLEON_ARCHIVE};

/// RIG: her masts' stations, heights and radii (the ones these parts read).
pub mod masts {
    pub const MAIN_Z: f64 = -0.191;
    pub const FORE_Z: f64 = 8.772;
    pub const MAIN_TOP_Y: f64 = 18.683;
    pub const FORE_TOP_Y: f64 = 16.939;
    pub const NEST_FLOOR_Y: f64 = 18.767;
    pub const NEST_TOP_Y: f64 = 19.782;
    pub const MAST_FOOT_Y: f64 = 0.771;
    pub const MAIN_FOOT_R: f64 = 0.7;
    pub const MAIN_HEAD_R: f64 = 0.538;
    pub const FORE_FOOT_R: f64 = 0.7;
    pub const FORE_HEAD_R: f64 = 0.448;
    pub const MAIN_R: f64 = 0.55;
    pub const FORE_R: f64 = 0.5;
    pub const RAIL_Y: f64 = 6.925;
    pub const BOWSPRIT_END: [f64; 3] = [0.0, 9.1, 27.55];
    pub const BOWSPRIT_UNDER: [f64; 3] = [0.0, 8.473, 27.5];
    pub const STEM: [f64; 3] = [0.0, 2.1, 21.735];
}

/// A mast: the fore or the main.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mast {
    Main,
    Fore,
}

/// `mastRadius`: a mast's corners' distance from its axis at height `y`.
pub fn mast_radius(mast: Mast, y: f64) -> f64 {
    let (r0, r1, top) = match mast {
        Mast::Fore => (masts::FORE_FOOT_R, masts::FORE_HEAD_R, masts::FORE_TOP_Y),
        Mast::Main => (masts::MAIN_FOOT_R, masts::MAIN_HEAD_R, masts::MAIN_TOP_Y),
    };
    r0 + ((r1 - r0) * (y - masts::MAST_FOOT_Y)) / (top - masts::MAST_FOOT_Y)
}

/// `mastSideFace`: the middle of a mast's side face (`s` +1 starboard, -1 port) at height `y`.
pub fn mast_side_face(mast: Mast, y: f64, s: f64) -> V3 {
    let r = mast_radius(mast, y);
    let z = if mast == Mast::Fore { masts::FORE_Z } else { masts::MAIN_Z };
    [s * 0.7694 * r, y, z - 0.25 * r]
}

/// A square sail of SAILS: its key, mast, yard's height and span.
#[derive(Clone, Copy, Debug)]
pub struct SquareSail {
    pub key: &'static str,
    pub mast: Mast,
    pub yard_y: f64,
    pub yard_span: f64,
}

/// SAILS' square sails.
pub const SQUARE_SAILS: [SquareSail; 3] = [
    SquareSail { key: "ForeCourse", mast: Mast::Fore, yard_y: 12.2, yard_span: 12.4 },
    SquareSail { key: "ForeTopsail", mast: Mast::Fore, yard_y: 16.0, yard_span: 9.4 },
    SquareSail { key: "MainTopsail", mast: Mast::Main, yard_y: 17.65, yard_span: 10.0 },
];

/// SAILS' gaff mainsail: its boom's and throat's heights, its peak (y, z over the boom) and its boom's length.
#[derive(Clone, Copy, Debug)]
pub struct GaffSail {
    pub boom_y: f64,
    pub throat_y: f64,
    pub peak: [f64; 2],
    pub boom_len: f64,
}

pub const MAIN_GAFF: GaffSail = GaffSail { boom_y: 7.75, throat_y: 12.75, peak: [7.2, -6.9], boom_len: 8.6 };

/// YARD_R: a yard's radius at its slings and at its arms.
pub const YARD_R: [f64; 2] = [0.17, 0.08];

/// `yardOffset`: how far forward of its mast's axis a square sail's yard hangs.
pub fn yard_offset(s: &SquareSail) -> f64 {
    (if s.mast == Mast::Fore { masts::FORE_R } else { masts::MAIN_R }) + 0.24
}

/// `liftHead`: where a yard's lifts are made fast, in its boom's frame.
pub fn lift_head(s: &SquareSail) -> V3 {
    let top = if s.mast == Mast::Fore { masts::FORE_TOP_Y - 0.12 } else { masts::NEST_FLOOR_Y - 0.17 };
    [0.0, top - s.yard_y, 0.0]
}

fn bench() -> MeshBench {
    MeshBench::new(GALLEON_ARCHIVE)
}

fn spar() -> PrismOpts {
    PrismOpts { tile_v: tile::SPAR[1], smooth: true, ..PrismOpts::default() }
}

/// `yardGeometry`: a yard tapered from its slings, an iron band at each quarter, its parrel, its footropes (unless
/// `footropes` is false) and its lifts up to `lift_to`. In the boom's frame.
pub fn yard_geometry(span: f64, d: f64, lift_to: V3, r: [f64; 2], footropes: bool) -> Option<Geometry> {
    let mut b = bench();
    let half = span / 2.0;
    prism(&mut b, tex::SPAR, [0.0, 0.0, d], [half, 0.0, d], r[0], r[1], 8, spar());
    prism(&mut b, tex::SPAR, [0.0, 0.0, d], [-half, 0.0, d], r[0], r[1], 8, spar());
    for x in [-half * 0.5, half * 0.5] {
        let rb = r[0] - 0.01;
        prism(&mut b, tex::IRON, [x - 0.06, 0.0, d], [x + 0.06, 0.0, d], rb, rb, 8, PrismOpts::smooth());
    }
    let o = BoxOpts { tile: tile::TRIM, ..BoxOpts::default() };
    box_(&mut b, tex::TRIM, [0.0, 0.0, d * 0.55], [r[0] + 0.05, r[0] - 0.01, d * 0.45], &o);
    for s in [-1.0, 1.0] {
        if footropes {
            let a = [s * 0.25, -0.1, d - 0.22];
            let e = [s * (half - 0.15), -0.06, d - 0.16];
            rope(&mut b, tex::ROPE, &super::bench::sagging(a, e, 0.45, 6), 0.022);
        }
        rope(&mut b, tex::ROPE, &[[s * (half - 0.2), 0.05, d], lift_to], 0.024);
    }
    b.finish()
}

/// A square sail's yard as buildRig hangs it: `yardGeometry(s.yardSpan, yardOffset(s), liftHead(s))`.
pub fn square_yard(s: &SquareSail) -> Option<Geometry> {
    yard_geometry(s.yard_span, yard_offset(s), lift_head(s), YARD_R, true)
}

/// `gaffSparsGeometry`: the gaff and its boom in the gaff-boom's frame, their jaws about a mast `mast_r` round, and
/// the peak halyard up into the masthead.
pub fn gaff_spars_geometry(sail: &GaffSail, mast_r: f64) -> Option<Geometry> {
    let mut b = bench();
    let z0 = -(mast_r + 0.05);
    prism(&mut b, tex::SPAR, [0.0, 0.18, z0], [0.0, 0.18, -sail.boom_len], 0.16, 0.11, 8, spar());
    let throat = [0.0, sail.throat_y - sail.boom_y, z0];
    let peak = [0.0, sail.peak[0], sail.peak[1]];
    prism(&mut b, tex::SPAR, throat, peak, 0.13, 0.08, 8, spar());
    let o = BoxOpts { tile: tile::TRIM, ..BoxOpts::default() };
    for y in [0.18, throat[1]] {
        box_(&mut b, tex::TRIM, [0.0, y, -mast_r * 0.4], [mast_r + 0.08, 0.1, mast_r * 0.5], &o);
    }
    rope(&mut b, tex::ROPE, &[peak, [0.0, masts::MAIN_TOP_Y - 0.7 - sail.boom_y, 0.0]], 0.025);
    b.finish()
}

/// CHANNELS: a mast's shrouds' feet along her, the shrouds' head height, the channels' inner faces and chainplates'
/// feet (port then starboard).
pub struct Channel {
    pub feet: &'static [f64],
    pub head_y: f64,
    pub in_x: [f64; 2],
    pub plate_x: [f64; 2],
}

pub const CHANNEL_MAIN: Channel =
    Channel { feet: &[-5.3, -4.9, -4.5, -4.1], head_y: 18.02, in_x: [5.325, 5.325], plate_x: [5.387, 5.387] };
pub const CHANNEL_FORE: Channel =
    Channel { feet: &[2.75, 3.4, 4.05], head_y: 16.09, in_x: [5.325, 5.325], plate_x: [5.376, 5.376] };
pub const CHANNEL_TOP_Y: f64 = 6.7;
pub const CHANNEL_THICK: f64 = 0.14;
pub const CHANNEL_WIDTH: f64 = 0.52;
pub const DEADEYE_R: f64 = 0.11;
pub const DEADEYE_H: f64 = 0.22;
pub const CHAIN_DROP: f64 = 0.42;

fn channel(mast: Mast) -> &'static Channel {
    if mast == Mast::Fore {
        &CHANNEL_FORE
    } else {
        &CHANNEL_MAIN
    }
}

/// A shroud of `shroudLines`: its head on its mast's side face, its foot on its deadeye's top, the deadeye's foot on
/// the channel, and the chainplate's foot on her planking.
#[derive(Clone, Copy, Debug)]
pub struct Shroud {
    pub mast: Mast,
    pub side: f64,
    pub head: V3,
    pub foot: V3,
    pub deadeye: V3,
    pub plate: V3,
}

/// `shroudLines`.
pub fn shroud_lines() -> Vec<Shroud> {
    let mut lines = Vec::new();
    for s in [-1.0, 1.0] {
        for mast in [Mast::Main, Mast::Fore] {
            let c = channel(mast);
            let k = if s > 0.0 { 1 } else { 0 };
            let xd = c.in_x[k] + CHANNEL_WIDTH - DEADEYE_R;
            for &z in c.feet {
                lines.push(Shroud {
                    mast,
                    side: s,
                    head: mast_side_face(mast, c.head_y, s),
                    foot: [s * xd, CHANNEL_TOP_Y + DEADEYE_H, z],
                    deadeye: [s * xd, CHANNEL_TOP_Y, z],
                    plate: [s * c.plate_x[k], CHANNEL_TOP_Y - CHANNEL_THICK - CHAIN_DROP, z],
                });
            }
        }
    }
    lines
}

/// `ratlineLines`: a rung across each neighbouring pair of a mast's shrouds every 0.42 m, each end on its shroud.
pub fn ratline_lines(lines: &[Shroud]) -> Vec<(Mast, V3, V3)> {
    let mut out = Vec::new();
    for mast in [Mast::Main, Mast::Fore] {
        for s in [-1.0, 1.0] {
            let set: Vec<&Shroud> = lines.iter().filter(|l| l.mast == mast && l.side == s).collect();
            for w in set.windows(2) {
                let (a, b) = (w[0], w[1]);
                let at = |l: &Shroud, y: f64| lerp3(l.foot, l.head, (y - l.foot[1]) / (l.head[1] - l.foot[1]));
                let mut y = 7.25;
                while y < a.head[1].min(b.head[1]) - 1.6 {
                    out.push((mast, at(a, y), at(b, y)));
                    y += 0.42;
                }
            }
        }
    }
    out
}

/// `stayLines`: the forestay, the main stay and the bobstay as (head, foot, radius).
pub fn stay_lines() -> [(V3, V3, f64); 3] {
    let (fore_head, main_head, main_foot) = (16.8, 18.6, 13.2);
    [
        ([0.0, fore_head, masts::FORE_Z + mast_radius(Mast::Fore, fore_head)], masts::BOWSPRIT_END, 0.045),
        (
            [0.0, main_head, masts::MAIN_Z + mast_radius(Mast::Main, main_head)],
            [0.0, main_foot, masts::FORE_Z - 0.809 * mast_radius(Mast::Fore, main_foot)],
            0.05,
        ),
        (masts::BOWSPRIT_UNDER, masts::STEM, 0.04),
    ]
}

/// `backstayLines`: each side's main then fore backstay as (head, foot, radius).
pub fn backstay_lines() -> Vec<(V3, V3, f64)> {
    let mut out = Vec::new();
    for s in [-1.0, 1.0] {
        out.push(([s * 0.35, masts::NEST_FLOOR_Y - 0.55, masts::MAIN_Z - 0.3], [s * 5.07, 12.297, -11.2], 0.035));
        out.push(([s * 0.3, masts::FORE_TOP_Y - 0.6, masts::FORE_Z - 0.25], [s * 5.2, masts::RAIL_Y, 2.1], 0.032));
    }
    out
}

/// `standingRiggingGeometry`'s meshes, a box a piece.
pub struct StandingRigging {
    pub main_shrouds: Option<Geometry>,
    pub fore_shrouds: Option<Geometry>,
    pub stays: Option<Geometry>,
    pub backstays: Option<Geometry>,
    pub flagstaff: Option<Geometry>,
}

/// `standingRiggingGeometry`: the standing rigging, still in her frame.
pub fn standing_rigging_geometry() -> StandingRigging {
    let lines = shroud_lines();
    let rungs = ratline_lines(&lines);
    let shrouds = |mast: Mast| {
        let mut b = bench();
        for l in lines.iter().filter(|l| l.mast == mast) {
            rope(&mut b, tex::ROPE, &[l.foot, l.head], 0.032);
            prism(&mut b, tex::TRIM, l.deadeye, l.foot, DEADEYE_R, DEADEYE_R, 6, PrismOpts::smooth());
            prism(&mut b, tex::IRON, add(l.deadeye, [0.0, 0.05, 0.0]), l.plate, 0.03, 0.03, 4, PrismOpts::default());
        }
        for (_, a, e) in rungs.iter().filter(|r| r.0 == mast) {
            rope_with(&mut b, tex::ROPE, &[*a, *e], 0.014, 3, 0.5);
        }
        let c = channel(mast);
        let z0 = c.feet.iter().fold(f64::INFINITY, |m, &x| m.min(x)) - 0.35;
        let z1 = c.feet.iter().fold(f64::NEG_INFINITY, |m, &x| m.max(x)) + 0.35;
        let o = BoxOpts { tile: tile::TRIM, ..BoxOpts::default() };
        for s in [-1.0, 1.0] {
            let x = s * (c.in_x[if s > 0.0 { 1 } else { 0 }] + CHANNEL_WIDTH / 2.0);
            let h = [CHANNEL_WIDTH / 2.0, CHANNEL_THICK / 2.0, (z1 - z0) / 2.0];
            box_(&mut b, tex::TRIM, [x, CHANNEL_TOP_Y - CHANNEL_THICK / 2.0, (z0 + z1) / 2.0], h, &o);
        }
        b.finish()
    };
    let mut stays = bench();
    for (head, foot, r) in stay_lines() {
        rope(&mut stays, tex::ROPE, &[head, foot], r);
    }
    let mut backstays = bench();
    for (head, foot, r) in backstay_lines() {
        rope(&mut backstays, tex::ROPE, &[head, foot], r);
    }
    let mut flagstaff = bench();
    let (foot, top) =
        ([0.0, masts::NEST_FLOOR_Y, masts::MAIN_Z + 0.05], [0.0, masts::NEST_TOP_Y + 1.6, masts::MAIN_Z + 0.05]);
    let o = PrismOpts { smooth: true, tile_v: 2.0, ..PrismOpts::default() };
    prism(&mut flagstaff, tex::SPAR, foot, top, 0.09, 0.05, 6, o);
    StandingRigging {
        main_shrouds: shrouds(Mast::Main),
        fore_shrouds: shrouds(Mast::Fore),
        stays: stays.finish(),
        backstays: backstays.finish(),
        flagstaff: flagstaff.finish(),
    }
}
