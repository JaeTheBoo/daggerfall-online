//! src/world/festivalArt.js: the Witches' Festival's own pictures, painted in code through the Hour's paint box
//! ([`crate::sd::pixel_kit`]): each layer a ramp through the ordered dither, the light from the top-left, a one-texel
//! dark outline round everything and every texel forced into the picture's own ramps at the end.
//!
//! One pseudo-archive, [`FESTIVAL_ARCHIVE`], a record each picture ([`festival_painters`]). The offering at a door is a
//! supplied PNG (`public/art/hearth-offering.png`, [`OFFERING_ART`]); the app loads it as any other picture file.

use crate::makers::js::{cos, hypot, sin, PI};
use crate::sd::pixel_kit::{image, palette_of, put, quantize, ramp, Img, Rgb};

/// The festival's archive: a block of nine, its records the pictures below (the rest held).
pub const FESTIVAL_ARCHIVE: u32 = 38291;
pub const ART_CAKE: u32 = 0;
pub const ART_OFFERING_ICON: u32 = 1;
pub const ART_OFFERING: u32 = 2;
pub const ART_TURNIP: u32 = 3;
pub const ART_EFFIGY: u32 = 4;
pub const ART_WARD_STAFF: u32 = 5;

/// The offering as it stands at a door: the owner's own picture, its pixels unchanged. `scale` is
/// TextureFile.getScale's (256ths): -85 stands it 29 x 68 texels. `lantern_y` is the lantern's glow, texels from the top.
pub struct OfferingArt {
    pub file: &'static str,
    pub width: usize,
    pub height: usize,
    pub scale: (i32, i32),
    pub lantern_y: u32,
}
pub const OFFERING_ART: OfferingArt =
    OfferingArt { file: "art/hearth-offering.png", width: 43, height: 101, scale: (-85, -85), lantern_y: 23 };

// the ramps, darkest first
const CAKE: &[Rgb] = &[[70, 36, 16], [112, 62, 26], [158, 98, 42], [196, 136, 64], [226, 178, 102]];
const ICING: &[Rgb] = &[[176, 160, 132], [222, 210, 182], [246, 240, 222]];
const SPICE: &[Rgb] = &[[46, 24, 12]];
const CLAY: &[Rgb] = &[[64, 28, 16], [104, 46, 24], [146, 70, 36], [184, 100, 56]];
const TALLOW: &[Rgb] = &[[150, 132, 96], [204, 188, 146], [236, 226, 192]];
const FLAME: &[Rgb] = &[[200, 74, 18], [242, 142, 34], [255, 214, 92], [255, 246, 196]];
const WOOD: &[Rgb] = &[[40, 26, 14], [74, 48, 26], [108, 74, 40], [140, 100, 58]];
const TURNIP: &[Rgb] = &[[84, 52, 92], [138, 96, 138], [196, 168, 186], [232, 220, 214]];
const LEAF: &[Rgb] = &[[28, 52, 22], [52, 88, 34], [86, 124, 48]];
const STRAW: &[Rgb] = &[[96, 70, 26], [146, 112, 44], [192, 156, 70], [226, 198, 112]];
const CLOTH: &[Rgb] = &[[28, 20, 40], [52, 36, 68], [78, 56, 96]];
const BONE: &[Rgb] = &[[120, 112, 96], [176, 168, 146], [222, 216, 196]];
const WITCHFIRE: &[Rgb] = &[[30, 96, 40], [64, 168, 64], [146, 226, 108], [214, 250, 176]];
const OUTLINE: Rgb = [18, 12, 8];

type Hit = Box<dyn Fn(f64, f64) -> bool>;
type Light = Box<dyn Fn(f64, f64) -> f64>;

/// One layer: where it lies, its ramp and its light (0.6 when it has none).
pub struct Layer {
    hit: Hit,
    ramp: &'static [Rgb],
    light: Option<Light>,
}

fn layer(
    hit: impl Fn(f64, f64) -> bool + 'static,
    ramp: &'static [Rgb],
    light: impl Fn(f64, f64) -> f64 + 'static,
) -> Layer {
    Layer { hit: Box::new(hit), ramp, light: Some(Box::new(light)) }
}

fn unlit(hit: impl Fn(f64, f64) -> bool + 'static, ramp: &'static [Rgb]) -> Layer {
    Layer { hit: Box::new(hit), ramp, light: None }
}

