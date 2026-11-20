//! `src/world/wagonArt.js`: the wagons' own pictures, painted from numbers on fixed seeds (every picture 64 x 64, RGBA
//! top-down) with the fleet's palette and painter's tools (`src/world/ships/galleonArt.js`'s `C`, `put`, `mix`,
//! `shade`, its tileable noise, `planks`, `band` and `ironArt`, kept here privately: no other module paints with them
//! yet). Nothing here is a render of game data.

// The JS's own tests kept as written.
#![allow(clippy::manual_range_contains)]

use crate::makers::js::{atan2, hypot, round, PI};
use crate::makers::paint::{rng, Picture};

type Rgb = [f64; 3];

/// The wagons' pseudo-archive (past the large boat's 38171).
pub const WAGON_ARCHIVE: u32 = 38181;
/// GALLEON_TEX_SIZE: every picture's side.
const S: i32 = 64;

/// TEX: the records, each a picture.
pub mod tex {
    pub const FLOOR: u32 = 0;
    pub const SIDE: u32 = 1;
    pub const INNER: u32 = 2;
    pub const BEAM: u32 = 3;
    pub const BENCH: u32 = 4;
    pub const TYRE: u32 = 5;
    pub const WHEEL: u32 = 6;
    pub const IRON: u32 = 7;
    pub const OPEN_SIDE: u32 = 8;
    pub const TILT: u32 = 9;
    pub const TILT_INNER: u32 = 10;
    pub const CARAVAN_SIDE: u32 = 11;
    pub const CARAVAN_FRONT: u32 = 12;
    pub const CARAVAN_REAR: u32 = 13;
    pub const CARAVAN_ROOF: u32 = 14;
    pub const ROOM_SIDE: u32 = 15;
    pub const ROOM_FRONT: u32 = 16;
    pub const ROOM_REAR: u32 = 17;
    pub const ROOM_CEILING: u32 = 18;
    pub const ROOM_FLOOR: u32 = 19;
    pub const HARNESS: u32 = 20;
}

/// WAGON_TILE: metres a tile (u, v) for each record; a livery's u alone; 0 where a picture is laid whole.
pub fn wagon_tile(rec: u32) -> [f64; 2] {
    use tex::*;
    match rec {
        FLOOR | SIDE | INNER | CARAVAN_ROOF | ROOM_CEILING | ROOM_FLOOR => [1.6, 1.6],
        BEAM | BENCH | TYRE => [1.2, 1.2],
        IRON => [1.0, 1.0],
        OPEN_SIDE => [1.3, 0.0],
        TILT | TILT_INNER => [1.3, 1.3],
        CARAVAN_SIDE | ROOM_SIDE => [2.9, 0.0],
        HARNESS => [0.0, 0.5],
        _ => [0.0, 0.0],
    }
}

/// The side walls' heights over the ground (both bodies stand 0.94 to 3.06 m): a livery's foot and head.
pub const SIDE_Y0: f64 = 0.94;
pub const SIDE_Y1: f64 = 3.06;
/// The open wagon's box: boards from its floor to its rail at this height; its tilt above.
pub const OPEN_RAIL_Y: f64 = 1.62;
/// The caravan side's two gilt lines (m): its skirt's head and its cornice's foot.
pub const CARAVAN_SKIRT_Y: f64 = 1.32;
pub const CARAVAN_CORNICE_Y: f64 = 2.86;
/// How far a look's records stand from the built ones'.
pub const LOOK_RECORD_STRIDE: u32 = 100;

/// src/world/ships/galleonArt.js C: the fleet's colours.
mod c {
    pub const TAR: [f64; 3] = [30.0, 27.0, 24.0];
    pub const OXBLOOD: [f64; 3] = [118.0, 34.0, 27.0];
    pub const OXBLOOD_LIT: [f64; 3] = [146.0, 50.0, 38.0];
    pub const GILT: [f64; 3] = [196.0, 152.0, 62.0];
    pub const GILT_DARK: [f64; 3] = [128.0, 92.0, 36.0];
    pub const GILT_LIT: [f64; 3] = [236.0, 200.0, 110.0];
    pub const OAK: [f64; 3] = [104.0, 72.0, 44.0];
    pub const OAK_DARK: [f64; 3] = [70.0, 47.0, 29.0];
    pub const OAK_LIT: [f64; 3] = [132.0, 96.0, 60.0];
    pub const SEAM: [f64; 3] = [36.0, 25.0, 17.0];
    pub const PINE: [f64; 3] = [148.0, 120.0, 86.0];
    pub const PINE_GREY: [f64; 3] = [128.0, 112.0, 92.0];
    pub const INNER_DARK: [f64; 3] = [74.0, 52.0, 33.0];
    pub const IRON: [f64; 3] = [44.0, 44.0, 48.0];
    pub const IRON_LIT: [f64; 3] = [74.0, 74.0, 80.0];
    pub const RUST: [f64; 3] = [96.0, 54.0, 32.0];
    pub const CANVAS: [f64; 3] = [214.0, 205.0, 180.0];
    pub const CANVAS_SEAM: [f64; 3] = [176.0, 164.0, 136.0];
    pub const CANVAS_DIRT: [f64; 3] = [170.0, 158.0, 128.0];
    pub const ROPE_DARK: [f64; 3] = [96.0, 74.0, 44.0];
    pub const GLASS: [f64; 3] = [34.0, 48.0, 58.0];
    pub const GLASS_LIT: [f64; 3] = [92.0, 124.0, 136.0];
    pub const LEAD: [f64; 3] = [26.0, 26.0, 28.0];
    pub const BLACK: [f64; 3] = [20.0, 18.0, 17.0];
}

