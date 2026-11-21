//! The portal skins (src/scenes/portalSkins.js): what a wearer's portal stands as, painted in code in the art's chunky
//! pixels, each skin's vortex and the pieces that stand about it (the Daedric Stone's iron arch, the Aetheric Stone's
//! crystals, the Brass Gate's cogs), and where each piece stands as the portal opens, holds and seals. Every frame is
//! RGBA rows from the bottom up (a world billboard's colour order). Pure.

use std::f64::consts::{PI, TAU};

/// The skins (src/net/effectLaw.js PORTAL_SKINS).
pub const PORTAL_SKIN_KEYS: [&str; 4] = ["runic", "daedric", "aetheric", "brass"];

/// A painted frame: its size and its RGBA bytes, bottom row first.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub colors: Vec<u8>,
}

pub(crate) fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp01((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
/// The JS's Uint8ClampedArray store: NaN to 0, clamped, rounded half to even.
pub(crate) fn u8c(v: f64) -> u8 {
    if v.is_nan() {
        0
    } else {
        v.clamp(0.0, 255.0).round_ties_even() as u8
    }
}
/// A hash of two whole numbers and a seed, 0..1: the same pixel every frame and every machine.
fn hash(x: f64, y: f64, s: f64) -> f64 {
    let i = |v: f64| v as i64 as i32;
    let mut h = i(x)
        .wrapping_mul(374_761_393)
        .wrapping_add(i(y).wrapping_mul(668_265_263))
        .wrapping_add((s as i64).wrapping_mul(2_246_822_519) as i32);
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f64 / 4_294_967_296.0
}
/// src/world/mat4.js wrapAngle: into (-PI, PI].
fn wrap_angle(a: f64) -> f64 {
    let mut r = a % TAU;
    if r > PI {
        r -= TAU;
    }
    if r <= -PI {
        r += TAU;
    }
    r
}
/// The runes: five rows of three bits a glyph, top row first.
const RUNES: [[u8; 5]; 12] = [
    [0b010, 0b111, 0b010, 0b010, 0b010],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b110, 0b100, 0b111],
    [0b110, 0b101, 0b110, 0b101, 0b110],
    [0b011, 0b100, 0b010, 0b001, 0b110],
    [0b101, 0b010, 0b101, 0b010, 0b101],
    [0b111, 0b010, 0b010, 0b010, 0b111],
    [0b100, 0b110, 0b111, 0b110, 0b100],
    [0b001, 0b011, 0b111, 0b011, 0b001],
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b101, 0b111, 0b101, 0b010],
    [0b110, 0b011, 0b001, 0b011, 0b110],
];
fn rune_on(g: f64, cx: f64, cy: f64) -> bool {
    (0.0..3.0).contains(&cx)
        && (0.0..5.0).contains(&cy)
        && (RUNES[(g % 12.0) as usize][cy as usize] >> (2 - cx as u8)) & 1 == 1
}
/// A rune band round a rim: lit at polar (r, a), `slots` glyphs between r0 and r1, turned by `turn`.
fn rune_band(r: f64, a: f64, r0: f64, r1: f64, slots: f64, turn: f64, seed: f64) -> bool {
    if r < r0 || r > r1 {
        return false;
    }
    let s = ((((a + turn) / TAU) % 1.0 + 1.0) % 1.0) * slots;
    let i = s.floor();
    let f = s - i;
    let cx = ((f - 0.2) / 0.6 * 3.0).floor();
    let cy = ((1.0 - (r - r0) / (r1 - r0)) * 5.0).floor();
    rune_on(i * 7.0 + seed, cx, cy)
}
type Rgba = [f64; 4];
/// paint: `f(u, v, x, y)` answers a colour or None (clear); u, v in -1..1, v up.
fn paint(w: u32, h: u32, f: impl Fn(f64, f64, f64, f64) -> Option<Rgba>) -> Frame {
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (((x as f64 + 0.5) / w as f64) * 2.0 - 1.0, ((y as f64 + 0.5) / h as f64) * 2.0 - 1.0);
            if let Some(c) = f(u, v, x as f64, y as f64) {
                let o = ((y * w + x) * 4) as usize;
                for k in 0..4 {
                    out[o + k] = u8c(c[k]);
                }
            }
        }
    }
    Frame { width: w, height: h, colors: out }
}
type C3 = [f64; 3];
fn mix(a: C3, b: C3, t: f64) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn rgba(c: C3) -> Option<Rgba> {
    Some([c[0], c[1], c[2], 255.0])
}
fn scale(c: C3, k: f64) -> C3 {
    [c[0] * k, c[1] * k, c[2] * k]
}
/// x >> 1 on a whole pixel index.
fn half(x: f64) -> f64 {
    ((x as i64) >> 1) as f64
}

