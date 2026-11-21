//! The Grimoire dress's pieces cut from the GrimoireUI pack's pictures, ported from `src/ui/grimoireArt.js`: each
//! crop brought onto the game's grid, sharpened or clarified, made a seamless tile, torn off its board, framed, its
//! lettering lifted, and the vials cut into their pieces. The JS draws on canvases; here every step is a pure function
//! over a [`UiImage`] (RGBA, top row first). The caller decodes the pack's PNGs (`public/art/grimoire-ui/Img/*.IMG.png`)
//! and the two served files, and [`build_grimoire_art`] answers the pieces by the JS's `--grim-*` names.
//!
//! Departures: a canvas's smooth `drawImage` scale is an area-weighted resample here, the dial's outline cut is a hard
//! point-in-polygon mask (the JS's is antialiased), and the chest's sharpened doublings (`DIAL_LIFT`) are not done.

use std::collections::BTreeMap;

use dfo_js::round as js_round;
use dfo_ui::image::UiImage;

/// The pack's pictures are drawn at 3 of their pixels to one of the game's.
pub const NATIVE: u32 = 3;

/// What is done to a crop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Make {
    Tile,
    Tear,
    Plain,
    Plate,
    Pack,
    Spbk,
    Vial,
}

/// One `GRIMOIRE_CROPS` row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crop {
    pub name: &'static str,
    pub img: &'static str,
    pub bx: [u32; 4],
    pub make: Make,
    pub crisp: bool,
    pub clarity: &'static [[f64; 3]],
    pub contrast: f64,
}

const fn crop(name: &'static str, img: &'static str, bx: [u32; 4], make: Make) -> Crop {
    Crop { name, img, bx, make, crisp: true, clarity: &[], contrast: 1.0 }
}

const fn soft(c: Crop) -> Crop {
    Crop { crisp: false, ..c }
}

/// `GRIMOIRE_CROPS`, in the JS's order.
pub const GRIMOIRE_CROPS: [Crop; 20] = [
    crop("page", "TALK01I0", [576, 207, 354, 369], Make::Tile),
    crop("scroll", "LGBK00I0", [72, 93, 816, 414], Make::Tile),
    crop("wood", "INFO01I0", [0, 0, 618, 420], Make::Tile),
    crop("tear", "TALK01I0", [552, 177, 399, 420], Make::Tear),
    crop("cubby", "INVE00I0", [513, 144, 156, 117], Make::Plain),
    crop("stone", "INVE00I0", [159, 39, 312, 540], Make::Tile),
    crop("exit", "INVE00I0", [666, 534, 117, 66], Make::Plain),
    Crop {
        clarity: &[[1.0, 0.9, 7.0], [0.6, 0.45, 6.0]],
        contrast: 1.03,
        ..crop("book", "BIOG00I0", [63, 195, 777, 402], Make::Plain)
    },
    Crop {
        clarity: &[[1.0, 1.2, 7.0], [0.6, 0.6, 6.0]],
        contrast: 1.05,
        ..crop("desk", "BIOG00I0", [0, 0, 960, 600], Make::Plain)
    },
    crop("pick", "PICK00I0", [33, 33, 495, 318], Make::Plain),
    soft(crop("plate", "INVE00I0", [0, 0, 275, 28], Make::Plate)),
    soft(crop("rule", "SPBK00I0", [426, 117, 312, 7], Make::Pack)),
    soft(crop("compBox", "COMPBOX", [0, 0, 207, 51], Make::Plain)),
    soft(crop("compass", "COMPASS", [0, 0, 966, 42], Make::Plain)),
    soft(crop("spbk", "SPBK00I0", [0, 0, 777, 492], Make::Spbk)),
    crop("sideScroll", "REPR01I0", [0, 0, 390, 153], Make::Plain),
    crop("scrollMid", "PICK00I0", [120, 99, 360, 180], Make::Plain),
    soft(crop("vialFatigue", "MAIN03I0", [0, 0, 32, 256], Make::Vial)),
    soft(crop("vialHealth", "MAIN04I0", [0, 0, 32, 256], Make::Vial)),
    soft(crop("vialMagicka", "MAIN05I0", [0, 0, 32, 256], Make::Vial)),
];

fn crops() -> &'static [Crop] {
    &GRIMOIRE_CROPS
}

/// `GRIMOIRE_SIZES`: the pack pictures' own sizes.
pub const GRIMOIRE_SIZES: &[(&str, [u32; 2])] = &[
    ("TALK01I0", [960, 600]),
    ("LGBK00I0", [960, 600]),
    ("INFO01I0", [960, 600]),
    ("INVE00I0", [960, 600]),
    ("PICK00I0", [600, 384]),
    ("MAIN03I0", [32, 256]),
    ("MAIN04I0", [32, 256]),
    ("MAIN05I0", [32, 256]),
    ("COMPBOX", [207, 51]),
    ("COMPASS", [966, 42]),
    ("BIOG00I0", [960, 600]),
    ("REPR01I0", [390, 153]),
    ("SPBK00I0", [777, 492]),
    ("MAP100I0", [1200, 750]),
    ("OPTN00I0", [572, 322]),
];

pub const GRIMOIRE_WOOD_FILE: &str = "grimoire-wood.jpg";
pub const GRIMOIRE_DESK_FILE: &str = "grimoire-desk.jpg";
pub const WOOD_TILE: [u32; 2] = [100, 189];
pub const FRAME_MARGIN: u32 = 4;
pub const FRAME_BAND: u32 = 13;
pub const TEAR_LUMA: (f64, f64) = (70.0, 120.0);
pub const SHARPEN: f64 = 0.55;
/// `BOOK_SLICE`: top, bottom, outer, gutter.
pub const BOOK_SLICE: [u32; 4] = [8, 8, 8, 26];
pub const BOOK_SPINE_AT: u32 = 130;
/// `PLATE_SLICE`: top, side, bottom.
pub const PLATE_SLICE: [u32; 3] = [4, 5, 4];
pub const SEAM_FEATHER: f64 = 0.28;
pub const WIPE_BOX: [u32; 4] = [15, 3, 100, 43];

