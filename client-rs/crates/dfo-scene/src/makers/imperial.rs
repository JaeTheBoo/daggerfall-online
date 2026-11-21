//! The Imperial City's landmarks (`src/world/capitalImperial.js`, its measures and fixed points from
//! `src/world/imperialCity.js` IMPERIAL, polar, palaceGates, palacePillars, palaceFountains, palaceStatues) and their
//! parts (`src/world/capitalModels.js` imperialPartModel: a landmark's triangles whose middles stand in a slice's square).

use super::js::{cos, hypot, round, sin, PI};
use super::meshkit::{landmark, model_part, translated, MeshBuilder, Model, Tex, V3};
use super::mournhold::BLOCK_M;
use super::paint::art;
use super::shapes::{
    cap_art, corner, framed, ledge, limb_n, merlons0, outward, ring, taper, vr, wall_run, wall_run0, Taper,
};

const MARBLE: Tex = cap_art(art::MARBLE);
const GOLD: Tex = cap_art(art::GOLD);
const STONE: Tex = cap_art(art::WALL_STONE);
const DARK: Tex = cap_art(art::DARK);
const SLATE: Tex = cap_art(art::BLUE_SLATE);
const BRONZE: Tex = cap_art(art::BRONZE);
const WATER: Tex = cap_art(art::WATER);

/// IMPERIAL_SPAN: the city's slices a side; IMPERIAL_CELLS: its cells a side.
pub const IMPERIAL_SPAN: i32 = 25;
pub const IMPERIAL_CELLS: i32 = 8 * IMPERIAL_SPAN;
const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;

/// IMPERIAL_MODELS: the landmarks' model ids.
pub mod model {
    pub const WHITE_GOLD_TOWER: u32 = 910200;
    pub const PALACE_WALL: u32 = 910201;
    pub const CITY_WALL: u32 = 910203;
    pub const DISTRICT_WALLS: u32 = 910204;
    pub const IMPERIAL_PALACE: u32 = 910213;
    pub const PALACE_GARDENS: u32 = 910214;
}

/// IMPERIAL_SECTORS: the districts' sectors' first bearings.
pub const SECTORS: [f64; 6] = [0.0, 60.0, 120.0, 180.0, 240.0, 300.0];

// IMPERIAL's measures.
const PALACE_WALL_R: f64 = 2300.0;
const PALACE_WALL_THICK: f64 = 8.0;
const CITY_WALL_R: f64 = 6900.0;
const CITY_WALL_THICK: f64 = 14.0;
const WAY_R0: f64 = 2140.0;

fn rad(d: f64) -> f64 {
    (d * PI) / 180.0
}

/// polar: a bearing (degrees clockwise from north) and a distance to the metres (x east, z south).
pub fn polar(b: f64, r: f64) -> [f64; 2] {
    [r * sin(rad(b)), -r * cos(rad(b))]
}

/// imperialSliceRect: a slice's square of the plan in the city's metres [x0, z0, x1, z1].
pub fn slice_rect(s: i32) -> [f64; 4] {
    let (sx, sy) = ((s % IMPERIAL_SPAN) as f64, (s / IMPERIAL_SPAN) as f64);
    let b = BLOCK_M;
    [(sx * 8.0 - HALF) * b, (sy * 8.0 - HALF) * b, ((sx + 1.0) * 8.0 - HALF) * b, ((sy + 1.0) * 8.0 - HALF) * b]
}

/// A run test: which of a wall's runs (two points, map frame) a part builds.
pub type Only<'a> = &'a dyn Fn([f64; 2], [f64; 2]) -> bool;

/// nearRect: a run within `margin` of a rectangle.
pub fn near_rect([x0, z0, x1, z1]: [f64; 4], margin: f64) -> impl Fn([f64; 2], [f64; 2]) -> bool {
    move |p, q| {
        p[0].max(q[0]) > x0 - margin
            && p[0].min(q[0]) < x1 + margin
            && p[1].max(q[1]) > z0 - margin
            && p[1].min(q[1]) < z1 + margin
    }
}

