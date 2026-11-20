//! `src/world/gate/gateArt.js`: the gate's pictures, painted in code (an albedo and an emission each, 64 x 64 unless
//! named): the cracked basalt with its burning veins, the carved plinth flags, the seared rim, the spines' horn, the
//! Elite Breach arch's marble, the faithful's sigil burned into the earth (128 x 128), and the Burning Court's floor,
//! rune band and lava (src/world/gate/gateArena.js's records).

use super::arena::{COURT_FLOOR_RECORD, COURT_LAVA_RECORD, COURT_RUNE_RECORD};
use super::model::{
    EG_ARCH_RIM_RECORD, EG_ARCH_SPINE_RECORD, EG_ARCH_STONE_RECORD, GATE_PLINTH_RECORD, GATE_RIM_RECORD,
    GATE_SPINE_RECORD, GATE_STONE_RECORD, RITE_SIGIL_RECORD,
};
use crate::makers::js::{cos, hypot, round, sin, to_uint8, PI};
use crate::makers::paint::{rng, Picture};

pub const GATE_ART_SIZE: i64 = 64;
pub const GATE_VEINS: u32 = 4;
pub const RIM_VEINS: u32 = 8;
pub const RIM_EMBER: Rgb = [92.0, 22.0, 8.0];
pub const RIM_BANK: f64 = 0.3;
pub const RIM_SMOULDER: f64 = 0.4;
pub const SPINE_HEAT_FROM: f64 = 0.62;
pub const SPINE_RING_TEXELS: i64 = 7;
pub const VEIN_HEART: Rgb = [255.0, 168.0, 64.0];
pub const VEIN_EDGE: Rgb = [196.0, 56.0, 18.0];
pub const RUNE_GLOW: Rgb = [176.0, 40.0, 16.0];
pub const ARCH_MARBLE: [Rgb; 2] = [[176.0, 172.0, 164.0], [236.0, 233.0, 226.0]];
pub const ARCH_GOLD: Rgb = [214.0, 168.0, 64.0];
pub const ARCH_GOLD_GLEAM: Rgb = [70.0, 52.0, 16.0];
pub const ARCH_CRACK: Rgb = [34.0, 24.0, 20.0];
pub const ARCH_CRACK_EMBER: Rgb = [48.0, 12.0, 4.0];
pub const ARCH_INLAY_TEXELS: i64 = 16;
pub const RITE_SIGIL_ART_SIZE: i64 = 128;
const BLACK: Rgb = [0.0; 3];

/// A colour as the JS's plain numbers.
pub type Rgb = [f64; 3];

/// A record's picture pair.
pub struct Art {
    pub albedo: Picture,
    pub emission: Picture,
}

/// noiseField: smooth value noise over an `n` x `n` lattice (kept 32-bit) tiling a picture of side `s`.
fn noise_field(seed: u32, n: i64) -> impl Fn(f64, f64, i64) -> f64 {
    let mut r = rng(seed);
    let lat: Vec<f64> = (0..n * n).map(|_| r() as f32 as f64).collect();
    let at = move |i: i64, j: i64| lat[((j % n + n) % n * n + (i % n + n) % n) as usize];
    let sm = |t: f64| t * t * (3.0 - 2.0 * t);
    move |x, y, s| {
        let (fx, fy) = ((x / s as f64) * n as f64, (y / s as f64) * n as f64);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (sm(fx - i), sm(fy - j));
        let (i, j) = (i as i64, j as i64);
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty
    }
}

