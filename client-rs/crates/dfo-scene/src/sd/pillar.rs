//! src/world/superDungeon/sdPillarModel.js: the arena's four pillars dressed - square clock-tower columns of dark basalt banded in brass, every
//! face inside the law's square: plinth, chamfered shaft, bands, conduits, collar, clock stage, cornice, an open
//! lantern and its cap - with the sixteen dials' places and the four lanterns' flames.
#![allow(clippy::needless_range_loop)] // the loops mirror the JS index for index

use super::{realm_to_dungeon, Faces, SD_ARENA, SD_PILLAR_H, SD_PILLAR_R, SD_PILLAR_W, V3};
use crate::makers::js::{cos, sin, PI};
use crate::mesh::js_hypot;

/// SD_PILLAR_LOOK's heights and half-widths (m).
pub mod look {
    use super::{SD_PILLAR_H, SD_PILLAR_W};
    pub const PLINTH: (f64, f64) = (0.45, SD_PILLAR_W / 2.0); // y1, w
    pub const PLINTH_BAND: (f64, f64) = (0.58, SD_PILLAR_W / 2.0 - 0.02);
    pub const SHAFT: (f64, f64, f64) = (10.0, 0.68, 0.14); // y1, w, chamfer
    pub const BANDS: [f64; 3] = [3.4, 6.5, 9.4];
    pub const BAND: (f64, f64) = (0.2, 0.73); // h, w
    pub const CONDUIT: (f64, f64, usize) = (0.64, 0.045, 6); // at, r, sides
    pub const COLLAR: (f64, f64) = (10.2, 0.74);
    pub const STEP: (f64, f64) = (10.4, 0.78);
    pub const CLOCK: (f64, f64) = (12.2, 0.78);
    pub const CORNICE: (f64, f64) = (12.35, SD_PILLAR_W / 2.0);
    pub const LANTERN: (f64, f64) = (13.5, 0.12); // y1, stem
    pub const ROOF: (f64, f64) = (13.75, SD_PILLAR_W / 2.0 - 0.02);
    pub const CAP: (f64, f64) = (SD_PILLAR_H, SD_PILLAR_W / 2.0);
}
/// SD_PILLAR_DIAL: centre height, radius, lift.
pub const SD_PILLAR_DIAL: (f64, f64, f64) = (11.3, 0.66, 0.01);
/// SD_LANTERN.
pub mod lantern {
    pub const W: f64 = 0.3;
    pub const Y0: f64 = 12.43;
    pub const Y1: f64 = 13.3;
    pub const BAR: f64 = 0.025;
    pub const PLATE: f64 = 0.08;
    pub const FLAME_Y: f64 = 12.86;
}

/// pillarCentre: pillar `k`'s centre (x, z), the realm's frame.
pub fn pillar_centre(k: usize) -> [f64; 2] {
    let a = PI / 4.0 + (k as f64 * PI) / 2.0;
    [SD_ARENA.x + cos(a) * SD_PILLAR_R, SD_ARENA.z + sin(a) * SD_PILLAR_R]
}

fn square(w: f64) -> Vec<[f64; 2]> {
    vec![[-w, -w], [w, -w], [w, w], [-w, w]]
}

fn chamfered(w: f64, c: f64) -> Vec<[f64; 2]> {
    vec![[-w + c, -w], [w - c, -w], [w, -w + c], [w, w - c], [w - c, w], [-w + c, w], [-w, w - c], [-w, -w + c]]
}

fn diamond(w: f64) -> Vec<[f64; 2]> {
    vec![[0.0, -w], [w, 0.0], [0.0, w], [-w, 0.0]]
}

/// prism's options: the uv tile (m), its top and its underside.
#[derive(Clone, Copy)]
struct Opts {
    tile: f64,
    top: bool,
    under: bool,
}
const ALL: Opts = Opts { tile: 2.0, top: true, under: true };
const NO_UNDER: Opts = Opts { tile: 2.0, top: true, under: false };
const SIDES: Opts = Opts { tile: 2.0, top: false, under: false };

/// prism: the polygon about (px, pz) from y0 to y1 - its sides, top and underside.
#[allow(clippy::too_many_arguments)]
fn prism(f: &mut Faces, rec: u32, px: f64, pz: f64, p: &[[f64; 2]], y0: f64, y1: f64, o: Opts) {
    let c = |q: [f64; 2], y: f64| realm_to_dungeon(px + q[0], y, pz + q[1]);
    let t = o.tile;
    let mut u = 0.0;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let len = js_hypot(&[b[0] - a[0], b[1] - a[1]]);
        f.quad(
            rec,
            c(a, y0),
            c(a, y1),
            c(b, y1),
            c(b, y0),
            [u / t, -y0 / t],
            [u / t, -y1 / t],
            [(u + len) / t, -y1 / t],
            [(u + len) / t, -y0 / t],
        );
        u += len;
    }
    let cc = [0.0, 0.0];
    let cu = |q: [f64; 2]| [0.5 + q[0] / t, 0.5 + q[1] / t];
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if o.top {
            f.tri(rec, c(cc, y1), c(b, y1), c(a, y1), cu(cc), cu(b), cu(a));
        }
        if o.under {
            f.tri(rec, c(cc, y0), c(a, y0), c(b, y0), cu(cc), cu(a), cu(b));
        }
    }
}

