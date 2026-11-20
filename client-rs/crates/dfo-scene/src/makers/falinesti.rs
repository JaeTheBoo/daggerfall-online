//! Falinesti's landmark, the Great Graht-Oak (`src/world/capitalFalinesti.js`, its measures from `src/world/capitalPlans.js`
//! FALINESTI): its fluted trunk, the buttress roots round its foot, the boughs under its four platforms, the great limbs
//! and their fork decks, the crown of leaves over the city, the walkway winding up the trunk, the hide houses and the
//! porch into its foot. Metres from the tree's axis on its ground, +z south.

use super::js::{atan2, cos, hypot, sin, PI};
use super::meshkit::{translated, MeshBuilder, Tex, QUAD_UV, V3};
use super::paint::{art, LIANA_U0};
use super::shapes::{cap, cap_art, dark_door, gable_roof, hall, jitter, outward, ring, taper, vr};
use super::trees::{
    bezier, buttress, cards, column, liana, mass, tree_rng, tube, within, Buttress, Cards, Column, Mass, Tube,
};

/// CAPITAL_MODELS.grahtOak.
pub const GRAHT_OAK: u32 = 910140;

const BARK: Tex = cap_art(art::GRAHT_BARK);
const LEAVES: Tex = cap_art(art::GRAHT_LEAVES);
const SPRAY: Tex = cap_art(art::GRAHT_SPRAY);
const TIMBER: Tex = cap_art(art::TIMBER);
const HIDE: Tex = cap_art(art::HIDE);
const DARK: Tex = cap_art(art::DARK);

// src/world/capitalPlans.js FALINESTI.
const TRUNK: [[f64; 2]; 6] = [[-3.0, 34.0], [20.0, 28.0], [60.0, 22.0], [100.0, 18.0], [140.0, 15.0], [170.0, 12.0]];
const BARK_SIDES: u32 = 33;
const FURROW: f64 = 0.07;
const RIDGE: f64 = 0.028;
const TWIST: f64 = 0.0022;
const LEADER: [[f64; 2]; 3] = [[182.0, 10.0], [194.0, 8.0], [206.0, 6.0]];
const ROOTS: u32 = 12;
const ROOT_OUT: f64 = 64.0;
const ROOT_ARC: [f64; 2] = [0.45, 6.1];
const ROOT_TOP: f64 = 26.0;
const ROOT_UNDER: f64 = 0.8;
const ROOT_THICK: [f64; 2] = [5.0, 1.2];
const ROOT_PORCH: f64 = 0.34;
const LIMBS: u32 = 9;
const LIMB_FROM: [f64; 2] = [137.0, 160.0];
const LIMB_OUT: [f64; 2] = [95.0, 140.0];
const LIMB_TOP: [f64; 2] = [152.0, 186.0];
const BOUGHS: u32 = 3;
const BOUGH_ARC: [f64; 2] = [0.45, 3.7];
const BOUGH_DROP: f64 = 10.0;
const BOUGH_OUT: [f64; 2] = [36.0, 46.0];
const BOUGH_RISE: [f64; 2] = [6.0, 12.0];
const BOUGH_OVER: f64 = 4.85;
const BOUGH_LIFT: f64 = 7.5;
const CROWN_CAP: u32 = 5;
const PLATFORMS: [f64; 4] = [30.0, 62.0, 94.0, 126.0];
const PLATFORM_W: f64 = 12.0;
const PLATFORM_GAP: f64 = PI / 4.0;
const SPIRAL_GAP: f64 = 2.5;
const SPIRAL_W: f64 = 4.0;
const SPIRAL_RAIL: f64 = 1.1;
const SPIRAL_STEPS: u32 = 48;
const SPIRAL_POST: u32 = 4;
const SPIRAL_KNEE: u32 = 6;
const SPIRAL_KNEE_OVER: f64 = 9.0;
const HUTS: u32 = 6;
const HUT_R: f64 = 3.0;
const HUT_H: f64 = 5.0;
const HUT_AT: f64 = 8.2;
const HUT_FROM: f64 = PI / 24.0;
const FORK_DECK: f64 = 7.5;
const PORCH_W: f64 = 8.0;
const PORCH_D: f64 = 10.0;
const PORCH_H: f64 = 9.0;
const PORCH_ROOF: f64 = 3.0;
const PORCH_INTO: f64 = 4.0;
const PORCH_DOOR: [f64; 2] = [4.0, 6.5];

/// The platforms' sides (the walkway reaches each at a whole turn, its angle 0).
pub const PLATFORM_SIDES: u32 = 24;
/// The fork decks' clearance every crown mass keeps: about a deck's rim, under its top, over its houses' poles.
const CLEAR_SIDE: f64 = 1.5;
const CLEAR_UNDER: f64 = 1.0;
const CLEAR_OVER: f64 = 2.0;

