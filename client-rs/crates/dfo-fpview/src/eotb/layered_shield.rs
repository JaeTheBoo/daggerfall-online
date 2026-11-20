//! The shield on a worn-armour body (src/player/eyeOfTheBeholder/layeredShield.js): its code off the worn item, its
//! paper-doll picture as a face and an inside, drawn into a frame at the rig's grip, the free arm taken out of a swing
//! (filled from the frame's own body or the idle's chest, the idle's arm grafted back), and the swing cuts a
//! shield-bearer plays. Loading the paper-doll picture is the host's.

use super::holster::Picture;
use super::layered_weapon::{remove_weapon, swing_kind_of, Canvas, Polys};
use dfo_mw::jsmath::js_round;

/// EQUIP_SLOTS.LeftHand, where a shield is worn.
pub const SHIELD_SLOT: i32 = 21;

fn shape_of(template: i32) -> Option<char> {
    match template {
        109 => Some('b'),
        110 => Some('r'),
        111 => Some('k'),
        112 => Some('t'),
        _ => None,
    }
}

/// A worn shield's code - its shape and material ('l' leather, 'c' chain, '0'..'9' plate) - or None. `item` is the
/// piece as drawn (its look already applied): (group, template, material).
pub fn layered_shield_of(group: Option<&str>, template: i32, material: Option<f64>) -> Option<String> {
    if group.is_some_and(|g| g != "Armor") {
        return None;
    }
    let shape = shape_of(template)?;
    let m = material.filter(|m| m.fract() == 0.0);
    let k = match m {
        Some(m) if m == 256.0 || m == 259.0 => "c".to_string(),
        Some(m) if (512.0..=521.0).contains(&m) => ((m - 512.0) as i32).to_string(),
        _ => "l".to_string(),
    };
    Some(format!("{shape}{k}"))
}

/// The item a shield code is drawn as: (template, material), or None.
pub fn shield_item_of(code: &str) -> Option<(i32, i32)> {
    let mut ch = code.chars();
    let t = match ch.next()? {
        'b' => 109,
        'r' => 110,
        'k' => 111,
        't' => 112,
        _ => return None,
    };
    let k: String = ch.collect();
    let m = match k.as_str() {
        "c" => 0x100,
        "l" => 0,
        d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => 0x200 + (d.as_bytes()[0] - b'0') as i32,
        _ => return None,
    };
    Some((t, m))
}

fn grip_down(code: &str) -> f64 {
    match code.chars().next() {
        Some('k') => 0.42,
        Some('t') => 0.45,
        _ => 0.5,
    }
}
const RIM: i64 = 2;
const RIM_SHADE: f64 = 0.8;
const PLANK: f64 = 6.0;
const WOOD: [f64; 3] = [104.0, 72.0, 44.0];
const SEAM: [f64; 3] = [70.0, 48.0, 30.0];
const STRAP: [f64; 3] = [50.0, 33.0, 22.0];

/// A shield's picture as drawn: its face and its inside, top row first, the grip in picture px.
#[derive(Clone, Debug, PartialEq)]
pub struct ShieldPicture {
    pub width: usize,
    pub height: usize,
    pub face: Vec<u8>,
    pub inside: Vec<u8>,
    pub gx: f64,
    pub gy: f64,
}

