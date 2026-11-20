//! A sheathed weapon on an Eye Of The Beholder sprite's back (src/player/eyeOfTheBeholder/eotbHolster.js): which
//! weapons ride the back, a paper-doll picture's long axis and the picture stood upright at the sprites' texel size,
//! and where it hangs this frame. Uploading and drawing the picture are the host's.

use super::billboard::{portrayed_yaw, wheel_index, RECORD_OFFSETS};
use dfo_mw::jsmath::{hypot, js_round, v8math};

pub const HOLSTER_HAND_SLOT: i32 = 19;
pub const HOLSTER_LEFT_SLOT: i32 = 21;
pub const PAPERDOLL_MPP: f64 = 0.01;
pub const HOLSTER_ART_KEPT: usize = 8;
pub const HOLSTER_ART_HOLD_MS: f64 = 2000.0;
pub const HOLSTER_RETRY_MS: f64 = 30000.0;
pub const SELF_OWNER: &str = "self";

/// src/render/auraRing.js EOTB_FIGURE: the sets' figure, its metres a pixel and its rows.
pub mod figure {
    pub const MPP: f64 = 0.019;
    pub const SHOULDER: f64 = 86.0;
    pub const NECK: f64 = 91.0;
    pub const HEAD: f64 = 96.0;
    pub const SPINE: f64 = 75.0;
    pub const BEAST: f64 = 0.68;
}

/// A hang's spec: tilt off the spine, depth behind the body, past the painted back from aside, the share over the
/// shoulder line, the nudge toward the eye, and (the quiver's) a step toward the body's right.
#[derive(Clone, Copy, Debug)]
pub struct HangSpec {
    pub tilt: f64,
    pub back: f64,
    pub clear: f64,
    pub over: f64,
    pub nudge: f64,
    pub side: f64,
}

pub fn back_holster() -> HangSpec {
    HangSpec { tilt: 35.0 * std::f64::consts::PI / 180.0, back: 0.16, clear: 0.03, over: 0.25, nudge: 0.03, side: 0.0 }
}

pub const TEMPLATE_THUNDERLOCK: i32 = 560;
pub const TEMPLATE_PISTOLET: i32 = 562;
pub const TEMPLATE_HAND_WRAPS_SKILL: &str = "HandToHand";

/// src/characters/weapons.js weaponSkillUsed by template (RRI's two custom weapons included), the skill's name.
pub fn weapon_skill_used(t: i32) -> Option<&'static str> {
    Some(match t {
        TEMPLATE_THUNDERLOCK | TEMPLATE_PISTOLET => "Archery",
        113 | 114 | 116 | 117 => "ShortBlade",
        118..=123 => "LongBlade",
        127 | 128 | 513 => "Axe",
        115 | 124..=126 | 514 => "BluntWeapon",
        129 | 130 => "Archery",
        _ => return None,
    })
}

/// Does this weapon ride the back while sheathed: the long blades, axes, blunt weapons, staffs and bows, and the
/// Thunderlock; never the Pistolet. The hand wraps (the fists' skill) never.
pub fn holsters_on_back(template: i32) -> bool {
    if template == TEMPLATE_PISTOLET {
        return false;
    }
    matches!(weapon_skill_used(template), Some("LongBlade" | "Axe" | "BluntWeapon" | "Archery"))
}

/// A color32 picture: RGBA bytes, row 0 the bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub colors: Vec<u8>,
}

/// A picture's long axis (weaponPictureAxis).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub mx: f64,
    pub my: f64,
    pub ux: f64,
    pub uy: f64,
    pub rx: f64,
    pub ry: f64,
    pub s0: f64,
    pub s1: f64,
    pub w0: f64,
    pub w1: f64,
    pub nx: f64,
    pub ny: f64,
    pub rho: f64,
}

