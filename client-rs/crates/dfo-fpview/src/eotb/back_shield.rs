//! The shield slung on the sprite body's back (src/player/eyeOfTheBeholder/eotbBackShield.js): its picture at the
//! body's scale, its texture name and its width per view. Loading and uploading are the host's.

use super::billboard::{wheel_index, RECORD_OFFSETS};
use super::holster::{figure, HangSpec, PAPERDOLL_MPP};
use dfo_mw::jsmath::js_round;

pub const BACK_SHIELD: HangSpec = HangSpec { tilt: 0.0, back: 0.24, clear: 0.08, over: 0.18, nudge: 0.03, side: 0.0 };
/// The width a view sees, by record (front, quarter, side, quarter, back).
pub const BACK_SHIELD_SQUEEZE: [f64; 5] = [0.92, 0.72, 0.3, 0.72, 0.92];

/// The paper doll's shield: its outer face and inner face, RGBA, top row first.
pub struct ShieldPicture<'a> {
    pub width: usize,
    pub height: usize,
    pub face: &'a [u8],
    pub inside: &'a [u8],
}

/// The shield at the body's scale, bottom row first: the face, and the inside seen mirrored. `w`/`h` in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct BackShield {
    pub width: usize,
    pub height: usize,
    pub colors: Vec<u8>,
    pub mirror: Vec<u8>,
    pub w: f64,
    pub h: f64,
}

pub fn back_shield_picture(p: &ShieldPicture) -> BackShield {
    let step = figure::MPP / PAPERDOLL_MPP;
    let ww = 1f64.max((p.width as f64 / step).ceil()) as usize;
    let hh = 1f64.max((p.height as f64 / step).ceil()) as usize;
    let mut colors = vec![0u8; ww * hh * 4];
    let mut mirror = vec![0u8; ww * hh * 4];
    let (pw, ph) = (p.width as i64, p.height as i64);
    for row in 0..hh {
        for col in 0..ww {
            for (img, out, flip) in [(p.face, &mut colors, false), (p.inside, &mut mirror, true)] {
                let (mut k, mut r, mut g, mut b) = (0u32, 0f64, 0f64, 0f64);
                for i in 0..3 {
                    for j in 0..3 {
                        let x = ((col as f64 + (j as f64 + 0.5) / 3.0) * step).floor() as i64;
                        let y = (((hh - 1 - row) as f64 + (i as f64 + 0.5) / 3.0) * step).floor() as i64;
                        let xx = if flip { pw - 1 - x } else { x };
                        if xx < 0 || y < 0 || xx >= pw || y >= ph {
                            continue;
                        }
                        let q = ((y * pw + xx) * 4) as usize;
                        if img[q + 3] == 0 {
                            continue;
                        }
                        k += 1;
                        r += img[q] as f64;
                        g += img[q + 1] as f64;
                        b += img[q + 2] as f64;
                    }
                }
                if k < 3 {
                    continue;
                }
                let k = k as f64;
                let o = (row * ww + col) * 4;
                out[o..o + 4].copy_from_slice(&[
                    js_round(r / k) as u8,
                    js_round(g / k) as u8,
                    js_round(b / k) as u8,
                    255,
                ]);
            }
        }
    }
    BackShield { width: ww, height: hh, colors, mirror, w: ww as f64 * figure::MPP, h: hh as f64 * figure::MPP }
}

pub fn back_shield_archive(body: &str, code: &str) -> String {
    format!("eotb-backshield:{body}:{code}")
}

/// The shield's width as one view sees it.
pub fn back_shield_seen(w: f64, view: i32) -> f64 {
    w * BACK_SHIELD_SQUEEZE[RECORD_OFFSETS[wheel_index(view)] as usize]
}
