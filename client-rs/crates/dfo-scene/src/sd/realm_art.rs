//! sdRealmArt.js: every picture the realm's own records wear, painted through the Hour's paint box: the walk's flags,
//! the brass, the islands' undersides, the dial's stone, the arena's plates, the Threshold's cobbles, the gold edge
//! line, the pillars' ashlar, and the hang's two (sdHangArt.js).

use super::hang_art::hang_art;
use super::look::SD_RAMP;
use super::pixel_kit::{
    bevel, blend_rgb, image, noise_field, palette_of, put, quantize, ramp, rivet, rng, scale, step, Img, Rgb,
};
use crate::mesh::js_hypot;

/// A picture and its own light (`{ albedo, emission }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    pub albedo: Img,
    pub emission: Img,
}

pub const SD_ART_SIZE: usize = 64;
pub const SD_DIAL_SIZE: usize = 256;
pub const SD_ROOT_ART_H: usize = 128;
pub const SD_BRASS: Rgb = [196, 146, 64];
pub const SD_BRASS_BRIGHT: Rgb = [246, 206, 120];
pub const SD_STONE: Rgb = [34, 30, 28];
pub const SD_STONE_DARK: Rgb = [16, 14, 14];
pub const SD_BRASS_EDGE_GLOW: f64 = 0.04;
pub const SD_EDGE_GLOW: f64 = 0.36;

fn tile() -> Img {
    image(SD_ART_SIZE, SD_ART_SIZE)
}

fn noise64(seed: u32, n: i64) -> impl Fn(f64, f64) -> f64 {
    noise_field(seed, n, 64.0, 64.0, None)
}

/// realmFloorArt: basalt flags a metre square in running bond, bevelled, a chip or a crack here and there.
pub fn realm_floor_art(seed: u32) -> Art {
    const S: i64 = 64;
    const F: i64 = 32;
    const J: i64 = 2;
    let b = &SD_RAMP.basalt[..];
    let (mut albedo, emission) = (tile(), tile());
    let mut r = rng(seed);
    let tone = noise64(seed + 1, 4);
    let fine = noise64(seed + 2, 16);
    let shade: Vec<f64> = (0..8).map(|_| 0.35 + 0.3 * r()).collect();
    for y in 0..S {
        for x in 0..S {
            let row = y / F;
            let xs = x + (row % 2) * (F / 2);
            let (fx, fy) = (xs.rem_euclid(F), y % F);
            let k = row * 4 + xs.rem_euclid(S) / F;
            let (xf, yf) = (x as f64, y as f64);
            if fx < J || fy < J {
                put(&mut albedo, xf, yf, step(b, 0.0));
                continue;
            }
            let t = shade[(k % 8) as usize] + 0.18 * (tone(xf, yf) - 0.5) + 0.08 * (fine(xf, yf) - 0.5);
            put(&mut albedo, xf, yf, ramp(b, t, xf, yf));
        }
    }
    for row in 0..2 {
        for c in 0..3 {
            bevel(&mut albedo, c * F - (row % 2) * (F / 2) + J, row * F + J, F - J, F - J, step(b, 3.0), step(b, 1.0));
        }
    }
    for _ in 0..5 {
        let (mut x, mut y) = ((r() * S as f64).floor(), (r() * S as f64).floor());
        let len = 4 + (r() * 6.0).floor() as i64;
        let dx = if r() < 0.5 { 1.0 } else { 0.0 };
        for _ in 0..len {
            put(&mut albedo, x, y, step(b, 0.0));
            x += if dx != 0.0 {
                dx
            } else if r() < 0.5 {
                1.0
            } else {
                0.0
            };
            y += if 1.0 - dx != 0.0 {
                1.0 - dx
            } else if r() < 0.5 {
                1.0
            } else {
                0.0
            };
        }
    }
    quantize(&mut albedo, &palette_of(&[b]));
    Art { albedo, emission }
}

