//! src/scenes/decor/trophyArt.js: a mounted trophy's picture, a carved shield of dark wood with a brass plate, drawn in
//! code, with the beast's own front frame from the player's data set on it. Composed at runtime and uploaded under its
//! own key; nothing of ARENA2 is kept. Loading the frame (record 0, frame 0, spectral ones as the world draws them) and
//! the upload are dfo-app's.

use dfo_js::round as js_round;

/// The plaque, pixels, and the size it hangs at (m).
pub const TROPHY_W: usize = 96;
pub const TROPHY_H: usize = 120;
pub const TROPHY_M: (f64, f64) = (0.6, 0.75);
/// The wood, its rim and the plate.
pub const TROPHY_WOOD: [f64; 3] = [74.0, 44.0, 24.0];
pub const TROPHY_RIM: [f64; 3] = [138.0, 90.0, 50.0];
pub const TROPHY_BRASS: [f64; 3] = [184.0, 145.0, 58.0];
const RIM: f64 = 4.0;
/// Where the beast stands on the plaque (top-down rows), and the plate under it: x0, x1, y0, y1.
const BEAST: [usize; 4] = [8, TROPHY_W - 8, 6, 89];
const PLATE: [usize; 4] = [29, 67, 94, 103];

/// shieldHalf: the shield's half width at a row (top-down): straight sides, rounded top corners, a rounded point.
pub fn shield_half(y: f64) -> f64 {
    let half = TROPHY_W as f64 / 2.0 - 1.0;
    let r = 6.0;
    if y < r {
        return half - (r - 0f64.max(r * r - (r - y) * (r - y)).sqrt());
    }
    let knee = TROPHY_H as f64 * 0.62;
    if y < knee {
        return half;
    }
    let t = (y - knee) / (TROPHY_H as f64 - knee);
    half * 0f64.max(1.0 - t * t).sqrt()
}
/// The grain's stable noise.
fn grain(x: usize, y: usize) -> f64 {
    let a = (x as i64 * 374_761_393 + y as i64 * 668_265_263) as i32;
    let mut h = a.wrapping_mul(1_274_126_177) as u32;
    h ^= h >> 13;
    f64::from(h & 255) / 255.0
}

/// composeTrophy: `frame` (width, height, RGBA rows bottom first) fitted into the plaque's upper part, kept in aspect,
/// its feet on the box's floor. Answers TROPHY_W x TROPHY_H RGBA, rows bottom first; outside the shield is clear.
pub fn compose_trophy(frame: Option<(usize, usize, &[u8])>) -> Vec<u8> {
    let (w, h) = (TROPHY_W, TROPHY_H);
    let mut out = vec![0u8; w * h * 4];
    let mut put = |x: usize, y: usize, c: [f64; 3]| {
        let i = ((h - 1 - y) * w + x) * 4;
        out[i..i + 3].copy_from_slice(&c.map(|v| v.clamp(0.0, 255.0) as u8));
        out[i + 3] = 255;
    };
    for y in 0..h {
        let half = shield_half(y as f64);
        for x in 0..w {
            let dx = (x as f64 + 0.5 - w as f64 / 2.0).abs();
            if dx > half {
                continue;
            }
            let edge = (half - dx).min(y as f64).min((h - 1 - y) as f64);
            let g = 0.82 + 0.3 * grain(x >> 1, y) * (0.6 + 0.4 * (x as f64 * 0.35 + grain(0, y >> 2) * 3.0).sin());
            let base = if edge < RIM { TROPHY_RIM } else { TROPHY_WOOD };
            let lit = if edge < RIM && (y as f64) < h as f64 / 2.0 { 1.12 } else { 1.0 };
            put(x, y, base.map(|v| 255f64.min(js_round(v * g * lit))));
        }
    }
    let [px0, px1, py0, py1] = PLATE;
    for y in py0..py1 {
        for x in px0..px1 {
            let rim = y == py0 || y == py1 - 1 || x == px0 || x == px1 - 1;
            put(x, y, if rim { TROPHY_BRASS.map(|v| js_round(v * 0.7)) } else { TROPHY_BRASS });
        }
    }
    let Some((fw, fh, colors)) = frame.filter(|(fw, fh, c)| *fw > 0 && *fh > 0 && c.len() >= fw * fh * 4) else {
        return out;
    };
    let at = |x: usize, y_top: usize| ((fh - 1 - y_top) * fw + x) * 4;
    let (mut bx0, mut by0, mut bx1, mut by1) = (fw, fh, None::<usize>, 0);
    for y in 0..fh {
        for x in 0..fw {
            if colors[at(x, y) + 3] > 0 {
                bx0 = bx0.min(x);
                bx1 = Some(bx1.map_or(x, |b: usize| b.max(x)));
                by0 = by0.min(y);
                by1 = by1.max(y);
            }
        }
    }
    let Some(bx1) = bx1 else { return out };
    let (bw, bh) = (bx1 - bx0 + 1, by1 - by0 + 1);
    let [x0, x1, y0, y1] = BEAST;
    let s = ((x1 - x0) as f64 / bw as f64).min((y1 - y0) as f64 / bh as f64);
    let dw = 1f64.max(js_round(bw as f64 * s)) as usize;
    let dh = 1f64.max(js_round(bh as f64 * s)) as usize;
    let ox = (x0 as f64 + ((x1 - x0) as f64 - dw as f64) / 2.0).floor() as usize;
    let oy = y1 - dh;
    for y in 0..dh {
        for x in 0..dw {
            let sx = bx0 + (bw - 1).min((x as f64 / s).floor() as usize);
            let sy = by0 + (bh - 1).min((y as f64 / s).floor() as usize);
            let i = at(sx, sy);
            if colors[i + 3] > 0 {
                put(ox + x, oy + y, [colors[i], colors[i + 1], colors[i + 2]].map(f64::from));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pinned from a Node run of src/scenes/decor/trophyArt.js composeTrophy (testdata/trophy_art.mjs) over a made-up beast.
    #[test]
    fn matches_the_js() {
        let doc: serde_json::Value = serde_json::from_str(include_str!("testdata/trophy_art.json")).unwrap();
        let hex = |s: &str| {
            (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect::<Vec<u8>>()
        };
        let (fw, fh) = (doc["fw"].as_u64().unwrap() as usize, doc["fh"].as_u64().unwrap() as usize);
        let frame = hex(doc["frame"].as_str().unwrap());
        assert!(compose_trophy(Some((fw, fh, &frame))) == hex(doc["with"].as_str().unwrap()));
        assert!(compose_trophy(None) == hex(doc["bare"].as_str().unwrap()));
    }
}