/// The ground and the platforms, the walkway's levels.
const LEVELS: [f64; 5] = [0.0, PLATFORMS[0], PLATFORMS[1], PLATFORMS[2], PLATFORMS[3]];

/// The trunk's radius at height y: between its levels, straight.
pub fn trunk_radius(y: f64) -> f64 {
    let l = &TRUNK;
    if y <= l[0][0] {
        return l[0][1];
    }
    for i in 0..l.len() - 1 {
        if y <= l[i + 1][0] {
            return l[i][1] + ((l[i + 1][1] - l[i][1]) * (y - l[i][0])) / (l[i + 1][0] - l[i][0]);
        }
    }
    l[l.len() - 1][1]
}

/// The walkway at t in [0, 1] of its whole climb: [angle, y], a turn a level.
pub fn spiral_at(t: f64) -> [f64; 2] {
    let n = PLATFORMS.len();
    let u = (n as f64).min((t * n as f64).max(0.0));
    let i = (n - 1).min(u.floor() as usize);
    let f = u - i as f64;
    [(i as f64 + f) * PI * 2.0, LEVELS[i] + (LEVELS[i + 1] - LEVELS[i]) * f]
}

/// The walkway's inner edge at height y, clear of the bark.
fn spiral_inner(y: f64) -> f64 {
    trunk_radius(y) + SPIRAL_GAP
}

/// The walkway's height over angle `a` on its first turn, from the ground.
fn walkway_over_ground(a: f64) -> f64 {
    let tau = 2.0 * PI;
    LEVELS[0] + (LEVELS[1] - LEVELS[0]) * ((((a % tau) + tau) % tau) / tau)
}

/// A ring of timber between radii r_in and r_out from y0 to y1: its outer and inner faces, its top and its foot.
#[allow(clippy::too_many_arguments)]
fn band(mb: &mut MeshBuilder, tex: Tex, n: u32, r_out: f64, r_in: f64, y0: f64, y1: f64) {
    taper(mb, tex, n, r_out, y0, r_out, y1, vr((y1 - y0).max(0.5)));
    for i in 0..n {
        let a0 = (i as f64 / n as f64) * PI * 2.0;
        let a1 = ((i + 1) as f64 / n as f64) * PI * 2.0;
        let am = (a0 + a1) / 2.0;
        let p = |a: f64, y: f64| [cos(a) * r_in, y, sin(a) * r_in];
        mb.quad(tex, p(a0, y0), p(a1, y0), p(a1, y1), p(a0, y1), [-cos(am), 0.0, -sin(am)]);
    }
    ring(mb, tex, n, r_in, r_out, y1, 0.0, None);
    ring(mb, tex, n, r_in, r_out, y0, 0.0, None);
}

/// A hide house at (x, y, z): a cone of hide on its poles, `r` across its foot, `h` to its peak, lashed at its foot, its
/// door a dark flap toward `face` (radians).
#[allow(clippy::too_many_arguments)]
pub fn hide_hut(mb: &mut MeshBuilder, x: f64, y: f64, z: f64, r: f64, h: f64, face: f64) {
    translated(mb, x, y, z, |mb| {
        taper(mb, HIDE, 10, r, 0.0, 0.14, h, vr(2.0));
        taper(mb, TIMBER, 10, r + 0.06, 0.0, r + 0.06, 0.32, vr(0.32));
        ring(mb, TIMBER, 10, r - 0.2, r + 0.06, 0.32, 0.0, None);
        for k in 0..4 {
            let a = (k as f64 / 4.0) * PI * 2.0 + 0.4;
            let path = [
                [-cos(a) * 0.5, h - 1.4, -sin(a) * 0.5],
                [-cos(a) * 0.2, h - 0.6, -sin(a) * 0.2],
                [cos(a) * 0.2, h + 0.4, sin(a) * 0.2],
                [cos(a) * 0.55, h + 1.1, sin(a) * 0.55],
            ];
            tube(mb, TIMBER, &path, 0.11, 0.06, Tube { sides: 3, segs: 2, tip: 0.0 });
        }
        let at = |a: f64, yy: f64, e: f64| {
            let rr = r + ((0.14 - r) * yy) / h + e;
            [cos(a) * rr, yy, sin(a) * rr]
        };
        let (w, dh) = (0.24, 1.9f64.min(h * 0.42));
        let k = (r - 0.14) / h;
        let nl = hypot(&[1.0, k]);
        mb.quad(
            DARK,
            at(face - w, 0.34, 0.05),
            at(face + w, 0.34, 0.05),
            at(face + w * 0.7, dh, 0.05),
            at(face - w * 0.7, dh, 0.05),
            [cos(face) / nl, k / nl, sin(face) / nl],
        );
    });
}