fn trig() -> &'static ([f64; 180], [f64; 180]) {
    static T: std::sync::OnceLock<([f64; 180], [f64; 180])> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut c = [0.0; 180];
        let mut s = [0.0; 180];
        for a in 0..180 {
            c[a] = v8math::cos(a as f64 * std::f64::consts::PI / 180.0);
            s[a] = v8math::sin(a as f64 * std::f64::consts::PI / 180.0);
        }
        (c, s)
    })
}

/// The straight line through the most opaque pixels (by the degree), the widest end toward +s. None under four
/// opaque pixels.
pub fn weapon_picture_axis(width: usize, height: usize, src: &[u8]) -> Option<Axis> {
    let (w, h) = (width, height);
    if w == 0 || h == 0 || src.len() < w * h * 4 {
        return None;
    }
    let on = |x: usize, y: usize| src[(y * w + x) * 4 + 3] > 127;
    let (mut n, mut mx, mut my) = (0usize, 0.0f64, 0.0f64);
    for y in 0..h {
        for x in 0..w {
            if on(x, y) {
                n += 1;
                mx += x as f64;
                my += y as f64;
            }
        }
    }
    if n < 4 {
        return None;
    }
    mx /= n as f64;
    my /= n as f64;
    let (cos, sin) = trig();
    let r = hypot(&[w as f64, h as f64]).ceil() as i64;
    let span = (2 * r + 1) as usize;
    let mut votes = vec![0i32; 180 * span];
    for y in 0..h {
        for x in 0..w {
            if !on(x, y) {
                continue;
            }
            for a in 0..180 {
                let v = js_round((x as f64 - mx) * cos[a] + (y as f64 - my) * sin[a]) as i64;
                votes[a * span + (r + v) as usize] += 1;
            }
        }
    }
    let mut best = 0usize;
    for i in 1..votes.len() {
        if votes[i] > votes[best] {
            best = i;
        }
    }
    let a = best / span;
    let (mut ux, mut uy) = (-sin[a], cos[a]);
    const BINS: usize = 8;
    let mut lo = [f64::INFINITY; BINS];
    let mut hi = [f64::NEG_INFINITY; BINS];
    let (mut s0, mut s1) = (f64::INFINITY, f64::NEG_INFINITY);
    for y in 0..h {
        for x in 0..w {
            if !on(x, y) {
                continue;
            }
            let s = (x as f64 - mx) * ux + (y as f64 - my) * uy;
            if s < s0 {
                s0 = s;
            }
            if s > s1 {
                s1 = s;
            }
        }
    }
    let sp = (s1 - s0).max(1e-6);
    for y in 0..h {
        for x in 0..w {
            if !on(x, y) {
                continue;
            }
            let (dx, dy) = (x as f64 - mx, y as f64 - my);
            let s = dx * ux + dy * uy;
            let t = dy * ux - dx * uy;
            let b = (BINS - 1).min((((s - s0) / sp) * BINS as f64).floor() as usize);
            if t < lo[b] {
                lo[b] = t;
            }
            if t > hi[b] {
                hi[b] = t;
            }
        }
    }
    let mut widest = 0;
    for b in 1..BINS {
        if hi[b] - lo[b] > hi[widest] - lo[widest] {
            widest = b;
        }
    }
    if widest < BINS / 2 {
        ux = -ux;
        uy = -uy;
        let k = s0;
        s0 = -s1;
        s1 = -k;
    }
    let (rx, ry) = (uy, -ux);
    let (mut w0, mut w1) = (f64::INFINITY, f64::NEG_INFINITY);
    for y in 0..h {
        for x in 0..w {
            if !on(x, y) {
                continue;
            }
            let rr = (x as f64 - mx) * rx + (y as f64 - my) * ry;
            if rr < w0 {
                w0 = rr;
            }
            if rr > w1 {
                w1 = rr;
            }
        }
    }
    Some(Axis { mx, my, ux, uy, rx, ry, s0, s1, w0, w1, nx: cos[a], ny: sin[a], rho: (best % span) as f64 - r as f64 })
}

