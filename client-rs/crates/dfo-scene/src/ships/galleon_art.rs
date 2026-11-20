//! `src/world/ships/galleonArt.js`: the galleon's own pictures, painted from numbers on fixed seeds, every one 64 x 64
//! (her liveries cut into 64-row slices), and the painter's tools the fleet's other painters share (the large boat's,
//! [`super::large_boat_art`]). Her stern gallery's glass is a hole by day and lit at night: each window record has a
//! night twin [`NIGHT_RECORD_OFFSET`] past it, its glass whole and its glow its emission.

use super::galleon::GALLEON_ARCHIVE;
use crate::df_look::{look_seed, DfLook};
use crate::makers::js::{cos, round, sin, PI};
use crate::makers::paint::rng;
use crate::sd::pixel_kit::Img;

/// A colour as the painters mix it: channels as floats, rounded and clamped when a texel is put.
pub type Col = [f64; 3];

/// Every picture's size, square.
pub const GALLEON_TEX_SIZE: usize = 64;

/// src/world/ships/galleonArt.js TEX: the records, by what wears them. A livery's slices top down (`HULL_SIDE` ..): 0 her rail's.
pub mod tex {
    pub const HULL_SIDE: [u32; 4] = [0, 17, 18, 19];
    pub const HULL_BOTTOM: u32 = 1;
    pub const HULL_INNER: u32 = 2;
    pub const DECK: u32 = 3;
    pub const TRIM: u32 = 4;
    pub const CASTLE: [u32; 2] = [5, 20];
    pub const STERN_WINDOWS: [u32; 2] = [6, 21];
    pub const SPAR: u32 = 7;
    pub const IRON: u32 = 8;
    pub const CANVAS: u32 = 9;
    pub const ROPE: u32 = 10;
    pub const GILT: u32 = 11;
    pub const GRATE: u32 = 12;
    pub const LID: u32 = 13;
    pub const DOOR: u32 = 14;
    pub const BEAMS: u32 = 15;
    pub const DARK: u32 = 16;
    pub const UNDER_DECK: u32 = 22;
    /// Object.values(TEX), in the JS's key order.
    pub const ALL: [u32; 23] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22];
}

/// The heights (the boat's frame, metres over the waterline) the hull's side livery spans, keel to rail.
pub const HULL_SIDE_Y0: f64 = -4.2;
pub const HULL_SIDE_Y1: f64 = 7.4;
/// The heights the castle's and the stern's liveries span.
pub const CASTLE_Y0: f64 = 5.7;
pub const CASTLE_Y1: f64 = 12.3;

/// The palette: Daggerfall's own muted earths and the livery's oxblood, gilt and tar.
pub mod c {
    use super::Col;
    pub const TAR: Col = [30.0, 27.0, 24.0];
    pub const WEED: Col = [44.0, 54.0, 34.0];
    pub const TALLOW: Col = [184.0, 172.0, 140.0];
    pub const WALE: Col = [30.0, 25.0, 22.0];
    pub const WALE_LIT: Col = [64.0, 54.0, 44.0];
    pub const OXBLOOD: Col = [118.0, 34.0, 27.0];
    pub const OXBLOOD_LIT: Col = [146.0, 50.0, 38.0];
    pub const GILT: Col = [196.0, 152.0, 62.0];
    pub const GILT_DARK: Col = [128.0, 92.0, 36.0];
    pub const GILT_LIT: Col = [236.0, 200.0, 110.0];
    pub const OAK: Col = [104.0, 72.0, 44.0];
    pub const OAK_DARK: Col = [70.0, 47.0, 29.0];
    pub const OAK_LIT: Col = [132.0, 96.0, 60.0];
    pub const SEAM: Col = [36.0, 25.0, 17.0];
    pub const PINE: Col = [148.0, 120.0, 86.0];
    pub const PINE_GREY: Col = [128.0, 112.0, 92.0];
    pub const PINE_DARK: Col = [96.0, 76.0, 54.0];
    pub const INNER: Col = [112.0, 80.0, 52.0];
    pub const INNER_DARK: Col = [74.0, 52.0, 33.0];
    pub const BEAM: Col = [62.0, 42.0, 26.0];
    pub const SPAR: Col = [128.0, 94.0, 58.0];
    pub const SPAR_DARK: Col = [92.0, 64.0, 38.0];
    pub const HOOP: Col = [42.0, 41.0, 44.0];
    pub const HOOP_LIT: Col = [86.0, 84.0, 86.0];
    pub const IRON: Col = [44.0, 44.0, 48.0];
    pub const IRON_LIT: Col = [74.0, 74.0, 80.0];
    pub const RUST: Col = [96.0, 54.0, 32.0];
    pub const CANVAS: Col = [214.0, 205.0, 180.0];
    pub const CANVAS_SEAM: Col = [176.0, 164.0, 136.0];
    pub const CANVAS_DIRT: Col = [170.0, 158.0, 128.0];
    pub const ROPE: Col = [152.0, 122.0, 78.0];
    pub const ROPE_DARK: Col = [96.0, 74.0, 44.0];
    pub const GLASS: Col = [34.0, 48.0, 58.0];
    pub const GLASS_LIT: Col = [92.0, 124.0, 136.0];
    pub const LEAD: Col = [26.0, 26.0, 28.0];
    pub const BLACK: Col = [20.0, 18.0, 17.0];
}