/// A fluted band: an n-gon whose every other corner stands `depth` of its radius in.
#[allow(clippy::too_many_arguments)]
fn fluted(mb: &mut MeshBuilder, tex: Tex, n: u32, r0: f64, y0: f64, r1: f64, y1: f64, depth: f64, phase: f64) {
    let at = |i: u32, r: f64, y: f64| {
        let a = phase + (i as f64 / n as f64) * PI * 2.0;
        let k = if i.is_multiple_of(2) { 1.0 } else { 1.0 - depth };
        [cos(a) * r * k, y, sin(a) * r * k]
    };
    for i in 0..n {
        let (a, b, c, d) = (at(i, r0, y0), at(i + 1, r0, y0), at(i + 1, r1, y1), at(i, r1, y1));
        mb.quad(tex, a, b, c, d, outward(a, b, c, [0.0, (y0 + y1) / 2.0, 0.0]));
    }
}

/// A ring of `n` merlons round a circle of radius r at height y.
#[allow(clippy::too_many_arguments)]
fn merlon_ring(mb: &mut MeshBuilder, tex: Tex, x: f64, z: f64, r: f64, y: f64, n: u32, w: f64, h: f64) {
    for i in 0..n {
        let a = ((i as f64 + 0.5) / n as f64) * PI * 2.0;
        mb.box_(tex, [x + cos(a) * r, y + h / 2.0, z + sin(a) * r], [w, h, w], 0.4);
    }
}

#[allow(clippy::too_many_arguments)]
fn ledge_p(mb: &mut MeshBuilder, tex: Tex, n: u32, r: f64, r_in: f64, y0: f64, y1: f64, phase: f64) {
    ledge(mb, tex, n, r, r_in, y0, y1, phase, None);
}

