//! The grass field's sprite sheets: the pixel style's tuft sheet (`src/render/grassPixelArt.js`) and the meadow's
//! atlas of the owner's sprites (`src/render/grassMeadow.js`), each with its coverage-kept mip chain, and the
//! meadow's cards, picks and measures the pass and the field's culling read.

use crate::meadow_art::{MeadowSprite, MEADOW_ALPHABET, MEADOW_SPRITES};

/// One level of a sheet: RGBA, row 0 the sheet's bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetLevel {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// `Math.round`: the nearest integer, a half toward +infinity.
pub(crate) fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

pub(crate) fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

// ── The pixel style's tufts (src/render/grassPixelArt.js) ─────────────────────────────────────────────────────────────────

pub const PX_VARIANTS: usize = 8;
pub const PX_TUFT_W: usize = 8;
pub const PX_TUFT_H: usize = 16;
pub const PX_TONES: u32 = 4;
pub const PX_RAMP_STEPS: f32 = 8.0;
pub const PX_TINT_BANDS: f32 = 4.0;
pub const PX_SEED: u32 = 0x9e37_79b1;
/// A tuft stands for this many of the smooth style's blades.
pub const PX_BLADES_PER_TUFT: usize = 2;

pub fn tuft_margin_for(w: usize) -> usize {
    (js_round(w as f64 * 3.0 / 16.0) as usize).max(1)
}
pub fn highlight_min_for(h: usize) -> usize {
    js_round(h as f64 * 20.0 / 32.0) as usize
}

/// mulberry32: the sheet's seeded die.
pub fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

