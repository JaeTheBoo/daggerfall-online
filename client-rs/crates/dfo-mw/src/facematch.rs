//! The classic portrait matched to a Morrowind head and hair by measurement, ported from
//! src/formats/morrowind/mwFaceMatch.js: skin and hair colour, hair length and beard read off the portrait's
//! indexed bitmap, a head's skin and beard sampled through its mesh's UVs, a hair's colour and mesh height, and the
//! match that scores them. Colours are 0..1 RGB means; distances are Euclidean over RGB.
use crate::jsmath::hypot3;

pub type Rgb = [f64; 3];

fn dist3(a: &Rgb, b: &Rgb) -> f64 {
    hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}

/// Math.min / Math.max: a NaN on either side is the answer.
fn jmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}
fn jmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

fn lum(c: &Rgb) -> f64 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

fn mean_of(px: &[Rgb]) -> Option<Rgb> {
    let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
    for c in px {
        r += c[0];
        g += c[1];
        b += c[2];
    }
    let n = px.len() as f64;
    (!px.is_empty()).then(|| [r / n, g / n, b / n])
}

/// Number.prototype.toFixed: the exact value rounded to `digits`, a tie going to the larger magnitude.
pub fn js_to_fixed(x: f64, digits: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x.abs() >= 1e21 {
        return crate::canon::js_number(x);
    }
    if x < 0.0 {
        let s = js_to_fixed(-x, digits);
        return format!("-{s}");
    }
    let x = if x == 0.0 { 0.0 } else { x };
    let s = format!("{x:.digits$}");
    // Rust rounds an exact tie to even; the long expansion shows whether this is one.
    let long = format!("{x:.p$}", p = digits + 25);
    let tail = &long[long.len() - 25..];
    if tail.starts_with('5') && tail[1..].bytes().all(|c| c == b'0') {
        let ulp = 10f64.powi(-(digits as i32));
        let up = format!("{:.digits$}", (x * 10f64.powi(digits as i32)).floor() * ulp + ulp);
        if up != s {
            return up;
        }
    }
    s
}

#[derive(Clone, Debug, PartialEq)]
pub struct PortraitFeatures {
    pub skin: Rgb,
    pub hair: Rgb,
    pub bald: bool,
    pub length: f64,
    pub beard: f64,
}

/// The classic portrait's features. `data` is the indexed bitmap, `palette` answers an index's 0..255 RGB;
/// index 0 is the transparent background.
pub fn portrait_features(w: usize, h: usize, data: &[u8], palette: &dyn Fn(u8) -> [u8; 3]) -> Option<PortraitFeatures> {
    if w == 0 || h == 0 {
        return None;
    }
    let rgb = |x: i64, y: i64| {
        let c = palette(data[y as usize * w + x as usize]);
        [c[0] as f64 / 255.0, c[1] as f64 / 255.0, c[2] as f64 / 255.0]
    };
    let fg = |x: i64, y: i64| data[y as usize * w + x as usize] != 0;
    let (mut top, mut bot, mut left, mut right) = (h as i64, -1i64, w as i64, -1i64);
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            if !fg(x, y) {
                continue;
            }
            top = top.min(y);
            bot = bot.max(y);
            left = left.min(x);
            right = right.max(x);
        }
    }
    if bot < 0 {
        return None;
    }
    let big_h = (bot - top + 1) as f64;
    let big_w = (right - left + 1) as f64;
    let band = |y0: f64, y1: f64, x0: f64, x1: f64| {
        let mut out = vec![];
        let ys = top.max((top as f64 + y0 * big_h).floor() as i64);
        let ye = (bot + 1).min((top as f64 + y1 * big_h).ceil() as i64);
        let xs = left.max((left as f64 + x0 * big_w).floor() as i64);
        let xe = (right + 1).min((left as f64 + x1 * big_w).ceil() as i64);
        for y in ys..ye {
            for x in xs..xe {
                if fg(x, y) {
                    out.push(rgb(x, y));
                }
            }
        }
        out
    };
    let skin = mean_of(&band(0.4, 0.68, 0.32, 0.68))?;
    let hair = mean_of(&band(0.0, 0.22, 0.0, 1.0))?;
    let bald = dist3(&hair, &skin) < 0.12;
    // Hair-coloured is nearer the hair mean than the skin mean: long hair on the shoulders, a beard on the chin.
    let hairish = |c: &Rgb| !bald && dist3(c, &hair) < dist3(c, &skin);
    let share = |px: Vec<Rgb>| {
        if px.is_empty() {
            0.0
        } else {
            px.iter().filter(|c| hairish(c)).count() as f64 / px.len() as f64
        }
    };
    let length = share(band(0.55, 1.0, 0.0, 1.0));
    // The chin's centre only: long hair falls beside the jaw.
    let beard = share(band(0.76, 0.96, 0.4, 0.6));
    Some(PortraitFeatures { skin, hair, bald, length, beard })
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadFeatures {
    pub skin: Rgb,
    pub beard: f64,
    /// "mesh" when sampled through the UVs, "band" for the centred-face fallback.
    pub via: &'static str,
}