/// The Runic Stone: an ice-blue vortex in a ring of carved stone, its runes lit as the light turns past them.
fn runic(k: u32, n: u32, w: u32, h: u32) -> Frame {
    let ph = (k as f64 / n as f64) * TAU;
    paint(w, h, |u, v, x, y| {
        let r = u.hypot(v);
        if r > 1.0 {
            return None;
        }
        let a = v.atan2(u);
        if r > 0.8 {
            let g = 0.75 + 0.25 * hash(half(x), half(y), 7.0);
            let edge = 1.0 - 0.35 * smooth(0.95, 1.0, r) - 0.25 * (1.0 - smooth(0.8, 0.84, r));
            let stone = scale(mix([70.0, 80.0, 94.0], [128.0, 140.0, 154.0], g), edge);
            if rune_band(r, a, 0.83, 0.97, 12.0, 0.0, 3.0) {
                let glow = 0.55 + 0.45 * (a - ph).cos().max(0.0);
                return rgba(mix([90.0, 200.0, 255.0], [235.0, 252.0, 255.0], glow));
            }
            return rgba(stone);
        }
        let arms = 0.5 + 0.5 * (a * 4.0 + r * 11.0 - ph * 2.0).sin();
        let core = clamp01(1.0 - r / 0.28);
        let swirl = clamp01(arms * (0.3 + 0.7 * r / 0.8));
        let mut c = mix([8.0, 22.0, 58.0], [60.0, 160.0, 235.0], swirl);
        c = mix(c, [205.0, 246.0, 255.0], clamp01((swirl - 0.7) / 0.3));
        c = mix(c, [4.0, 10.0, 26.0], core * 0.85);
        if hash(x, y, k as f64) > 0.985 && r > 0.25 {
            c = [235.0, 250.0, 255.0];
        }
        rgba(c)
    })
}
/// The Daedric iron, its dark and its lit.
const IRON_DARK: C3 = [34.0, 22.0, 27.0];
const IRON_LIT: C3 = [98.0, 70.0, 78.0];
/// The Daedric Stone: a crimson vortex, a black heart and jagged arms, in black iron whose runes crawl.
fn daedric(k: u32, n: u32, w: u32, h: u32) -> Frame {
    let ph = (k as f64 / n as f64) * TAU;
    paint(w, h, |u, v, x, y| {
        let r = u.hypot(v);
        if r > 1.0 {
            return None;
        }
        let a = v.atan2(u);
        if r > 0.85 {
            if rune_band(r, a, 0.87, 0.98, 10.0, -ph / 3.0, 5.0) {
                return Some([255.0, 96.0 + 60.0 * (0.5 + 0.5 * (a * 3.0 + ph).sin()), 30.0, 255.0]);
            }
            let g = 0.7 + 0.3 * hash(half(x), half(y), 11.0);
            return rgba(mix(IRON_DARK, IRON_LIT, g - 0.4));
        }
        let jag = (((a * 3.0 + r * 8.0 - ph * 2.0) / TAU % 1.0 + 1.0) % 1.0 - 0.5).abs() * 2.0;
        let arms = clamp01(1.0 - jag * 1.6);
        let core = clamp01(1.0 - r / 0.3);
        let flick = 0.85 + 0.15 * (a * 7.0 + ph * 3.0).sin();
        let mut c = mix([22.0, 2.0, 4.0], [150.0, 16.0, 10.0], arms);
        c = mix(c, [255.0, 120.0, 30.0], clamp01((arms - 0.75) / 0.25) * flick);
        c = mix(c, [8.0, 0.0, 2.0], core);
        if core > 0.6 {
            c = mix(c, [255.0, 60.0, 20.0], (core - 0.6) * 0.8 * flick);
        }
        rgba(c)
    })
}
/// The Aetheric Stone: a pale violet vortex over stars, its rim shifting through the aether's colours.
fn aetheric(k: u32, n: u32, w: u32, h: u32) -> Frame {
    let ph = (k as f64 / n as f64) * TAU;
    paint(w, h, |u, v, x, y| {
        let r = u.hypot(v);
        if r > 1.0 {
            return None;
        }
        let a = v.atan2(u);
        if r > 0.88 {
            let hue = ((a / TAU + k as f64 / n as f64) % 1.0 + 1.0) % 1.0;
            let q = |o: f64| 140.0 + 115.0 * (0.5 + 0.5 * (TAU * (hue - o)).cos());
            return rgba([q(0.0), q(0.33), q(0.67)]);
        }
        let arms = 0.5 + 0.5 * (a * 2.0 + r * 7.0 - ph * 2.0).sin();
        let swirl = clamp01(arms * (0.25 + 0.75 * r));
        let mut c = mix([10.0, 6.0, 38.0], [150.0, 120.0, 255.0], swirl);
        c = mix(c, [245.0, 236.0, 255.0], clamp01((swirl - 0.75) / 0.25));
        let twinkle = hash(x, y, 31.0) > 0.965 && hash(x, y, 31.0 + k as f64) > 0.4;
        if twinkle && swirl < 0.6 {
            c = [255.0, 250.0, 255.0];
        }
        rgba(c)
    })
}
/// The Brass Gate: an aetherium-blue core crackling with arcs, in a riveted brass rim.
fn brass(k: u32, n: u32, w: u32, h: u32) -> Frame {
    let ph = (k as f64 / n as f64) * TAU;
    paint(w, h, |u, v, _x, _y| {
        let r = u.hypot(v);
        if r > 1.0 {
            return None;
        }
        let a = v.atan2(u);
        if r > 0.8 {
            let rivet = (((a / TAU) * 12.0 % 1.0 + 1.0) % 1.0 - 0.5).abs() < 0.07 && (r - 0.9).abs() < 0.035;
            let groove = (r - 0.84).abs() < 0.015;
            let shade = 0.75 + 0.25 * (a - 2.2).cos();
            if rivet {
                return Some([255.0, 226.0, 150.0, 255.0]);
            }
            return rgba(mix([120.0, 82.0, 26.0], [214.0, 164.0, 70.0], shade * if groove { 0.55 } else { 1.0 }));
        }
        let pulse = 0.5 + 0.5 * (r * 14.0 - ph * 3.0).sin();
        let mut c = mix([6.0, 30.0, 58.0], [40.0, 150.0, 210.0], pulse * (1.0 - r));
        c = mix(c, [180.0, 250.0, 255.0], clamp01(1.0 - r / 0.22));
        for i in 0..2 {
            let base = hash(k as f64, i as f64, 41.0) * TAU;
            let wob = (hash((r * 12.0).floor(), k as f64 * 3.0 + i as f64, 43.0) - 0.5) * 0.6;
            if wrap_angle(a - base - wob).abs() < 0.07 && r > 0.15 {
                c = [210.0, 252.0, 255.0];
            }
        }
        rgba(c)
    })
}
/// The Daedric arch: black iron in a pointed arch, spikes up its outside, horns at its point, crimson veins.
fn arch(k: u32, n: u32, w: u32, h: u32) -> Frame {
    let pulse = 0.5 + 0.5 * ((k as f64 / n as f64) * TAU).sin();
    paint(w, h, |u, v, x, y| {
        let yy = (v + 1.0) / 2.0;
        let (spring, half_w) = (0.55, 0.62);
        let inner = if yy < spring {
            half_w
        } else {
            half_w * (1.0 - ((yy - spring) / (0.97 - spring)).powi(2)).max(0.0).sqrt()
        };
        let d_in = u.abs() - inner;
        let thick = 0.2 + 0.06 * hash((yy * 24.0).floor(), 0.0, 3.0);
        let spike = (1.0 - (((yy * 14.0) % 1.0) - 0.5).abs() * 4.0).max(0.0) * 0.16 * if yy > 0.08 { 1.0 } else { 0.0 };
        let horn = yy > 0.86 && (u.abs() - 0.42).abs() < (1.0 - yy) * 0.9;
        let in_iron = (d_in > 0.0 && d_in < thick + spike && (yy < 0.97 || horn)) || (horn && u.abs() > 0.3);
        if !in_iron || yy > 0.995 {
            return None;
        }
        let vein = (d_in - thick * 0.45 - 0.02 * (yy * 30.0).sin()).abs() < 0.022;
        let g = 0.6 + 0.4 * hash(half(x), half(y), 17.0);
        if vein {
            return Some([200.0 + 55.0 * pulse, 30.0 + 40.0 * pulse, 12.0, 255.0]);
        }
        let lit = 0.55 + 0.45 * clamp01(1.0 - d_in / (thick + spike));
        rgba(mix(IRON_DARK, IRON_LIT, g * lit))
    })
}
/// An Aetheric crystal: a faceted shard, violet and white, a shimmer running up it.
fn shard(k: u32, n: u32, w: u32, h: u32) -> Frame {
    let run = (k as f64 / n as f64) * 1.6 - 0.3;
    paint(w, h, |u, v, _, _| {
        let half_w = 0.95 * (1.0 - v.abs().powf(1.4));
        if u.abs() > half_w {
            return None;
        }
        let face = if u < 0.0 { 1.0 } else { 0.62 };
        let edge = (u.abs() - half_w).abs() < 0.14 || u.abs() < 0.08;
        let mut c = scale(mix([110.0, 80.0, 220.0], [220.0, 200.0, 255.0], (v + 1.0) / 2.0 * 0.6 + 0.2), face);
        if edge {
            c = mix(c, [255.0, 250.0, 255.0], 0.7);
        }
        let shimmer = (1.0 - ((v + 1.0) / 2.0 - run).abs() * 6.0).max(0.0);
        rgba(mix(c, [255.0, 255.0, 255.0], shimmer * 0.8))
    })
}
/// A brass cog: eight teeth, a rim, four spokes and a hub, turned a tooth's eighth each frame.
fn cog(k: u32, n: u32, w: u32, h: u32) -> Frame {
    let turn = (k as f64 / n as f64) * (TAU / 8.0);
    paint(w, h, |u, v, _, _| {
        let r = u.hypot(v);
        let a = v.atan2(u) - turn;
        let tooth = (((a / TAU) * 8.0 % 1.0 + 1.0) % 1.0 - 0.5).abs() < 0.22;
        if r > if tooth { 0.98 } else { 0.8 } || r < 0.16 {
            return None;
        }
        let spoke = (((a / TAU) * 4.0 % 1.0 + 1.0) % 1.0 - 0.5).abs() > 0.38;
        if r > 0.34 && r < 0.62 && !spoke {
            return None;
        }
        let shade = 0.68 + 0.32 * (v.atan2(u) - 2.2).cos();
        let rim = (r - 0.7).abs() < 0.05 || (r - 0.25).abs() < 0.05;
        rgba(scale(mix([110.0, 74.0, 24.0], [226.0, 176.0, 80.0], shade), if rim { 1.12 } else { 1.0 }))
    })
}