/// An ellipse's test, centre (cx, cy), radii (rx, ry), in texel centres.
fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> impl Fn(f64, f64) -> bool + Clone {
    move |x, y| {
        let (a, b) = ((x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry);
        a * a + b * b <= 1.0
    }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> impl Fn(f64, f64) -> bool + Clone {
    move |x, y| x >= x0 && x < x1 && y >= y0 && y < y1
}

/// The light from the top-left over a shape's own box: 1 at its top-left, 0 at its bottom-right.
fn lit_over(x0: f64, y0: f64, w: f64, h: f64, k: f64) -> impl Fn(f64, f64) -> f64 + Clone {
    move |x, y| (1.0 - (((x - x0) / w) * 0.45 + ((y - y0) / h) * 0.55) * k).clamp(0.0, 1.0)
}

/// src/world/festivalArt.js paintLayers: a `w` x `h` picture from its layers, lowest first; a one-texel outline round everything,
/// the rest clear; every opaque texel in the layers' colours.
pub fn paint_layers(w: usize, h: usize, layers: &[Layer]) -> Img {
    let mut img = image(w, h);
    let mut top: Vec<Option<&Layer>> = vec![None; w * h];
    for y in 0..h {
        for x in 0..w {
            for l in layers {
                if (l.hit)(x as f64, y as f64) {
                    top[y * w + x] = Some(l);
                }
            }
        }
    }
    let solid =
        |x: i64, y: i64| x >= 0 && y >= 0 && x < w as i64 && y < h as i64 && top[y as usize * w + x as usize].is_some();
    for y in 0..h {
        for x in 0..w {
            if let Some(l) = top[y * w + x] {
                let (fx, fy) = (x as f64, y as f64);
                put(&mut img, fx, fy, ramp(l.ramp, l.light.as_ref().map_or(0.6, |f| f(fx, fy)), fx, fy));
            }
        }
    }
    let mut lined = vec![false; w * h];
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            if !solid(x, y) && (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1)) {
                lined[y as usize * w + x as usize] = true;
                put(&mut img, x as f64, y as f64, OUTLINE);
            }
        }
    }
    // the layers' ramps once each, in order (the JS's Set of the ramps), then the outline
    let mut ramps: Vec<&[Rgb]> = Vec::new();
    for l in layers {
        if !ramps.iter().any(|r| std::ptr::eq(*r, l.ramp)) {
            ramps.push(l.ramp);
        }
    }
    ramps.push(std::slice::from_ref(&OUTLINE));
    quantize(&mut img, &palette_of(&ramps));
    // quantize forces every texel's colour, the clear ones' too: clear them whole again
    for i in 0..w * h {
        if top[i].is_none() && !lined[i] {
            img.colors[i * 4..i * 4 + 4].fill(0);
        }
    }
    img
}

/// THE SOUL CAKE (24 x 18): a domed spiced cake, its side a band darker, a cross of white icing over its top, spice
/// flecked through it.
pub fn soul_cake_art() -> Img {
    let top = ellipse(12.0, 7.5, 10.5, 5.2);
    let (r, t) = (rect(1.5, 7.0, 22.5, 14.0), top.clone());
    let side = move |x, y| r(x, y) && !t(x, y);
    let base = ellipse(12.0, 13.5, 10.5, 3.6);
    let t = top.clone();
    let cross = move |x: f64, y: f64| t(x, y) && ((x + 0.5 - 12.0).abs() < 1.2 || (y + 0.5 - 7.5).abs() < 0.8);
    let (t, c) = (top.clone(), cross.clone());
    let fleck = move |x: f64, y: f64| t(x, y) && !c(x, y) && (x as i64 * 7 + y as i64 * 13) % 17 == 0;
    paint_layers(
        24,
        18,
        &[
            layer(move |x, y| side(x, y) || base(x, y), CAKE, |x, _| 0.35 - x / 80.0),
            layer(top, CAKE, lit_over(2.0, 2.0, 20.0, 11.0, 1.1)),
            layer(cross, ICING, lit_over(2.0, 2.0, 20.0, 11.0, 1.0)),
            unlit(fleck, SPICE),
        ],
    )
}

#[derive(Clone, Copy)]
struct Dome {
    x: f64,
    y: f64,
    rx: f64,
    ry: f64,
}

impl Dome {
    fn has(&self, x: f64, y: f64) -> bool {
        let (a, b) = ((x + 0.5 - self.x) / self.rx, (y + 0.5 - self.y) / self.ry);
        a * a + b * b <= 1.0
    }
}

