//! A title's animated plate, ported from `src/ui/titleFlame.js`: each plate style (fire, rays, void, pulse, gears)
//! paints a strip of frames off a seeded periodic noise, so the plate loops whole and tiles. The JS shows the strip as a
//! stepped CSS background; here the strip is an RGBA image the app uploads and draws a frame at a time
//! ([`flame_frame_index`]). The metal plates ([`TITLE_PLATE`]) are CSS gradients in the JS; their colours are kept.

use std::f64::consts::PI;

/// Clear rows at a frame's foot, so a scaled plate never samples the next frame.
pub const GUTTER: usize = 2;

/// One of `TITLE_FLAME` (src/ui/playerBadge.js): a style and its palette.
#[derive(Debug, Clone, PartialEq)]
pub struct FlameSpec {
    pub key: &'static str,
    pub style: &'static str,
    pub w: usize,
    pub h: usize,
    pub frames: usize,
    pub seconds: f64,
    pub seed: i32,
    pub tongues: u32,
    pub embers: u32,
    pub haze: [f64; 4],
    pub root: [[f64; 3]; 4],
    pub tips: [[f64; 3]; 4],
    pub rim: Option<[f64; 3]>,
    pub ink: &'static str,
    pub glow: [f64; 3],
}

const BRASS: [[f64; 3]; 4] =
    [[0.361, 0.239, 0.071], [0.659, 0.459, 0.106], [0.788, 0.588, 0.227], [0.953, 0.843, 0.541]];
const AETHER: [[f64; 3]; 4] =
    [[0.047, 0.208, 0.322], [0.247, 0.722, 1.0], [0.624, 0.976, 0.988], [0.624, 0.976, 0.988]];

/// `TITLE_FLAME`, as the JS evaluates it.
pub fn title_flames() -> Vec<FlameSpec> {
    let base = |key, style, frames, seconds, seed, tongues, embers| FlameSpec {
        key,
        style,
        w: 128,
        h: 48,
        frames,
        seconds,
        seed,
        tongues,
        embers,
        haze: [0.0; 4],
        root: [[0.0; 3]; 4],
        tips: [[0.0; 3]; 4],
        rim: None,
        ink: "",
        glow: [0.0; 3],
    };
    vec![
        FlameSpec {
            haze: [0.09, 0.043, 0.29, 0.62],
            root: [[0.09, 0.043, 0.29], [0.247, 0.388, 1.0], [0.6, 0.851, 1.0], [0.957, 0.933, 1.0]],
            tips: [[0.09, 0.043, 0.29], [0.561, 0.357, 1.0], [0.839, 0.722, 1.0], [0.957, 0.933, 1.0]],
            ink: "#0b0620",
            glow: [0.561, 0.357, 1.0],
            ..base("genesis", "fire", 24, 1.6, 7, 5, 12)
        },
        FlameSpec {
            haze: [0.18, 0.071, 0.024, 0.7],
            root: [[0.18, 0.071, 0.024], [1.0, 0.478, 0.18], [0.929, 0.765, 0.141], [1.0, 0.953, 0.769]],
            tips: [[1.0, 0.478, 0.18], [0.929, 0.765, 0.141], [1.0, 0.953, 0.769], [1.0, 0.953, 0.769]],
            ink: "#2a1003",
            glow: [1.0, 0.478, 0.18],
            ..base("dawnbringer", "rays", 24, 2.4, 13, 7, 10)
        },
        FlameSpec {
            haze: [0.031, 0.012, 0.102, 0.86],
            root: [[0.031, 0.012, 0.102], [0.416, 0.169, 0.851], [0.655, 0.482, 1.0], [0.976, 0.929, 0.988]],
            tips: [[0.655, 0.482, 1.0], [0.976, 0.929, 0.988], [0.976, 0.929, 0.988], [0.976, 0.929, 0.988]],
            ink: "#05010f",
            glow: [0.655, 0.482, 1.0],
            ..base("voidwalker", "void", 24, 3.2, 29, 4, 16)
        },
        FlameSpec {
            haze: [0.122, 0.008, 0.02, 0.66],
            root: [[0.122, 0.008, 0.02], [0.765, 0.071, 0.169], [1.0, 0.294, 0.169], [1.0, 0.788, 0.302]],
            tips: [[0.122, 0.008, 0.02], [0.765, 0.071, 0.169], [1.0, 0.294, 0.169], [0.988, 0.729, 0.612]],
            rim: Some([1.0, 0.788, 0.302]),
            ink: "#1a0204",
            glow: [1.0, 0.294, 0.169],
            ..base("eternalchampion", "fire", 24, 1.6, 11, 5, 14)
        },
        FlameSpec {
            haze: [0.361, 0.239, 0.071, 0.92],
            root: BRASS,
            tips: AETHER,
            ink: "#071a26",
            glow: [0.247, 0.722, 1.0],
            ..base("heartwaker", "pulse", 32, 4.0, 41, 3, 0)
        },
        FlameSpec {
            haze: [0.361, 0.239, 0.071, 0.92],
            root: BRASS,
            tips: AETHER,
            ink: "#1e1404",
            glow: [0.247, 0.722, 1.0],
            ..base("numidiumecho", "gears", 24, 3.0, 53, 16, 8)
        },
    ]
}

