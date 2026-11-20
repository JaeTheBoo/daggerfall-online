//! Shadow Fang (src/characters/werewolfSkin.js): a law over a werewolf texture's pixels, applied on the way to the
//! GPU to a copy. The base goes blacker, crimson edging runs through the fur (strands lighter than their
//! neighbourhood, the texture's own lit tips, an alpha-cut card's fringe) and the eyes burn red. The first mip takes
//! the law; each later level is that one box-filtered down, keeping its own alpha.

pub const WEREWOLF_SKINS: [&str; 1] = ["shadowfang"];

/// The skin a player's glyphs dress their werewolf in, or None.
pub fn werewolf_skin_of(glyphs: Option<&[&str]>) -> Option<&'static str> {
    let g = glyphs?;
    WEREWOLF_SKINS.iter().copied().find(|s| g.contains(s))
}

/// Shadow Fang's constants.
pub mod shadow_fang {
    pub const DARK: f64 = 0.3;
    pub const DRAIN: f64 = 0.4;
    pub const STRAND: [f64; 3] = [0.04, 0.15, 0.85];
    pub const TIP: [f64; 3] = [0.85, 0.97, 0.6];
    pub const TIP_SPAN: f64 = 0.04;
    pub const FRINGE: f64 = 0.65;
    pub const CRIMSON: [f64; 3] = [196.0, 18.0, 48.0];
    pub const EYE: [f64; 3] = [255.0, 34.0, 46.0];
    pub const EYE_MIN: usize = 6;
    pub const EYE_SHARE: f64 = 1.0 / 256.0;
    pub const EYE_FILL: f64 = 0.25;
    pub const EYE_ASPECT: f64 = 4.0;
    pub const EYE_LIFT: f64 = 0.3;
    pub const EYE_CROWD: f64 = 0.1;
}
use shadow_fang as k;

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Is this texture (or shape) an eye's, by its name.
pub fn is_eye_texture(file: &str) -> bool {
    file.to_lowercase().contains("eye")
}

/// A texel that glows the way an eye does: bright and saturated yellow to cyan, or a hot saturated red.
pub fn looks_like_eye(r: u8, g: u8, b: u8) -> bool {
    let (r, g, b) = (r as f64, g as f64, b as f64);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    if mx == 0.0 || d == 0.0 {
        return false;
    }
    let s = d / mx;
    let v = mx / 255.0;
    let mut hue = if mx == r {
        ((g - b) / d) % 6.0
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    hue = (hue * 60.0 + 360.0) % 360.0;
    (v > 0.7 && s > 0.55 && (40.0..=200.0).contains(&hue)) || (v > 0.8 && s > 0.7 && (hue >= 350.0 || hue <= 10.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eyes {
    All,
    Colour,
    None,
}
/// Which rules a texture takes where a piece wears it.
#[derive(Clone, Debug, PartialEq)]
pub struct SkinUse {
    pub file: String,
    pub eyes: Eyes,
    pub cut: bool,
    pub clamp: u8,
}
/// skinUseOf: `slot` the piece's ('head' for the head), `shape` its shape's name, `alpha_test` and `clamp_mode` its
/// material's (None without a material).
pub fn skin_use_of(slot: &str, shape: &str, alpha_test: Option<bool>, clamp_mode: Option<i32>, file: &str) -> SkinUse {
    let sl = slot.to_lowercase();
    let head = sl.strip_prefix("head").is_some_and(|r| r.is_empty() || r.starts_with(char::is_whitespace));
    SkinUse {
        file: file.to_string(),
        eyes: if is_eye_texture(file) || is_eye_texture(shape) {
            Eyes::All
        } else if head {
            Eyes::Colour
        } else {
            Eyes::None
        },
        cut: alpha_test.unwrap_or(false),
        clamp: clamp_mode.map_or(3, |c| (c & 3) as u8),
    }
}
/// The key a skinned copy is kept under.
pub fn skin_use_key(skin: &str, u: &SkinUse) -> String {
    let e = match u.eyes {
        Eyes::All => "all",
        Eyes::Colour => "colour",
        Eyes::None => "none",
    };
    format!("{skin}|{e}|{}|{}", u.cut as u8, u.clamp & 3)
}

fn taps_of(size: usize, r: usize, wrap: bool) -> Vec<i64> {
    let n = 2 * r + 1;
    let mut t = vec![0i64; size * n];
    for x in 0..size {
        for d in 0..n {
            let j = x as i64 + d as i64 - r as i64;
            t[x * n + d] = if wrap {
                j.rem_euclid(size as i64)
            } else if j < 0 || j >= size as i64 {
                -1
            } else {
                j
            };
        }
    }
    t
}

fn neighbourhood_light(l: &[f32], a: &[u8], w: usize, h: usize, wrap_s: bool, wrap_t: bool) -> Vec<f32> {
    let n = 5;
    let (cx, cy) = (taps_of(w, 2, wrap_s), taps_of(h, 2, wrap_t));
    let mut sum_h = vec![0f32; w * h];
    let mut cnt_h = vec![0u8; w * h];
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let (mut s, mut c) = (0f64, 0u8);
            for &xx in &cx[x * n..x * n + n] {
                if xx < 0 {
                    continue;
                }
                let j = row + xx as usize;
                if a[j] >= 128 {
                    s += l[j] as f64;
                    c += 1;
                }
            }
            sum_h[row + x] = s as f32;
            cnt_h[row + x] = c;
        }
    }
    let mut mean = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (mut s, mut c) = (0f64, 0u32);
            for &yy in &cy[y * n..y * n + n] {
                if yy < 0 {
                    continue;
                }
                let j = yy as usize * w + x;
                s += sum_h[j] as f64;
                c += cnt_h[j] as u32;
            }
            let i = y * w + x;
            mean[i] = if c > 0 { (s / c as f64) as f32 } else { l[i] };
        }
    }
    mean
}

