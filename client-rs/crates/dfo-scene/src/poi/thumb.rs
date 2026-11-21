//! A library entry's picture (`src/poi/poiThumb.js`): a model's parts drawn small in software, and written as a PNG.
//!
//! - [`render_thumb`]: every piece (a part's mesh, its place T * R * S, its materials) seen from the model's front, a
//!   little to its right and above, orthographic, framed on what is drawn; a depth buffer; faces turned away culled
//!   (two-sided kept, lit from their own side); each pixel its material's colour times its picture, lit by a key and a
//!   fill over an ambient; a cutout's pixels below its cut dropped, a see-through material laid over what is behind.
//!   Drawn at twice the size and averaged down, alpha-weighted.
//! - [`encode_png`]: RGBA as a PNG, one IDAT deflated as `src/formats/rawDeflate.js` deflates (so the bytes match).

// `!(x > y)` is the JS's own test: a NaN area draws nothing.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::PoiMesh;

/// The library's picture side, in pixels.
pub const POI_THUMB_SIZE: usize = 128;
const SUPER: usize = 2;
const VIEW_YAW_DEG: f64 = 30.0;
const VIEW_PITCH_DEG: f64 = 25.0;
const AMBIENT: f64 = 0.32;
const KEY_K: f64 = 0.62;
const FILL_K: f64 = 0.22;
const PAD: f64 = 0.06;