/// A weapon picture stood upright (uprightWeaponPicture): `colors` and the `mirror`, and its quad in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Upright {
    pub width: usize,
    pub height: usize,
    pub colors: Vec<u8>,
    pub mirror: Vec<u8>,
    pub w: f64,
    pub h: f64,
}

pub fn upright_weapon_picture(img: &Picture) -> Option<Upright> {
    let ax = weapon_picture_axis(img.width, img.height, &img.colors)?;
    let (w, h, src) = (img.width as i64, img.height as i64, &img.colors);
    let step = figure::MPP / PAPERDOLL_MPP;
    let oh = (((ax.s1 - ax.s0 + 1.0) / step).ceil() as usize).max(1);
    let ow = (((ax.w1 - ax.w0 + 1.0) / step).ceil() as usize).max(1);
    let mut out = vec![0u8; ow * oh * 4];
    let mut mirror = vec![0u8; ow * oh * 4];
    for row in 0..oh {
        for col in 0..ow {
            let (mut k, mut r, mut g, mut b) = (0u32, 0.0, 0.0, 0.0);
            for i in 0..3 {
                for j in 0..3 {
                    let s = ax.s0 - 0.5 + (row as f64 + (i as f64 + 0.5) / 3.0) * step;
                    let c = ax.w0 - 0.5 + (col as f64 + (j as f64 + 0.5) / 3.0) * step;
                    let x = js_round(ax.mx + ax.ux * s + ax.rx * c) as i64;
                    let y = js_round(ax.my + ax.uy * s + ax.ry * c) as i64;
                    if x < 0 || y < 0 || x >= w || y >= h {
                        continue;
                    }
                    let q = ((y * w + x) * 4) as usize;
                    if src[q + 3] <= 127 {
                        continue;
                    }
                    k += 1;
                    r += src[q] as f64;
                    g += src[q + 1] as f64;
                    b += src[q + 2] as f64;
                }
            }
            if k < 3 {
                continue;
            }
            let px = [js_round(r / k as f64) as u8, js_round(g / k as f64) as u8, js_round(b / k as f64) as u8, 255];
            out[(row * ow + col) * 4..][..4].copy_from_slice(&px);
            mirror[(row * ow + (ow - 1 - col)) * 4..][..4].copy_from_slice(&px);
        }
    }
    Some(Upright {
        width: ow,
        height: oh,
        colors: out,
        mirror,
        w: ow as f64 * step * PAPERDOLL_MPP,
        h: oh as f64 * step * PAPERDOLL_MPP,
    })
}

/// The renderer's archive a weapon picture is uploaded under.
pub fn holster_art_archive(icon_key: &str) -> String {
    format!("eotb-holster:{icon_key}")
}

/// A sprite as drawn (eotbBody figure / peerRiders figureOf): its feet's height `base`, metres a pixel, its offset
/// along the view's right, and its marks (`art` its record's scale, `chest`/`head` px across, `chest_half`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Figure {
    pub base: f64,
    pub mpp: f64,
    pub shift: Option<f64>,
    pub art: Option<f64>,
    pub chest: Option<f64>,
    pub head: Option<f64>,
    pub chest_half: Option<f64>,
}

/// src/render/auraRing.js auraSpriteAcross: the painted body's middle across the card, in metres.
pub fn aura_sprite_across(fig: &Figure) -> f64 {
    if !(fig.mpp > 0.0) {
        return 0.0;
    }
    fig.shift.filter(|s| s.is_finite()).unwrap_or(0.0) + fig.chest.or(fig.head).unwrap_or(0.0) * fig.mpp
}

/// The art's quad in metres on a figure the sets' size.
#[derive(Clone, Copy, Debug)]
pub struct HangArt {
    pub w: f64,
    pub h: f64,
}

/// Where a holster hangs this frame (hangSpriteHolster).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hang {
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub origin: [f64; 3],
    pub mid: [f64; 3],
    pub w: f64,
    pub h: f64,
    pub full_h: f64,
    pub mirror: bool,
}

