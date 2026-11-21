//! The Dwarven guns' own first-person art: the Thunderlock's seven-frame strip and the Pistolet's six, cut, hardened,
//! gilded or shimmered, and (the Pistolet) the forearm carried on past the cut. Pure pixel laws over decoded RGBA; the
//! caller decodes the PNG and uploads the frames. Port of src/combat/thunderlockArt.js, src/combat/gun/pistoletArt.js
//! and the leaves they read (src/combat/gun/pistolStrip.js, src/combat/gun/gunFlash.js, src/combat/gun/gunSheet.js contentBox/unionBox).
//!
//! Full paths of the JS this module ports: `src/combat/gun/pistolStrip.js`.

use dfo_mw::jsmath::{hypot, js_round};

/// A decoded RGBA image, rows top-down.
#[derive(Clone, Debug, PartialEq)]
pub struct Rgba {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// A box in texels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box2 {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// A strip's shape: `frames` cells of `cell_w` x `cell_h`, side by side.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    pub frames: usize,
    pub cell_w: usize,
    pub cell_h: usize,
}

pub const THUNDERLOCK_STRIP: Strip = Strip { frames: 7, cell_w: 160, cell_h: 98 };
pub const PISTOL_STRIP: Strip = Strip { frames: 6, cell_w: 88, cell_h: 113 };

/// The Thunderlock's seat on the screen: width share, scale, corner offset, raise and the alpha cut.
pub struct ThunderlockArt {
    pub width_pct: f64,
    pub scale: f64,
    pub offset: f64,
    pub raise: f64,
    pub alpha_cut: u8,
}
pub const THUNDERLOCK_ART: ThunderlockArt =
    ThunderlockArt { width_pct: 0.44, scale: 0.44 * 320.0 / 160.0, offset: 0.085, raise: -11.0, alpha_cut: 128 };

/// A store into a Uint8ClampedArray: clamped, rounded half to even, NaN to 0.
fn clamp_u8(x: f64) -> u8 {
    if x.is_nan() || x <= 0.0 {
        return 0;
    }
    if x >= 255.0 {
        return 255;
    }
    let f = x.floor();
    let r = if f + 0.5 < x {
        f + 1.0
    } else if x < f + 0.5 || f % 2.0 == 0.0 {
        f
    } else {
        f + 1.0
    };
    r as u8
}

fn luma_at(d: &[u8], o: usize) -> f64 {
    d[o] as f64 * 0.299 + d[o + 1] as f64 * 0.587 + d[o + 2] as f64 * 0.114
}

/// The enchanted look's tint: brightness kept, the colour pulled toward a cold blue, the bright parts hardest.
pub const MAGIC_TINT: [f64; 5] = [0.42, 0.70, 1.85, 64.0, 0.88];

/// The shimmer over every drawn texel, in place.
pub fn shimmer(img: &mut Rgba) {
    let [tr, tg, tb, lift, pull] = MAGIC_TINT;
    let d = &mut img.data;
    for i in (0..d.len()).step_by(4) {
        if d[i + 3] == 0 {
            continue;
        }
        let lum = luma_at(d, i) / 255.0;
        let k = pull * (0.35 + 0.65 * lum);
        let glow = lift * lum * lum;
        let (r, g, b) = (d[i] as f64, d[i + 1] as f64, d[i + 2] as f64);
        d[i] = clamp_u8(r * (1.0 - k) + (r * tr + glow) * k);
        d[i + 1] = clamp_u8(g * (1.0 - k) + (g * tg + glow) * k);
        d[i + 2] = clamp_u8(b * (1.0 - k) + (b * tb + glow).min(255.0) * k);
    }
}

/// Gold leaf, darkest to brightest.
pub const GILD_RAMP: [[f64; 3]; 7] = [
    [52.0, 30.0, 4.0],
    [110.0, 72.0, 10.0],
    [172.0, 122.0, 24.0],
    [226.0, 176.0, 46.0],
    [252.0, 214.0, 90.0],
    [255.0, 240.0, 160.0],
    [255.0, 255.0, 236.0],
];