type V3 = [f64; 3];
fn norm(v: V3) -> V3 {
    let l = super::js::hypot(&v);
    let l = if l != 0.0 && !l.is_nan() { l } else { 1.0 };
    [v[0] / l, v[1] / l, v[2] / l]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The eye's frame: `f` the way it looks, `right` and `up` its screen's axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThumbEye {
    pub f: V3,
    pub right: V3,
    pub up: V3,
}

pub fn thumb_eye() -> ThumbEye {
    let (yaw, pitch) = ((VIEW_YAW_DEG * std::f64::consts::PI) / 180.0, (VIEW_PITCH_DEG * std::f64::consts::PI) / 180.0);
    let d = [libm::sin(yaw) * libm::cos(pitch), libm::sin(pitch), libm::cos(yaw) * libm::cos(pitch)];
    let f = [-d[0], -d[1], -d[2]];
    let right = norm(cross([0.0, 1.0, 0.0], f));
    let up = norm(cross(f, right));
    ThumbEye { f, right, up }
}
/// A light's direction towards it, given in the eye's own frame.
fn from_eye(r: f64, u: f64, b: f64) -> V3 {
    let e = thumb_eye();
    norm(std::array::from_fn(|a| r * e.right[a] + u * e.up[a] - b * e.f[a]))
}
/// The key light (above the eye's left shoulder) and the fill (its right, low), as directions towards them.
pub fn thumb_lights() -> (V3, V3) {
    (from_eye(-0.45, 0.8, 0.55), from_eye(0.7, 0.2, 0.4))
}

/// RGBA, top row first.
#[derive(Debug, Clone, PartialEq)]
pub struct ThumbImage {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Wrap {
    #[default]
    Repeat,
    Clamp,
    Mirror,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alpha {
    #[default]
    Opaque,
    Cutout,
    Blend,
}

/// A material's UV transform (KHR_texture_transform as the document keeps it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvXform {
    pub offset: [f64; 2],
    pub scale: [f64; 2],
    pub rotation: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThumbMaterial {
    pub color: [f64; 4],
    pub picture: Option<ThumbImage>,
    pub alpha: Alpha,
    pub cutoff: f64,
    pub two_sided: bool,
    pub wrap: [Wrap; 2],
    pub uv: Option<UvXform>,
}
impl Default for ThumbMaterial {
    fn default() -> Self {
        ThumbMaterial {
            color: [1.0; 4],
            picture: None,
            alpha: Alpha::Opaque,
            cutoff: 0.5,
            two_sided: false,
            wrap: [Wrap::Repeat; 2],
            uv: None,
        }
    }
}

/// A part's mesh where it stands in the model, and its materials (one a submesh).
#[derive(Debug, Clone, PartialEq)]
pub struct ThumbPiece {
    pub mesh: PoiMesh,
    pub t: V3,
    pub r: [f64; 4],
    pub s: V3,
    pub materials: Vec<ThumbMaterial>,
}

/// src/poi/gltfImport.js applyTextureTransform.
pub fn apply_texture_transform(tt: &UvXform, u: f64, v: f64) -> [f64; 2] {
    let (c, s) = (libm::cos(tt.rotation), libm::sin(tt.rotation));
    let (x, y) = (u * tt.scale[0], v * tt.scale[1]);
    [c * x + s * y + tt.offset[0], -s * x + c * y + tt.offset[1]]
}

/// src/world/quat.js mat4FromQuatPosScale: Unity's T * R(q) * S, column-major, in float32 as the JS keeps it.
fn mat4_from_quat_pos_scale(q: [f64; 4], p: V3, s: V3) -> [f32; 16] {
    let [x, y, z, w] = q;
    let (xx, yy, zz, xy, xz, yz, wx, wy, wz) = (x * x, y * y, z * z, x * y, x * z, y * z, w * x, w * y, w * z);
    let mut m = [
        1.0 - 2.0 * (yy + zz),
        2.0 * (xy + wz),
        2.0 * (xz - wy),
        0.0,
        2.0 * (xy - wz),
        1.0 - 2.0 * (xx + zz),
        2.0 * (yz + wx),
        0.0,
        2.0 * (xz + wy),
        2.0 * (yz - wx),
        1.0 - 2.0 * (xx + yy),
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
    .map(|v: f64| v as f32);
    for c in 0..3 {
        for r in 0..3 {
            m[c * 4 + r] = (m[c * 4 + r] as f64 * s[c]) as f32;
        }
    }
    m[12] = p[0] as f32;
    m[13] = p[1] as f32;
    m[14] = p[2] as f32;
    m
}

fn wrap_coord(x: f64, mode: Wrap) -> f64 {
    match mode {
        Wrap::Clamp => x.clamp(0.0, 1.0),
        Wrap::Mirror => {
            let k = ((x % 2.0) + 2.0) % 2.0;
            if k > 1.0 {
                2.0 - k
            } else {
                k
            }
        }
        Wrap::Repeat => x - x.floor(),
    }
}
fn sample(img: &ThumbImage, wrap: [Wrap; 2], u: f64, v: f64) -> [f64; 4] {
    let x = ((wrap_coord(u, wrap[0]) * img.width as f64).floor() as usize).min(img.width - 1);
    let y = ((wrap_coord(v, wrap[1]) * img.height as f64).floor() as usize).min(img.height - 1);
    let i = (y * img.width + x) * 4;
    std::array::from_fn(|k| img.data[i + k] as f64 / 255.0)
}

struct Placed<'a> {
    p: &'a ThumbPiece,
    sx: Vec<f64>,
    sy: Vec<f64>,
    sz: Vec<f64>,
    nor: Vec<f64>,
    mirrored: bool,
}

/// The model's picture: RGBA, `size` square, top row first, the background clear.
pub fn render_thumb(pieces: &[ThumbPiece], size: usize) -> ThumbImage {
    let w = size * SUPER;
    let eye = thumb_eye();
    let lights = thumb_lights();
    let placed: Vec<Placed> = pieces
        .iter()
        .map(|p| {
            let m = mat4_from_quat_pos_scale(p.r, p.t, p.s);
            let m: [f64; 16] = m.map(|v| v as f64);
            let s = p.s;
            let n = p.mesh.positions.len() / 3;
            let (mut sx, mut sy, mut sz, mut nor) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n * 3]);
            for v in 0..n {
                let (x, y, z) = (
                    p.mesh.positions[v * 3] as f64,
                    p.mesh.positions[v * 3 + 1] as f64,
                    p.mesh.positions[v * 3 + 2] as f64,
                );
                let wp = [
                    m[0] * x + m[4] * y + m[8] * z + m[12],
                    m[1] * x + m[5] * y + m[9] * z + m[13],
                    m[2] * x + m[6] * y + m[10] * z + m[14],
                ];
                sx[v] = dot(wp, eye.right);
                sy[v] = dot(wp, eye.up);
                sz[v] = dot(wp, eye.f);
                // a normal by the inverse-transpose: divided by the scale, then turned
                let a = p.mesh.normals[v * 3] as f64 / (s[0] * s[0]);
                let b = p.mesh.normals[v * 3 + 1] as f64 / (s[1] * s[1]);
                let c = p.mesh.normals[v * 3 + 2] as f64 / (s[2] * s[2]);
                let nn = norm([
                    m[0] * a + m[4] * b + m[8] * c,
                    m[1] * a + m[5] * b + m[9] * c,
                    m[2] * a + m[6] * b + m[10] * c,
                ]);
                nor[v * 3..v * 3 + 3].copy_from_slice(&nn);
            }
            Placed { p, sx, sy, sz, nor, mirrored: s[0] * s[1] * s[2] < 0.0 }
        })
        .collect();
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for q in &placed {
        for sm in &q.p.mesh.submeshes {
            for k in sm.start..sm.start + sm.count {
                let v = q.p.mesh.indices[k] as usize;
                x0 = x0.min(q.sx[v]);
                x1 = x1.max(q.sx[v]);
                y0 = y0.min(q.sy[v]);
                y1 = y1.max(q.sy[v]);
            }
        }
    }
    let mut rgba = vec![0f32; w * w * 4];
    let mut depth = vec![f32::INFINITY; w * w];
    if x0.is_finite() {
        let span = (x1 - x0).max(y1 - y0).max(1e-6);
        let k = (w as f64 * (1.0 - 2.0 * PAD)) / span;
        let cx = w as f64 / 2.0 - ((x0 + x1) / 2.0) * k;
        let cy = w as f64 / 2.0 + ((y0 + y1) / 2.0) * k;
        let fb = Frame { cx, cy, k, w, lights };
        for blend in [false, true] {
            for q in &placed {
                for (i, sm) in q.p.mesh.submeshes.iter().enumerate() {
                    let def = ThumbMaterial::default();
                    let mat = q.p.materials.get(i).unwrap_or(&def);
                    if (mat.alpha == Alpha::Blend) != blend {
                        continue;
                    }
                    let mut t = sm.start;
                    while t + 3 <= sm.start + sm.count {
                        draw_triangle(q, mat, t, &fb, &mut rgba, &mut depth, blend);
                        t += 3;
                    }
                }
            }
        }
    }
    downsample(&rgba, w, size)
}

struct Frame {
    cx: f64,
    cy: f64,
    k: f64,
    w: usize,
    lights: (V3, V3),
}

/// The pixels a triangle covers on a `w`-square buffer, by their centres, either winding, with the top-left rule on
/// shared edges: `visit(x, y, w0, w1, w2)`.
#[allow(clippy::too_many_arguments)]
pub fn thumb_raster(
    ax: f64,
    ay: f64,
    bx: f64,
    by: f64,
    cx: f64,
    cy: f64,
    w: usize,
    mut visit: impl FnMut(usize, usize, f64, f64, f64),
) {
    let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    if !(area.abs() > 1e-12) {
        return;
    }
    let sg = if area > 0.0 { 1.0 } else { -1.0 };
    let owns = |gx: f64, gy: f64| gx > 0.0 || (gx == 0.0 && gy > 0.0);
    let own0 = owns(sg * (by - cy), sg * (cx - bx));
    let own1 = owns(sg * (cy - ay), sg * (ax - cx));
    let own2 = owns(sg * (ay - by), sg * (bx - ax));
    let wm = w as f64 - 1.0;
    let min_x = f64::max(0.0, ax.min(bx).min(cx).floor());
    let max_x = f64::min(wm, ax.max(bx).max(cx).ceil());
    let min_y = f64::max(0.0, ay.min(by).min(cy).floor());
    let max_y = f64::min(wm, ay.max(by).max(cy).ceil());
    if !(min_x <= max_x && min_y <= max_y) {
        return;
    }
    for y in min_y as usize..=max_y as usize {
        for x in min_x as usize..=max_x as usize {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let e0 = (bx - px) * (cy - py) - (by - py) * (cx - px);
            let e1 = (cx - px) * (ay - py) - (cy - py) * (ax - px);
            let e2 = (ax - px) * (by - py) - (ay - py) * (bx - px);
            let (s0, s1, s2) = (sg * e0, sg * e1, sg * e2);
            if s0 < 0.0 || s1 < 0.0 || s2 < 0.0 {
                continue;
            }
            if (s0 == 0.0 && !own0) || (s1 == 0.0 && !own1) || (s2 == 0.0 && !own2) {
                continue;
            }
            visit(x, y, e0 / area, e1 / area, e2 / area);
        }
    }
}

fn draw_triangle(
    q: &Placed,
    mat: &ThumbMaterial,
    t: usize,
    fb: &Frame,
    rgba: &mut [f32],
    depth: &mut [f32],
    blend: bool,
) {
    let idx = &q.p.mesh.indices;
    let (va, vb, vc) = (idx[t] as usize, idx[t + 1] as usize, idx[t + 2] as usize);
    let to_px = |v: usize| [fb.cx + q.sx[v] * fb.k, fb.cy - q.sy[v] * fb.k];
    let ([ax, ay], [bx, by], [cx, cy]) = (to_px(va), to_px(vb), to_px(vc));
    let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    if !(area.abs() > 1e-12) {
        return;
    }
    let front = (area > 0.0) != q.mirrored;
    if !front && !mat.two_sided {
        return;
    }
    let side = if front { 1.0 } else { -1.0 };
    let base = mat.color;
    let uvs = &q.p.mesh.uvs;
    let tt = mat.uv.filter(|u| {
        u.rotation != 0.0 || u.offset[0] != 0.0 || u.offset[1] != 0.0 || u.scale[0] != 1.0 || u.scale[1] != 1.0
    });
    let w = fb.w;
    thumb_raster(ax, ay, bx, by, cx, cy, w, |x, y, w0, w1, w2| {
        let z = w0 * q.sz[va] + w1 * q.sz[vb] + w2 * q.sz[vc];
        let at = y * w + x;
        if z >= depth[at] as f64 {
            return;
        }
        let (mut a, mut r, mut g, mut b) = (base[3], base[0], base[1], base[2]);
        if let Some(pic) = &mat.picture {
            let mut u = w0 * uvs[va * 2] as f64 + w1 * uvs[vb * 2] as f64 + w2 * uvs[vc * 2] as f64;
            let mut v = w0 * uvs[va * 2 + 1] as f64 + w1 * uvs[vb * 2 + 1] as f64 + w2 * uvs[vc * 2 + 1] as f64;
            if let Some(tt) = &tt {
                [u, v] = apply_texture_transform(tt, u, v);
            }
            let tex = sample(pic, mat.wrap, u, v);
            r *= tex[0];
            g *= tex[1];
            b *= tex[2];
            a *= tex[3];
        }
        if mat.alpha == Alpha::Cutout && a < mat.cutoff {
            return;
        }
        if mat.alpha != Alpha::Blend {
            a = 1.0;
        }
        let n = norm(std::array::from_fn(|c| {
            side * (w0 * q.nor[va * 3 + c] + w1 * q.nor[vb * 3 + c] + w2 * q.nor[vc * 3 + c])
        }));
        let lit = AMBIENT + KEY_K * f64::max(0.0, dot(n, fb.lights.0)) + FILL_K * f64::max(0.0, dot(n, fb.lights.1));
        r = f64::min(1.0, r * lit);
        g = f64::min(1.0, g * lit);
        b = f64::min(1.0, b * lit);
        let o = at * 4;
        if blend {
            rgba[o] = (r * a + rgba[o] as f64 * (1.0 - a)) as f32;
            rgba[o + 1] = (g * a + rgba[o + 1] as f64 * (1.0 - a)) as f32;
            rgba[o + 2] = (b * a + rgba[o + 2] as f64 * (1.0 - a)) as f32;
            rgba[o + 3] = (a + rgba[o + 3] as f64 * (1.0 - a)) as f32;
        } else {
            rgba[o] = r as f32;
            rgba[o + 1] = g as f32;
            rgba[o + 2] = b as f32;
            rgba[o + 3] = 1.0;
            depth[at] = z as f32;
        }
    });
}

/// The drawn buffer averaged down by SUPER, alpha-weighted.
fn downsample(rgba: &[f32], w: usize, size: usize) -> ThumbImage {
    let mut out = vec![0u8; size * size * 4];
    let round = super::js::round;
    for y in 0..size {
        for x in 0..size {
            let (mut r, mut g, mut b, mut a) = (0.0f64, 0.0, 0.0, 0.0);
            for j in 0..SUPER {
                for i in 0..SUPER {
                    let o = ((y * SUPER + j) * w + (x * SUPER + i)) * 4;
                    r += rgba[o] as f64;
                    g += rgba[o + 1] as f64;
                    b += rgba[o + 2] as f64;
                    a += rgba[o + 3] as f64;
                }
            }
            let o = (y * size + x) * 4;
            if a > 0.0 {
                out[o] = round((r / a) * 255.0) as u8;
                out[o + 1] = round((g / a) * 255.0) as u8;
                out[o + 2] = round((b / a) * 255.0) as u8;
            }
            out[o + 3] = round((a / (SUPER * SUPER) as f64) * 255.0) as u8;
        }
    }
    ThumbImage { width: size, height: size, data: out }
}

// ── the PNG ──
const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// src/systems/save/saveTransfer.js crc32 (the PNG chunks' CRC).
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in bytes {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    c ^ 0xffff_ffff
}
fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in bytes {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// An RGBA image as a PNG: 8 bits a channel, colour type 6, every row filtered None, one IDAT.
pub fn encode_png(img: &ThumbImage) -> Vec<u8> {
    let (w, h) = (img.width, img.height);
    let mut raw = Vec::with_capacity(h * (w * 4 + 1));
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&img.data[y * w * 4..(y + 1) * w * 4]);
    }
    let deflated = deflate_raw(&raw);
    // zlib: CMF 0x78, FLG 0x01, then the Adler-32
    let mut z = vec![0x78, 0x01];
    z.extend_from_slice(&deflated);
    z.extend_from_slice(&adler32(&raw).to_be_bytes());
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    let mut out = PNG_SIGNATURE.to_vec();
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// src/formats/rawDeflate.js deflateRaw: LZ77 over a 32 KiB window (a hash of three bytes, chains of 32) coded with the
/// fixed Huffman tables in one final block, so the same bytes always pack the same way.
/// shortcut: a private copy of the writer; move it to a shared crate when another port (the snowpack's save) needs it.
pub fn deflate_raw(input: &[u8]) -> Vec<u8> {
    const LEN_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227,
        258,
    ];
    const LEN_EXTRA: [u32; 29] =
        [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    const DIST_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097,
        6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u32; 30] =
        [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
    const WINDOW: usize = 32768;
    const MAX_MATCH: usize = 258;
    const CHAIN: usize = 32;
    const HASH_BITS: u32 = 15;
    fn reverse(mut code: u32, len: u32) -> u32 {
        let mut r = 0;
        for _ in 0..len {
            r = (r << 1) | (code & 1);
            code >>= 1;
        }
        r
    }
    fn fixed_lit(sym: usize) -> (u32, u32) {
        let s = sym as u32;
        if sym < 144 {
            (reverse(0x30 + s, 8), 8)
        } else if sym < 256 {
            (reverse(0x190 + s - 144, 9), 9)
        } else if sym < 280 {
            (reverse(s - 256, 7), 7)
        } else {
            (reverse(0xc0 + s - 280, 8), 8)
        }
    }
    let mut out = Vec::new();
    let (mut acc, mut nbits) = (0u32, 0u32);
    let mut put = |bits: u32, len: u32, out: &mut Vec<u8>| {
        acc |= bits << nbits;
        nbits += len;
        while nbits >= 8 {
            out.push((acc & 255) as u8);
            acc >>= 8;
            nbits -= 8;
        }
    };
    put(1, 1, &mut out);
    put(1, 2, &mut out);
    let n = input.len();
    let mut head = vec![-1i64; 1 << HASH_BITS];
    let mut prev = vec![-1i64; WINDOW];
    let hash = |i: usize| {
        (((input[i] as u32) << 10) ^ ((input[i + 1] as u32) << 5) ^ input[i + 2] as u32) as usize
            & ((1 << HASH_BITS) - 1)
    };
    let mut i = 0usize;
    while i < n {
        let (mut best_len, mut best_dist) = (0usize, 0usize);
        if i + 3 <= n {
            let mut cand = head[hash(i)];
            let mut chain = CHAIN;
            let max = MAX_MATCH.min(n - i);
            while cand >= 0 && i - cand as usize <= WINDOW && chain > 0 {
                chain -= 1;
                let c = cand as usize;
                let mut l = 0;
                while l < max && input[c + l] == input[i + l] {
                    l += 1;
                }
                if l > best_len {
                    best_len = l;
                    best_dist = i - c;
                    if l == max {
                        break;
                    }
                }
                cand = prev[c & (WINDOW - 1)];
            }
        }
        let insert = |j: usize, head: &mut [i64], prev: &mut [i64]| {
            if j + 2 < n {
                let h = hash(j);
                prev[j & (WINDOW - 1)] = head[h];
                head[h] = j as i64;
            }
        };
        if best_len >= 3 {
            let li = (0..LEN_BASE.len()).rev().find(|&k| LEN_BASE[k] <= best_len).unwrap_or(0);
            let (bits, len) = fixed_lit(257 + li);
            put(bits, len, &mut out);
            if LEN_EXTRA[li] > 0 {
                put((best_len - LEN_BASE[li]) as u32, LEN_EXTRA[li], &mut out);
            }
            let di = (0..DIST_BASE.len()).rev().find(|&k| DIST_BASE[k] <= best_dist).unwrap_or(0);
            put(reverse(di as u32, 5), 5, &mut out);
            if DIST_EXTRA[di] > 0 {
                put((best_dist - DIST_BASE[di]) as u32, DIST_EXTRA[di], &mut out);
            }
            for k in 0..best_len {
                insert(i + k, &mut head, &mut prev);
            }
            i += best_len;
        } else {
            let (bits, len) = fixed_lit(input[i] as usize);
            put(bits, len, &mut out);
            insert(i, &mut head, &mut prev);
            i += 1;
        }
    }
    // the end of block, and the last byte's bits
    let (bits, len) = fixed_lit(256);
    put(bits, len, &mut out);
    if nbits > 0 {
        out.push((acc & 255) as u8);
    }
    out
}