const WHITE: Col = [255.0, 255.0, 255.0];

// the tools

/// A clear w x h picture.
pub fn picture(w: usize, h: usize) -> Img {
    Img { width: w, height: h, colors: vec![0; w * h * 4] }
}

fn index(img: &Img, x: i64, y: i64) -> usize {
    let (w, h) = (img.width as i64, img.height as i64);
    ((y.rem_euclid(h) * w + x.rem_euclid(w)) * 4) as usize
}

fn clamp8(v: f64) -> u8 {
    round(v).clamp(0.0, 255.0) as u8
}

/// Texel (x, y), wrapping, opaque.
pub fn put(img: &mut Img, x: i64, y: i64, rgb: Col) {
    let i = index(img, x, y);
    img.colors[i..i + 4].copy_from_slice(&[clamp8(rgb[0]), clamp8(rgb[1]), clamp8(rgb[2]), 255]);
}

/// Texel (x, y)'s colour, wrapping.
pub fn get(img: &Img, x: i64, y: i64) -> [u8; 3] {
    let i = index(img, x, y);
    [img.colors[i], img.colors[i + 1], img.colors[i + 2]]
}

pub fn mix(a: Col, b: Col, t: f64) -> Col {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

pub fn shade(c: Col, k: f64) -> Col {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// src/world/ships/galleonArt.js noise (paintNoise): tileable value noise over a w x h picture, `cx` by `cy` lattice cells across it.
pub fn paint_noise(seed: u32, w: f64, h: f64, cx: i64, cy: i64) -> impl Fn(f64, f64) -> f64 {
    let mut r = rng(seed);
    // the lattice is a Float32Array
    let lat: Vec<f32> = (0..cx * cy).map(|_| r() as f32).collect();
    let at = move |i: i64, j: i64| lat[(j.rem_euclid(cy) * cx + i.rem_euclid(cx)) as usize] as f64;
    let sm = |t: f64| t * t * (3.0 - 2.0 * t);
    move |x, y| {
        let (fx, fy) = ((x / w) * cx as f64, (y / h) * cy as f64);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (sm(fx - i), sm(fy - j));
        let (i, j) = (i as i64, j as i64);
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty
    }
}

/// planks' options (the JS's defaults in [`Planks::new`]).
pub struct Planks<'a> {
    pub y0: i64,
    pub y1: i64,
    pub ph: f64,
    pub len_min: i64,
    pub len_max: i64,
    pub seed: u32,
    pub base: &'a dyn Fn(f64, f64) -> Col,
    pub seam_col: Col,
    pub tone: f64,
    pub grain: f64,
    pub trenail: Option<Col>,
    pub vertical: bool,
}

impl<'a> Planks<'a> {
    pub fn new(img: &Img, seed: u32, base: &'a dyn Fn(f64, f64) -> Col) -> Self {
        Planks {
            y0: 0,
            y1: img.height as i64,
            ph: 8.0,
            len_min: 24,
            len_max: 48,
            seed,
            base,
            seam_col: c::SEAM,
            tone: 0.12,
            grain: 0.10,
            trenail: None,
            vertical: false,
        }
    }
}

/// Horizontal planks over rows y0..y1: each plank `ph` texels tall, its butts staggered at random along the row
/// (wrapping), its own tone, a grain along it, its seam a dark row under it and its butt a dark column; `trenail` a
/// nail-dot texel near each butt.
pub fn planks(img: &mut Img, o: Planks) {
    let w = if o.vertical { img.height } else { img.width } as i64;
    let mut r = rng(o.seed);
    let g = paint_noise(o.seed + 11, w as f64, 64.0, 4, 16);
    let (y0, y1) = (o.y0, o.y1);
    let rows = round((y1 - y0) as f64 / o.ph).max(1.0) as i64;
    for row in 0..rows {
        let ya = y0 + round((row * (y1 - y0)) as f64 / rows as f64) as i64;
        let yb = y0 + round(((row + 1) * (y1 - y0)) as f64 / rows as f64) as i64;
        // this row's butts, wrapping round the tile
        let mut butts = Vec::new();
        let mut x = (r() * o.len_max as f64).floor() as i64;
        let start = x;
        while x < start + w {
            butts.push(x % w);
            x += o.len_min + (r() * (o.len_max - o.len_min + 1) as f64).floor() as i64;
        }
        let tones: Vec<f64> = butts.iter().map(|_| 1.0 + (r() * 2.0 - 1.0) * o.tone).collect();
        for yy in ya..yb {
            for xx in 0..w {
                let since = |b: i64| (xx - b).rem_euclid(w);
                let mut k = 0;
                for b in 0..butts.len() {
                    if since(butts[b]) < since(butts[k]) {
                        k = b;
                    }
                }
                let col = if yy == yb - 1 || butts.contains(&xx) {
                    o.seam_col
                } else {
                    let gr = g(xx as f64, ((yy - ya) * 4 + row * 7) as f64);
                    let mut col =
                        shade((o.base)(xx as f64, yy as f64), tones[k] * (1.0 - o.grain + 2.0 * o.grain * gr));
                    if yy == ya {
                        col = mix(col, WHITE, 0.06); // the plank's upper edge catches the light
                    }
                    match o.trenail {
                        Some(t) if since(butts[k]) == 2 && yy == ya + (yb - ya) / 2 => t,
                        _ => col,
                    }
                };
                if o.vertical {
                    put(img, yy, xx, col);
                } else {
                    put(img, xx, yy, col);
                }
            }
        }
    }
}

/// src/world/ships/galleonArt.js sliceOf (liverySlice): a livery's slice `k` (top down), its rows k*64 .. k*64+63.
pub fn livery_slice(img: &Img, k: usize) -> Img {
    let s = GALLEON_TEX_SIZE;
    let mut out = picture(s, s);
    out.colors.copy_from_slice(&img.colors[k * s * s * 4..(k + 1) * s * s * 4]);
    out
}

/// src/world/ships/galleonArt.js band (paintBand): a row band filled with one colour, a little noise on it.
pub fn paint_band(img: &mut Img, y0: i64, y1: i64, col: Col, seed: u32, amp: f64) {
    let n = paint_noise(seed, img.width as f64, img.height as f64, 8, 8);
    for y in y0..y1 {
        for x in 0..img.width as i64 {
            put(img, x, y, shade(col, 1.0 - amp + 2.0 * amp * n(x as f64, y as f64)));
        }
    }
}

fn row_of(y: f64, y0: f64, y1: f64, h: usize) -> i64 {
    round(((y1 - y) / (y1 - y0)) * h as f64) as i64
}

// the pictures

/// The hull's side livery: 64 x 256, its rows her height from HULL_SIDE_Y1 (row 0) down to HULL_SIDE_Y0.
pub fn hull_side_livery() -> Img {
    let (w, h) = (64usize, 64 * tex::HULL_SIDE.len());
    let mut img = picture(w, h);
    let row = |y: f64| row_of(y, HULL_SIDE_Y0, HULL_SIDE_Y1, h);
    let n = paint_noise(0x5a1, w as f64, h as f64, 8, 32);
    let w = w as i64;
    // the bottom: tarred planks, weed greening them toward the waterline
    let wl = row(0.0) as f64;
    let bottom = |x: f64, y: f64| mix(c::TAR, c::WEED, (1.0 - (y - wl) / 40.0).max(0.0) * 0.8 * n(x, y));
    let mut o = Planks::new(&img, 0x5a2, &bottom);
    (o.y0, o.ph, o.tone, o.seam_col) = (row(-0.05), 7.0, 0.08, [18.0, 16.0, 14.0]);
    planks(&mut img, o);
    // the tallow waterline
    paint_band(&mut img, row(0.25), row(-0.05), c::TALLOW, 0x5a3, 0.05);
    // the lower hull: oak planks, tarred dark
    let lower = |_: f64, _: f64| mix(c::OAK_DARK, c::TAR, 0.35);
    let mut o = Planks::new(&img, 0x5a4, &lower);
    (o.y0, o.y1, o.ph, o.tone, o.trenail) = (row(0.95), row(0.25), 7.0, 0.1, Some(c::SEAM));
    planks(&mut img, o);
    // the main wale: two thick planks, lit along the top
    let (wy0, wy1) = (row(1.32), row(0.95));
    paint_band(&mut img, wy0, wy1, c::WALE, 0x5a5, 0.05);
    for x in 0..w {
        put(&mut img, x, wy0, c::WALE_LIT);
        put(&mut img, x, wy0 + 1, mix(c::WALE, c::WALE_LIT, 0.5));
        put(&mut img, x, wy1 - 1, [16.0, 14.0, 12.0]);
    }
    // the gunport strake: oxblood planks, a gilt pin-stripe above and below
    let (sy0, sy1) = (row(3.12), row(1.32));
    let strake = |x: f64, y: f64| mix(c::OXBLOOD, c::OXBLOOD_LIT, 0.3 * n(x, y));
    let mut o = Planks::new(&img, 0x5a6, &strake);
    (o.y0, o.y1, o.ph, o.tone) = (sy0 + 2, sy1 - 2, 7.0, 0.07);
    (o.seam_col, o.trenail) = ([70.0, 20.0, 16.0], Some([80.0, 24.0, 18.0]));
    planks(&mut img, o);
    for x in 0..w {
        put(&mut img, x, sy0, c::GILT_DARK);
        put(&mut img, x, sy0 + 1, c::GILT);
        put(&mut img, x, sy1 - 2, c::GILT);
        put(&mut img, x, sy1 - 1, c::GILT_DARK);
    }
    // the upper wale
    let (uy0, uy1) = (row(3.45), sy0);
    paint_band(&mut img, uy0, uy1, c::WALE, 0x5a7, 0.05);
    for x in 0..w {
        put(&mut img, x, uy0, c::WALE_LIT);
    }
    // the topsides: oiled oak, a painted line through them
    let (ty0, ty1) = (row(6.85), uy0);
    let tops = |x: f64, y: f64| mix(c::OAK, c::OAK_LIT, 0.4 * n(x, y));
    let mut o = Planks::new(&img, 0x5a8, &tops);
    (o.y0, o.y1, o.ph, o.tone, o.trenail) = (ty0, ty1, 7.0, 0.12, Some(c::OAK_DARK));
    planks(&mut img, o);
    let ly = row(5.2);
    for x in 0..w {
        put(&mut img, x, ly, c::OXBLOOD);
        put(&mut img, x, ly + 1, c::OXBLOOD);
        put(&mut img, x, ly - 1, c::GILT);
    }
    // the cap rail, a gilt bead under it
    paint_band(&mut img, 0, ty0, mix(c::OAK_DARK, c::WALE, 0.4), 0x5a9, 0.05);
    for x in 0..w {
        put(&mut img, x, ty0 - 1, c::GILT_DARK);
        put(&mut img, x, ty0, c::GILT);
        put(&mut img, x, 0, c::WALE_LIT);
    }
    img
}

/// Below the waterline, seen from beneath: tarred planks, weed and the odd barnacle.
pub fn hull_bottom_art() -> Img {
    let mut img = picture(64, 64);
    let n = paint_noise(0xb07, 64.0, 64.0, 8, 8);
    let base = |x: f64, y: f64| mix(c::TAR, c::WEED, 0.6 * n(x, y));
    let mut o = Planks::new(&img, 0xb01, &base);
    (o.tone, o.seam_col) = (0.08, [16.0, 14.0, 12.0]);
    planks(&mut img, o);
    let mut r = rng(0xb02);
    for _ in 0..40 {
        let (x, y) = ((r() * 64.0).floor() as i64, (r() * 64.0).floor() as i64);
        put(&mut img, x, y, [120.0, 118.0, 104.0]);
        put(&mut img, x + 1, y, [92.0, 90.0, 80.0]);
    }
    img
}

/// The hold's ceiling planks over her frames: warm oak, a darker rib every metre.
pub fn hull_inner_art() -> Img {
    let mut img = picture(64, 64);
    let n = paint_noise(0x1a1, 64.0, 64.0, 8, 8);
    let base = |x: f64, y: f64| mix(c::INNER, c::OAK_LIT, 0.3 * n(x, y));
    let mut o = Planks::new(&img, 0x1a2, &base);
    (o.tone, o.trenail) = (0.1, Some(c::INNER_DARK));
    planks(&mut img, o);
    for x0 in [0, 32] {
        for y in 0..64 {
            put(&mut img, x0, y, c::INNER_DARK);
            put(&mut img, x0 + 1, y, mix(c::INNER_DARK, c::INNER, 0.4));
            put(&mut img, x0 + 2, y, mix(c::INNER_DARK, c::INNER, 0.7));
        }
    }
    img
}

/// The deck: grey-weathered pine, caulked seams, the butts staggered and pinned.
pub fn deck_art() -> Img {
    let mut img = picture(64, 64);
    let n = paint_noise(0xdec, 64.0, 64.0, 8, 8);
    let base = |x: f64, y: f64| mix(c::PINE, c::PINE_GREY, 0.6 * n(x, y));
    let mut o = Planks::new(&img, 0xde1, &base);
    (o.len_min, o.len_max, o.tone, o.grain) = (28, 60, 0.1, 0.12);
    (o.seam_col, o.trenail) = ([44.0, 34.0, 26.0], Some(c::PINE_DARK));
    planks(&mut img, o);
    img
}

/// Rails, coamings, stairs and frames: dark polished oak.
pub fn trim_art() -> Img {
    let mut img = picture(64, 64);
    let n = paint_noise(0x7a1, 64.0, 64.0, 4, 16);
    let base = |x: f64, y: f64| mix(c::OAK_DARK, c::OAK, 0.5 * n(x, y));
    let mut o = Planks::new(&img, 0x7a2, &base);
    (o.ph, o.len_min, o.len_max, o.tone, o.grain, o.seam_col) = (16.0, 64, 64, 0.06, 0.14, [40.0, 27.0, 18.0]);
    planks(&mut img, o);
    img
}

/// The stern castle's side livery: 64 x 128 over the castle's height - a black wale at the deck, oxblood panels framed
/// in gilt, a gilt molding under the roof, and over it the rail's balusters.
pub fn castle_livery() -> Img {
    let (w, h) = (64usize, 64 * tex::CASTLE.len());
    let mut img = picture(w, h);
    let row = |y: f64| row_of(y, CASTLE_Y0, CASTLE_Y1, h);
    let n = paint_noise(0xca1, w as f64, h as f64, 8, 16);
    let (w, h) = (w as i64, h as i64);
    let (deck, roof) = (row(6.2), row(11.02));
    // under the main deck (never seen - the deck covers it): wale black
    paint_band(&mut img, deck, h, c::WALE, 0xca2, 0.05);
    // the panels: two to a tile
    let base = |x: f64, y: f64| mix(c::OXBLOOD, c::OXBLOOD_LIT, 0.35 * n(x, y));
    let mut o = Planks::new(&img, 0xca3, &base);
    (o.y0, o.y1, o.ph, o.tone, o.seam_col) = (roof + 6, deck - 4, 8.0, 0.05, [82.0, 24.0, 19.0]);
    planks(&mut img, o);
    for px in [0, 32] {
        let (x0, x1, y0, y1) = (px + 3, px + 28, roof + 10, deck - 9);
        for x in x0..=x1 {
            put(&mut img, x, y0, c::GILT);
            put(&mut img, x, y1, c::GILT_DARK);
        }
        for y in y0..=y1 {
            put(&mut img, x0, y, c::GILT);
            put(&mut img, x1, y, c::GILT_DARK);
        }
        for x in x0 + 2..=x1 - 2 {
            put(&mut img, x, y0 + 2, c::GILT_DARK);
            put(&mut img, x, y1 - 2, c::GILT);
        }
        for y in y0 + 2..=y1 - 2 {
            put(&mut img, x0 + 2, y, c::GILT_DARK);
            put(&mut img, x1 - 2, y, c::GILT);
        }
        // a carved rosette in each panel's middle
        let (cx, cy) = ((x0 + x1) >> 1, (y0 + y1) >> 1);
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            put(&mut img, cx + dx, cy + dy, if dx != 0 || dy != 0 { c::GILT } else { c::GILT_LIT });
        }
        for (dx, dy) in [(2, 2), (-2, 2), (2, -2), (-2, -2)] {
            put(&mut img, cx + dx, cy + dy, c::GILT_DARK);
        }
    }
    // the deck's wale and the molding under the roof
    for y in deck - 4..deck {
        for x in 0..w {
            put(&mut img, x, y, if y == deck - 4 { c::WALE_LIT } else { c::WALE });
        }
    }
    for y in roof..roof + 6 {
        for x in 0..w {
            let col = if y == roof || y == roof + 5 {
                c::GILT_DARK
            } else {
                mix(c::GILT, c::GILT_LIT, if (x + y) % 4 == 0 { 0.6 } else { 0.0 })
            };
            put(&mut img, x, y, col);
        }
    }
    // the rail: a cap, a foot, and turned balusters between on the dark
    paint_band(&mut img, 0, roof, c::WALE, 0xca4, 0.04);
    for x in 0..w {
        put(&mut img, x, 0, c::WALE_LIT);
        put(&mut img, x, 1, c::OAK_DARK);
        put(&mut img, x, 2, c::OAK_DARK);
        put(&mut img, x, roof - 1, c::OAK_DARK);
        put(&mut img, x, roof - 2, c::OAK_DARK);
    }
    let mut bx = 2;
    while bx < w {
        for y in 3..roof - 2 {
            let t = (y - 3) as f64 / (roof - 5).max(1) as f64;
            // a turned baluster: thin at its ends, swelling low
            let half: f64 = if !(0.2..=0.8).contains(&t) {
                1.0
            } else if t < 0.5 {
                2.0
            } else {
                1.5
            };
            for dx in -(half.floor() as i64)..=half.ceil() as i64 - 1 {
                put(&mut img, bx + 2 + dx, y, if dx < 0 { c::OAK_LIT } else { c::OAK });
            }
        }
        bx += 8;
    }
    img
}