/// K: the wagons' own colours.
mod k {
    pub const GREEN: [f64; 3] = [42.0, 74.0, 52.0];
    pub const GREEN_LIT: [f64; 3] = [62.0, 100.0, 72.0];
    pub const GREEN_DARK: [f64; 3] = [24.0, 44.0, 30.0];
    pub const ROOF: [f64; 3] = [36.0, 48.0, 38.0];
    pub const ROOF_LIT: [f64; 3] = [56.0, 70.0, 56.0];
    pub const WEATHER: [f64; 3] = [118.0, 108.0, 92.0];
    pub const BOARD: [f64; 3] = [112.0, 84.0, 56.0];
    pub const BOARD_DARK: [f64; 3] = [78.0, 56.0, 36.0];
    pub const NAIL: [f64; 3] = [40.0, 36.0, 34.0];
    pub const HUB: [f64; 3] = [58.0, 40.0, 24.0];
    pub const FELLOE: [f64; 3] = [96.0, 68.0, 42.0];
    pub const SPOKE: [f64; 3] = [122.0, 90.0, 56.0];
    pub const LAMP: [f64; 3] = [232.0, 196.0, 104.0];
}

/// PAINTS: a painted body's [base, lit, dark] by the paint's name; None for the built ones (oak, cream) and any
/// name the law does not know.
pub fn paint_of(name: &str) -> Option<[Rgb; 3]> {
    Some(match name {
        "red" => [[138.0, 38.0, 30.0], [166.0, 56.0, 42.0], [92.0, 24.0, 18.0]],
        "blue" => [[40.0, 58.0, 98.0], [60.0, 82.0, 128.0], [24.0, 34.0, 62.0]],
        "green" => [k::GREEN, k::GREEN_LIT, k::GREEN_DARK],
        "black" => [[34.0, 32.0, 32.0], [56.0, 52.0, 50.0], [16.0, 14.0, 14.0]],
        "white" => [[200.0, 194.0, 178.0], [226.0, 220.0, 204.0], [148.0, 142.0, 126.0]],
        "ochre" => [[156.0, 114.0, 42.0], [184.0, 140.0, 60.0], [108.0, 76.0, 26.0]],
        "oxblood" => [c::OXBLOOD, c::OXBLOOD_LIT, [70.0, 20.0, 16.0]],
        "whitewash" => [[214.0, 208.0, 192.0], [232.0, 228.0, 214.0], [170.0, 164.0, 148.0]],
        _ => return None,
    })
}

/// DYES: a dyed tilt's [cloth, dirt, seam]; None for the cream it was built in.
pub fn dye_of(name: &str) -> Option<[Rgb; 3]> {
    Some(match name {
        "red" => [[178.0, 66.0, 54.0], [148.0, 60.0, 48.0], [128.0, 44.0, 36.0]],
        "blue" => [[78.0, 100.0, 146.0], [70.0, 86.0, 116.0], [52.0, 70.0, 108.0]],
        "green" => [[86.0, 122.0, 86.0], [80.0, 102.0, 74.0], [60.0, 88.0, 62.0]],
        "ochre" => [[202.0, 158.0, 80.0], [170.0, 136.0, 82.0], [160.0, 118.0, 54.0]],
        "black" => [[58.0, 56.0, 54.0], [70.0, 64.0, 58.0], [36.0, 34.0, 32.0]],
        _ => return None,
    })
}

/// The trim a caravan body wears: oxblood, but green on an oxblood body and blue on a white one.
fn trim_for(paint: &str) -> [Rgb; 2] {
    match paint {
        "oxblood" => [k::GREEN, k::GREEN_LIT],
        "white" => {
            let b = paint_of("blue").unwrap();
            [b[0], b[1]]
        }
        _ => [c::OXBLOOD, c::OXBLOOD_LIT],
    }
}

// ── src/world/ships/galleonArt.js's tools ──────────────────────────────────────────────────────────────────────────────────────

fn picture() -> Picture {
    Picture { width: S as u32, height: S as u32, rgba: vec![0; (S * S * 4) as usize] }
}
fn at(img: &Picture, x: i32, y: i32) -> usize {
    let (w, h) = (img.width as i32, img.height as i32);
    ((y.rem_euclid(h) * w + x.rem_euclid(w)) * 4) as usize
}
fn clamp8(v: f64) -> u8 {
    round(v).clamp(0.0, 255.0) as u8
}
fn put(img: &mut Picture, x: i32, y: i32, rgb: Rgb) {
    let i = at(img, x, y);
    img.rgba[i..i + 4].copy_from_slice(&[clamp8(rgb[0]), clamp8(rgb[1]), clamp8(rgb[2]), 255]);
}
fn get(img: &Picture, x: i32, y: i32) -> Rgb {
    let i = at(img, x, y);
    [img.rgba[i] as f64, img.rgba[i + 1] as f64, img.rgba[i + 2] as f64]
}
fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn shade(c: Rgb, k: f64) -> Rgb {
    [c[0] * k, c[1] * k, c[2] * k]
}
/// A texel of glass: its colour kept, its alpha 0 (a hole where the picture is uploaded as a cut-out).
fn glass(img: &mut Picture, x: i32, y: i32, rgb: Rgb) {
    put(img, x, y, rgb);
    let i = at(img, x, y);
    img.rgba[i + 3] = 0;
}
fn line(img: &mut Picture, y: i32, col: Rgb, x0: i32, x1: i32) {
    for x in x0..x1 {
        put(img, x, y, col);
    }
}
fn column(img: &mut Picture, x: i32, col: Rgb, y0: i32, y1: i32) {
    for y in y0..y1 {
        put(img, x, y, col);
    }
}

/// Tileable value noise over a w x h picture, `cx` by `cy` lattice cells across it (the lattice kept f32, as the
/// JS's Float32Array keeps it).
struct Noise {
    lat: Vec<f32>,
    w: f64,
    h: f64,
    cx: i64,
    cy: i64,
}

