//! The port's pictures (`src/world/portArt.js`), painted in code with the yards' tools (`src/world/merchantYards/merchantYardArt.js`
//! YARD_ART_KIT: its seeded rng, tileable value noise, mix, the signboard and its word) - every record the lighthouse
//! and the shipyard wear under PORT_ARCHIVE, rows top-down.

use super::rec as r;
use crate::makers::js::{cos, hypot, round, sin, PI};
use crate::makers::paint::{rng, Picture};

pub(crate) type Rgb = [u8; 3];

/// A material picture's side, texels.
pub const YARD_ART_SIZE: u32 = 64;
const S: u32 = YARD_ART_SIZE;
/// A signboard's picture, texels.
pub const SIGN_ART_W: u32 = 224;
pub const SIGN_ART_H: u32 = 96;
/// The emblem's square on the board's left, texels.
pub const SIGN_EMBLEM: u32 = 80;
pub const SIGN_GLYPH_W: usize = 5;
pub const SIGN_GLYPH_H: usize = 7;
pub const SIGN_LETTER_SCALE: i64 = 3;
const IRON_DARK: Rgb = [40, 38, 38];
const IRON_LIGHT: Rgb = [92, 88, 86];
const BOARD_DARK: Rgb = [52, 34, 22];
const BOARD_LIGHT: Rgb = [92, 62, 38];
const PAINT: Rgb = [232, 214, 166];
const PAINT_SHADOW: Rgb = [26, 16, 10];

/// Tileable value noise over an n x m lattice, sampled at (x, y) in texels of a w x h tile.
pub(crate) fn noise_field(seed: u32, n: i64, w: u32, h: u32, m: i64) -> impl Fn(f64, f64) -> f64 {
    let mut r = rng(seed);
    let lat: Vec<f64> = (0..n * m).map(|_| r() as f32 as f64).collect();
    let at = move |i: i64, j: i64| lat[(j.rem_euclid(m) * n + i.rem_euclid(n)) as usize];
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    move |x: f64, y: f64| {
        let (fx, fy) = ((x / w as f64) * n as f64, (y / h as f64) * m as f64);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (smooth(fx - i), smooth(fy - j));
        let (i, j) = (i as i64, j as i64);
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty
    }
}
fn noise(seed: u32, n: i64) -> impl Fn(f64, f64) -> f64 {
    noise_field(seed, n, S, S, n)
}

pub(crate) fn image(w: u32, h: u32) -> Picture {
    Picture { width: w, height: h, rgba: vec![0; (w * h * 4) as usize] }
}
pub(crate) fn put(img: &mut Picture, x: i64, y: i64, c: Rgb) {
    if x < 0 || y < 0 || x >= img.width as i64 || y >= img.height as i64 {
        return;
    }
    let i = ((y * img.width as i64 + x) * 4) as usize;
    img.rgba[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
}
fn get(img: &Picture, x: i64, y: i64) -> Rgb {
    let i = ((y * img.width as i64 + x) * 4) as usize;
    [img.rgba[i], img.rgba[i + 1], img.rgba[i + 2]]
}
pub(crate) fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let k = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| round(a[i] as f64 + (b[i] as f64 - a[i] as f64) * k) as u8)
}

/// Every texel, row by row: `f(x, y)` its colour.
pub(crate) fn fill(img: &mut Picture, mut f: impl FnMut(i64, i64) -> Rgb) {
    for y in 0..img.height as i64 {
        for x in 0..img.width as i64 {
            let c = f(x, y);
            put(img, x, y, c);
        }
    }
}

// ---- the yards' materials ------------------------------------------------------------------------------------------

pub fn yard_wood_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (grain, blot, mut rr) =
        (noise_field(seed, 2, S, S, 16), noise(seed.wrapping_add(1), 4), rng(seed.wrapping_add(2)));
    fill(&mut img, |x, y| {
        let (x, y) = (x as f64, y as f64);
        let c = mix([78, 64, 50], [142, 126, 104], 0.2 + 0.55 * grain(x, y) + 0.25 * (blot(x, y) - 0.5));
        if rr() < 0.03 {
            mix(c, [52, 42, 32], 0.6)
        } else {
            c
        }
    });
    img
}

