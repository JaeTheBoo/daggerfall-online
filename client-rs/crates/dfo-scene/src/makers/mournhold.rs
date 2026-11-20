//! Mournhold's landmarks (`src/world/capitalMournhold.js`, its measures and tree sites from `src/world/capitalPlans.js`
//! MOURNHOLD and mournholdTreeSites): Plaza Brindisi Dorom and its statue, the High Fane, the Royal Palace, the Great
//! Bazaar, the walls and the gardens' trees.

use super::js::{cos, round, sin, PI};
use super::meshkit::{translated, MeshBuilder, Tex, V3};
use super::paint::{art, urban_art, URBAN_ARCHIVE};
use super::shapes::{
    blob, cap, cap_art, dark_door, dome, framed, gated_run, hall, ledge0, limb_n, outward, ring, robed_figure, taper,
    vr, vru, wall_run, Blob, Taper,
};
use super::trees::{cards, column, mass, tree_rng, tube, within, Cards, Column, Mass, Tube};
use crate::dungeon::hash32;
use crate::GLOBAL_SCALE;

/// src/world/blockHash.js BLOCK_M: a block's side, metres.
pub const BLOCK_M: f64 = 4096.0 * GLOBAL_SCALE;

const OCHRE_ASHLAR: Tex = [URBAN_ARCHIVE, urban_art::OCHRE_ASHLAR];
const OCHRE: Tex = cap_art(art::OCHRE);
const BRONZE: Tex = cap_art(art::BRONZE);
const GOLD: Tex = cap_art(art::GOLD);
const CLOTH: Tex = cap_art(art::CLOTH);
const MARBLE: Tex = cap_art(art::MARBLE);
const DARK: Tex = cap_art(art::DARK);
const TIMBER: Tex = cap_art(art::TIMBER);
const BLUE: Tex = cap_art(art::BLUE_SLATE);
const MH_BARK: Tex = cap_art(art::MH_BARK);
const MH_LEAVES: Tex = cap_art(art::MH_LEAVES);
const MH_SPRAY: Tex = cap_art(art::MH_SPRAY);
const BED: Tex = cap_art(art::PLANTER_BED);

// src/world/capitalPlans.js MOURNHOLD: metres from the city's anchor, x east, z south.
const PLAZA_X: f64 = 0.0;
const PLAZA_Z: f64 = 2.0 * BLOCK_M;
const PLAZA_R: f64 = 70.0;
const PLAZA_RING: f64 = 1.1;
const PLAZA_GATE: f64 = 8.0;
const STATUE_BASE: f64 = 17.0;
const STATUE_PLINTH: f64 = 12.0;
const STATUE_PLINTH_H: f64 = 5.0;
const ALMALEXIA: f64 = 10.0;
const DAGON: f64 = 13.0;

/// A round tower of ochre under a bronze onion dome (the wall's, the palace's).
pub fn domed_tower(mb: &mut MeshBuilder, x: f64, z: f64, r: f64, h: f64) {
    let (y, wall, roof) = (0.0, OCHRE, BRONZE);
    translated(mb, x, y, z, |mb| {
        taper(mb, wall, 12, r, -3.0, r, h, vru(6.0, 2.0));
        ledge0(mb, wall, 12, r + 0.5, r - 0.2, h, h + 1.2);
    });
    dome(mb, roof, x, y + h + 1.2, z, r + 0.2, r * 0.9, 12, 5, 0.25);
    translated(mb, x, y + h + 1.2 + r * 0.9 - 0.2, z, |mb| taper(mb, GOLD, 6, 0.35, 0.0, 0.02, 2.2, vr(1.0)));
}

fn blob0(seed: i32, n: u32, rings: u32) -> Blob {
    Blob { n, rings, rough: 0.0, seed }
}