/// A painter: frame `k` of `n` at `w` by `h`.
pub type Painter = fn(u32, u32, u32, u32) -> Frame;

/// How a piece stands about its portal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Arch,
    Orbit,
    Rim,
}

/// A piece a skin stands about its portal: its archive, painter, frames and rate, picture size, size (m), count.
pub struct Dress {
    pub key: &'static str,
    pub archive: &'static str,
    pub paint: Painter,
    pub frames: u32,
    pub fps: f64,
    pub tex: [u32; 2],
    pub size: [f64; 2],
    pub count: u32,
    pub place: Place,
}

/// A skin: its vortex (archive, painter, frames, rate, picture size), its pieces, the burst it opens in, the breath
/// it gives while it stands (a recipe every `every` s), and its sound (src/systems/storefrontSounds.js key).
pub struct Skin {
    pub archive: &'static str,
    pub paint: Painter,
    pub frames: u32,
    pub fps: f64,
    pub tex: [u32; 2],
    pub dress: &'static [Dress],
    pub open: &'static str,
    pub ambient: Option<(&'static str, f64)>,
    pub sound: &'static str,
}

const ARCH: [Dress; 1] = [Dress {
    key: "arch",
    archive: "fxportal_daedric_arch",
    paint: arch,
    frames: 6,
    fps: 8.0,
    tex: [64, 96],
    size: [2.35, 3.3],
    count: 1,
    place: Place::Arch,
}];
const SHARD: [Dress; 1] = [Dress {
    key: "shard",
    archive: "fxportal_aetheric_shard",
    paint: shard,
    frames: 8,
    fps: 10.0,
    tex: [14, 30],
    size: [0.26, 0.56],
    count: 8,
    place: Place::Orbit,
}];
const COG: [Dress; 1] = [Dress {
    key: "cog",
    archive: "fxportal_brass_cog",
    paint: cog,
    frames: 8,
    fps: 12.0,
    tex: [24, 24],
    size: [0.55, 0.55],
    count: 6,
    place: Place::Rim,
}];

/// PORTAL_SKIN, in PORTAL_SKIN_KEYS' order.
pub const PORTAL_SKIN: [Skin; 4] = [
    Skin {
        archive: "fxportal_runic",
        paint: runic,
        frames: 12,
        fps: 14.0,
        tex: [48, 72],
        dress: &[],
        open: "portal-runic-open",
        ambient: None,
        sound: "storefront:portal-runic",
    },
    Skin {
        archive: "fxportal_daedric",
        paint: daedric,
        frames: 12,
        fps: 14.0,
        tex: [48, 72],
        dress: &ARCH,
        open: "portal-daedric-open",
        ambient: Some(("portal-daedric-embers", 0.35)),
        sound: "storefront:portal-daedric",
    },
    Skin {
        archive: "fxportal_aetheric",
        paint: aetheric,
        frames: 12,
        fps: 14.0,
        tex: [48, 72],
        dress: &SHARD,
        open: "portal-aetheric-open",
        ambient: Some(("portal-aetheric-motes", 0.45)),
        sound: "storefront:portal-aetheric",
    },
    Skin {
        archive: "fxportal_brass",
        paint: brass,
        frames: 12,
        fps: 16.0,
        tex: [48, 72],
        dress: &COG,
        open: "portal-brass-open",
        ambient: Some(("portal-brass-steam", 0.7)),
        sound: "storefront:portal-brass",
    },
];

/// portalSkinOf: a skin's look, or None (the violet vortex).
pub fn portal_skin_of(skin: Option<&str>) -> Option<&'static Skin> {
    let i = PORTAL_SKIN_KEYS.iter().position(|k| Some(*k) == skin)?;
    Some(&PORTAL_SKIN[i])
}