pub fn yard_plank_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (grain, mut rr) = (noise_field(seed, 16, S, S, 2), rng(seed.wrapping_add(1)));
    let shades: Vec<f64> = (0..S / 8).map(|_| 0.75 + 0.35 * rr()).collect();
    fill(&mut img, |x, y| {
        let c = mix([118, 88, 58], [160, 124, 84], (0.15 + 0.6 * grain(x as f64, y as f64)) * shades[(x / 8) as usize]);
        match x % 8 {
            0 => [58, 40, 26],
            7 => mix(c, [70, 50, 32], 0.5),
            _ => c,
        }
    });
    let s = S as i64;
    for _ in 0..5 {
        let (kx, ky) = ((rr() * S as f64).floor() as i64, (rr() * S as f64).floor() as i64);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (x, y) = ((kx + dx + s) % s, (ky + dy + s) % s);
                if x % 8 != 0 {
                    let c = mix(get(&img, x, y), [62, 42, 24], if dx == 0 && dy == 0 { 0.8 } else { 0.4 });
                    put(&mut img, x, y, c);
                }
            }
        }
    }
    img
}

/// Rows of staggered pieces: the cut widths, the stagger and each piece's shade, as the shingles, ashlar and slates
/// draw them (`cuts` grown while under `stop`, each `min` plus up to `spread` more).
fn row_cuts(
    rr: &mut impl FnMut() -> f64,
    stop: i64,
    min: i64,
    spread: f64,
    shade: (f64, f64),
) -> (Vec<i64>, i64, Vec<f64>) {
    let mut cuts = vec![0i64];
    while *cuts.last().unwrap() < stop {
        let c = cuts.last().unwrap() + min + (rr() * spread).floor() as i64;
        cuts.push(c);
    }
    let shift = (rr() * S as f64).floor() as i64;
    let shades = cuts.iter().map(|_| shade.0 + shade.1 * rr()).collect();
    (cuts, shift, shades)
}
fn piece_of(cuts: &[i64], x0: i64) -> usize {
    let mut k = 0;
    while k + 1 < cuts.len() && cuts[k + 1] <= x0 {
        k += 1;
    }
    k
}

pub fn yard_shingle_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let mut rr = rng(seed);
    let grain = noise_field(seed.wrapping_add(1), 32, S, S, 4);
    let s = S as i64;
    for row in 0..s / 8 {
        let (cuts, shift, shade) = row_cuts(&mut rr, s - 11, 5, 7.0, (0.55, 0.45));
        let ragged: Vec<i64> = (0..s).map(|_| if rr() < 0.35 { 1 } else { 0 }).collect();
        for y in row * 8..row * 8 + 8 {
            for x0 in 0..s {
                let x = (x0 + shift) % s;
                let k = piece_of(&cuts, x0);
                let mut c = mix([70, 58, 50], [138, 118, 98], shade[k] * (0.55 + 0.45 * grain(x as f64, y as f64)));
                if y >= row * 8 + 7 - ragged[x0 as usize] {
                    c = mix(c, [28, 22, 18], 0.75);
                } else if x0 == cuts[k] {
                    c = mix(c, [36, 28, 22], 0.7);
                }
                put(&mut img, x, y, c);
            }
        }
    }
    img
}

pub fn yard_hay_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (streak, blot) = (noise_field(seed, 2, S, S, 32), noise(seed.wrapping_add(1), 4));
    fill(&mut img, |x, y| {
        let (x, y) = (x as f64, y as f64);
        mix([150, 116, 48], [222, 194, 112], 0.25 + 0.6 * streak(x, y) + 0.2 * (blot(x, y) - 0.5))
    });
    img
}

