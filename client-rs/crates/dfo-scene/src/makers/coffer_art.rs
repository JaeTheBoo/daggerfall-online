//! The Aurum coffer's pictures (`src/world/aurumCofferArt.js`): a dark oak chest bound in gold, the Aurum coin's sun on
//! its lock plate, shut and full or open and empty, painted on the pixel kit.

use super::paint::Picture;
use super::pixel_kit::{any, both, ellipse, paint_layers, rect, Hit, Layer, Light, Rgb};

/// AURUM_COFFER_ARCHIVE and its two records.
pub const AURUM_COFFER_ARCHIVE: u32 = 38351;
pub const COFFER_SHUT_ART: u32 = 0;
pub const COFFER_OPEN_ART: u32 = 1;
/// The pictures' sizes, texels: shut 33 x 24, open 33 x 32.
pub const COFFER_SHUT_SIZE: [u32; 2] = [33, 24];
pub const COFFER_OPEN_SIZE: [u32; 2] = [33, 32];

// the ramps, darkest first
const OAK: &[Rgb] = &[[34, 20, 12], [58, 34, 18], [86, 54, 28], [116, 76, 40], [142, 98, 54]];
const GOLD: &[Rgb] = &[[92, 56, 12], [146, 98, 24], [200, 148, 42], [238, 198, 86], [255, 238, 164]];
const SUN: &[Rgb] = &[[255, 206, 84], [255, 236, 168], [255, 252, 232]];
const HOLLOW: &[Rgb] = &[[10, 6, 4], [24, 14, 8], [40, 26, 14]];
/// The middle column: the picture mirrors about it.
const MID: f64 = 16.0;

/// The light from the top-left over a box: 1 at its top-left, 0 at its bottom-right, times `k`.
fn lit(x0: f64, y0: f64, w: f64, h: f64, k: f64) -> impl Fn(f64, f64) -> f64 {
    move |x, y| ((1.0 - ((x - x0) / w) * 0.4 - ((y - y0) / h) * 0.6) * k).clamp(0.0, 1.0)
}
/// The wood's grain: a darker texel now and then along a plank.
fn grain(x: f64, y: f64) -> f64 {
    if (x * 7.0 + y * 3.0) % 11.0 == 0.0 {
        0.25
    } else {
        0.0
    }
}
/// The two gold straps, over whatever they bind.
fn straps(over: Hit) -> Hit {
    both(any(vec![rect(5.0, 0.0, 8.0, 99.0), rect(25.0, 0.0, 28.0, 99.0)]), over)
}

fn layer(hit: Hit, ramp: &'static [Rgb], light: impl Fn(f64, f64) -> f64 + 'static) -> Layer {
    Layer { hit, ramp, light: Some(Box::new(light) as Light), flat: None }
}
fn hit(f: impl Fn(f64, f64) -> bool + 'static) -> Hit {
    Box::new(f)
}

/// The body, its top at row `y0` and its feet at `y0 + 12`: oak planks, the straps and corners, the plinth and the
/// lock plate (the Aurum coin, the sun's eight rays about a white heart).
fn body_layers(y0: f64) -> Vec<Layer> {
    let boxed = || rect(1.0, y0, 32.0, y0 + 10.0);
    let corners = both(any(vec![rect(1.0, y0 + 7.0, 4.0, y0 + 10.0), rect(29.0, y0 + 7.0, 32.0, y0 + 10.0)]), boxed());
    let seams = both(hit(move |_, y| y == y0 + 3.0 || y == y0 + 7.0), boxed());
    let cy = y0 + 5.0;
    let d2 = move |x: f64, y: f64| (x - MID) * (x - MID) + (y - cy) * (y - cy);
    let rays = move |x: f64, y: f64| (x == MID && (y - cy).abs() <= 3.0) || (y == cy && (x - MID).abs() <= 3.0);
    let diagonals = move |x: f64, y: f64| (x - MID).abs() == 2.0 && (y - cy).abs() == 2.0;
    let wood = lit(1.0, y0, 31.0, 10.0, 0.8);
    vec![
        layer(boxed(), OAK, move |x, y| wood(x, y) - grain(x, y)),
        layer(seams, OAK, |_, _| 0.05),
        layer(any(vec![straps(boxed()), corners]), GOLD, lit(1.0, y0, 31.0, 10.0, 1.05)),
        layer(rect(0.0, y0 + 10.0, 33.0, y0 + 12.0), GOLD, |x, _| 0.62 - x / 90.0),
        Layer { hit: hit(move |x, y| d2(x, y) <= 20.25), ramp: GOLD, light: None, flat: Some(GOLD[0]) },
        layer(hit(move |x, y| d2(x, y) <= 12.25), GOLD, move |x, y| 0.5 - (x - MID + y - cy) / 16.0),
        layer(hit(diagonals), SUN, |_, _| 0.5),
        layer(hit(rays), SUN, |_, _| 0.5),
        layer(hit(move |x, y| d2(x, y) == 1.0), SUN, |_, _| 1.0),
        layer(hit(move |x, y| x == MID && y == cy), SUN, |_, _| 1.0),
    ]
}

