//! A mount look painted on the horse (src/systems/horse/mountPaint.js): each look is a ramp of its own colours laid
//! by the art's own light, so the art's shading stays, and its marks follow the horse's shape ([`mount_anatomy`]):
//! the edge (the ghost's rim, the plates' seams), the legs (the fire, the dissolve, the joints) and the belly's hem.

use dfo_mw::jsmath::js_round;

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp01((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}

/// JS's `x | 0`.
fn int32(x: f64) -> i32 {
    (x.trunc() % 4294967296.0) as i64 as u32 as i32
}

/// A pixel's own [0, 1) for a seed.
fn hash_at(x: f64, y: f64, s: f64) -> f64 {
    let mut h = int32(x)
        .wrapping_mul(374761393)
        .wrapping_add(int32(y).wrapping_mul(668265263))
        .wrapping_add(int32(s).wrapping_mul(0x27d4eb2f));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    f64::from((h ^ ((h as u32) >> 16) as i32) as u32) / 4294967296.0
}

/// Smooth value noise [0, 1).
fn vnoise(x: f64, y: f64, s: f64) -> f64 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = hash_at(ix, iy, s);
    let b = hash_at(ix + 1.0, iy, s);
    let c = hash_at(ix, iy + 1.0, s);
    let d = hash_at(ix + 1.0, iy + 1.0, s);
    a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy
}

/// The 4x4 ordered dither: a dissolve that reads as drawn, never as noise.
fn bayer(x: f64, y: f64) -> f64 {
    const B: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let k = B[((int32(y) & 3) * 4 + (int32(x) & 3)) as usize];
    (f64::from(k) + 0.5) / 16.0
}

type Ramp = &'static [[u8; 3]];

/// The looks' ramps, dark to light (sRGB).
pub mod ramps {
    use super::Ramp;
    pub const SPECTRAL: Ramp = &[[14, 24, 42], [40, 66, 98], [92, 136, 172], [170, 214, 236], [238, 251, 255]];
    pub const SPECTRAL_MANE: Ramp = &[[10, 20, 40], [30, 62, 104], [96, 160, 214], [210, 244, 255]];
    pub const DAWNFIRE: Ramp = &[[92, 40, 6], [176, 96, 18], [234, 164, 44], [255, 218, 108], [255, 248, 218]];
    pub const FIRE: Ramp = &[[96, 12, 0], [200, 58, 8], [255, 140, 30], [255, 214, 104], [255, 250, 226]];
    pub const OBSIDIAN: Ramp = &[[4, 3, 5], [14, 10, 14], [30, 24, 32], [58, 52, 66], [112, 108, 128]];
    pub const EMBER: Ramp = &[[70, 6, 2], [168, 24, 8], [255, 80, 24], [255, 168, 72]];
    pub const BURNING: Ramp = &[[24, 4, 2], [110, 14, 4], [220, 54, 12], [255, 136, 40], [255, 214, 120]];
    pub const BRASS: Ramp = &[[40, 21, 6], [104, 62, 18], [174, 120, 40], [226, 184, 98], [255, 241, 196]];
    pub const STEEL: Ramp = &[[12, 14, 17], [38, 44, 52], [80, 90, 102], [150, 162, 176]];
    pub const AETHER: Ramp = &[[20, 96, 200], [70, 180, 255], [190, 240, 255], [250, 255, 255]];
}
use ramps::*;

/// How far in from the silhouette's edge a pixel's distance is counted, px.
pub const EDGE_MAX: u8 = 8;
/// A leg: a run narrower than this share of the hide's width, lower than this share of its height.
pub const LEG_RUN: f64 = 0.16;
pub const LEG_FROM: f64 = 0.42;
/// How high over the hooves the ghost's legs dissolve and the charger's burn (shares of the hide's height).
pub const GHOST_LEGS: f64 = 0.34;
pub const FIRE_LEGS: f64 = 0.3;
/// The automaton's heart: its height, how far in from the chest's front and its radius.
pub const HEART_UP: f64 = 0.6;
pub const HEART_IN: f64 = 0.07;
pub const HEART_R: f64 = 0.036;

