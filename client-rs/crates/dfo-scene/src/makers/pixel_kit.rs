//! The pixel kit the port's small pictures are painted with (`src/world/superDungeon/sdPixelKit.js` ramp and bayer, and
//! `src/world/festivalArt.js` paintLayers): layers of shapes, each a ramp through the ordered dither or a flat colour,
//! a one-texel outline round everything, the rest clear.

use super::paint::Picture;

pub type Rgb = [u8; 3];
/// A shape's test at a texel (x, y).
pub type Hit = Box<dyn Fn(f64, f64) -> bool>;
/// A layer's light at a texel, 0 its ramp's darkest step and 1 its lightest.
pub type Light = Box<dyn Fn(f64, f64) -> f64>;

/// The outline's colour.
pub const OUTLINE: Rgb = [18, 12, 8];

/// The 4x4 Bayer matrix (render/orderedDither.js's order).
const BAYER4: [u32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// The Bayer threshold at texel (x, y), in (0, 1).
pub fn bayer(x: i32, y: i32) -> f64 {
    (BAYER4[(((y & 3) << 2) | (x & 3)) as usize] as f64 + 0.5) / 16.0
}

/// A ramp at `t` through the ordered dither at texel (x, y): always one of its steps.
pub fn ramp(r: &[Rgb], t: f64, x: i32, y: i32) -> Rgb {
    let f = t.clamp(0.0, 1.0) * (r.len() - 1) as f64;
    let i = f.floor() as usize;
    if i >= r.len() - 1 {
        return r[r.len() - 1];
    }
    r[if f - i as f64 > bayer(x, y) { i + 1 } else { i }]
}

/// A layer: where it is, its ramp and light, or its flat colour.
pub struct Layer {
    pub hit: Hit,
    pub ramp: &'static [Rgb],
    pub light: Option<Light>,
    pub flat: Option<Rgb>,
}

/// An ellipse's test, centre (cx, cy), radii (rx, ry), in texel centres.
pub fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Hit {
    Box::new(move |x, y| {
        let (u, v) = ((x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry);
        u * u + v * v <= 1.0
    })
}
/// A rectangle's test, [x0, x1) by [y0, y1).
pub fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Hit {
    Box::new(move |x, y| x >= x0 && x < x1 && y >= y0 && y < y1)
}
/// Inside both.
pub fn both(a: Hit, b: Hit) -> Hit {
    Box::new(move |x, y| a(x, y) && b(x, y))
}
/// Inside any.
pub fn any(hs: Vec<Hit>) -> Hit {
    Box::new(move |x, y| hs.iter().any(|h| h(x, y)))
}

/// paintLayers: a `w` x `h` picture from its layers, lowest first, rows top-down.
pub fn paint_layers(w: u32, h: u32, layers: &[Layer]) -> Picture {
    let (wi, hi) = (w as i32, h as i32);
    let top: Vec<Option<&Layer>> = (0..h * w)
        .map(|i| {
            let (x, y) = ((i % w) as f64, (i / w) as f64);
            layers.iter().rev().find(|l| (l.hit)(x, y))
        })
        .collect();
    let solid = |x: i32, y: i32| x >= 0 && y >= 0 && x < wi && y < hi && top[(y * wi + x) as usize].is_some();
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..hi {
        for x in 0..wi {
            let i = (y * wi + x) as usize;
            let c = match top[i] {
                Some(l) => match l.flat {
                    Some(c) => c,
                    None => ramp(l.ramp, l.light.as_ref().map_or(0.6, |f| f(x as f64, y as f64)), x, y),
                },
                None if solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1) => OUTLINE,
                None => continue,
            };
            rgba[i * 4..i * 4 + 3].copy_from_slice(&c);
            rgba[i * 4 + 3] = 255;
        }
    }
    // The JS then quantizes to the layers' own colours: every texel painted is one already, so nothing changes.
    Picture { width: w, height: h, rgba }
}