/// A tone's byte in the sheet's red channel: 64 a step, the highlight 255.
pub fn tone_byte(tone: u32) -> u8 {
    if tone >= PX_TONES {
        255
    } else {
        (tone * 64) as u8
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TuftBlade {
    pub x0: i32,
    pub height: i32,
    pub lean: f64,
    pub wide: bool,
    pub head: bool,
    pub ordinal: f64,
}

/// layTuft: three to five blades, drawn off `rnd` in the JS's order.
pub fn lay_tuft(rnd: &mut impl FnMut() -> f64, w: usize, h: usize) -> Vec<TuftBlade> {
    let n = 3 + (rnd() * 3.0).floor() as usize;
    let margin = tuft_margin_for(w) as i32;
    let (wi, hf) = (w as i32, h as f64);
    (0..n)
        .map(|b| {
            let x0 = margin + (rnd() * (wi - 2 * margin) as f64).floor() as i32;
            let height = (hf * (0.45 + rnd() * 0.55)).floor() as i32;
            let mut lean = (rnd() * 2.0 - 1.0) * (2.0 + rnd() * 4.0) * (w as f64 / 16.0);
            lean = ((1 - x0) as f64).max(((wi - 2 - x0) as f64).min(lean));
            let wide = rnd() < 0.5;
            let head = height as f64 >= hf * 0.8 && rnd() < 0.4;
            if head {
                lean = ((wi - 3 - x0) as f64).min(lean);
            }
            TuftBlade { x0, height, lean, wide, head, ordinal: if n > 1 { b as f64 / (n - 1) as f64 } else { 0.0 } }
        })
        .collect()
}

fn tone_at(f: f64, is_tip: bool, height: i32, highlight_min: i32) -> u32 {
    if is_tip && height >= highlight_min {
        return 4;
    }
    if f < 0.35 {
        1
    } else if f < 0.75 {
        2
    } else {
        3
    }
}

/// paintTuft: the blades into a sheet at column `ox`; R the tone byte, G the height up the blade, B its ordinal.
pub fn paint_tuft(out: &mut [u8], stride: usize, ox: usize, blades: &[TuftBlade], w: usize, h: usize) {
    let hm = highlight_min_for(h) as i32;
    let mut put = |x: i32, y: i32, tone: u32, f: f64, ordinal: f64| {
        if x < 0 || x >= w as i32 || y < 0 || y >= h as i32 {
            return;
        }
        let i = (y as usize * stride + ox + x as usize) * 4;
        out[i] = tone_byte(tone);
        out[i + 1] = js_round(f * 255.0) as u8;
        out[i + 2] = js_round(ordinal * 255.0) as u8;
        out[i + 3] = 255;
    };
    for bl in blades {
        let top = bl.height - 1;
        if bl.head {
            let xt = bl.x0 + js_round(bl.lean) as i32;
            for (dx, dy) in [(0, -1), (1, -1), (0, 0), (1, 0)] {
                put(xt + dx, top + dy, 2, 1.0, bl.ordinal);
            }
        }
        for r in 0..=top {
            let f = if top > 0 { r as f64 / top as f64 } else { 1.0 };
            let x = bl.x0 + js_round(bl.lean * f * f) as i32;
            let highlight = bl.height >= hm && r >= top - 1;
            let tone = if highlight { 4 } else { tone_at(f, r == top, bl.height, hm) };
            put(x, r, tone, f, bl.ordinal);
            if bl.wide && f < 0.2 {
                put(x + if bl.lean >= 0.0 { -1 } else { 1 }, r, 1, f, bl.ordinal);
            }
        }
    }
}

/// buildTuftSheet: `variants` tufts of `w` x `h` side by side, each off its own seed.
pub fn build_tuft_sheet(variants: usize, w: usize, h: usize, seed: u32) -> SheetLevel {
    let width = variants * w;
    let mut data = vec![0u8; width * h * 4];
    for v in 0..variants {
        let mut rnd = mulberry32(seed ^ ((v as u32 + 1).wrapping_mul(0x85eb_ca6b)));
        let blades = lay_tuft(&mut rnd, w, h);
        paint_tuft(&mut data, width, v * w, &blades, w, h);
    }
    SheetLevel { width, height: h, data }
}

struct Block {
    x: usize,
    y: usize,
    count: u32,
    g: i32,
    o: usize,
}

fn coverage_of(l: &SheetLevel) -> f64 {
    l.data.chunks_exact(4).filter(|p| p[3] != 0).count() as f64 / (l.width * l.height) as f64
}

/// downsampleCoverage: a level down, each texel its 2x2's tallest blade texel, the sheet's coverage kept.
fn downsample_coverage(l: &SheetLevel, target: f64, variants: usize) -> SheetLevel {
    let (w2, h2) = ((l.width >> 1).max(1), (l.height >> 1).max(1));
    let mut out = vec![0u8; w2 * h2 * 4];
    let mut blocks = Vec::with_capacity(w2 * h2);
    for y in 0..h2 {
        for x in 0..w2 {
            let (mut count, mut bi, mut bg, mut bt) = (0, None, -1i32, 9i32);
            for dy in 0..2 {
                for dx in 0..2 {
                    let sx = (l.width - 1).min(x * 2 + dx);
                    let sy = (l.height - 1).min(y * 2 + dy);
                    let i = (sy * l.width + sx) * 4;
                    if l.data[i + 3] == 0 {
                        continue;
                    }
                    count += 1;
                    let (g, t) = (l.data[i + 1] as i32, l.data[i] as i32);
                    if g > bg || (g == bg && t < bt) {
                        (bg, bt, bi) = (g, t, Some(i));
                    }
                }
            }
            let o = (y * w2 + x) * 4;
            if let Some(i) = bi {
                out[o..o + 3].copy_from_slice(&l.data[i..i + 3]);
            }
            blocks.push(Block { x, y, count, g: bg, o });
        }
    }
    let tuft_at = w2 as f64 / variants as f64;
    let mut covered: Vec<&Block> = blocks.iter().filter(|b| b.count > 0).collect();
    covered.sort_by(|a, b| b.count.cmp(&a.count).then(b.g.cmp(&a.g)).then(b.y.cmp(&a.y)).then(a.x.cmp(&b.x)));
    let keep = covered.len().min((js_round(target * (w2 * h2) as f64) as usize).max(1));
    for b in &covered[..keep] {
        out[b.o + 3] = 255;
    }
    for v in 0..variants {
        let (x0, x1) = ((v as f64 * tuft_at).floor() as usize, ((v + 1) as f64 * tuft_at).floor() as usize);
        let mine: Vec<&&Block> = covered.iter().filter(|b| b.x >= x0 && b.x < x1).collect();
        if !mine.is_empty() && !mine.iter().any(|b| out[b.o + 3] != 0) {
            out[mine[0].o + 3] = 255;
        }
    }
    SheetLevel { width: w2, height: h2, data: out }
}

/// buildTuftMips: the sheet and its chain down to 1x1, every level at the sheet's own coverage.
pub fn build_tuft_mips(sheet: SheetLevel, variants: usize) -> Vec<SheetLevel> {
    let target = coverage_of(&sheet);
    let mut levels = vec![sheet];
    while levels.last().is_some_and(|l| l.width > 1 || l.height > 1) {
        let next = downsample_coverage(levels.last().unwrap(), target, variants);
        levels.push(next);
    }
    levels
}

/// The shipped tuft sheet's chain.
pub fn default_tuft_mips() -> Vec<SheetLevel> {
    build_tuft_mips(build_tuft_sheet(PX_VARIANTS, PX_TUFT_W, PX_TUFT_H, PX_SEED), PX_VARIANTS)
}

/// pixelGrass: every style but the smooth one is drawn from a sheet.
pub fn pixel_grass(style: &str) -> bool {
    style != "smooth"
}

// ── The meadow (src/render/grassMeadow.js) ──────────────────────────────────────────────────────────────────────────────

pub const MEADOW_SLOTS: usize = 8;
pub const MEADOW_CELL: usize = 64;
pub const MEADOW_CARDS: usize = 3;
pub const MEADOW_CARDS_FAR: usize = 2;
pub const MEADOW_NEAR_AT: f64 = 0.25;
pub const MEADOW_NEAR_BAND: f64 = 0.05;
pub const MEADOW_BLADES_PER_TUFT: usize = 3;
pub const MEADOW_CARD_SLOTS: usize = 6;
pub const MEADOW_SLOPE_FLOOR: f64 = 0.3;
pub const MEADOW_LUSH: [f64; 2] = [0.3, 0.7];
pub const MEADOW_PATCH_SCALE: [f64; 2] = [0.8, 1.25];
pub const MEADOW_SHIFT: [f64; 2] = [0.5, 1.6];
pub const MEADOW_GREEN_EDGE: f64 = 12.0;
pub const LAB_LEAN_PER_PUSH: f64 = 0.032;
pub const LAB_GUST_MAX: f64 = 0.6 + 0.45;
pub const MEADOW_BUSH: usize = 4;
pub const MEADOW_FLOWERS: usize = 2;
pub const MEADOW_DRY: usize = 3;
pub const MEADOW_SHORT: usize = 1;
pub const MEADOW_TALL: usize = 0;
/// The shares [poor, lush] of the bush, the flowers, the dry tuft and (of the rest) the short one.
pub const MEADOW_SHARES: [[f64; 2]; 4] = [[0.008, 0.02], [0.01, 0.14], [0.24, 0.02], [0.62, 0.3]];

/// A variant's height scale, stiffness against the lean and share of the wind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeadowVariant {
    pub scale: f64,
    pub stiff: f64,
    pub sway: f64,
}

pub const MEADOW_VARIANTS: [MeadowVariant; 5] = [
    MeadowVariant { scale: 4.0 / 3.0, stiff: 1.0, sway: 1.0 },
    MeadowVariant { scale: 4.0 / 3.0, stiff: 1.0, sway: 1.0 },
    MeadowVariant { scale: 4.0 / 3.0, stiff: 1.0, sway: 1.0 },
    MeadowVariant { scale: 4.0 / 3.0, stiff: 1.0, sway: 1.0 },
    MeadowVariant { scale: 2.25, stiff: 0.3, sway: 0.6 },
];

fn sprite_rgb(s: &MeadowSprite) -> Vec<[u8; 3]> {
    s.palette.iter().map(|h| [0, 2, 4].map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0))).collect()
}