/// shieldPicture: the face from the paper doll (color32, row 0 the bottom), and the inside painted - rim, boards and
/// the strap.
pub fn shield_picture(img: &Picture, code: &str) -> Option<ShieldPicture> {
    let (w, h) = (img.width as i64, img.height as i64);
    let c = &img.colors;
    let mut face = vec![0u8; (w * h * 4) as usize];
    let (mut x0, mut x1, mut y0, mut y1) = (w, -1i64, h, -1i64);
    for y in 0..h {
        for x in 0..w {
            let s = (((h - 1 - y) * w + x) * 4) as usize;
            if c[s + 3] <= 127 {
                continue;
            }
            face[((y * w + x) * 4) as usize..][..4].copy_from_slice(&[c[s], c[s + 1], c[s + 2], 255]);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    if x1 < 0 {
        return None;
    }
    let gx = (x0 + x1 + 1) as f64 / 2.0;
    let gy = y0 as f64 + (y1 - y0 + 1) as f64 * grip_down(code);
    let half = (x1 - x0 + 1) as f64 / 2.0;
    let solid = |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h && face[((y * w + x) * 4 + 3) as usize] > 0;
    let mut inside = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let o = ((y * w + x) * 4) as usize;
            if face[o + 3] == 0 {
                continue;
            }
            let mut rim = false;
            let mut d = -RIM;
            while d <= RIM && !rim {
                rim = !solid(x + d, y) || !solid(x, y + d);
                d += 1;
            }
            let yf = y as f64 + 0.5;
            let strap = (yf - gy).abs() < 2.5 || (yf - (gy - (y1 - y0) as f64 * 0.22)).abs() < 1.5;
            let k = 0.75 + 0.35 * (1.0 - ((x as f64 + 0.5 - gx) / half).abs());
            let col: [f64; 3] = if rim {
                [face[o] as f64 * RIM_SHADE, face[o + 1] as f64 * RIM_SHADE, face[o + 2] as f64 * RIM_SHADE]
            } else if strap {
                STRAP
            } else {
                let base = if (x - x0) as f64 % PLANK == 0.0 { SEAM } else { WOOD };
                [base[0] * k, base[1] * k, base[2] * k]
            };
            for i in 0..3 {
                inside[o + i] = js_round(col[i]).min(255.0) as u8;
            }
            inside[o + 3] = 255;
        }
    }
    Some(ShieldPicture { width: img.width, height: img.height, face, inside, gx, gy })
}

/// Per view (0 front .. 4 back): the face toward the eye or its inside, over the body or behind it, the width's share.
#[derive(Clone, Copy, Debug)]
pub struct ShieldView {
    pub face: bool,
    pub over: bool,
    pub squeeze: f64,
}
pub const SHIELD_VIEWS: [ShieldView; 5] = [
    ShieldView { face: true, over: true, squeeze: 0.92 },
    ShieldView { face: true, over: true, squeeze: 0.74 },
    ShieldView { face: false, over: false, squeeze: 0.56 },
    ShieldView { face: false, over: false, squeeze: 0.74 },
    ShieldView { face: false, over: false, squeeze: 0.92 },
];

/// What drawLayeredShield filled: the open air it took (1 each) and what fell off the canvas (x, y, r, g, b each).
#[derive(Clone, Debug, PartialEq)]
pub struct ShieldDrawn {
    pub drawn: Vec<u8>,
    pub spill: Vec<f64>,
}

/// Draw a shield into a composed frame, in place, its grip at `sh` ([x, y] and its width's share), `cm` the body's px
/// a picture px. A px a third of whose samples fall on the picture takes their mean.
pub fn draw_layered_shield(out: &mut Canvas, sh: &[f64], p: &ShieldPicture, view: i32, cm: f64) -> ShieldDrawn {
    let (w, h) = (out.width as i64, out.height as i64);
    let mut spill = Vec::new();
    let mut drawn = vec![0u8; (w * h) as usize];
    let vw = SHIELD_VIEWS[view.clamp(0, 4) as usize];
    let kx = cm * sh.get(2).copied().unwrap_or(vw.squeeze);
    let ky = cm;
    let img = if vw.face { &p.face } else { &p.inside };
    let (pw, ph) = (p.width as i64, p.height as i64);
    let x0 = (sh[0] - p.gx * kx).floor() as i64 - 1;
    let x1 = (sh[0] + (pw as f64 - p.gx) * kx).ceil() as i64 + 1;
    let y0 = (sh[1] - p.gy * ky).floor() as i64 - 1;
    let y1 = (h - 1).min((sh[1] + (ph as f64 - p.gy) * ky).ceil() as i64 + 1);
    let d = &mut out.data;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let on = x >= 0 && y >= 0 && x < w;
            let i = ((y * w + x) * 4) as usize;
            if on && !vw.over && d[i + 3] != 0 {
                continue;
            }
            let (mut r, mut g, mut b, mut n) = (0.0, 0.0, 0.0, 0u32);
            for sy in 0..3 {
                for sx in 0..3 {
                    let mut u = p.gx + (x as f64 + (sx as f64 + 0.5) / 3.0 - sh[0]) / kx;
                    let v = p.gy + (y as f64 + (sy as f64 + 0.5) / 3.0 - sh[1]) / ky;
                    if !vw.face {
                        u = pw as f64 - u;
                    }
                    let (xx, yy) = (u.floor(), v.floor());
                    if xx < 0.0 || yy < 0.0 || xx >= pw as f64 || yy >= ph as f64 {
                        continue;
                    }
                    let q = ((yy as i64 * pw + xx as i64) * 4) as usize;
                    if img[q + 3] == 0 {
                        continue;
                    }
                    r += img[q] as f64;
                    g += img[q + 1] as f64;
                    b += img[q + 2] as f64;
                    n += 1;
                }
            }
            if n < 3 {
                continue;
            }
            let nf = n as f64;
            if !on {
                spill.extend_from_slice(&[x as f64, y as f64, r / nf, g / nf, b / nf]);
                continue;
            }
            if d[i + 3] == 0 {
                drawn[(y * w + x) as usize] = 1;
            }
            d[i..i + 4].copy_from_slice(&[(r / nf) as u8, (g / nf) as u8, (b / nf) as u8, 255]);
        }
    }
    ShieldDrawn { drawn, spill }
}