/// The stern's livery: the castle's, with a gallery of leaded windows where its panels stand - a gilt frame each, the
/// glass dark by day.
pub fn stern_windows_livery() -> Img {
    let mut img = castle_livery();
    let h = img.height;
    let row = |y: f64| row_of(y, CASTLE_Y0, CASTLE_Y1, h);
    let (top, bot) = (row(10.2), row(8.4));
    for px in [0, 32] {
        let (x0, x1) = (px + 6, px + 25);
        for y in top..=bot {
            for x in x0..=x1 {
                let frame = x == x0 || x == x1 || y == top || y == bot;
                let lead = !frame && ((x - x0) % 5 == 0 || (y - top) % 6 == 0);
                let glint = !frame && !lead && (x - x0) % 5 == 1 && (y - top) % 6 == 1;
                let col = if frame {
                    c::GILT
                } else if lead {
                    c::LEAD
                } else if glint {
                    c::GLASS_LIT
                } else {
                    c::GLASS
                };
                put(&mut img, x, y, col);
            }
        }
        // an arched head over each window
        for x in x0..=x1 {
            let t = (x - x0) as f64 / (x1 - x0) as f64 * 2.0 - 1.0;
            let yy = top - 1 - round(3.0 * (1.0 - t * t).max(0.0).sqrt()) as i64;
            put(&mut img, x, yy, c::GILT_LIT);
        }
    }
    img
}