/// The coffer shut: a barrel lid of oak under the two straps, a gold rim, a hasp down to the coin, a glint on the lid.
pub fn coffer_shut_art() -> Picture {
    let [w, h] = COFFER_SHUT_SIZE;
    let lid = || both(ellipse(16.5, 11.0, 15.5, 10.5), rect(1.0, 0.0, 32.0, 10.0));
    let slats = both(hit(|x, _| x == 12.0 || x == 20.0), lid());
    let glint = hit(|x, y| (x == 10.0 && (2.0..=4.0).contains(&y)) || (y == 3.0 && (9.0..=11.0).contains(&x)));
    let wood = lit(1.0, 1.0, 31.0, 10.0, 1.1);
    let mut layers = body_layers(12.0);
    layers.extend([
        layer(lid(), OAK, move |x, y| wood(x, y) - grain(x, y)),
        layer(slats, OAK, |_, _| 0.1),
        layer(straps(lid()), GOLD, lit(1.0, 1.0, 31.0, 10.0, 1.15)),
        layer(rect(1.0, 10.0, 32.0, 12.0), GOLD, |x, _| 0.82 - x / 60.0),
        layer(rect(15.0, 11.0, 18.0, 13.0), GOLD, |_, _| 0.55),
        layer(glint, SUN, |_, _| 1.0),
    ]);
    paint_layers(w, h, &layers)
}

/// The coffer open and empty: the lid thrown back, its inside in shadow, the box's mouth dark to its floor, the body
/// below as it stood shut.
pub fn coffer_open_art() -> Picture {
    let [w, h] = COFFER_OPEN_SIZE;
    let lid = both(ellipse(16.5, 11.0, 14.5, 11.0), rect(2.0, 0.0, 31.0, 11.0));
    let lid_in = both(ellipse(16.5, 11.0, 13.0, 9.6), rect(3.0, 0.0, 30.0, 11.0));
    let rivets = hit(|x, y| (x == 6.0 || x == 26.0) && (y == 4.0 || y == 8.0));
    let floor_seams = both(hit(|_, y| y == 16.0), rect(3.0, 14.0, 30.0, 18.0));
    let sides = hit(|x, y| (11.0..18.0).contains(&y) && (x == 1.0 || x == 2.0 || x == 30.0 || x == 31.0));
    let mut layers = vec![
        layer(lid, GOLD, |x, y| 0.55 - x / 80.0 - y / 60.0),
        layer(lid_in, OAK, |x, y| 0.42 - y / 40.0 - grain(x, y)),
        layer(rivets, GOLD, |_, _| 0.6),
        layer(rect(1.0, 11.0, 32.0, 20.0), HOLLOW, |_, y| 0.35 + (y - 14.0) / 10.0),
        layer(rect(3.0, 11.0, 30.0, 14.0), OAK, |x, y| 0.55 - (y - 11.0) / 8.0 - grain(x, y)),
        layer(floor_seams, HOLLOW, |_, _| 0.0),
        layer(sides, OAK, |x, _| if x < MID { 0.28 } else { 0.1 }),
        layer(rect(1.0, 18.0, 32.0, 20.0), GOLD, |x, _| 0.85 - x / 60.0),
    ];
    layers.extend(body_layers(20.0));
    paint_layers(w, h, &layers)
}

/// A record's picture.
pub fn coffer_art(record: u32) -> Option<Picture> {
    match record {
        COFFER_SHUT_ART => Some(coffer_shut_art()),
        COFFER_OPEN_ART => Some(coffer_open_art()),
        _ => None,
    }
}