/// One metal plate of `TITLE_PLATE`: rim and face stops (CSS colours, top to bottom or left to right `across`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetalPlate {
    pub key: &'static str,
    pub rim: &'static [&'static str],
    pub across: bool,
    pub face: &'static [&'static str],
    pub rivet: &'static str,
    pub ink: &'static str,
    pub glow: Option<&'static str>,
}

/// `TITLE_PLATE`.
pub const TITLE_PLATE: [MetalPlate; 4] = [
    MetalPlate {
        key: "wyrmrider",
        rim: &["#f2d48a", "#8a5a1e"],
        across: false,
        face: &["#c8913a", "#7a4f18", "#5c3a10"],
        rivet: "#ffe7a6",
        ink: "#3a2208",
        glow: None,
    },
    MetalPlate {
        key: "aetherrider",
        rim: &["#bfefff", "#2f7fd0"],
        across: false,
        face: &["#2a5f9e", "#1b3c78", "#3b2470"],
        rivet: "#c9a9ff",
        ink: "#0b1638",
        glow: Some("#7fd4ff"),
    },
    MetalPlate {
        key: "firstwyrmrider",
        rim: &["#ffe8a0", "#d9a441", "#7fd4ff", "#9b6bff"],
        across: true,
        face: &["#6a4310", "#23305e", "#3b2470"],
        rivet: "#ffe8a0",
        ink: "#2a1a05",
        glow: Some("#ffe8a0"),
    },
    MetalPlate {
        key: "firstaetherrider",
        rim: &["#e8fbff", "#7fd4ff", "#9b6bff", "#e8fbff"],
        across: true,
        face: &["#1b3c78", "#2a1f5e", "#1b3c78"],
        rivet: "#e8fbff",
        ink: "#0b1638",
        glow: Some("#9b6bff"),
    },
];

/// The frame a plate shows `t` seconds into its loop (the CSS `steps(frames)` animation over `seconds`).
pub fn flame_frame_index(spec: &FlameSpec, t: f64) -> usize {
    let k = (t / spec.seconds).rem_euclid(1.0);
    ((k * spec.frames as f64).floor() as usize).min(spec.frames - 1)
}

/// `hash2`: a seeded 0..1 for an integer pair.
fn hash2(x: i32, y: i32, seed: i32) -> f64 {
    let h =
        x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(seed.wrapping_mul(2147483647));
    let h = h as u32;
    let h = ((h ^ (h >> 13)) as i32).wrapping_mul(1274126177) as u32;
    (h ^ (h >> 16)) as f64 / 4294967296.0
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Value noise periodic in x by `px` cells and in y by `py`.
fn noise(x: f64, y: f64, px: f64, py: f64, seed: i32) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (fade(x - xi), fade(y - yi));
    let w = |a: f64, b: f64| hash2((((a % px) + px) % px) as i32, (((b % py) + py) % py) as i32, seed);
    let (a, b, c, d) = (w(xi, yi), w(xi + 1.0, yi), w(xi, yi + 1.0), w(xi + 1.0, yi + 1.0));
    a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy
}