/// buildImperialTower: the White-Gold Tower out of the palace's rotunda.
pub fn tower() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let mb_ = &mut mb;
    let (n, plinth_r, plinth_h, dome_h, arches, domes, dome_r) = (48u32, 160.0, 56.0, 44.0, 24u32, 12u32, 12.0);
    let (shaft_r0, shaft_r1, shaft_top, tier, cornice, flutes, flute) = (72.0, 54.0, 1090.0, 126.0, 3.5, 48, 0.045);
    let (gallery_r, gallery_top, crown_r0, crown_r1, crown_top, spire_top, door) =
        (70.0, 1120.0, 54.0, 46.0, 1210.0, 1360.0, 8.0);
    let phase = PI / n as f64;
    let foot = plinth_h + dome_h * 0.6;
    let r_at = |y: f64| shaft_r0 + (shaft_r1 - shaft_r0) * ((y - foot) / (shaft_top - foot));
    taper(
        mb_,
        MARBLE,
        n,
        plinth_r,
        -3.0,
        plinth_r,
        plinth_h,
        Taper { phase, v_repeat: 8.0, u_repeat: 6.0, skip: None },
    );
    ledge_p(mb_, GOLD, n, plinth_r + 1.2, plinth_r, plinth_h - 2.2, plinth_h, phase);
    for k in 0..4 {
        let (t0, t1) = (k as f64 / 4.0, (k + 1) as f64 / 4.0);
        let rr = |t: f64| shaft_r0 * 0.98 + (plinth_r - shaft_r0 * 0.98) * cos((t * PI) / 2.0);
        let yy = |t: f64| plinth_h + dome_h * sin((t * PI) / 2.0);
        taper(mb_, MARBLE, n, rr(t0), yy(t0), rr(t1), yy(t1), Taper { phase, v_repeat: 6.0, ..Taper::default() });
    }
    let ap = plinth_r * cos(PI / n as f64) + 0.05;
    let aw = ((2.0 * PI * plinth_r) / arches as f64) * 0.32;
    for i in 0..arches {
        let a = ((i as f64 + 0.5) / arches as f64) * PI * 2.0;
        if super::js::atan2(sin(a), cos(a)).abs() < (PI * 2.0) / arches as f64 {
            continue;
        }
        let (c, sn) = (cos(a), sin(a));
        let p = |s: f64, y: f64| [c * ap - sn * s, y, sn * ap + c * s];
        let (h0, h1) = (plinth_h * 0.18, plinth_h * 0.62);
        mb_.quad(DARK, p(-aw / 2.0, h0), p(aw / 2.0, h0), p(aw / 2.0, h1), p(-aw / 2.0, h1), [c, 0.0, sn]);
        mb_.tri(DARK, p(-aw / 2.0, h1), p(aw / 2.0, h1), p(0.0, h1 + aw * 0.5), [c, 0.0, sn]);
    }
    for i in 0..domes {
        let a = ((i as f64 + 0.5) / domes as f64) * PI * 2.0;
        let rr = plinth_r - dome_r - 2.0;
        let (x, z) = (cos(a) * rr, sin(a) * rr);
        translated(mb_, x, 0.0, z, |mb| {
            taper(mb, MARBLE, 10, dome_r, plinth_h - 1.0, dome_r, plinth_h + dome_r * 0.6, vr(4.0))
        });
        super::shapes::dome(mb_, GOLD, x, plinth_h + dome_r * 0.6, z, dome_r, dome_r * 0.9, 10, 3, 0.0);
    }
    let mut y0 = foot;
    while y0 < shaft_top - 1.0 {
        let y1 = shaft_top.min(y0 + tier);
        let k = round((y0 - foot) / tier) as i64;
        fluted(mb_, MARBLE, flutes, r_at(y0), y0, r_at(y1), y1, flute, phase);
        if y1 < shaft_top {
            let balcony = k % 2 == 1;
            let out = if balcony { cornice * 2.0 } else { cornice };
            let tex = if balcony { GOLD } else { MARBLE };
            ledge_p(mb_, tex, n, r_at(y1) + out, r_at(y1) * (1.0 - flute), y1 - 2.5, y1, phase);
            if balcony {
                merlon_ring(mb_, GOLD, 0.0, 0.0, r_at(y1) + out - 0.8, y1, round(n as f64 / 2.0) as u32, 1.6, 1.4);
            }
        }
        y0 += tier;
    }
    ledge_p(mb_, MARBLE, n, gallery_r, shaft_r1 * (1.0 - flute), shaft_top, gallery_top, phase);
    ledge_p(mb_, GOLD, n, gallery_r + 0.8, gallery_r, gallery_top - 2.0, gallery_top + 0.4, phase);
    merlon_ring(mb_, MARBLE, 0.0, 0.0, gallery_r - 1.0, gallery_top + 0.4, n, 3.2, 3.2);
    fluted(mb_, MARBLE, flutes, crown_r0, gallery_top, crown_r1, crown_top, flute, phase);
    ledge_p(mb_, GOLD, n, crown_r1 + 2.0, crown_r1 * (1.0 - flute), crown_top - 3.0, crown_top, phase);
    merlon_ring(mb_, MARBLE, 0.0, 0.0, crown_r1 + 1.0, crown_top, n, 3.0, 3.0);
    taper(
        mb_,
        GOLD,
        n,
        crown_r1 * 0.55,
        crown_top,
        0.05,
        spire_top,
        Taper { phase, v_repeat: 16.0, ..Taper::default() },
    );
    let dx = plinth_r * cos(PI / n as f64) + 0.05;
    let w = door;
    mb_.quad(DARK, [dx, 0.0, -w], [dx, 0.0, w], [dx, w * 2.4, w], [dx, w * 2.4, -w], [1.0, 0.0, 0.0]);
    mb_.quad(
        GOLD,
        [dx + 0.02, w * 2.4, -w - 1.0],
        [dx + 0.02, w * 2.4, w + 1.0],
        [dx + 0.02, w * 2.4 + 1.6, w + 1.0],
        [dx + 0.02, w * 2.4 + 1.6, -w - 1.0],
        [1.0, 0.0, 0.0],
    );
    mb
}

/// obox: a box in a frame of its own - its four sides and its top.
#[allow(clippy::too_many_arguments)]
fn obox(
    mb: &mut MeshBuilder,
    tex: Tex,
    p: &dyn Fn(f64, f64, f64) -> V3,
    f0: f64,
    f1: f64,
    s0: f64,
    s1: f64,
    y0: f64,
    y1: f64,
) {
    let mid = p((f0 + f1) / 2.0, (s0 + s1) / 2.0, (y0 + y1) / 2.0);
    let q = [[f0, s0], [f1, s0], [f1, s1], [f0, s1]];
    for e in 0..4 {
        let ([fa, sa], [fb, sb]) = (q[e], q[(e + 1) & 3]);
        let (a, b, c) = (p(fa, sa, y0), p(fb, sb, y0), p(fb, sb, y1));
        mb.quad(tex, a, b, c, p(fa, sa, y1), outward(a, b, c, mid));
    }
    mb.quad(tex, p(f0, s0, y1), p(f1, s0, y1), p(f1, s1, y1), p(f0, s1, y1), [0.0, 1.0, 0.0]);
}