impl Noise {
    fn new(seed: u32, w: i32, h: i32, cx: i64, cy: i64) -> Self {
        let mut r = rng(seed);
        let lat = (0..cx * cy).map(|_| r() as f32).collect();
        Self { lat, w: w as f64, h: h as f64, cx, cy }
    }
    fn lat(&self, i: i64, j: i64) -> f64 {
        self.lat[(j.rem_euclid(self.cy) * self.cx + i.rem_euclid(self.cx)) as usize] as f64
    }
    fn at(&self, x: i32, y: i32) -> f64 {
        let sm = |t: f64| t * t * (3.0 - 2.0 * t);
        let (fx, fy) = ((x as f64 / self.w) * self.cx as f64, (y as f64 / self.h) * self.cy as f64);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (sm(fx - i), sm(fy - j));
        let (i, j) = (i as i64, j as i64);
        let (a, b, c, d) = (self.lat(i, j), self.lat(i + 1, j), self.lat(i, j + 1), self.lat(i + 1, j + 1));
        a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty
    }
}

/// `planks`' options (its `vertical` is not ported: no wagon lays its planks upright).
struct Planks<'a> {
    y0: i32,
    y1: i32,
    ph: i32,
    len_min: i32,
    len_max: i32,
    seed: u32,
    base: &'a dyn Fn(i32, i32) -> Rgb,
    seam_col: Rgb,
    tone: f64,
    grain: f64,
    trenail: Option<Rgb>,
}

impl<'a> Planks<'a> {
    fn new(ph: i32, seed: u32, base: &'a dyn Fn(i32, i32) -> Rgb, tone: f64, grain: f64) -> Self {
        Self { y0: 0, y1: S, ph, len_min: 24, len_max: 48, seed, base, seam_col: c::SEAM, tone, grain, trenail: None }
    }
    fn long(self) -> Self {
        Self { len_min: 64, len_max: 64, ..self }
    }
    fn rows(self, y0: i32, y1: i32) -> Self {
        Self { y0, y1, ..self }
    }
    fn seam(self, seam_col: Rgb) -> Self {
        Self { seam_col, ..self }
    }
    fn trenail(self, t: Rgb) -> Self {
        Self { trenail: Some(t), ..self }
    }
}

/// Horizontal planks over rows y0..y1: each `ph` tall, its butts staggered at random along the row (wrapping), its own
/// tone, a grain along it, its seam a dark row under it and its butt a dark column.
fn planks(img: &mut Picture, o: Planks) {
    let w = img.width as i32;
    let mut r = rng(o.seed);
    let g = Noise::new(o.seed + 11, w, 64, 4, 16);
    let rows = round((o.y1 - o.y0) as f64 / o.ph as f64).max(1.0) as i32;
    let wrap = |v: i32| v.rem_euclid(w);
    for row in 0..rows {
        let ya = o.y0 + round((row * (o.y1 - o.y0)) as f64 / rows as f64) as i32;
        let yb = o.y0 + round(((row + 1) * (o.y1 - o.y0)) as f64 / rows as f64) as i32;
        let mut butts = Vec::new();
        let mut x = (r() * o.len_max as f64).floor() as i32;
        let start = x;
        while x < start + w {
            butts.push(x % w);
            x += o.len_min + (r() * (o.len_max - o.len_min + 1) as f64).floor() as i32;
        }
        let tones: Vec<f64> = butts.iter().map(|_| 1.0 + (r() * 2.0 - 1.0) * o.tone).collect();
        for yy in ya..yb {
            for xx in 0..w {
                let mut k = 0;
                for b in 0..butts.len() {
                    if wrap(xx - butts[b]) < wrap(xx - butts[k]) {
                        k = b;
                    }
                }
                let col = if yy == yb - 1 || butts.contains(&xx) {
                    o.seam_col
                } else {
                    let gr = g.at(xx, (yy - ya) * 4 + row * 7);
                    let mut col = shade((o.base)(xx, yy), tones[k] * (1.0 - o.grain + 2.0 * o.grain * gr));
                    if yy == ya {
                        col = mix(col, [255.0; 3], 0.06);
                    }
                    if let Some(t) = o.trenail {
                        if wrap(xx - butts[k]) == 2 && yy == ya + (yb - ya) / 2 {
                            col = t;
                        }
                    }
                    col
                };
                put(img, xx, yy, col);
            }
        }
    }
}

/// A row band filled with one colour, a little noise on it.
fn band(img: &mut Picture, y0: i32, y1: i32, col: Rgb, seed: u32, amp: f64) {
    let n = Noise::new(seed, img.width as i32, img.height as i32, 8, 8);
    for y in y0..y1 {
        for x in 0..img.width as i32 {
            put(img, x, y, shade(col, 1.0 - amp + 2.0 * amp * n.at(x, y)));
        }
    }
}

/// src/world/ships/galleonArt.js ironArt: the fleet's iron, flecked with rust.
fn iron_art() -> Picture {
    let mut img = picture();
    let n = Noise::new(0x1e1, S, S, 16, 16);
    let mut r = rng(0x1e2);
    for y in 0..S {
        for x in 0..S {
            let mut c = mix(c::IRON, c::IRON_LIT, 0.5 * n.at(x, y));
            if r() < 0.04 {
                c = c::RUST;
            }
            put(&mut img, x, y, c);
        }
    }
    img
}

// ── the heights a livery's and an end's rows stand at ───────────────────────────────────────────────────────────

/// A livery's row for a height over the wagon's side (SIDE_Y0 row 63, SIDE_Y1 row 0).
pub fn side_row(y: f64) -> i32 {
    round(((SIDE_Y1 - y) / (SIDE_Y1 - SIDE_Y0)) * (S - 1) as f64).clamp(0.0, (S - 1) as f64) as i32
}
/// An end's row for a height (the end runs 0.94, row 63, to 3.52, row 0).
pub fn end_row(y: f64) -> i32 {
    round(((3.52 - y) / (3.52 - 0.94)) * (S - 1) as f64).clamp(0.0, (S - 1) as f64) as i32
}

