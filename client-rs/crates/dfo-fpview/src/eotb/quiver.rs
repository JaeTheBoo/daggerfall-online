//! A bow's quiver on an Eye Of The Beholder sprite's back (src/player/eyeOfTheBeholder/eotbQuiver.js): it hangs with
//! the bow, stays while the bow is drawn, and holds arrows while its wearer has them. The tube is painted here; the
//! arrows are the Arrow's own picture stood upright (holster.rs upright_weapon_picture). Loading the arrow's picture
//! and uploading the two quivers are the host's.

use super::holster::{figure, HangSpec, Upright};
use dfo_mw::jsmath::js_round;

/// SHORT_BOW_TEMPLATE and LONG_BOW_TEMPLATE.
pub const QUIVER_BOWS: [i32; 2] = [129, 130];
/// The Arrow: the picture the quiver's arrows are.
pub const QUIVER_ARROW_TEMPLATE: i32 = 131;

/// Does this weapon (its template) carry a quiver?
pub fn quiver_rides_with(template: Option<i32>) -> bool {
    template.is_some_and(|t| QUIVER_BOWS.contains(&t))
}

/// The quiver's hang: steeper than the bow, its mouth higher, nearer the body, a step toward the body's right.
pub const BACK_QUIVER: HangSpec =
    HangSpec { tilt: 18.0 * std::f64::consts::PI / 180.0, back: 0.12, clear: 0.01, over: 0.3, nudge: 0.03, side: 0.08 };
/// The tube in the sprites' texels: width, height, and how far the fletching stands over it.
pub const QUIVER_TUBE_W: usize = 5;
pub const QUIVER_TUBE_H: usize = 28;
pub const QUIVER_TUBE_RISE: usize = 8;
/// The leather: the tube, the rim at its mouth, the strap band and the base.
pub const LEATHER_BODY: [f64; 3] = [104.0, 66.0, 36.0];
pub const LEATHER_RIM: [f64; 3] = [150.0, 108.0, 64.0];
pub const LEATHER_BAND: [f64; 3] = [62.0, 40.0, 24.0];
const SHADE: [f64; 5] = [0.6, 0.85, 1.0, 0.8, 0.55];
const ARROW_COLS: [i64; 3] = [1, 2, 3];
const ARROW_LIFTS: [usize; 3] = [0, 2, 1];

/// The quiver's picture: the tube, and with `full` three arrows standing out of its mouth. As upright_weapon_picture's
/// answer: color32 RGBA, row 0 the bottom, `mirror` the columns reversed, the quad in metres.
pub fn quiver_picture(arrow: Option<&Upright>, full: bool) -> Upright {
    let arrows = arrow.filter(|a| full && a.width > 0 && a.height > 0);
    let (tw, th) = (QUIVER_TUBE_W, QUIVER_TUBE_H);
    let lift_max = *ARROW_LIFTS.iter().max().unwrap();
    let (w, h) = (tw, th + if arrows.is_some() { QUIVER_TUBE_RISE + lift_max } else { 0 });
    let mut out = vec![0u8; w * h * 4];
    let mut mirror = vec![0u8; w * h * 4];
    let mut put = |x: i64, y: i64, c: [u8; 3]| {
        if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        out[(y * w + x) * 4..][..4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        mirror[(y * w + (w - 1 - x)) * 4..][..4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    };
    if let Some(a) = arrows {
        for (i, &col) in ARROW_COLS.iter().enumerate() {
            let top = (th + QUIVER_TUBE_RISE + ARROW_LIFTS[i]) as i64;
            let x0 = col - (a.width / 2) as i64;
            for ay in 0..a.height {
                let y = top - a.height as i64 + ay as i64;
                if y < th as i64 {
                    continue;
                }
                for ax in 0..a.width {
                    let q = (ay * a.width + ax) * 4;
                    if a.colors[q + 3] > 127 {
                        put(x0 + ax as i64, y, [a.colors[q], a.colors[q + 1], a.colors[q + 2]]);
                    }
                }
            }
        }
    }
    let band = js_round(th as f64 * 0.62) as usize;
    for y in 0..th {
        let c = if y >= th - 2 {
            LEATHER_RIM
        } else if y == 0 || y == band {
            LEATHER_BAND
        } else {
            LEATHER_BODY
        };
        for (x, s) in SHADE.iter().enumerate().take(w) {
            let k = |i: usize| js_round(c[i] * s) as u8;
            put(x as i64, y as i64, [k(0), k(1), k(2)]);
        }
    }
    Upright { width: w, height: h, colors: out, mirror, w: w as f64 * figure::MPP, h: h as f64 * figure::MPP }
}

/// The renderer's archive a quiver is uploaded under (record 0 as drawn, 1 mirrored).
pub fn quiver_art_archive(full: bool) -> &'static str {
    if full {
        "eotb-quiver:arrows"
    } else {
        "eotb-quiver:empty"
    }
}
