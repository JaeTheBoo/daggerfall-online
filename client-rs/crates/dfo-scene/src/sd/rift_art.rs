//! src/world/superDungeon/sdRiftArt.js: what the Rift and the Return wear: one 128-texel atlas (the twelve numeral faces, rubbed and dark
//! brass, the plinth, the claws, the iris's leaves, the Return's pale stone, silver and dial, the hand-plate), painted
//! lit, cold, red (refused) and with the hand-plate alight.

use super::look::{SD_LIGHT, SD_RAMP};
use super::pixel_kit::{
    bevel, clamp8, image, noise_field, palette_of, put, quantize, ramp, rivet, rng, scale, step, texel_at, Img, Rgb,
};
use super::sky_art::{glyph, SD_HOUR_NUMERALS};
use super::steps_art::{rgb255, Art};
use crate::makers::js::{atan2, round, PI};
use crate::mesh::js_hypot;

/// SD_RIFT_RECORD.
pub struct RiftRecords {
    pub lit: u32,
    pub cold: u32,
    pub red: u32,
}
pub const SD_RIFT_RECORD: RiftRecords = RiftRecords { lit: 33, cold: 34, red: 35 };
pub const SD_RIFT_PLATE_RECORD: u32 = 36;
/// The atlas's side.
pub const SD_RIFT_ATLAS_SIZE: i64 = 128;

/// SD_RIFT_ATLAS: a cell by name ("n0".."n11", "brass", "brassDark", "plinth", "claw", "leaf", "pale", "silver",
/// "dial", "stone", "hand"): [x, y, w, h] texels, y from the first row.
pub fn rift_cell(name: &str) -> [i64; 4] {
    if let Some(i) = name.strip_prefix('n').and_then(|s| s.parse::<i64>().ok()) {
        return [(i % 4) * 32, (i / 4) * 32, 32, 32];
    }
    match name {
        "brass" => [0, 96, 16, 16],
        "brassDark" => [16, 96, 16, 16],
        "plinth" => [32, 96, 16, 16],
        "claw" => [48, 96, 16, 16],
        "leaf" => [64, 96, 32, 32],
        "pale" => [96, 96, 16, 16],
        "silver" => [112, 96, 16, 16],
        "dial" => [96, 112, 16, 16],
        "stone" => [0, 112, 32, 16],
        "hand" => [112, 112, 16, 16],
        _ => panic!("no rift cell {name}"),
    }
}

const HAND_MASK: [&str; 16] = [
    "................",
    "................",
    ".......#........",
    ".....#.#.#......",
    ".....#.#.#.#....",
    ".....#.#.#.#....",
    ".....#.#.#.#....",
    ".....#######....",
    "..##.#######....",
    "...##########...",
    "....#########...",
    ".....#######....",
    ".....#######....",
    "......#####.....",
    "................",
    "................",
];
fn in_hand(x: i64, y: i64) -> bool {
    (0..16).contains(&y) && (0..16).contains(&x) && HAND_MASK[y as usize].as_bytes()[x as usize] == b'#'
}

/// src/world/superDungeon/sdRiftArt.js fill: `f(s, t, x, y)` with x, y the cell's own texel.
fn fill(img: &mut Img, c: [i64; 4], mut f: impl FnMut(f64, f64, i64, i64) -> Rgb) {
    let [x0, y0, w, h] = c;
    for y in 0..h {
        for x in 0..w {
            let col = f((x as f64 + 0.5) / w as f64, (y as f64 + 0.5) / h as f64, x, y);
            put(img, (x0 + x) as f64, (y0 + y) as f64, col);
        }
    }
}