/// A rectangle of a picture: rows y0..=y1, columns x0..=x1.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub y0: i32,
    pub y1: i32,
    pub x0: i32,
    pub x1: i32,
}

/// The caravan's side window (its 0.84 m centred between the skirt and the cornice), in its side's picture and its
/// room's.
pub fn caravan_side_window() -> Rect {
    Rect {
        y0: side_row((CARAVAN_SKIRT_Y + CARAVAN_CORNICE_Y + 0.84) / 2.0),
        y1: side_row((CARAVAN_SKIRT_Y + CARAVAN_CORNICE_Y - 0.84) / 2.0),
        x0: 22,
        x1: 42,
    }
}
/// The side window's middle across its picture (u).
pub const CARAVAN_SIDE_WINDOW_U: f64 = (22.0 + 42.0 + 1.0) / 2.0 / S as f64;
/// The front's round window: its centre row, its radius and its glass's (texels); its centre column is the middle.
const FRONT_WINDOW_R: f64 = 6.5;
const FRONT_GLASS_R: f64 = 5.4;
/// The rear's door, in the rear end's picture and its room's.
pub fn caravan_door() -> Rect {
    let mid = (S - 1) as f64 / 2.0;
    Rect { y0: end_row(2.9), y1: end_row(0.98), x0: round(mid - 10.0) as i32, x1: round(mid + 10.0) as i32 }
}

// ── the pictures ────────────────────────────────────────────────────────────────────────────────────────────────

/// The bed's floorboards: pine, worn pale, laid along the wagon.
fn floor_art() -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa01, S, S, 8, 8);
    let base = |x, y| mix(mix(c::PINE, c::PINE_GREY, 0.4), k::WEATHER, 0.3 * n.at(x, y));
    planks(&mut img, Planks::new(8, 0xa02, &base, 0.1, 0.14).trenail(k::NAIL));
    img
}

/// The sideboards outside: weathered oak, nailed to a stake at each end, iron straps; `paint` laid over them.
fn side_art(paint: Option<[Rgb; 3]>) -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa11, S, S, 8, 8);
    let board = |x, y| mix(k::BOARD, k::WEATHER, 0.35 + 0.3 * n.at(x, y));
    let painted = |x, y| {
        let p = paint.unwrap();
        mix(mix(p[0], p[1], 0.4 * n.at(x, y)), board(x, y), 0.18 * n.at(x, y))
    };
    let base: &dyn Fn(i32, i32) -> Rgb = if paint.is_some() { &painted } else { &board };
    planks(&mut img, Planks::new(11, 0xa12, base, 0.12, if paint.is_some() { 0.08 } else { 0.16 }).long());
    for sx in 0..4 {
        column(&mut img, sx, if sx == 3 { c::SEAM } else { mix(k::BOARD_DARK, c::OAK_DARK, 0.5) }, 0, S);
    }
    for y in (0..S).step_by(11) {
        for sx in [1, 2] {
            put(&mut img, sx, y + 4, k::NAIL);
        }
    }
    for y in 0..S {
        if y % 11 == 5 {
            put(&mut img, 6, y, k::NAIL);
            put(&mut img, S - 3, y, k::NAIL);
        }
    }
    for sy in [2, S - 4] {
        for x in 0..9 {
            put(&mut img, x, sy, if x == 8 { c::IRON } else { c::IRON_LIT });
        }
    }
    img
}

/// The boards inside: the same oak, scuffed, no paint.
fn inner_art() -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa21, S, S, 8, 8);
    let base = |x, y| mix(mix(k::BOARD, c::PINE, 0.4), c::INNER_DARK, 0.35 * n.at(x, y));
    planks(&mut img, Planks::new(11, 0xa22, &base, 0.1, 0.12).long());
    img
}

/// The running gear's oak: dark, grained along it, a little tar.
fn beam_art() -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa31, S, S, 4, 16);
    let mut r = rng(0xa32);
    for y in 0..S {
        for x in 0..S {
            let mut c = mix(c::OAK_DARK, c::OAK, 0.6 * n.at(x, y));
            if (y * 7 + x / 9) % 13 == 0 {
                c = shade(c, 0.78);
            }
            if r() < 0.015 {
                c = c::TAR;
            }
            put(&mut img, x, y, c);
        }
    }
    img
}

/// The harness's leather: tanned brown, darker at its folded edges, a stitched seam down it.
fn harness_art() -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa71, S, S, 4, 16);
    for y in 0..S {
        for x in 0..S {
            let edge = if x.min(S - 1 - x) < 6 { 0.72 } else { 1.0 };
            let mut c = shade(mix([92.0, 58.0, 32.0], [128.0, 84.0, 48.0], 0.55 * n.at(x, y)), edge);
            if (x == 20 || x == 43) && y % 6 < 3 {
                c = [176.0, 150.0, 108.0];
            }
            put(&mut img, x, y, c);
        }
    }
    img
}

/// The driver's bench: polished oak boards.
fn bench_art() -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa41, S, S, 8, 8);
    let base = |x, y| mix(c::OAK, c::OAK_LIT, 0.5 + 0.4 * n.at(x, y));
    planks(&mut img, Planks::new(16, 0xa42, &base, 0.08, 0.1).long());
    img
}

