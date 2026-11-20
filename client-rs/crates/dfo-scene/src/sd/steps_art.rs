//! sdStepsArt.js: what the Unmoored Steps wear, painted in code through the Hour's paint box: one atlas a kind (drift,
//! riser, the Beat's twelve frames and its falter, the Crumble at rest and its three stages) and the parts (rods, gears,
//! waystones, the vane, the grit). Each an albedo and an emission picture, row 0 the texture's v 0.

use super::look::{SD_LIGHT, SD_RAMP};
use super::pixel_kit::{bevel, noise_field, palette_of, put, quantize, ramp, rivet, rng, scale, step, Img, Rgb};
use super::steps_law::{Size, SD_BEAT_SIZE, SD_CRUMBLE_SIZE, SD_DRIFT_SIZE};
use crate::makers::js::{atan2, cos, round, sin, PI};
use crate::mesh::js_hypot;

/// A picture pair in the renderer's color32 shape.
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    pub albedo: Img,
    pub emission: Img,
}

/// SD_STEPS_RECORD: the Steps' records in the realm's archive.
pub struct StepsRecords {
    pub drift: u32,
    pub riser: u32,
    /// The Beat's twelve frames, frame 0 at XII.
    pub beat: [u32; 12],
    pub falter: u32,
    /// The Crumble at rest, then its three stages.
    pub crumble: [u32; 4],
    pub parts: u32,
    pub parts_dark: u32,
}
pub const SD_STEPS_RECORD: StepsRecords = StepsRecords {
    drift: 60,
    riser: 61,
    beat: [22, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72],
    falter: 73,
    crumble: [21, 74, 75, 76],
    parts: 77,
    parts_dark: 78,
};
pub const SD_STEPS_CRACKED_RECORD: u32 = 21;
pub const SD_STEPS_BEAT_RECORD: u32 = 22;
pub const SD_BEAT_EMBER_FRAME: usize = 10;
pub const SD_BEAT_EMBER_HOURS: f64 = 2.0;

/// An atlas cell: [x, y, w, h] texels, y from the first row.
pub type Cell = [i64; 4];

/// SD_STEPS_ATLAS / SD_RISER_ATLAS: a kind's atlas.
#[derive(Clone, Copy, Debug)]
pub struct StepAtlas {
    pub w: i64,
    pub h: i64,
    pub top: Cell,
    pub side: Cell,
    pub line: Cell,
    pub bevel: Cell,
    pub under: Cell,
}
pub const SD_STEPS_ATLAS: StepAtlas = StepAtlas {
    w: 128,
    h: 64,
    top: [0, 0, 64, 64],
    side: [64, 0, 64, 16],
    line: [64, 16, 64, 4],
    bevel: [64, 20, 64, 4],
    under: [64, 24, 64, 40],
};
pub const SD_RISER_ATLAS: StepAtlas = StepAtlas {
    w: 128,
    h: 64,
    top: [0, 0, 64, 64],
    side: [64, 0, 64, 52],
    line: [64, 52, 64, 4],
    bevel: [64, 56, 64, 4],
    under: [64, 60, 64, 4],
};

/// SD_PARTS_ATLAS.
pub struct PartsAtlas {
    pub w: i64,
    pub h: i64,
    pub rod: Cell,
    pub gear: Cell,
    pub rim: Cell,
    pub stone: Cell,
    pub rune: Cell,
    pub cap: Cell,
    pub vane: Cell,
    pub grit: Cell,
    pub dark: Cell,
}
pub const SD_PARTS_ATLAS: PartsAtlas = PartsAtlas {
    w: 64,
    h: 64,
    rod: [0, 0, 8, 64],
    gear: [8, 0, 24, 24],
    rim: [8, 24, 24, 8],
    stone: [32, 0, 16, 32],
    rune: [48, 0, 16, 32],
    cap: [32, 32, 16, 16],
    vane: [48, 32, 16, 16],
    grit: [8, 32, 8, 8],
    dark: [16, 32, 16, 16],
};
pub const SD_STEP_BEVEL: f64 = 0.06;
pub const SD_STEP_LINE: f64 = 0.05;