/// pipe: a conduit of `sides`, radius r, about (px + ox, pz + oz) from y0 to y1, its sides alone.
#[allow(clippy::too_many_arguments)]
fn pipe(f: &mut Faces, rec: u32, px: f64, pz: f64, ox: f64, oz: f64, r: f64, sides: usize, y0: f64, y1: f64) {
    let mut p: Vec<[f64; 2]> = (0..sides)
        .map(|i| {
            let a = (-(i as f64) / sides as f64) * PI * 2.0;
            [ox + cos(a) * r, oz + sin(a) * r]
        })
        .collect();
    let (a, b) = (p[0], p[1]);
    let (mx, mz) = ((a[0] + b[0]) / 2.0 - ox, (a[1] + b[1]) / 2.0 - oz);
    if (b[1] - a[1]) * mx + (a[0] - b[0]) * mz < 0.0 {
        p.reverse();
    }
    prism(f, rec, px, pz, &p, y0, y1, Opts { tile: 1.0, top: false, under: false });
}

/// The pillar's two records: its basalt and its brass.
#[derive(Clone, Copy, Debug)]
pub struct PillarRecs {
    pub stone: u32,
    pub brass: u32,
}

/// pillarVisual: pillar `k` dressed, into `f` (the dungeon's frame).
pub fn pillar_visual(f: &mut Faces, k: usize, rec: PillarRecs) {
    use look as l;
    let [px, pz] = pillar_centre(k);
    prism(f, rec.stone, px, pz, &square(l::PLINTH.1), 0.0, l::PLINTH.0, NO_UNDER);
    prism(f, rec.brass, px, pz, &square(l::PLINTH_BAND.1), l::PLINTH.0, l::PLINTH_BAND.0, NO_UNDER);
    prism(f, rec.stone, px, pz, &chamfered(l::SHAFT.1, l::SHAFT.2), l::PLINTH_BAND.0, l::SHAFT.0, SIDES);
    for y in l::BANDS {
        prism(f, rec.brass, px, pz, &square(l::BAND.1), y, y + l::BAND.0, ALL);
    }
    let (at, r, sides) = l::CONDUIT;
    for [sx, sz] in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]] {
        pipe(f, rec.brass, px, pz, sx * at, sz * at, r, sides, l::PLINTH_BAND.0, l::SHAFT.0);
    }
    prism(f, rec.brass, px, pz, &square(l::COLLAR.1), l::SHAFT.0, l::COLLAR.0, ALL);
    prism(f, rec.stone, px, pz, &square(l::STEP.1), l::COLLAR.0, l::STEP.0, ALL);
    prism(f, rec.stone, px, pz, &square(l::CLOCK.1), l::STEP.0, l::CLOCK.0, NO_UNDER);
    prism(f, rec.brass, px, pz, &square(l::CORNICE.1), l::CLOCK.0, l::CORNICE.0, ALL);
    lantern_cage(f, rec.brass, px, pz);
    prism(f, rec.brass, px, pz, &square(l::LANTERN.1), lantern::Y1 + lantern::PLATE, l::LANTERN.0, SIDES);
    prism(f, rec.brass, px, pz, &square(l::ROOF.1), l::LANTERN.0, l::ROOF.0, ALL);
    prism(f, rec.brass, px, pz, &square(l::CAP.1), l::ROOF.0, l::CAP.0, ALL);
}

fn lantern_cage(f: &mut Faces, rec: u32, px: f64, pz: f64) {
    use lantern as n;
    let foot = look::CORNICE.0;
    prism(f, rec, px, pz, &diamond(n::W + 0.06), foot, n::Y0, NO_UNDER);
    for [sx, sz] in [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]] {
        let bar: Vec<[f64; 2]> = square(n::BAR).iter().map(|&[x, z]| [sx * n::W + x, sz * n::W + z]).collect();
        prism(f, rec, px, pz, &bar, n::Y0, n::Y1, SIDES);
    }
    prism(f, rec, px, pz, &diamond(n::W + 0.06), n::Y1, n::Y1 + n::PLATE, ALL);
}

/// SD_PILLAR_FACES: the four faces' ways out (x, z).
pub const SD_PILLAR_FACES: [[f64; 2]; 4] = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];

/// A pillar dial: pillar k, face j, its centre (dungeon), the way it faces and its right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PillarDial {
    pub k: usize,
    pub j: usize,
    pub at: V3,
    pub n: V3,
    pub right: V3,
}

/// sdPillarDials: the sixteen dials, index 4k + j.
pub fn sd_pillar_dials() -> Vec<PillarDial> {
    let (dy, _, lift) = SD_PILLAR_DIAL;
    let mut out = Vec::new();
    for k in 0..4 {
        let [px, pz] = pillar_centre(k);
        for j in 0..4 {
            let [nx, nz] = SD_PILLAR_FACES[j];
            let d = look::CLOCK.1 + lift;
            out.push(PillarDial {
                k,
                j,
                at: realm_to_dungeon(px + nx * d, dy, pz + nz * d),
                n: [nx, 0.0, nz],
                right: [nz, 0.0, -nx],
            });
        }
    }
    out
}

/// sdLanterns: the four lanterns' flames, the dungeon's frame.
pub fn sd_lanterns() -> [V3; 4] {
    std::array::from_fn(|k| {
        let [px, pz] = pillar_centre(k);
        realm_to_dungeon(px, lantern::FLAME_Y, pz)
    })
}