/// A wheel's iron tyre: the iron, a rivet every so often, the road's dust.
fn tyre_art() -> Picture {
    let mut img = iron_art();
    let n = Noise::new(0xa51, S, S, 8, 8);
    for y in 0..S {
        for x in 0..S {
            let c = mix(get(&img, x, y), [120.0, 108.0, 88.0], 0.25 * n.at(x, y));
            put(&mut img, x, y, c);
        }
    }
    for x in (4..S).step_by(16) {
        for y in [8, 40] {
            put(&mut img, x, y, c::IRON_LIT);
            put(&mut img, x + 1, y, c::IRON);
        }
    }
    img
}

/// A wheel's face, laid whole: felloes round a rim, seven spokes from a turned hub with its iron hoop.
fn wheel_art() -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa61, S, S, 8, 8);
    let cc = (S - 1) as f64 / 2.0;
    for y in 0..S {
        for x in 0..S {
            let (dx, dy) = (x as f64 - cc, y as f64 - cc);
            let (r, a) = (hypot(&[dx, dy]) / cc, atan2(dy, dx));
            let turn = (a + PI) / (2.0 * PI) * 7.0;
            let col = if r > 0.86 {
                mix(c::IRON, c::IRON_LIT, 0.4 * n.at(x, y))
            } else if r > 0.66 {
                let tone = if (turn.floor() as i64) % 2 != 0 { 0.25 } else { 0.0 };
                mix(k::FELLOE, c::OAK_DARK, tone + 0.2 * n.at(x, y))
            } else if r > 0.3 {
                let kk = turn % 1.0;
                let w = 0.09 + 0.05 * (1.0 - r);
                if kk < w || kk > 1.0 - w {
                    mix(k::SPOKE, c::OAK_LIT, 0.3 * n.at(x, y))
                } else {
                    shade(mix(c::OAK_DARK, c::TAR, 0.5), 0.7)
                }
            } else if r > 0.22 {
                mix(c::IRON, c::IRON_LIT, 0.5)
            } else if r > 0.08 {
                mix(k::HUB, c::OAK, 0.5 * n.at(x, y))
            } else {
                c::BLACK
            };
            put(&mut img, x, y, col);
        }
    }
    img
}

/// The open wagon's side: a box of boards to its rail, the tilt's canvas over it, a hoop's shadow at each tile's end.
fn open_side_art(dye: Option<[Rgb; 3]>) -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa71, S, S, 8, 8);
    let rail = side_row(OPEN_RAIL_Y);
    let [cloth, dirt, _] = dye.unwrap_or([c::CANVAS, c::CANVAS_DIRT, c::CANVAS_SEAM]);
    for y in 0..rail {
        for x in 0..S {
            let mut c = mix(cloth, dirt, 0.2 + 0.25 * n.at(x, y) + 0.3 * (y as f64 / rail as f64));
            if x == 0 || x == 1 {
                c = shade(c, 0.8);
            }
            if x == S - 1 {
                c = shade(c, 0.9);
            }
            if y == rail - 2 && x % 6 == 3 {
                c = c::ROPE_DARK;
            }
            put(&mut img, x, y, c);
        }
    }
    let base = |x, y| mix(k::BOARD, k::WEATHER, 0.35 + 0.3 * n.at(x, y));
    planks(&mut img, Planks::new(7, 0xa72, &base, 0.12, 0.15).long().rows(rail + 2, S));
    line(&mut img, rail, c::OAK_LIT, 0, S);
    line(&mut img, rail + 1, c::OAK_DARK, 0, S);
    for sx in 0..3 {
        column(&mut img, sx, mix(k::BOARD_DARK, c::OAK_DARK, 0.5), rail, S);
    }
    img
}

/// The tilt over the open wagon's roof: canvas, its cloths' seams, a hoop's shadow; darker seen from inside.
fn tilt_art(inside: bool, dye: Option<[Rgb; 3]>) -> Picture {
    let mut img = picture();
    let n = Noise::new(if inside { 0xa82 } else { 0xa81 }, S, S, 8, 8);
    let [cloth, dirt, seam] = dye.unwrap_or([c::CANVAS, c::CANVAS_DIRT, c::CANVAS_SEAM]);
    for y in 0..S {
        for x in 0..S {
            let mut c = mix(cloth, dirt, 0.2 + 0.3 * n.at(x, y));
            if y % 16 == 0 {
                c = seam;
            }
            if x == 0 || x == 1 {
                c = if inside { mix(c::OAK, c::OAK_DARK, 0.5) } else { shade(c, 0.8) };
            }
            if inside {
                c = shade(c, 0.62);
            }
            put(&mut img, x, y, c);
        }
    }
    img
}

/// A window's glass behind a frame and its lead bars; `glass_col` the pane's colour at (x, y).
fn window(img: &mut Picture, w: Rect, frame: Rgb, glass_col: &dyn Fn(i32, i32) -> Rgb) {
    for y in w.y0..=w.y1 {
        for x in w.x0..=w.x1 {
            let edge = y == w.y0 || y == w.y1 || x == w.x0 || x == w.x1;
            let bar = x == (w.x0 + w.x1) >> 1 || y == (w.y0 + w.y1) >> 1;
            if edge || bar {
                put(img, x, y, if edge { frame } else { c::LEAD });
            } else {
                glass(img, x, y, glass_col(x, y));
            }
        }
    }
}

/// The front's round window, its glass a hole: `frame` its ring, `glass_col(r)` the pane at a radius.
fn round_window(img: &mut Picture, frame: Rgb, glass_col: &dyn Fn(f64) -> Rgb) {
    let cx = (S - 1) as f64 / 2.0;
    let wy = end_row(2.55);
    for y in wy - 7..=wy + 7 {
        for x in round(cx) as i32 - 7..=round(cx) as i32 + 7 {
            let r = hypot(&[x as f64 - cx, (y - wy) as f64]);
            if r > FRONT_WINDOW_R {
                continue;
            }
            if r > FRONT_GLASS_R {
                put(img, x, y, frame);
            } else if (x as f64 - cx).abs() < 0.6 || ((y - wy) as f64).abs() < 0.6 {
                put(img, x, y, c::LEAD);
            } else {
                glass(img, x, y, glass_col(r));
            }
        }
    }
}