/// hipRoof in a frame (obox's), its eaves at y0, its ridge `h` above.
#[allow(clippy::too_many_arguments)]
fn hip_roof(
    mb: &mut MeshBuilder,
    tex: Tex,
    p: &dyn Fn(f64, f64, f64) -> V3,
    f0: f64,
    f1: f64,
    s0: f64,
    s1: f64,
    y0: f64,
    h: f64,
) {
    let (fm, sm) = ((f0 + f1) / 2.0, (s0 + s1) / 2.0);
    let along_s = s1 - s0 >= f1 - f0;
    let k = (f1 - f0).min(s1 - s0) / 2.0;
    let mid = p(fm, sm, y0);
    let r0 = if along_s { p(fm, s0 + k, y0 + h) } else { p(f0 + k, sm, y0 + h) };
    let r1 = if along_s { p(fm, s1 - k, y0 + h) } else { p(f1 - k, sm, y0 + h) };
    let (a, b, c, d) = (p(f0, s0, y0), p(f1, s0, y0), p(f1, s1, y0), p(f0, s1, y0));
    let faces: [&[V3]; 4] = if along_s {
        [&[b, c, r1, r0], &[d, a, r0, r1], &[a, b, r0], &[c, d, r1]]
    } else {
        [&[a, b, r1, r0], &[c, d, r0, r1], &[b, c, r1], &[d, a, r0]]
    };
    for f in faces {
        let n = outward(f[0], f[1], f[2], mid);
        if f.len() == 4 {
            mb.quad(tex, f[0], f[1], f[2], f[3], n);
        } else {
            mb.tri(tex, f[0], f[1], f[2], n);
        }
    }
}

/// palaceGates: the bearings of the wings a palace gate faces.
pub(crate) fn palace_gates() -> [f64; 6] {
    SECTORS.map(|b| b + 30.0)
}

/// palacePillars: one on each outer corner, and one either side of each gate.
pub(crate) fn palace_pillars() -> Vec<[f64; 2]> {
    let (r0, r1, n, gate, pavilion_r) = (312.0, 352.0, 12, 26.0, 16.0);
    let rc = r1 / cos(PI / n as f64);
    let mut out: Vec<[f64; 2]> = (0..n).map(|k| polar(180.0 / n as f64 + (k as f64 * 360.0) / n as f64, rc)).collect();
    let (rm, off) = ((r0 + r1) / 2.0, gate / 2.0 + pavilion_r);
    for g in palace_gates() {
        let ([ux, uz], [cx, cz]) = (polar(g, 1.0), polar(g, rm));
        for sd in [1.0, -1.0] {
            out.push([cx - uz * off * sd, cz + ux * off * sd]);
        }
    }
    out
}