/// SD_STEPS_GLOW: the lights' rungs.
pub struct StepsGlow {
    pub line: f64,
    pub lip: f64,
    pub tick: f64,
    pub hand: f64,
    pub falter: f64,
    pub sector: f64,
    pub crack: [f64; 4],
    pub rune: f64,
}
pub const SD_STEPS_GLOW: StepsGlow = StepsGlow {
    line: 0.5,
    lip: 0.65,
    tick: 1.0,
    hand: 1.0,
    falter: 0.12,
    sector: 0.1,
    crack: [0.18, 0.35, 0.55, 0.85],
    rune: 0.8,
};

/// SD_STEPS_PALETTE: every colour a Steps' picture may wear.
pub fn steps_palette() -> Vec<Rgb> {
    let r = &SD_RAMP;
    palette_of(&[&r.basalt, &r.brass, &r.verdigris, &r.void, &r.bronze])
}

pub(crate) fn rgb255(c: [f64; 3]) -> Rgb {
    c.map(|v| round(v * 255.0) as u8)
}
fn gold() -> Rgb {
    rgb255(SD_LIGHT.gold)
}
fn ember() -> Rgb {
    rgb255(SD_LIGHT.ember)
}
const BLACK: Rgb = [0, 0, 0];

/// sdStepsArt.js fill: `f(s, t, x, y)` the colour of each texel (image x, y), None to leave it.
fn fill(img: &mut Img, cell: Cell, mut f: impl FnMut(f64, f64, f64, f64) -> Option<Rgb>) {
    let [x0, y0, w, h] = cell;
    for y in 0..h {
        for x in 0..w {
            let c = f((x as f64 + 0.5) / w as f64, (y as f64 + 0.5) / h as f64, (x0 + x) as f64, (y0 + y) as f64);
            if let Some(c) = c {
                put(img, (x0 + x) as f64, (y0 + y) as f64, c);
            }
        }
    }
}

fn size_of(kind: &str) -> Size {
    match kind {
        "drift" => SD_DRIFT_SIZE,
        "crumble" => SD_CRUMBLE_SIZE,
        _ => SD_BEAT_SIZE,
    }
}
fn top_metres(kind: &str, s: f64, t: f64) -> (f64, f64) {
    let size = size_of(kind);
    ((s - 0.5) * (size.w - 2.0 * SD_STEP_BEVEL), (t - 0.5) * (size.d - 2.0 * SD_STEP_BEVEL))
}

fn paint_rim(albedo: &mut Img, emission: &mut Img, a: &StepAtlas, col: Rgb, k: f64) {
    let br = &SD_RAMP.brass;
    fill(albedo, a.line, |_, t, _, _| Some(if t < 0.5 { step(br, 5.0) } else { step(br, 4.0) }));
    fill(emission, a.line, |_, t, _, _| Some(scale(col, if t < 0.5 { k } else { k * 0.7 })));
    fill(albedo, a.bevel, |_, t, x, y| Some(ramp(br, 0.62 + 0.25 * (1.0 - t), x, y)));
}

fn paint_brass_side(albedo: &mut Img, a: &StepAtlas, seed: u32) {
    let (br, vg) = (&SD_RAMP.brass, &SD_RAMP.verdigris);
    let g = noise_field(seed, 8, a.w as f64, a.h as f64, None);
    fill(albedo, a.side, |_, t, x, y| Some(ramp(br, 0.42 - 0.3 * t + 0.12 * g(x, y), x, y)));
    let [x0, y0, w, h] = a.side;
    for x in 0..w {
        put(albedo, (x0 + x) as f64, y0 as f64, step(br, 4.0));
        put(albedo, (x0 + x) as f64, (y0 + h - 1) as f64, step(vg, 1.0));
    }
    let mut x = 4;
    while x < w {
        rivet(albedo, (x0 + x) as f64, (y0 + h / 2) as f64, step(br, 3.0), step(br, 0.0), step(br, 5.0));
        x += 8;
    }
}

fn blank(a: &StepAtlas) -> (Img, Img) {
    (super::pixel_kit::image(a.w as usize, a.h as usize), super::pixel_kit::image(a.w as usize, a.h as usize))
}

