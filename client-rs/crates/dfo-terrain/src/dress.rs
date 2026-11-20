//! The ground's dress past the Bay (`src/world/tamriel/groundDress.js`): a zone's own colours laid over the ground set
//! the game draws, keeping the set's grain, its tiles' shapes and its transitions. A texel's class (DFU's four bases and
//! the town's paving) is read off the set's solid records, softly where a transition blends them; a dressed class is a
//! gradient map of the zone's ramp at the texel's own light. Water, its alpha and the paving are never dressed.
//!
//! **Departure:** the JS dresses a record a band of rows at a time (a generator the build's breather walks between
//! frames); this dresses a record whole, in the same order and the same arithmetic, so the texels are the JS's.

use crate::surface::hypot;

/// `Math.round`: the nearest integer, a half toward +infinity.
fn js_round(v: f64) -> f64 {
    let f = v.floor();
    if v - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// The classes, in prototype order: DFU's four tile bases and the town's paving.
pub const DRESS_CLASSES: [&str; 5] = ["water", "dirt", "grass", "stone", "paving"];
/// Each class's solid record in a ground set.
pub const CLASS_RECORDS: [usize; 5] = [0, 1, 2, 3, 46];
/// How finely a ramp's luminance is read.
pub const RAMP_STEPS: usize = 64;

/// The dials (bible/03-World/Tamriel-Lands.md, "The ground").
pub mod dials {
    pub const CONTRAST: f64 = 1.0;
    pub const REACH: [f64; 2] = [0.55, 1.6];
    pub const KEEP: f64 = 0.22;
    pub const SOFT: f64 = 0.5;
    pub const SOFT_MIN: f64 = 0.02;
    pub const BLUR: f64 = 0.045;
    pub const CRISP: f64 = 0.15;
    pub const PRESENT: f64 = 0.02;
    pub const FLECK_TEXELS: f64 = 1.0;
    pub const FLECK_BLEND: f64 = 0.8;
    pub const ALBEDO: f64 = 0.7;
    pub const VIVID: f64 = 1.25;
}
use dials::*;

/// The paving's records and the only classes their texels are of.
fn paved_classes(record: usize) -> Option<&'static [usize]> {
    match record {
        46 => Some(&[4]),
        47 => Some(&[1, 4]),
        55 => Some(&[2, 4]),
        _ => None,
    }
}

/// One record of a ground set: RGBA, row-major.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Layer {
    pub width: usize,
    pub height: usize,
    pub colors: Vec<u8>,
}

/// A material's fleck: its colours and the share of cells it takes.
#[derive(Clone, Debug, Default)]
pub struct FleckSpec {
    pub colors: Vec<[f64; 3]>,
    pub share: f64,
}
/// A class's material: its ramp's stops (0..255 colours, darkest first), and its dials where it sets its own.
#[derive(Clone, Debug, Default)]
pub struct Material {
    pub ramp: Vec<[f64; 3]>,
    pub keep: Option<f64>,
    pub contrast: Option<f64>,
    pub fleck: Option<FleckSpec>,
}
/// A zone's dress (tamrielLands.js LANDS' `ground`).
#[derive(Clone, Debug, Default)]
pub struct Dress {
    pub dirt: Option<Material>,
    pub grass: Option<Material>,
    pub stone: Option<Material>,
}

/// '#rrggbb' as [r, g, b], 0..255: the JS's parseInt, its leading hex digits (none reads as black).
pub fn hex_rgb(h: &str) -> [f64; 3] {
    let s = h.replacen('#', "", 1);
    let digits: String = s.chars().take_while(|c| c.is_ascii_hexdigit()).take(8).collect();
    let v = u32::from_str_radix(&digits, 16).unwrap_or(0);
    [((v >> 16) & 255) as f64, ((v >> 8) & 255) as f64, (v & 255) as f64]
}

/// A material's ramp at `t` (0 its darkest stop, 1 its lightest - its stops evenly spaced).
pub fn ramp_at(stops: &[[f64; 3]], t: f64) -> [f64; 3] {
    let n = stops.len() as f64 - 1.0;
    if n <= 0.0 {
        return stops[0];
    }
    let f = n.min((t * n).max(0.0));
    let i = (n - 1.0).min(f.floor());
    let u = f - i;
    let (a, b) = (stops[i as usize], stops[i as usize + 1]);
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
}

