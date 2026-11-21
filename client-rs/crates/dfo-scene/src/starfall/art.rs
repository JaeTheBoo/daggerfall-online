//! src/world/starfall/starArt.js: the star's pictures (its pseudo-archive's records), painted with the Hour's paint box.

use crate::sd::pixel_kit::{image, noise, palette_of, put, quantize, ramp, Img, Rgb};

pub const STAR_ARCHIVE: u32 = 38301;
pub const STAR_EARTH_RECORD: u32 = 0;
pub const STAR_RIM_RECORD: u32 = 1;
pub const STAR_GLASS_RECORD: u32 = 2;
pub const STAR_THREAD_RECORD: u32 = 3;
pub const STAR_GOLD_RECORD: u32 = 4;
pub const STAR_DARK_RECORD: u32 = 5;
pub const STAR_ART_SIZE: usize = 64;

/// STAR_RAMPS, darkest first.
pub struct StarRamps {
    pub char: [Rgb; 5],
    pub ash: [Rgb; 3],
    pub crack: [Rgb; 3],
    pub earth: [Rgb; 4],
    pub stone: [Rgb; 3],
    pub glass: [Rgb; 5],
    pub vein: [Rgb; 3],
    pub thread: [Rgb; 3],
    pub gold: [Rgb; 4],
    pub gold_glow: [Rgb; 3],
    pub dark: [Rgb; 3],
    pub dark_glow: [Rgb; 2],
}

pub const STAR_RAMPS: StarRamps = StarRamps {
    char: [[16, 13, 12], [28, 23, 20], [42, 35, 30], [58, 49, 42], [76, 65, 56]],
    ash: [[86, 82, 80], [108, 104, 100], [130, 126, 122]],
    crack: [[42, 12, 74], [96, 46, 168], [176, 128, 255]],
    earth: [[50, 39, 28], [70, 55, 38], [92, 73, 50], [116, 93, 64]],
    stone: [[78, 78, 84], [102, 102, 108], [126, 126, 132]],
    glass: [[146, 136, 188], [178, 170, 220], [206, 200, 240], [230, 226, 252], [248, 246, 255]],
    vein: [[84, 62, 168], [152, 122, 242], [222, 212, 255]],
    thread: [[6, 4, 10], [14, 10, 22], [26, 19, 38]],
    gold: [[186, 146, 68], [218, 182, 98], [240, 212, 138], [252, 238, 190]],
    gold_glow: [[156, 106, 28], [238, 188, 78], [255, 236, 170]],
    dark: [[20, 18, 28], [32, 28, 44], [46, 42, 62]],
    dark_glow: [[10, 6, 20], [22, 13, 38]],
};
const BLACK: Rgb = [0, 0, 0];

/// A record's picture: its albedo and its emission.
pub struct Art {
    pub albedo: Img,
    pub emission: Img,
    pub seed: u32,
}

/// src/world/starfall/starArt.js painted: texel by texel, then each image held to its palettes.
fn painted(
    seed: u32,
    paint: impl Fn(f64, f64) -> (Rgb, Rgb),
    albedo_ramps: &[&[Rgb]],
    emission_ramps: &[&[Rgb]],
) -> Art {
    let w = STAR_ART_SIZE;
    let (mut albedo, mut emission) = (image(w, w), image(w, w));
    for y in 0..w {
        for x in 0..w {
            let (a, e) = paint(x as f64, y as f64);
            put(&mut albedo, x as f64, y as f64, a);
            put(&mut emission, x as f64, y as f64, e);
        }
    }
    quantize(&mut albedo, &palette_of(albedo_ramps));
    let black: &[Rgb] = &[BLACK];
    let em: Vec<&[Rgb]> = std::iter::once(black).chain(emission_ramps.iter().copied()).collect();
    quantize(&mut emission, &palette_of(&em));
    Art { albedo, emission, seed }
}

fn earth_art() -> Art {
    let r = &STAR_RAMPS;
    let (n, fine, cr) = (noise(0x5a01, 8), noise(0x5a02, 24), noise(0x5a03, 6));
    painted(
        0x5a00,
        |x, y| {
            let v = 0.65 * n(x, y) + 0.35 * fine(x, y);
            let c = (cr(x, y) - 0.5).abs();
            if c < 0.035 {
                return (ramp(&r.char, 0.1, x, y), ramp(&r.crack, 1.0 - c / 0.035, x, y));
            }
            if v > 0.72 {
                return (ramp(&r.ash, (v - 0.72) / 0.28, x, y), BLACK);
            }
            (ramp(&r.char, v / 0.72, x, y), BLACK)
        },
        &[&r.char, &r.ash],
        &[&r.crack],
    )
}

fn rim_art() -> Art {
    let r = &STAR_RAMPS;
    let (n, fine, st) = (noise(0x5b01, 6), noise(0x5b02, 20), noise(0x5b03, 14));
    painted(
        0x5b00,
        |x, y| {
            let s = st(x, y);
            if s > 0.74 {
                return (ramp(&r.stone, (s - 0.74) / 0.26, x, y), BLACK);
            }
            (ramp(&r.earth, 0.6 * n(x, y) + 0.4 * fine(x, y), x, y), BLACK)
        },
        &[&r.earth, &r.stone],
        &[],
    )
}

fn glass_art(seed: u32, body: &[Rgb], vein: &[Rgb], faint: bool) -> Art {
    let (facet, fine, vn) = (noise(seed + 1, 5), noise(seed + 2, 16), noise(seed + 3, 7));
    painted(
        seed,
        |x, y| {
            let f = (facet(x, y) * 5.0).floor() / 4.0;
            let v = (vn(x, y) - 0.5).abs();
            let shade = (0.75 * f + 0.25 * fine(x, y)).min(1.0);
            if v < 0.03 {
                return (ramp(body, 1.0, x, y), ramp(vein, 1.0 - v / 0.03, x, y));
            }
            (ramp(body, shade, x, y), if faint && f > 0.74 { ramp(vein, 0.0, x, y) } else { BLACK })
        },
        &[body],
        &[vein],
    )
}

fn thread_art() -> Art {
    let r = &STAR_RAMPS;
    painted(
        0x5d00,
        |x, y| (ramp(&r.thread, (crate::makers::js::sin((x + y * 0.25) * 0.4) + 1.0) / 2.0, x, y), BLACK),
        &[&r.thread],
        &[],
    )
}

/// starArt: each of the star's records and its picture.
pub fn star_art() -> Vec<(u32, Art)> {
    let r = &STAR_RAMPS;
    vec![
        (STAR_EARTH_RECORD, earth_art()),
        (STAR_RIM_RECORD, rim_art()),
        (STAR_GLASS_RECORD, glass_art(0x5c00, &r.glass, &r.vein, true)),
        (STAR_THREAD_RECORD, thread_art()),
        (STAR_GOLD_RECORD, glass_art(0x5e00, &r.gold, &r.gold_glow, true)),
        (STAR_DARK_RECORD, glass_art(0x5f00, &r.dark, &r.dark_glow, false)),
    ]
}