fn fbm(x: f64, y: f64, px: f64, py: f64, seed: i32) -> f64 {
    let (mut s, mut amp, mut k) = (0.0, 0.5, 1.0);
    for o in 0..4 {
        s += amp * noise(x * k, y * k, px * k, py * k, seed + o * 101);
        amp *= 0.5;
        k *= 2.0;
    }
    s / 0.9375
}

fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn ramp(stops: &[[f64; 3]], t: f64) -> [f64; 3] {
    let f = t.clamp(0.0, 1.0) * (stops.len() - 1) as f64;
    let i = (stops.len() - 2).min(f.floor() as usize);
    mix(stops[i], stops[i + 1], f - i as f64)
}

/// `wrapped`: how far `u` is from `c` round the strip, -0.5..0.5.
fn wrapped(u: f64, c: f64) -> f64 {
    ((((u - c) % 1.0) + 1.5) % 1.0) - 0.5
}

/// A `Uint8ClampedArray` store: NaN is 0, clamped, rounded half to even.
fn put(v: f64) -> u8 {
    if v.is_nan() {
        0
    } else {
        v.clamp(0.0, 255.0).round_ties_even() as u8
    }
}

/// `c` laid over the pixel at `at` with cover `a`, unpremultiplied.
fn over(data: &mut [u8], at: usize, c: [f64; 3], a: f64) {
    if a.is_nan() || a <= 0.0 {
        return;
    }
    let fa = a.min(1.0);
    let ba = data[at + 3] as f64 / 255.0;
    let oa = fa + ba * (1.0 - fa);
    for i in 0..3 {
        data[at + i] = put((c[i] * 255.0 * fa + data[at + i] as f64 * ba * (1.0 - fa)) / oa.max(1e-3));
    }
    data[at + 3] = put(oa * 255.0);
}

fn set(data: &mut [u8], at: usize, c: [f64; 3], a: f64) {
    for i in 0..3 {
        data[at + i] = put(c[i] * 255.0);
    }
    data[at + 3] = put(a * 255.0);
}

#[allow(clippy::too_many_arguments)]
fn glow_dot(spec: &FlameSpec, f: usize, data: &mut [u8], ex: f64, ey: f64, c: [f64; 3], g: f64, spread: f64) {
    let (w, h) = (spec.w as i64, spec.h as i64);
    for dy in -2i64..=2 {
        for dx in -2i64..=2 {
            let py = js_round(ey) + dy;
            let px = (((js_round(ex) + dx) % w) + w) % w;
            if py < 0 || py >= h - GUTTER as i64 {
                continue;
            }
            let k = g * (-((dx * dx + dy * dy) as f64) / spread).exp();
            if k < 0.02 {
                continue;
            }
            let at = ((f as i64 * h + py) * w + px) as usize * 4;
            let a = data[at + 3] as f64 / 255.0;
            let na = (a + k).min(1.0);
            for i in 0..3 {
                data[at + i] = put(((data[at + i] as f64 * a + c[i] * 255.0 * k) / na.max(1e-3)).min(255.0));
            }
            data[at + 3] = put(na * 255.0);
        }
    }
}

/// `Math.round`: half up.
fn js_round(v: f64) -> i64 {
    (v + 0.5).floor() as i64
}

fn embers_into(spec: &FlameSpec, f: usize, data: &mut [u8], c: [f64; 3]) {
    let (w, h, t) = (spec.w as f64, spec.h as f64, f as f64 / spec.frames as f64);
    for e in 0..spec.embers as i32 {
        let laps = (1 + e % 2) as f64;
        let phase = hash2(e, 7, spec.seed);
        let x0 = hash2(e, 3, spec.seed);
        let climb = (t * laps + phase) % 1.0;
        let ex = ((((x0 + 0.04 * (2.0 * PI * (t * laps * 2.0 + phase)).sin()) % 1.0) + 1.0) % 1.0) * w;
        let ey = (1.0 - climb) * (h - GUTTER as f64);
        let g = (1.0 - climb).powf(1.4) * (0.6 + 0.4 * (2.0 * PI * (t * 4.0 + phase)).sin());
        glow_dot(spec, f, data, ex, ey, c, g, 1.1);
    }
}