/// A wipe: the box painted over with the rows `from` reflected.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wipe {
    pub bx: [u32; 4],
    pub from: [u32; 2],
}
pub const SPBK_WIPES: [Wipe; 2] =
    [Wipe { bx: [10, 444, 340, 38], from: [404, 442] }, Wipe { bx: [400, 444, 240, 38], from: [404, 442] }];
pub const DESK_WIPES: [Wipe; 1] = [Wipe { bx: [118, 2, 86, 20], from: [22, 42] }];

/// `VIAL_CUT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VialCut {
    pub cork: u32,
    pub tube_from: u32,
    pub tube_len: u32,
    pub foot_from: u32,
    pub body_len: u32,
}
pub const VIAL_CUT: VialCut = VialCut { cork: 6, tube_from: 28, tube_len: 32, foot_from: 76, body_len: 240 };

/// `nativeSize`: a crop's size on the game's grid.
pub fn native_size(name: &str) -> Option<[u32; 2]> {
    if name == "wood" {
        return Some(WOOD_TILE);
    }
    let c = crops().iter().find(|c| c.name == name)?;
    Some([c.bx[2].div_ceil(NATIVE), c.bx[3].div_ceil(NATIVE)])
}

/// `grimoireGrid`'s scales.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid {
    pub gp: i64,
    pub gq: i64,
    pub gk: i64,
    pub gs: i64,
    pub cover: i64,
    pub fit: i64,
}

/// `grimoireGrid(w, h, dpr)`.
pub fn grimoire_grid(w: f64, h: f64, dpr: f64) -> Grid {
    let gs = js_round((w / 480.0).min(h / 300.0)).clamp(2.0, 8.0) as i64;
    let gp = js_round(3.0 * dpr).max(2.0) as i64;
    let gq = js_round(2.0 * dpr).max(1.0) as i64;
    let gk = js_round(dpr).max(1.0) as i64;
    let cover = (w / 320.0).max(h / 200.0).ceil().max(2.0) as i64;
    let fit = (w / 320.0).min(h / 200.0).floor().max(2.0) as i64;
    Grid { gp, gq, gk, gs, cover, fit }
}

/// `deskScale`.
pub fn desk_scale(w: f64, h: f64) -> f64 {
    (w / 320.0).min(h / 200.0).max(1.0)
}

/// A dial symbol's source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DialCut {
    /// An outline in the picture's pixels; `None` is the whole picture.
    Poly(Option<&'static [[f64; 2]]>),
    /// Pixel art on the game's grid: the box in game pixels and each row's spans.
    Cells([u32; 4], &'static [&'static str]),
    /// A served file of its own size.
    File(&'static str, [u32; 2]),
}

/// One `DIAL_ICONS` row: its picture, its height on the dial (CSS pixels) and its cut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dial {
    pub name: &'static str,
    pub img: &'static str,
    pub h: f64,
    pub cut: DialCut,
}

const HELM: [[f64; 2]; 33] = [
    [603.0, 6.0],
    [607.0, 6.0],
    [608.0, 11.0],
    [620.0, 12.0],
    [632.0, 14.0],
    [641.0, 19.0],
    [648.0, 27.0],
    [652.0, 36.0],
    [655.0, 46.0],
    [659.0, 56.0],
    [660.0, 75.0],
    [659.0, 95.0],
    [657.0, 108.0],
    [653.0, 121.0],
    [647.0, 132.0],
    [638.0, 142.0],
    [626.0, 150.0],
    [614.0, 155.0],
    [600.0, 155.0],
    [588.0, 149.0],
    [576.0, 141.0],
    [566.0, 131.0],
    [558.0, 121.0],
    [553.0, 111.0],
    [552.0, 95.0],
    [552.0, 52.0],
    [555.0, 42.0],
    [560.0, 32.0],
    [566.0, 24.0],
    [573.0, 18.0],
    [584.0, 14.0],
    [596.0, 12.0],
    [602.0, 11.0],
];

const BOOK_ROWS: [&str; 72] = [
    "29-30",
    "29-35 51-53",
    "28-61",
    "27-63",
    "26-65 72-83",
    "27-66 70-87",
    "26-67 68-95",
    "25-102",
    "25-103",
    "24-104",
    "24-106",
    "23-112",
    "23-112",
    "23-112",
    "22-112",
    "22-112",
    "21-112",
    "20-112",
    "20-112",
    "20-111",
    "19-109",
    "19-111",
    "18-110",
    "18-110",
    "17-109",
    "17-108",
    "17-107",
    "16-106",
    "15-105",
    "15-105",
    "14-106",
    "14-107",
    "14-107",
    "13-107",
    "13-106",
    "12-106",
    "11-106",
    "11-106",
    "11-105",
    "10-105",
    "10-104",
    "9-104",
    "8-104",
    "8-104",
    "8-104",
    "8-104",
    "6-103",
    "5-102",
    "4-102",
    "4-102",
    "3-107",
    "3-109",
    "3-110",
    "1-112",
    "1-112",
    "0-98 102-111",
    "0-99 105-109",
    "1-99",
    "3-99",
    "8-98",
    "13-97",
    "21-97",
    "27-97",
    "35-96",
    "36-96",
    "36-96",
    "43-96",
    "49-95",
    "62-95",
    "70-95",
    "77-94",
    "85-93",
];