/// driftArt: the Drift's brass deck.
pub fn drift_art(seed: u32) -> Art {
    let a = &SD_STEPS_ATLAS;
    let (br, bz, vo) = (&SD_RAMP.brass, &SD_RAMP.bronze, &SD_RAMP.void);
    let (mut albedo, mut emission) = blank(a);
    let g = noise_field(seed, 8, a.w as f64, a.h as f64, None);
    fill(&mut albedo, a.top, |_, _, x, y| {
        let e = x.min(y).min(63.0 - x).min(63.0 - y);
        if e < 5.0 {
            let lip = if e == 0.0 {
                0.3
            } else if e == 4.0 {
                -0.25
            } else {
                0.0
            };
            return Some(ramp(br, 0.5 + 0.2 * g(x, y) + lip, x, y));
        }
        let (xi, yi) = (x as i64, y as i64);
        let dx = xi.rem_euclid(6) as f64 - 2.5;
        let dy = ((yi + 3 * ((xi / 6) & 1)) % 6) as f64 - 2.5;
        let raised = dx.abs() + dy.abs() < 2.2;
        Some(if raised { ramp(bz, 0.55 + 0.2 * g(x, y), x, y) } else { ramp(bz, 0.2 + 0.15 * g(x, y), x, y) })
    });
    for k in 0..8 {
        let p = (4 + k * 8) as f64;
        for (x, y) in [(p, 2.0), (p, 61.0), (2.0, p), (61.0, p)] {
            rivet(&mut albedo, x, y, step(br, 4.0), step(br, 1.0), step(br, 5.0));
        }
    }
    for ex in [5, 58] {
        fill(&mut albedo, [ex - 4, 28, 9, 9], |s, t, _, _| {
            let r = js_hypot(&[s - 0.5, t - 0.5]);
            if r < 0.2 {
                Some(step(vo, 0.0))
            } else if r < 0.5 {
                Some(step(br, if r < 0.32 { 5.0 } else { 3.0 }))
            } else {
                None
            }
        });
    }
    paint_brass_side(&mut albedo, a, seed + 1);
    paint_rim(&mut albedo, &mut emission, a, gold(), SD_STEPS_GLOW.line);
    fill(&mut albedo, a.under, |s, t, x, y| {
        Some(if (s - 0.5).abs() < 0.06 || (t - 0.5).abs() < 0.08 {
            ramp(br, 0.3, x, y)
        } else {
            ramp(br, 0.08 + 0.1 * g(x, y), x, y)
        })
    });
    quantize(&mut albedo, &steps_palette());
    Art { albedo, emission }
}

/// riserArt: basalt courses over a brass rack-channel, its top the Hour's flags.
pub fn riser_art(seed: u32) -> Art {
    let a = &SD_RISER_ATLAS;
    let (br, ba) = (&SD_RAMP.brass, &SD_RAMP.basalt);
    let (mut albedo, mut emission) = blank(a);
    let g = noise_field(seed, 8, a.w as f64, a.h as f64, None);
    let mut r = rng(seed);
    let shade: Vec<f64> = (0..64).map(|_| r()).collect();
    fill(&mut albedo, a.top, |_, _, x, y| {
        let e = x.min(y).min(63.0 - x).min(63.0 - y);
        if e < 3.0 {
            return Some(ramp(br, 0.45 + if e == 0.0 { 0.3 } else { 0.0 }, x, y));
        }
        let (xi, yi) = (x as i64, y as i64);
        if (xi - 3) % 29 == 0 || (yi - 3) % 29 == 0 {
            return Some(step(ba, 0.0));
        }
        let i = (((xi - 3) / 29) * 3 + (yi - 3) / 29) & 63;
        Some(ramp(ba, 0.35 + 0.35 * shade[i as usize] + 0.1 * g(x, y), x, y))
    });
    let [sx0, sy0, sw, _] = a.side;
    fill(&mut albedo, a.side, |_, _, x, y| {
        let (lx, ly) = (x as i64 - sx0, y as i64 - sy0);
        let row = ly / 8;
        let off = (row & 1) * 8;
        let (bx, by) = ((lx + off) % 16, ly % 8);
        let mid = (lx as f64 - sw as f64 / 2.0 + 0.5).abs();
        if mid < 10.0 {
            return Some(if mid > 8.0 { step(br, 1.0) } else { ramp(br, 0.12 + 0.08 * g(x, y), x, y) });
        }
        if bx == 0 || by == 7 {
            return Some(step(ba, 0.0));
        }
        let i = (row * 5 + ((lx + off) / 16) * 3) & 63;
        Some(ramp(ba, 0.3 + 0.4 * shade[i as usize] + if by == 0 { 0.15 } else { 0.0 }, x, y))
    });
    paint_rim(&mut albedo, &mut emission, a, gold(), SD_STEPS_GLOW.lip);
    fill(&mut albedo, a.under, |_, _, _, _| Some(step(ba, 1.0)));
    quantize(&mut albedo, &steps_palette());
    Art { albedo, emission }
}