/// buildImperialPalace: its wings round the tower's plaza, their gates, roofs and windows, its pillar-towers.
pub fn palace() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let mb_ = &mut mb;
    let (r0, r1, h, n, gate, gate_h, pavilion_r, pavilion_h) = (312.0, 352.0, 24.0, 12u32, 26.0, 16.0, 16.0, 64.0);
    let step = 360.0 / n as f64;
    let gates: Vec<f64> = palace_gates().iter().map(|g| ((g % 360.0) + 360.0) % 360.0).collect();
    let fw = (r1 - r0) / 2.0;
    let len = r1 * libm::tan(PI / n as f64);
    let rm = (r0 + r1) / 2.0;
    for k in 0..n {
        let b = k as f64 * step;
        let face = polar(b, 1.0);
        let [cx, cz] = polar(b, rm);
        let p = framed(cx, cz, face);
        let is_gate = gates.contains(&b);
        let gw = gate / 2.0;
        let spans: &[[f64; 2]] = if is_gate { &[[-len, -gw], [gw, len]] } else { &[[-len, len]] };
        for &[s0, s1] in spans {
            obox(mb_, MARBLE, &p, -fw, fw, s0, s1, -2.0, h);
        }
        if is_gate {
            obox(mb_, MARBLE, &p, -fw, fw, -gw, gw, gate_h, h);
            for f in [1.0, -1.0] {
                let a0 = p(f * (fw + 0.3), -gw - 6.0, h);
                let a1 = p(f * (fw + 0.3), gw + 6.0, h);
                let apex = p(f * (fw + 0.3), 0.0, h + 9.0);
                mb_.tri(GOLD, a0, a1, apex, [face[0] * f, 0.0, face[1] * f]);
            }
        }
        obox(mb_, GOLD, &p, -fw - 0.4, fw + 0.4, -len, len, h - 0.8, h);
        hip_roof(mb_, SLATE, &p, -fw - 0.6, fw + 0.6, -len, len, h, 7.0);
        for f in [1.0, -1.0] {
            let mut sc = -len + 8.0;
            while sc <= len - 8.0 {
                if !(is_gate && sc.abs() < gw + 4.0) {
                    for y in [5.0, 13.0] {
                        let nrm = [face[0] * f, 0.0, face[1] * f];
                        let fo = f * (fw + 0.05);
                        let q = [
                            p(fo, sc - 1.2, y),
                            p(fo, sc + 1.2, y),
                            p(fo, sc + 1.2, y + 4.4),
                            p(fo, sc - 1.2, y + 4.4),
                        ];
                        mb_.quad(DARK, q[0], q[1], q[2], q[3], nrm);
                    }
                }
                sc += 6.0;
            }
        }
    }
    for [x, z] in palace_pillars() {
        translated(mb_, x, 0.0, z, |mb| {
            taper(mb, MARBLE, 24, pavilion_r, -2.0, pavilion_r, pavilion_h, vr(6.0));
            super::shapes::ledge0(mb, GOLD, 24, pavilion_r + 0.5, pavilion_r, h - 0.8, h + 0.4);
            super::shapes::ledge0(mb, MARBLE, 24, pavilion_r + 1.4, pavilion_r - 2.0, pavilion_h, pavilion_h + 2.0);
        });
        merlon_ring(mb_, MARBLE, x, z, pavilion_r + 0.6, pavilion_h + 2.0, 16, 2.2, 2.2);
    }
    mb
}

/// STATUE_PLINTH: an emperor's statue's plinth, metres.
const STATUE_PLINTH: f64 = 2.8;

/// An emperor's statue at (x, z) facing `face`.
fn emperor_statue(mb: &mut MeshBuilder, x: f64, z: f64, face: [f64; 2], pose: usize) {
    let p = framed(x, z, face);
    let (h, y, k) = (STATUE_PLINTH / 2.0, 2.4, 1.05);
    obox(mb, MARBLE, &p, -h, h, -h, h, -0.5, y);
    obox(mb, MARBLE, &p, -h - 0.2, h + 0.2, -h - 0.2, h + 0.2, y, y + 0.3);
    translated(mb, x, y + 0.3, z, |mb| {
        taper(mb, BRONZE, 6, 1.0 * k, 0.0, 0.55 * k, 3.4 * k, vr(3.0));
        taper(mb, BRONZE, 6, 0.55 * k, 3.4 * k, 0.72 * k, 4.3 * k, vr(2.0));
        taper(mb, BRONZE, 6, 0.36 * k, 4.3 * k, 0.4 * k, 5.2 * k, vr(2.0));
        taper(mb, GOLD, 6, 0.44 * k, 5.2 * k, 0.48 * k, 5.6 * k, vr(1.0));
    });
    let yb = y + 0.3;
    let sh = |side: f64| p(0.0, side * 0.7 * k, yb + 4.1 * k);
    let hand = |side: f64| match pose {
        1 if side > 0.0 => p(0.2 * k, 0.9 * k, yb + 6.4 * k),
        1 => p(0.25 * k, -0.8 * k, yb + 2.8 * k),
        2 => p(0.6 * k, side * 1.4 * k, yb + 5.8 * k),
        _ => p(0.7 * k, side * 0.32 * k, yb + 3.1 * k),
    };
    for side in [1.0, -1.0] {
        limb_n(mb, BRONZE, sh(side), hand(side), 0.24 * k, 0.17 * k, 4);
    }
}