/// `DIAL_ICONS`.
pub const DIAL_ICONS: [Dial; 4] = [
    Dial { name: "skills", img: "MAP100I0", h: 96.0, cut: DialCut::Poly(Some(&HELM)) },
    Dial { name: "magic", img: "INFO01I0", h: 0.0, cut: DialCut::Cells([207, 0, 112, 72], &BOOK_ROWS) },
    Dial { name: "map", img: "MAP100I0", h: 84.0, cut: DialCut::Poly(None) },
    Dial { name: "items", img: "", h: 80.0, cut: DialCut::File("grimoire-dial-chest.png", [130, 132]) },
];

fn dial(name: &str) -> Option<&'static Dial> {
    DIAL_ICONS.iter().find(|d| d.name == name)
}

fn size_of(img: &str) -> Option<[u32; 2]> {
    GRIMOIRE_SIZES.iter().find(|(n, _)| *n == img).map(|(_, s)| *s)
}

/// `dialIconBox`: the box a symbol is cut from, in its picture's pixels.
pub fn dial_icon_box(name: &str) -> Option<[f64; 4]> {
    let d = dial(name)?;
    Some(match d.cut {
        DialCut::File(_, [w, h]) => [0.0, 0.0, w as f64, h as f64],
        DialCut::Cells(c, _) => c.map(|v| (v * NATIVE) as f64),
        DialCut::Poly(None) => {
            let [w, h] = size_of(d.img)?;
            [0.0, 0.0, w as f64, h as f64]
        }
        DialCut::Poly(Some(p)) => {
            let x = p.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min).floor();
            let y = p.iter().map(|q| q[1]).fold(f64::INFINITY, f64::min).floor();
            let x1 = p.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max).ceil();
            let y1 = p.iter().map(|q| q[1]).fold(f64::NEG_INFINITY, f64::max).ceil();
            [x, y, x1 - x, y1 - y]
        }
    })
}

/// `dialIconSize`: `[w, h]` on the dial.
pub fn dial_icon_size(name: &str) -> Option<[f64; 2]> {
    let d = dial(name)?;
    if let DialCut::Cells(c, _) = d.cut {
        return Some([c[2] as f64, c[3] as f64]);
    }
    let [_, _, w, h] = dial_icon_box(name)?;
    Some([js_round(d.h * w / h), d.h])
}

/// `dialRows`: a cells symbol's `[from, to)` spans, row by row.
pub fn dial_rows(name: &str) -> Vec<Vec<[u32; 2]>> {
    let Some(DialCut::Cells(_, rows)) = dial(name).map(|d| d.cut) else { return Vec::new() };
    rows.iter()
        .map(|r| {
            r.split(' ')
                .filter(|s| !s.is_empty())
                .filter_map(|sp| {
                    let (a, b) = sp.split_once('-')?;
                    Some([a.parse().ok()?, b.parse().ok()?])
                })
                .collect()
        })
        .collect()
}

/// `dialArtName`.
pub fn dial_art_name(name: &str) -> String {
    let mut c = name.chars();
    c.next().map_or(String::new(), |f| format!("dial{}{}", f.to_ascii_uppercase(), c.as_str()))
}

// ── the pixel work ──

fn blank(w: u32, h: u32) -> UiImage {
    UiImage { width: w, height: h, rgba: vec![0; (w * h * 4) as usize] }
}

fn at(img: &UiImage, x: u32, y: u32) -> usize {
    ((y * img.width + x) * 4) as usize
}

fn clamp8(v: f64) -> u8 {
    js_round(v).clamp(0.0, 255.0) as u8
}

fn lum(p: &[u8]) -> f64 {
    0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64
}

/// `cut`: a box out of a picture (clear past its edge, as a canvas leaves it).
pub fn cut(src: &UiImage, [x, y, w, h]: [u32; 4]) -> UiImage {
    let mut c = blank(w, h);
    for j in 0..h {
        for i in 0..w {
            if x + i < src.width && y + j < src.height {
                let (a, b) = (at(&c, i, j), at(src, x + i, y + j));
                c.rgba[a..a + 4].copy_from_slice(&src.rgba[b..b + 4]);
            }
        }
    }
    c
}

/// `toGameGrid`: each `k` x `k` of the pack's pixels one pixel, the alpha-weighted mean.
pub fn to_game_grid(src: &UiImage, k: u32) -> UiImage {
    let (w, h) = (src.width.div_ceil(k), src.height.div_ceil(k));
    let mut c = blank(w, h);
    for y in 0..h {
        for x in 0..w {
            let (mut r, mut g, mut b, mut a, mut n) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for j in y * k..(y * k + k).min(src.height) {
                for i in x * k..(x * k + k).min(src.width) {
                    let o = at(src, i, j);
                    let al = src.rgba[o + 3] as f64;
                    r += src.rgba[o] as f64 * al;
                    g += src.rgba[o + 1] as f64 * al;
                    b += src.rgba[o + 2] as f64 * al;
                    a += al;
                    n += 1.0;
                }
            }
            let o = at(&c, x, y);
            if a > 0.0 {
                c.rgba[o] = clamp8(r / a);
                c.rgba[o + 1] = clamp8(g / a);
                c.rgba[o + 2] = clamp8(b / a);
            }
            c.rgba[o + 3] = clamp8(a / n);
        }
    }
    c
}