fn image(s: i64) -> Picture {
    Picture { width: s as u32, height: s as u32, rgba: vec![0; (s * s * 4) as usize] }
}
/// `put`, wrapped onto the picture.
fn put(img: &mut Picture, x: i64, y: i64, rgb: Rgb, a: u8) {
    let s = img.width as i64;
    let i = ((((y % s) + s) % s) * s + (((x % s) + s) % s)) as usize * 4;
    img.rgba[i] = to_uint8(rgb[0]);
    img.rgba[i + 1] = to_uint8(rgb[1]);
    img.rgba[i + 2] = to_uint8(rgb[2]);
    img.rgba[i + 3] = a;
}
fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [round(a[0] + (b[0] - a[0]) * t), round(a[1] + (b[1] - a[1]) * t), round(a[2] + (b[2] - a[2]) * t)]
}
fn rgb_at(img: &Picture, i: usize) -> Rgb {
    [img.rgba[i] as f64, img.rgba[i + 1] as f64, img.rgba[i + 2] as f64]
}
fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// The basalt's veins: a walk down the picture, a branch now and then (the JS's typed-array writes past either end
/// are dropped).
#[allow(clippy::explicit_counter_loop)] // the JS's own loop, its walker's row stepped inside it
fn walk(r: &mut impl FnMut() -> f64, heart: &mut [u8], x0: i64, len: i64) {
    let s = GATE_ART_SIZE;
    let mut x = x0;
    let mut y = (r() * s as f64).floor() as i64;
    for _ in 0..len {
        let i = ((y + s) % s) * s + ((x + s) % s);
        if (0..heart.len() as i64).contains(&i) {
            heart[i as usize] = 1;
        }
        y += 1;
        let turn = r();
        if turn < 0.28 {
            x -= 1;
        } else if turn > 0.72 {
            x += 1;
        }
        if r() < 0.025 {
            walk(r, heart, x, (len as f64 * 0.4).floor() as i64);
        }
    }
}

/// gateStoneArt: cracked black basalt, `veins` fire veins climbing it.
pub fn gate_stone_art(seed: u32, veins: u32) -> Art {
    let s = GATE_ART_SIZE;
    let (mut albedo, mut emission) = (image(s), image(s));
    let (coarse, fine) = (noise_field(seed, 8), noise_field(seed + 1, 32));
    let (dark, light) = ([22.0, 15.0, 13.0], [66.0, 44.0, 34.0]);
    for y in 0..s {
        for x in 0..s {
            let v = 0.65 * coarse(x as f64, y as f64, s) + 0.35 * fine(x as f64, y as f64, s);
            put(&mut albedo, x, y, mix(dark, light, clamp01((v - 0.2) / 0.7)), 255);
            put(&mut emission, x, y, BLACK, 255);
        }
    }
    let mut r = rng(seed + 7);
    let mut heart = vec![0u8; (s * s) as usize];
    let mut edge = vec![0u8; (s * s) as usize];
    for k in 0..veins {
        let x0 = ((k as f64 + r() * 0.6) * (s as f64 / veins as f64)).floor() as i64;
        let len = 28 + (r() * 24.0).floor() as i64;
        walk(&mut r, &mut heart, x0, len);
    }
    for y in 0..s {
        for x in 0..s {
            if heart[(y * s + x) as usize] == 0 {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let i = (((y + dy + s) % s) * s + ((x + dx + s) % s)) as usize;
                if heart[i] == 0 {
                    edge[i] = 1;
                }
            }
        }
    }
    for y in 0..s {
        for x in 0..s {
            let i = (y * s + x) as usize;
            if heart[i] != 0 {
                put(&mut albedo, x, y, VEIN_HEART, 255);
                put(&mut emission, x, y, VEIN_HEART, 255);
            } else if edge[i] != 0 {
                put(&mut albedo, x, y, VEIN_EDGE, 255);
                put(&mut emission, x, y, mix(BLACK, VEIN_EDGE, 0.7), 255);
            }
        }
    }
    Art { albedo, emission }
}

