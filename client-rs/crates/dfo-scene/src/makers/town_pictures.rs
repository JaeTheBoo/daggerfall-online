//! The town stand-ins' own pictures (`src/world/townPictures.js`): the regions' and the Eight's tapestries and banners,
//! the decorative hangings, the rugs and a potted plant's leaves, painted from numbers under their own archive. Rows
//! top-down, opaque. The Daggerfall look (src/world/dfLook.js, the palette snap) is the texture door's, applied after.

use super::js::{atan2, cos, hypot, round, sin, PI};
use super::paint::{rng, Picture};

/// TOWN_PICTURE_ARCHIVE.
pub const TOWN_PICTURE_ARCHIVE: u32 = 38202;

type Rgb = [u8; 3];

const GOLD: Rgb = [214, 168, 58];
const GOLD_DARK: Rgb = [150, 110, 34];
const SILVER: Rgb = [196, 200, 206];
const WHITE: Rgb = [228, 224, 210];
const BLACK: Rgb = [34, 30, 28];
const RED: Rgb = [150, 34, 30];
const RED_DARK: Rgb = [96, 22, 22];
const BLUE: Rgb = [44, 70, 140];
const BLUE_DARK: Rgb = [26, 40, 86];
const SKY: Rgb = [98, 140, 196];
const GREEN: Rgb = [46, 104, 52];
const GREEN_DARK: Rgb = [28, 66, 34];
const PURPLE: Rgb = [92, 44, 108];
const PURPLE_DARK: Rgb = [58, 26, 70];
const ORANGE: Rgb = [186, 96, 36];
const BROWN: Rgb = [104, 70, 40];
const BROWN_DARK: Rgb = [66, 44, 26];
const PINK: Rgb = [196, 110, 140];
const GREY: Rgb = [110, 110, 116];
const TEAL: Rgb = [40, 108, 112];
const CREAM: Rgb = [214, 196, 152];
const WINE: Rgb = [110, 30, 52];

/// A picture being painted, top-down RGBA, opaque.
struct Canvas {
    w: i32,
    h: i32,
    data: Vec<u8>,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Self {
        Canvas { w, h, data: vec![0; (w * h * 4) as usize] }
    }
    fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        self.data[i..i + 3].copy_from_slice(&c);
        self.data[i + 3] = 255;
    }
    fn fill(&mut self, c: Rgb) {
        self.rect(0, 0, self.w - 1, self.h - 1, c);
    }
    fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, c);
            }
        }
    }
    /// Every pixel whose centre `inside(u, v)` answers, u and v in -1..1 across the box.
    fn shape(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb, inside: impl Fn(f64, f64) -> bool) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                let u = ((x as f64 + 0.5 - x0 as f64) / (x1 - x0 + 1) as f64) * 2.0 - 1.0;
                let v = ((y as f64 + 0.5 - y0 as f64) / (y1 - y0 + 1) as f64) * 2.0 - 1.0;
                if inside(u, v) {
                    self.set(x, y, c);
                }
            }
        }
    }
    /// The weave: every pixel a little darker or lighter, the weft rows a shade deeper.
    fn weave(&mut self, seed: u32, amount: f64) {
        let mut rnd = rng(seed);
        for y in 0..self.h {
            for x in 0..self.w {
                let i = ((y * self.w + x) * 4) as usize;
                let d = round((rnd() - 0.5) * amount) as i32 - if y & 1 != 0 { 6 } else { 0 }
                    + if (x + y) & 3 == 0 { 3 } else { 0 };
                for k in 0..3 {
                    self.data[i + k] = (self.data[i + k] as i32 + d).clamp(0, 255) as u8;
                }
            }
        }
    }
    fn picture(self) -> Picture {
        Picture { width: self.w as u32, height: self.h as u32, rgba: self.data }
    }
}

/// The signs, each `(u, v) -> inside` with u right and v down, both -1..1.
#[derive(Clone, Copy)]
enum Sign {
    Hourglass,
    Wheel,
    Rose,
    Book,
    Wings,
    Coin,
    Heart,
    Shield,
    Lozenge,
    Sun,
    Crescent,
    Tower,
    Star,
    Saltire,
}