fn beside_a_cut(a: &[u8], w: usize, h: usize, wrap_s: bool, wrap_t: bool) -> Vec<bool> {
    let (cx, cy) = (taps_of(w, 1, wrap_s), taps_of(h, 1, wrap_t));
    let mut row = vec![false; w * h];
    let mut near = vec![false; w * h];
    for y in 0..h {
        let o = y * w;
        for x in 0..w {
            row[o + x] = cx[x * 3..x * 3 + 3].iter().any(|&xx| xx >= 0 && a[o + xx as usize] < 128);
        }
    }
    for y in 0..h {
        for x in 0..w {
            near[y * w + x] = cy[y * 3..y * 3 + 3].iter().any(|&yy| yy >= 0 && row[yy as usize * w + x]);
        }
    }
    near
}

fn light_quantiles(l: &[f32], a: &[u8], q_lo: f64, q_hi: f64) -> (f64, f64) {
    let mut hist = [0u32; 256];
    let mut n = 0u32;
    for i in 0..l.len() {
        if a[i] >= 128 {
            hist[((l[i] as f64 * 255.0) as i32).min(255) as usize] += 1;
            n += 1;
        }
    }
    if n == 0 {
        return (0.0, 0.0);
    }
    let at = |q: f64| {
        let want = q * n as f64;
        let mut acc = 0u32;
        for (b, &c) in hist.iter().enumerate() {
            acc += c;
            if acc as f64 >= want {
                return (b as f64 + 0.5) / 255.0;
            }
        }
        1.0
    };
    (at(q_lo), at(q_hi))
}