fn lum_of(r: f64, g: f64, b: f64) -> f64 {
    0.299 * r + 0.587 * g + 0.114 * b
}

/// A class's prototype: its solid record's mean colour, its luminance's mean and spread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Proto {
    pub rgb: [f64; 3],
    pub lum: f64,
    pub sd: f64,
}

/// A set's prototypes, DRESS_CLASSES' order (None for a class whose record the set does not carry).
pub fn set_prototypes(layers: &[Layer]) -> [Option<Proto>; 5] {
    CLASS_RECORDS.map(|rec| {
        let l = layers.get(rec)?;
        let n = l.width * l.height;
        if n == 0 {
            return None;
        }
        let (mut r, mut g, mut b, mut s, mut s2) = (0f64, 0f64, 0f64, 0f64, 0f64);
        for px in l.colors[..n * 4].chunks_exact(4) {
            let (cr, cg, cb) = (px[0] as f64, px[1] as f64, px[2] as f64);
            let lum = lum_of(cr, cg, cb);
            r += cr;
            g += cg;
            b += cb;
            s += lum;
            s2 += lum * lum;
        }
        let n = n as f64;
        let lum = s / n;
        Some(Proto { rgb: [r / n, g / n, b / n], lum, sd: (s2 / n - lum * lum).max(0.0).sqrt() })
    })
}

/// A fleck cell's hash, 0..1 (murmur3's finaliser over the cell, the record and the salt).
pub fn fleck_draw(cx: i32, cy: i32, record: i32, salt: i32) -> f64 {
    let mut h = (cx as u32).wrapping_mul(0x9e3779b1)
        ^ (cy as u32).wrapping_mul(0x85ebca77)
        ^ (record.wrapping_add(0x27d4eb2f) as u32).wrapping_mul(0xc2b2ae3d)
        ^ (salt as u32).wrapping_mul(0x165667b1);
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}

/// A compiled fleck.
#[derive(Clone, Debug)]
pub struct Fleck {
    pub colors: Vec<[f64; 3]>,
    pub share: f64,
    pub salt: i32,
}
/// A class's material made ready: its stops (made vivid), its monotone luminance and its middle's.
#[derive(Clone, Debug)]
pub struct Compiled {
    pub stops: Vec<[f64; 3]>,
    pub lum: Vec<f64>,
    pub mid: f64,
    pub keep: f64,
    pub contrast: f64,
    pub fleck: Option<Fleck>,
}

/// A dress made ready, by class (None a class left as the set paints it - water and paving always).
pub fn compile_dress(dress: &Dress) -> [Option<Compiled>; 5] {
    std::array::from_fn(|c| {
        let m = match c {
            1 => dress.dirt.as_ref(),
            2 => dress.grass.as_ref(),
            3 => dress.stone.as_ref(),
            _ => None,
        }?;
        if m.ramp.is_empty() {
            return None;
        }
        let stops: Vec<[f64; 3]> = m
            .ramp
            .iter()
            .map(|c| {
                let l = lum_of(c[0], c[1], c[2]);
                c.map(|v| l + (v - l) * VIVID)
            })
            .collect();
        let mut lum = vec![0f64; RAMP_STEPS + 1];
        for i in 0..=RAMP_STEPS {
            let at = ramp_at(&stops, i as f64 / RAMP_STEPS as f64);
            lum[i] = (if i > 0 { lum[i - 1] } else { 0.0 }).max(lum_of(at[0], at[1], at[2]));
        }
        let fleck = m.fleck.as_ref().filter(|f| f.share > 0.0 && !f.colors.is_empty()).map(|f| Fleck {
            colors: f.colors.clone(),
            share: f.share,
            salt: c as i32 * 131 + 7,
        });
        Some(Compiled {
            mid: lum[RAMP_STEPS >> 1],
            stops,
            lum,
            keep: m.keep.unwrap_or(KEEP),
            contrast: m.contrast.unwrap_or(CONTRAST),
            fleck,
        })
    })
}