/// The Great Graht-Oak whole (buildGrahtOak), its porch's door left out as every capital model's is.
pub fn build_graht_oak() -> MeshBuilder {
    let mut mb = MeshBuilder::new();
    let mb = &mut mb;
    graht_trunk(mb);
    for rt in graht_roots() {
        let o = Buttress {
            x: 0.0,
            z: 0.0,
            angle: rt.angle,
            inner: rt.inner,
            reach: rt.reach,
            top: rt.top,
            sink: 2.0,
            thick: ROOT_THICK,
            snake: rt.snake,
            steps: 8,
        };
        let foot = buttress(mb, BARK, &o);
        // the surface root on past its foot, half sunk, winding off the buttress's line
        let (a0, a1, f0) = (rt.angle, rt.angle + rt.turn, [foot[0], 0.2, foot[1]]);
        let path = [
            f0,
            [f0[0] + cos(a0) * rt.run * 0.4, 0.5, f0[2] + sin(a0) * rt.run * 0.4],
            [f0[0] + cos(a1) * rt.run * 0.75, 0.3, f0[2] + sin(a1) * rt.run * 0.75],
            [f0[0] + cos(a1) * rt.run, -0.8, f0[2] + sin(a1) * rt.run],
        ];
        tube(mb, BARK, &path, 1.4, 0.45, Tube { sides: 6, segs: 4, tip: 1.0 });
    }
    let mut r = tree_rng(0x9a3f);
    let liana_u = [LIANA_U0, 1.0];
    let liana_per = (1.7 * 128.0) / (128.0 * (1.0 - LIANA_U0));
    for b in platform_boughs() {
        tube(mb, BARK, &b.path, 3.6, 1.1, Tube { sides: 8, segs: 6, tip: 1.5 });
        for f in &b.forks {
            tube(mb, BARK, f, 1.4, 0.4, Tube { sides: 6, segs: 4, tip: 0.8 });
        }
        let hang = bezier(&b.path, 0.86);
        let (len, turn) = (within(&mut r, [7.0, 12.0]), r() * PI);
        liana(mb, SPRAY, [hang[0], hang[1] - 1.2, hang[2]], len, 1.7, turn, liana_u, liana_per);
    }
    for l in crown_limbs() {
        tube(mb, BARK, &l.in_path, l.r0, l.r_fork, Tube { sides: 10, segs: 6, tip: 0.0 });
        tube(mb, BARK, &l.out_path, l.r_fork, 1.0, Tube { sides: 9, segs: 7, tip: 2.0 });
        for f in &l.forks {
            tube(mb, BARK, &f.path, f.r0, 0.6, Tube { sides: 7, segs: 5, tip: 1.5 });
        }
        for _ in 0..2 {
            // its lianas, hung from its outer half over the city
            let p = bezier(&l.out_path, within(&mut r, [0.3, 0.85]));
            let (len, turn) = (within(&mut r, [14.0, 30.0]), r() * PI);
            liana(mb, SPRAY, [p[0], p[1] - l.r_fork * 0.4, p[2]], len, 1.7, turn, liana_u, liana_per);
        }
    }
    // the crown: no spray where the city lives
    let clear = oak_clear();
    let keep = move |c: &[V3; 4]| {
        [c[0], c[1], c[2], c[3], mid4(c), mid2(c[0], c[1]), mid2(c[1], c[2]), mid2(c[2], c[3]), mid2(c[3], c[0])]
            .iter()
            .all(&clear)
    };
    for m in graht_crown() {
        let leaf = Mass { c: m.c, r: m.r, squash: m.squash, under: 0.55, push: 0.18, seed: m.seed };
        let ms = mass(mb, LEAVES, leaf, m.detail);
        let o = Cards {
            n: m.cards,
            size: m.size,
            u: [0.0, LIANA_U0],
            aspect: LIANA_U0,
            keep: Some(&keep),
            ..Cards::default()
        };
        cards(mb, SPRAY, &ms, &o);
    }
    // the platforms: a deck round the trunk, open over the walkway's last rise to it; its fascia, rail, posts, houses
    let open = |i: u32| ((i as f64 + 0.5) / PLATFORM_SIDES as f64) * PI * 2.0 > PI * 2.0 - PLATFORM_GAP;
    let n = PLATFORM_SIDES;
    for y in PLATFORMS {
        let rr = trunk_radius(y) + 1.5;
        let ro = rr + PLATFORM_W;
        taper(mb, TIMBER, n, ro, y - 0.7, ro, y, vr(0.7));
        ring(mb, TIMBER, n, rr - 2.0, ro, y, 0.0, Some(&open));
        ring(mb, TIMBER, n, rr - 2.0, ro, y - 0.7, 0.0, Some(&open));
        band(mb, TIMBER, n, ro, ro - 0.3, y, y + 1.1);
        for i in 0..n {
            let (a, d) = ((i as f64 / n as f64) * PI * 2.0, ro - 0.15);
            mb.box_(TIMBER, [cos(a) * d, y + 0.7, sin(a) * d], [0.42, 1.4, 0.42], 0.5);
        }
        for i in 0..HUTS {
            let (a, d) = (hut_angle(i), rr + HUT_AT);
            hide_hut(mb, cos(a) * d, y, sin(a) * d, HUT_R, HUT_H, a + PI);
        }
    }
    walkway(mb);
    // a deck at every limb's fork, its two hide houses on it
    for [x, y, z] in limb_forks() {
        translated(mb, x, y, z, |mb| {
            cap(mb, TIMBER, 12, FORK_DECK, 0.0, 1.0, 0.0);
            cap(mb, TIMBER, 12, FORK_DECK, -0.6, -1.0, 0.0);
            taper(mb, TIMBER, 12, FORK_DECK, -0.6, FORK_DECK, 0.0, vr(0.6));
            band(mb, TIMBER, 12, FORK_DECK, FORK_DECK - 0.25, 0.0, 0.9);
        });
        let a = atan2(z, x) + PI / 2.0;
        for s in [1.0, -1.0] {
            let face = a + if s > 0.0 { PI } else { 0.0 };
            let (hx, hz) = (x + cos(a) * s * FORK_DECK * 0.55, z + sin(a) * s * FORK_DECK * 0.55);
            hide_hut(mb, hx, y, hz, HUT_R * 0.85, HUT_H * 0.85, face);
        }
    }
    // the tree's halls: a timber porch into the trunk's foot on the north
    let gz = -(trunk_radius(0.0) + PORCH_D / 2.0 - PORCH_INTO);
    hall(mb, TIMBER, 0.0, gz, PORCH_W, PORCH_D, -1.0, PORCH_H, 0.25);
    gable_roof(mb, HIDE, TIMBER, 0.0, gz, PORCH_W, PORCH_D, PORCH_H, PORCH_ROOF, false, 0.8);
    dark_door(mb, DARK, 0.0, gz - PORCH_D / 2.0, PORCH_DOOR[0], PORCH_DOOR[1], [0.0, -1.0], 0.0);
    std::mem::take(mb)
}