/// The emission the stern gallery's glass gives off: its panes alone, warm, on black.
pub fn stern_windows_glow_livery() -> Img {
    let img = stern_windows_livery();
    let mut out = picture(img.width, img.height);
    for y in 0..img.height as i64 {
        for x in 0..img.width as i64 {
            let p = get(&img, x, y);
            let is = |c: Col| p[0] as f64 == c[0] && p[1] as f64 == c[1];
            put(&mut out, x, y, if is(c::GLASS) || is(c::GLASS_LIT) { [255.0, 186.0, 96.0] } else { [0.0; 3] });
        }
    }
    out
}

/// Masts, yards and the bowsprit: grain running up the spar, an iron hoop on each tile.
pub fn spar_art() -> Img {
    let s = GALLEON_TEX_SIZE as i64;
    let mut img = picture(64, 64);
    let n = paint_noise(0x5b1, 64.0, 64.0, 32, 4);
    for y in 0..s {
        for x in 0..s {
            put(&mut img, x, y, mix(c::SPAR_DARK, c::SPAR, 0.35 + 0.65 * n(x as f64, y as f64)));
        }
    }
    for y in 12..15 {
        for x in 0..s {
            put(&mut img, x, y, if y == 12 { c::HOOP_LIT } else { c::HOOP });
        }
    }
    img
}