/// `sharpen`: an unsharp mask against the mean of the eight neighbours.
pub fn sharpen(src: &UiImage, amount: f64) -> UiImage {
    if amount <= 0.0 {
        return src.clone();
    }
    let (w, h) = (src.width as i64, src.height as i64);
    let mut c = blank(src.width, src.height);
    for y in 0..h {
        for x in 0..w {
            let o = ((y * w + x) * 4) as usize;
            for ch in 0..3 {
                let mut sum = 0.0;
                for j in -1..=1i64 {
                    for i in -1..=1i64 {
                        if i == 0 && j == 0 {
                            continue;
                        }
                        let (xx, yy) = ((x + i).clamp(0, w - 1), (y + j).clamp(0, h - 1));
                        sum += src.rgba[((yy * w + xx) * 4) as usize + ch] as f64;
                    }
                }
                let s = src.rgba[o + ch] as f64;
                c.rgba[o + ch] = clamp8(s + amount * (s - sum / 8.0));
            }
            c.rgba[o + 3] = src.rgba[o + 3];
        }
    }
    c
}

/// `gauss`: a separable blur of the RGB, edges clamped.
fn gauss(p: &[u8], w: usize, h: usize, sigma: f64) -> Vec<f64> {
    let r = ((sigma * 3.0).ceil() as i64).max(1);
    let mut k: Vec<f64> = (-r..=r).map(|i| (-((i * i) as f64) / (2.0 * sigma * sigma)).exp()).collect();
    let sum: f64 = dfo_js::sum(k.iter().copied());
    k.iter_mut().for_each(|v| *v /= sum);
    let (wi, hi) = (w as i64, h as i64);
    let mut tmp = vec![0.0; w * h * 3];
    let mut out = vec![0.0; w * h * 3];
    for y in 0..hi {
        for x in 0..wi {
            for ch in 0..3 {
                let a: f64 =
                    dfo_js::sum((-r..=r).map(|i| {
                        p[((y * wi + (x + i).clamp(0, wi - 1)) * 4) as usize + ch] as f64 * k[(i + r) as usize]
                    }));
                tmp[((y * wi + x) * 3) as usize + ch] = a;
            }
        }
    }
    for y in 0..hi {
        for x in 0..wi {
            for ch in 0..3 {
                let a: f64 = dfo_js::sum(
                    (-r..=r)
                        .map(|i| tmp[(((y + i).clamp(0, hi - 1) * wi + x) * 3) as usize + ch] * k[(i + r) as usize]),
                );
                out[((y * wi + x) * 3) as usize + ch] = a;
            }
        }
    }
    out
}

/// `clarify`: thresholded unsharp passes `[radius, amount, threshold]`, then a contrast lift round mid grey.
pub fn clarify(src: &mut UiImage, passes: &[[f64; 3]], contrast: f64) {
    let (w, h) = (src.width as usize, src.height as usize);
    let p = &mut src.rgba;
    for &[radius, amount, thr] in passes {
        let b = gauss(p, w, h, radius);
        for (i, j) in (0..p.len()).step_by(4).zip((0..).step_by(3)) {
            let d = [p[i] as f64 - b[j], p[i + 1] as f64 - b[j + 1], p[i + 2] as f64 - b[j + 2]];
            let mag = d[0].abs().max(d[1].abs()).max(d[2].abs());
            let k = if thr > 0.0 { ((mag - thr) / thr).clamp(0.0, 1.0) } else { 1.0 };
            if k == 0.0 {
                continue;
            }
            for ch in 0..3 {
                p[i + ch] = clamp8(p[i + ch] as f64 + amount * k * d[ch]);
            }
        }
    }
    if contrast != 1.0 {
        for i in (0..p.len()).step_by(4) {
            for ch in 0..3 {
                p[i + ch] = clamp8((p[i + ch] as f64 - 128.0) * contrast + 128.0);
            }
        }
    }
}

/// `wipeWith`: each box painted over with the reflected band of rows `from`, feathered into the painting.
pub fn wipe_with(src: &mut UiImage, wipes: &[Wipe]) {
    let o = src.rgba.clone();
    let w = src.width;
    for wp in wipes {
        let [x0, y0, bw, bh] = wp.bx;
        let band = wp.from[1] - wp.from[0];
        for y in y0..y0 + bh {
            let k = (y - y0) % (2 * band);
            let sy = wp.from[0] + if k < band { k } else { 2 * band - 1 - k };
            for x in x0..x0 + bw {
                let m = 1f64
                    .min((x - x0).min(x0 + bw - 1 - x) as f64 / 6.0)
                    .min((y - y0).min(y0 + bh - 1 - y) as f64 / 4.0);
                let (a, b) = (((y * w + x) * 4) as usize, ((sy * w + x) * 4) as usize);
                for ch in 0..3 {
                    src.rgba[a + ch] = clamp8(o[b + ch] as f64 * m + o[a + ch] as f64 * (1.0 - m));
                }
            }
        }
    }
}

/// `seamless`: the crop over itself shifted half a tile, fading toward its edges, so it repeats with no seam.
pub fn seamless(src: &UiImage) -> UiImage {
    let (w, h) = (src.width, src.height);
    let (hw, hh) = (w / 2, h / 2);
    let (fx, fy) = (w as f64 * SEAM_FEATHER, h as f64 * SEAM_FEATHER);
    let mut c = blank(w, h);
    for y in 0..h {
        for x in 0..w {
            let mx = (x.min(w - 1 - x) as f64 / fx).min(1.0);
            let my = (y.min(h - 1 - y) as f64 / fy).min(1.0);
            let mut m = mx * my;
            m = m * m * (3.0 - 2.0 * m);
            let (a, b) = (at(src, x, y), at(src, (x + hw) % w, (y + hh) % h));
            for ch in 0..4 {
                c.rgba[a + ch] = clamp8(src.rgba[a + ch] as f64 * m + src.rgba[b + ch] as f64 * (1.0 - m));
            }
        }
    }
    c
}