/// The walkway winding up the trunk: its deck run into the bark, its underside, its rail both faces on posts, and a
/// knee of living wood under its outer edge where the turn stands high enough over its landing.
fn walkway(mb: &mut MeshBuilder) {
    let n = SPIRAL_STEPS * PLATFORMS.len() as u32;
    let p = |a: f64, rad: f64, y: f64| [cos(a) * rad, y, sin(a) * rad];
    for i in 0..n {
        let [a0, y0] = spiral_at(i as f64 / n as f64);
        let [a1, y1] = spiral_at((i + 1) as f64 / n as f64);
        let (ri0, ri1) = (spiral_inner(y0), spiral_inner(y1));
        let (b0, b1) = (trunk_radius(y0) * 0.97, trunk_radius(y1) * 0.97);
        let (o0, o1) = (ri0 + SPIRAL_W, ri1 + SPIRAL_W);
        let deck_n = outward(p(a0, b0, y0), p(a1, b1, y1), p(a1, o1, y1), [0.0, -1e4, 0.0]);
        let deck_uv = [[0.0, 0.0], [1.0, 0.0], [1.0, -0.5], [0.0, -0.5]];
        mb.quad_uv(TIMBER, p(a0, b0, y0), p(a1, b1, y1), p(a1, o1, y1), p(a0, o0, y0), deck_n, deck_uv);
        let (u0, u1, u2, u3) = (p(a0, b0, y0 - 0.35), p(a0, o0, y0 - 0.35), p(a1, o1, y1 - 0.35), p(a1, b1, y1 - 0.35));
        mb.quad(TIMBER, u0, u1, u2, u3, outward(u0, u1, u2, [0.0, 1e4, 0.0]));
        let rail_n = outward(p(a0, o0, y0), p(a1, o1, y1), p(a1, o1, y1 + SPIRAL_RAIL), [0.0, (y0 + y1) / 2.0, 0.0]);
        let (s0, s1) = (p(a0, o0, y0 - 0.5), p(a1, o1, y1 - 0.5));
        let (s2, s3) = (p(a1, o1, y1 + SPIRAL_RAIL), p(a0, o0, y0 + SPIRAL_RAIL));
        mb.sheet(TIMBER, s0, s1, s2, s3, rail_n, QUAD_UV);
        if i % SPIRAL_POST == 0 {
            let c = [cos(a0) * o0, y0 + (SPIRAL_RAIL - 0.6) / 2.0 + 0.1, sin(a0) * o0];
            mb.box_(TIMBER, c, [0.36, SPIRAL_RAIL + 0.8, 0.36], 0.5);
        }
        let over = y0 - LEVELS[((i as f64 / n as f64) * PLATFORMS.len() as f64).floor() as usize];
        if i % SPIRAL_KNEE == SPIRAL_KNEE / 2 && over > SPIRAL_KNEE_OVER {
            let (am, ym) = ((a0 + a1) / 2.0, (y0 + y1) / 2.0);
            let path = [
                p(am, trunk_radius(ym - 7.0) * 0.9, ym - 7.0),
                p(am, trunk_radius(ym) + 1.2, ym - 4.5),
                p(am, (ri0 + o0) / 2.0, ym - 1.6),
                p(am, o0 - 0.4, ym - 0.5),
            ];
            tube(mb, BARK, &path, 0.75, 0.32, Tube { sides: 5, segs: 3, tip: 0.0 });
        }
    }
}