/// src/world/festivalArt.js heaped: a clay bowl heaped with three Soul Cakes, centred (cx, cy), radii (rx, ry):
/// (cakes, crosses, seams, bowl, rim).
fn heaped(cx: f64, cy: f64, rx: f64, ry: f64) -> (Hit, Hit, Hit, Hit, Hit) {
    let k = rx / 11.0;
    let domes: [Dome; 3] = [[-5.2, -2.6, 3.8, 3.0], [0.6, -3.6, 4.2, 3.4], [5.8, -2.2, 3.6, 2.8]]
        .map(|[dx, dy, a, b]| Dome { x: cx + dx * k, y: cy + dy * k, rx: a * k, ry: b * k });
    let cakes = move |x: f64, y: f64| y < cy && domes.iter().any(|d| d.has(x, y));
    let gaps = move |x: f64, y: f64| {
        y < cy && domes.iter().filter(|d| d.has(x, y) || d.has(x - 1.0, y) || d.has(x + 1.0, y)).count() > 1
    };
    let crosses = move |x: f64, y: f64| {
        y < cy
            && domes.iter().any(|d| {
                d.has(x, y)
                    && (((x + 0.5 - d.x).abs() < 0.6 && (y + 0.5 - d.y).abs() < d.ry * 0.6)
                        || ((y + 0.5 - d.y).abs() < 0.6 && (x + 0.5 - d.x).abs() < d.rx * 0.55))
            })
    };
    let (e, r) = (ellipse(cx, cy, rx, ry), rect(0.0, cy - 0.5, 999.0, 999.0));
    let bowl = move |x, y| e(x, y) && r(x, y);
    let (o, i) = (ellipse(cx, cy - 0.5, rx, 2.2 * k), ellipse(cx, cy - 0.8, rx - 1.8 * k, 1.4 * k));
    let rim = move |x, y| o(x, y) && !i(x, y);
    (Box::new(cakes), Box::new(crosses), Box::new(gaps), Box::new(bowl), Box::new(rim))
}

/// THE HEARTH OFFERING'S ITEM PICTURE (28 x 24): a clay bowl heaped with three cakes, a tallow candle lit at its rim.
pub fn offering_icon_art() -> Img {
    let (cakes, crosses, gaps, bowl, rim) = heaped(13.0, 15.0, 11.0, 7.0);
    paint_layers(
        28,
        24,
        &[
            layer(rect(23.0, 6.0, 26.0, 15.0), TALLOW, |x, _| 1.0 - (x - 23.0) / 3.0),
            unlit(rect(24.0, 4.0, 25.0, 6.0), SPICE),
            layer(ellipse(24.5, 3.0, 1.8, 2.8), FLAME, |_, y| 1.0 - y / 6.0),
            layer(bowl, CLAY, lit_over(2.0, 14.0, 22.0, 9.0, 1.2)),
            layer(cakes, CAKE, lit_over(4.0, 7.0, 20.0, 9.0, 1.0)),
            layer(gaps, CAKE, |_, _| 0.0),
            layer(crosses, ICING, |_, _| 0.8),
            layer(rim, CLAY, |_, _| 0.95),
        ],
    )
}

/// A TURNIP LANTERN (24 x 26): a pale turnip hollowed and carved, a face of tallow light, its leaves still on.
pub fn turnip_art() -> Img {
    let (bulb, re, rr) = (ellipse(12.0, 15.5, 10.0, 9.5), ellipse(12.0, 24.5, 2.2, 2.4), rect(0.0, 23.0, 24.0, 26.0));
    let leaves = |x: f64, y: f64| {
        y < 8.0
            && ((x + 0.5 - (12.0 - (8.0 - y) * 0.7)).abs() < 1.1
                || (x + 0.5 - 12.0).abs() < 1.0
                || (x + 0.5 - (12.0 + (8.0 - y) * 0.8)).abs() < 1.1)
    };
    let eyes = |x: f64, y: f64| {
        (11.0..14.0).contains(&y)
            && (((6.0..10.0).contains(&x) && y - 11.0 <= x - 6.0)
                || ((14.0..18.0).contains(&x) && y - 11.0 <= 17.0 - x))
    };
    let mouth = |x: f64, y: f64| {
        (17.0..21.0).contains(&y)
            && (6.0..18.0).contains(&x)
            && (y < 19.0 || x as i64 % 3 != 0)
            && (x + 0.5 - 12.0).abs() < 6.5 - (y - 17.0) * 0.8
    };
    paint_layers(
        24,
        26,
        &[
            layer(leaves, LEAF, |x, _| 0.7 - x / 40.0),
            layer(move |x, y| bulb(x, y) || (re(x, y) && rr(x, y)), TURNIP, lit_over(2.0, 6.0, 20.0, 19.0, 1.1)),
            layer(
                move |x, y| eyes(x, y) || mouth(x, y),
                FLAME,
                |x, y| 0.95 - (x - 12.0).abs() / 22.0 - (y - 11.0) / 40.0,
            ),
        ],
    )
}