fn ramp_into(out: &mut [u8], o: usize, ramp: Ramp, t: f64) {
    let n = ramp.len() - 1;
    let x = clamp01(t) * n as f64;
    let i = (n - 1).min(x.floor() as usize);
    let f = x - i as f64;
    let (a, b) = (ramp[i], ramp[i + 1]);
    for c in 0..3 {
        out[o + c] = js_round(f64::from(a[c]) + (f64::from(b[c]) - f64::from(a[c])) * f) as u8;
    }
}

fn mix_into(out: &mut [u8], o: usize, col: [u8; 3], k: f64) {
    let q = clamp01(k);
    for c in 0..3 {
        let v = f64::from(out[o + c]);
        out[o + c] = js_round(v + (f64::from(col[c]) - v) * q) as u8;
    }
}

/// A pixel's light, its brightest channel.
pub fn light_of(r: u8, g: u8, b: u8) -> f64 {
    f64::from(r.max(g).max(b)) / 255.0
}

/// The horse's shape in a picture, per pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct Anatomy {
    /// Distance in from the nearest see-through pixel (1 on the silhouette) up to EDGE_MAX.
    pub edge: Vec<u8>,
    /// 1 in a narrow run under the body.
    pub leg: Vec<u8>,
    /// 1 on the body's lowest pixels, over a leg or the air.
    pub hem: Vec<u8>,
    /// A point's distance off the hide: 1 an outline, more a mane's or a tail's strand.
    pub far: Vec<u8>,
    /// The hide's light, its 5th and 95th share.
    pub lo: f64,
    pub hi: f64,
}

/// mountAnatomy: `src` RGBA, `hide_at` the hide's pixels, `points` the outline/mane/tail pixels, `down(i)` a pixel's
/// depth under the hide's top, `dir` the rows' step toward the hooves (1 or -1).
#[allow(clippy::too_many_arguments)]
pub fn mount_anatomy(
    src: &[u8],
    w: usize,
    h: usize,
    hide_at: &[usize],
    points: &[usize],
    down: impl Fn(usize) -> f64,
    hide_w: f64,
    hide_h: f64,
    dir: i64,
) -> Anatomy {
    let n = w * h;
    let solid = |i: usize| src[i * 4 + 3] > 0;
    let mut edge: Vec<u8> = (0..n).map(|i| if solid(i) { EDGE_MAX } else { 0 }).collect();
    let (mut leg, mut hem, mut hide_set) = (vec![0u8; n], vec![0u8; n], vec![0u8; n]);
    // The distance in, Chebyshev, in two passes.
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if edge[i] == 0 {
                continue;
            }
            let mut d = edge[i];
            if x > 0 {
                d = d.min(edge[i - 1] + 1);
            }
            if y > 0 {
                d = d.min(edge[i - w] + 1);
                if x > 0 {
                    d = d.min(edge[i - w - 1] + 1);
                }
                if x < w - 1 {
                    d = d.min(edge[i - w + 1] + 1);
                }
            }
            edge[i] = d;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            if edge[i] == 0 {
                continue;
            }
            let mut d = edge[i];
            if x < w - 1 {
                d = d.min(edge[i + 1] + 1);
            }
            if y < h - 1 {
                d = d.min(edge[i + w] + 1);
                if x < w - 1 {
                    d = d.min(edge[i + w + 1] + 1);
                }
                if x > 0 {
                    d = d.min(edge[i + w - 1] + 1);
                }
            }
            edge[i] = d;
        }
    }
    // The legs: narrow runs under the body.
    let mut horse = vec![0u8; n];
    for &i in hide_at {
        horse[i] = 1;
        hide_set[i] = 1;
    }
    for &i in points {
        horse[i] = 1;
    }
    let (narrow, below) = ((LEG_RUN * hide_w).max(3.0), LEG_FROM * hide_h);
    for y in 0..h {
        let mut x = 0;
        while x < w {
            if !solid(y * w + x) {
                x += 1;
                continue;
            }
            let mut e = x;
            while e < w && solid(y * w + e) {
                e += 1;
            }
            if ((e - x) as f64) < narrow {
                for k in x..e {
                    let i = y * w + k;
                    if horse[i] != 0 && down(i) > below {
                        leg[i] = 1;
                    }
                }
            }
            x = e;
        }
    }
    // The hem: the body's lowest pixels, a leg or the air within two rows under them.
    for i in 0..n {
        if horse[i] == 0 || leg[i] != 0 || down(i) < 0.3 * hide_h {
            continue;
        }
        let y = (i / w) as i64;
        for k in 1..=2 {
            let yy = y + dir * k;
            if yy < 0 || yy >= h as i64 {
                break;
            }
            let q = yy as usize * w + i % w;
            if leg[q] != 0 || !solid(q) {
                hem[i] = 1;
                break;
            }
        }
    }
    // A point's distance off the hide, Chebyshev, to 255.
    let mut far = vec![0u8; n];
    let mut queue: Vec<usize> = hide_at.to_vec();
    let mut k = 0;
    while k < queue.len() {
        let i = queue[k];
        k += 1;
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        let d = if hide_set[i] != 0 { 0 } else { far[i] };
        if d == 255 {
            continue;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (xx, yy) = (x + dx, y + dy);
                if (dx == 0 && dy == 0) || xx < 0 || xx >= w as i64 || yy < 0 || yy >= h as i64 {
                    continue;
                }
                let q = yy as usize * w + xx as usize;
                if horse[q] != 0 && far[q] == 0 && hide_set[q] == 0 {
                    far[q] = d + 1;
                    queue.push(q);
                }
            }
        }
    }
    let mut lights: Vec<f64> = hide_at.iter().map(|&i| light_of(src[i * 4], src[i * 4 + 1], src[i * 4 + 2])).collect();
    dfo_js::sort_by(&mut lights, |a, b| a - b);
    let m = lights.len() as f64;
    let lo = if lights.is_empty() { 0.0 } else { lights[(m * 0.05).floor() as usize] };
    let hi = if lights.is_empty() { 1.0 } else { lights[(m * 0.95).floor() as usize] };
    Anatomy { edge, leg, hem, far, lo, hi: hi.max(lo + 0.05) }
}