/// `tear`: brightness under the cut goes clear, over it opaque.
pub fn tear(src: &mut UiImage) {
    let cut_at = (TEAR_LUMA.0 + TEAR_LUMA.1) / 2.0;
    for p in src.rgba.chunks_exact_mut(4) {
        p[3] = if p[3] > 0 && lum(p) >= cut_at { 255 } else { 0 };
    }
}

/// Canvas source-over of one colour (straight alpha) onto a pixel.
fn blend(dst: &mut [u8], src: [f64; 4]) {
    let sa = src[3];
    let da = dst[3] as f64 / 255.0;
    let oa = sa + da * (1.0 - sa);
    if oa <= 0.0 {
        dst.copy_from_slice(&[0, 0, 0, 0]);
        return;
    }
    for ch in 0..3 {
        dst[ch] = clamp8((src[ch] * sa + dst[ch] as f64 * da * (1.0 - sa)) / oa);
    }
    dst[3] = clamp8(oa * 255.0);
}

fn fill(c: &mut UiImage, [x, y, w, h]: [u32; 4], col: [f64; 4]) {
    for j in y..(y + h).min(c.height) {
        for i in x..(x + w).min(c.width) {
            let o = at(c, i, j);
            blend(&mut c.rgba[o..o + 4], col);
        }
    }
}

/// `drawImage(src, x, y)`, source-over.
fn draw(dst: &mut UiImage, src: &UiImage, x: u32, y: u32) {
    for j in 0..src.height {
        for i in 0..src.width {
            if x + i >= dst.width || y + j >= dst.height {
                continue;
            }
            let s = at(src, i, j);
            let p = &src.rgba[s..s + 4];
            let col = [p[0] as f64, p[1] as f64, p[2] as f64, p[3] as f64 / 255.0];
            let o = at(dst, x + i, y + j);
            blend(&mut dst.rgba[o..o + 4], col);
        }
    }
}

/// `frame`: the wood board (lit top and left, shaded at the foot, outlined) with the torn page on it over a hard
/// one-pixel shadow.
pub fn frame(wood: &UiImage, page: &UiImage) -> UiImage {
    let m = FRAME_MARGIN;
    let (w, h) = (page.width + m * 2, page.height + m * 2);
    let mut c = blank(w, h);
    for y in 0..h {
        for x in 0..w {
            let (o, s) = (at(&c, x, y), at(wood, x % wood.width, y % wood.height));
            c.rgba[o..o + 4].copy_from_slice(&wood.rgba[s..s + 4]);
        }
    }
    fill(&mut c, [0, 0, w, h], [0.0, 0.0, 0.0, 0.3]);
    let lit = [255.0, 214.0, 150.0, 0.32];
    fill(&mut c, [1, 1, w - 2, 1], lit);
    fill(&mut c, [1, 1, 1, h - 2], lit);
    let dark = [0.0, 0.0, 0.0, 0.6];
    fill(&mut c, [1, h - 2, w - 2, 1], dark);
    fill(&mut c, [w - 2, 1, 1, h - 2], dark);
    let line = [18.0, 10.0, 4.0, 1.0];
    for r in [[0, 0, w, 1], [0, h - 1, w, 1], [0, 0, 1, h], [w - 1, 0, 1, h]] {
        fill(&mut c, r, line);
    }
    let mut sh = page.clone();
    for p in sh.rgba.chunks_exact_mut(4) {
        // source-in: the shadow colour where the page is, at the page's alpha times 0.6
        let a = p[3] as f64 / 255.0 * 0.6;
        p.copy_from_slice(&[10, 5, 2, clamp8(a * 255.0)]);
    }
    draw(&mut c, &sh, m + 1, m + 1);
    draw(&mut c, page, m, m);
    c
}

/// `wipe`: the side scroll's words wiped with the clean parchment (scaled nearest), its edges dithered into the scroll.
pub fn wipe(scroll: &UiImage, clean: &UiImage) -> UiImage {
    let [x, y, w, h] = WIPE_BOX;
    let mut t = blank(w, h);
    for j in 0..h {
        for i in 0..w {
            let (sx, sy) = (i * clean.width / w, j * clean.height / h);
            let (o, s) = (at(&t, i, j), at(clean, sx, sy));
            t.rgba[o..o + 3].copy_from_slice(&clean.rgba[s..s + 3]);
            let m = 1f64.min(i.min(w - 1 - i) as f64 / 4.0).min(j.min(h - 1 - j) as f64 / 2.0);
            t.rgba[o + 3] = clamp8(255.0 * m * clean.rgba[s + 3] as f64 / 255.0);
        }
    }
    let mut c = scroll.clone();
    draw(&mut c, &t, x, y);
    c
}

/// `strip`: columns `x .. x + w`.
pub fn strip(src: &UiImage, x: u32, w: u32) -> UiImage {
    cut(src, [x, 0, w, src.height])
}

/// `drain`: the glass with its liquid gone, the cork's `cork` columns kept.
pub fn drain(src: &UiImage, cork: u32, cork_at_left: bool) -> UiImage {
    let mut e = src.clone();
    for (i, p) in e.rgba.chunks_exact_mut(4).enumerate() {
        let x = i as u32 % src.width;
        if if cork_at_left { x < cork } else { x >= src.width.saturating_sub(cork) } {
            continue;
        }
        let l = lum(p);
        let (r, g, b) = (p[0] as f64, p[1] as f64, p[2] as f64);
        p[0] = clamp8(l * 0.42 + r * 0.1 + 22.0);
        p[1] = clamp8(l * 0.4 + g * 0.1 + 20.0);
        p[2] = clamp8(l * 0.4 + b * 0.1 + 22.0);
    }
    e
}