/// Gun iron: blackened, speckled, a little rust.
pub fn iron_art() -> Img {
    let mut img = picture(64, 64);
    let n = paint_noise(0x1e1, 64.0, 64.0, 16, 16);
    let mut r = rng(0x1e2);
    for y in 0..64 {
        for x in 0..64 {
            let mut col = mix(c::IRON, c::IRON_LIT, 0.5 * n(x as f64, y as f64));
            if r() < 0.04 {
                col = c::RUST;
            }
            put(&mut img, x, y, col);
        }
    }
    img
}

/// A sail's canvas, the whole sail on one picture: its cloths in vertical seams, a reef band with its points, a tabling
/// round the edge, and weather darkening it toward the foot.
pub fn canvas_art() -> Img {
    let s = GALLEON_TEX_SIZE as i64;
    let mut img = picture(64, 64);
    let n = paint_noise(0xca9, 64.0, 64.0, 8, 8);
    for y in 0..s {
        for x in 0..s {
            let mut col = mix(c::CANVAS, c::CANVAS_DIRT, 0.25 * n(x as f64, y as f64) + 0.25 * (y as f64 / s as f64));
            if x % 8 == 0 || x < 1 || x > s - 2 || y < 1 || y > s - 2 {
                col = c::CANVAS_SEAM;
            }
            put(&mut img, x, y, col);
        }
    }
    for x in 1..s - 1 {
        put(&mut img, x, 15, c::CANVAS_SEAM); // the reef band
    }
    let mut x = 3;
    while x < s - 2 {
        put(&mut img, x, 16, c::ROPE_DARK);
        put(&mut img, x, 17, c::ROPE);
        x += 4;
    }
    img
}

