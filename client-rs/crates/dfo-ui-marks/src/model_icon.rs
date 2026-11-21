//! A model baked into an icon, ported from `src/ui/modelIcon.js`'s `bakeModelIcon`: the mesh turned a little and
//! tipped toward the eye, fitted to a square, its faces drawn nearest-first with the texture under each texel
//! lit by one fixed light (both faces lit alike), and the picture cut to what was drawn.
//!
//! Loading the model (ARCH3D.BSA through the mesh reader, or a wagon's own model) and the cache by id are the
//! host's: it hands [`bake_model_icon`] a [`IconModel`] and a texture lookup. The picture comes back top row first
//! (the JS's colour32 is bottom row first; the pixels are the same).

use dfo_ui::image::UiImage;

pub const ICON_YAW: f64 = -0.6;
pub const ICON_PITCH: f64 = 0.42;
pub const ICON_LIGHT: [f64; 3] = [-0.45, 0.7, 0.55];
pub const ICON_AMBIENT: f64 = 0.45;
pub const ICON_SIZE: u32 = 44;

/// A sub-mesh: its texture's archive and record, and its triangles in the index list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconSub {
    pub archive: i32,
    pub record: i32,
    pub start_index: usize,
    pub primitive_count: usize,
}

/// The model as the mesh reader gives it (uvs with the reader's -(V / height)).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct IconModel {
    pub positions: Vec<f32>,
    pub indices: Vec<u32>,
    pub uvs: Option<Vec<f32>>,
    pub subs: Vec<IconSub>,
}

/// A texture: its size and its colour32 (bottom row first, RGBA).
pub struct IconTexture<'a> {
    pub width: usize,
    pub height: usize,
    pub colors: &'a [u8],
}