/// gatePlinthArt: carved flags, a ring of glowing glyphs.
pub fn gate_plinth_art(seed: u32) -> Art {
    let s = GATE_ART_SIZE;
    let (mut albedo, mut emission) = (image(s), image(s));
    let tone = noise_field(seed, 16);
    let mut r = rng(seed + 3);
    let stone_shade: Vec<f64> = (0..16).map(|_| 0.75 + r() * 0.35).collect();
    let (mortar, stone) = ([14.0, 10.0, 9.0], [52.0, 38.0, 31.0]);
    for y in 0..s {
        for x in 0..s {
            let cell = (y / 16 * 4 + x / 16) as usize;
            let on_mortar = x % 16 == 0 || y % 16 == 0;
            let c = if on_mortar {
                mortar
            } else {
                mix(mortar, stone, f64::min(1.0, stone_shade[cell] * (0.6 + 0.5 * tone(x as f64, y as f64, s))))
            };
            put(&mut albedo, x, y, c, 255);
            put(&mut emission, x, y, BLACK, 255);
        }
    }
    let (cx, cy, rr) = (s as f64 / 2.0, s as f64 / 2.0, s as f64 * 0.36);
    let glyphs = 14;
    for g in 0..glyphs {
        let a = (g as f64 / glyphs as f64) * PI * 2.0;
        let (gx, gy) = (cx + cos(a) * rr, cy + sin(a) * rr);
        let cuts = 2 + (r() * 2.0).floor() as i64;
        for c in 0..cuts {
            let ang = r() * PI;
            let len = 3.0 + (r() * 3.0).floor();
            let mut t = -len / 2.0;
            while t <= len / 2.0 {
                let px = round(gx + cos(ang) * t + (c - 1) as f64 * 1.5 * cos(a + PI / 2.0)) as i64;
                let py = round(gy + sin(ang) * t + (c - 1) as f64 * 1.5 * sin(a + PI / 2.0)) as i64;
                put(&mut albedo, px, py, RUNE_GLOW, 255);
                put(&mut emission, px, py, RUNE_GLOW, 255);
                t += 0.5;
            }
        }
    }
    for k in 0..360 {
        let a = (k as f64 / 360.0) * PI * 2.0;
        let px = round(cx + cos(a) * (rr - 5.0)) as i64;
        let py = round(cy + sin(a) * (rr - 5.0)) as i64;
        put(&mut albedo, px, py, mix(mortar, RUNE_GLOW, 0.6), 255);
        put(&mut emission, px, py, mix(BLACK, RUNE_GLOW, 0.5), 255);
    }
    Art { albedo, emission }
}

/// gateRimArt: the basalt banked with embers where it frames the opening.
pub fn gate_rim_art(seed: u32) -> Art {
    let Art { mut albedo, mut emission } = gate_stone_art(seed, RIM_VEINS);
    for i in (0..albedo.rgba.len()).step_by(4) {
        if emission.rgba[i] > 0 {
            continue;
        }
        let c = mix(rgb_at(&albedo, i), RIM_EMBER, RIM_BANK);
        let e = mix(BLACK, RIM_EMBER, RIM_SMOULDER);
        for k in 0..3 {
            albedo.rgba[i + k] = c[k] as u8;
            emission.rgba[i + k] = e[k] as u8;
        }
    }
    Art { albedo, emission }
}

/// gateSpineArt: the spines' charred horn, ringed, its point burning.
pub fn gate_spine_art(seed: u32) -> Art {
    let s = GATE_ART_SIZE;
    let (mut albedo, mut emission) = (image(s), image(s));
    let grain = noise_field(seed, 16);
    let (charred, horn, ring) = ([20.0, 13.0, 11.0], [58.0, 38.0, 30.0], [10.0, 7.0, 6.0]);
    for y in 0..s {
        for x in 0..s {
            let v = y as f64 / (s - 1) as f64;
            let mut col = if y % SPINE_RING_TEXELS == 0 {
                ring
            } else {
                mix(charred, horn, f64::min(1.0, 0.25 + 0.75 * grain(x as f64, y as f64 * 0.25, s)))
            };
            let mut glow = BLACK;
            if v >= SPINE_HEAT_FROM {
                let t = (v - SPINE_HEAT_FROM) / (1.0 - SPINE_HEAT_FROM);
                let heat =
                    if t < 0.5 { mix(col, VEIN_EDGE, t * 2.0) } else { mix(VEIN_EDGE, VEIN_HEART, (t - 0.5) * 2.0) };
                col = heat;
                glow = mix(BLACK, heat, f64::min(1.0, t * 1.4));
            }
            put(&mut albedo, x, y, col, 255);
            put(&mut emission, x, y, glow, 255);
        }
    }
    Art { albedo, emission }
}

/// gateArt: the gate's records and their pictures.
pub fn gate_art() -> Vec<(u32, Art)> {
    vec![
        (GATE_STONE_RECORD, gate_stone_art(0x0b1e, GATE_VEINS)),
        (GATE_PLINTH_RECORD, gate_plinth_art(0x0f1a)),
        (GATE_SPINE_RECORD, gate_spine_art(0x0b3a)),
        (GATE_RIM_RECORD, gate_rim_art(0x0b2e)),
    ]
}