/// realmBrassArt: brass rubbed along its grain in riveted plates; its own light only on the rubbed edges.
pub fn realm_brass_art(seed: u32) -> Art {
    const S: i64 = 64;
    let (br, vg) = (&SD_RAMP.brass[..], &SD_RAMP.verdigris[..]);
    let (mut albedo, mut emission) = (tile(), tile());
    let grain = noise_field(seed, 16, 64.0, 64.0, Some(2));
    let broad = noise64(seed + 2, 4);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let g = 0.55 * grain(xf, yf) + 0.45 * broad(xf, yf);
            put(&mut albedo, xf, yf, ramp(br, 0.2 + 0.55 * g, xf, yf));
        }
    }
    let mut px = 0;
    while px < S {
        for y in 0..S {
            put(&mut albedo, px as f64, y as f64, step(br, 0.0));
            put(&mut albedo, (px + 1) as f64, y as f64, if y % 8 < 3 { step(vg, 0.0) } else { step(br, 1.0) });
        }
        for ry in [4, S - 5] {
            rivet(&mut albedo, (px + 6) as f64, ry as f64, step(br, 3.0), step(br, 0.0), step(br, 5.0));
        }
        px += 32;
    }
    for x in 0..S {
        for y in [0, 16, 32, 48] {
            let (xf, yf) = (x as f64, y as f64);
            put(&mut albedo, xf, yf, step(br, 4.0));
            put(&mut emission, xf, yf, scale(step(br, 4.0), SD_BRASS_EDGE_GLOW));
            put(&mut albedo, xf, yf + 15.0, step(br, 0.0));
        }
    }
    quantize(&mut albedo, &palette_of(&[br, vg]));
    Art { albedo, emission }
}

/// realmRootArt: the islands' undersides, top to tip, like a cake cut through.
pub fn realm_root_art(seed: u32) -> Art {
    const W: i64 = SD_ART_SIZE as i64;
    const H: i64 = SD_ROOT_ART_H as i64;
    let (b, ea, br, vo) = (&SD_RAMP.basalt[..], &SD_RAMP.earth[..], &SD_RAMP.brass[..], &SD_RAMP.void[..]);
    let (mut albedo, mut emission) = (image(W as usize, H as usize), image(W as usize, H as usize));
    let mut r = rng(seed);
    let tone = noise_field(seed, 8, W as f64, H as f64, None);
    let wob = noise_field(seed + 3, 6, W as f64, H as f64, None);
    const LIP: i64 = 8;
    const EARTH: i64 = 28;
    const BLOCK: i64 = 72;
    const WORKS: i64 = 100;
    for y in 0..H {
        for x in 0..W {
            let (xf, yf) = (x as f64, y as f64);
            let n = tone(xf, yf);
            let w = (wob(xf, yf) - 0.5) * 6.0;
            let yy = yf + w;
            let c = if yy < LIP as f64 {
                ramp(b, 0.55 + 0.3 * n, xf, yf)
            } else if yy < EARTH as f64 {
                ramp(ea, 0.25 + 0.45 * n, xf, yf)
            } else if yy < BLOCK as f64 {
                // a texel the wobble lifts above EARTH: its course floors to -1, and % keeps the sign as the JS's does
                let course = ((y - EARTH) as f64 / 11.0).floor() as i64;
                let bx = (((x + (course % 2) * 8) % 16) + 16) % 16;
                let by = (y - EARTH) % 11;
                let mut c = if bx < 1 || by < 1 { step(b, 0.0) } else { ramp(b, 0.15 + 0.35 * n, xf, yf) };
                if by == 1 && bx >= 1 {
                    c = step(b, 2.0);
                }
                c
            } else if yy < WORKS as f64 {
                ramp(b, 0.05 + 0.3 * n, xf, yf)
            } else {
                let t = ((y - WORKS) as f64 / (H - WORKS) as f64).min(1.0) * 0.5;
                blend_rgb(ramp(b, 0.1 + 0.2 * n, xf, yf), step(vo, 3.0), t)
            };
            put(&mut albedo, xf, yf, c);
            put(&mut emission, xf, yf, [0, 0, 0]);
        }
    }
    for _ in 0..7 {
        let mut x = r() * W as f64;
        for y in LIP..EARTH + 6 {
            put(&mut albedo, x, y as f64, step(ea, 0.0));
            if r() < 0.3 {
                put(&mut albedo, x + 1.0, y as f64, step(ea, 1.0));
            }
            x += if r() < 0.5 { -0.6 } else { 0.6 };
        }
    }
    let gx = (r() * W as f64).floor() as i64;
    for i in 0..40 {
        let x = gx + i;
        let toothy = if (i / 3) % 2 == 0 { 0 } else { 3 };
        for y in BLOCK + 6 + toothy..BLOCK + 13 {
            put(&mut albedo, x as f64, y as f64, step(br, if y == BLOCK + 6 + toothy { 3.0 } else { 1.0 }));
        }
    }
    let py = (BLOCK + 18) as f64;
    for x in 0..W {
        let xf = x as f64;
        for (d, s) in [(0.0, 3.0), (1.0, 2.0), (2.0, 1.0), (3.0, 0.0)] {
            put(&mut albedo, xf, py + d, step(br, s));
        }
    }
    quantize(&mut albedo, &palette_of(&[b, ea, br, vo]));
    Art { albedo, emission }
}