fn eye_blobs(rgba: &[u8], a: &[u8], w: usize, h: usize, is_eye: fn(u8, u8, u8) -> bool) -> Vec<bool> {
    let n = w * h;
    let mut cand = vec![false; n];
    let mut v = vec![0f32; n];
    let mut any = false;
    for i in 0..n {
        let o = i * 4;
        v[i] = (rgba[o].max(rgba[o + 1]).max(rgba[o + 2]) as f64 / 255.0) as f32;
        if a[i] >= 128 && is_eye(rgba[o], rgba[o + 1], rgba[o + 2]) {
            cand[i] = true;
            any = true;
        }
    }
    let mut eye = vec![false; n];
    if !any {
        return eye;
    }
    let most = k::EYE_MIN.max((n as f64 * k::EYE_SHARE).floor() as usize);
    let mut blob = vec![-1i64; n];
    let (mut stack, mut members) = (Vec::new(), Vec::new());
    for i0 in 0..n {
        if !cand[i0] || blob[i0] >= 0 {
            continue;
        }
        stack.clear();
        members.clear();
        stack.push(i0);
        blob[i0] = i0 as i64;
        let (mut x0, mut x1, mut y0, mut y1, mut sum) = (w as i64, -1i64, h as i64, -1i64, 0f64);
        while let Some(i) = stack.pop() {
            members.push(i);
            sum += v[i] as f64;
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
            for dy in -1..=1 {
                let yy = y + dy;
                if yy < 0 || yy >= h as i64 {
                    continue;
                }
                for dx in -1..=1 {
                    let xx = x + dx;
                    if xx < 0 || xx >= w as i64 {
                        continue;
                    }
                    let j = yy as usize * w + xx as usize;
                    if cand[j] && blob[j] < 0 {
                        blob[j] = i0 as i64;
                        stack.push(j);
                    }
                }
            }
        }
        let area = members.len();
        if area < k::EYE_MIN || area > most {
            continue;
        }
        let (bw, bh) = ((x1 - x0 + 1) as f64, (y1 - y0 + 1) as f64);
        if (area as f64) / (bw * bh) < k::EYE_FILL || bw.max(bh) > k::EYE_ASPECT * bw.min(bh) {
            continue;
        }
        let (mut rs, mut rc, mut crowd) = (0f64, 0u32, 0u32);
        for y in (y0 - 2).max(0)..=(y1 + 2).min(h as i64 - 1) {
            for x in (x0 - 2).max(0)..=(x1 + 2).min(w as i64 - 1) {
                let j = y as usize * w + x as usize;
                if a[j] < 128 {
                    continue;
                }
                if cand[j] {
                    if blob[j] != i0 as i64 {
                        crowd += 1;
                    }
                    continue;
                }
                rs += v[j] as f64;
                rc += 1;
            }
        }
        if rc == 0
            || (crowd as f64) > k::EYE_CROWD * (rc + crowd) as f64
            || sum / (area as f64) - rs / (rc as f64) < k::EYE_LIFT
        {
            continue;
        }
        for &i in &members {
            eye[i] = true;
        }
    }
    eye
}

/// shadowFangPixels' options.
#[derive(Clone, Copy, Debug)]
pub struct FangOpts {
    pub eyes: Eyes,
    pub cut: bool,
    pub wrap_s: bool,
    pub wrap_t: bool,
    pub is_eye: fn(u8, u8, u8) -> bool,
}
impl Default for FangOpts {
    fn default() -> Self {
        FangOpts { eyes: Eyes::None, cut: true, wrap_s: true, wrap_t: true, is_eye: looks_like_eye }
    }
}

/// JS `(x + 0.5) | 0` stored in a Uint8Array.
fn byte(x: f64) -> u8 {
    (x + 0.5) as i32 as u8
}

/// Shadow Fang over one level's RGBA texels. Answers a new array.
pub fn shadow_fang_pixels(rgba: &[u8], w: usize, h: usize, o: FangOpts) -> Vec<u8> {
    let n = w * h;
    let mut out = vec![0u8; n * 4];
    if n == 0 {
        return out;
    }
    let mut l = vec![0f32; n];
    let mut a = vec![0u8; n];
    for i in 0..n {
        let p = i * 4;
        l[i] = ((0.299 * rgba[p] as f64 + 0.587 * rgba[p + 1] as f64 + 0.114 * rgba[p + 2] as f64) / 255.0) as f32;
        a[i] = rgba[p + 3];
    }
    let all_eye = o.eyes == Eyes::All;
    let eye = (o.eyes == Eyes::Colour).then(|| eye_blobs(rgba, &a, w, h, o.is_eye));
    let mean = (!all_eye).then(|| neighbourhood_light(&l, &a, w, h, o.wrap_s, o.wrap_t));
    let (tip_lo, tip_hi) = if all_eye { (0.0, 0.0) } else { light_quantiles(&l, &a, k::TIP[0], k::TIP[1]) };
    let tips = tip_hi - tip_lo >= k::TIP_SPAN;
    let near = (o.cut && !all_eye).then(|| beside_a_cut(&a, w, h, o.wrap_s, o.wrap_t));
    for i in 0..n {
        let p = i * 4;
        let (r, g, b, al) = (rgba[p] as f64, rgba[p + 1] as f64, rgba[p + 2] as f64, rgba[p + 3]);
        out[p + 3] = al;
        if al == 0 {
            out[p..p + 3].copy_from_slice(&rgba[p..p + 3]);
            continue;
        }
        let li = l[i] as f64;
        if all_eye || eye.as_ref().is_some_and(|e| e[i]) {
            let q = 0.25 + 0.75 * (li / 0.6).min(1.0);
            for c in 0..3 {
                out[p + c] = byte(k::EYE[c] * q);
            }
            continue;
        }
        let grey = li * 255.0;
        let base = [r, g, b].map(|c| (c * (1.0 - k::DRAIN) + grey * k::DRAIN) * k::DARK);
        let strand = smooth(k::STRAND[0], k::STRAND[1], li - mean.as_ref().unwrap()[i] as f64) * k::STRAND[2];
        let tip = if tips { smooth(tip_lo, tip_hi, li) * k::TIP[2] } else { 0.0 };
        let fringe = if near.as_ref().is_some_and(|nr| al >= 128 && nr[i]) { k::FRINGE } else { 0.0 };
        let wgt = strand.max(tip).max(fringe).min(1.0);
        let lit = 0.5 + 0.7 * li;
        for c in 0..3 {
            out[p + c] = byte(base[c] * (1.0 - wgt) + k::CRIMSON[c] * lit * wgt);
        }
    }
    out
}