/// Short strokes strewn over a picture: `count` of them, each from `draw` (its colour, its length and its curl).
fn strokes(
    img: &mut Picture,
    rr: &mut impl FnMut() -> f64,
    count: u32,
    turn: f64,
    mut draw: impl FnMut(&mut dyn FnMut() -> f64) -> (Rgb, u32, f64),
) {
    let s = S as f64;
    for _ in 0..count {
        let (mut x, mut y) = (rr() * s, rr() * s);
        let a = rr() * turn;
        let (c, len, curl) = draw(rr);
        for i in 0..len {
            put(img, (x.floor() as i64 + S as i64) % S as i64, (y.floor() as i64 + S as i64) % S as i64, c);
            x += cos(a + i as f64 * curl);
            y += sin(a + i as f64 * curl);
        }
    }
}

pub fn yard_dirt_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (n, fine, mut rr) = (noise(seed, 8), noise(seed.wrapping_add(1), 32), rng(seed.wrapping_add(2)));
    fill(&mut img, |x, y| {
        let (x, y) = (x as f64, y as f64);
        mix([74, 56, 38], [122, 96, 66], 0.3 + 0.45 * n(x, y) + 0.25 * (fine(x, y) - 0.5))
    });
    strokes(&mut img, &mut rr, 40, PI, |r| ([196, 168, 92], 3 + (r() * 4.0).floor() as u32, 0.0));
    img
}

pub fn yard_gravel_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (n, mut rr) = (noise(seed, 8), rng(seed.wrapping_add(1)));
    fill(&mut img, |x, y| {
        let c = mix([92, 88, 80], [140, 134, 122], 0.3 + 0.5 * n(x as f64, y as f64));
        let g = rr();
        if g < 0.12 {
            mix(c, [58, 54, 50], 0.6)
        } else if g > 0.9 {
            mix(c, [176, 170, 158], 0.5)
        } else {
            c
        }
    });
    img
}

pub fn yard_water_art(seed: u32) -> Picture {
    let w = 32;
    let mut img = image(w, w);
    let n = noise_field(seed, 4, w, w, 4);
    fill(&mut img, |x, y| {
        let sheen = 0.6 + 0.4 * sin(((x + y) as f64 / w as f64) * PI * 6.0);
        mix([28, 40, 44], [74, 98, 102], 0.3 + 0.5 * n(x as f64, y as f64) * sheen)
    });
    img
}

pub fn yard_iron_art(seed: u32) -> Picture {
    let w = 32;
    let mut img = image(w, w);
    let (n, mut rr) = (noise_field(seed, 4, w, w, 4), rng(seed.wrapping_add(1)));
    fill(&mut img, |x, y| {
        let c = mix(IRON_DARK, IRON_LIGHT, 0.3 + 0.5 * n(x as f64, y as f64));
        if rr() < 0.06 {
            mix(c, [118, 62, 30], 0.5)
        } else {
            c
        }
    });
    img
}

// ---- the port's materials ------------------------------------------------------------------------------------------

/// Grey ashlar: courses sixteen texels high, blocks staggered, mortar between.
pub fn port_stone_art(seed: u32) -> Picture {
    let (light, dark, mortar) = ([158, 154, 146], [92, 90, 86], [70, 68, 64]);
    let mut img = image(S, S);
    let (mut rr, n) = (rng(seed), noise(seed.wrapping_add(1), 8));
    let s = S as i64;
    for row in 0..s / 16 {
        let (cuts, shift, shade) = row_cuts(&mut rr, s - 20, 20, 17.0, (0.35, 0.5));
        for y in row * 16..row * 16 + 16 {
            for x0 in 0..s {
                let x = (x0 + shift) % s;
                let k = piece_of(&cuts, x0);
                let mut c = mix(dark, light, shade[k] + 0.3 * (n(x as f64, y as f64) - 0.5));
                if y == row * 16 + 15 || x0 == cuts[k] {
                    c = mortar;
                } else if y == row * 16 || x0 == cuts[k] + 1 {
                    c = mix(c, [196, 192, 184], 0.25);
                }
                if rr() < 0.025 {
                    c = mix(c, mortar, 0.6);
                }
                put(&mut img, x, y, c);
            }
        }
    }
    img
}