/// `turn`: a quarter turn; `cw` lays the cork (the top row) to the right, else to the left.
pub fn turn(src: &UiImage, cw: bool) -> UiImage {
    let (w, h) = (src.height, src.width);
    let mut c = blank(w, h);
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = if cw { (y, src.height - 1 - x) } else { (src.width - 1 - y, x) };
            let (o, s) = (at(&c, x, y), at(src, sx, sy));
            c.rgba[o..o + 4].copy_from_slice(&src.rgba[s..s + 4]);
        }
    }
    c
}

/// `halfTurn`.
pub fn half_turn(src: &UiImage) -> UiImage {
    let mut c = src.clone();
    for (i, p) in src.rgba.chunks_exact(4).rev().enumerate() {
        c.rgba[i * 4..i * 4 + 4].copy_from_slice(p);
    }
    c
}

fn median(mut v: Vec<u8>) -> u8 {
    v.sort_unstable();
    v[v.len() >> 1]
}

/// `tubeOf`: a seamless length of tube, each row its own median along the body, a few bubbles lifted.
pub fn tube_of(side: &UiImage) -> UiImage {
    let (x0, n, h, w) = (VIAL_CUT.tube_from, VIAL_CUT.tube_len, side.height, side.width);
    let mut c = blank(n, h);
    for y in 0..h {
        let ch: Vec<u8> =
            (0..4).map(|k| median((x0..w.min(x0 + 48)).map(|x| side.rgba[at(side, x, y) + k]).collect())).collect();
        for x in 0..n {
            let o = at(&c, x, y);
            c.rgba[o..o + 4].copy_from_slice(&ch);
        }
    }
    for (bx, by) in [(5, 3), (17, 6), (26, 4), (11, 7)] {
        if by >= h {
            continue;
        }
        let o = at(&c, bx, by);
        for k in 0..3 {
            c.rgba[o + k] = clamp8((c.rgba[o + k] as f64 * 1.25 + 14.0).min(255.0));
        }
    }
    c
}

/// `longBody`: `bodyLen` pixels of glass from shoulder to foot, each row's smoothed course with its grain laid back.
pub fn long_body(side: &UiImage) -> UiImage {
    let (x0, x1, n) = (VIAL_CUT.tube_from, VIAL_CUT.foot_from, VIAL_CUT.body_len);
    let (h, len) = (side.height, (x1 - x0) as usize);
    let mut c = blank(n, h);
    for y in 0..h {
        for ch in 0..4 {
            let row: Vec<f64> = (x0..x1).map(|x| side.rgba[at(side, x, y) + ch] as f64).collect();
            let sm: Vec<f64> = (0..len)
                .map(|i| {
                    let (a, b) = (i.saturating_sub(4), (i + 4).min(len - 1));
                    dfo_js::sum(row[a..=b].iter().copied()) / (b - a + 1) as f64
                })
                .collect();
            for xx in 0..n as usize {
                let t = xx as f64 / (n - 1) as f64 * (len - 1) as f64;
                let i = t.floor() as usize;
                let f = t - i as f64;
                let g = sm[i] * (1.0 - f) + sm[(i + 1).min(len - 1)] * f;
                let r = xx % len;
                let grain = if ch == 3 { 0.0 } else { row[r] - sm[r] };
                c.rgba[(y as usize * n as usize + xx) * 4 + ch] = clamp8(g + grain);
            }
        }
    }
    c
}