/// One level box-filtered to the next one's size: colour the alpha-weighted mean, alpha the plain mean.
pub fn downsample_level(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    let mut out = vec![0u8; dw * dh * 4];
    for y in 0..dh {
        let y0 = (y * sh) / dh;
        let y1 = (y0 + 1).max(((y + 1) * sh) / dh);
        for x in 0..dw {
            let x0 = (x * sw) / dw;
            let x1 = (x0 + 1).max(((x + 1) * sw) / dw);
            let (mut r, mut g, mut b, mut a, mut rw, mut gw, mut bw, mut c) =
                (0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let o = (yy * sw + xx) * 4;
                    let al = src[o + 3] as f64;
                    r += src[o] as f64;
                    g += src[o + 1] as f64;
                    b += src[o + 2] as f64;
                    a += al;
                    c += 1.0;
                    rw += src[o] as f64 * al;
                    gw += src[o + 1] as f64 * al;
                    bw += src[o + 2] as f64 * al;
                }
            }
            let o = (y * dw + x) * 4;
            if a != 0.0 {
                out[o] = byte(rw / a);
                out[o + 1] = byte(gw / a);
                out[o + 2] = byte(bw / a);
            } else {
                out[o] = byte(r / c);
                out[o + 1] = byte(g / c);
                out[o + 2] = byte(b / c);
            }
            out[o + 3] = byte(a / c);
        }
    }
    out
}

/// One decoded mip level.
#[derive(Clone, Debug, PartialEq)]
pub struct Mip {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// A decoded texture's mips in a skin: the law on the first level, every later one that box-filtered down with its
/// own alpha. A skin nobody has, or a level whose texels do not fill its size, answers the mips as they are.
pub fn skin_mips(mips: &[Mip], skin: Option<&str>, u: &SkinUse) -> Vec<Mip> {
    if skin != Some("shadowfang") || mips.is_empty() || mips.iter().any(|m| m.rgba.len() < m.width * m.height * 4) {
        return mips.to_vec();
    }
    let c = u.clamp & 3;
    let opts = FangOpts { eyes: u.eyes, cut: u.cut, wrap_s: c & 2 != 0, wrap_t: c & 1 != 0, ..FangOpts::default() };
    let top = &mips[0];
    let mut out = vec![Mip { rgba: shadow_fang_pixels(&top.rgba, top.width, top.height, opts), ..top.clone() }];
    for m in &mips[1..] {
        let prev = out.last().unwrap();
        let mut rgba = downsample_level(&prev.rgba, prev.width, prev.height, m.width, m.height);
        for i in (3..rgba.len()).step_by(4) {
            rgba[i] = m.rgba[i];
        }
        out.push(Mip { rgba, ..m.clone() });
    }
    out
}
/// skinMips given a file name alone: its eyes by name, a cut assumed, wrapping both ways.
pub fn skin_use_of_file(file: &str) -> SkinUse {
    SkinUse {
        file: file.to_string(),
        eyes: if is_eye_texture(file) { Eyes::All } else { Eyes::None },
        cut: true,
        clamp: 3,
    }
}