pub fn port_whitewash_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (n, fine, under) = (noise(seed, 6), noise(seed.wrapping_add(1), 24), port_stone_art(seed.wrapping_add(2)));
    fill(&mut img, |x, y| {
        let (fx, fy) = (x as f64, y as f64);
        let base = mix([206, 204, 196], [238, 236, 228], 0.4 + 0.5 * n(fx, fy) + 0.2 * (fine(fx, fy) - 0.5));
        mix(base, get(&under, x, y), 0.08 + 0.05 * (fy / S as f64))
    });
    img
}

pub fn port_slate_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (mut rr, n) = (rng(seed), noise(seed.wrapping_add(1), 16));
    let s = S as i64;
    for row in 0..s / 8 {
        let (cuts, shift, shade) = row_cuts(&mut rr, s - 12, 8, 5.0, (0.4, 0.5));
        for y in row * 8..row * 8 + 8 {
            for x0 in 0..s {
                let x = (x0 + shift) % s;
                let k = piece_of(&cuts, x0);
                let mut c = mix([46, 52, 62], [96, 104, 116], shade[k] + 0.2 * (n(x as f64, y as f64) - 0.5));
                if y == row * 8 + 7 {
                    c = [24, 26, 32];
                } else if x0 == cuts[k] {
                    c = mix(c, [30, 32, 40], 0.7);
                }
                put(&mut img, x, y, c);
            }
        }
    }
    img
}

pub fn port_glass_art() -> Picture {
    let w = 32;
    let mut img = image(w, w);
    let h = (w / 2) as f64;
    fill(&mut img, |x, y| {
        let (dx, dy) = ((x as f64 - h + 0.5) / h, (y as f64 - h + 0.5) / h);
        mix([255, 250, 214], [240, 170, 70], ((dx * dx + dy * dy).sqrt() * 0.9).min(1.0))
    });
    img
}

pub fn port_window_art(seed: u32) -> Picture {
    let w = 32;
    let mut img = image(w, w);
    let mut rr = rng(seed);
    let shade: Vec<f64> = (0..64).map(|_| rr()).collect();
    fill(&mut img, |x, y| {
        let (a, b) = (x + y, x - y + w as i64);
        if a % 8 == 0 || b % 8 == 0 {
            return [34, 34, 38];
        }
        let pane = shade[(((a >> 3) * 8 + (b >> 3)) % 64) as usize];
        mix([26, 36, 38], [74, 94, 92], 0.25 + 0.5 * pane - 0.25 * (y as f64 / w as f64))
    });
    img
}

pub fn port_rope_art() -> Picture {
    let mut img = image(32, 32);
    fill(&mut img, |x, y| {
        let t = ((x + y) % 8) as f64 / 8.0;
        mix([118, 92, 54], [196, 162, 104], if t < 0.15 { 0.1 } else { 0.4 + 0.6 * sin(t * PI) })
    });
    img
}

pub fn port_canvas_art(seed: u32) -> Picture {
    let w = 32;
    let mut img = image(w, w);
    let n = noise_field(seed, 4, w, w, 4);
    fill(&mut img, |x, y| {
        let weave = if (x + y) % 2 != 0 { 0.08 } else { 0.0 };
        mix([200, 190, 164], [232, 224, 202], 0.4 + 0.4 * n(x as f64, y as f64) - weave)
    });
    img
}

pub fn port_tar_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (streak, n) = (noise_field(seed, 2, S, S, 16), noise(seed.wrapping_add(1), 8));
    fill(&mut img, |x, y| {
        let (x, y) = (x as f64, y as f64);
        mix([18, 16, 14], [64, 48, 34], 0.15 + 0.5 * streak(x, y) * n(x, y))
    });
    img
}