/// Where a piece stands: its feet, its scale (0 hidden) and its turn (a mirror for the cogs' counter-turn).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Placed {
    pub at: [f64; 3],
    pub scale: f64,
    pub spin: f64,
}

/// dressPlace: piece `i` of `d` at `t` s into the portal's life, `open` how open it stands, about the portal's
/// middle `mid`, `right` the way across it as the eye sees it.
pub fn dress_place(d: &Dress, i: u32, t: f64, open: f64, mid: [f64; 3], right: [f64; 3], closing: bool) -> Placed {
    let k = clamp01(open);
    let sh = d.size[1];
    match d.place {
        Place::Arch => {
            let rise = if closing { k } else { (smooth(0.0, 1.0, k * 1.2) + 0.04 * (k * PI).sin()).min(1.04) };
            Placed { at: [mid[0], mid[1] - 1.25 - sh * (1.0 - rise) * 0.3, mid[2]], scale: rise.max(0.02), spin: 0.0 }
        }
        Place::Orbit => {
            let share = (i as f64 + 0.5) / d.count as f64;
            let gather = smooth(0.0, 1.0, (k - share * 0.35) / 0.65);
            let ang = TAU * share + t * TAU * 0.16 + (1.0 - gather) * 2.4;
            let r = 1.15 * (0.4 + 0.6 * gather);
            let y = mid[1]
                + (-1.4 + 1.4 * gather) * if closing { 1.3 } else { 1.0 }
                + 0.18 * (t * 2.1 + i as f64 * 1.7).sin()
                + (share - 0.5) * 1.1 * gather;
            Placed {
                at: [mid[0] + ang.cos() * r, y - sh * 0.5, mid[2] + ang.sin() * r],
                scale: if closing { k } else { gather.max(0.05) },
                spin: 0.0,
            }
        }
        Place::Rim => {
            let ang = TAU * (i as f64 / d.count as f64) + 0.4;
            let (rx, ry) = (0.86 * k, 1.28 * k);
            Placed {
                at: [
                    mid[0] + right[0] * ang.cos() * rx,
                    mid[1] + ang.sin() * ry - sh * 0.5,
                    mid[2] + right[2] * ang.cos() * rx,
                ],
                scale: k,
                spin: if i % 2 == 1 { -1.0 } else { 1.0 },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::fnv_bytes;

    // Pinned from a Node run of src/scenes/portalSkins.js: frames 0 and 3 of each vortex, 0 and 2 of each piece.
    #[test]
    fn frames_match_the_js() {
        let want: [([u32; 2], Option<[u32; 2]>); 4] = [
            ([405_681_980, 560_872_011], None),
            ([2_928_987_882, 756_064_216], Some([2_115_012_138, 157_500_970])),
            ([2_287_616_743, 3_560_577_219], Some([4_229_432_291, 3_310_327_301])),
            ([814_133_986, 3_807_847_285], Some([3_878_498_881, 1_947_590_185])),
        ];
        for (s, (v, d)) in PORTAL_SKIN.iter().zip(want) {
            for (k, h) in [0, 3].into_iter().zip(v) {
                let f = (s.paint)(k, s.frames, s.tex[0], s.tex[1]);
                assert_eq!(fnv_bytes(f.colors), h, "{} frame {k}", s.archive);
            }
            if let (Some(p), Some(d)) = (s.dress.first(), d) {
                for (k, h) in [0, 2].into_iter().zip(d) {
                    let f = (p.paint)(k, p.frames, p.tex[0], p.tex[1]);
                    assert_eq!(fnv_bytes(f.colors), h, "{} frame {k}", p.archive);
                }
            }
        }
    }

    fn close3(a: Placed, at: [f64; 3], scale: f64, spin: f64) {
        for k in 0..3 {
            assert!((a.at[k] - at[k]).abs() < 1e-9, "{a:?} vs {at:?}");
        }
        assert!((a.scale - scale).abs() < 1e-9 && a.spin == spin, "{a:?}");
    }

    #[test]
    fn pieces_stand_as_the_js() {
        let (mid, right) = ([1.0, 2.0, 3.0], [0.6, 0.0, 0.8]);
        let d = |s: &str| &portal_skin_of(Some(s)).unwrap().dress[0];
        let a = d("daedric");
        close3(
            dress_place(a, 0, 0.3, 0.5, mid, right, false),
            [1.0, 0.44112000000000007, 3.0],
            0.6880000000000001,
            0.0,
        );
        close3(dress_place(a, 2, 3.1, 0.4, mid, right, true), [1.0, 0.15600000000000014, 3.0], 0.4, 0.0);
        let o = d("aetheric");
        close3(
            dress_place(o, 0, 0.3, 0.5, mid, right, false),
            [1.4593002412013443, 1.1860525952756376, 3.922795516228696],
            0.827218001465066,
            0.0,
        );
        close3(
            dress_place(o, 1, 1.7, 1.0, mid, right, false),
            [-0.11296666537819511, 1.223516096614283, 3.2894912809687717],
            1.0,
            0.0,
        );
        let c = d("brass");
        close3(
            dress_place(c, 1, 1.7, 1.0, mid, right, false),
            [1.0636147090490637, 2.995235379706586, 3.0848196120654183],
            1.0,
            -1.0,
        );
        close3(
            dress_place(c, 2, 3.1, 0.4, mid, right, true),
            [0.83533889445743, 2.0337119606206056, 2.7804518592765732],
            0.4,
            1.0,
        );
        assert!(portal_skin_of(Some("violet")).is_none() && portal_skin_of(None).is_none());
    }
}