fn seg_dist(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let l = dx * dx + dy * dy;
    let l = if l == 0.0 { 1.0 } else { l };
    let t = (((px - ax) * dx + (py - ay) * dy) / l).clamp(0.0, 1.0);
    js_hypot(&[px - ax - t * dx, py - ay - t * dy])
}

/// hourAngle: an hour's clockwise angle from XII (+z), III at +x.
pub fn hour_angle(x: f64, z: f64) -> f64 {
    let a = atan2(x, z);
    if a < 0.0 {
        a + PI * 2.0
    } else {
        a
    }
}

/// SD_BEAT_DIAL: the Beat's dial, metres of the plate.
pub struct BeatDial {
    pub bezel0: f64,
    pub bezel1: f64,
    pub tick0: f64,
    pub tick1: f64,
    pub tick_w: f64,
    pub hand: f64,
    pub hand_w: f64,
    pub hub: f64,
}
pub const SD_BEAT_DIAL: BeatDial =
    BeatDial { bezel0: 1.04, bezel1: 1.18, tick0: 0.7, tick1: 0.95, tick_w: 0.11, hand: 0.9, hand_w: 0.07, hub: 0.14 };

/// beatHandAngle: frame k's hand, clockwise from XII.
pub fn beat_hand_angle(k: f64) -> f64 {
    ((12.0 - k) / 12.0) * PI * 2.0
}
/// beatTickLit: whether frame k lights hour h.
pub fn beat_tick_lit(k: f64, h: f64) -> bool {
    h >= 1.0 && h < 12.0 - k
}

/// beatArt's options: the warning light (sRGB) and whether the rim line is dashed then.
pub struct BeatOpts {
    pub warn: Rgb,
    pub dash: bool,
}
impl Default for BeatOpts {
    fn default() -> Self {
        Self { warn: ember(), dash: false }
    }
}

/// beatArt: a Beat frame `k` (0..11), or faltered.
pub fn beat_art(k: usize, faltered: bool, seed: u32, o: &BeatOpts) -> Art {
    let a = &SD_STEPS_ATLAS;
    let (br, vo) = (&SD_RAMP.brass, &SD_RAMP.void);
    let (mut albedo, mut emission) = blank(a);
    let g = noise_field(seed, 8, a.w as f64, a.h as f64, None);
    let d = &SD_BEAT_DIAL;
    let kf = k as f64;
    let is_ember = k >= SD_BEAT_EMBER_FRAME;
    let col = if is_ember { o.warn } else { gold() };
    let f = if faltered { SD_STEPS_GLOW.falter / SD_STEPS_GLOW.tick } else { 1.0 };
    let ha = beat_hand_angle(kf);
    let (hx, hz) = (sin(ha), cos(ha));
    let sector = (SD_BEAT_EMBER_HOURS / 12.0) * PI * 2.0;
    let in_hand = |mx: f64, mz: f64| {
        let hal = mx * hx + mz * hz;
        let hac = (mx * hz - mz * hx).abs();
        let spade = if hal > d.hand * 0.55 && hal < d.hand * 0.8 { 0.05 } else { 0.0 };
        hal > 0.0 && hal < d.hand && hac < d.hand_w / 2.0 + spade
    };
    // The tick nearest (mx, mz): its hour, and whether the point is on it.
    let tick = |mx: f64, mz: f64, a: f64| {
        let h = round((a / (PI * 2.0)) * 12.0) % 12.0;
        let ta = (h / 12.0) * PI * 2.0;
        let along = mx * sin(ta) + mz * cos(ta);
        let across = mx * cos(ta) - mz * sin(ta);
        let on =
            along > d.tick0 && along < d.tick1 && across.abs() < (d.tick_w / 2.0) * if h == 0.0 { 1.8 } else { 1.0 };
        (h, on)
    };
    fill(&mut albedo, a.top, |s, t, x, y| {
        let (mx, mz) = top_metres("beat", s, t);
        let r = js_hypot(&[mx, mz]);
        let an = hour_angle(mx, mz);
        let e = x.min(y).min(63.0 - x).min(63.0 - y);
        let mut c = ramp(br, 0.1 + 0.12 * g(x, y), x, y);
        if e < 2.0 {
            c = step(br, if e == 0.0 { 4.0 } else { 1.0 });
        }
        if r > d.bezel0 && r < d.bezel1 {
            c = step(
                br,
                if r < d.bezel0 + 0.05 {
                    5.0
                } else if r > d.bezel1 - 0.04 {
                    1.0
                } else {
                    4.0
                },
            );
        } else if r < d.bezel0 && r > d.tick0 - 0.08 && an < sector {
            c = ramp(vo, 0.62, x, y);
        }
        let (h, on) = tick(mx, mz, an);
        if on {
            c = step(br, if h == 0.0 || beat_tick_lit(kf, h) { 5.0 } else { 1.0 });
        }
        if r < d.hub {
            c = if r < d.hub * 0.45 { step(br, 5.0) } else { step(br, 0.0) };
        }
        if in_hand(mx, mz) {
            c = step(br, 5.0);
        }
        Some(c)
    });
    let em = ember();
    fill(&mut emission, a.top, |s, t, _, _| {
        let (mx, mz) = top_metres("beat", s, t);
        let r = js_hypot(&[mx, mz]);
        let an = hour_angle(mx, mz);
        if r < d.hub {
            return Some(BLACK);
        }
        if in_hand(mx, mz) {
            return Some(scale(col, SD_STEPS_GLOW.hand * f));
        }
        let (h, on) = tick(mx, mz, an);
        if on {
            return Some(if h == 0.0 {
                scale(gold(), 0.3 * f)
            } else if beat_tick_lit(kf, h) {
                scale(col, SD_STEPS_GLOW.tick * f)
            } else {
                BLACK
            });
        }
        if r < d.bezel0 && r > d.tick0 - 0.08 && an < sector {
            return Some(scale(
                if is_ember { o.warn } else { em },
                SD_STEPS_GLOW.sector * if is_ember { 2.5 * f } else { 1.0 },
            ));
        }
        Some(BLACK)
    });
    paint_brass_side(&mut albedo, a, seed + 1);
    paint_rim(&mut albedo, &mut emission, a, col, SD_STEPS_GLOW.line * f);
    if o.dash && is_ember {
        fill(&mut emission, a.line, |_, _, x, _| if ((x as i64 >> 2) & 1) == 1 { Some(BLACK) } else { None });
    }
    fill(&mut albedo, a.under, |_, _, x, y| Some(ramp(br, 0.1 + 0.12 * g(x, y), x, y)));
    quantize(&mut albedo, &steps_palette());
    Art { albedo, emission }
}