pub fn port_sawdust_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (n, mut rr) = (noise(seed, 8), rng(seed.wrapping_add(1)));
    fill(&mut img, |x, y| mix([118, 98, 70], [166, 142, 104], 0.3 + 0.55 * n(x as f64, y as f64)));
    strokes(&mut img, &mut rr, 60, PI * 2.0, |r| {
        let len = 2 + (r() * 4.0).floor() as u32;
        let curl = if r() < 0.4 { 0.6 } else { 0.0 };
        let c = if r() < 0.5 { [214, 186, 132] } else { [188, 154, 100] };
        (c, len, curl)
    });
    img
}

pub fn port_hull_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (grain, mut rr) = (noise_field(seed, 4, S, S, 16), rng(seed.wrapping_add(1)));
    let shades: Vec<f64> = (0..S / 8).map(|_| 0.7 + 0.3 * rr()).collect();
    fill(&mut img, |x, y| {
        let strake = y / 8;
        let c =
            mix([142, 104, 62], [196, 156, 102], (0.25 + 0.6 * grain(x as f64, y as f64)) * shades[strake as usize]);
        if y % 8 == 0 {
            [44, 30, 18]
        } else if (x + strake * 7) % 16 == 3 && y % 8 == 4 {
            [92, 64, 36]
        } else {
            c
        }
    });
    img
}

pub fn port_cobble_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (mut rr, n) = (rng(seed), noise(seed.wrapping_add(1), 16));
    let s = S as i64;
    for row in 0..s / 8 {
        let shift = (row % 2) * 5;
        let shades: Vec<f64> = (0..s / 10 + 1).map(|_| 0.3 + 0.6 * rr()).collect();
        for y in row * 8..row * 8 + 8 {
            for x in 0..s {
                let k = ((x + shift) % s) / 10;
                let (u, v) = (((x + shift) % s) % 10, y - row * 8);
                let edge = u == 0 || v == 7 || (u == 9 && v == 0);
                let mut c = mix(
                    [84, 82, 78],
                    [150, 146, 136],
                    shades[k as usize % shades.len()] + 0.25 * (n(x as f64, y as f64) - 0.5),
                );
                if edge {
                    c = [44, 42, 40];
                } else if u == 1 || v == 0 {
                    c = mix(c, [184, 180, 170], 0.3);
                }
                put(&mut img, x, y, c);
            }
        }
    }
    img
}

pub fn port_door_art(seed: u32) -> Picture {
    let mut img = yard_plank_art(seed);
    let s = S as i64;
    for y in 0..s {
        for x in 0..s {
            let c = mix(get(&img, x, y), [40, 26, 16], 0.35);
            put(&mut img, x, y, c);
        }
    }
    for sy in [12, 48] {
        for x in 0..s {
            for y in sy..sy + 4 {
                put(&mut img, x, y, mix(IRON_DARK, IRON_LIGHT, if y == sy { 0.6 } else { 0.2 }));
                if x % 8 == 4 && y == sy + 1 {
                    put(&mut img, x, y, [150, 146, 142]);
                    put(&mut img, x + 1, y + 1, [20, 18, 18]);
                }
            }
        }
    }
    img
}

pub fn port_notices_art(seed: u32) -> Picture {
    let w = 64;
    let mut img = image(w, w);
    let (n, mut rr) = (noise_field(seed, 16, w, w, 16), rng(seed.wrapping_add(1)));
    fill(&mut img, |x, y| mix([122, 86, 52], [158, 118, 74], 0.3 + 0.6 * n(x as f64, y as f64)));
    for [bx, by, bw, bh] in
        [[4i64, 5, 16, 20], [24, 3, 18, 22], [45, 6, 15, 18], [6, 32, 18, 26], [28, 30, 16, 24], [47, 34, 13, 22]]
    {
        let paper = mix([214, 204, 176], [236, 230, 210], rr());
        for y in by..by + bh {
            for x in bx..bx + bw {
                put(&mut img, x, y, paper);
            }
        }
        let mut ly = by + 4;
        while ly < by + bh - 2 {
            let mut x = bx + 2;
            // the line's end is drawn again each step, as the JS's loop test reads it
            while x < bx + bw - 2 - (rr() * 5.0).floor() as i64 {
                put(&mut img, x, ly, [58, 50, 44]);
                x += 1;
            }
            ly += 3;
        }
        put(&mut img, bx + bw / 2, by + 1, [170, 30, 26]);
    }
    img
}