/// The caravan's side: an oxblood skirt under a gilt line, painted boards, a shuttered window, a carved cornice.
fn caravan_side_art(paint: [Rgb; 3], name: &str) -> Picture {
    let mut img = picture();
    let n = Noise::new(0xa91, S, S, 8, 8);
    let [body, body_lit, body_dark] = paint;
    let [trim, trim_lit] = trim_for(name);
    let (skirt, cornice) = (side_row(CARAVAN_SKIRT_Y), side_row(CARAVAN_CORNICE_Y));
    let base = |x, y| mix(body, body_lit, 0.35 * n.at(x, y));
    planks(&mut img, Planks::new(6, 0xa92, &base, 0.06, 0.06).long().seam(body_dark));
    band(&mut img, skirt + 1, S, trim, 0xa93, 0.06);
    line(&mut img, skirt, c::GILT, 0, S);
    line(&mut img, skirt + 1, c::GILT_DARK, 0, S);
    band(&mut img, 0, cornice, trim, 0xa94, 0.05);
    line(&mut img, cornice, c::GILT, 0, S);
    for x in (0..S).step_by(4) {
        put(&mut img, x + 1, cornice - 2, c::GILT_LIT);
    }
    let w = caravan_side_window();
    let span = (w.x1 - w.x0 + (w.y1 - w.y0)) as f64;
    window(&mut img, w, c::GILT, &|x, y| mix(c::GLASS, c::GLASS_LIT, ((x - w.x0 + (w.y1 - y)) as f64 / span) * 0.7));
    for (x0, x1) in [(w.x0 - 9, w.x0 - 1), (w.x1 + 1, w.x1 + 9)] {
        for y in w.y0..=w.y1 {
            for x in x0..=x1 {
                let col = if x == x0 || x == x1 || y == w.y0 || y == w.y1 {
                    trim_lit
                } else if (y - w.y0) % 4 == 0 {
                    body_dark
                } else {
                    mix(body_lit, body, 0.4)
                };
                put(&mut img, x, y, col);
            }
        }
    }
    img
}

/// One of the caravan's ends, laid whole: boards, the gable's gilt sunburst, and the front's round window or the
/// rear's door with its hinges, ring and lantern.
fn caravan_end_art(door: bool, paint: [Rgb; 3], name: &str) -> Picture {
    let mut img = picture();
    let n = Noise::new(if door { 0xab1 } else { 0xaa1 }, S, S, 8, 8);
    let [body, body_lit, body_dark] = paint;
    let [trim, trim_lit] = trim_for(name);
    let base = |x, y| mix(body, body_lit, 0.35 * n.at(x, y));
    planks(&mut img, Planks::new(5, if door { 0xab2 } else { 0xaa2 }, &base, 0.05, 0.05).long().seam(body_dark));
    let (eaves, skirt) = (end_row(3.06), end_row(1.32));
    band(&mut img, skirt + 1, S, trim, 0xaa3, 0.06);
    line(&mut img, skirt, c::GILT, 0, S);
    line(&mut img, eaves, c::GILT, 0, S);
    line(&mut img, eaves - 1, trim_lit, 0, S);
    let cx = (S - 1) as f64 / 2.0;
    for y in 0..eaves - 1 {
        for x in 0..S {
            let (dx, dy) = (x as f64 - cx, (eaves - y) as f64);
            let (a, r) = (atan2(dy, dx), hypot(&[dx, dy]));
            if r < 4.0 {
                put(&mut img, x, y, c::GILT_LIT);
            } else if r < 14.0 && ((a / PI) * 12.0).floor() as i64 % 2 == 0 {
                put(&mut img, x, y, mix(c::GILT, c::GILT_DARK, r / 14.0));
            }
        }
    }
    if !door {
        round_window(&mut img, c::GILT, &|r| mix(c::GLASS_LIT, c::GLASS, r / 6.0));
        return img;
    }
    let d = caravan_door();
    let grain = Noise::new(0xab3, S, S, 16, 4);
    for y in d.y0..=d.y1 {
        for x in d.x0..=d.x1 {
            let k = 1.0 + 0.06 * (((x - d.x0) / 5) % 2) as f64;
            put(&mut img, x, y, shade(mix(c::OAK, c::OAK_DARK, 0.3 + 0.4 * grain.at(x, y)), k));
            if (x - d.x0) % 5 == 0 {
                put(&mut img, x, y, c::SEAM);
            }
            if y == d.y0 || y == d.y1 || x == d.x0 || x == d.x1 {
                put(&mut img, x, y, c::GILT);
            }
        }
    }
    for hy in [d.y0 + 6, d.y1 - 6] {
        line(&mut img, hy, c::IRON, d.x0 + 1, d.x0 + 10);
    }
    let ry = (d.y0 + d.y1) >> 1;
    for (x, y) in [(d.x1 - 4, ry - 1), (d.x1 - 5, ry), (d.x1 - 3, ry), (d.x1 - 4, ry + 1)] {
        put(&mut img, x, y, c::IRON_LIT);
    }
    for y in ry - 9..=ry - 5 {
        for x in d.x1 + 4..=d.x1 + 6 {
            put(&mut img, x, y, if y == ry - 9 { c::IRON } else { k::LAMP });
        }
    }
    img
}

/// The caravan's roof: painted boards gone dark with weather; `paint` its body's.
fn caravan_roof_art(paint: Option<[Rgb; 3]>) -> Picture {
    let mut img = picture();
    let n = Noise::new(0xac1, S, S, 8, 8);
    let [roof, roof_lit] = match paint {
        Some(p) => [mix(p[0], c::TAR, 0.4), mix(p[1], c::TAR, 0.3)],
        None => [k::ROOF, k::ROOF_LIT],
    };
    let base = |x, y| mix(roof, roof_lit, 0.4 * n.at(x, y));
    planks(&mut img, Planks::new(8, 0xac2, &base, 0.08, 0.08).seam(c::TAR));
    img
}