/// A STRAW EFFIGY (32 x 64): a cross of poles, a body of bound straw belted with cord, arms of straw, a round straw head
/// under a dark hood.
pub fn effigy_art() -> Img {
    let arms = |x: f64, y: f64| (18.0..23.0).contains(&y) && (2.0..30.0).contains(&x);
    let body = |x: f64, y: f64| (17.0..46.0).contains(&y) && (x + 0.5 - 16.0).abs() < 4.5 + (y - 17.0) * 0.12;
    let skirt = |x: f64, y: f64| {
        (40.0..50.0).contains(&y) && (x + 0.5 - 16.0).abs() < 6.0 + (y - 40.0) * 0.25 && (y < 48.0 || x as i64 % 2 == 0)
    };
    let he = ellipse(16.0, 10.0, 6.4, 6.4);
    let hood = move |x: f64, y: f64| he(x, y) && (y < 10.0 || (x + 0.5 - 16.0).abs() > 3.6);
    let belt = move |x: f64, y: f64| (y == 33.0 || y == 34.0) && body(x, y);
    let strands = |x: f64, y: f64| (x as i64 * 5 + y as i64 * 3) % 7 == 0;
    let lit = lit_over(2.0, 17.0, 28.0, 33.0, 1.0);
    paint_layers(
        32,
        64,
        &[
            layer(rect(15.0, 8.0, 17.0, 64.0), WOOD, |x, _| if x == 15.0 { 0.8 } else { 0.3 }),
            layer(
                move |x, y| arms(x, y) || body(x, y) || skirt(x, y),
                STRAW,
                move |x, y| lit(x, y) - if strands(x, y) { 0.3 } else { 0.0 },
            ),
            layer(belt, CLOTH, |_, _| 0.5),
            layer(ellipse(16.0, 11.0, 5.2, 5.6), STRAW, lit_over(11.0, 5.0, 10.0, 11.0, 1.0)),
            layer(hood, CLOTH, lit_over(9.0, 3.0, 14.0, 14.0, 1.0)),
            // two stitched eyes and a stitched mouth, in the hood's dark cord
            layer(
                |x, y| {
                    (y == 10.0 && (x == 13.0 || x == 18.0))
                        || (y == 13.0 && (14.0..=17.0).contains(&x) && x as i64 % 2 == 0)
                },
                CLOTH,
                |_, _| 0.0,
            ),
        ],
    )
}

/// A WARD-STAFF (24 x 56): a staff driven into the ground, a star of bound twigs on its head and a small skull of bone
/// hung under it, a green witchfire caught in the star's heart.
pub fn ward_staff_art() -> Img {
    let twig = |x: f64, y: f64, ax: f64, ay: f64, bx: f64, by: f64| {
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x + 0.5 - ax) * dx + (y + 0.5 - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        hypot(&[x + 0.5 - (ax + dx * t), y + 0.5 - (ay + dy * t)]) < 0.95
    };
    // a five-pointed star round (12, 9.5), radius 9: its points, every second joined
    let p: [[f64; 2]; 5] = std::array::from_fn(|i| {
        let a = -PI / 2.0 + (i as f64 * 2.0 * PI) / 5.0;
        [12.0 + cos(a) * 9.0, 9.5 + sin(a) * 9.0]
    });
    let star = move |x: f64, y: f64| {
        (0..5).any(|i| {
            let (a, b) = (p[i], p[(i + 2) % 5]);
            twig(x, y, a[0], a[1], b[0], b[1])
        })
    };
    let (skull, jaw) = (ellipse(12.0, 24.5, 3.0, 2.6), rect(10.0, 26.0, 14.0, 28.0));
    paint_layers(
        24,
        56,
        &[
            layer(rect(11.0, 20.0, 13.0, 56.0), WOOD, |x, _| if x == 11.0 { 0.8 } else { 0.3 }),
            layer(star, WOOD, |_, y| 0.75 - y / 40.0),
            layer(ellipse(12.0, 10.0, 2.4, 2.4), WITCHFIRE, |x, y| 1.0 - hypot(&[x - 12.0, y - 10.0]) / 3.2),
            layer(rect(12.0, 19.0, 13.0, 22.0), CLOTH, |_, _| 0.6),
            layer(move |x, y| skull(x, y) || jaw(x, y), BONE, lit_over(9.0, 22.0, 6.0, 6.0, 1.0)),
            unlit(|x, y| (x == 10.0 || x == 13.0) && y == 24.0, SPICE),
        ],
    )
}

/// src/world/festivalArt.js FESTIVAL_PAINTERS: every painted picture by its record, in record order.
pub fn festival_painters() -> [(u32, fn() -> Img); 5] {
    [
        (ART_CAKE, soul_cake_art),
        (ART_OFFERING_ICON, offering_icon_art),
        (ART_TURNIP, turnip_art),
        (ART_EFFIGY, effigy_art),
        (ART_WARD_STAFF, ward_staff_art),
    ]
}