/// archStoneArt: white marble inlaid with gold every `inlay` texels, split where the basalt's veins run.
pub fn arch_stone_art(seed: u32, inlay: i64) -> Art {
    let s = GATE_ART_SIZE;
    let (mut albedo, mut emission) = (image(s), image(s));
    let (coarse, fine) = (noise_field(seed, 8), noise_field(seed + 1, 32));
    let basalt = gate_stone_art(seed + 2, GATE_VEINS);
    for y in 0..s {
        for x in 0..s {
            let v = 0.55 * coarse(x as f64, y as f64, s) + 0.45 * fine(x as f64, y as f64, s);
            let mut c = mix(ARCH_MARBLE[0], ARCH_MARBLE[1], clamp01((v - 0.15) / 0.75));
            let mut glow = BLACK;
            if x % inlay == 0 || y % inlay == 0 {
                c = ARCH_GOLD;
                glow = ARCH_GOLD_GLEAM;
            }
            let i = ((y * s + x) * 4) as usize;
            if basalt.emission.rgba[i] > 0 || basalt.emission.rgba[i + 1] > 0 {
                c = ARCH_CRACK;
                glow = ARCH_CRACK_EMBER;
            }
            put(&mut albedo, x, y, c, 255);
            put(&mut emission, x, y, glow, 255);
        }
    }
    Art { albedo, emission }
}
/// archRimArt: the marble with its inlay twice as close.
pub fn arch_rim_art(seed: u32) -> Art {
    arch_stone_art(seed, ARCH_INLAY_TEXELS / 2)
}
/// archSpineArt: gold spines darkening to the cracks' black at the point.
pub fn arch_spine_art(seed: u32) -> Art {
    let s = GATE_ART_SIZE;
    let (mut albedo, mut emission) = (image(s), image(s));
    let grain = noise_field(seed, 16);
    for y in 0..s {
        for x in 0..s {
            let v = y as f64 / (s - 1) as f64;
            let g = 0.8 + 0.2 * grain(x as f64, y as f64 * 0.25, s);
            let c = mix(mix(ARCH_CRACK, ARCH_GOLD, g), ARCH_CRACK, f64::max(0.0, (v - 0.55) / 0.45));
            put(&mut albedo, x, y, c, 255);
            put(&mut emission, x, y, if v < 0.55 { ARCH_GOLD_GLEAM } else { BLACK }, 255);
        }
    }
    Art { albedo, emission }
}
/// archArt: the arch's records and their pictures.
pub fn arch_art() -> Vec<(u32, Art)> {
    vec![
        (EG_ARCH_STONE_RECORD, arch_stone_art(0x0eb1, ARCH_INLAY_TEXELS)),
        (EG_ARCH_SPINE_RECORD, arch_spine_art(0x0eb3)),
        (EG_ARCH_RIM_RECORD, arch_rim_art(0x0eb2)),
    ]
}

const CHAR: Rgb = [40.0, 31.0, 25.0];
const ASH: Rgb = [92.0, 85.0, 77.0];
const BURNT: Rgb = [10.0, 7.0, 6.0];