/// Rope: a laid hemp line, its strands twisting along it.
pub fn rope_art() -> Img {
    let mut img = picture(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let t = ((x as f64 / 2.0 + y as f64) % 16.0) / 16.0;
            put(
                &mut img,
                x,
                y,
                if t < 0.15 { c::ROPE_DARK } else { mix(c::ROPE, c::ROPE_DARK, 0.45 * (t - 0.55).abs()) },
            );
        }
    }
    img
}

/// Gilt: the carving's gold, worn on its high places.
pub fn gilt_art() -> Img {
    let mut img = picture(64, 64);
    let n = paint_noise(0x611, 64.0, 64.0, 16, 16);
    for y in 0..64 {
        for x in 0..64 {
            let v = n(x as f64, y as f64);
            put(
                &mut img,
                x,
                y,
                if v > 0.7 {
                    c::GILT_LIT
                } else if v < 0.3 {
                    c::GILT_DARK
                } else {
                    c::GILT
                },
            );
        }
    }
    img
}

/// A hatch's grating: oak battens crossing over the dark of the hold.
pub fn grate_art() -> Img {
    let mut img = picture(64, 64);
    let n = paint_noise(0x6a1, 64.0, 64.0, 8, 8);
    for y in 0..64 {
        for x in 0..64 {
            let (bx, by) = (x % 8, y % 8);
            let (on_x, on_y) = (bx < 3, by < 3);
            let mut col = [18.0, 15.0, 12.0];
            if on_x || on_y {
                col = mix(c::OAK_DARK, c::OAK, 0.5 + 0.5 * n(x as f64, y as f64));
            }
            if on_x && !on_y {
                col = shade(col, 0.85);
            }
            if on_y && by == 0 {
                col = mix(col, WHITE, 0.08);
            }
            put(&mut img, x, y, col);
        }
    }
    img
}