/// Mehrunes Dagon, `h` tall from `y` at (x, z) facing `face`.
#[allow(clippy::too_many_arguments)]
pub fn dagon_figure(mb: &mut MeshBuilder, tex: Tex, x: f64, z: f64, y: f64, h: f64, face: [f64; 2]) {
    let p = framed(x, z, face);
    let k = h / 13.0;
    for side in [1.0, -1.0] {
        let hip = p(-0.3 * k, side * 0.9 * k, y + 5.6 * k);
        limb_n(mb, tex, hip, p(side * 0.6 * k, side * 1.6 * k, y), 1.0 * k, 0.7 * k, 8);
    }
    let hip = p(0.0, 0.0, y + 5.6 * k);
    let chest = p(1.1 * k, 0.0, y + 9.6 * k);
    limb_n(mb, tex, hip, chest, 1.5 * k, 2.2 * k, 10);
    blob(mb, tex, chest[0], chest[1], chest[2], 2.2 * k, 1.4 * k, 2.2 * k, blob0(0xda6, 10, 5));
    let head = p(1.6 * k, 0.0, y + 11.6 * k);
    blob(mb, tex, head[0], head[1], head[2], 0.95 * k, 1.05 * k, 0.95 * k, blob0(0xda7, 8, 5));
    for side in [1.0, -1.0] {
        let root = p(1.5 * k, side * 0.6 * k, y + 12.2 * k);
        let bend = p(0.9 * k, side * 1.3 * k, y + 13.4 * k);
        limb_n(mb, tex, root, bend, 0.32 * k, 0.2 * k, 6);
        limb_n(mb, tex, bend, p(-0.2 * k, side * 1.5 * k, y + 13.9 * k), 0.2 * k, 0.03 * k, 6);
    }
    let axe_hand = p(1.6 * k, 2.6 * k, y + 14.2 * k);
    limb_n(mb, tex, p(1.0 * k, 2.0 * k, y + 10.4 * k), axe_hand, 0.55 * k, 0.4 * k, 6);
    limb_n(mb, tex, p(0.6 * k, 2.6 * k, y + 12.4 * k), p(3.2 * k, 2.6 * k, y + 16.4 * k), 0.16 * k, 0.16 * k, 6);
    let axe = p(2.9 * k, 2.6 * k, y + 15.8 * k);
    blob(mb, tex, axe[0], axe[1], axe[2], 1.1 * k, 0.9 * k, 0.18 * k, blob0(0xda8, 8, 4));
    limb_n(mb, tex, p(1.0 * k, -2.0 * k, y + 10.4 * k), p(3.4 * k, -2.1 * k, y + 9.6 * k), 0.55 * k, 0.4 * k, 6);
    for side in [1.0, -1.0] {
        let (a, b) = (p(0.9 * k, side * 1.6 * k, y + 8.4 * k), p(3.0 * k, side * 1.2 * k, y + 7.2 * k));
        limb_n(mb, tex, a, b, 0.45 * k, 0.32 * k, 6);
    }
}

/// buildMournholdPlaza: the garden's ring wall open on its four axes, the statue of Almalexia and Dagon.
pub fn plaza() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let half = libm::asin((PLAZA_GATE / 2.0 + 0.2) / PLAZA_R);
    let n = 48;
    for i in 0..n {
        let mut s = (i as f64 / n as f64) * PI * 2.0;
        let mut e = ((i + 1) as f64 / n as f64) * PI * 2.0;
        let mut skip = false;
        for ga in [0.0, PI / 2.0, PI, 1.5 * PI, 2.0 * PI] {
            if s >= ga - half && e <= ga + half {
                skip = true;
            } else if s < ga + half && s > ga - half {
                s = ga + half;
            } else if e > ga - half && e < ga + half {
                e = ga - half;
            }
        }
        if skip || e <= s {
            continue;
        }
        let a = [PLAZA_X + cos(s) * PLAZA_R, PLAZA_Z + sin(s) * PLAZA_R];
        let b = [PLAZA_X + cos(e) * PLAZA_R, PLAZA_Z + sin(e) * PLAZA_R];
        wall_run(&mut mb, MARBLE, a, b, 1.2, PLAZA_RING, 1.0, 2.0);
    }
    let y = STATUE_PLINTH_H;
    hall(&mut mb, MARBLE, PLAZA_X, PLAZA_Z, STATUE_BASE, STATUE_BASE, -1.0, 1.4, 0.25);
    hall(&mut mb, MARBLE, PLAZA_X, PLAZA_Z, STATUE_PLINTH, STATUE_PLINTH, 1.4, y, 0.25);
    dagon_figure(&mut mb, BRONZE, PLAZA_X - 3.0, PLAZA_Z, y, DAGON, [1.0, 0.0]);
    robed_figure(&mut mb, BRONZE, PLAZA_X + 3.2, PLAZA_Z, y, ALMALEXIA, [-1.0, 0.0], 1);
    let k = ALMALEXIA / 6.5;
    let hand = [PLAZA_X + 3.2 - 0.2 * k, y + 7.4 * k, PLAZA_Z - 1.0 * k];
    limb_n(&mut mb, GOLD, hand, [PLAZA_X + 3.2 - 2.4 * k, y + 9.2 * k, PLAZA_Z - 1.1 * k], 0.14 * k, 0.03 * k, 4);
    mb
}