/// A fountain at (x, z): its basin `r` round, a pedestal and two bowls, a gilt finial.
fn fountain(mb: &mut MeshBuilder, x: f64, z: f64, r: f64) {
    let (n, kerb, rim) = (12u32, 0.9, 0.8);
    translated(mb, x, 0.0, z, |mb| {
        taper(mb, MARBLE, n, r, -0.5, r, kerb, vr(2.0));
        ring(mb, MARBLE, n, r - rim, r, kerb, 0.0, None);
        taper(mb, MARBLE, 6, 1.1, 0.0, 0.8, 2.4, vr(2.0));
        taper(mb, MARBLE, 8, 0.8, 2.2, 3.2, 2.9, vr(1.0));
        ring(mb, WATER, 8, 0.01, 3.2, 2.9, 0.0, None);
        taper(mb, MARBLE, 6, 0.45, 2.9, 0.35, 4.6, vr(2.0));
        taper(mb, MARBLE, 6, 0.35, 4.5, 1.4, 5.0, vr(1.0));
        taper(mb, GOLD, 6, 0.3, 5.0, 0.01, 6.4, vr(1.0));
    });
    for i in 0..n {
        let [ax, _, az] = corner(n, i, r - rim, 0.0, 0.0);
        let [bx, _, bz] = corner(n, i + 1, r - rim, 0.0, 0.0);
        let am = ((i as f64 + 0.5) / n as f64) * PI * 2.0;
        mb.quad(
            MARBLE,
            [x + ax, 0.4, z + az],
            [x + bx, 0.4, z + bz],
            [x + bx, kerb, z + bz],
            [x + ax, kerb, z + az],
            [-cos(am), 0.0, -sin(am)],
        );
        mb.tri(WATER, [x, 0.4, z], [x + ax, 0.4, z + az], [x + bx, 0.4, z + bz], [0.0, 1.0, 0.0]);
    }
}

const GARDEN_EVERY: f64 = 30.0;
const GARDEN_WALKS: [f64; 2] = [900.0, 1500.0];
const FOUNTAIN_R: f64 = 9.0;

/// gardenPaths: the garden paths' bearings.
pub(crate) fn garden_paths() -> Vec<f64> {
    (0..round(360.0 / GARDEN_EVERY) as i32).map(|k| k as f64 * GARDEN_EVERY).collect()
}

/// palaceFountains: one where each garden path crosses each ring walk.
pub(crate) fn palace_fountains() -> Vec<[f64; 2]> {
    GARDEN_WALKS.iter().flat_map(|&w| garden_paths().into_iter().map(move |b| polar(b, w))).collect()
}

/// palaceStatues: along every garden path, each `[x, z, fx, fz]` facing it.
pub(crate) fn palace_statues() -> Vec<[f64; 4]> {
    let (statue_every, statue_off, round_, palace_r1, terrace) = (160.0, 9.5, 6.0, 352.0, 16.0);
    let stands = |r: f64| r < WAY_R0 - 40.0 && !GARDEN_WALKS.iter().any(|w| (r - w).abs() < FOUNTAIN_R + round_ + 6.0);
    let mut out = Vec::new();
    for b in garden_paths() {
        let [ux, uz] = polar(b, 1.0);
        let (nx, nz) = (-uz, ux);
        let mut r = palace_r1 + terrace + 60.0;
        while r < WAY_R0 - 40.0 {
            if stands(r) {
                for side in [1.0, -1.0] {
                    out.push([
                        ux * r + nx * statue_off * side,
                        uz * r + nz * statue_off * side,
                        -nx * side,
                        -nz * side,
                    ]);
                }
            }
            r += statue_every;
        }
    }
    out
}