/// A composed frame with its weapon and shield masks (top row first).
#[derive(Clone, Debug, PartialEq)]
pub struct Composed {
    pub canvas: Canvas,
    /// The weapon's own px: 1 the line's weapon, 2 a pair's second.
    pub held: Option<Vec<u8>>,
    /// The air the shield filled.
    pub shield: Option<Vec<u8>>,
    /// Drawn before a weapon's or shield's picture came: the host decodes it again later.
    pub provisional: bool,
}

/// padFrame: a composed frame on a canvas wide and tall enough for what fell off it - as much more on each side, the
/// more above; its masks too.
pub fn pad_frame(img: Composed, spill: &[f64]) -> Composed {
    if spill.is_empty() {
        return img;
    }
    let (w, h) = (img.canvas.width as i64, img.canvas.height as i64);
    let (mut side, mut top) = (0i64, 0i64);
    for s in spill.chunks(5) {
        side = side.max(-s[0] as i64).max(s[0] as i64 - (w - 1));
        top = top.max(-s[1] as i64);
    }
    let (ww, hh) = (w + 2 * side, h + top);
    let mut data = vec![0u8; (ww * hh * 4) as usize];
    let wider = |m: &Vec<u8>| {
        let mut to = vec![0u8; (ww * hh) as usize];
        for y in 0..h {
            let at = ((y + top) * ww + side) as usize;
            to[at..at + w as usize].copy_from_slice(&m[(y * w) as usize..((y + 1) * w) as usize]);
        }
        to
    };
    for y in 0..h {
        let at = (((y + top) * ww + side) * 4) as usize;
        data[at..at + (w * 4) as usize]
            .copy_from_slice(&img.canvas.data[(y * w * 4) as usize..((y + 1) * w * 4) as usize]);
    }
    let held = img.held.as_ref().map(wider);
    let mut shield = img.shield.as_ref().map(wider).unwrap_or_else(|| vec![0u8; (ww * hh) as usize]);
    for s in spill.chunks(5) {
        let i = ((s[1] as i64 + top) * ww + s[0] as i64 + side) as usize;
        data[i * 4..i * 4 + 4].copy_from_slice(&[s[2] as u8, s[3] as u8, s[4] as u8, 255]);
        shield[i] = 1;
    }
    Composed {
        canvas: Canvas { width: ww as usize, height: hh as usize, data },
        held,
        shield: Some(shield),
        provisional: img.provisional,
    }
}

/// withoutShield: an upload's px (u32 colours, row 0 the bottom, mirrored as `mirror` says) with the shield's air open.
pub fn without_shield(colors: &[u32], shield: Option<&[u8]>, w: usize, h: usize, mirror: bool) -> Vec<u32> {
    let mut out = colors.to_vec();
    let Some(shield) = shield.filter(|s| s.len() == w * h) else { return out };
    for y in 0..h {
        for x in 0..w {
            if shield[y * w + x] != 0 {
                out[(h - 1 - y) * w + if mirror { w - 1 - x } else { x }] = 0;
            }
        }
    }
    out
}