pub fn port_brass_art(seed: u32) -> Picture {
    let w = 32;
    let mut img = image(w, w);
    let n = noise_field(seed, 4, w, w, 4);
    fill(&mut img, |x, y| mix([132, 98, 34], [226, 186, 92], 0.25 + 0.7 * n(x as f64, y as f64)));
    img
}

/// The beacon's fire, 32 across and 64 high: three tongues of flame, nothing round them (alpha 0, a cutout).
pub fn port_flame_art(seed: u32) -> Picture {
    let (w, h) = (32u32, 64u32);
    let mut img = image(w, h);
    let rag = noise_field(seed, 8, w, h, 16);
    let tongues = [[0.5, 0.97, 0.34, 0.0], [0.27, 0.66, 0.22, 1.7], [0.74, 0.74, 0.23, 3.1]];
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let u = (x as f64 + 0.5) / w as f64;
            let hh = 1.0 - (y as f64 + 0.5) / h as f64;
            let mut heat = -1f64;
            for [m, top, tw, ph] in tongues {
                if hh >= top {
                    continue;
                }
                let along = hh / top;
                let mid = m + 0.06 * sin(along * 7.0 + ph) * along;
                let half = tw * libm::pow(1.0 - along, 0.8) * (0.85 + 0.3 * rag(x as f64, y as f64));
                let d = (u - mid).abs() / half.max(1e-6);
                if d < 1.0 {
                    heat = heat.max((1.0 - d) * (1.0 - 0.75 * along));
                }
            }
            if heat < 0.0 {
                continue;
            }
            let c = if heat > 0.55 {
                mix([255, 214, 110], [255, 246, 214], (heat - 0.55) / 0.45)
            } else if heat > 0.25 {
                mix([246, 128, 34], [255, 214, 110], (heat - 0.25) / 0.3)
            } else {
                mix([196, 52, 18], [246, 128, 34], heat / 0.25)
            };
            put(&mut img, x, y, c);
        }
    }
    img
}

pub fn port_embers_art(seed: u32) -> Picture {
    let w = 32;
    let mut img = image(w, w);
    let (n, fine) = (noise_field(seed, 4, w, w, 4), noise_field(seed.wrapping_add(1), 16, w, w, 16));
    fill(&mut img, |x, y| {
        let t = 0.55 * n(x as f64, y as f64) + 0.45 * fine(x as f64, y as f64);
        if t < 0.5 {
            mix([22, 14, 12], [70, 22, 10], t / 0.5)
        } else if t < 0.72 {
            mix([150, 40, 12], [244, 124, 32], (t - 0.5) / 0.22)
        } else {
            mix([250, 150, 40], [255, 226, 140], (t - 0.72) / 0.28)
        }
    });
    img
}

// ---- the signboards ------------------------------------------------------------------------------------------------