fn paint_fire(spec: &FlameSpec, f: usize, data: &mut [u8]) {
    let (w, h) = (spec.w, spec.h);
    let tongues = spec.tongues as f64;
    let (px, py, lp) = (tongues * 2.0, 2.0, 4.0);
    let t = f as f64 / spec.frames as f64;
    let hz = spec.haze;
    for y in 0..h - GUTTER {
        let up = 1.0 - (y as f64 + 0.5) / (h - GUTTER) as f64;
        for x in 0..w {
            let u = (x as f64 + 0.5) / w as f64;
            let warp = (noise(u * tongues, up * py - t * lp, tongues, lp, spec.seed + 9) - 0.5) * 0.22 * (0.3 + up);
            let nz = fbm((u + warp) * px, up * py - t * lp, px, lp, spec.seed);
            let lick = 0.5 + 0.5 * (2.0 * PI * (u * tongues + warp * 2.0)).cos();
            let heat = nz * 0.98 + lick * 0.18 - up.powf(1.15) * 0.9 + 0.02;
            let at = ((f * h + y) * w + x) * 4;
            let smoke = hz[3]
                * (0.75 + 0.5 * (noise(u * 4.0, up * 2.0 - t * 2.0, 4.0, 2.0, spec.seed + 3) - 0.5))
                * ((1.0 - up) / 0.25 + 0.35).min(1.0);
            set(data, at, [hz[0], hz[1], hz[2]], smoke);
            if heat <= 0.06 {
                continue;
            }
            let k = ((heat - 0.06) / 0.98).clamp(0.0, 1.0);
            let c = mix(ramp(&spec.root, k), ramp(&spec.tips, k), (up * 1.4 + 0.15).min(1.0));
            let edge = ((heat - 0.06) / 0.16).min(1.0);
            let floor = 0.55 + 0.45 * (up / 0.12).min(1.0);
            let fa = edge * floor * (0.55 + k).min(1.0);
            let ba = data[at + 3] as f64 / 255.0;
            let oa = fa + ba * (1.0 - fa);
            for i in 0..3 {
                data[at + i] = put((c[i] * 255.0 * fa + data[at + i] as f64 * ba * (1.0 - fa)) / oa.max(1e-3));
            }
            data[at + 3] = put(oa * 255.0);
        }
    }
    if spec.embers > 0 {
        embers_into(spec, f, data, spec.tips[3]);
    }
    let Some(rim) = spec.rim else { return };
    for y in 0..3 {
        for x in 0..w {
            let glint = (-(wrapped((x as f64 + 0.5) / w as f64, t * 2.0) / 0.08).powi(2)).exp();
            over(data, ((f * h + y) * w + x) * 4, mix(rim, [1.0; 3], glint * 0.6), if y < 2 { 0.95 } else { 0.4 });
        }
    }
}

fn paint_rays(spec: &FlameSpec, f: usize, data: &mut [u8]) {
    let (w, h) = (spec.w, spec.h);
    let t = f as f64 / spec.frames as f64;
    let hh = h - GUTTER;
    let hz = spec.haze;
    for y in 0..hh {
        let up = 1.0 - (y as f64 + 0.5) / hh as f64;
        let sun = (1.0 - up * 1.05).max(0.0);
        for x in 0..w {
            let u = (x as f64 + 0.5) / w as f64;
            let at = ((f * h + y) * w + x) * 4;
            let sky = mix([hz[0], hz[1], hz[2]], ramp(&spec.root, 0.3 + 0.45 * sun), sun * 0.8);
            set(data, at, sky, hz[3] * (0.7 + 0.3 * sun));
            let mut ray: f64 = 0.0;
            for k in 0..spec.tongues as i32 {
                let cx =
                    (k as f64 + 0.5) / spec.tongues as f64 + 0.025 * (2.0 * PI * (t + hash2(k, 5, spec.seed))).sin();
                let half = 0.016 + 0.034 * up;
                let du = wrapped(u, cx) / half;
                let run = 0.55 + 0.45 * (2.0 * PI * (up * 1.5 - t * 2.0 + hash2(k, 9, spec.seed))).sin();
                ray = ray.max((-du * du).exp() * run * (0.6 + 0.4 * hash2(k, 1, spec.seed)) * (1.0 - 0.55 * up * up));
            }
            over(data, at, ramp(&spec.tips, 0.2 + 0.6 * ray), (ray * 1.1).min(1.0));
            over(data, at, spec.root[3], (-(up / 0.1).powi(2)).exp() * 0.55);
        }
    }
    embers_into(spec, f, data, spec.tips[3]);
}