fn letter(ch: char) -> usize {
    MEADOW_ALPHABET.find(ch).unwrap_or(0)
}

/// meadowSpriteMean: a sprite's mean colour, 0..1, over its painted texels.
pub fn meadow_sprite_mean(s: &MeadowSprite) -> [f64; 3] {
    let rgb = sprite_rgb(s);
    let (mut sum, mut n) = ([0.0f64; 3], 0.0);
    for row in s.rows {
        for ch in row.chars().filter(|&c| c != '.') {
            let c = rgb[letter(ch)];
            for k in 0..3 {
                sum[k] += c[k] as f64;
            }
            n += 1.0;
        }
    }
    sum.map(|v| v / n / 255.0)
}

/// MEADOW_GREEN: the tall tuft's mean, the green the owner's art is drawn for.
pub fn meadow_green() -> [f64; 3] {
    meadow_sprite_mean(&MEADOW_SPRITES[0])
}

/// meadowArtGround: the ground the art is drawn for on a lane whose middle tone is `tone`.
pub fn meadow_art_ground(tone: [f64; 3], green: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| green[i] / tone[i])
}

/// meadowTexel: the fragment stage's colour law on the CPU, an art texel over `ground`.
pub fn meadow_texel(art: [f64; 3], ground: [f64; 3], art_ground: [f64; 3], hue: f64) -> [f64; 3] {
    let s = [0, 1, 2].map(|i| MEADOW_SHIFT[1].min(MEADOW_SHIFT[0].max(ground[i] / art_ground[i])));
    let lum = s[0] * 0.299 + s[1] * 0.587 + s[2] * 0.114;
    let k = ((art[1] - art[0].max(art[2])) * MEADOW_GREEN_EDGE).clamp(0.0, 1.0) * hue;
    [0, 1, 2].map(|i| art[i] * (lum + (s[i] - lum) * k))
}