/// One shape of a head mesh as flattenNif gives it.
pub struct HeadShape<'a> {
    pub positions: &'a [f32],
    pub uvs: Option<&'a [f32]>,
}

/// A Morrowind head's features, sampled through the mesh: in the Head node's frame a head looks -Y, so the
/// front vertices (least y) are the face and each vertex's UV names its texel. With no usable UVs, the band read.
pub fn head_features(rgba: Option<&[u8]>, w: usize, h: usize, geometry: &[HeadShape]) -> Option<HeadFeatures> {
    let rgba = rgba?;
    if w == 0 || h == 0 {
        return None;
    }
    // A NaN index reads undefined, as past the end does.
    let px_at = |o: f64| {
        let g = |k: f64| {
            let i = o + k;
            if i.is_nan() || i < 0.0 {
                f64::NAN
            } else {
                rgba.get(i as usize).map_or(f64::NAN, |&v| v as f64 / 255.0)
            }
        };
        [g(0.0), g(1.0), g(2.0)]
    };
    let (wf, hf) = (w as f64, h as f64);
    let texel = |u: f64, v: f64| {
        let x = jmin(wf - 1.0, jmax(0.0, ((u - u.floor()) * wf).floor()));
        let y = jmin(hf - 1.0, jmax(0.0, ((v - v.floor()) * hf).floor()));
        px_at((y * wf + x) * 4.0)
    };
    let shapes: Vec<(&[f32], &[f32])> = geometry
        .iter()
        .filter_map(|g| {
            let uvs = g.uvs?;
            (uvs.len() as f64 == (g.positions.len() as f64 / 3.0) * 2.0).then_some((g.positions, uvs))
        })
        .collect();
    if !shapes.is_empty() {
        let (mut min_y, mut max_y, mut min_z, mut max_z) =
            (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for (p, _) in &shapes {
            for v in p.chunks_exact(3) {
                let (y, z) = (v[1] as f64, v[2] as f64);
                if y < min_y {
                    min_y = y;
                }
                if y > max_y {
                    max_y = y;
                }
                if z < min_z {
                    min_z = z;
                }
                if z > max_z {
                    max_z = z;
                }
            }
        }
        let or1 = |s: f64| if s == 0.0 || s.is_nan() { 1.0 } else { s };
        let span_y = or1(max_y - min_y);
        let span_z = or1(max_z - min_z);
        let (mut cheeks, mut chin) = (vec![], vec![]);
        for (p, uv) in &shapes {
            for (i, v) in p.chunks_exact(3).enumerate() {
                let fy = (max_y - v[1] as f64) / span_y; // 1 is the front of the face, on -Y
                let fz = (v[2] as f64 - min_z) / span_z; // 1 is the crown
                if fy < 0.62 {
                    continue;
                }
                let c = texel(uv[i * 2] as f64, uv[i * 2 + 1] as f64);
                if fz > 0.42 && fz < 0.72 {
                    cheeks.push(c);
                } else if fz < 0.3 {
                    chin.push(c);
                }
            }
        }
        if let Some(skin) = mean_of(&cheeks) {
            let beard = mean_of(&chin).map_or(0.0, |cm| jmax(0.0, jmin(1.0, (lum(&skin) - lum(&cm)) / 0.25)));
            return Some(HeadFeatures { skin, beard, via: "mesh" });
        }
    }
    // No usable UVs: the band read, which assumes a centred face.
    let band = |y0: f64, y1: f64, x0: f64, x1: f64| {
        let mut out = vec![];
        for y in (y0 * hf).floor() as usize..(y1 * hf).ceil() as usize {
            for x in (x0 * wf).floor() as usize..(x1 * wf).ceil() as usize {
                out.push(px_at(((y * w + x) * 4) as f64));
            }
        }
        out
    };
    let cheeks = mean_of(&band(0.3, 0.55, 0.2, 0.8))?;
    let chin = mean_of(&band(0.66, 0.9, 0.3, 0.7))?;
    let beard = jmax(0.0, jmin(1.0, (lum(&cheeks) - lum(&chin)) / 0.25));
    Some(HeadFeatures { skin: cheeks, beard, via: "band" })
}

#[derive(Clone, Debug, PartialEq)]
pub struct HairFeatures {
    pub colour: Rgb,
    pub extent_z: f64,
}

/// A hair's colour (mean of its texels at alpha 128 and up) and its raw mesh height.
pub fn hair_features(rgba: Option<&[u8]>, w: usize, h: usize, extent_z: f64) -> Option<HairFeatures> {
    let rgba = rgba?;
    if w == 0 || h == 0 {
        return None;
    }
    let g = |i: usize| rgba.get(i).map_or(f64::NAN, |&v| v as f64);
    let mut px = vec![];
    for i in 0..w * h {
        // A read past the end compares false, as `undefined < 128` does.
        if g(i * 4 + 3) < 128.0 {
            continue;
        }
        px.push([g(i * 4) / 255.0, g(i * 4 + 1) / 255.0, g(i * 4 + 2) / 255.0]);
    }
    let colour = mean_of(&px)?;
    Some(HairFeatures { colour, extent_z: if extent_z.is_finite() { extent_z } else { 0.0 } })
}

/// The version of this matcher's verdict: a stored verdict of another version is re-measured.
pub const FACE_MATCH_VERSION: u32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct FaceMatch {
    pub head: Option<String>,
    pub hair: Option<String>,
    pub reasons: Vec<String>,
}

/// The match: the head nearest the portrait's skin (and, for a man, its beard), the hair nearest its colour and
/// rank-normalised length. Candidates with no features are skipped and named; None where none had features.
pub fn match_face(
    portrait: Option<&PortraitFeatures>,
    heads: &[(String, Option<HeadFeatures>)],
    hairs: &[(String, Option<HairFeatures>)],
    female: bool,
) -> FaceMatch {
    let mut reasons = vec![];
    let Some(portrait) = portrait else {
        return FaceMatch { head: None, hair: None, reasons: vec!["portrait unreadable - the walk stands".into()] };
    };
    let mut head: Option<String> = None;
    let mut best = f64::INFINITY;
    for (id, f) in heads {
        let Some(f) = f else {
            reasons.push(format!("{id}: no texture to measure"));
            continue;
        };
        // A beard is a male cue; the female pools have none.
        let d = dist3(&portrait.skin, &f.skin) + if female { 0.0 } else { 0.35 * (portrait.beard - f.beard).abs() };
        if d < best {
            best = d;
            head = Some(id.clone());
        }
    }
    if let Some(h) = head.as_deref().filter(|h| !h.is_empty()) {
        reasons.push(format!("head {h}: skin dist {}", js_to_fixed(best, 2)));
    }
    let measured: Vec<(&String, &HairFeatures)> =
        hairs.iter().filter_map(|(id, f)| f.as_ref().map(|f| (id, f))).collect();
    for (id, f) in hairs {
        if f.is_none() {
            reasons.push(format!("{id}: no texture to measure"));
        }
    }
    let mut hair: Option<String> = None;
    if !measured.is_empty() {
        // Rank-normalised mesh height, so long means long for this race.
        let mut sorted: Vec<f64> = measured.iter().map(|(_, f)| f.extent_z).collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let rank = |v: f64| {
            if sorted.len() > 1 {
                sorted.iter().position(|&s| s == v).map_or(-1.0, |i| i as f64) / (sorted.len() - 1) as f64
            } else {
                0.5
            }
        };
        let mut best_h = f64::INFINITY;
        for (id, f) in &measured {
            let want = if portrait.bald { 0.0 } else { portrait.length };
            let d = (if portrait.bald { 0.0 } else { 1.2 * dist3(&portrait.hair, &f.colour) })
                + 0.6 * (want - rank(f.extent_z)).abs();
            if d < best_h {
                best_h = d;
                hair = Some((*id).clone());
            }
        }
        let why = if portrait.bald {
            "portrait is bald, shortest hair".to_string()
        } else {
            format!("colour+length dist {}", js_to_fixed(best_h, 2))
        };
        reasons.push(format!("hair {}: {why}", hair.as_deref().unwrap_or("null")));
    }
    FaceMatch { head, hair, reasons }
}