/// SD_CRUMBLE_CRACKS: the Crumble's two main cracks (metres of its top) and five branches.
#[derive(Clone, Debug, PartialEq)]
pub struct Cracks {
    pub at: [f64; 2],
    pub across: Vec<[f64; 2]>,
    pub along: Vec<[f64; 2]>,
    pub branches: Vec<[[f64; 2]; 2]>,
}

/// SD_CRUMBLE_CRACKS, from its fixed seed.
pub fn crumble_cracks() -> Cracks {
    let mut r = rng(0x5d7b);
    let (w, d) = (SD_CRUMBLE_SIZE.w / 2.0, SD_CRUMBLE_SIZE.d / 2.0);
    let mut j = |k: f64| (r() - 0.5) * k;
    let at = [j(0.5), j(0.5)];
    let run = |from: [f64; 2], to: [f64; 2], n: usize, wob: [f64; 2], j: &mut dyn FnMut(f64) -> f64| {
        let mut pts = vec![from];
        for i in 1..n {
            let u = i as f64 / n as f64;
            let x = from[0] + (to[0] - from[0]) * u + wob[0] * j(1.0);
            let z = from[1] + (to[1] - from[1]) * u + wob[1] * j(1.0);
            pts.push([x, z]);
        }
        pts.push(to);
        pts
    };
    let (ax, bx, az, bz) = (j(1.2), j(1.2), j(1.2), j(1.2));
    let mut across = run([-w, az], at, 3, [0.0, 0.35], &mut j);
    across.extend(run(at, [w, bz], 3, [0.0, 0.35], &mut j).into_iter().skip(1));
    let mut along = run([ax, -d], at, 3, [0.35, 0.0], &mut j);
    along.extend(run(at, [bx, d], 3, [0.35, 0.0], &mut j).into_iter().skip(1));
    let mut branches = Vec::new();
    for k in 0..5usize {
        let src = if k & 1 == 1 { across[1 + k % 3] } else { along[1 + k % 3] };
        let a = r() * PI * 2.0;
        let l = 0.25 + r() * 0.3;
        branches.push([src, [src[0] + cos(a) * l, src[1] + sin(a) * l]]);
    }
    Cracks { at, across, along, branches }
}