/// A five-pointed star, point up: even-odd over its ten corners.
fn star_polygon(u: f64, v: f64) -> bool {
    let star: Vec<[f64; 2]> = (0..10)
        .map(|k| {
            let a = -PI / 2.0 + (k as f64 * PI) / 5.0;
            let r = if k % 2 == 1 { 0.38 } else { 0.92 };
            [cos(a) * r, sin(a) * r]
        })
        .collect();
    let mut inside = false;
    let mut j = star.len() - 1;
    for i in 0..star.len() {
        let ([xi, yi], [xj, yj]) = (star[i], star[j]);
        if (yi > v) != (yj > v) && u < ((xj - xi) * (v - yi)) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn inside(sign: Sign, u: f64, v: f64) -> bool {
    match sign {
        Sign::Hourglass => u.abs() <= v.abs() * 0.85 + 0.08 && v.abs() < 0.92,
        Sign::Wheel => {
            let r = hypot(&[u, v]);
            (r > 0.62 && r < 0.86) || (r < 0.86 && (u.abs() < 0.1 || v.abs() < 0.1))
        }
        Sign::Rose => {
            let (r, a) = (hypot(&[u, v]), atan2(v, u));
            r < 0.32 + 0.38 * cos(a * 2.5).abs() && r < 0.8
        }
        Sign::Book => v.abs() < 0.55 && u.abs() < 0.9 && u.abs() > 0.07 && v > -0.55 + u.abs() * 0.12,
        Sign::Wings => {
            let a = u.abs();
            (a < 0.95 && v > -0.75 + (1.0 - a) * 0.55 && v < -0.45 + (1.0 - a) * 0.75)
                || (a < 0.13 && v > -0.4 && v < 0.55)
                || (a < 0.3 && v > 0.45 && v < 0.8 && a < (v - 0.45) * 0.9)
        }
        Sign::Coin => {
            let r = hypot(&[u, v]);
            r < 0.8 && !(r > 0.5 && r < 0.62) && !(u.abs() < 0.12 && v.abs() < 0.3 && r < 0.5)
        }
        Sign::Heart => {
            let (x, y) = (u * 1.1, -v * 1.1 + 0.25);
            libm::pow(x * x + y * y - 0.5, 3.0) - x * x * libm::pow(y, 3.0) < 0.0
        }
        Sign::Shield => {
            let in_shield = u.abs() < 0.75 && v > -0.8 && (v < 0.2 || u.abs() < 0.75 * (1.0 - (v - 0.2) / 0.7));
            in_shield && !(u.abs() < 0.13 || (v + 0.25).abs() < 0.12)
        }
        Sign::Lozenge => u.abs() + v.abs() < 0.8,
        Sign::Sun => {
            let (r, a) = (hypot(&[u, v]), atan2(v, u));
            r < 0.42 || (r < 0.88 && cos(a * 8.0) > 0.55)
        }
        Sign::Crescent => hypot(&[u, v]) < 0.8 && hypot(&[u - 0.32, v + 0.12]) > 0.62,
        Sign::Tower => {
            (u.abs() < 0.46 && v > -0.45 && v < 0.85)
                || (v > -0.8 && v <= -0.45 && u.abs() < 0.66 && ((u + 0.66) / 0.26).floor() % 2.0 == 0.0)
        }
        Sign::Star => star_polygon(u, v),
        Sign::Saltire => (u - v).abs() < 0.26 || (u + v).abs() < 0.26,
    }
}

/// A heraldic set: its field, border, sign and ink.
#[derive(Clone, Copy)]
struct Arms {
    field: Rgb,
    border: Rgb,
    sign: Sign,
    ink: Rgb,
}

/// A tapestry: a woven field, a patterned border, the two bands and a sign in the middle (over its shadow in `ink2`).
fn tapestry(a: Arms, ink2: Option<Rgb>, seed: u32) -> Picture {
    let (w, h) = (32, 48);
    let mut c = Canvas::new(w, h);
    c.fill(a.field);
    c.rect(0, 0, w - 1, 1, a.border);
    c.rect(0, h - 2, w - 1, h - 1, a.border);
    c.rect(0, 0, 1, h - 1, a.border);
    c.rect(w - 2, 0, w - 1, h - 1, a.border);
    let mut i = 2;
    while i < w.max(h) {
        // the border's running dots (every tapestry the table makes wears the 'dots' pattern)
        c.set(i, 0, a.field);
        c.set(i, h - 1, a.field);
        c.set(0, i, a.field);
        c.set(w - 1, i, a.field);
        i += 4;
    }
    c.rect(3, 4, w - 4, 5, a.border);
    c.rect(3, h - 6, w - 4, h - 5, a.border);
    let cx0 = round(w as f64 * 0.18) as i32;
    let cx1 = round(w as f64 * 0.82) as i32 - 1;
    let cy0 = round(h as f64 * 0.26) as i32;
    let cy1 = cy0 + (cx1 - cx0);
    if let Some(ink2) = ink2 {
        c.shape(cx0 - 1, cy0 - 1, cx1 + 1, cy1 + 1, ink2, |u, v| inside(a.sign, u, v));
    }
    c.shape(cx0, cy0, cx1, cy1, a.ink, |u, v| inside(a.sign, u, v));
    c.weave(seed, 14.0);
    c.picture()
}

/// A banner: narrow and long, the sign high on it, a band and a lozenge under it.
fn banner(a: Arms, seed: u32) -> Picture {
    let (w, h) = (24, 64);
    let mut c = Canvas::new(w, h);
    c.fill(a.field);
    c.rect(0, 0, w - 1, 2, a.border);
    c.rect(0, 0, 1, h - 1, a.border);
    c.rect(w - 2, 0, w - 1, h - 1, a.border);
    c.shape(3, 9, w - 4, 9 + (w - 8), a.ink, |u, v| inside(a.sign, u, v));
    c.rect(2, 34, w - 3, 35, a.border);
    c.shape(5, 40, w - 6, 40 + (w - 12), a.ink, |u, v| inside(Sign::Lozenge, u, v));
    c.weave(seed, 14.0);
    c.picture()
}

/// A decorative hanging's all-over motif.
#[derive(Clone, Copy)]
enum Motif {
    Diamonds,
    Checks,
    Stripes,
    Vines,
    Weave,
}

/// A decorative hanging's colours and motif.
#[derive(Clone, Copy)]
struct Decor {
    field: Rgb,
    a: Rgb,
    b: Rgb,
    motif: Motif,
}

/// A decorative tapestry: an all-over pattern in two colours and a medallion with a star.
fn patterned(d: Decor, seed: u32, w: i32, h: i32) -> Picture {
    let mut c = Canvas::new(w, h);
    c.fill(d.field);
    for y in 0..h {
        for x in 0..w {
            let on = match d.motif {
                Motif::Diamonds => ((x % 8) as f64 - 3.5).abs() + ((y % 8) as f64 - 3.5).abs() < 2.6,
                Motif::Checks => ((x >> 2) + (y >> 2)) & 1 == 0,
                Motif::Stripes => (y >> 2) % 3 == 0,
                Motif::Vines => (x + round(sin(y as f64 / 2.5) * 2.0) as i32) % 6 == 0 || (y % 9 == 0 && x % 6 < 3),
                Motif::Weave => (x * 3 + y * 5) % 11 < 2,
            };
            if on {
                c.set(x, y, d.a);
            }
        }
    }
    c.rect(0, 0, w - 1, 1, d.b);
    c.rect(0, h - 2, w - 1, h - 1, d.b);
    c.rect(0, 0, 1, h - 1, d.b);
    c.rect(w - 2, 0, w - 1, h - 1, d.b);
    let (wf, hf) = (w as f64, h as f64);
    let (x0, y0) = (round(wf * 0.25) as i32, round(hf * 0.3) as i32);
    let (x1, y1) = (round(wf * 0.75) as i32 - 1, round(hf * 0.3) as i32 + round(wf * 0.5) as i32 - 1);
    c.shape(x0, y0, x1, y1, d.b, |u, v| hypot(&[u, v]) < 0.95);
    c.shape(x0, y0, x1, y1, d.field, |u, v| hypot(&[u, v]) < 0.7);
    c.shape(x0, y0, x1, y1, d.a, |u, v| inside(Sign::Star, u, v));
    c.weave(seed, 14.0);
    c.picture()
}

/// A rug: a field, a broad border, a lozenge medallion, fringe at the two ends.
fn rug(field: Rgb, border: Rgb, a: Rgb, seed: u32) -> Picture {
    let (w, h) = (48, 32);
    let mut c = Canvas::new(w, h);
    c.fill(field);
    c.rect(2, 2, w - 3, 4, border);
    c.rect(2, h - 5, w - 3, h - 3, border);
    c.rect(2, 2, 4, h - 3, border);
    c.rect(w - 5, 2, w - 3, h - 3, border);
    for x in (6..w - 6).step_by(3) {
        c.set(x, 3, a);
        c.set(x, h - 4, a);
    }
    let loz = |u: f64, v: f64| inside(Sign::Lozenge, u, v);
    c.shape(12, 7, w - 13, h - 8, a, loz);
    c.shape(16, 10, w - 17, h - 11, border, loz);
    c.shape(20, 12, w - 21, h - 13, field, loz);
    for y in (0..h).step_by(2) {
        c.set(0, y, CREAM);
        c.set(w - 1, y, CREAM);
    }
    c.weave(seed, 18.0);
    c.picture()
}

/// Leaves: a potted plant's green, mottled.
fn foliage(seed: u32) -> Picture {
    let mut c = Canvas::new(16, 16);
    let mut rnd = rng(seed);
    for y in 0..16 {
        for x in 0..16 {
            let t = rnd();
            c.set(
                x,
                y,
                if t < 0.3 {
                    GREEN_DARK
                } else if t < 0.8 {
                    GREEN
                } else {
                    [86, 142, 70]
                },
            );
        }
    }
    c.picture()
}

/// The regions' arms (the port's own: Daggerfall paints no region a banner).
const REGION: [(&str, Arms); 5] = [
    ("Glenpoint", Arms { field: GREEN, border: GOLD, sign: Sign::Tower, ink: GOLD }),
    ("Totambu", Arms { field: ORANGE, border: BLACK, sign: Sign::Sun, ink: BLACK }),
    ("Lainlyn", Arms { field: BLUE, border: WHITE, sign: Sign::Crescent, ink: WHITE }),
    ("Santaki", Arms { field: RED, border: GOLD, sign: Sign::Saltire, ink: GOLD }),
    ("Abibon-Gora", Arms { field: PURPLE, border: SILVER, sign: Sign::Star, ink: SILVER }),
];
/// The Eight's arms, in their order.
const DIVINE: [(&str, Arms); 8] = [
    ("Akatosh", Arms { field: BLUE_DARK, border: GOLD, sign: Sign::Hourglass, ink: GOLD }),
    ("Arkay", Arms { field: BLACK, border: SILVER, sign: Sign::Wheel, ink: WHITE }),
    ("Dibella", Arms { field: GREEN_DARK, border: PINK, sign: Sign::Rose, ink: PINK }),
    ("Julianos", Arms { field: PURPLE_DARK, border: WHITE, sign: Sign::Book, ink: WHITE }),
    ("Kynareth", Arms { field: SKY, border: WHITE, sign: Sign::Wings, ink: WHITE }),
    ("Zenithar", Arms { field: BROWN_DARK, border: GOLD, sign: Sign::Coin, ink: GOLD }),
    ("Mara", Arms { field: CREAM, border: RED, sign: Sign::Heart, ink: RED }),
    ("Stendarr", Arms { field: RED_DARK, border: SILVER, sign: Sign::Shield, ink: SILVER }),
];
const fn decor(field: Rgb, a: Rgb, b: Rgb, motif: Motif) -> Decor {
    Decor { field, a, b, motif }
}
const DECOR: [Decor; 14] = [
    decor(WINE, GOLD, GOLD_DARK, Motif::Diamonds),
    decor(BLUE_DARK, SKY, SILVER, Motif::Checks),
    decor(GREEN_DARK, GREEN, GOLD, Motif::Vines),
    decor(BROWN_DARK, ORANGE, CREAM, Motif::Stripes),
    decor(PURPLE_DARK, PINK, GOLD, Motif::Diamonds),
    decor(TEAL, CREAM, BROWN_DARK, Motif::Weave),
    decor(RED_DARK, ORANGE, GOLD, Motif::Vines),
    decor(BLACK, RED, GOLD, Motif::Checks),
    decor(BLUE, WHITE, GOLD, Motif::Stripes),
    decor(CREAM, WINE, BROWN, Motif::Diamonds),
    decor(GREY, BLUE_DARK, SILVER, Motif::Weave),
    decor(GREEN, CREAM, BROWN_DARK, Motif::Checks),
    decor(ORANGE, BROWN_DARK, RED_DARK, Motif::Vines),
    decor(WINE, PINK, CREAM, Motif::Stripes),
];
const RUGS: [[Rgb; 3]; 4] =
    [[RED_DARK, BLUE_DARK, GOLD], [BLUE_DARK, WINE, CREAM], [BROWN, CREAM, RED_DARK], [GREEN_DARK, BROWN_DARK, GOLD]];

/// The archive's record count.
pub const TOWN_PICTURE_COUNT: u32 = 48;

/// A record's name and picture (TOWN_PICTURES): 0-4 the regions' tapestries, 5-9 their banners, 10-17 the Eight's
/// tapestries, 18-25 their banners, 26-39 the decorative hangings, 40-43 the rugs, 44 leaves, 45-47 small hangings.
pub fn town_picture(record: u32) -> Option<(String, Picture)> {
    let k = record as usize;
    Some(match record {
        0..=4 => (format!("tapestry of {}", REGION[k].0), tapestry(REGION[k].1, None, 101 + record)),
        5..=9 => (format!("banner of {}", REGION[k - 5].0), banner(REGION[k - 5].1, 201 + record - 5)),
        10..=17 => {
            let (god, a) = DIVINE[k - 10];
            (format!("tapestry of {god}"), tapestry(a, Some(BLACK), 301 + record - 10))
        }
        18..=25 => (format!("banner of {}", DIVINE[k - 18].0), banner(DIVINE[k - 18].1, 401 + record - 18)),
        26..=39 => (format!("decorative tapestry {}", k - 25), patterned(DECOR[k - 26], 501 + record - 26, 32, 48)),
        40..=43 => {
            let [field, border, a] = RUGS[k - 40];
            (format!("rug {}", k - 39), rug(field, border, a, 601 + record - 40))
        }
        44 => ("leaves".to_string(), foliage(701)),
        45..=47 => (format!("small hanging {}", k - 44), patterned(DECOR[k - 45], 801 + record - 45, 16, 24)),
        _ => return None,
    })
}