/// The classes a record's texels may be of, among those whose prototypes stand.
fn record_classes(layer: &Layer, record: usize, protos: &[Option<Proto>; 5]) -> Vec<usize> {
    let solid = [record];
    let pool: &[usize] = paved_classes(record).unwrap_or(if record < 4 { &solid } else { &[0, 1, 2, 3] });
    let pool: Vec<usize> = pool.iter().copied().filter(|&c| protos[c].is_some()).collect();
    if pool.len() <= 1 {
        return pool;
    }
    let p: Vec<[f64; 3]> = pool.iter().map(|&c| protos[c].unwrap().rgb).collect();
    let n = layer.width * layer.height;
    let mut near = vec![0usize; pool.len()];
    for px in layer.colors[..n * 4].chunks_exact(4) {
        let (r, g, b) = (px[0] as f64, px[1] as f64, px[2] as f64);
        let (mut best, mut bd) = (0, f64::INFINITY);
        for (i, q) in p.iter().enumerate() {
            let (dr, dg, db) = (r - q[0], g - q[1], b - q[2]);
            let d = dr * dr + dg * dg + db * db;
            if d < bd {
                bd = d;
                best = i;
            }
        }
        near[best] += 1;
    }
    let kept: Vec<usize> =
        pool.iter().zip(&near).filter(|(_, &k)| k as f64 >= n as f64 * PRESENT).map(|(&c, _)| c).collect();
    if !kept.is_empty() {
        return kept;
    }
    let top = *near.iter().max().unwrap();
    vec![pool[near.iter().position(|&k| k == top).unwrap()]]
}

