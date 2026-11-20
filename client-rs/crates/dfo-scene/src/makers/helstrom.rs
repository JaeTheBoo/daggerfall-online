//! Helstrom's landmarks (`src/world/capitalHelstrom.js`, its measures and the Hist's stones from `src/world/capitalPlans.js`
//! HELSTROM and histStones): the Great Xanmeer, the Hist on its isle, the boardwalks over the canal and the palisade
//! with its watchtowers. Metres from Helstrom's anchor on its ground, +z south.

use super::js::{cos, hypot, sin, PI};
use super::meshkit::{MeshBuilder, Tex, V3};
use super::mournhold::BLOCK_M;
use super::paint::art;
use super::shapes::{blob, cap_art, hall, jitter, limb, pyramid, wall_run, Blob};

/// CAPITAL_MODELS xanmeer, hist, helstromWalks, palisade.
pub const XANMEER: u32 = 910160;
pub const HIST: u32 = 910161;
pub const WALKS: u32 = 910162;
pub const PALISADE: u32 = 910163;

const MOSS: Tex = cap_art(art::MOSS_STONE);
const BARK: Tex = cap_art(art::BARK);
const LEAVES: Tex = cap_art(art::LEAVES);
const GOLD: Tex = cap_art(art::GOLD);
const TIMBER: Tex = cap_art(art::TIMBER);
const DARK: Tex = cap_art(art::DARK);

// src/world/capitalPlans.js HELSTROM.
const TIERS: [f64; 5] = [84.0, 68.0, 52.0, 36.0, 20.0];
const TIER_H: f64 = 6.0;
const SHRINE: f64 = 14.0;
const SHRINE_H: f64 = 8.0;
const STAIR: f64 = 8.0;
const HIST_X: f64 = -0.5 * BLOCK_M;
const HIST_Z: f64 = 1.5 * BLOCK_M;
const HIST_R: f64 = 9.0;
const HIST_H: f64 = 64.0;
const CROWN: f64 = 30.0;
const STONES: u32 = 8;
const STONE_R: f64 = 27.0;
const STONE_W: f64 = 2.4;
const STONE_H: f64 = 6.0;
const CANAL_Z0: f64 = BLOCK_M;
const CANAL_Z1: f64 = 2.0 * BLOCK_M;
const WALK_XS: [f64; 2] = [-1.5 * BLOCK_M, 1.5 * BLOCK_M];
const WALK_W: f64 = 6.0;
const WALK_DECK: f64 = 0.8;
const WEST: f64 = -327.2;
const EAST: f64 = 327.2;
const NORTH: f64 = -224.8;
const SOUTH: f64 = 429.6;
const WALL_H: f64 = 6.0;
const GATE: f64 = 10.0;
const TOOTH: f64 = 0.8;
const TOWER: f64 = 6.0;
const TOWER_H: f64 = 12.0;

/// The Great Xanmeer: its tiers, a stair up each face, the shrine on its top under a pyramid, dark doorways all round.
pub fn build_xanmeer() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let top = TIERS.len() as f64 * TIER_H;
    for (i, &s) in TIERS.iter().enumerate() {
        let y0 = if i == 0 { -3.0 } else { i as f64 * TIER_H };
        hall(&mut mb, MOSS, 0.0, 0.0, s, s, y0, (i + 1) as f64 * TIER_H, 0.15);
    }
    let (base, inner, w) = (TIERS[0] / 2.0, TIERS[TIERS.len() - 1] / 2.0, STAIR / 2.0);
    for [ux, uz] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
        let p = |along: f64, side: f64, y: f64| [ux * along + uz * side, y, uz * along + ux * side];
        let (a, b, c, d) = (p(base + 6.0, -w, 0.0), p(base + 6.0, w, 0.0), p(inner, w, top), p(inner, -w, top));
        let run = hypot(&[base + 6.0 - inner, top]);
        let n = [(ux * top) / run, (base + 6.0 - inner) / run, (uz * top) / run];
        mb.quad_uv(MOSS, a, b, c, d, n, [[0.0, 0.0], [1.0, 0.0], [1.0, -run / 4.0], [0.0, -run / 4.0]]);
    }
    hall(&mut mb, MOSS, 0.0, 0.0, SHRINE, SHRINE, top, top + SHRINE_H, 0.2);
    pyramid(&mut mb, MOSS, 0.0, 0.0, SHRINE + 2.0, SHRINE + 2.0, top + SHRINE_H, SHRINE * 0.6);
    for [nx, nz] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
        let e = SHRINE / 2.0 + 0.05;
        let (x, z, tx, tz) = (nx * e, nz * e, -nz, nx);
        mb.quad(
            DARK,
            [x - tx * 1.6, top, z - tz * 1.6],
            [x + tx * 1.6, top, z + tz * 1.6],
            [x + tx * 1.6, top + 4.5, z + tz * 1.6],
            [x - tx * 1.6, top + 4.5, z - tz * 1.6],
            [nx, 0.0, nz],
        );
    }
    mb
}