/// meadowGrass: the meadow is every style but the smooth and the pixel ones.
pub fn meadow_grass(style: &str) -> bool {
    style != "smooth" && style != "pixel"
}

/// meadowPick: a tuft's variant, its height scale and its lushness off its width byte `r` and its tint.
pub fn meadow_pick(r: f64, tint: f64) -> (usize, f64, f64) {
    let lush = smoothstep(MEADOW_LUSH[0], MEADOW_LUSH[1], tint);
    let at = |p: [f64; 2]| p[0] * (1.0 - lush) + p[1] * lush;
    let (b, f, d) = (at(MEADOW_SHARES[0]), at(MEADOW_SHARES[1]), at(MEADOW_SHARES[2]));
    let variant = if r < b {
        MEADOW_BUSH
    } else if r < b + f {
        MEADOW_FLOWERS
    } else if r < b + f + d {
        MEADOW_DRY
    } else if (r - b - f - d) / (1.0 - b - f - d) < at(MEADOW_SHARES[3]) {
        MEADOW_SHORT
    } else {
        MEADOW_TALL
    };
    (variant, MEADOW_VARIANTS[variant].scale * at(MEADOW_PATCH_SCALE), lush)
}

/// A sprite's painted box: u across, v up from its foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteBox {
    pub u0: f64,
    pub u1: f64,
    pub v0: f64,
    pub v1: f64,
}

/// meadowSpriteBox: the box of a sprite's painted texels (a sprite of air a card of no area).
pub fn meadow_sprite_box(s: &MeadowSprite) -> SpriteBox {
    let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0, usize::MAX, 0);
    let mut any = false;
    for (y, row) in s.rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '.' {
                continue;
            }
            any = true;
            (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
        }
    }
    if !any {
        return SpriteBox { u0: 0.5, u1: 0.5, v0: 0.0, v1: 0.0 };
    }
    let (w, h) = (s.width as f64, s.height as f64);
    SpriteBox { u0: x0 as f64 / w, u1: (x1 + 1) as f64 / w, v0: (h - 1.0 - y1 as f64) / h, v1: (h - y0 as f64) / h }
}

pub fn meadow_boxes() -> Vec<SpriteBox> {
    MEADOW_SPRITES.iter().map(meadow_sprite_box).collect()
}

/// cardMeasures: the tallest card's top, its widest reach and its reach in a full gust, over a blade's height.
pub fn card_measures(variants: &[MeadowVariant], boxes: &[SpriteBox]) -> (f64, f64, f64) {
    let lean_max = 0.25f64.hypot(0.25);
    let ps = MEADOW_PATCH_SCALE[1];
    let fold = |f: &dyn Fn(&MeadowVariant, &SpriteBox) -> f64| {
        variants.iter().zip(boxes).map(|(v, b)| f(v, b)).fold(f64::NEG_INFINITY, f64::max)
    };
    let top = fold(&|v, b| v.scale * ps * b.v1);
    let reach = fold(&|v, b| v.scale * ps * ((0.5 - b.u0).max(b.u1 - 0.5) + lean_max * v.stiff * b.v1 * b.v1));
    let wind = fold(&|v, b| v.scale * ps * LAB_LEAN_PER_PUSH * LAB_GUST_MAX * v.sway * b.v1 * b.v1);
    (top, reach, wind)
}

/// meadowCardCorners: `cards` cards of MEADOW_CARD_SLOTS corners (x, y, the card's turn), the first `cards` of a
/// set of `of`.
pub fn meadow_card_corners(cards: usize, of: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(cards * MEADOW_CARD_SLOTS * 3);
    for k in 0..cards {
        let t = (k as f64 / of as f64 + (k % 2) as f64) as f32;
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0), (0.0, 0.0)] {
            out.extend_from_slice(&[x, y, t]);
        }
    }
    out
}