/// buildHighFane: the temple on its plinth, its drum and dome, its pavilions and porch; the courtyard's pools and
/// braziers.
pub fn high_fane() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (fx, fz, plinth, y0) = (0.0, -2.0 * BLOCK_M, 72.0, 5.0);
    let (drum_r, drum_h, dome_h, pavilion, pav_r, pav_h, porch) = (25.0, 22.0, 24.0, 25.0, 8.0, 15.0, 14.0);
    let mb_ = &mut mb;
    hall(mb_, OCHRE, fx, fz, plinth, plinth, -3.0, y0, 0.2);
    translated(mb_, fx, 0.0, fz, |mb| {
        taper(mb, OCHRE, 16, drum_r, y0, drum_r, y0 + drum_h, vru(6.0, 3.0));
        ledge0(mb, GOLD, 16, drum_r + 0.6, drum_r, y0 + drum_h - 1.0, y0 + drum_h);
    });
    let crown = y0 + drum_h;
    dome(mb_, BRONZE, fx, crown, fz, drum_r, dome_h, 16, 7, 0.0);
    translated(mb_, fx, crown + dome_h - 0.3, fz, |mb| {
        taper(mb, GOLD, 8, 2.6, 0.0, 2.6, 4.0, vr(2.0));
        taper(mb, GOLD, 8, 2.8, 4.0, 0.05, 10.0, vr(3.0));
    });
    for sx in [1.0, -1.0] {
        for sz in [1.0, -1.0] {
            let (px, pz) = (fx + sx * pavilion, fz + sz * pavilion);
            translated(mb_, px, 0.0, pz, |mb| taper(mb, OCHRE, 12, pav_r, y0, pav_r, y0 + pav_h, vr(6.0)));
            dome(mb_, BRONZE, px, y0 + pav_h, pz, pav_r, pav_r, 12, 5, 0.0);
        }
    }
    let pz = fz + plinth / 2.0 + porch / 2.0;
    hall(mb_, OCHRE, fx, pz, porch * 0.9, porch, -3.0, y0 + 9.0, 0.2);
    dark_door(mb_, DARK, fx, pz + porch / 2.0, 4.5, 7.0, [0.0, 1.0], y0);
    let (z0, z1, pool_w) = (-152.0, -112.0, 16.0);
    for px in [-55.0, 55.0] {
        for [cx, cz, w, d] in [
            [px, z0, pool_w + 1.0, 1.0],
            [px, z1, pool_w + 1.0, 1.0],
            [px - pool_w / 2.0, (z0 + z1) / 2.0, 1.0, z1 - z0 + 1.0],
            [px + pool_w / 2.0, (z0 + z1) / 2.0, 1.0, z1 - z0 + 1.0],
        ] {
            hall(mb_, MARBLE, cx, cz, w, d, -0.5, 0.7, 0.5);
        }
        let (l, r) = (px - pool_w / 2.0, px + pool_w / 2.0);
        mb_.quad(BLUE, [l, 0.35, z0], [r, 0.35, z0], [r, 0.35, z1], [l, 0.35, z1], [0.0, 1.0, 0.0]);
    }
    let brazier_h = 6.0;
    for bx in [-22.0, 22.0] {
        for bz in [-150.0, -118.0] {
            translated(mb_, bx, 0.0, bz, |mb| {
                taper(mb, MARBLE, 8, 0.8, -0.5, 0.55, brazier_h, vr(2.0));
                taper(mb, BRONZE, 8, 0.55, brazier_h, 1.4, brazier_h + 1.0, vr(1.0));
            });
            let o = Blob { n: 6, rings: 4, rough: 0.2, seed: (0xf1 as f64 + bx + bz) as i32 };
            blob(mb_, GOLD, bx, brazier_h + 1.4, bz, 0.9, 1.1, 0.9, o);
        }
    }
    mb
}

