//! A flail slung on the sprite's back (src/player/eyeOfTheBeholder/eotbHolsterFlail.js): the handle stands cap up,
//! its hand gap bridged, and the chain hangs from the cap down beside it, the ball by the handle's foot. The split is
//! the hands' own (layered_weapon.rs held_picture, held_chain). Loading the paper-doll picture is the host's.

use super::holster::{figure, upright_weapon_picture, Picture, Upright, PAPERDOLL_MPP};
use super::layered_weapon::{held_chain, held_picture, layered_weapon_of, HeldItem};
use dfo_mw::jsmath::js_round;

/// Doll px between the handle's edge and the hanging chain's.
pub const FLAIL_BACK_GAP: f64 = 0.0;

/// Is this item drawn as a flail (the Flail, the Light Flail)?
pub fn is_flail_item(item: Option<&HeldItem>) -> bool {
    layered_weapon_of(item).is_some_and(|c| c.starts_with("fl") || c.starts_with("lf"))
}

enum Src {
    None,
    Hand(usize),
    Bridge(usize),
    Chain(usize),
}

/// A flail's picture for the back, as upright_weapon_picture's answer; a picture the hands cannot split is stood up
/// as any weapon is.
pub fn upright_flail_picture(img: &Picture) -> Option<Upright> {
    let p = held_picture(img).map(held_chain);
    let Some(p) = p.filter(|p| p.chain.is_some()) else { return upright_weapon_picture(img) };
    let (w, h) = (img.width as i64, img.height as i64);
    let c = p.chain.as_ref().unwrap();
    let hand = &p.handle.as_ref()?.colors;
    let bridge = p.bridge.as_ref().map(|b| &b.colors);
    let at = |x: i64, y: i64| ((y * w + x) * 4) as usize;
    let top = (c.x - p.gx) * p.ux + (c.y - p.gy) * p.uy;
    let (mut s0, mut c0, mut c1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for y in 0..h {
        for x in 0..w {
            if hand[at(x, y) + 3] <= 127 && !bridge.is_some_and(|b| b[at(x, y) + 3] > 127) {
                continue;
            }
            let (xf, yf) = (x as f64, y as f64);
            let s = (xf - p.gx) * p.ux + (yf - p.gy) * p.uy;
            let cc = (xf - p.gx) * p.rx + (yf - p.gy) * p.ry;
            s0 = s0.min(s);
            c0 = c0.min(cc);
            c1 = c1.max(cc);
        }
    }
    let off = c1 + FLAIL_BACK_GAP + c.half;
    let (s_min, s_max, c_min, c_max) = ((s0).min(top - c.len), top + 1.0, c0, off + c.half);
    let step = figure::MPP / PAPERDOLL_MPP;
    let oh = (((s_max - s_min + 1.0) / step).ceil() as usize).max(1);
    let ow = (((c_max - c_min + 1.0) / step).ceil() as usize).max(1);
    let sample = |s: f64, cc: f64| -> Src {
        let x = js_round(p.gx + p.ux * s + p.rx * cc) as i64;
        let y = js_round(p.gy + p.uy * s + p.ry * cc) as i64;
        if x >= 0 && y >= 0 && x < w && y < h {
            if hand[at(x, y) + 3] > 127 {
                return Src::Hand(at(x, y));
            }
            if bridge.is_some_and(|b| b[at(x, y) + 3] > 127) {
                return Src::Bridge(at(x, y));
            }
        }
        let (a, b) = (top - s, cc - off);
        if a < -0.5 {
            return Src::None;
        }
        let cx = js_round(c.x + c.dx * (a + c.lead) - c.dy * b) as i64;
        let cy = js_round(c.y + c.dy * (a + c.lead) + c.dx * b) as i64;
        if cx >= 0 && cy >= 0 && cx < w && cy < h && c.img.colors[at(cx, cy) + 3] > 127 {
            Src::Chain(at(cx, cy))
        } else {
            Src::None
        }
    };
    let mut out = vec![0u8; ow * oh * 4];
    let mut mirror = vec![0u8; ow * oh * 4];
    for row in 0..oh {
        for col in 0..ow {
            let (mut k, mut r, mut g, mut b) = (0u32, 0.0, 0.0, 0.0);
            for i in 0..3 {
                for j in 0..3 {
                    let q = sample(
                        s_min - 0.5 + (row as f64 + (i as f64 + 0.5) / 3.0) * step,
                        c_min - 0.5 + (col as f64 + (j as f64 + 0.5) / 3.0) * step,
                    );
                    let (buf, o) = match q {
                        Src::None => continue,
                        Src::Hand(o) => (hand, o),
                        Src::Bridge(o) => (bridge.unwrap(), o),
                        Src::Chain(o) => (&c.img.colors, o),
                    };
                    k += 1;
                    r += buf[o] as f64;
                    g += buf[o + 1] as f64;
                    b += buf[o + 2] as f64;
                }
            }
            if k < 3 {
                continue;
            }
            let kf = k as f64;
            let px = [js_round(r / kf) as u8, js_round(g / kf) as u8, js_round(b / kf) as u8, 255];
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