/// A gunport lid: its whole face - the strake's planks, a black border, and its iron hinge straps over the top.
pub fn lid_art(base: Col, seam: Col) -> Img {
    let s = GALLEON_TEX_SIZE as i64;
    let mut img = picture(64, 64);
    let b = move |_: f64, _: f64| base;
    let mut o = Planks::new(&img, 0x11d, &b);
    (o.len_min, o.len_max, o.tone, o.seam_col) = (s, s, 0.06, seam);
    planks(&mut img, o);
    for y in 0..s {
        for x in 0..s {
            if x < 4 || x > s - 5 || y < 2 || y > s - 3 {
                put(&mut img, x, y, c::WALE);
            }
        }
    }
    for sx in [12, 44] {
        for y in 2..30 {
            for x in sx..sx + 8 {
                put(&mut img, x, y, if x == sx { c::HOOP_LIT } else { c::HOOP });
            }
        }
    }
    img
}

/// A door: vertical planks, two iron strap hinges, a ring.
pub fn door_art() -> Img {
    let s = GALLEON_TEX_SIZE as i64;
    let mut img = picture(64, 64);
    let n = paint_noise(0xd00, 64.0, 64.0, 4, 8);
    let base = |x: f64, y: f64| mix(c::OAK_DARK, c::OAK, 0.4 * n(x, y));
    let mut o = Planks::new(&img, 0xd01, &base);
    (o.ph, o.len_min, o.len_max, o.tone, o.grain, o.vertical) = (16.0, s, s, 0.08, 0.15, true);
    planks(&mut img, o);
    for hy in [10, 51] {
        for y in hy..hy + 3 {
            for x in 4..52 {
                put(&mut img, x, y, if y == hy { c::HOOP_LIT } else { c::HOOP });
            }
        }
    }
    for k in (0..360).step_by(15) {
        let a = (k as f64 * PI) / 180.0;
        put(&mut img, 52 + round(cos(a) * 4.0) as i64, 33 + round(sin(a) * 3.0) as i64, c::HOOP_LIT);
    }
    for y in 0..s {
        put(&mut img, 0, y, c::WALE);
        put(&mut img, s - 1, y, c::WALE);
    }
    img
}

fn under_planks(img: &mut Img) {
    let base = |_: f64, _: f64| c::INNER_DARK;
    let mut o = Planks::new(img, 0xbe1, &base);
    (o.tone, o.trenail) = (0.1, Some(c::BEAM));
    planks(img, o);
}

/// The underside of a deck with no beams of its own modelled: planks across, and a heavy beam every metre.
pub fn beams_art() -> Img {
    let mut img = picture(64, 64);
    under_planks(&mut img);
    for x0 in [0, 32] {
        for x in x0..x0 + 6 {
            for y in 0..64 {
                let col = if x == x0 + 5 {
                    [30.0, 20.0, 13.0]
                } else if x == x0 {
                    mix(c::BEAM, c::OAK, 0.3)
                } else {
                    c::BEAM
                };
                put(&mut img, x, y, col);
            }
        }
    }
    img
}

/// Her main deck's underside over the gun deck, between the modelled beams: its planks alone.
pub fn under_deck_art() -> Img {
    let mut img = picture(64, 64);
    under_planks(&mut img);
    img
}

/// A gunport's throat: the strake's planks run through her side, shaded as the inside of a port is; seamless both ways.
pub fn dark_art(base: Col, lit: Col, seam: Col, nail: Col) -> Img {
    let mut img = picture(64, 64);
    let n = paint_noise(0xd4c, 64.0, 64.0, 8, 8);
    let b = |x: f64, y: f64| shade(mix(base, lit, 0.25 * n(x, y)), 0.72);
    let mut o = Planks::new(&img, 0xd4b, &b);
    (o.len_min, o.len_max, o.tone, o.grain, o.seam_col, o.trenail) = (20, 44, 0.08, 0.1, seam, Some(nail));
    planks(&mut img, o);
    img
}

/// lidArt with the galleon's own strake.
pub fn galleon_lid_art() -> Img {
    lid_art(c::OXBLOOD, [70.0, 20.0, 16.0])
}