/// The five views every horse sprite is drawn in: front, front three-quarter, side, back three-quarter, back.
pub const VIEW_FRONT: i32 = 0;
pub const VIEW_SIDE: i32 = 2;
pub const VIEW_BACK: i32 = 4;

/// mountFacing: `face` -1 the head to the left, 1 to the right, 0 seen from the front or behind; `heart` [x, y,
/// radius], NaN where no chest is seen. `view` None reads the tail alone (a tall picture is its front or back).
#[allow(clippy::too_many_arguments)]
pub fn mount_facing(
    an: &Anatomy,
    w: usize,
    hide_at: &[usize],
    points: &[usize],
    down: impl Fn(usize) -> f64,
    hide_w: f64,
    hide_h: f64,
    view: Option<i32>,
) -> (i32, [f64; 3]) {
    let mut face = 0;
    if view != Some(VIEW_FRONT) && view != Some(VIEW_BACK) && !(view.is_none() && hide_w < 0.75 * hide_h) {
        let (mut left, mut right) = (0, 0);
        let (mut x0, mut x1) = (w as f64, -1.0f64);
        for &i in hide_at {
            let x = (i % w) as f64;
            x0 = x0.min(x);
            x1 = x1.max(x);
        }
        for &i in points {
            let x = (i % w) as f64;
            if an.far[i] < 2 || down(i) > 0.75 * hide_h {
                continue;
            }
            if x > x1 - 0.12 * hide_w {
                right += 1;
            } else if x < x0 + 0.12 * hide_w {
                left += 1;
            }
        }
        face = if right > 2 * left + 3 {
            -1
        } else if left > 2 * right + 3 {
            1
        } else {
            0
        };
    }
    let chest = face != 0 && view.is_none_or(|v| v < 3);
    let (mut cx, mut cy, mut lx, mut hx, mut at) = (f64::NAN, f64::NAN, w as f64, -1.0f64, 0.0);
    let heart_down = (1.0 - HEART_UP) * hide_h;
    for &i in hide_at.iter().take_while(|_| chest) {
        if an.leg[i] != 0 || (down(i) - heart_down).abs() >= 0.5 {
            continue;
        }
        let x = (i % w) as f64;
        at = (i / w) as f64;
        lx = lx.min(x);
        hx = hx.max(x);
    }
    if hx >= 0.0 {
        let r = (HEART_IN * hide_w).max(3.0);
        cx = if face < 0 { lx + r } else { hx - r };
        cy = at;
    }
    (face, [cx, cy, (HEART_R * hide_w).max(2.0)])
}