/// `vial`'s pieces by their suffix (`""`, `Empty`, `Up`, ... `UpBodyEmpty`), and the shared `cork`.
pub fn vial(src: &UiImage) -> (Vec<(&'static str, UiImage)>, UiImage) {
    let cork = js_round(src.height as f64 * 0.05).max(2.0) as u32;
    let side = turn(src, false);
    let up = turn(src, true);
    let tube = tube_of(&side);
    let empty = drain(&side, cork, true);
    let foot_len = side.width - VIAL_CUT.foot_from;
    let head = strip(&side, 0, VIAL_CUT.tube_from);
    let head_empty = strip(&empty, 0, VIAL_CUT.tube_from);
    let body = long_body(&side);
    let body_empty = long_body(&empty);
    let foot = strip(&side, VIAL_CUT.foot_from, foot_len);
    let foot_empty = strip(&empty, VIAL_CUT.foot_from, foot_len);
    let pieces = vec![
        ("UpHead", half_turn(&head)),
        ("UpHeadEmpty", half_turn(&head_empty)),
        ("UpFoot", half_turn(&foot)),
        ("UpFootEmpty", half_turn(&foot_empty)),
        ("UpBody", half_turn(&body)),
        ("UpBodyEmpty", half_turn(&body_empty)),
        ("UpEmpty", drain(&up, cork, false)),
        ("Up", up),
        ("TubeEmpty", drain(&tube, 0, true)),
        ("Tube", tube),
        ("Head", head),
        ("HeadEmpty", head_empty),
        ("Foot", foot),
        ("FootEmpty", foot_empty),
        ("Body", body),
        ("BodyEmpty", body_empty),
        ("Empty", empty),
    ];
    let cork_piece = strip(&side, 0, VIAL_CUT.cork);
    let mut all = pieces;
    all.push(("", side));
    (all, cork_piece)
}

/// `liftLetters`: inside the plate's outline, a pixel much darker than its row's wood takes the row's mean.
pub fn lift_letters(src: &mut UiImage) {
    let [t, s, b] = PLATE_SLICE;
    let (w, h) = (src.width, src.height);
    if w <= 2 * s || h <= t + b {
        return;
    }
    for y in t..h - b {
        let row: Vec<usize> = (s..w - s).map(|x| ((y * w + x) * 4) as usize).collect();
        let l = |o: usize, p: &[u8]| lum(&p[o..o + 3]);
        let mut sorted: Vec<f64> = row.iter().map(|&o| l(o, &src.rgba)).collect();
        dfo_js::sort_by(&mut sorted, |a, b| a - b);
        let med = sorted[(sorted.len() as f64 * 0.7).floor() as usize];
        let keep: Vec<usize> = row.iter().copied().filter(|&o| l(o, &src.rgba) >= med - 10.0).collect();
        let mean: Vec<f64> = (0..3)
            .map(|ch| dfo_js::sum(keep.iter().map(|&o| src.rgba[o + ch] as f64)) / keep.len().max(1) as f64)
            .collect();
        for &o in &row {
            if l(o, &src.rgba) < med - 10.0 {
                for (ch, m) in mean.iter().enumerate() {
                    src.rgba[o + ch] = clamp8(*m);
                }
            }
        }
    }
}

/// `litPlate`: the open tab, lit and warmed (its dark outline kept).
pub fn lit_plate(src: &UiImage) -> UiImage {
    let mut c = src.clone();
    for p in c.rgba.chunks_exact_mut(4) {
        if lum(p) < 30.0 {
            continue;
        }
        p[0] = clamp8((p[0] as f64 * 1.32 + 18.0).min(255.0));
        p[1] = clamp8((p[1] as f64 * 1.3 + 12.0).min(255.0));
        p[2] = clamp8((p[2] as f64 * 1.22 + 2.0).min(255.0));
    }
    c
}

/// A smooth draw at another size: the area-weighted mean of the source under each target pixel (a canvas's smooth
/// `drawImage` stand-in).
pub fn resample(src: &UiImage, w: u32, h: u32) -> UiImage {
    let mut c = blank(w.max(1), h.max(1));
    let (sx, sy) = (src.width as f64 / c.width as f64, src.height as f64 / c.height as f64);
    for y in 0..c.height {
        for x in 0..c.width {
            let (x0, x1) = (x as f64 * sx, (x + 1) as f64 * sx);
            let (y0, y1) = (y as f64 * sy, (y + 1) as f64 * sy);
            let mut acc = [0.0; 4];
            let mut wsum = 0.0;
            let mut j = y0.floor();
            while j < y1 {
                let wy = (y1.min(j + 1.0) - y0.max(j)).max(0.0);
                let mut i = x0.floor();
                while i < x1 {
                    let wx = (x1.min(i + 1.0) - x0.max(i)).max(0.0);
                    let (ii, jj) = ((i as u32).min(src.width - 1), (j as u32).min(src.height - 1));
                    let o = at(src, ii, jj);
                    let a = src.rgba[o + 3] as f64 * wx * wy;
                    for (ch, v) in acc.iter_mut().take(3).enumerate() {
                        *v += src.rgba[o + ch] as f64 * a;
                    }
                    acc[3] += a;
                    wsum += wx * wy;
                    i += 1.0;
                }
                j += 1.0;
            }
            let o = at(&c, x, y);
            if acc[3] > 0.0 {
                for ch in 0..3 {
                    c.rgba[o + ch] = clamp8(acc[ch] / acc[3]);
                }
            }
            c.rgba[o + 3] = clamp8(acc[3] / wsum.max(1e-9));
        }
    }
    c
}

fn inside(poly: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut odd = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let ([xi, yi], [xj, yj]) = (poly[i], poly[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            odd = !odd;
        }
        j = i;
    }
    odd
}

/// `dialIcon`: a symbol cut. A cells symbol on the game's grid with every pixel outside its rows cleared; any other
/// brought to `scale` and cut along its outline.
pub fn dial_icon(pic: &UiImage, name: &str, scale: f64) -> Option<UiImage> {
    let d = dial(name)?;
    let bx = dial_icon_box(name)?;
    let b = bx.map(|v| v as u32);
    if let DialCut::Cells(..) = d.cut {
        let mut p = to_game_grid(&cut(pic, b), NATIVE);
        for (y, spans) in dial_rows(name).iter().enumerate().take(p.height as usize) {
            for x in 0..p.width {
                if !spans.iter().any(|[a, e]| x >= *a && x < *e) {
                    let o = at(&p, x, y as u32);
                    p.rgba[o + 3] = 0;
                }
            }
        }
        return Some(p);
    }
    let (w, h) = (js_round(bx[2] * scale).max(1.0) as u32, js_round(bx[3] * scale).max(1.0) as u32);
    let mut p = resample(&cut(pic, b), w, h);
    if let DialCut::Poly(Some(poly)) = d.cut {
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (bx[0] + (x as f64 + 0.5) / scale, bx[1] + (y as f64 + 0.5) / scale);
                if !inside(poly, px, py) {
                    let o = at(&p, x, y);
                    p.rgba[o + 3] = 0;
                }
            }
        }
    }
    Some(p)
}