/// Where on a ramp (its monotone luminance) a luminance falls: `t`, and `k` the end colour's scale past either end.
pub fn ramp_for(lum: &[f64], target: f64) -> (f64, f64) {
    let n = lum.len() - 1;
    if target <= lum[0] {
        return (0.0, REACH[0].max(target / lum[0].max(1e-3)));
    }
    if target >= lum[n] {
        return (1.0, REACH[1].min(target / lum[n].max(1e-3)));
    }
    let (mut lo, mut hi) = (0, n);
    while hi - lo > 1 {
        let mid = (lo + hi) >> 1;
        if lum[mid] <= target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let span = lum[hi] - lum[lo];
    ((lo as f64 + if span > 0.0 { (target - lum[lo]) / span } else { 0.0 }) / n as f64, 1.0)
}

const LUT_STEPS: usize = 2048;

/// A class's transform, tabled over a texel's luminance (f32 tables, as the JS's Float32Arrays).
struct Lut {
    r: Vec<f32>,
    g: Vec<f32>,
    b: Vec<f32>,
    t: Vec<f32>,
    scale: f64,
    keep: f64,
    p: [f64; 3],
    lum: f64,
}

fn class_lut(m: &Compiled, p: &Proto, light: f64) -> Lut {
    let n = LUT_STEPS;
    let (mut r, mut g, mut b, mut t) = (vec![0f32; n + 1], vec![0f32; n + 1], vec![0f32; n + 1], vec![0f32; n + 1]);
    for j in 0..=n {
        let l = (j as f64 * 256.0) / n as f64;
        let (at_t, at_k) = ramp_for(&m.lum, m.mid * libm::pow(l.max(1.0) / p.lum.max(1.0), m.contrast));
        let ramp = ramp_at(&m.stops, at_t);
        r[j] = (ramp[0] * at_k * light) as f32;
        g[j] = (ramp[1] * at_k * light) as f32;
        b[j] = (ramp[2] * at_k * light) as f32;
        t[j] = at_t as f32;
    }
    Lut { r, g, b, t, scale: n as f64 / 256.0, keep: m.keep, p: p.rgb, lum: p.lum }
}

/// A share map blurred in place by a box `r` texels each way, rows then columns, clamped at the edges.
pub fn box_blur(a: &mut [f32], w: usize, h: usize, r: usize, tmp: &mut [f32]) {
    let k = 1.0 / (2 * r + 1) as f64;
    let (wi, hi, ri) = (w as isize, h as isize, r as isize);
    let cl = |v: isize, top: isize| v.clamp(0, top - 1) as usize;
    for y in 0..h {
        let row = y * w;
        let mut sum = 0f64;
        for d in -ri..=ri {
            sum += a[row + cl(d, wi)] as f64;
        }
        for x in 0..wi {
            tmp[row + x as usize] = (sum * k) as f32;
            sum += a[row + cl(x + ri + 1, wi)] as f64 - a[row + cl(x - ri, wi)] as f64;
        }
    }
    for x in 0..w {
        let mut sum = 0f64;
        for d in -ri..=ri {
            sum += tmp[cl(d, hi) * w + x] as f64;
        }
        for y in 0..hi {
            a[y as usize * w + x] = (sum * k) as f32;
            sum += tmp[cl(y + ri + 1, hi) * w + x] as f64 - tmp[cl(y - ri, hi) * w + x] as f64;
        }
    }
}

fn crisp_share(s: f64) -> f64 {
    1f64.min(0f64.max((s - CRISP) / (1.0 - 2.0 * CRISP)))
}

/// A transition's shares: for each class a record may hold, how much of each texel is that class.
fn transition_shares(layer: &Layer, classes: &[usize], protos: &[Option<Proto>; 5]) -> Vec<Vec<f32>> {
    let p: Vec<[f64; 3]> = classes.iter().map(|&c| protos[c].unwrap().rgb).collect();
    let mut near = f64::INFINITY;
    for i in 0..p.len() {
        for j in i + 1..p.len() {
            let (a, b) = (p[i], p[j]);
            near = near.min(hypot(&[a[0] - b[0], a[1] - b[1], a[2] - b[2]]) / 255.0);
        }
    }
    let width = SOFT_MIN.max(near * SOFT);
    let inv2 = 1.0 / (2.0 * width * width * 255.0 * 255.0);
    let (w, h) = (layer.width, layer.height);
    let n = w * h;
    let nc = classes.len();
    let mut maps = vec![vec![0f32; n]; nc];
    let src = &layer.colors;
    for k in 0..n {
        let o = k * 4;
        let (r, g, b) = (src[o] as f64, src[o + 1] as f64, src[o + 2] as f64);
        let (mut best, mut bd, mut sum) = (0, f64::INFINITY, 0f64);
        for (i, q) in p.iter().enumerate() {
            let (dr, dg, db) = (r - q[0], g - q[1], b - q[2]);
            let d = dr * dr + dg * dg + db * db;
            if d < bd {
                bd = d;
                best = i;
            }
            // the JS's `sum += maps[i][k] = exp(...)`: the sum takes the f64, the map its f32
            let e = libm::exp(-d * inv2);
            maps[i][k] = e as f32;
            sum += e;
        }
        if sum.is_nan() || sum <= 1e-12 {
            for m in maps.iter_mut() {
                m[k] = 0.0;
            }
            maps[best][k] = 1.0;
            sum = 1.0;
        }
        for m in maps.iter_mut() {
            m[k] = (m[k] as f64 / sum) as f32;
        }
    }
    let r = 1usize.max(js_round(w as f64 * BLUR) as usize);
    let mut tmp = vec![0f32; n];
    for m in maps.iter_mut() {
        box_blur(m, w, h, r, &mut tmp);
    }
    for k in 0..n {
        let sum: f64 = maps.iter().map(|m| m[k] as f64).sum();
        if sum.is_nan() || sum <= 0.0 {
            continue;
        }
        let crisp: f64 = maps.iter().map(|m| crisp_share(m[k] as f64 / sum)).sum();
        for m in maps.iter_mut() {
            let s = m[k] as f64 / sum;
            m[k] = (if crisp > 0.0 { crisp_share(s) / crisp } else { s }) as f32;
        }
    }
    maps
}

/// One record dressed: a new layer (alpha kept), or None where no class it holds is dressed. `light` the ramps' share
/// as they are laid (the albedo's, times the set's exposure).
pub fn dress_record(
    layer: &Layer,
    record: usize,
    mats: &[Option<Compiled>; 5],
    protos: &[Option<Proto>; 5],
    light: f64,
) -> Option<Layer> {
    if layer.width == 0 || layer.height == 0 {
        return None;
    }
    let classes = record_classes(layer, record, protos);
    if !classes.iter().any(|&c| mats[c].is_some()) {
        return None;
    }
    let (w, h) = (layer.width, layer.height);
    let src = &layer.colors;
    let mut out = vec![0u8; w * h * 4];
    let shares = if classes.len() > 1 { Some(transition_shares(layer, &classes, protos)) } else { None };
    let luts: Vec<Option<Lut>> =
        classes.iter().map(|&c| mats[c].as_ref().map(|m| class_lut(m, protos[c].as_ref().unwrap(), light))).collect();
    let flecks: Vec<Option<&Fleck>> =
        classes.iter().map(|&c| mats[c].as_ref().and_then(|m| m.fleck.as_ref())).collect();
    let cell = 1f64.max(js_round((FLECK_TEXELS * w as f64) / 128.0));
    for y in 0..h {
        for x in 0..w {
            let k = y * w + x;
            let o = k * 4;
            let (sr, sg, sb) = (src[o] as f64, src[o + 1] as f64, src[o + 2] as f64);
            let l = lum_of(sr, sg, sb);
            let (mut r, mut g, mut b, mut f_share, mut fi, mut f_t) = (0f64, 0f64, 0f64, 0f64, None, 0.5);
            for (i, lut) in luts.iter().enumerate() {
                let wi = shares.as_ref().map_or(1.0, |s| s[i][k] as f64);
                if wi.is_nan() || wi <= 0.0 {
                    continue;
                }
                let Some(t) = lut else {
                    r += sr * wi;
                    g += sg * wi;
                    b += sb * wi;
                    continue;
                };
                let f = l * t.scale;
                let j = f as usize;
                let u = f - j as f64;
                let dl = l - t.lum;
                let at = |a: &[f32]| a[j] as f64 + (a[j + 1] as f64 - a[j] as f64) * u;
                r += (at(&t.r) + (sr - t.p[0] - dl) * t.keep) * wi;
                g += (at(&t.g) + (sg - t.p[1] - dl) * t.keep) * wi;
                b += (at(&t.b) + (sb - t.p[2] - dl) * t.keep) * wi;
                if flecks[i].is_some() && wi > f_share {
                    f_share = wi;
                    fi = Some(i);
                    f_t = at(&t.t);
                }
            }
            if let Some(i) = fi.filter(|_| f_share > 0.5) {
                let f = flecks[i].unwrap();
                let (cx, cy) = ((x as f64 / cell).floor() as i32, (y as f64 / cell).floor() as i32);
                if fleck_draw(cx, cy, record as i32, f.salt) < f.share {
                    let pick = (fleck_draw(cx, cy, record as i32, f.salt + 1) * f.colors.len() as f64).floor();
                    let col = f.colors[pick as usize];
                    let lift = light * (0.85 + 0.3 * (f_t - 0.5));
                    let kk = FLECK_BLEND * f_share;
                    r += (col[0] * lift - r) * kk;
                    g += (col[1] * lift - g) * kk;
                    b += (col[2] * lift - b) * kk;
                }
            }
            let byte = |v: f64| {
                if v < 0.0 {
                    0
                } else if v > 255.0 {
                    255
                } else {
                    js_round(v) as u8
                }
            };
            out[o] = byte(r);
            out[o + 1] = byte(g);
            out[o + 2] = byte(b);
            out[o + 3] = src[o + 3];
        }
    }
    Some(Layer { width: w, height: h, colors: out })
}

/// A set's land luminance: the mean of its dirt's, grass's and stone's prototypes' (0 where none stands).
pub fn land_luminance(protos: &[Option<Proto>; 5]) -> f64 {
    let land: Vec<f64> = protos[1..4].iter().flatten().map(|p| p.lum).collect();
    if land.is_empty() {
        0.0
    } else {
        land.iter().fold(0.0, |a, l| a + l) / land.len() as f64
    }
}

/// A drawn set's exposure: its land's luminance over the classic set's (1 where either has no land).
pub fn set_exposure(layers: &[Layer], classic: Option<&[Layer]>) -> f64 {
    let a = land_luminance(&set_prototypes(layers));
    let b = classic.map_or(0.0, |c| land_luminance(&set_prototypes(c)));
    if a > 0.0 && b > 0.0 {
        a / b
    } else {
        1.0
    }
}

/// A set dressed: each record dressed, or as it was where its classes are not.
pub fn dress_layers(layers: &[Layer], dress: &Dress, exposure: f64) -> Vec<Layer> {
    let mats = compile_dress(dress);
    let protos = set_prototypes(layers);
    if !mats.iter().any(Option::is_some) {
        return layers.to_vec();
    }
    let light = ALBEDO * exposure;
    layers
        .iter()
        .enumerate()
        .map(|(r, l)| dress_record(l, r, &mats, &protos, light).unwrap_or_else(|| l.clone()))
        .collect()
}