/// The trunk: a fluted column through the trunk's levels, its furrows every third corner and its ridges between,
/// twisting as it rises, on through the leader to a point.
fn graht_trunk(mb: &mut MeshBuilder) {
    let mut levels: Vec<[f64; 2]> = [
        -3.0, 0.0, 3.0, 7.0, 12.0, 18.0, 25.0, 32.0, 40.0, 48.0, 56.0, 64.0, 72.0, 81.0, 90.0, 99.0, 108.0, 117.0,
        126.0, 135.0, 144.0, 153.0, 162.0, 170.0,
    ]
    .iter()
    .map(|&y| [y, trunk_radius(y)])
    .collect();
    levels.extend_from_slice(&LEADER);
    let flute = |i: u32, y: f64| {
        let k = if i.is_multiple_of(3) { 1.0 - FURROW } else { 1.0 + RIDGE * if i % 3 == 1 { 1.0 } else { 0.6 } };
        k * (1.0 + 0.012 * sin(y * 0.21 + i as f64 * 0.7))
    };
    let o = Column { sides: BARK_SIDES, flute: &flute, twist: TWIST, axis: &|_| [0.0, 0.0], crown: 8.0 };
    column(mb, BARK, &levels, &o);
}

/// A buttress's angle: spread over the root arc, a little jittered, none on the porch.
pub fn root_angle(i: u32) -> f64 {
    let a = ROOT_ARC[0]
        + ((i as f64 + 0.5) / ROOTS as f64) * (ROOT_ARC[1] - ROOT_ARC[0])
        + (jitter(&[0xfa2, i as i32]) - 0.5) * 0.1;
    let north = 1.5 * PI;
    if (a - north).abs() < ROOT_PORCH {
        let s = if a - north == 0.0 { 1.0 } else { (a - north).signum() };
        north + s * ROOT_PORCH
    } else {
        a
    }
}

/// A buttress root and the surface root on past its foot.
pub struct Root {
    pub angle: f64,
    pub top: f64,
    pub inner: f64,
    pub reach: f64,
    pub snake: f64,
    pub turn: f64,
    pub run: f64,
}

/// The buttresses: each under the walkway's first turn over it, none where that turn is too low for one.
pub fn graht_roots() -> Vec<Root> {
    let mut out = Vec::new();
    for i in 0..ROOTS {
        let angle = root_angle(i);
        let top = ROOT_TOP.min(walkway_over_ground(angle) - ROOT_UNDER);
        if top < 2.0 {
            continue;
        }
        let k = (top / ROOT_TOP).min(1.0);
        let j = |s: i32| jitter(&[s, i as i32]);
        out.push(Root {
            angle,
            top,
            inner: trunk_radius(top * 0.5) * 0.8,
            reach: ROOT_OUT - (1.0 - k) * 18.0,
            snake: (j(0xfa6) - 0.5) * 6.0,
            turn: (j(0xfa7) - 0.5) * 0.9,
            run: 8.0 + j(0xfa8) * 7.0,
        });
    }
    out
}

/// A bough carrying a platform: its Bezier and its two forks'.
pub struct Bough {
    pub path: [V3; 4],
    pub forks: [[V3; 4]; 2],
}