fn paint_void(spec: &FlameSpec, f: usize, data: &mut [u8]) {
    let (w, h) = (spec.w, spec.h);
    let t = f as f64 / spec.frames as f64;
    let hh = h - GUTTER;
    let px = spec.tongues as f64 * 2.0;
    for y in 0..hh {
        let up = 1.0 - (y as f64 + 0.5) / hh as f64;
        for x in 0..w {
            let u = (x as f64 + 0.5) / w as f64;
            let at = ((f * h + y) * w + x) * 4;
            let neb = fbm(u * px, up * 2.0 - t * 2.0, px, 2.0, spec.seed);
            set(data, at, ramp(&spec.root, 0.08 + 0.5 * neb * neb), spec.haze[3]);
            let rift = (-((up - 0.5) / 0.07).powi(2)).exp()
                * (0.4 + 0.2 * (2.0 * PI * (t * 2.0 + u * spec.tongues as f64)).sin());
            over(data, at, spec.tips[0], rift);
        }
    }
    for e in 0..spec.embers as i32 {
        let laps = (1 + e % 2) as f64;
        let phase = hash2(e, 7, spec.seed);
        let x0 = hash2(e, 3, spec.seed);
        let side = if hash2(e, 5, spec.seed) < 0.5 { 1.0 } else { -1.0 };
        for s in 0..4 {
            let sf = s as f64;
            let p = (((t * laps + phase - sf * 0.025) % 1.0) + 1.0) % 1.0;
            let fall = (1.0 - p).powf(1.6);
            let ex = ((((x0 + 0.07 * (2.0 * PI * (p * 0.75 + phase)).cos()) % 1.0) + 1.0) % 1.0) * w as f64;
            let ey = (0.5 - side * 0.5 * fall) * (hh as f64 - 1.0);
            let lit = (p / 0.15).min(1.0) * (1.0 - ((p - 0.8) / 0.2).max(0.0)) * (1.0 - sf * 0.3);
            let c = if s > 0 { spec.tips[0] } else { spec.tips[1] };
            glow_dot(spec, f, data, ex, ey, c, lit * (1.0 - 0.5 * p), 0.6 + 1.2 * fall);
        }
    }
}

fn brass_at(spec: &FlameSpec, u: f64, up: f64) -> [f64; 3] {
    let grain = noise(u * 6.0, up * 30.0, 6.0, 30.0, spec.seed + 1);
    let bevel = 0.22 * ((up - 0.85) / 0.15).max(0.0) - 0.2 * (1.0 - up / 0.12).max(0.0);
    ramp(&spec.root, (0.4 + 0.25 * grain + bevel).clamp(0.0, 1.0))
}

fn paint_pulse(spec: &FlameSpec, f: usize, data: &mut [u8]) {
    let (w, h) = (spec.w, spec.h);
    let t = f as f64 / spec.frames as f64;
    let hh = h - GUTTER;
    let rivets = spec.tongues as f64;
    for y in 0..hh {
        let up = 1.0 - (y as f64 + 0.5) / hh as f64;
        for x in 0..w {
            let u = (x as f64 + 0.5) / w as f64;
            let at = ((f * h + y) * w + x) * 4;
            set(data, at, brass_at(spec, u, up), spec.haze[3]);
            let ru = wrapped(u, ((u * rivets).floor() + 0.5) / rivets) * w as f64;
            let rv = ((up - 0.5).abs() - 0.32) * hh as f64;
            over(data, at, spec.root[3], (-(ru * ru + rv * rv) / 1.6).exp() * 0.9);
            let light = (-(wrapped(u, t) / 0.2).powi(2)).exp() * 0.75 + 0.25 * (0.5 + 0.5 * (2.0 * PI * t).sin());
            let vein = (noise(u * 8.0, up * 3.0, 8.0, 3.0, spec.seed + 5) - 0.5).abs();
            let band = if up > 0.18 && up < 0.82 { 1.0 } else { 0.0 };
            let vein_a = band * (1.0 - ((vein - 0.02) / 0.04).clamp(0.0, 1.0)) * (0.3 + 0.7 * light);
            over(data, at, ramp(&spec.tips, 0.25 + 0.7 * light), vein_a);
            over(data, at, spec.tips[1], band * light * 0.4);
        }
    }
}