/// riteSigilArt: the faithful's sigil burned into a disc of charred earth (outside it, clear).
pub fn rite_sigil_art(seed: u32) -> Art {
    let s = RITE_SIGIL_ART_SIZE;
    let (mut albedo, mut emission) = (image(s), image(s));
    let (tone, grain, edge) = (noise_field(seed, 6), noise_field(seed + 1, 32), noise_field(seed + 2, 10));
    let mut r = rng(seed + 3);
    let c = (s - 1) as f64 / 2.0;
    let glow = |t: f64| mix(BLACK, RUNE_GLOW, t);
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            let d = hypot(&[xf - c, yf - c]) / c;
            if d > 0.9 + 0.16 * (edge(xf, yf, s) - 0.5) {
                put(&mut albedo, x, y, CHAR, 0);
                put(&mut emission, x, y, BLACK, 0);
                continue;
            }
            let ash = clamp01(f64::max(0.0, tone(xf, yf, s) - 0.5) * 2.2 * (1.1 - d));
            let g = 0.72 + 0.56 * grain(xf, yf, s);
            put(&mut albedo, x, y, mix(CHAR, ASH, ash).map(|v| f64::min(255.0, round(v * g))), 255);
            put(&mut emission, x, y, BLACK, 255);
        }
    }
    let burn = |albedo: &mut Picture, emission: &mut Picture, x: f64, y: f64| {
        let (px, py) = (round(x) as i64, round(y) as i64);
        for j in -1..=1 {
            for i in -1..=1 {
                let k = ((py + j) * s + (px + i)) * 4;
                if i == 0 && j == 0 {
                    put(albedo, px, py, BURNT, 255);
                    put(emission, px, py, glow(1.0), 255);
                } else if k >= 0
                    && ((k + 3) as usize) < albedo.rgba.len()
                    && albedo.rgba[k as usize + 3] != 0
                    && emission.rgba[k as usize] < 40
                {
                    let was = rgb_at(albedo, k as usize);
                    put(albedo, px + i, py + j, mix(was, BURNT, 0.5), 255);
                    put(emission, px + i, py + j, glow(0.3), 255);
                }
            }
        }
    };
    let line = |albedo: &mut Picture, emission: &mut Picture, x0: f64, y0: f64, x1: f64, y1: f64| {
        let n = (hypot(&[x1 - x0, y1 - y0]) * 2.0).ceil();
        let mut t = 0.0;
        while t <= n {
            burn(albedo, emission, x0 + ((x1 - x0) * t) / n, y0 + ((y1 - y0) * t) / n);
            t += 1.0;
        }
    };
    let ring = |albedo: &mut Picture, emission: &mut Picture, rr: f64| {
        let n = (2.0 * PI * rr * 2.0).ceil();
        let mut k = 0.0;
        while k < n {
            let a = (k / n) * 2.0 * PI;
            burn(albedo, emission, c + cos(a) * rr, c + sin(a) * rr);
            k += 1.0;
        }
    };
    ring(&mut albedo, &mut emission, 0.8 * c);
    ring(&mut albedo, &mut emission, 0.68 * c);
    let (glyphs, mid) = (21, 0.74 * c);
    for g in 0..glyphs {
        let a = (g as f64 / glyphs as f64) * 2.0 * PI;
        let (gx, gy) = (c + cos(a) * mid, c + sin(a) * mid);
        let ta = a + PI / 2.0;
        let cuts = 2 + (r() * 2.0).floor() as i64;
        for k in 0..cuts {
            let ang = r() * PI;
            let len = 1.5 + r() * 2.5;
            let off = (k as f64 - (cuts - 1) as f64 / 2.0) * 2.2;
            let (ox, oy) = (gx + cos(ta) * off, gy + sin(ta) * off);
            let (ca, sa) = (cos(ang), sin(ang));
            line(&mut albedo, &mut emission, ox - ca * len, oy - sa * len, ox + ca * len, oy + sa * len);
        }
    }
    let pts: Vec<[f64; 2]> = (0..7)
        .map(|i| {
            let a = PI / 2.0 + (i as f64 / 7.0) * 2.0 * PI;
            [c + cos(a) * 0.64 * c, c + sin(a) * 0.64 * c]
        })
        .collect();
    for i in 0..7 {
        let (p, q) = (pts[i], pts[(i + 3) % 7]);
        line(&mut albedo, &mut emission, p[0], p[1], q[0], q[1]);
    }
    ring(&mut albedo, &mut emission, 0.17 * c);
    Art { albedo, emission }
}
/// riteArt.
pub fn rite_art() -> Vec<(u32, Art)> {
    vec![(RITE_SIGIL_RECORD, rite_sigil_art(0x5161))]
}