fn gold_at(t: f64) -> [f64; 3] {
    let u = t.clamp(0.0, 1.0) * (GILD_RAMP.len() - 1) as f64;
    let i = ((GILD_RAMP.len() - 2) as f64).min(u.floor()) as usize;
    let f = u - i as f64;
    std::array::from_fn(|k| GILD_RAMP[i][k] * (1.0 - f) + GILD_RAMP[i + 1][k] * f)
}

/// Gild one frame in place: every texel `keep` names pulled toward the gold ramp by its lightness. Alpha untouched.
pub fn gild_frame(img: &mut Rgba, keep: &[u8]) {
    let d = &mut img.data;
    for (i, &kp) in keep.iter().enumerate().take(img.width * img.height) {
        let o = i * 4;
        if kp == 0 || d[o + 3] == 0 {
            continue;
        }
        let lum = luma_at(d, o) / 255.0;
        let k = 0.55 + 0.45 * lum;
        let c = gold_at(0.02 + 1.08 * lum.powf(0.9));
        for ch in 0..3 {
            d[o + ch] = clamp_u8(d[o + ch] as f64 * (1.0 - k) + c[ch] * k);
        }
    }
}

/// Hue (degrees), saturation and lightness of one texel.
fn hsl(d: &[u8], o: usize) -> (f64, f64, f64) {
    let (r, g, b) = (d[o] as f64 / 255.0, d[o + 1] as f64 / 255.0, d[o + 2] as f64 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let (l, dl) = ((mx + mn) / 2.0, mx - mn);
    if dl == 0.0 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 { dl / (2.0 - mx - mn) } else { dl / (mx + mn) };
    let h = if mx == r {
        (g - b) / dl + if g < b { 6.0 } else { 0.0 }
    } else if mx == g {
        (b - r) / dl + 2.0
    } else {
        (r - g) / dl + 4.0
    } * 60.0;
    (h, s, l)
}

/// The luma at or past which a texel is the flash's white-hot core.
pub const FLASH_LUMA: f64 = 215.0;

const NB: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

fn flood(img: &Rgba, seeds: Vec<usize>, into: &mut [u8], ok: &dyn Fn(usize) -> bool) {
    let (w, h, data) = (img.width as i64, img.height as i64, &img.data);
    for &i in &seeds {
        into[i] = 1;
    }
    let mut st = seeds;
    while let Some(i) = st.pop() {
        let (x, y) = (i as i64 % w, i as i64 / w);
        for (dx, dy) in NB {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                continue;
            }
            let j = (ny * w + nx) as usize;
            if into[j] == 0 && data[j * 4 + 3] >= 128 && ok(j) {
                into[j] = 1;
                st.push(j);
            }
        }
    }
}

/// The flash's body: the largest 8-connected white-hot region, first in scan order on a tie. None with no flash.
pub fn flash_body(img: &Rgba) -> Option<Vec<u8>> {
    let n = img.width * img.height;
    let hot = |i: usize| luma_at(&img.data, i * 4) >= FLASH_LUMA;
    let mut seen = vec![0u8; n];
    let (mut body, mut size) = (None, 0);
    for i in 0..n {
        if seen[i] != 0 || img.data[i * 4 + 3] < 128 || !hot(i) {
            continue;
        }
        let mut one = vec![0u8; n];
        flood(img, vec![i], &mut one, &hot);
        let mut c = 0;
        for k in 0..n {
            if one[k] != 0 {
                seen[k] = 1;
                c += 1;
            }
        }
        if c > size {
            size = c;
            body = Some(one);
        }
    }
    body
}

/// The centre of the flash's body, as fractions of the image.
pub fn flash_body_point(img: &Rgba) -> Option<(f64, f64)> {
    let body = flash_body(img)?;
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
    for (i, &b) in body.iter().enumerate() {
        if b != 0 {
            sx += (i % img.width) as f64 + 0.5;
            sy += (i / img.width) as f64 + 0.5;
            n += 1.0;
        }
    }
    Some((sx / n / img.width as f64, sy / n / img.height as f64))
}