fn paint_gears(spec: &FlameSpec, f: usize, data: &mut [u8]) {
    const EDGE: f64 = 0.16;
    let (w, h) = (spec.w, spec.h);
    let t = f as f64 / spec.frames as f64;
    let hh = h - GUTTER;
    let teeth = spec.tongues as f64;
    for y in 0..hh {
        let up = 1.0 - (y as f64 + 0.5) / hh as f64;
        let (top, foot) = (up > 1.0 - EDGE, up < EDGE);
        for x in 0..w {
            let u = (x as f64 + 0.5) / w as f64;
            let at = ((f * h + y) * w + x) * 4;
            let c = brass_at(spec, u, up);
            let mut cover = spec.haze[3];
            if top || foot {
                let pitch = (((u * teeth + if top { -2.0 } else { 2.0 } * t) % 1.0) + 1.0) % 1.0;
                let reach = if top { (up - (1.0 - EDGE)) / EDGE } else { (EDGE - up) / EDGE };
                let half = 0.3 - 0.12 * reach;
                cover = if (pitch - 0.5).abs() < half { 0.95 } else { 0.0 };
            }
            set(data, at, c, cover);
            if cover == 0.0 {
                continue;
            }
            let rim_line = (-(((up - (1.0 - EDGE)).abs().min((up - EDGE).abs()) * hh as f64) / 0.8).powi(2)).exp();
            over(data, at, spec.root[3], rim_line * 0.8);
            let glow = (-((up - 0.5) / 0.22).powi(2)).exp()
                * (0.6 + 0.2 * (2.0 * PI * t * 2.0).sin())
                * (0.85 + 0.15 * (2.0 * PI * (u * 2.0 + t)).cos());
            over(data, at, ramp(&spec.tips, 0.35 + 0.5 * glow), glow);
        }
    }
    embers_into(spec, f, data, spec.tips[3]);
}

/// `flameFramePixels`: frame `f` painted into the whole sheet's buffer (fire for an unknown style).
pub fn flame_frame_pixels(spec: &FlameSpec, f: usize, data: &mut [u8]) {
    match spec.style {
        "rays" => paint_rays(spec, f, data),
        "void" => paint_void(spec, f, data),
        "pulse" => paint_pulse(spec, f, data),
        "gears" => paint_gears(spec, f, data),
        _ => paint_fire(spec, f, data),
    }
}

/// `flameSheetPixels`: every frame stacked top to bottom, unpremultiplied RGBA; answers (width, height, rgba).
pub fn flame_sheet_pixels(spec: &FlameSpec) -> (usize, usize, Vec<u8>) {
    let mut data = vec![0u8; spec.w * spec.h * spec.frames * 4];
    for f in 0..spec.frames {
        flame_frame_pixels(spec, f, &mut data);
    }
    (spec.w, spec.h * spec.frames, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_the_lattice() {
        // the JS: hash2(0, 0, 0) = 0, and a seed moves it
        assert_eq!(hash2(0, 0, 0), 0.0);
        assert_ne!(hash2(0, 0, 7), hash2(0, 0, 8));
    }

    #[test]
    fn frame_index_loops() {
        let s = &title_flames()[0];
        assert_eq!(flame_frame_index(s, 0.0), 0);
        assert_eq!(flame_frame_index(s, 1.6 * 0.5), 12);
        assert_eq!(flame_frame_index(s, 1.6 * 1.01), 0);
    }
}