/// courtFloorArt: the court's flags, cells of stone round jittered centres, a few joints showing the fire.
pub fn court_floor_art(seed: u32) -> Art {
    let s = GATE_ART_SIZE;
    let sf = s as f64;
    let (mut albedo, mut emission) = (image(s), image(s));
    let mut r = rng(seed);
    let tone = noise_field(seed + 1, 16);
    let n = 5;
    let cell = sf / n as f64;
    let mut centres: Vec<[f64; 3]> = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let x = (i as f64 + 0.2 + r() * 0.6) * cell;
            let y = (j as f64 + 0.2 + r() * 0.6) * cell;
            centres.push([x, y, 0.7 + r() * 0.35]);
        }
    }
    let (dark, stone, mortar, ember) = ([18.0, 14.0, 13.0], [46.0, 36.0, 33.0], [9.0, 6.0, 6.0], [118.0, 26.0, 9.0]);
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            let (mut d1, mut d2, mut shade) = (f64::INFINITY, f64::INFINITY, 1.0);
            for &[cx, cy, sh] in &centres {
                for [ox, oy] in [[0.0, 0.0], [sf, 0.0], [-sf, 0.0], [0.0, sf], [0.0, -sf]] {
                    let d = hypot(&[xf - cx - ox, yf - cy - oy]);
                    if d < d1 {
                        d2 = d1;
                        d1 = d;
                        shade = sh;
                    } else if d < d2 {
                        d2 = d;
                    }
                }
            }
            if d2 - d1 < 1.2 {
                let hot = tone(xf, yf, s) > 0.7;
                put(&mut albedo, x, y, if hot { mix(mortar, ember, 0.6) } else { mortar }, 255);
                put(&mut emission, x, y, if hot { mix(BLACK, ember, 0.55) } else { BLACK }, 255);
            } else {
                let t = f64::min(1.0, shade * (0.55 + 0.6 * tone(xf * 2.0, yf * 2.0, s)));
                put(&mut albedo, x, y, mix(dark, stone, t), 255);
                put(&mut emission, x, y, BLACK, 255);
            }
        }
    }
    Art { albedo, emission }
}

/// courtRuneArt: the rune ring's band, its edges glowing, four burning glyphs along it.
pub fn court_rune_art(seed: u32) -> Art {
    let s = GATE_ART_SIZE;
    let (mut albedo, mut emission) = (image(s), image(s));
    let mut r = rng(seed);
    let (band, edge_c) = ([24.0, 16.0, 14.0], [70.0, 22.0, 10.0]);
    for y in 0..s {
        for x in 0..s {
            let edge = y < 4 || y >= s - 4;
            put(&mut albedo, x, y, if edge { edge_c } else { band }, 255);
            put(&mut emission, x, y, if edge { mix(BLACK, edge_c, 0.6) } else { BLACK }, 255);
        }
    }
    let glyphs = 4;
    for g in 0..glyphs {
        let (gx, gy) = ((g as f64 + 0.5) * (s as f64 / glyphs as f64), s as f64 / 2.0);
        let cuts = 2 + (r() * 2.0).floor() as i64;
        for c in 0..cuts {
            let ang = r() * PI;
            let len = 10.0 + (r() * 10.0).floor();
            let mut t = -len / 2.0;
            while t <= len / 2.0 {
                for w in [-0.5, 0.0, 0.5] {
                    let px = round(gx + cos(ang) * t + (c - 1) as f64 * 4.0 + w) as i64;
                    let py = round(gy + sin(ang) * t + w) as i64;
                    if py < 5 || py >= s - 5 {
                        continue;
                    }
                    put(&mut albedo, px, py, VEIN_HEART, 255);
                    put(&mut emission, px, py, VEIN_HEART, 255);
                }
                t += 0.5;
            }
        }
    }
    Art { albedo, emission }
}

/// courtLavaArt: the lake of fire under the courts, a crust floating on it.
pub fn court_lava_art(seed: u32) -> Art {
    let s = GATE_ART_SIZE;
    let (mut albedo, mut emission) = (image(s), image(s));
    let (heat, fine, crust) = (noise_field(seed, 4), noise_field(seed + 2, 16), noise_field(seed + 1, 8));
    let (cool, hot, crust_c) = ([70.0, 12.0, 4.0], [255.0, 150.0, 40.0], [20.0, 11.0, 9.0]);
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            let h = 0.7 * heat(xf, yf, s) + 0.3 * fine(xf, yf, s);
            let c = crust(xf, yf, s);
            let col = mix(cool, hot, clamp01((h - 0.2) / 0.65));
            let k = clamp01((c - 0.62) / 0.12);
            put(&mut albedo, x, y, mix(col, crust_c, k), 255);
            put(&mut emission, x, y, mix(col, BLACK, k), 255);
        }
    }
    Art { albedo, emission }
}

/// courtArt: the court's records and their pictures.
pub fn court_art() -> Vec<(u32, Art)> {
    vec![
        (COURT_FLOOR_RECORD, court_floor_art(0x0c07)),
        (COURT_RUNE_RECORD, court_rune_art(0x0c11)),
        (COURT_LAVA_RECORD, court_lava_art(0x0c1a)),
    ]
}