/// SD_CRACK_STAGES: (core, lip, branch) widths at rest and each stage.
pub const SD_CRACK_STAGES: [(f64, f64, bool); 4] =
    [(0.022, 0.06, false), (0.035, 0.075, false), (0.05, 0.095, true), (0.07, 0.12, true)];

/// crackDistance: from a point of the top to the main cracks, and to the branches.
pub fn crack_distance(c: &Cracks, x: f64, z: f64) -> (f64, f64) {
    let (mut main, mut branch) = (f64::INFINITY, f64::INFINITY);
    for pts in [&c.across, &c.along] {
        for j in 1..pts.len() {
            main = main.min(seg_dist(x, z, pts[j - 1][0], pts[j - 1][1], pts[j][0], pts[j][1]));
        }
    }
    for [a, b] in &c.branches {
        branch = branch.min(seg_dist(x, z, a[0], a[1], b[0], b[1]));
    }
    (main, branch)
}

/// crumbleArt: the Crumble at stage `n` (0 at rest, 1-3 under a foot).
pub fn crumble_art(n: usize, seed: u32) -> Art {
    let a = &SD_STEPS_ATLAS;
    let ba = &SD_RAMP.basalt;
    let (mut albedo, mut emission) = blank(a);
    let g = noise_field(seed, 6, a.w as f64, a.h as f64, None);
    let (core, lip, branch) = SD_CRACK_STAGES[n];
    let k = SD_STEPS_GLOW.crack[n];
    let col = ember();
    let hot = SD_RAMP.void[4];
    let cracks = crumble_cracks();
    let crack = |mx: f64, mz: f64| {
        let (m, b) = crack_distance(&cracks, mx, mz);
        if branch {
            m.min(b * 1.4)
        } else {
            m.min(b * 2.2)
        }
    };
    fill(&mut albedo, a.top, |s, t, x, y| {
        let (mx, mz) = top_metres("crumble", s, t);
        let d = crack(mx, mz);
        let e = x.min(y).min(63.0 - x).min(63.0 - y);
        Some(if d < core {
            hot
        } else if d < lip {
            step(ba, 0.0)
        } else if e == 0.0 {
            step(ba, 3.0)
        } else {
            ramp(ba, 0.28 + 0.35 * g(x, y), x, y)
        })
    });
    fill(&mut emission, a.top, |s, t, _, _| {
        let (mx, mz) = top_metres("crumble", s, t);
        let d = crack(mx, mz);
        Some(if d < core {
            scale(col, k)
        } else if d < lip {
            scale(col, k * 0.18)
        } else {
            BLACK
        })
    });
    let [x0, y0, w, h] = a.side;
    fill(&mut albedo, a.side, |_, _, x, y| {
        Some(ramp(ba, 0.22 + 0.25 * g(x, y * 3.0) + if y as i64 - y0 == 0 { 0.25 } else { 0.0 }, x, y))
    });
    for pts in [&cracks.across, &cracks.along] {
        for p in [pts[0], pts[pts.len() - 1]] {
            let u = if (p[0].abs() - SD_CRUMBLE_SIZE.w / 2.0).abs() < 1e-6 {
                p[1] / SD_CRUMBLE_SIZE.d + 0.5
            } else {
                p[0] / SD_CRUMBLE_SIZE.w + 0.5
            };
            let cx = x0 as f64 + round(u * (w - 1) as f64);
            for yy in 0..h {
                let wob = round(sin(yy as f64 * 1.7 + cx) * 0.8);
                put(&mut albedo, cx + wob, (y0 + yy) as f64, hot);
                put(&mut emission, cx + wob, (y0 + yy) as f64, scale(col, k * (1.0 - yy as f64 / h as f64)));
            }
        }
    }
    paint_rim(&mut albedo, &mut emission, a, if n >= 3 { ember() } else { gold() }, SD_STEPS_GLOW.line);
    fill(&mut albedo, a.under, |_, _, x, y| Some(ramp(ba, 0.1 + 0.2 * g(x, y), x, y)));
    quantize(&mut albedo, &steps_palette());
    Art { albedo, emission }
}