/// `buildGrimoireArt`: every piece by its `--grim-*` name. `img` answers a pack picture by name (`TALK01I0`), `file` a
/// served file (`grimoire-wood.jpg`, `grimoire-dial-chest.png`); `dpr` is the screen's density. A missing pack picture
/// answers `Err` with its name and the dress keeps its flat tones, as the JS does.
pub fn build_grimoire_art(
    img: &dyn Fn(&str) -> Option<UiImage>,
    file: &dyn Fn(&str) -> Option<UiImage>,
    dpr: f64,
) -> Result<BTreeMap<String, UiImage>, String> {
    let mut pics = BTreeMap::new();
    for name in crops().iter().map(|c| c.img).chain(DIAL_ICONS.iter().map(|d| d.img)).filter(|n| !n.is_empty()) {
        if !pics.contains_key(name) {
            pics.insert(name, img(name).ok_or_else(|| format!("grimoire art: {name}"))?);
        }
    }
    let mut out = BTreeMap::new();
    for c in crops() {
        let raw = cut(&pics[c.img], c.bx);
        let mut piece = match c.make {
            Make::Plate | Make::Spbk | Make::Pack => raw,
            _ => to_game_grid(&raw, NATIVE),
        };
        if c.name == "desk" {
            wipe_with(&mut piece, &DESK_WIPES);
        }
        if !c.clarity.is_empty() {
            clarify(&mut piece, c.clarity, c.contrast);
        } else if c.crisp && c.make != Make::Tear {
            piece = sharpen(&piece, SHARPEN);
        }
        match c.make {
            Make::Tile => {
                out.insert(c.name.to_string(), seamless(&piece));
            }
            Make::Tear => {
                tear(&mut piece);
                out.insert(c.name.to_string(), piece);
            }
            Make::Spbk => {
                wipe_with(&mut piece, &SPBK_WIPES);
                out.insert(c.name.to_string(), piece);
            }
            Make::Plate => {
                lift_letters(&mut piece);
                out.insert(format!("{}On", c.name), lit_plate(&piece));
                out.insert(c.name.to_string(), piece);
            }
            Make::Vial => {
                let (pieces, cork) = vial(&piece);
                for (suffix, p) in pieces {
                    out.insert(format!("{}{suffix}", c.name), p);
                }
                out.entry("vialCork".to_string()).or_insert(cork);
            }
            Make::Plain | Make::Pack => {
                out.insert(c.name.to_string(), piece);
            }
        }
    }
    let mut frame_wood = out["wood"].clone();
    if let Some(wood) = file(GRIMOIRE_WOOD_FILE) {
        let gpx = js_round(3.0 * dpr).max(2.0) as u32;
        out.insert("wood".into(), resample(&wood, WOOD_TILE[0] * gpx, WOOD_TILE[1] * gpx));
        frame_wood = resample(&wood, WOOD_TILE[0], WOOD_TILE[1]);
    }
    let torn = out.remove("tear").expect("the tear is a crop");
    out.insert("frame".into(), frame(&frame_wood, &torn));
    let side = wipe(&out["sideScroll"], &out["scrollMid"]);
    let rod = js_round(side.width as f64 * 0.115) as u32;
    out.insert("rodL".into(), strip(&side, 0, rod));
    out.insert("rodR".into(), strip(&side, side.width - rod, rod));
    out.insert("sideScroll".into(), side);
    let book = &out["book"];
    let (bl, br) = (strip(book, 0, BOOK_SPINE_AT), strip(book, BOOK_SPINE_AT, book.width - BOOK_SPINE_AT));
    out.insert("bookL".into(), bl);
    out.insert("bookR".into(), br);
    let dpr = dpr.clamp(1.0, 3.0);
    for d in &DIAL_ICONS {
        let ([_, _, _, bh], [_, h]) = (dial_icon_box(d.name).unwrap(), dial_icon_size(d.name).unwrap());
        let piece = match d.cut {
            DialCut::File(f, [fw, fh]) => file(f).map(|p| {
                let (w, hh) = (js_round(h * dpr * fw as f64 / fh as f64), js_round(h * dpr));
                resample(&cut(&p, [0, 0, fw, fh]), w as u32, hh as u32)
            }),
            _ => dial_icon(&pics[d.img], d.name, h * dpr / bh),
        };
        if let Some(p) = piece {
            out.insert(dial_art_name(d.name), p);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> UiImage {
        let mut c = blank(w, h);
        for y in 0..h {
            for x in 0..w {
                let o = at(&c, x, y);
                c.rgba[o..o + 4].copy_from_slice(&f(x, y));
            }
        }
        c
    }

    #[test]
    fn the_tables_answer_the_js_sizes() {
        assert_eq!(native_size("page"), Some([118, 123]));
        assert_eq!(native_size("wood"), Some(WOOD_TILE));
        assert_eq!(dial_icon_box("skills"), Some([552.0, 6.0, 108.0, 149.0]));
        assert_eq!(dial_icon_size("magic"), Some([112.0, 72.0]));
        assert_eq!(dial_rows("magic")[1], vec![[29, 35], [51, 53]]);
        assert_eq!(dial_art_name("items"), "dialItems");
        assert_eq!(grimoire_grid(1920.0, 1080.0, 1.0), Grid { gp: 3, gq: 2, gk: 1, gs: 4, cover: 6, fit: 5 });
    }

    #[test]
    fn the_grid_mean_skips_clear_pixels() {
        let src = img(3, 3, |x, _| if x == 0 { [200, 0, 0, 255] } else { [0, 0, 0, 0] });
        let g = to_game_grid(&src, 3);
        assert_eq!(g.rgba, vec![200, 0, 0, 85]);
    }

    #[test]
    fn turns_and_tears() {
        let src = img(2, 3, |x, y| [(x * 10 + y) as u8, 0, 0, 255]);
        let ccw = turn(&src, false);
        assert_eq!((ccw.width, ccw.height), (3, 2));
        // cork (row 0) to the left: the left column is the source's top row, right to left
        assert_eq!(ccw.rgba[0], 10);
        assert_eq!(turn(&src, true).rgba[0], 2);
        assert_eq!(half_turn(&half_turn(&src)), src);
        let mut t = img(2, 1, |x, _| if x == 0 { [200, 200, 200, 255] } else { [30, 30, 30, 255] });
        tear(&mut t);
        assert_eq!((t.rgba[3], t.rgba[7]), (255, 0));
    }
}