/// One pixel's place for the painters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MountPixel {
    /// Its light on the hide's scale, 0 dark to 1 light.
    pub t: f64,
    /// Its height over the hooves, a share of the hide's.
    pub up: f64,
    /// Its place along the hide: 0 the back, 1 the front where the head is.
    pub ur: f64,
    pub edge: f64,
    pub leg: bool,
    pub hem: bool,
    pub far: f64,
    /// Its distance from the automaton's heart, the heart's radius 1.
    pub heart: f64,
    pub px: f64,
    pub py: f64,
    pub seed: f64,
    /// Hooves are drawn.
    pub legs: bool,
    /// The picture has no silhouette (the 3D horse, lit by the world): no rim.
    pub flat: bool,
    pub face: i32,
}

fn rim_of(p: &MountPixel) -> f64 {
    if p.flat {
        0.0
    } else if p.edge <= 1.0 {
        1.0
    } else if p.edge == 2.0 {
        0.3
    } else {
        0.0
    }
}

/// A hide pixel in its look (`out` at `o`, already its coat). Answers its alpha: 255, or 0 where the ghost's legs
/// dissolve.
pub fn paint_mount_hide(out: &mut [u8], o: usize, look: &str, p: &MountPixel) -> u8 {
    let s = f64::from(int32(p.seed));
    let rim = rim_of(p);
    match look {
        "spectral" => {
            let mist = vnoise(p.px * 0.09 + p.py * 0.03, p.py * 0.07, s + 31.0) - 0.5;
            ramp_into(out, o, SPECTRAL, 0.2 + 0.74 * p.t + 0.22 * mist);
            mix_into(out, o, [214, 244, 255], 0.6 * rim);
            if !p.flat && hash_at(p.px, p.py, s + 35.0) < 0.012 {
                mix_into(out, o, [250, 255, 255], 0.75);
            }
            if p.legs && p.leg && p.up < GHOST_LEGS {
                let fade = 1.0 - p.up / GHOST_LEGS;
                let ragged = 0.22 * (vnoise(p.px * 0.5, p.py * 0.12, s + 33.0) - 0.5);
                if !p.flat && bayer(p.px, p.py) < fade * 1.05 + ragged - 0.12 {
                    return 0;
                }
                mix_into(out, o, [196, 236, 255], (if p.flat { 0.8 } else { 0.5 }) * fade);
            }
        }
        "dawnfire" => {
            let sheen = 0.16 * smooth(0.55, 0.9, vnoise(p.px * 0.08 + p.py * 0.05, p.py * 0.05, s + 41.0));
            ramp_into(out, o, DAWNFIRE, 0.1 + 0.82 * p.t + sheen);
            mix_into(out, o, [255, 244, 200], 0.4 * rim);
            if p.legs && p.leg {
                let top = FIRE_LEGS * (0.75 + 0.5 * vnoise(p.px * 0.3, 0.5, s + 42.0));
                let f = 1.0 - p.up / top + 0.28 * (vnoise(p.px * 0.55, p.py * 0.4, s + 44.0) - 0.5);
                if f > 0.0 {
                    ramp_into(out, o, FIRE, 0.3 + 0.7 * clamp01(f * 1.4) + 0.12 * p.t);
                }
            }
        }
        "warhorse" => {
            ramp_into(out, o, OBSIDIAN, 0.04 + 0.9 * p.t);
            let under = smooth(0.62, 0.0, p.up);
            mix_into(out, o, [176, 26, 8], 0.5 * under * (1.0 - 0.6 * p.t));
            if under > 0.3 {
                mix_into(out, o, [255, 96, 32], 0.7 * rim * under);
            }
            if !p.flat && hash_at(p.px, p.py, s + 55.0) < 0.025 * under {
                ramp_into(out, o, EMBER, 0.8);
            }
            if p.legs && p.up < 0.06 {
                ramp_into(out, o, EMBER, 0.55 + 0.45 * (1.0 - p.up / 0.06));
            }
        }
        "automaton" => {
            let polish = 0.14 * vnoise(p.px * 0.05 + p.py * 0.04, p.py * 0.03, s + 61.0).powf(3.0);
            ramp_into(out, o, BRASS, 0.06 + 0.84 * p.t + polish);
            if !p.leg {
                let lean = 0.06 * (1.0 - p.up);
                let side =
                    if p.face != 0 { (p.ur - 0.4 - lean).abs().min((p.ur - 0.72 - lean).abs()) * 0.7 } else { 1.0 };
                let seam = (p.up - 0.62).abs().min(side);
                if seam < 0.009 {
                    if p.px % 6.0 == 0.0 {
                        ramp_into(out, o, BRASS, 1.0);
                    } else {
                        mix_into(out, o, [34, 16, 4], 0.85);
                    }
                } else if seam < 0.02 && p.up > 0.62 {
                    mix_into(out, o, [255, 232, 160], 0.3);
                }
                let core = p.heart;
                if p.legs && core < 1.0 {
                    // Lit by the world, a white core would wash out.
                    ramp_into(out, o, AETHER, if p.flat { 0.3 + 0.5 * (1.0 - core) } else { 1.0 - core });
                } else if p.legs && core < 1.6 {
                    mix_into(out, o, [90, 190, 255], 0.6 * (1.0 - (core - 1.0) / 0.6));
                }
            } else {
                let joint = (p.up - 0.18).abs().min((p.up - 0.36).abs());
                if joint < 0.012 {
                    mix_into(out, o, [30, 16, 4], 0.85);
                } else if joint < 0.026 {
                    mix_into(out, o, [255, 230, 160], 0.3);
                }
            }
        }
        _ => {}
    }
    255
}