/// partsArt: the rods, gears, waystones (rune lit or dark), the vane and the grit.
pub fn parts_art(lit: bool, seed: u32) -> Art {
    let p = &SD_PARTS_ATLAS;
    let (br, ba) = (&SD_RAMP.brass, &SD_RAMP.basalt);
    let mut albedo = super::pixel_kit::image(p.w as usize, p.h as usize);
    let mut emission = super::pixel_kit::image(p.w as usize, p.h as usize);
    let g = noise_field(seed, 8, p.w as f64, p.h as f64, None);
    fill(&mut albedo, p.rod, |s, _, _, _| {
        Some(step(
            br,
            if s < 0.3 {
                4.0
            } else if s < 0.7 {
                3.0
            } else {
                1.0
            },
        ))
    });
    fill(&mut albedo, p.gear, |s, t, x, y| {
        let r = js_hypot(&[s - 0.5, t - 0.5]);
        Some(if r < 0.12 {
            step(br, 0.0)
        } else if r < 0.18 {
            step(br, 4.0)
        } else if ((((atan2(s - 0.5, t - 0.5) / PI) * 3.0 + 6.0) % 1.0) - 0.5).abs() < 0.12 && r < 0.42 {
            step(br, 1.0)
        } else {
            ramp(br, 0.45 + 0.2 * g(x, y), x, y)
        })
    });
    fill(&mut albedo, p.rim, |_, t, _, _| Some(step(br, if t < 0.3 { 5.0 } else { 3.0 })));
    fill(&mut albedo, p.stone, |_, t, x, y| {
        Some(if (t * 8.0).floor() != ((t - 1.0 / 32.0) * 8.0).floor() {
            step(ba, 0.0)
        } else {
            ramp(ba, 0.35 + 0.3 * g(x, y), x, y)
        })
    });
    fill(&mut albedo, p.rune, |_, _, x, y| Some(ramp(ba, 0.3 + 0.25 * g(x, y), x, y)));
    let rune = |s: f64, t: f64| {
        let x = ((s - 0.5) * 0.27).abs();
        let y = (t - 0.55) * 0.85;
        (x < 0.022 && y > -0.14 && y < 0.05) || ((0.03..0.14).contains(&y) && x < 0.065 * (1.0 - (y - 0.03) / 0.11))
    };
    fill(&mut albedo, p.rune, |s, t, _, _| rune(s, t).then(|| step(br, if lit { 5.0 } else { 2.0 })));
    let gl = gold();
    fill(&mut emission, p.rune, |s, t, _, _| {
        Some(if rune(s, t) && lit { scale(gl, SD_STEPS_GLOW.rune) } else { BLACK })
    });
    fill(&mut albedo, p.cap, |_, t, x, y| Some(ramp(br, 0.5 + 0.3 * (1.0 - t), x, y)));
    bevel(&mut albedo, p.cap[0], p.cap[1], p.cap[2], p.cap[3], step(br, 5.0), step(br, 1.0));
    fill(&mut albedo, p.vane, |_, _, x, y| Some(ramp(br, 0.55 + 0.25 * g(x, y), x, y)));
    fill(&mut albedo, p.grit, |_, _, x, y| Some(step(ba, if (x as i64 + y as i64) & 1 == 1 { 3.0 } else { 2.0 })));
    fill(&mut albedo, p.dark, |_, _, _, _| Some(step(br, 0.0)));
    quantize(&mut albedo, &steps_palette());
    Art { albedo, emission }
}

/// crackedArt: the Crumble at rest.
pub fn cracked_art() -> Art {
    crumble_art(0, 0x5d93)
}

/// stepsArt: every picture the Steps wear, by record.
pub fn steps_art() -> Vec<(u32, Art)> {
    let r = &SD_STEPS_RECORD;
    let o = BeatOpts::default();
    let mut out = vec![(r.crumble[0], crumble_art(0, 0x5d93)), (r.beat[0], beat_art(0, false, 0x5d92, &o))];
    out.push((r.drift, drift_art(0x5d90)));
    out.push((r.riser, riser_art(0x5d91)));
    for k in 1..12 {
        out.push((r.beat[k], beat_art(k, false, 0x5d92, &o)));
    }
    out.push((r.falter, beat_art(11, true, 0x5d92, &o)));
    for n in 1..4 {
        out.push((r.crumble[n], crumble_art(n, 0x5d93)));
    }
    out.push((r.parts, parts_art(true, 0x5d94)));
    out.push((r.parts_dark, parts_art(false, 0x5d94)));
    out
}