/// `bakeModelIcon` at `size` pixels with `pad` round it; `None` when nothing draws.
pub fn bake_model_icon<'a>(
    m: &IconModel,
    texels: &dyn Fn(i32, i32) -> Option<IconTexture<'a>>,
    size: u32,
    pad: f64,
) -> Option<UiImage> {
    let (pos, idx) = (&m.positions, &m.indices);
    if idx.len() < 3 {
        return None;
    }
    let n = pos.len() / 3;
    let (cy, sy, cp, sp) = (ICON_YAW.cos(), ICON_YAW.sin(), ICON_PITCH.cos(), ICON_PITCH.sin());
    let (mut vx, mut vy, mut vz) = (vec![0f32; n], vec![0f32; n], vec![0f32; n]);
    let (mut x0, mut x1, mut y0, mut y1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for i in 0..n {
        let (px, py, pz) = (pos[i * 3] as f64, pos[i * 3 + 1] as f64, pos[i * 3 + 2] as f64);
        let (rx, rz) = (px * cy + pz * sy, -px * sy + pz * cy);
        let (ry, rz2) = (py * cp - rz * sp, py * sp + rz * cp);
        // Float32Array keeps the turned points at single precision
        (vx[i], vy[i], vz[i]) = (rx as f32, ry as f32, rz2 as f32);
        let (rx, ry) = (vx[i] as f64, vy[i] as f64);
        (x0, x1, y0, y1) = (x0.min(rx), x1.max(rx), y0.min(ry), y1.max(ry));
    }
    let span = (x1 - x0).max(y1 - y0);
    if span.is_nan() || span <= 0.0 {
        return None;
    }
    let w = size.max(1) as usize;
    let wf = w as f64;
    let k = (wf - 2.0 * pad) / span;
    let ox = pad + (wf - 2.0 * pad - (x1 - x0) * k) / 2.0;
    let oy = pad + (wf - 2.0 * pad - (y1 - y0) * k) / 2.0;
    let sx = |i: usize| ox + (vx[i] as f64 - x0) * k;
    let sy2 = |i: usize| wf - (oy + (vy[i] as f64 - y0) * k);
    let mut rgba = vec![0u8; w * w * 4];
    let mut depth = vec![f64::NEG_INFINITY; w * w];
    let l = ICON_LIGHT;
    let ll = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
    let all = [IconSub { archive: -1, record: -1, start_index: 0, primitive_count: idx.len() / 3 }];
    let subs: &[IconSub] = if m.subs.is_empty() { &all } else { &m.subs };
    let (mut drew, mut bx0, mut bx1, mut by0, mut by1) = (false, w, 0usize, w, 0usize);
    for sm in subs {
        let tex = texels(sm.archive, sm.record);
        let end = idx.len().min(sm.start_index + sm.primitive_count * 3);
        let mut t = sm.start_index;
        while t + 2 < end {
            let (a, b, c) = (idx[t] as usize, idx[t + 1] as usize, idx[t + 2] as usize);
            t += 3;
            let f = |v: &Vec<f32>, i: usize| v[i] as f64;
            let (ux, uy, uz) = (f(&vx, b) - f(&vx, a), f(&vy, b) - f(&vy, a), f(&vz, b) - f(&vz, a));
            let (wx, wy, wz) = (f(&vx, c) - f(&vx, a), f(&vy, c) - f(&vy, a), f(&vz, c) - f(&vz, a));
            let (nx, ny, nz) = (uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx);
            let nl = (nx * nx + ny * ny + nz * nz).sqrt();
            if nl.is_nan() || nl <= 0.0 {
                continue;
            }
            let shade = ICON_AMBIENT + (1.0 - ICON_AMBIENT) * ((nx * l[0] + ny * l[1] + nz * l[2]) / (nl * ll)).abs();
            let (ax, ay, bx, by, cx, cyy) = (sx(a), sy2(a), sx(b), sy2(b), sx(c), sy2(c));
            let area = (bx - ax) * (cyy - ay) - (by - ay) * (cx - ax);
            if area.abs() < 1e-9 {
                continue;
            }
            let min_x = ax.min(bx).min(cx).floor().max(0.0) as usize;
            let max_x = (ax.max(bx).max(cx).ceil() as i64).min(w as i64 - 1);
            let min_y = ay.min(by).min(cyy).floor().max(0.0) as usize;
            let max_y = (ay.max(by).max(cyy).ceil() as i64).min(w as i64 - 1);
            if max_x < 0 || max_y < 0 {
                continue;
            }
            for py in min_y..=max_y as usize {
                for px in min_x..=max_x as usize {
                    let (qx, qy) = (px as f64 + 0.5, py as f64 + 0.5);
                    let w0 = ((bx - qx) * (cyy - qy) - (by - qy) * (cx - qx)) / area;
                    let w1 = ((cx - qx) * (ay - qy) - (cyy - qy) * (ax - qx)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let z = w0 * f(&vz, a) + w1 * f(&vz, b) + w2 * f(&vz, c);
                    let o = py * w + px;
                    if z <= depth[o] {
                        continue;
                    }
                    depth[o] = z;
                    let (mut r, mut g, mut bl) = (150.0, 120.0, 90.0);
                    if let (Some(tx), Some(uv)) = (&tex, &m.uvs) {
                        if tx.width > 0 && tx.height > 0 {
                            let uvf = |i: usize| uv[i] as f64;
                            let u = w0 * uvf(a * 2) + w1 * uvf(b * 2) + w2 * uvf(c * 2);
                            let v = -(w0 * uvf(a * 2 + 1) + w1 * uvf(b * 2 + 1) + w2 * uvf(c * 2 + 1));
                            let col = (((u - u.floor()) * tx.width as f64).floor() as usize).min(tx.width - 1);
                            let row_top = (((v - v.floor()) * tx.height as f64).floor() as usize).min(tx.height - 1);
                            let ti = ((tx.height - 1 - row_top) * tx.width + col) * 4;
                            (r, g, bl) = (tx.colors[ti] as f64, tx.colors[ti + 1] as f64, tx.colors[ti + 2] as f64);
                        }
                    }
                    // Uint8ClampedArray rounds half to even
                    let q = |x: f64| x.clamp(0.0, 255.0).round_ties_even() as u8;
                    let p = o * 4;
                    rgba[p..p + 4].copy_from_slice(&[q(r * shade), q(g * shade), q(bl * shade), 255]);
                    drew = true;
                    (bx0, bx1, by0, by1) = (bx0.min(px), bx1.max(px), by0.min(py), by1.max(py));
                }
            }
        }
    }
    if !drew {
        return None;
    }
    let (cw, ch) = (bx1 - bx0 + 1, by1 - by0 + 1);
    let mut out = Vec::with_capacity(cw * ch * 4);
    for y in by0..=by1 {
        out.extend_from_slice(&rgba[(y * w + bx0) * 4..(y * w + bx1 + 1) * 4]);
    }
    Some(UiImage { width: cw as u32, height: ch as u32, rgba: out })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_bakes_lit_and_cropped() {
        let m = IconModel {
            positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0],
            indices: vec![0, 1, 2, 0, 2, 3],
            uvs: None,
            subs: vec![],
        };
        let img = bake_model_icon(&m, &|_, _| None, ICON_SIZE, 1.0).unwrap();
        assert!(img.width <= 44 && img.height <= 44 && img.height > 30);
        // every drawn texel is the fallback wood, lit
        let p = &img.rgba[(img.height as usize / 2 * img.width as usize + img.width as usize / 2) * 4..][..4];
        assert_eq!(p[3], 255);
        assert!(p[0] > p[1] && p[1] > p[2]);
        assert!(bake_model_icon(&IconModel::default(), &|_, _| None, 44, 1.0).is_none());
    }

    #[test]
    fn a_texture_is_sampled_from_its_bottom_row() {
        let m = IconModel {
            positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0],
            indices: vec![0, 1, 2],
            uvs: Some(vec![0.1, -0.1, 0.1, -0.1, 0.1, -0.1]),
            subs: vec![IconSub { archive: 1, record: 0, start_index: 0, primitive_count: 1 }],
        };
        // a 1 x 2 texture: bottom row red, top row green; v = 0.1 from the top is the top row
        let colors = [255u8, 0, 0, 255, 0, 255, 0, 255];
        let img =
            bake_model_icon(&m, &|_, _| Some(IconTexture { width: 1, height: 2, colors: &colors }), 44, 1.0).unwrap();
        let lit: Vec<&[u8]> = img.rgba.chunks(4).filter(|p| p[3] == 255).collect();
        assert!(!lit.is_empty() && lit.iter().all(|p| p[1] > 0 && p[0] == 0));
    }
}