/// buildMournholdPalace: its ochre block under a gilt cornice, three domes, four domed towers, its two doors.
pub fn palace() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (px, pz, w, d, h, dome_r, side_r, tower, tower_h) = (0.0, 0.0, 84.0, 56.0, 18.0, 12.0, 8.0, 4.5, 34.0);
    hall(&mut mb, OCHRE_ASHLAR, px, pz, w, d, -3.0, h, 0.2);
    translated(&mut mb, px, h - 1.0, pz, |mb| mb.box_(GOLD, [0.0, 0.5, 0.0], [w + 0.8, 1.0, d + 0.8], 0.5));
    for (dx, r) in [(0.0, dome_r), (-w / 3.0, side_r), (w / 3.0, side_r)] {
        translated(&mut mb, px + dx, 0.0, pz, |mb| taper(mb, OCHRE, 16, r, h, r, h + 3.0, vr(3.0)));
        dome(&mut mb, BRONZE, px + dx, h + 3.0, pz, r, r, 16, 6, 0.2);
    }
    for sx in [1.0, -1.0] {
        for sz in [1.0, -1.0] {
            domed_tower(&mut mb, px + sx * (w / 2.0 - tower), pz + sz * (d / 2.0 + tower * 0.5), tower, tower_h);
        }
    }
    dark_door(&mut mb, DARK, px, pz + d / 2.0, 5.0, 7.5, [0.0, 1.0], 0.0);
    dark_door(&mut mb, DARK, px, pz - d / 2.0, 5.0, 7.5, [0.0, -1.0], 0.0);
    mb
}

/// buildGreatBazaar: its stalls in rows, each a cloth awning on four poles.
pub fn great_bazaar() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (bx, bz, bw, bd, cols, rows, stall, deep, poles) = (1.5 * BLOCK_M, BLOCK_M, 76.0, 186.0, 2, 7, 12.0, 8.0, 3.2);
    for c in 0..cols {
        for r in 0..rows {
            let x = bx - bw / 2.0 + ((c as f64 + 0.5) * bw) / cols as f64;
            let z = bz - bd / 2.0 + ((r as f64 + 0.5) * bd) / rows as f64;
            let (hw, hd) = (stall / 2.0, deep / 2.0);
            for [ox, oz] in [[-hw, -hd], [hw, -hd], [-hw, hd], [hw, hd]] {
                let back = if oz < 0.0 { 1.0 } else { 0.0 };
                mb.box_(TIMBER, [x + ox, poles / 2.0 + back * 0.5, z + oz], [0.25, poles + back, 0.25], 1.0);
            }
            let a = [x - hw - 0.3, poles + 1.0, z - hd - 0.3];
            let b = [x + hw + 0.3, poles + 1.0, z - hd - 0.3];
            let cc = [x + hw + 0.3, poles, z + hd + 0.3];
            let d = [x - hw - 0.3, poles, z + hd + 0.3];
            let n = outward(a, b, cc, [x, 0.0, z]);
            mb.sheet(CLOTH, a, b, cc, d, n, [[0.0, 0.0], [stall / 8.0, 0.0], [stall / 8.0, -1.0], [0.0, -1.0]]);
        }
    }
    mb
}

const WALL_HALF: f64 = 330.0;
const WALL_GATE: f64 = 10.0;
const WALL_TOWER: f64 = 6.5;
const WALL_EVERY: f64 = 110.0;

/// mournholdTowers: the wall's corners, a pair at each gate, and along each side between.
pub fn mournhold_towers() -> Vec<[f64; 2]> {
    let h = WALL_HALF;
    let g = WALL_GATE / 2.0 + WALL_TOWER + 0.5;
    let mut out = vec![[h, -h], [-h, -h], [-h, h], [h, h]];
    for [ax, az] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
        let at = |s: f64| if ax != 0.0 { [ax * h, s] } else { [s, az * h] };
        out.push(at(-g));
        out.push(at(g));
        let mut s = WALL_EVERY;
        while s < h - WALL_TOWER * 2.0 {
            out.push(at(s + g));
            out.push(at(-s - g));
            s += WALL_EVERY;
        }
    }
    out
}

/// buildMournholdWall: the square of ochre round the city, a gate in each side's middle, its domed towers.
pub fn wall() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let h = WALL_HALF;
    let c = [[h, -h], [-h, -h], [-h, h], [h, h]];
    for i in 0..4 {
        gated_run(&mut mb, OCHRE, c[i], c[(i + 1) % 4], 5.0, 13.0, h, WALL_GATE, 9.0, 3.0);
    }
    for [x, z] in mournhold_towers() {
        domed_tower(&mut mb, x, z, WALL_TOWER, 18.0);
    }
    mb
}