/// The boughs under each platform on the bough arc, and one over its deck.
pub fn platform_boughs() -> Vec<Bough> {
    let mut out = Vec::new();
    for (p, &y) in PLATFORMS.iter().enumerate() {
        let tr = trunk_radius(y);
        for j in 0..=BOUGHS {
            let k = (p as u32 * (BOUGHS + 1) + j) as i32;
            let over = j == BOUGHS;
            let [lo, hi] = BOUGH_ARC;
            let angle = if over {
                BOUGH_OVER + (jitter(&[0xfb1, k]) - 0.5) * 0.3
            } else {
                let a = lo + ((j as f64 + 0.5) / BOUGHS as f64) * (hi - lo) + (jitter(&[0xfb1, k]) - 0.5) * 0.4;
                hi.min(lo.max(a))
            };
            let (c, s) = (cos(angle), sin(angle));
            let reach = tr + BOUGH_OUT[0] + (BOUGH_OUT[1] - BOUGH_OUT[0]) * jitter(&[0xfb2, k]);
            let rise = BOUGH_RISE[0] + (BOUGH_RISE[1] - BOUGH_RISE[0]) * jitter(&[0xfb3, k]);
            let q = |d: f64, h: f64| [c * d, h, s * d];
            let path = if over {
                [
                    q(tr * 0.5, y + BOUGH_LIFT - 3.0),
                    q(tr + 6.0, y + BOUGH_LIFT + 0.5),
                    q(tr + 22.0, y + BOUGH_LIFT + 1.5),
                    q(reach, y + BOUGH_LIFT + rise * 0.8),
                ]
            } else {
                [q(tr * 0.5, y - BOUGH_DROP), q(tr + 6.0, y - 4.6), q(tr + 24.0, y - 3.8), q(reach, y + rise)]
            };
            let fork = |side: f64, i: i32| {
                let from = bezier(&path, 0.72);
                let fa = angle + side * (0.32 + 0.23 * jitter(&[0xfb4, k, i]));
                let len = 12.0 + 5.0 * jitter(&[0xfb5, k, i]);
                let pt = |u: f64, h: f64| [from[0] + cos(fa) * len * u, from[1] + len * h, from[2] + sin(fa) * len * u];
                [from, pt(0.4, 0.08), pt(0.75, 0.3), pt(1.0, 0.42)]
            };
            let forks = [fork(1.0, 0), fork(-1.0, 1)];
            out.push(Bough { path, forks });
        }
    }
    out
}

/// A mass of leaves of the crown.
pub struct CrownMass {
    pub c: V3,
    pub r: f64,
    pub squash: f64,
    pub cards: u32,
    pub size: [f64; 2],
    pub seed: u32,
    pub detail: u32,
}