/// A point in its look: an outline or a far leg is the hide's own shade, darker; a mane's or a tail's strand is
/// the look's. Answers its alpha.
pub fn paint_mount_point(out: &mut [u8], o: usize, look: &str, p: &MountPixel) -> u8 {
    if p.leg || p.far <= 1.0 {
        return paint_mount_hide(out, o, look, &MountPixel { t: 0.22 * p.t, ..*p });
    }
    // Its tip: out along the strand, by length (a tail's tips 8 px off) and by share (a mane's fringe).
    let tip = clamp01((p.far - 1.0) / 8.0).min(p.far / (p.far + p.edge));
    let t = p.t;
    let flick = 0.2 * (vnoise(p.px * 0.7, p.py * 0.45, f64::from(int32(p.seed)) + 71.0) - 0.5);
    match look {
        "spectral" => {
            ramp_into(out, o, SPECTRAL_MANE, 0.25 + 0.35 * t + 0.45 * tip);
            let thin = if p.edge <= 3.0 { 1.5 } else { 0.5 };
            if !p.flat && tip > 0.6 && bayer(p.px, p.py) < (tip - 0.6) * thin {
                return 0;
            }
        }
        "dawnfire" => ramp_into(out, o, FIRE, 0.18 + 0.28 * t + 0.6 * tip + flick),
        "warhorse" => ramp_into(out, o, BURNING, 0.12 + 0.3 * t + 0.62 * tip + flick),
        "automaton" => ramp_into(out, o, STEEL, 0.15 + 0.6 * t + 0.25 * tip),
        _ => {}
    }
    255
}