/// A room wall's boards under a paint (oak where none), a wainscot of dark oak to the skirt's height, a rail over it.
fn room_boards(img: &mut Picture, wall: &str, seed: u32, rows: fn(f64) -> i32) {
    let n = Noise::new(seed, S, S, 8, 8);
    let paint = paint_of(wall);
    let base = |x, y| match paint {
        Some(p) => mix(p[0], p[1], 0.3 * n.at(x, y)),
        None => mix(c::OAK, c::OAK_LIT, 0.45 * n.at(x, y)),
    };
    let (seam, grain) = match paint {
        Some(p) => (p[2], 0.04),
        None => (c::SEAM, 0.1),
    };
    planks(img, Planks::new(6, seed + 1, &base, 0.05, grain).long().seam(seam));
    let rail = rows(1.32);
    let wainscot = |x, y| mix(c::OAK_DARK, c::OAK, 0.4 * n.at(x, y));
    planks(img, Planks::new(5, seed + 2, &wainscot, 0.06, 0.1).long().rows(rail + 1, S));
    line(img, rail, c::OAK_LIT, 0, S);
    line(img, rail - 1, c::OAK_DARK, 0, S);
}

/// The curtains a window is hung with inside: a colour beside the walls'.
fn curtain_of(wall: &str) -> Rgb {
    match wall {
        "oxblood" | "ochre" => k::GREEN,
        "blue" => c::GILT,
        _ => c::OXBLOOD,
    }
}

/// The room's side wall: its boards and the window where the side's own is, a curtain drawn back each side.
fn room_side_art(wall: &str) -> Picture {
    let mut img = picture();
    room_boards(&mut img, wall, 0xb01, side_row);
    let w = caravan_side_window();
    window(&mut img, w, c::OAK_LIT, &|_, _| mix(c::GLASS, c::GLASS_LIT, 0.4));
    let cur = curtain_of(wall);
    for (x0, x1) in [(w.x0 - 6, w.x0 - 1), (w.x1 + 1, w.x1 + 6)] {
        for y in w.y0 - 2..=w.y1 + 3 {
            for x in x0..=x1 {
                put(&mut img, x, y, shade(cur, if (x - x0) % 2 != 0 { 0.82 } else { 1.0 }));
            }
        }
    }
    line(&mut img, w.y0 - 3, c::IRON, w.x0 - 7, w.x1 + 8);
    img
}

/// One of the room's ends: the boards, and the front's round window or the rear door's inside.
fn room_end_art(door: bool, wall: &str) -> Picture {
    let mut img = picture();
    room_boards(&mut img, wall, if door { 0xb21 } else { 0xb11 }, end_row);
    if !door {
        round_window(&mut img, c::OAK_LIT, &|_| mix(c::GLASS_LIT, c::GLASS, 0.5));
        return img;
    }
    let d = caravan_door();
    let grain = Noise::new(0xb23, S, S, 16, 4);
    for y in d.y0..=d.y1 {
        for x in d.x0..=d.x1 {
            put(&mut img, x, y, mix(c::OAK, c::OAK_DARK, 0.25 + 0.4 * grain.at(x, y)));
            if (x - d.x0) % 5 == 0 {
                put(&mut img, x, y, c::SEAM);
            }
            if y == d.y0 || y == d.y1 || x == d.x0 || x == d.x1 {
                put(&mut img, x, y, c::OAK_DARK);
            }
        }
    }
    for by in [d.y0 + 8, d.y1 - 8] {
        line(&mut img, by, c::OAK_DARK, d.x0 + 1, d.x1);
    }
    let ry = (d.y0 + d.y1) >> 1;
    for x in d.x0 + 2..=d.x0 + 6 {
        put(&mut img, x, ry, c::IRON_LIT);
    }
    put(&mut img, d.x0 + 2, ry - 1, c::IRON);
    put(&mut img, d.x0 + 2, ry + 1, c::IRON);
    for hy in [d.y0 + 6, d.y1 - 6] {
        line(&mut img, hy, c::IRON, d.x1 - 9, d.x1);
    }
    img
}

/// The room's ceiling: painted boards as built, oak, a paint's boards, or a night sky of stars.
fn room_ceiling_art(ceiling: &str) -> Picture {
    let mut img = picture();
    let n = Noise::new(0xb31, S, S, 8, 8);
    if ceiling == "night" {
        let mut r = rng(0xb32);
        for y in 0..S {
            for x in 0..S {
                put(&mut img, x, y, mix([18.0, 24.0, 52.0], [30.0, 38.0, 76.0], 0.5 * n.at(x, y)));
            }
        }
        for _ in 0..40 {
            let x = (r() * S as f64).floor() as i32;
            let y = (r() * S as f64).floor() as i32;
            put(&mut img, x, y, if r() < 0.2 { c::GILT_LIT } else { [220.0, 222.0, 236.0] });
        }
        return img;
    }
    let paint = match ceiling {
        "oak" => [c::OAK, c::OAK_LIT, c::SEAM],
        _ => paint_of(ceiling).filter(|_| ceiling != "boards").unwrap_or([k::ROOF, k::ROOF_LIT, c::TAR]),
    };
    let base = |x, y| mix(paint[0], paint[1], 0.35 * n.at(x, y));
    planks(&mut img, Planks::new(8, 0xb33, &base, 0.05, 0.05).seam(paint[2]));
    for x in (0..S).step_by(32) {
        column(&mut img, x, c::OAK_DARK, 0, S);
    }
    img
}