/// The Hist's standing stones round it on its isle.
pub fn hist_stones() -> Vec<[f64; 2]> {
    (0..STONES)
        .map(|i| {
            let a = ((i as f64 + 0.5) / STONES as f64) * PI * 2.0;
            [HIST_X + cos(a) * STONE_R, HIST_Z + sin(a) * STONE_R]
        })
        .collect()
}

/// The Hist: its trunk twisting up from its roots, its boughs, its crown, the sap gilt on its bark, its stones.
pub fn build_hist() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let seg = 4;
    let pts: Vec<V3> = (0..=seg)
        .map(|i| {
            let t = i as f64 / seg as f64;
            let a = t * PI * 1.5;
            [HIST_X + cos(a) * 3.0 * t, -1.0 + HIST_H * t, HIST_Z + sin(a) * 3.0 * t]
        })
        .collect();
    let sf = seg as f64;
    for i in 0..seg {
        let (r0, r1) = (HIST_R * (1.0 - (i as f64 / sf) * 0.55), HIST_R * (1.0 - ((i + 1) as f64 / sf) * 0.55));
        limb(&mut mb, BARK, pts[i], pts[i + 1], r0, r1, 10, 6.0);
    }
    for i in 0..5 {
        let a = (i as f64 / 5.0) * PI * 2.0 + 0.4;
        let (c, s) = (cos(a), sin(a));
        let p = [HIST_X + c * 1.5, -1.0, HIST_Z + s * 1.5];
        let q = [HIST_X + c * (HIST_R + 7.0), -1.5, HIST_Z + s * (HIST_R + 7.0)];
        limb(&mut mb, BARK, p, q, HIST_R * 0.45, 0.8, 6, 6.0);
    }
    let top = pts[seg];
    let mut tips = Vec::new();
    for i in 0..6 {
        let a = (i as f64 / 6.0) * PI * 2.0;
        let (c, s) = (cos(a), sin(a));
        let r = 12.0 + jitter(&[0xe01, i]) * 8.0;
        let tip = [top[0] + c * r, top[1] + 4.0 + jitter(&[0xe02, i]) * 6.0, top[2] + s * r];
        limb(&mut mb, BARK, [top[0], top[1] - 4.0, top[2]], tip, HIST_R * 0.35, 0.6, 6, 6.0);
        tips.push(tip);
    }
    for (i, [x, y, z]) in tips.into_iter().enumerate() {
        let o = Blob { seed: 0xe10 + i as i32, ..Blob::default() };
        blob(&mut mb, LEAVES, x, y + 3.0, z, CROWN * 0.55, CROWN * 0.32, CROWN * 0.55, o);
    }
    let o = Blob { seed: 0xe20, n: 12, ..Blob::default() };
    blob(&mut mb, LEAVES, top[0], top[1] + 8.0, top[2], CROWN, CROWN * 0.45, CROWN, o);
    for i in 0..9 {
        let t = 0.15 + 0.7 * jitter(&[0xe30, i]);
        let a = jitter(&[0xe31, i]) * PI * 2.0;
        let p = pts[(seg - 1).min((t * sf).floor() as usize)];
        let r = HIST_R * (1.0 - t * 0.55) + 0.2;
        let o = Blob { n: 6, rings: 4, rough: 0.1, seed: 0xe40 + i };
        blob(&mut mb, GOLD, p[0] + cos(a) * r, -1.0 + HIST_H * t, p[2] + sin(a) * r, 0.9, 1.6, 0.9, o);
    }
    for [x, z] in hist_stones() {
        hall(&mut mb, MOSS, x, z, STONE_W, STONE_W, -1.0, STONE_H, 0.25);
        hall(&mut mb, MOSS, x, z, STONE_W + 0.8, STONE_W + 0.8, STONE_H, STONE_H + 0.7, 0.25);
    }
    mb
}

/// The boardwalks: timber decks over the canal on their posts, a rail either side.
pub fn build_walks() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (len, zc) = (CANAL_Z1 - CANAL_Z0 + 1.0, (CANAL_Z0 + CANAL_Z1) / 2.0);
    for x in WALK_XS {
        hall(&mut mb, TIMBER, x, zc, WALK_W, len, WALK_DECK - 0.35, WALK_DECK, 0.5);
        let mut z = CANAL_Z0 + 2.0;
        while z < CANAL_Z1 {
            for s in [1.0, -1.0] {
                let c = [x + s * (WALK_W / 2.0 - 0.3), (WALK_DECK - 3.0) / 2.0, z];
                mb.box_(TIMBER, c, [0.5, WALK_DECK + 3.0, 0.5], 0.5);
            }
            z += 7.0;
        }
        for s in [1.0, -1.0] {
            mb.box_(TIMBER, [x + s * (WALK_W / 2.0 - 0.15), WALK_DECK + 0.95, zc], [0.2, 0.2, len], 0.5);
        }
    }
    mb
}