/// Even-odd: is (x, y) inside the polygon?
fn in_polygon(x: f64, y: f64, p: &[[f64; 2]]) -> bool {
    let mut c = false;
    let n = p.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let ([xi, yi], [xj, yj]) = (p[i], p[j]);
        if (yi > y) != (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi {
            c = !c;
        }
        j = i;
    }
    c
}

/// The opaque px of `img` inside any of the outlines, 1 each.
pub fn outline_mask(img: &Canvas, polys: &Polys) -> Vec<u8> {
    let (w, h) = (img.width as i64, img.height as i64);
    let mut m = vec![0u8; (w * h) as usize];
    for p in polys {
        let xs = p.iter().map(|q| q[0]);
        let ys = p.iter().map(|q| q[1]);
        let (xmin, xmax) = (xs.clone().fold(f64::INFINITY, f64::min), xs.fold(f64::NEG_INFINITY, f64::max));
        let (ymin, ymax) = (ys.clone().fold(f64::INFINITY, f64::min), ys.fold(f64::NEG_INFINITY, f64::max));
        let ya = 0.max(ymin.floor() as i64);
        let yb = (h - 1).min(ymax.ceil() as i64);
        for y in ya..=yb {
            for x in 0.max(xmin.floor() as i64)..=(w - 1).min(xmax.ceil() as i64) {
                if img.data[((y * w + x) * 4 + 3) as usize] != 0 && in_polygon(x as f64 + 0.5, y as f64 + 0.5, p) {
                    m[(y * w + x) as usize] = 1;
                }
            }
        }
    }
    m
}

/// The most px a scrap of the arm's edge left floating beside its hole has.
const ARM_SCRAP: usize = 24;

/// Take the free arm out of a frame, in place, filled as a hammer's hole is; filled px no path joins to the body and
/// small scraps of the arm's edge beside the hole go too. The px taken out, 1 each.
pub fn remove_shield_arm(out: &mut Canvas, polys: &Polys, from: Option<&[i32]>) -> Vec<u8> {
    let (w, h) = (out.width as i64, out.height as i64);
    let n = (w * h) as usize;
    let m = outline_mask(out, polys);
    remove_weapon(out, &m, None, from.filter(|f| f.len() == n));
    let d = &mut out.data;
    let mut piece = vec![-1i32; n];
    let mut sizes: Vec<usize> = Vec::new();
    let mut near: Vec<bool> = Vec::new();
    let neighbours = |i: usize| {
        let (x, y) = (i as i64 % w, i as i64 / w);
        let mut v = Vec::with_capacity(8);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (xx, yy) = (x + dx, y + dy);
                if (dx != 0 || dy != 0) && xx >= 0 && yy >= 0 && xx < w && yy < h {
                    v.push((yy * w + xx) as usize);
                }
            }
        }
        v
    };
    for i0 in 0..n {
        if m[i0] != 0 || d[i0 * 4 + 3] == 0 || piece[i0] >= 0 {
            continue;
        }
        let k = sizes.len();
        let mut stack = vec![i0];
        piece[i0] = k as i32;
        sizes.push(0);
        near.push(false);
        while let Some(i) = stack.pop() {
            sizes[k] += 1;
            for j in neighbours(i) {
                if m[j] != 0 {
                    near[k] = true;
                } else if d[j * 4 + 3] != 0 && piece[j] < 0 {
                    piece[j] = k as i32;
                    stack.push(j);
                }
            }
        }
    }
    // indexOf(max): the first piece of the largest size; none at all is -1.
    let body = sizes.iter().copied().max().and_then(|mx| sizes.iter().position(|&s| s == mx)).map_or(-1, |b| b as i32);
    let mut joined = vec![0u8; n];
    let mut queue: Vec<usize> = Vec::new();
    for i in 0..n {
        if piece[i] == body {
            joined[i] = 1;
            queue.push(i);
        }
    }
    while let Some(i) = queue.pop() {
        let x = i as i64 % w;
        let cand = [
            if x > 0 { i as i64 - 1 } else { -1 },
            if x < w - 1 { i as i64 + 1 } else { -1 },
            i as i64 - w,
            i as i64 + w,
        ];
        for j in cand {
            if j >= 0 && (j as usize) < n {
                let j = j as usize;
                if m[j] != 0 && joined[j] == 0 && d[j * 4 + 3] != 0 {
                    joined[j] = 1;
                    queue.push(j);
                }
            }
        }
    }
    for i in 0..n {
        let k = piece[i];
        let scrap = k >= 0 && k != body && near[k as usize] && sizes[k as usize] <= ARM_SCRAP;
        if (m[i] != 0 && joined[i] == 0) || scrap {
            d[i * 4..i * 4 + 4].fill(0);
        }
    }
    m
}