/// meadowCardIndices: two triangles a card.
pub fn meadow_card_indices(cards: usize) -> Vec<u16> {
    (0..cards).flat_map(|k| [0, 1, 2, 3, 0, 2].map(|s| (k * MEADOW_CARD_SLOTS + s) as u16)).collect()
}

/// buildMeadowAtlas: the sprites side by side in MEADOW_CELL cells, each texel a block, row 0 the cells' bottom.
pub fn build_meadow_atlas() -> SheetLevel {
    let (width, height) = (MEADOW_SLOTS * MEADOW_CELL, MEADOW_CELL);
    let mut data = vec![0u8; width * height * 4];
    for (v, s) in MEADOW_SPRITES.iter().enumerate() {
        let k = MEADOW_CELL / s.width;
        let rgb = sprite_rgb(s);
        for y in 0..MEADOW_CELL {
            let row: Vec<char> = s.rows[s.height - 1 - y / k].chars().collect();
            for x in 0..MEADOW_CELL {
                let ch = row[x / k];
                if ch == '.' {
                    continue;
                }
                let c = rgb[letter(ch)];
                let o = (y * width + v * MEADOW_CELL + x) * 4;
                data[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
    }
    SheetLevel { width, height, data }
}

/// slotCoverage: each cell's share of painted texels.
fn slot_coverage(l: &SheetLevel, slots: usize) -> Vec<f64> {
    let cw = l.width / slots;
    if cw < 1 {
        return vec![0.0; slots];
    }
    (0..slots)
        .map(|v| {
            let n = (0..l.height)
                .flat_map(|y| (v * cw..(v + 1) * cw).map(move |x| (y, x)))
                .filter(|&(y, x)| l.data[(y * l.width + x) * 4 + 3] != 0)
                .count();
            n as f64 / (cw * l.height) as f64
        })
        .collect()
}

/// downsampleMeadow: a level down, each texel its 2x2's mean, each cell's coverage kept.
fn downsample_meadow(l: &SheetLevel, targets: &[f64], slots: usize) -> SheetLevel {
    let (w2, h2) = ((l.width >> 1).max(1), (l.height >> 1).max(1));
    let mut out = vec![0u8; w2 * h2 * 4];
    let mut blocks = Vec::with_capacity(w2 * h2);
    for y in 0..h2 {
        for x in 0..w2 {
            let (mut n, mut r, mut g, mut b) = (0u32, 0u32, 0u32, 0u32);
            for dy in 0..2 {
                for dx in 0..2 {
                    let sx = (l.width - 1).min(x * 2 + dx);
                    let sy = (l.height - 1).min(y * 2 + dy);
                    let i = (sy * l.width + sx) * 4;
                    if l.data[i + 3] == 0 {
                        continue;
                    }
                    n += 1;
                    (r, g, b) = (r + l.data[i] as u32, g + l.data[i + 1] as u32, b + l.data[i + 2] as u32);
                }
            }
            let o = (y * w2 + x) * 4;
            if n > 0 {
                let m = |v: u32| js_round(v as f64 / n as f64) as u8;
                out[o..o + 3].copy_from_slice(&[m(r), m(g), m(b)]);
            }
            blocks.push(Block { x, y, count: n, g: 0, o });
        }
    }
    let cw = w2 / slots;
    if cw < 1 {
        for bl in blocks.iter().filter(|b| b.count > 0) {
            out[bl.o + 3] = 255;
        }
        return SheetLevel { width: w2, height: h2, data: out };
    }
    for (v, target) in targets.iter().enumerate().take(slots) {
        let mut mine: Vec<&Block> =
            blocks.iter().filter(|b| b.count > 0 && b.x >= v * cw && b.x < (v + 1) * cw).collect();
        if mine.is_empty() {
            continue;
        }
        mine.sort_by(|a, c| c.count.cmp(&a.count).then(c.y.cmp(&a.y)).then(a.x.cmp(&c.x)));
        let keep = mine.len().min((js_round(target * (cw * h2) as f64) as usize).max(1));
        for b in &mine[..keep] {
            out[b.o + 3] = 255;
        }
    }
    SheetLevel { width: w2, height: h2, data: out }
}

/// buildMeadowMips: the atlas and its chain down to 1x1, each cell at its own coverage.
pub fn build_meadow_mips(atlas: SheetLevel) -> Vec<SheetLevel> {
    let targets = slot_coverage(&atlas, MEADOW_SLOTS);
    let mut levels = vec![atlas];
    while levels.last().is_some_and(|l| l.width > 1 || l.height > 1) {
        let next = downsample_meadow(levels.last().unwrap(), &targets, MEADOW_SLOTS);
        levels.push(next);
    }
    levels
}

/// A set of sprites the meadow's program wears (src/render/labGrass.js GrassArt): the meadow's own, or the jungle
/// floor's (`crate::jungle_floor_art`). At most MEADOW_SLOTS variants, in atlas order.
#[derive(Clone, Debug, PartialEq)]
pub struct GrassArt {
    pub variants: Vec<MeadowVariant>,
    pub boxes: Vec<SpriteBox>,
    /// The pick as a ladder ([variant, poor share, lush share] off the width byte in order, the last variant the
    /// rest: labGrass.js ladderPick); None is the meadow's own pick (meadow_pick).
    pub ladder: Option<Vec<(usize, f64, f64)>>,
    /// The colour the art is anchored by (meadowArtGround) and the share of the ground's hue its green texels take.
    pub green: [f64; 3],
    pub hue: f64,
    pub atlas: SheetLevel,
}

impl GrassArt {
    /// MEADOW_ART: the owner's five sprites.
    pub fn meadow() -> GrassArt {
        GrassArt {
            variants: MEADOW_VARIANTS.to_vec(),
            boxes: meadow_boxes(),
            ladder: None,
            green: meadow_green(),
            hue: 1.0,
            atlas: build_meadow_atlas(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv(b: &[u8]) -> u32 {
        b.iter().fold(0x811c9dc5u32, |h, &v| (h ^ v as u32).wrapping_mul(0x01000193))
    }

    // Pins from src/render/grassPixelArt.js and src/render/grassMeadow.js run under Node.
    #[test]
    fn the_tuft_chain_is_the_js_bytes() {
        let m = default_tuft_mips();
        let got: Vec<_> = m.iter().map(|l| (l.width, l.height, fnv(&l.data))).collect();
        assert_eq!(
            got,
            [
                (64, 16, 2921095478),
                (32, 8, 3360955835),
                (16, 4, 2036002078),
                (8, 2, 3289021437),
                (4, 1, 3919136464),
                (2, 1, 2009841930),
                (1, 1, 4220193270)
            ]
        );
        let big = build_tuft_mips(build_tuft_sheet(PX_VARIANTS, 12, 24, PX_SEED), PX_VARIANTS);
        assert_eq!((fnv(&big[0].data), fnv(&big[2].data)), (3683648305, 2830142412));
    }

    #[test]
    fn the_meadow_chain_is_the_js_bytes() {
        let m = build_meadow_mips(build_meadow_atlas());
        let got: Vec<_> = m.iter().map(|l| fnv(&l.data)).collect();
        assert_eq!(
            got,
            [
                372607946, 876464851, 1173936570, 1394440870, 3895472452, 1609243779, 1227049826, 4080688481,
                3937142467, 1040906001
            ]
        );
    }

    #[test]
    fn the_meadow_measures_are_the_js_numbers() {
        assert_eq!(meadow_green(), [0.2951651018713674, 0.4144088905920675, 0.2687743501309318]);
        let boxes = meadow_boxes();
        assert_eq!(boxes[4], SpriteBox { u0: 0.03125, u1: 0.984375, v0: 0.0, v1: 0.8125 });
        let (top, reach, wind) = card_measures(&MEADOW_VARIANTS, &boxes);
        assert_eq!(top, 2.28515625);
        assert!((reach - 1.5592363429293343).abs() < 1e-15);
        assert!((wind - 0.037430859375).abs() < 1e-15);
        assert_eq!(meadow_pick(0.3, 0.5).0, MEADOW_SHORT);
        assert_eq!(meadow_pick(0.005, 0.9), (MEADOW_BUSH, 2.8125, 1.0));
        let t = meadow_texel([0.3, 0.5, 0.2], [0.2, 0.3, 0.1], [0.25, 0.28, 0.2], 1.0);
        assert!((t[1] - 0.5357142857142857).abs() < 1e-15);
    }

    #[test]
    fn the_cards_are_the_js_lists() {
        let c = meadow_card_corners(2, 3);
        assert_eq!(&c[18..21], &[0.0, 0.0, 4.0 / 3.0]);
        assert_eq!(meadow_card_indices(2), [0, 1, 2, 3, 0, 2, 6, 7, 8, 9, 6, 8]);
    }
}