/// The crown, storey by storey: the boughs' clumps, the great limbs', the masses between the limbs and the cap over
/// the leader; each lifted clear of the fork decks' houses where it would stand among them.
pub fn graht_crown() -> Vec<CrownMass> {
    let mut out: Vec<CrownMass> = Vec::new();
    let mut r = tree_rng(0x9a60);
    fn add(out: &mut Vec<CrownMass>, c: V3, r: f64, squash: f64, cards: u32, size: [f64; 2], detail: u32) {
        let seed = 0x6a70 + out.len() as u32 * 7;
        out.push(CrownMass { c, r, squash, cards, size, seed, detail });
    }
    for b in platform_boughs() {
        for t in [0.78, 1.0] {
            let p = bezier(&b.path, t);
            let c = [p[0], p[1] + within(&mut r, [2.0, 3.5]), p[2]];
            let rad = within(&mut r, [10.0, 13.0]) * if t < 1.0 { 0.85 } else { 1.0 };
            add(&mut out, c, rad, 0.62, if t < 1.0 { 5 } else { 7 }, [7.5, 10.5], 1);
        }
        for f in &b.forks {
            let ([ex, ey, ez], m) = (f[3], bezier(f, 0.55));
            let rad = within(&mut r, [8.5, 11.0]);
            add(&mut out, [ex, ey + 1.5, ez], rad, 0.62, 6, [7.0, 10.0], 1);
            let rad = within(&mut r, [6.5, 8.5]);
            add(&mut out, [m[0], m[1] + 3.0, m[2]], rad, 0.62, 4, [6.5, 9.0], 1);
        }
    }
    for l in crown_limbs() {
        let [tx, ty, tz] = l.out_path[3];
        let (c, s) = (cos(l.angle), sin(l.angle));
        let side = if r() < 0.5 { 1.0 } else { -1.0 };
        let rad = within(&mut r, [25.0, 31.0]);
        add(&mut out, [tx, ty + 3.0, tz], rad, 0.62, 9, [9.0, 13.5], 1);
        let at = [tx + c * 8.0 - s * side * 15.0, ty + within(&mut r, [6.0, 10.0]), tz + s * 8.0 + c * side * 15.0];
        let rad = within(&mut r, [19.0, 24.0]);
        add(&mut out, at, rad, 0.62, 7, [9.0, 12.5], 1);
        let at = [tx + c * 4.0 + s * side * 13.0, ty + within(&mut r, [10.0, 15.0]), tz + s * 4.0 - c * side * 13.0];
        let rad = within(&mut r, [18.0, 22.0]);
        add(&mut out, at, rad, 0.62, 7, [9.0, 12.5], 1);
        let mid = bezier(&l.out_path, 0.72);
        let rad = within(&mut r, [19.0, 23.0]);
        add(&mut out, [mid[0], mid[1] + 12.0, mid[2]], rad, 0.62, 7, [9.0, 12.5], 1);
        for f in &l.forks {
            let [ex, ey, ez] = f.path[3];
            let a = r() * PI * 2.0;
            let d = within(&mut r, [6.0, 11.0]);
            let rad = within(&mut r, [18.0, 23.0]);
            add(&mut out, [ex, ey + 3.0, ez], rad, 0.62, 7, [9.0, 12.5], 1);
            let at = [ex + cos(a) * d, ey + within(&mut r, [5.0, 9.0]), ez + sin(a) * d];
            let rad = within(&mut r, [15.0, 19.0]);
            add(&mut out, at, rad, 0.62, 6, [9.0, 12.0], 1);
        }
    }
    for i in 0..LIMBS {
        // between the limbs, over their decks
        let a = limb_angle(i) + PI / LIMBS as f64;
        let d = within(&mut r, [62.0, 88.0]);
        let at = [cos(a) * d, within(&mut r, [192.0, 200.0]), sin(a) * d];
        let rad = within(&mut r, [26.0, 31.0]);
        add(&mut out, at, rad, 0.6, 8, [9.5, 13.0], 1);
    }
    let top = LEADER[LEADER.len() - 1][0];
    for i in 0..CROWN_CAP {
        // the cap over the leader
        let a = (i as f64 / CROWN_CAP as f64) * PI * 2.0 + 0.5;
        let d = within(&mut r, [14.0, 30.0]);
        let at = [cos(a) * d, top - 18.0 + within(&mut r, [0.0, 10.0]), sin(a) * d];
        let rad = within(&mut r, [42.0, 50.0]);
        add(&mut out, at, rad, 0.58, 12, [10.0, 13.5], 2);
    }
    let (decks, hut_top) = (limb_forks(), HUT_H * 0.85 + 1.0);
    for m in &mut out {
        for &[x, y, z] in &decks {
            let big = m.r * 1.18;
            let h = hypot(&[m.c[0] - x, m.c[2] - z]);
            let dd = (h - FORK_DECK - CLEAR_SIDE).max(0.0);
            if dd >= big {
                continue;
            }
            let k = (1.0 - libm::pow(dd / big, 2.0)).sqrt();
            let under = m.r * m.squash * 0.55 * 1.18 * k;
            let over = m.r * m.squash * 1.18 * k;
            if m.c[1] + over < y - CLEAR_UNDER {
                continue; // wholly under the deck
            }
            let need = y + hut_top + CLEAR_OVER + under;
            if m.c[1] < need {
                m.c[1] = need;
            }
        }
    }
    out
}

/// A great limb's fork: its Bezier and its radius at its root.
pub struct LimbFork {
    pub path: [V3; 4],
    pub r0: f64,
}

/// A great limb: from inside the trunk up to its fork (`in_path`), on to its tip (`out_path`), forking twice.
pub struct Limb {
    pub angle: f64,
    pub in_path: [V3; 4],
    pub out_path: [V3; 4],
    pub r0: f64,
    pub r_fork: f64,
    pub forks: Vec<LimbFork>,
}