fn paint_lit(seed: u32) -> Art {
    let s = SD_RIFT_ATLAS_SIZE as usize;
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    let mut r = rng(seed);
    let (br, vg, pa, si, ba) = (&SD_RAMP.brass, &SD_RAMP.verdigris, &SD_RAMP.pale, &SD_RAMP.silver, &SD_RAMP.basalt);
    let gold = rgb255(SD_LIGHT.gold);
    let sz = SD_RIFT_ATLAS_SIZE as f64;
    let grain = noise_field(seed + 1, 16, sz, sz, Some(4));
    let gr = |x: i64, y: i64| grain(x as f64, y as f64);
    let rp = |rmp: &[Rgb], t: f64, x: i64, y: i64| ramp(rmp, t, x as f64, y as f64);
    for (i, numeral) in SD_HOUR_NUMERALS.iter().enumerate() {
        let c = rift_cell(&format!("n{i}"));
        fill(&mut albedo, c, |_, _, x, y| rp(br, 0.3 + 0.25 * gr(c[0] + x, c[1] + y), c[0] + x, c[1] + y));
        bevel(&mut albedo, c[0], c[1], c[2], c[3], step(br, 4.0), step(br, 0.0));
        bevel(&mut albedo, c[0] + 1, c[1] + 1, c[2] - 2, c[3] - 2, step(br, 3.0), step(br, 1.0));
        for y in 2..c[3] - 2 {
            put(&mut emission, c[0] as f64, (c[1] + y) as f64, scale(gold, 0.16));
            put(&mut emission, (c[0] + c[2] - 1) as f64, (c[1] + y) as f64, scale(gold, 0.16));
        }
        let mut cells = Vec::new();
        let mut x = 0i64;
        for ch in numeral.chars() {
            let g = glyph(ch);
            for cx in 0..g.w {
                for cy in 0..7 {
                    if (g.rows[cy] >> (g.w - 1 - cx)) & 1 == 1 {
                        cells.push((x + cx, cy as i64));
                    }
                }
            }
            x += g.w + 1;
        }
        let (w, px) = (x - 1, 2i64);
        let gx = c[0] + (c[2] - w * px).div_euclid(2);
        let gy = c[1] + 5;
        for (cx, cy) in cells {
            let (bx, by) = (gx + cx * px, gy + (6 - cy) * px);
            for dx in 0..px {
                for dy in 0..px {
                    put(
                        &mut albedo,
                        (bx + dx) as f64,
                        (by + dy) as f64,
                        step(br, if dx == 0 && dy == px - 1 { 5.0 } else { 4.0 }),
                    );
                    put(
                        &mut emission,
                        (bx + dx) as f64,
                        (by + dy) as f64,
                        scale(gold, if dx == 0 || dy == px - 1 { 0.42 } else { 0.24 }),
                    );
                }
            }
            put(&mut albedo, (bx + px) as f64, (by - 1) as f64, step(br, 0.0));
        }
    }
    let a = rift_cell("brass");
    fill(&mut albedo, a, |_, _, x, y| rp(br, 0.35 + 0.45 * gr(a[0] + x * 4, a[1] + y), a[0] + x, a[1] + y));
    for x in 0..16 {
        put(&mut albedo, (a[0] + x) as f64, a[1] as f64, step(br, 5.0));
        put(&mut emission, (a[0] + x) as f64, a[1] as f64, scale(step(br, 5.0), 0.04));
    }
    let a = rift_cell("brassDark");
    fill(&mut albedo, a, |_, _, x, y| {
        if r() < 0.06 {
            step(vg, 1.0)
        } else {
            rp(br, 0.12 + 0.3 * gr(a[0] + x, a[1] + y * 3), a[0] + x, a[1] + y)
        }
    });
    let a = rift_cell("plinth");
    fill(&mut albedo, a, |_, _, x, y| rp(br, 0.1 + 0.25 * gr(a[0] + x, a[1] + y), a[0] + x, a[1] + y));
    bevel(&mut albedo, a[0], a[1], 16, 16, step(br, 3.0), step(br, 0.0));
    for (dx, dy) in [(4, 4), (11, 11)] {
        rivet(&mut albedo, (a[0] + dx) as f64, (a[1] + dy) as f64, step(br, 3.0), step(br, 0.0), step(br, 5.0));
    }
    let a = rift_cell("claw");
    fill(&mut albedo, a, |_, _, x, y| match x % 5 {
        0 => step(br, 0.0),
        1 => step(br, 4.0),
        _ => rp(br, 0.3 + 0.3 * gr(a[0] + x, a[1] + y * 2), a[0] + x, a[1] + y),
    });
    let a = rift_cell("leaf");
    fill(&mut albedo, a, |_, _, x, y| {
        if y >= 28 && x % 3 == 0 {
            step(br, 4.0)
        } else {
            rp(br, 0.15 + 0.28 * gr(a[0] + x, a[1] + y), a[0] + x, a[1] + y)
        }
    });
    for x in 0..32 {
        put(&mut albedo, (a[0] + x) as f64, (a[1] + 27) as f64, step(br, 0.0));
    }
    rivet(&mut albedo, (a[0] + 16) as f64, (a[1] + 24) as f64, step(br, 3.0), step(br, 0.0), step(br, 5.0));
    let a = rift_cell("pale");
    fill(&mut albedo, a, |_, _, x, y| {
        if y % 8 == 0 || (x + (y >> 3) * 8) % 16 == 0 {
            step(pa, 0.0)
        } else {
            rp(pa, 0.35 + 0.4 * gr(a[0] + x, a[1] + y), a[0] + x, a[1] + y)
        }
    });
    let a = rift_cell("silver");
    fill(&mut albedo, a, |_, _, x, y| match y {
        0 => step(si, 4.0),
        15 => step(si, 0.0),
        _ => rp(si, 0.3 + 0.35 * gr(a[0] + x * 3, a[1] + y), a[0] + x, a[1] + y),
    });
    fill(&mut albedo, rift_cell("dial"), |s, t, _, _| {
        let (u, v) = (s * 2.0 - 1.0, t * 2.0 - 1.0);
        let rr = js_hypot(&[u, v]);
        let h = ((atan2(u, v) / (PI * 2.0)) * 12.0 + 12.0) % 1.0;
        if rr > 0.85 {
            step(si, 1.0)
        } else if rr > 0.6 && !(0.12..=0.88).contains(&h) {
            step(si, 0.0)
        } else {
            step(si, 4.0)
        }
    });
    let a = rift_cell("hand");
    fill(&mut albedo, a, |_, _, x, y| {
        if in_hand(x, y) {
            if !in_hand(x - 1, y) || !in_hand(x, y - 1) {
                step(si, 2.0)
            } else {
                step(si, 1.0)
            }
        } else {
            rp(si, 0.55 + 0.25 * gr(a[0] + x, a[1] + y), a[0] + x, a[1] + y)
        }
    });
    bevel(&mut albedo, a[0], a[1], 16, 16, step(si, 4.0), step(si, 0.0));
    let a = rift_cell("stone");
    fill(&mut albedo, a, |_, _, x, y| rp(ba, 0.3 + 0.4 * gr(a[0] + x, a[1] + y), a[0] + x, a[1] + y));
    quantize(&mut albedo, &palette_of(&[br, vg, pa, si, ba]));
    Art { albedo, emission }
}