/// darkArt with the galleon's own strake.
pub fn galleon_dark_art() -> Img {
    dark_art(c::OXBLOOD, c::OXBLOOD_LIT, [44.0, 13.0, 10.0], [62.0, 19.0, 15.0])
}

/// Every picture the galleon wears: (record, picture), in record order, the liveries as their slices.
pub fn galleon_art() -> Vec<(u32, Img)> {
    let (hull, castle, stern) = (hull_side_livery(), castle_livery(), stern_windows_livery());
    let mut out: Vec<(u32, Img)> = Vec::new();
    let cut = |recs: &[u32], livery: &Img, out: &mut Vec<(u32, Img)>| {
        for (k, &rec) in recs.iter().enumerate() {
            out.push((rec, livery_slice(livery, k)));
        }
    };
    cut(&tex::HULL_SIDE, &hull, &mut out);
    out.extend([
        (tex::HULL_BOTTOM, hull_bottom_art()),
        (tex::HULL_INNER, hull_inner_art()),
        (tex::DECK, deck_art()),
        (tex::TRIM, trim_art()),
    ]);
    cut(&tex::CASTLE, &castle, &mut out);
    cut(&tex::STERN_WINDOWS, &stern, &mut out);
    out.extend([
        (tex::SPAR, spar_art()),
        (tex::IRON, iron_art()),
        (tex::CANVAS, canvas_art()),
        (tex::ROPE, rope_art()),
        (tex::GILT, gilt_art()),
        (tex::GRATE, grate_art()),
        (tex::LID, galleon_lid_art()),
        (tex::DOOR, door_art()),
        (tex::BEAMS, beams_art()),
        (tex::DARK, galleon_dark_art()),
        (tex::UNDER_DECK, under_deck_art()),
    ]);
    out.sort_by_key(|p| p.0);
    out
}

/// A window record's night twin is this far past it: the same painted window, its glass whole, its glow its emission.
pub const NIGHT_RECORD_OFFSET: u32 = 100;

/// A painted window with its glass a hole: alpha 0 wherever its glow lights, every other texel as painted.
pub fn cut_glass(pic: &Img, glow: &Img) -> Img {
    let mut out = pic.clone();
    for (o, g) in out.colors.chunks_exact_mut(4).zip(glow.colors.chunks_exact(4)) {
        if g[0] > 0 {
            o[3] = 0;
        }
    }
    out
}

/// A record's night glow (its emission mask), or None for one that has none: the stern gallery's glass alone, each
/// slice its own cut, its night twin's the same.
pub fn galleon_glow(record: u32) -> Option<Img> {
    let day = if record >= NIGHT_RECORD_OFFSET { record - NIGHT_RECORD_OFFSET } else { record };
    let k = tex::STERN_WINDOWS.iter().position(|&r| r == day)?;
    Some(livery_slice(&stern_windows_glow_livery(), k))
}

/// shipStandIns: a ship's pictures as its archive's stand-ins, by record: each record `art` paints, a see-through record
/// (`night`'s keys) its glass cut by `glow`, each night twin its day record's picture whole; every one in Daggerfall's
/// colours when a look is given (a twin with its day record's grain). `records` first, then the twins.
pub fn ship_stand_ins(
    archive: u32,
    records: &[u32],
    art: &[(u32, Img)],
    night: &[(u32, u32)],
    glow: impl Fn(u32) -> Option<Img>,
    mut look: Option<&mut DfLook>,
) -> Vec<(u32, Img)> {
    let painted = |r: u32| art.iter().find(|p| p.0 == r).map(|p| p.1.clone());
    let twins = night.iter().map(|&(_, twin)| twin);
    records
        .iter()
        .copied()
        .chain(twins)
        .filter_map(|record| {
            let day = night.iter().find(|&&(_, t)| t == record).map(|&(d, _)| d);
            let pic = match day {
                Some(d) => painted(d)?,
                None => {
                    let p = painted(record)?;
                    match night.iter().any(|&(d, _)| d == record) {
                        true => cut_glass(&p, &glow(record)?),
                        false => p,
                    }
                }
            };
            let pic = match look.as_deref_mut() {
                Some(l) => {
                    let seed = look_seed(archive as i32, day.unwrap_or(record) as i32);
                    Img { colors: l.apply(&pic.colors, pic.width, seed), ..pic }
                }
                None => pic,
            };
            Some((record, pic))
        })
        .collect()
}

/// The galleon's stand-ins: every record of TEX and her stern gallery's night twins.
pub fn galleon_stand_ins(look: Option<&mut DfLook>) -> Vec<(u32, Img)> {
    let night: Vec<(u32, u32)> = tex::STERN_WINDOWS.iter().map(|&r| (r, r + NIGHT_RECORD_OFFSET)).collect();
    ship_stand_ins(GALLEON_ARCHIVE, &tex::ALL, &galleon_art(), &night, galleon_glow, look)
}