/// DONOR-FILL's donor: the idle's picture, the shift to its px from this frame's, and the outlines kept to.
pub struct Donor<'a> {
    pub img: &'a Canvas,
    pub at: [f64; 2],
    pub within: Option<&'a Polys>,
}

/// The hole the free arm left, filled in place from the donor's chest. The px filled, counted.
pub fn fill_from_donor(out: &mut Canvas, hole: &[u8], donor: &Donor) -> usize {
    let w = out.width as i64;
    let dimg = donor.img;
    let (dx, dy) = (donor.at[0], donor.at[1]);
    let mut n = 0;
    for (i, &hv) in hole.iter().enumerate() {
        if hv == 0 || out.data[i * 4 + 3] == 0 {
            continue;
        }
        let (x, y) = ((i as i64 % w) as f64, (i as i64 / w) as f64);
        let (xx, yy) = (x + dx, y + dy);
        if let Some(within) = donor.within {
            if !within.iter().any(|p| in_polygon(x + 0.5, y + 0.5, p)) {
                continue;
            }
        }
        if xx < 0.0 || yy < 0.0 || xx >= dimg.width as f64 || yy >= dimg.height as f64 {
            continue;
        }
        let q = ((yy as i64 * dimg.width as i64 + xx as i64) * 4) as usize;
        if dimg.data[q + 3] == 0 {
            continue;
        }
        out.data[i * 4..i * 4 + 4].copy_from_slice(&dimg.data[q..q + 4]);
        n += 1;
    }
    n
}

/// A graft: the idle's picture, its arm's px, the shift it hangs from this frame's shoulder by.
pub struct Graft<'a> {
    pub img: &'a Canvas,
    pub arm: &'a [u8],
    pub at: [f64; 2],
}

/// The graft's arm laid over a frame, in place. The px it covers, 1 each.
pub fn graft_arm(out: &mut Canvas, from: &Graft) -> Vec<u8> {
    let (w, h) = (out.width as i64, out.height as i64);
    let r = from.img;
    let mut laid = vec![0u8; (w * h) as usize];
    for y in 0..r.height as i64 {
        for x in 0..r.width as i64 {
            let j = (y * r.width as i64 + x) as usize;
            let (xx, yy) = (x as f64 - from.at[0], y as f64 - from.at[1]);
            if from.arm[j] == 0 || xx < 0.0 || yy < 0.0 || xx >= w as f64 || yy >= h as f64 {
                continue;
            }
            let o = (yy as i64 * w + xx as i64) as usize;
            out.data[o * 4..o * 4 + 4].copy_from_slice(&r.data[j * 4..j * 4 + 4]);
            laid[o] = 1;
        }
    }
    laid
}

const FRONT_CUTS: [[i32; 6]; 3] = [[3, 3, 2, 2, 2, 3], [1, 2, 2, 3, 3, 1], [0, 1, 2, 3, 3, 1]];
const SQUARE_CUTS: [[i32; 6]; 3] = [[1, 1, 2, 2, 2, 1], [1, 2, 2, 2, 1, 1], [0, 1, 2, 2, 2, 1]];
/// The cast's four frames with a shield, per view.
pub const SHIELD_CAST: [[i32; 4]; 5] = [[0, 1, 2, 2], [0, 1, 2, 3], [0, 1, 2, 3], [0, 1, 2, 2], [0, 1, 2, 2]];
/// A shot with a shield, per view.
pub const SHIELD_GUN: [i32; 5] = [2, 3, 3, 2, 2];

/// The swing a shield-bearer plays with `code` in this view, or None where it is the weapon's own.
pub fn shield_cut_of(code: Option<&str>, view: i32) -> Option<[i32; 6]> {
    let set = match view {
        0 | 3 | 4 => &SQUARE_CUTS,
        1 => &FRONT_CUTS,
        _ => return None,
    };
    Some(match swing_kind_of(code) {
        "thrust" => set[0],
        "slash" => set[1],
        _ => set[2],
    })
}