/// The room's floor: pine boards as built, oak, dark boards, a red or a blue rug, or chequered tiles.
fn room_floor_art(floor: &str) -> Picture {
    let mut img = picture();
    let n = Noise::new(0xb41, S, S, 8, 8);
    if floor == "redRug" || floor == "blueRug" {
        let [a, b] = if floor == "redRug" {
            [[128.0, 36.0, 30.0], [176.0, 132.0, 64.0]]
        } else {
            [[38.0, 52.0, 96.0], [196.0, 170.0, 110.0]]
        };
        for y in 0..S {
            for x in 0..S {
                let d = (x as f64 - 31.5).abs().max((y as f64 - 31.5).abs());
                let mut c = mix(a, shade(a, 0.8), 0.4 * n.at(x, y));
                if d > 28.0
                    || (d > 13.0 && d < 16.0)
                    || ((x + y) % 16 == 0 && d < 13.0)
                    || ((x - y + 64) % 16 == 0 && d < 13.0)
                {
                    c = mix(b, a, 0.25 * n.at(x, y));
                }
                put(&mut img, x, y, c);
            }
        }
        return img;
    }
    if floor == "checker" {
        for y in 0..S {
            for x in 0..S {
                let c = if ((x >> 4) + (y >> 4)) % 2 != 0 {
                    mix([40.0, 36.0, 34.0], [58.0, 52.0, 48.0], n.at(x, y))
                } else {
                    mix([200.0, 190.0, 166.0], [220.0, 212.0, 190.0], n.at(x, y))
                };
                put(&mut img, x, y, c);
            }
        }
        return img;
    }
    let wood = match floor {
        "oak" => [c::OAK, c::OAK_LIT],
        "dark" => [[60.0, 44.0, 30.0], [80.0, 60.0, 40.0]],
        _ => [c::PINE, c::PINE_GREY],
    };
    let base = |x, y| mix(wood[0], wood[1], 0.4 * n.at(x, y));
    planks(&mut img, Planks::new(8, 0xb42, &base, 0.08, 0.12).trenail(k::NAIL));
    img
}

/// Every picture the wagons wear, `(record, picture)` in record order.
pub fn wagon_art() -> Vec<(u32, Picture)> {
    let green = paint_of("green").unwrap();
    vec![
        (tex::FLOOR, floor_art()),
        (tex::SIDE, side_art(None)),
        (tex::INNER, inner_art()),
        (tex::BEAM, beam_art()),
        (tex::BENCH, bench_art()),
        (tex::TYRE, tyre_art()),
        (tex::WHEEL, wheel_art()),
        (tex::IRON, iron_art()),
        (tex::OPEN_SIDE, open_side_art(None)),
        (tex::TILT, tilt_art(false, None)),
        (tex::TILT_INNER, tilt_art(true, None)),
        (tex::CARAVAN_SIDE, caravan_side_art(green, "green")),
        (tex::CARAVAN_FRONT, caravan_end_art(false, green, "green")),
        (tex::CARAVAN_REAR, caravan_end_art(true, green, "green")),
        (tex::CARAVAN_ROOF, caravan_roof_art(None)),
        (tex::ROOM_SIDE, room_side_art("green")),
        (tex::ROOM_FRONT, room_end_art(false, "green")),
        (tex::ROOM_REAR, room_end_art(true, "green")),
        (tex::ROOM_CEILING, room_ceiling_art("boards")),
        (tex::ROOM_FLOOR, room_floor_art("pine")),
        (tex::HARNESS, harness_art()),
    ]
}

/// The record `rec` wears under a list's choice `i` (the built choice, 0, is `rec` itself).
pub fn look_record(rec: u32, i: u32) -> u32 {
    rec + LOOK_RECORD_STRIDE * i
}

/// wagonLookArt: the pictures a list's `i`th choice (`name`) wears - `list` a kind (`cart`, `openWagon`, `caravan`)
/// or one of the caravan's inside parts (`walls`, `floor`, `ceiling`). The built choice (0), or an unknown list,
/// paints none.
pub fn wagon_look_art(list: &str, i: u32, name: &str) -> Vec<(u32, Picture)> {
    use tex::*;
    if i == 0 {
        return Vec::new();
    }
    let r = |rec| look_record(rec, i);
    match list {
        "cart" => vec![(r(SIDE), side_art(paint_of(name)))],
        "openWagon" => {
            let d = dye_of(name);
            vec![(r(OPEN_SIDE), open_side_art(d)), (r(TILT), tilt_art(false, d)), (r(TILT_INNER), tilt_art(true, d))]
        }
        "caravan" => {
            let p = paint_of(name).unwrap_or(paint_of("green").unwrap());
            vec![
                (r(CARAVAN_SIDE), caravan_side_art(p, name)),
                (r(CARAVAN_FRONT), caravan_end_art(false, p, name)),
                (r(CARAVAN_REAR), caravan_end_art(true, p, name)),
                (r(CARAVAN_ROOF), caravan_roof_art(Some(p))),
            ]
        }
        "walls" => vec![
            (r(ROOM_SIDE), room_side_art(name)),
            (r(ROOM_FRONT), room_end_art(false, name)),
            (r(ROOM_REAR), room_end_art(true, name)),
        ],
        "floor" => vec![(r(ROOM_FLOOR), room_floor_art(name))],
        "ceiling" => vec![(r(ROOM_CEILING), room_ceiling_art(name))],
        _ => Vec::new(),
    }
}

/// Which of the wagons' pictures have glass in them (uploaded as cut-outs), a built record or any choice's.
pub fn is_glass_record(rec: u32) -> bool {
    use tex::*;
    [CARAVAN_SIDE, CARAVAN_FRONT, ROOM_SIDE, ROOM_FRONT].contains(&(rec % LOOK_RECORD_STRIDE))
}