/// sdRiftArt: the records lit, cold, red, and the lit with the hand-plate alight.
pub fn sd_rift_art() -> Vec<(u32, Art)> {
    let lit = paint_lit(0x5d60);
    let s = SD_RIFT_ATLAS_SIZE;
    let su = s as usize;
    let mut cold = Art { albedo: image(su, su), emission: image(su, su) };
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            let c = texel_at(&lit.albedo, xf, yf);
            let l = (c[0] as f64 + c[1] as f64 + c[2] as f64) / 3.0;
            let a = scale(c, 0.62);
            let b = l * 0.55;
            let mixed: Rgb = std::array::from_fn(|k| clamp8(a[k] as f64 + (b - a[k] as f64) * 0.35));
            put(&mut cold.albedo, xf, yf, mixed);
            put(&mut cold.emission, xf, yf, [0, 0, 0]);
        }
    }
    let mut red_rec = Art { albedo: image(su, su), emission: image(su, su) };
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            put(&mut red_rec.albedo, xf, yf, texel_at(&cold.albedo, xf, yf));
            put(&mut red_rec.emission, xf, yf, [0, 0, 0]);
        }
    }
    let red = rgb255(SD_LIGHT.red);
    let mut r = rng(0x5d61);
    let names: Vec<String> = (0..12).map(|i| format!("n{i}")).chain(["leaf".to_string()]).collect();
    for name in &names {
        let c = rift_cell(name);
        let mut y = c[1] as f64 + c[3] as f64 * (0.3 + 0.4 * r());
        for x in c[0]..c[0] + c[2] {
            y += (r() - 0.5) * 2.2;
            let yy = round(y).min((c[1] + c[3] - 2) as f64).max((c[1] + 1) as f64);
            put(&mut red_rec.albedo, x as f64, yy, scale(red, 0.5));
            put(&mut red_rec.emission, x as f64, yy, scale(red, 0.45));
            put(&mut red_rec.albedo, x as f64, yy + 1.0, [20, 8, 6]);
        }
    }
    let mut plate = Art { albedo: image(su, su), emission: image(su, su) };
    let h = rift_cell("hand");
    let moon = rgb255(SD_LIGHT.moon);
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            put(&mut plate.albedo, xf, yf, texel_at(&lit.albedo, xf, yf));
            put(&mut plate.emission, xf, yf, texel_at(&lit.emission, xf, yf));
        }
    }
    let si = &SD_RAMP.silver;
    for y in 0..16 {
        for x in 0..16 {
            let rim = x == 0 || y == 0 || x == 15 || y == 15;
            let (px, py) = ((h[0] + x) as f64, (h[1] + y) as f64);
            if in_hand(x, y) {
                put(&mut plate.albedo, px, py, step(si, 4.0));
                put(&mut plate.emission, px, py, scale(moon, 0.9));
            } else if rim {
                put(&mut plate.emission, px, py, scale(moon, 0.3));
            }
        }
    }
    vec![
        (SD_RIFT_RECORD.lit, lit),
        (SD_RIFT_RECORD.cold, cold),
        (SD_RIFT_RECORD.red, red_rec),
        (SD_RIFT_PLATE_RECORD, plate),
    ]
}