/// The great limbs.
pub fn crown_limbs() -> Vec<Limb> {
    (0..LIMBS)
        .map(|i| {
            let a = limb_angle(i);
            let (c, s) = (cos(a), sin(a));
            let (y0, out, y1) = limb_reach(i);
            let r0 = trunk_radius(y0) * 0.42;
            let r_fork = r0 * 0.62;
            let fy = fork_height(y0, y1);
            let q = |d: f64, h: f64| [c * d, h, s * d];
            let in_path = [
                q(trunk_radius(y0) * 0.4, y0 - 2.0),
                q(out * 0.27, y0 + 12.0),
                q(out * 0.45, fy - 2.6),
                q(out * 0.55, fy),
            ];
            let out_path =
                [q(out * 0.55, fy), q(out * 0.68, fy - 0.4), q(out * 0.86, fy + (y1 - fy) * 0.55), q(out, y1)];
            let mut rng = tree_rng(0x9a50 + i);
            let forks = [0.42, 0.78]
                .iter()
                .map(|&t| {
                    let q0 = bezier(&out_path, t);
                    let side = if rng() < 0.5 { -1.0 } else { 1.0 };
                    let fa = a + side * within(&mut rng, [0.55, 0.95]);
                    let len = out * within(&mut rng, [0.3, 0.42]);
                    let rise = within(&mut rng, [0.25, 0.5]);
                    let (fc, fs) = (cos(fa), sin(fa));
                    let path = [
                        q0,
                        [q0[0] + fc * len * 0.4, q0[1] + len * rise * 0.25, q0[2] + fs * len * 0.4],
                        [q0[0] + fc * len * 0.75, q0[1] + len * rise * 0.7, q0[2] + fs * len * 0.75],
                        [q0[0] + fc * len, q0[1] + len * rise, q0[2] + fs * len],
                    ];
                    LimbFork { path, r0: r_fork * (1.0 - t * 0.55) * 0.75 }
                })
                .collect();
            Limb { angle: a, in_path, out_path, r0, r_fork, forks }
        })
        .collect()
}

/// A limb's foot height, its reach out and its tip's height.
fn limb_reach(i: u32) -> (f64, f64, f64) {
    let j = |s: i32| jitter(&[s, i as i32]);
    let y0 = LIMB_FROM[0] + (LIMB_FROM[1] - LIMB_FROM[0]) * j(0xfa3);
    let out = LIMB_OUT[0] + (LIMB_OUT[1] - LIMB_OUT[0]) * j(0xfa4);
    let y1 = LIMB_TOP[0] + (LIMB_TOP[1] - LIMB_TOP[0]) * j(0xfa5);
    (y0, out, y1)
}

/// A limb's angle round the trunk.
fn limb_angle(i: u32) -> f64 {
    (i as f64 / LIMBS as f64) * PI * 2.0 + 0.35
}

/// A limb's middle's height at its fork: between its foot and its tip, a little over.
fn fork_height(y0: f64, y1: f64) -> f64 {
    (y0 + y1) / 2.0 + 6.0
}

fn mid2(a: V3, b: V3) -> V3 {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]
}

fn mid4(c: &[V3; 4]) -> V3 {
    mid2(mid2(c[0], c[1]), mid2(c[2], c[3]))
}

/// Where the city lives, kept clear of the crown's sprays: over a fork's deck and among its houses, over a platform and
/// among its houses, and about the walkway below the highest platform. Answers whether a point is clear of all of it.
pub fn oak_clear() -> impl Fn(&V3) -> bool {
    let decks = limb_forks();
    let up = HUT_H + 1.2 + CLEAR_OVER;
    let top = PLATFORMS[PLATFORMS.len() - 1];
    move |p: &V3| {
        let d = hypot(&[p[0], p[2]]);
        for &[x, y, z] in &decks {
            if hypot(&[p[0] - x, p[2] - z]) < FORK_DECK + CLEAR_SIDE && p[1] > y - CLEAR_UNDER && p[1] < y + up {
                return false;
            }
        }
        for y in PLATFORMS {
            if d < trunk_radius(y) + 1.5 + PLATFORM_W + CLEAR_SIDE && p[1] > y - CLEAR_UNDER && p[1] < y + up {
                return false;
            }
        }
        !(p[1] < top + up && d < trunk_radius(p[1]) + SPIRAL_GAP + SPIRAL_W + CLEAR_SIDE)
    }
}

/// A hut's angle on its platform: round from the landing, the last short of the open arc.
pub fn hut_angle(i: u32) -> f64 {
    HUT_FROM + (i as f64 / HUTS as f64) * PI * 2.0
}

/// Each limb's fork, the deck's top on its limb.
pub fn limb_forks() -> Vec<V3> {
    (0..LIMBS)
        .map(|i| {
            let a = limb_angle(i);
            let (y0, out, y1) = limb_reach(i);
            [cos(a) * out * 0.55, fork_height(y0, y1) + trunk_radius(y0) * 0.42 * 0.62 + 0.15, sin(a) * out * 0.55]
        })
        .collect()
}

/// The landmark by its model id.
pub fn build(id: u32) -> Option<MeshBuilder> {
    (id == GRAHT_OAK).then(build_graht_oak)
}