/// A garden tree's site.
#[derive(Clone, Copy, Debug)]
pub struct TreeSite {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub scale: f64,
    pub variant: u32,
}

/// mournholdTreeSites: the plaza's rings and allee, its corners and the Temple Courtyard's rows.
pub fn tree_sites() -> Vec<TreeSite> {
    let (gscale, variants) = ([0.9, 1.12], 4);
    let mut out = Vec::new();
    let mut put = |x: f64, z: f64| {
        let h = hash32(&[0x3a6e, round(x * 4.0) as i64 as u32, round(z * 4.0) as i64 as u32, 11]);
        out.push(TreeSite {
            x,
            z,
            yaw: ((h & 1023) as f64 / 1024.0) * PI * 2.0,
            scale: gscale[0] + (gscale[1] - gscale[0]) * (((h >> 10) & 1023) as f64 / 1023.0),
            variant: (h >> 20) % variants,
        });
    };
    for (r, n, first) in [(32.0, 8, 22.5), (54.0, 12, 15.0)] {
        for i in 0..n {
            let a = ((first + (i as f64 * 360.0) / n as f64) * PI) / 180.0;
            put(PLAZA_X + cos(a) * r, PLAZA_Z + sin(a) * r);
        }
    }
    let (ar, off) = (86.0, 9.0);
    for [ax, az] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
        for side in [1.0, -1.0] {
            put(PLAZA_X + ax * ar + az * side * off, PLAZA_Z + az * ar + ax * side * off);
        }
    }
    let corners = 118.0;
    for [sx, sz] in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]] {
        put(PLAZA_X + (sx * corners) / std::f64::consts::SQRT_2, PLAZA_Z + (sz * corners) / std::f64::consts::SQRT_2);
    }
    let half = 16.0 / 2.0;
    for px in [-55.0, 55.0] {
        for o in [-14.0f64, 14.0] {
            for z in [-146.0, -132.0, -118.0] {
                put(px + o.signum() * (half + o.abs() - 2.0), z);
            }
        }
    }
    out
}

/// SPRAY_FLOOR: the lowest a tree's spray hangs over the ground.
pub const SPRAY_FLOOR: f64 = 2.8;

/// A mass of a tree's leaves at c and its `n` crossed sprays.
fn leaves(mb: &mut MeshBuilder, c: V3, rad: f64, k: u32, detail: u32, n: u32) {
    let m = Mass { c, r: rad, squash: 0.86, under: 0.72, push: 0.16, seed: 0x5a50 + k * 131 };
    let m = mass(mb, MH_LEAVES, m, detail);
    let keep = |corners: &[V3; 4]| corners.iter().all(|p| p[1] >= SPRAY_FLOOR);
    let o = Cards { n, size: [3.4, 4.4], elev: [-0.95, 1.05], crossed: true, keep: Some(&keep), ..Cards::default() };
    cards(mb, MH_SPRAY, &m, &o);
}