/// realmDialArt: the Hour-dial's stone, one image over the Orrery's hall, a faint ring of wear.
pub fn realm_dial_art(seed: u32) -> Art {
    let s = SD_DIAL_SIZE;
    let b = &SD_RAMP.basalt[..];
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    let tone = noise_field(seed, 16, s as f64, s as f64, None);
    let sf = s as f64;
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            let (u, v) = (((xf + 0.5) / sf) * 2.0 - 1.0, ((yf + 0.5) / sf) * 2.0 - 1.0);
            let r = js_hypot(&[u, v]);
            let worn = if r > 0.6 && r < 0.78 { 0.12 } else { 0.0 };
            put(&mut albedo, xf, yf, blend_rgb(step(b, 0.0), step(b, 2.0), 0.3 + 0.55 * tone(xf, yf) + worn));
            put(&mut emission, xf, yf, [0, 0, 0]);
        }
    }
    Art { albedo, emission }
}

/// realmArenaArt: the Last Moment's floor, one dark bronze plate a tile.
pub fn realm_arena_art(seed: u32) -> Art {
    const S: i64 = 64;
    let bz = &SD_RAMP.bronze[..];
    let (mut albedo, emission) = (tile(), tile());
    let tone = noise64(seed + 1, 4);
    let fine = noise64(seed + 2, 16);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            if x < 2 || y < 2 {
                put(&mut albedo, xf, yf, step(bz, 0.0));
                continue;
            }
            put(&mut albedo, xf, yf, ramp(bz, 0.3 + 0.35 * tone(xf, yf) + 0.1 * (fine(xf, yf) - 0.5), xf, yf));
        }
    }
    bevel(&mut albedo, 2, 2, S - 2, S - 2, step(bz, 3.0), step(bz, 0.0));
    for x in 6..S - 4 {
        if x % 8 != 0 {
            put(&mut albedo, x as f64, (S / 2) as f64, step(bz, 1.0));
        }
    }
    for (x, y) in [(6, 6), (S - 5, 6), (6, S - 5), (S - 5, S - 5)] {
        rivet(&mut albedo, x as f64, y as f64, step(bz, 3.0), step(bz, 0.0), step(bz, 4.0));
    }
    quantize(&mut albedo, &palette_of(&[bz]));
    Art { albedo, emission }
}