/// The sign-painter's letters the port's boards need (src/world/merchantYards/merchantYardArt.js SIGN_GLYPHS): `#` painted.
fn sign_glyph(ch: char) -> Option<[&'static str; 7]> {
    Some(match ch {
        'C' => [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."],
        'E' => ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
        'H' => ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'I' => [".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."],
        'P' => ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
        'R' => ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
        'S' => [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
        'W' => ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#"],
        _ => return None,
    })
}

/// The board: dark-stained planks, a seam between each, the cream border painted round it.
fn board(seed: u32) -> Picture {
    let (w, h) = (SIGN_ART_W as i64, SIGN_ART_H as i64);
    let mut img = image(SIGN_ART_W, SIGN_ART_H);
    let grain = noise_field(seed, 4, SIGN_ART_W, SIGN_ART_H, 24);
    fill(&mut img, |x, y| {
        if y % 24 == 0 {
            [30, 20, 12]
        } else {
            mix(BOARD_DARK, BOARD_LIGHT, 0.2 + 0.6 * grain(x as f64, y as f64))
        }
    });
    let (b, inner) = (4, 7);
    for y in 0..h {
        for x in 0..w {
            let d = x.min(y).min(w - 1 - x).min(h - 1 - y);
            if d >= b && d < b + 2 {
                put(&mut img, x, y, PAINT);
            } else if d == inner {
                put(&mut img, x, y, mix(PAINT, BOARD_DARK, 0.45));
            }
        }
    }
    img
}

/// The word, centred in the board's right part, its shadow a texel down and right.
fn paint_word(img: &mut Picture, word: &str) {
    let s = SIGN_LETTER_SCALE;
    let (w, h) = (img.width as i64, img.height as i64);
    let gw = SIGN_GLYPH_W as i64;
    let width = (word.chars().count() as i64 * (gw + 1) - 1) * s;
    let left = SIGN_EMBLEM as i64 + round((w - SIGN_EMBLEM as i64 - 8 - width) as f64 / 2.0) as i64;
    let top = round((h - SIGN_GLYPH_H as i64 * s) as f64 / 2.0) as i64;
    let mut cells = Vec::new();
    for (k, ch) in word.chars().enumerate() {
        let Some(g) = sign_glyph(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            for (gx, c) in row.bytes().enumerate() {
                if c != b'#' {
                    continue;
                }
                for sy in 0..s {
                    for sx in 0..s {
                        cells.push((left + (k as i64 * (gw + 1) + gx as i64) * s + sx, top + gy as i64 * s + sy));
                    }
                }
            }
        }
    }
    for &(x, y) in &cells {
        put(img, x + 1, y + 1, PAINT_SHADOW);
    }
    for &(x, y) in &cells {
        put(img, x, y, PAINT);
    }
}

/// The SHIPS board's anchor: ring, shank, stock, the crown's arms and the flukes, a cream edge round them.
fn paint_anchor(img: &mut Picture) {
    let cx = (SIGN_EMBLEM / 2 + 4) as f64;
    let (top, bottom) = (10.0, (SIGN_ART_H - 14) as f64);
    let iron = |x: i64, y: i64| {
        let (x, y) = (x as f64, y as f64);
        let dx = x - cx;
        if (hypot(&[dx, y - (top + 5.0)]) - 5.0).abs() < 1.7 {
            return true;
        }
        if dx.abs() <= 2.0 && y >= top + 9.0 && y <= bottom {
            return true;
        }
        if (y - (top + 15.0)).abs() <= 1.6 && dx.abs() <= 15.0 {
            return true;
        }
        let ay = bottom - y;
        let arm = hypot(&[dx, (y - (bottom - 22.0)) * 1.05]);
        if (-2.0..=16.0).contains(&ay) && (arm - 22.0).abs() < 2.2 {
            return true;
        }
        [-1.0, 1.0].iter().any(|s| {
            (dx - s * 20.0).abs() <= 3.0 - (y - (bottom - 13.0)).abs() / 3.0 && y >= bottom - 19.0 && y <= bottom - 8.0
        })
    };
    let (h, we) = (SIGN_ART_H as i64, (SIGN_EMBLEM + 8) as i64);
    for y in 0..h {
        for x in 0..we {
            if !iron(x, y) && (iron(x - 1, y) || iron(x + 1, y) || iron(x, y - 1) || iron(x, y + 1)) {
                put(img, x, y, PAINT);
            }
        }
    }
    for y in 0..h {
        for x in 0..we {
            if iron(x, y) {
                let t = 0.3 + 0.5 * ((x as f64 - cx + y as f64 - top) / (2.0 * SIGN_ART_H as f64) + 0.5);
                put(img, x, y, mix(IRON_LIGHT, IRON_DARK, t));
            }
        }
    }
}

/// The CREW board's coil of rope: rings of hemp round a dark middle, a tail hanging from it.
fn paint_coil(img: &mut Picture) {
    let (cx, cy) = ((SIGN_EMBLEM / 2 + 4) as i64, (SIGN_ART_H / 2) as i64);
    for y in 0..SIGN_ART_H as i64 {
        for x in 0..(SIGN_EMBLEM + 8) as i64 {
            let d = hypot(&[(x - cx) as f64, (y - cy) as f64]);
            if !(7.0..=31.0).contains(&d) {
                continue;
            }
            let ring = (d / 6.0).floor() as i64;
            let t = (d % 6.0) / 6.0;
            let k = if ring % 2 != 0 { 0.3 } else { 0.6 };
            put(img, x, y, mix([110, 82, 44], [214, 176, 112], k * sin(t * PI) + 0.25));
        }
    }
    for y in cy + 28..SIGN_ART_H as i64 - 6 {
        for x in cx + 20..cx + 25 {
            put(img, x, y, mix([110, 82, 44], [214, 176, 112], ((x + y) % 5) as f64 / 5.0));
        }
    }
}

/// A port signboard: the shipyard's anchor and SHIPS, or the crew hall's coil and CREW.
pub fn port_sign_art(crew: bool) -> Picture {
    let mut img = board(if crew { 0x51b3 } else { 0x51b1 });
    if crew {
        paint_coil(&mut img);
    } else {
        paint_anchor(&mut img);
    }
    paint_word(&mut img, if crew { "CREW" } else { "SHIPS" });
    img
}

/// PORT_PAINTERS: each picture of the port's and its record, in record order.
pub fn port_art() -> Vec<(u32, Picture)> {
    vec![
        (r::WOOD, yard_wood_art(0x7d01)),
        (r::PLANK, yard_plank_art(0x91a7)),
        (r::SHINGLE, yard_shingle_art(0x5a1e)),
        (r::HAY, yard_hay_art(0x4a77)),
        (r::DIRT, yard_dirt_art(0xd127)),
        (r::GRAVEL, yard_gravel_art(0x6a3e)),
        (r::WATER, yard_water_art(0x3a7e)),
        (r::IRON, yard_iron_art(0x1207)),
        (r::STONE, port_stone_art(0x5701)),
        (r::WHITEWASH, port_whitewash_art(0x3417)),
        (r::SLATE, port_slate_art(0x51a7)),
        (r::GLASS, port_glass_art()),
        (r::WINDOW, port_window_art(0x1ead)),
        (r::ROPE, port_rope_art()),
        (r::CANVAS, port_canvas_art(0xca57)),
        (r::TAR, port_tar_art(0x7a12)),
        (r::SAWDUST, port_sawdust_art(0x5a0d)),
        (r::HULL, port_hull_art(0x0a4c)),
        (r::COBBLE, port_cobble_art(0xc0bb)),
        (r::DOOR, port_door_art(0xd007)),
        (r::NOTICES, port_notices_art(0x0b11)),
        (r::BRASS, port_brass_art(0xb2a5)),
        (r::SIGN_SHIPS, port_sign_art(false)),
        (r::SIGN_CREW, port_sign_art(true)),
        (r::FLAME, port_flame_art(0xf1a3)),
        (r::EMBERS, port_embers_art(0xe3b1)),
    ]
}

/// PORT_HOW: whether a record is a cutout and whether it is its own light.
pub fn port_how(rec: u32) -> (bool, bool) {
    match rec {
        r::FLAME => (true, true),
        r::EMBERS => (false, true),
        _ => (false, false),
    }
}