/// buildPalaceGardens: a fountain where each path crosses each walk, the emperors' statues along every path.
pub fn palace_gardens(only: Only) -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    for [x, z] in palace_fountains() {
        if only([x, z], [x, z]) {
            fountain(&mut mb, x, z, FOUNTAIN_R);
        }
    }
    for (i, [x, z, fx, fz]) in palace_statues().into_iter().enumerate() {
        if only([x, z], [x, z]) {
            emperor_statue(&mut mb, x, z, [fx, fz], i % 3);
        }
    }
    mb
}

/// RUN_PIECE: a district wall's run is laid in pieces this long.
const RUN_PIECE: f64 = 102.4;

/// buildDistrictWalls: at each sector's edge from the palace wall to the city wall, a gate at each share of its length.
pub fn district_walls(only: Only) -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let (thick, h, gate, gate_h, shares) = (6.0, 16.0, 16.0, 12.0, [0.25, 0.5, 0.75]);
    let run = |mb: &mut MeshBuilder, a: [f64; 2], c: [f64; 2]| {
        let len = hypot(&[c[0] - a[0], c[1] - a[1]]);
        let n = 1f64.max((len / RUN_PIECE).ceil()) as i32;
        for k in 0..n {
            let (kf, k1, nf) = (k as f64, (k + 1) as f64, n as f64);
            let p = [a[0] + ((c[0] - a[0]) * kf) / nf, a[1] + ((c[1] - a[1]) * kf) / nf];
            let q = [a[0] + ((c[0] - a[0]) * k1) / nf, a[1] + ((c[1] - a[1]) * k1) / nf];
            if only(p, q) {
                wall_run0(mb, STONE, p, q, thick, h);
                merlons0(mb, STONE, p, q, thick, h);
            }
        }
    };
    for b in SECTORS {
        let r0 = PALACE_WALL_R + PALACE_WALL_THICK / 2.0 + 0.5;
        let r1 = CITY_WALL_R - CITY_WALL_THICK / 2.0 - 0.5;
        let at = shares.map(|t| PALACE_WALL_R + (CITY_WALL_R - PALACE_WALL_R) * t);
        let mut from = r0;
        for g in at {
            run(&mut mb, polar(b, from), polar(b, g - gate / 2.0));
            let (ga, gb) = (polar(b, g - gate / 2.0), polar(b, g + gate / 2.0));
            if only(ga, gb) {
                translated(&mut mb, 0.0, gate_h, 0.0, |mb| wall_run(mb, STONE, ga, gb, thick, h - gate_h, 0.0, 6.0));
            }
            from = g + gate / 2.0;
        }
        run(&mut mb, polar(b, from), polar(b, r1));
    }
    mb
}

/// IMPERIAL_PART_SLOT: a landmark's slot of part ids.
pub const IMPERIAL_PART_SLOT: u32 = 1024;
/// PART_MARGIN: how far past a part's slice a long wall's run is asked.
pub const PART_MARGIN: f64 = 40.0;

/// A landmark's part's model (imperialPartModel): `920000 + slot * 1024 + slice`, its slice's square of its source -
/// a long landmark's runs near the square (imperialPartBuild), else the whole. None where no native maker answers.
pub fn part_model(id: u32) -> Option<Model> {
    if !(920000..940000).contains(&id) {
        return None;
    }
    let (base, s) =
        (model::WHITE_GOLD_TOWER + (id - 920000) / IMPERIAL_PART_SLOT, ((id - 920000) % IMPERIAL_PART_SLOT) as i32);
    let rect = slice_rect(s);
    let near = near_rect(rect, PART_MARGIN);
    let mb = match base {
        model::WHITE_GOLD_TOWER => tower(),
        model::IMPERIAL_PALACE => palace(),
        model::PALACE_GARDENS => palace_gardens(&near),
        model::DISTRICT_WALLS => district_walls(&near),
        _ => return None,
    };
    Some(model_part(&landmark(&mb), rect))
}

/// A landmark whole (installCapitals' registration), where a native maker answers it.
pub fn whole(id: u32) -> Option<MeshBuilder> {
    let any = |_: [f64; 2], _: [f64; 2]| true;
    Some(match id {
        model::WHITE_GOLD_TOWER => tower(),
        model::IMPERIAL_PALACE => palace(),
        model::PALACE_GARDENS => palace_gardens(&any),
        model::DISTRICT_WALLS => district_walls(&any),
        _ => return None,
    })
}