/// realmCobbleArt: the Threshold's cobbles in dark mortar, a crack or two welded shut with brass.
pub fn realm_cobble_art(seed: u32) -> Art {
    const S: f64 = 64.0;
    const N: usize = 8;
    let (co, br) = (&SD_RAMP.cobble[..], &SD_RAMP.brass[..]);
    let (mut albedo, emission) = (tile(), tile());
    let mut r = rng(seed);
    let cell = S / N as f64;
    let mut seeds: Vec<[f64; 3]> = Vec::with_capacity(N * N);
    for j in 0..N {
        for i in 0..N {
            let a = (i as f64 + 0.2 + 0.6 * r()) * cell;
            let b = (j as f64 + 0.2 + 0.6 * r()) * cell;
            seeds.push([a, b, 0.2 + 0.38 * r()]);
        }
    }
    for y in 0..64 {
        for x in 0..64 {
            let (xf, yf) = (x as f64, y as f64);
            let (mut d1, mut d2, mut best) = (f64::INFINITY, f64::INFINITY, seeds[0]);
            for s in &seeds {
                for ox in [-S, 0.0, S] {
                    for oy in [-S, 0.0, S] {
                        let d = js_hypot(&[xf + 0.5 - s[0] - ox, yf + 0.5 - s[1] - oy]);
                        if d < d1 {
                            d2 = d1;
                            d1 = d;
                            best = [s[0] + ox, s[1] + oy, s[2]];
                        } else if d < d2 {
                            d2 = d;
                        }
                    }
                }
            }
            if d2 - d1 < 1.6 {
                put(&mut albedo, xf, yf, step(co, 0.0));
                continue;
            }
            let (lx, ly) = ((xf + 0.5 - best[0]) / cell, (yf + 0.5 - best[1]) / cell);
            let lit = best[2] - 0.35 * (lx + ly) - if d2 - d1 < 2.6 { 0.12 } else { 0.0 };
            put(&mut albedo, xf, yf, ramp(co, lit, xf, yf));
        }
    }
    for _ in 0..2 {
        let (mut x, mut y) = (r() * S, r() * S);
        let dx = r() - 0.5;
        let len = 18 + (r() * 14.0).floor() as i64;
        for _ in 0..len {
            put(&mut albedo, x, y, step(br, 1.0));
            put(&mut albedo, x + 1.0, y, step(br, 0.0));
            x += dx + (r() - 0.5) * 0.8;
            y += 1.0;
        }
    }
    quantize(&mut albedo, &palette_of(&[co, br]));
    Art { albedo, emission }
}

/// realmEdgeArt: the edge line's gold, alight at the ambient rung.
pub fn realm_edge_art() -> Art {
    let br = &SD_RAMP.brass[..];
    let (mut albedo, mut emission) = (image(8, 8), image(8, 8));
    for y in 0..8 {
        for x in 0..8 {
            let c = step(br, if y < 2 { 5.0 } else { 4.0 });
            put(&mut albedo, x as f64, y as f64, c);
            put(&mut emission, x as f64, y as f64, scale(c, SD_EDGE_GLOW));
        }
    }
    Art { albedo, emission }
}

/// realmPillarArt: the arena's pillars' basalt ashlar in courses.
pub fn realm_pillar_art(seed: u32) -> Art {
    const S: i64 = 64;
    const W: i64 = 32;
    const H: i64 = 16;
    const J: i64 = 2;
    let b = &SD_RAMP.basalt[..];
    let (mut albedo, emission) = (tile(), tile());
    let mut r = rng(seed);
    let tone = noise64(seed + 1, 4);
    let fine = noise64(seed + 2, 16);
    let shade: Vec<f64> = (0..16).map(|_| 0.22 + 0.3 * r()).collect();
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            let row = y / H;
            let xs = x + (row % 2) * (W / 2);
            let (bx, by) = (xs.rem_euclid(W), y % H);
            let k = row * 2 + xs.rem_euclid(S) / W;
            if bx < J || by < J {
                put(&mut albedo, xf, yf, step(b, 0.0));
                continue;
            }
            let t = shade[(k % 16) as usize] + 0.16 * (tone(xf, yf) - 0.5) + 0.06 * (fine(xf, yf) - 0.5);
            put(&mut albedo, xf, yf, ramp(b, t, xf, yf));
        }
    }
    for row in 0..S / H {
        for c in 0..3 {
            bevel(&mut albedo, c * W - (row % 2) * (W / 2) + J, row * H + J, W - J, H - J, step(b, 3.0), step(b, 1.0));
        }
    }
    quantize(&mut albedo, &palette_of(&[b]));
    Art { albedo, emission }
}

/// realmArt: every texture the realm wears, by record.
pub fn realm_art() -> Vec<(u32, Art)> {
    let mut out = vec![
        (0, realm_floor_art(0x5d50)),
        (1, realm_brass_art(0x5d51)),
        (2, realm_root_art(0x5d52)),
        (3, realm_dial_art(0x5d53)),
        (4, realm_arena_art(0x5d54)),
        (31, realm_cobble_art(0x5d55)),
        (32, realm_edge_art()),
        (56, realm_pillar_art(0x5d56)),
    ];
    out.extend(hang_art());
    out
}