/// mournholdGardenTree: its planter, its trunk to its fork, its limbs and twigs, its crown.
pub fn garden_tree(mb: &mut MeshBuilder, site: TreeSite) {
    let TreeSite { x, z, yaw, scale, variant } = site;
    let mut r = tree_rng(0x3b10 + variant * 977);
    let (c, s) = (cos(yaw), sin(yaw));
    let w = |p: V3| [x + (c * p[0] - s * p[2]) * scale, p[1] * scale, z + (s * p[0] + c * p[2]) * scale];
    let (pr, ph) = (2.3 * scale, 0.75);
    translated(mb, x, 0.0, z, |mb| {
        let ph8 = PI / 8.0;
        taper(mb, OCHRE, 8, pr, -0.5, pr, ph, Taper { phase: ph8, v_repeat: 1.25, ..Taper::default() });
        let coping = Taper { phase: ph8, v_repeat: 0.18, ..Taper::default() };
        taper(mb, MARBLE, 8, pr + 0.15, ph, pr + 0.15, ph + 0.18, coping);
        ring(mb, MARBLE, 8, pr - 0.42, pr + 0.15, ph + 0.18, ph8, None);
        for i in 0..8 {
            let a0 = ph8 + (i as f64 / 8.0) * PI * 2.0;
            let a1 = ph8 + ((i + 1) as f64 / 8.0) * PI * 2.0;
            let am = (a0 + a1) / 2.0;
            let ri = pr - 0.42;
            mb.quad(
                OCHRE,
                [cos(a0) * ri, ph - 0.16, sin(a0) * ri],
                [cos(a1) * ri, ph - 0.16, sin(a1) * ri],
                [cos(a1) * ri, ph + 0.18, sin(a1) * ri],
                [cos(a0) * ri, ph + 0.18, sin(a0) * ri],
                [-cos(am), 0.0, -sin(am)],
            );
        }
        cap(mb, BED, 8, pr - 0.42, ph - 0.16, 1.0, ph8);
    });
    let height = within(&mut r, [9.0, 11.0]);
    let fork = height * within(&mut r, [0.32, 0.4]);
    let lean0 = within(&mut r, [-0.35, 0.35]);
    let lean = [lean0, within(&mut r, [-0.35, 0.35])];
    let axis_at = |y: f64| {
        let k = libm::pow(y / fork, 2.0);
        [lean[0] * k, y, lean[1] * k]
    };
    let trunk = [[0.4, 0.5], [1.1, 0.4], [fork * 0.6, 0.35], [fork, 0.31]];
    let levels: Vec<[f64; 2]> = trunk.iter().map(|&[y, rad]| [y * scale, rad * scale]).collect();
    let flute = |i: u32, _y: f64| 1.0 + 0.04 * sin(i as f64 * 2.3 + variant as f64);
    let axis = |y: f64| {
        let p = w(axis_at(y / scale));
        [p[0], p[2]]
    };
    column(mb, MH_BARK, &levels, &Column { sides: 7, flute: &flute, twist: 0.0, axis: &axis, crown: 0.0 });
    let [fx, _, fz] = axis_at(fork);
    let n = 3;
    let a0 = r() * PI * 2.0;
    let crown_r = height * 0.27;
    for i in 0..n {
        let a = a0 + (i as f64 / n as f64) * PI * 2.0 + within(&mut r, [-0.25, 0.25]);
        let el = within(&mut r, [0.62, 0.95]);
        let len = within(&mut r, [0.36, 0.46]) * height;
        let d = [cos(a) * cos(el), sin(el), sin(a) * cos(el)];
        let at = |t: f64, sag: f64| [fx + d[0] * len * t, fork + d[1] * len * t - sag, fz + d[2] * len * t];
        let limb = [w([fx, fork - 0.3, fz]), w(at(0.35, len * 0.05)), w(at(0.7, len * 0.02)), w(at(1.0, 0.0))];
        tube(mb, MH_BARK, &limb, 0.23 * scale, 0.08 * scale, Tube { sides: 5, segs: 3, tip: 0.2 });
        let t0 = at(within(&mut r, [0.5, 0.62]), 0.0);
        let ta = a + if r() < 0.5 { 0.75 } else { -0.75 };
        let tl = len * 0.42;
        let tt = |u: f64, h: f64| [t0[0] + cos(ta) * tl * u, t0[1] + tl * h, t0[2] + sin(ta) * tl * u];
        let twig_path = [w(t0), w(tt(0.4, 0.15)), w(tt(0.75, 0.4)), w(tt(1.0, 0.55))];
        tube(mb, MH_BARK, &twig_path, 0.1 * scale, 0.04 * scale, Tube { sides: 4, segs: 2, tip: 0.1 });
        let (end, twig) = (at(1.0, 0.0), tt(1.0, 0.55));
        let rad = crown_r * within(&mut r, [0.82, 1.0]) * scale;
        leaves(mb, w([end[0], end[1] + 0.6, end[2]]), rad, variant * 8 + i, 1, 7);
        let rad = crown_r * within(&mut r, [0.58, 0.72]) * scale;
        leaves(mb, w([twig[0], twig[1] + 0.4, twig[2]]), rad, variant * 8 + i + 4, 0, 4);
    }
    let rad = crown_r * within(&mut r, [0.95, 1.1]) * scale;
    leaves(mb, w([fx, height - crown_r * 0.7, fz]), rad, variant * 8 + 7, 1, 9);
}

/// buildMournholdGardens: every tree on its site.
pub fn gardens() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    for site in tree_sites() {
        garden_tree(&mut mb, site);
    }
    mb
}

/// Mournhold's landmark models by id (CAPITAL_MODELS), as the model door builds them.
pub fn build(id: u32) -> Option<MeshBuilder> {
    Some(match id {
        910120 => plaza(),
        910121 => high_fane(),
        910122 => palace(),
        910123 => great_bazaar(),
        910124 => wall(),
        910125 => gardens(),
        _ => return None,
    })
}