/// The palisade's corners, in the order whose runs face their teeth out.
pub fn helstrom_corners() -> [[f64; 2]; 4] {
    [[EAST, NORTH], [WEST, NORTH], [WEST, SOUTH], [EAST, SOUTH]]
}

/// The palisade's openings: [side, distance along it, width] - the two gates and the canal's two crossings.
pub fn helstrom_openings() -> [(usize, f64, f64); 4] {
    let ns = SOUTH - NORTH;
    let mid = (CANAL_Z0 + CANAL_Z1) / 2.0 - NORTH;
    [(0, EAST, GATE), (2, -WEST, GATE), (1, mid, CANAL_Z1 - CANAL_Z0), (3, ns - mid, CANAL_Z1 - CANAL_Z0)]
}

/// The palisade: a wall of logs, its top sharpened on both faces, broken for its gates and the canal; a watchtower on
/// stilts at each corner.
pub fn build_palisade() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let c = helstrom_corners();
    let open = helstrom_openings();
    for i in 0..4 {
        let (p, q) = (c[i], c[(i + 1) % 4]);
        let len = hypot(&[q[0] - p[0], q[1] - p[1]]);
        let (ux, uz) = ((q[0] - p[0]) / len, (q[1] - p[1]) / len);
        let mut gaps: Vec<[f64; 2]> =
            open.iter().filter(|o| o.0 == i).map(|&(_, at, w)| [at - w / 2.0, at + w / 2.0]).collect();
        dfo_js::sort_by(&mut gaps, |a, b| a[0] - b[0]);
        gaps.push([len, len]);
        let mut s0 = 0.0f64;
        for [g0, g1] in gaps {
            if g0 > s0 {
                let a = [p[0] + ux * s0, p[1] + uz * s0];
                let b = [p[0] + ux * g0, p[1] + uz * g0];
                wall_run(&mut mb, TIMBER, a, b, 0.8, WALL_H, 1.5, 3.0);
                let (nx, nz) = (-uz, ux);
                let mut t = s0;
                while t + TOOTH <= g0 {
                    for side in [1.0, -1.0] {
                        let x0 = p[0] + ux * t + nx * 0.4 * side;
                        let z0 = p[1] + uz * t + nz * 0.4 * side;
                        let (x1, z1) = (x0 + ux * TOOTH, z0 + uz * TOOTH);
                        let l = hypot(&[1.0, 0.3]);
                        mb.tri(
                            TIMBER,
                            [x0, WALL_H, z0],
                            [x1, WALL_H, z1],
                            [(x0 + x1) / 2.0 - nx * 0.4 * side, WALL_H + 1.2, (z0 + z1) / 2.0 - nz * 0.4 * side],
                            [(nx * side) / l, 0.3 / l, (nz * side) / l],
                        );
                    }
                    t += TOOTH;
                }
            }
            s0 = s0.max(g1);
        }
    }
    for [x, z] in c {
        let s = TOWER / 2.0 - 0.4;
        let posts = [[-s, -s], [s, -s], [-s, s], [s, s]];
        for [dx, dz] in posts {
            mb.box_(TIMBER, [x + dx, (TOWER_H - 3.0) / 2.0, z + dz], [0.6, TOWER_H + 3.0, 0.6], 0.5);
        }
        hall(&mut mb, TIMBER, x, z, TOWER, TOWER, TOWER_H - 0.5, TOWER_H, 0.5);
        hall(&mut mb, TIMBER, x, z, TOWER, TOWER, TOWER_H, TOWER_H + 1.2, 0.5);
        pyramid(&mut mb, TIMBER, x, z, TOWER + 1.6, TOWER + 1.6, TOWER_H + 3.4, 3.5);
        for [dx, dz] in posts {
            mb.box_(TIMBER, [x + dx, TOWER_H + 2.3, z + dz], [0.4, 2.2, 0.4], 0.5);
        }
    }
    mb
}

/// A landmark by its model id.
pub fn build(id: u32) -> Option<MeshBuilder> {
    Some(match id {
        XANMEER => build_xanmeer(),
        HIST => build_hist(),
        WALKS => build_walks(),
        PALISADE => build_palisade(),
        _ => return None,
    })
}