pub fn hang_sprite_holster(
    fig: &Figure,
    view: i32,
    feet: [f64; 3],
    eye: [f64; 3],
    cam_right: [f64; 3],
    art: HangArt,
    b: &HangSpec,
) -> Option<Hang> {
    if !(fig.mpp > 0.0) {
        return None;
    }
    let to_eye = [eye[0] - feet[0], 0.0, eye[2] - feet[2]];
    let yaw = portrayed_yaw(view, to_eye)?;
    let m = fig.mpp * fig.art.filter(|a| *a > 0.0).unwrap_or(1.0);
    let k = m / figure::MPP;
    let (fx, fz) = (v8math::sin(yaw), v8math::cos(yaw));
    let (rx, rz) = (fz, -fx);
    let l = art.h * k;
    let (st, ct) = (v8math::sin(b.tilt), v8math::cos(b.tilt));
    let rec = RECORD_OFFSETS[wheel_index(view)];
    let across = aura_sprite_across(fig) + b.side * k * (rx * cam_right[0] + rz * cam_right[2]);
    let back = match fig.chest_half.filter(|h| rec == 2 && h.is_finite()) {
        Some(half) => half * fig.mpp + b.clear * k,
        None => b.back * k,
    };
    let nudge = (if rec >= 3 { b.nudge } else { -b.nudge }) * k;
    let top = fig.base + figure::SHOULDER * m + b.over * l * ct;
    let el = hypot(&[to_eye[0], to_eye[2]]);
    let el = if el == 0.0 { 1.0 } else { el };
    let cx = feet[0] + cam_right[0] * across - fx * back + (to_eye[0] / el) * nudge;
    let cy = feet[1] + top - 0.5 * l * ct;
    let cz = feet[2] + cam_right[2] * across - fz * back + (to_eye[2] / el) * nudge;
    let dx = (rx * st) * cam_right[0] + (rz * st) * cam_right[2];
    let dy = ct;
    let len = hypot(&[dx, dy]);
    let (ax, ay) = (dx / len, dy / len);
    let up = [cam_right[0] * ax, ay, cam_right[2] * ax];
    let right = [cam_right[0] * ay, -ax, cam_right[2] * ay];
    let h = l * len;
    Some(Hang {
        right,
        up,
        origin: [cx - up[0] * h * 0.5, cy - up[1] * h * 0.5, cz - up[2] * h * 0.5],
        mid: [cx, cy, cz],
        w: art.w * k,
        h,
        full_h: l,
        mirror: rec < 2,
    })
}

/// mintSpriteHolster's cull radius: the quad's half diagonal plus how far the slant moves its middle.
pub fn holster_bounds_radius(hang: &Hang) -> f64 {
    hypot(&[hang.w, hang.h]) * 0.5 + 0.5 * hang.h * dfo_mw::jsmath::hypot3(hang.up[0], hang.up[1] - 1.0, hang.up[2])
}

/// drawAurasThenBacks: the auras farthest first in runs, each sprite's back straight after its own. `wearers`
/// nearest first. Answers how many auras were drawn.
pub fn draw_auras_then_backs<W: Copy>(
    wearers: &[W],
    mut draw_auras: impl FnMut(&[W]) -> usize,
    has_backs: impl Fn(W) -> bool,
    mut draw_backs: impl FnMut(W),
) -> usize {
    let mut drawn = 0;
    let mut hi = wearers.len() as i64 - 1;
    let mut i = hi;
    while i >= 0 {
        let w = wearers[i as usize];
        if i > 0 && !has_backs(w) {
            i -= 1;
            continue;
        }
        drawn += draw_auras(&wearers[i as usize..=hi as usize]);
        if has_backs(w) {
            draw_backs(w);
        }
        hi = i - 1;
        i -= 1;
    }
    drawn
}