/// The flash and the flame grown out of its core: never gilded.
pub fn flash_mask(img: &Rgba) -> Vec<u8> {
    let n = img.width * img.height;
    let mut mask = vec![0u8; n];
    let Some(body) = flash_body(img) else { return mask };
    let seeds = (0..n).filter(|&k| body[k] != 0).collect();
    let d = &img.data;
    flood(img, seeds, &mut mask, &|j| d[j * 4] >= 245 && luma_at(d, j * 4) >= 150.0);
    mask
}

/// The tight box round every texel with any alpha.
pub fn content_box(img: &Rgba) -> Option<Box2> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, None, 0);
    for y in 0..img.height {
        for x in 0..img.width {
            if img.data[(y * img.width + x) * 4 + 3] == 0 {
                continue;
            }
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = Some(x1.map_or(x, |v: usize| v.max(x)));
            y1 = y1.max(y);
        }
    }
    x1.map(|x1| Box2 { x: x0, y: y0, w: x1 - x0 + 1, h: y1 - y0 + 1 })
}

/// The one box all the boxes share.
pub fn union_box(boxes: &[Option<Box2>]) -> Option<Box2> {
    let live: Vec<&Box2> = boxes.iter().flatten().collect();
    let x0 = live.iter().map(|b| b.x).min()?;
    let y0 = live.iter().map(|b| b.y).min()?;
    let x1 = live.iter().map(|b| b.x + b.w).max()?;
    let y1 = live.iter().map(|b| b.y + b.h).max()?;
    Some(Box2 { x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
}

pub fn strip_cell_rect(i: usize, strip: Strip) -> Box2 {
    Box2 { x: i * strip.cell_w, y: 0, w: strip.cell_w, h: strip.cell_h }
}

/// Alpha to 0 or 255 at `cut`; answers how many soft texels were cleared.
pub fn harden_alpha(img: &mut Rgba, cut: u8) -> usize {
    let mut cleared = 0;
    for p in (3..img.data.len()).step_by(4) {
        if img.data[p] >= cut {
            img.data[p] = 255;
        } else {
            if img.data[p] != 0 {
                cleared += 1;
            }
            img.data[p] = 0;
        }
    }
    cleared
}

pub fn crop_image(img: &Rgba, b: Box2) -> Rgba {
    let mut data = Vec::with_capacity(b.w * b.h * 4);
    for y in 0..b.h {
        let src = ((y + b.y) * img.width + b.x) * 4;
        data.extend_from_slice(&img.data[src..src + b.w * 4]);
    }
    Rgba { width: b.w, height: b.h, data }
}

/// How far the Pistolet's canvas grows right and down for the bled forearm.
pub const PISTOL_BLEED: (usize, usize) = (96, 64);
pub const ARM_LEAN_ROWS: usize = 28;
pub const EDGE_GAP: usize = 4;

/// The forearm's lean off the frame's last rows: a unit (right, down) vector, never leaning back left.
pub fn arm_lean(img: &Rgba, rows: usize) -> Option<[f64; 2]> {
    let (w, h) = (img.width, img.height);
    let mut pts = Vec::new();
    for y in h.saturating_sub(rows)..h {
        if let Some(x) = (0..w).find(|&x| img.data[(y * w + x) * 4 + 3] >= 128) {
            pts.push((x as f64, y as f64));
        }
    }
    if pts.len() < 2 {
        return None;
    }
    let n = pts.len() as f64;
    let mx = pts.iter().fold(0.0, |s, p| s + p.0) / n;
    let my = pts.iter().fold(0.0, |s, p| s + p.1) / n;
    let (mut num, mut den) = (0.0, 0.0);
    for &(x, y) in &pts {
        num += (x - mx) * (y - my);
        den += (y - my) * (y - my);
    }
    if !(den > 0.0) {
        return None;
    }
    let b = (num / den).max(0.0);
    let len = hypot(&[b, 1.0]);
    Some([b / len, 1.0 / len])
}

/// The cut edge's source texels (byte offsets, -1 for empty), gaps of up to EDGE_GAP filled from the nearer side.
fn cut_edge(data: &[u8], len: usize, at: impl Fn(usize) -> usize) -> Vec<i64> {
    let mut src: Vec<i64> = (0..len).map(|i| if data[at(i) + 3] >= 128 { at(i) as i64 } else { -1 }).collect();
    let mut i = 0;
    while i < len {
        if src[i] >= 0 {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < len && src[j] < 0 {
            j += 1;
        }
        if i > 0 && j < len && j - i <= EDGE_GAP {
            for k in i..j {
                src[k] = if k - (i - 1) <= j - k { src[i - 1] } else { src[j] };
            }
        }
        i = j;
    }
    src
}

/// The frame on a canvas grown right and down, the forearm carried on past the cut along `lean`.
pub fn bleed_arm(img: &Rgba, lean: Option<[f64; 2]>, bleed: (usize, usize)) -> Rgba {
    let (w, h, data) = (img.width, img.height, &img.data);
    let (ww, hh) = (w + bleed.0, h + bleed.1);
    let mut out = vec![0u8; ww * hh * 4];
    for y in 0..h {
        out[y * ww * 4..y * ww * 4 + w * 4].copy_from_slice(&data[y * w * 4..(y + 1) * w * 4]);
    }
    let Some([dx, dy]) = lean else { return Rgba { width: ww, height: hh, data: out } };
    let right = cut_edge(data, h, |y| (y * w + w - 1) * 4);
    let bottom = cut_edge(data, w, |x| ((h - 1) * w + x) * 4);
    for y in 0..hh {
        for x in (if y < h { w } else { 0 })..ww {
            let tx = if x >= w {
                if dx > 1e-6 {
                    (x as f64 - (w as f64 - 1.0)) / dx
                } else {
                    f64::INFINITY
                }
            } else {
                0.0
            };
            let ty = if y >= h { (y as f64 - (h as f64 - 1.0)) / dy } else { 0.0 };
            let t = tx.max(ty);
            if !t.is_finite() {
                continue;
            }
            let qx = js_round(x as f64 - t * dx);
            let qy = js_round(y as f64 - t * dy);
            if qx < 0.0 || qy < 0.0 || qx >= w as f64 || qy >= h as f64 {
                continue;
            }
            let o = if tx >= ty { right[qy as usize] } else { bottom[qx as usize] };
            if o < 0 {
                continue;
            }
            let (o, d) = (o as usize, (y * ww + x) * 4);
            out[d..d + 4].copy_from_slice(&data[o..o + 4]);
        }
    }
    Rgba { width: ww, height: hh, data: out }
}

/// One Pistolet cell, cut and hardened; answers it and its soft texel count.
pub fn cut_cell(strip: &Rgba, i: usize, cut: u8) -> (Rgba, usize) {
    let mut img = crop_image(strip, strip_cell_rect(i, PISTOL_STRIP));
    let soft = harden_alpha(&mut img, cut);
    (img, soft)
}

/// The Pistolet's frames cut, their boxes, the rest frame's anchor and lean, the bled frames and their union.
pub struct PistolFrameSet {
    pub cells: Vec<Rgba>,
    pub boxes: Vec<Option<Box2>>,
    pub anchor: Box2,
    pub lean: Option<[f64; 2]>,
    pub bled: Vec<Rgba>,
    pub union: Option<Box2>,
    pub soft: usize,
}

pub fn pistol_frame_set(strip: &Rgba, cut: u8) -> Option<PistolFrameSet> {
    let (cells, softs): (Vec<Rgba>, Vec<usize>) = (0..PISTOL_STRIP.frames).map(|i| cut_cell(strip, i, cut)).unzip();
    let boxes: Vec<Option<Box2>> = cells.iter().map(content_box).collect();
    let anchor = boxes[0]?;
    let lean = arm_lean(&cells[0], ARM_LEAN_ROWS);
    let bled: Vec<Rgba> = cells.iter().map(|c| bleed_arm(c, lean, PISTOL_BLEED)).collect();
    let union = union_box(&bled.iter().map(content_box).collect::<Vec<_>>());
    Some(PistolFrameSet { cells, boxes, anchor, lean, bled, union, soft: softs.iter().sum() })
}

/// The Thunderlock's gold keep: the gun's brass alone, never the flash, the flame, the smoke, the gloves or the sleeve.
pub fn thunderlock_gild_keep(img: &Rgba) -> Vec<u8> {
    let flame = flash_mask(img);
    let d = &img.data;
    (0..img.width * img.height)
        .map(|i| {
            let o = i * 4;
            if d[o + 3] < 128 || flame[i] != 0 || luma_at(d, o) >= FLASH_LUMA {
                return 0;
            }
            let (hue, s, l) = hsl(d, o);
            u8::from((32.0..=60.0).contains(&hue) && s >= 0.5 && l >= 0.32)
        })
        .collect()
}

pub const TL_SHIMMER_LUMA: f64 = 160.0;

/// The Thunderlock's enchanted look in place: the shimmer on the brass and on everything drawn bright.
pub fn thunderlock_shimmer(img: &mut Rgba) {
    let keep = thunderlock_gild_keep(img);
    let mut sh = img.clone();
    shimmer(&mut sh);
    let d = &mut img.data;
    for (i, &k) in keep.iter().enumerate() {
        let o = i * 4;
        if d[o + 3] != 0 && (k != 0 || luma_at(d, o) >= TL_SHIMMER_LUMA) {
            d[o..o + 3].copy_from_slice(&sh.data[o..o + 3]);
        }
    }
}

/// A gun's frames as drawn: the frames, the anchor and union boxes, and the muzzle as fractions of the union.
pub struct GunArtSet {
    pub frames: Vec<Rgba>,
    pub anchor: Box2,
    pub union: Box2,
    pub muzzle: Option<(f64, f64)>,
    pub lean: Option<[f64; 2]>,
}

/// The Thunderlock's seven frames in their look. None unless the strip is exactly seven 160x98 cells with a rest frame.
pub fn thunderlock_frames(strip: &Rgba, gilded: bool, magic: bool) -> Option<GunArtSet> {
    let s = THUNDERLOCK_STRIP;
    if strip.width != s.frames * s.cell_w || strip.height != s.cell_h {
        return None;
    }
    let cells: Vec<Rgba> = (0..s.frames)
        .map(|i| {
            let mut c = crop_image(strip, strip_cell_rect(i, s));
            harden_alpha(&mut c, THUNDERLOCK_ART.alpha_cut);
            c
        })
        .collect();
    content_box(&cells[0])?;
    let muzzle = flash_body_point(&cells[1]);
    let frames = cells
        .into_iter()
        .map(|mut c| {
            if gilded {
                let keep = thunderlock_gild_keep(&c);
                gild_frame(&mut c, &keep);
            } else if magic {
                thunderlock_shimmer(&mut c);
            }
            c
        })
        .collect();
    let canvas = Box2 { x: 0, y: 0, w: s.cell_w, h: s.cell_h };
    Some(GunArtSet { frames, anchor: canvas, union: canvas, muzzle, lean: None })
}

/// A Pistolet texel's class for the gilding: brass 'O', teal grip 'T', steel and outlines 'g' '#' '?', leather 'B',
/// skin 'S', empty '.'.
fn pixel_class(d: &[u8], o: usize) -> u8 {
    if d[o + 3] < 128 {
        return b'.';
    }
    let (r, g, b) = (d[o] as f64 / 255.0, d[o + 1] as f64 / 255.0, d[o + 2] as f64 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = (mx + mn) / 2.0;
    if l < 0.12 {
        return b'#';
    }
    let delta = mx - mn;
    let s = if delta == 0.0 {
        0.0
    } else if l > 0.5 {
        delta / (2.0 - mx - mn)
    } else {
        delta / (mx + mn)
    };
    if s < 0.12 {
        return b'g';
    }
    let h = if mx == r {
        (g - b) / delta + if g < b { 6.0 } else { 0.0 }
    } else if mx == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    } * 60.0;
    if h > 150.0 && h < 210.0 {
        b'T'
    } else if h > 15.0 && h < 55.0 && l > 0.45 && s > 0.45 {
        b'O'
    } else if h > 15.0 && h < 45.0 && l < 0.45 {
        b'B'
    } else if h > 15.0 && h < 55.0 {
        b'S'
    } else {
        b'?'
    }
}

/// The texels a gilded Pistolet gilds: the pistol's, never the hand's, the flash, or the grey sleeve reached from the
/// frame's bottom-right corner.
pub fn pistolet_gild_keep(img: &Rgba) -> Vec<u8> {
    let (w, h) = (img.width, img.height);
    let cls: Vec<u8> = (0..w * h).map(|i| pixel_class(&img.data, i * 4)).collect();
    let mut sleeve = vec![0u8; w * h];
    let mut stack = Vec::new();
    let corner = w * h - 1;
    if cls[corner] == b'g' {
        sleeve[corner] = 1;
        stack.push(corner);
    }
    while let Some(i) = stack.pop() {
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                continue;
            }
            let j = ny as usize * w + nx as usize;
            if sleeve[j] == 0 && cls[j] == b'g' {
                sleeve[j] = 1;
                stack.push(j);
            }
        }
    }
    let flame = flash_mask(img);
    (0..w * h)
        .map(|i| {
            let c = cls[i];
            u8::from(flame[i] == 0 && (c == b'O' || c == b'T' || (matches!(c, b'g' | b'#' | b'?') && sleeve[i] == 0)))
        })
        .collect()
}

/// Where the barrel ends: the centroid of every white-hot texel, as fractions of the image. None with no flash.
pub fn flash_point(lit: &Rgba) -> Option<(f64, f64)> {
    let (w, h) = (lit.width, lit.height);
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
    for y in 0..h {
        for x in 0..w {
            let o = (y * w + x) * 4;
            if lit.data[o + 3] == 0 || luma_at(&lit.data, o) < FLASH_LUMA {
                continue;
            }
            sx += x as f64 + 0.5;
            sy += y as f64 + 0.5;
            n += 1.0;
        }
    }
    (n > 0.0).then(|| (sx / n / w as f64, sy / n / h as f64))
}

/// The Pistolet's alpha cut (PISTOLET_FEEL.alphaCut).
pub const PISTOLET_ALPHA_CUT: u8 = 128;

/// The Pistolet's six frames as drawn: in their look, the forearm bled past the cut, cropped to the union. `anchor` is
/// the rest frame's own box. None for a strip with nothing on it.
pub fn bled_frames(strip: &Rgba, gilded: bool, magic: bool, cut: u8) -> Option<GunArtSet> {
    let set = pistol_frame_set(strip, cut)?;
    let union = set.union?;
    let frames = set
        .cells
        .iter()
        .zip(&set.bled)
        .map(|(f, b)| {
            let looked = if gilded || magic {
                let mut own = f.clone();
                if gilded {
                    let keep = pistolet_gild_keep(&own);
                    gild_frame(&mut own, &keep);
                } else {
                    shimmer(&mut own);
                }
                bleed_arm(&own, set.lean, PISTOL_BLEED)
            } else {
                b.clone()
            };
            crop_image(&looked, union)
        })
        .collect();
    let muzzle = flash_point(&crop_image(&set.bled[1], union));
    Some(GunArtSet { frames, anchor: set.anchor, union, muzzle, lean: set.lean })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamped_store_rounds_half_to_even() {
        assert_eq!([clamp_u8(0.5), clamp_u8(1.5), clamp_u8(2.5), clamp_u8(-3.0), clamp_u8(300.0)], [0, 2, 2, 0, 255]);
        assert_eq!(clamp_u8(f64::NAN), 0);
    }
}
