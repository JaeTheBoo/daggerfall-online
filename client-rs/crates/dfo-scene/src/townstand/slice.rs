//! The RMB Resource Pack's city-wall piece (53210): the middle of the player's own wall segment (445) cut out and moved
//! onto the piece's line (src/world/townStandIns.js sliceModelX, cityWallFillModel).

use super::U;
use crate::makers::js::hypot;
use crate::makers::meshkit::{Model, Sub};

pub const CITY_WALL_PIECE: u32 = 53210;
pub const CITY_WALL_MODEL: u32 = 445;
/// In classic units: the gap's middle in the piece's frame (x along the wall, z across), its length, the lift.
pub const CITY_WALL_FILL_X: f64 = 128.0;
pub const CITY_WALL_FILL_Z: f64 = 128.0;
pub const CITY_WALL_FILL_LENGTH: f64 = 128.0;
pub const CITY_WALL_FILL_LIFT: f64 = 1.0;

/// How near a cut plane a vertex stands ON it, in metres (a float32 face meant for x = 1.6 m lies a hair off it).
const SLICE_ON_PLANE_M: f64 = 1e-5;

type Vert = [f64; 8];

/// A model's triangles cut to the slab `x0 <= x <= x1` (metres), each kept part's attributes interpolated along its
/// cut edges, its winding kept. A face ON a cut is kept when it looks out of the slab and dropped when it looks in.
/// None when nothing of the model lies in the slab.
pub fn slice_model_x(model: &Model, x0: f64, x1: f64) -> Option<Model> {
    let (p, n, t) = (&model.positions, &model.normals, &model.uvs);
    let vert = |i: usize| -> Vert {
        let f = |v: f32| v as f64;
        [
            f(p[i * 3]),
            f(p[i * 3 + 1]),
            f(p[i * 3 + 2]),
            f(n[i * 3]),
            f(n[i * 3 + 1]),
            f(n[i * 3 + 2]),
            f(t[i * 2]),
            f(t[i * 2 + 1]),
        ]
    };
    let snap = |d: f64| if d.abs() <= SLICE_ON_PLANE_M { 0.0 } else { d };
    let below = |v: &Vert| snap(v[0] - x0);
    let above = |v: &Vert| snap(x1 - v[0]);
    // Sutherland-Hodgman against one plane: side(v) >= 0 is kept
    let clip = |poly: &[Vert], side: &dyn Fn(&Vert) -> f64| -> Vec<Vert> {
        let mut out = Vec::new();
        for k in 0..poly.len() {
            let (a, b) = (&poly[k], &poly[(k + 1) % poly.len()]);
            let (da, db) = (side(a), side(b));
            if da >= 0.0 {
                out.push(*a);
            }
            if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                let s = da / (da - db);
                out.push(std::array::from_fn(|j| a[j] + (b[j] - a[j]) * s));
            }
        }
        out
    };
    let area2 = |a: &Vert, b: &Vert, c: &Vert| {
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        hypot(&[u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]])
    };
    let mut out = Model::default();
    let push = |out: &mut Model, v: &Vert| -> u32 {
        let l = hypot(&v[3..6]);
        let l = if l == 0.0 { 1.0 } else { l };
        out.positions.extend([v[0] as f32, v[1] as f32, v[2] as f32]);
        out.normals.extend([(v[3] / l) as f32, (v[4] / l) as f32, (v[5] / l) as f32]);
        out.uvs.extend([v[6] as f32, v[7] as f32]);
        (out.positions.len() / 3 - 1) as u32
    };
    let ix = &model.indices;
    for sm in &model.sub_meshes {
        let start = out.indices.len();
        let mut k = sm.start_index as usize;
        while k < (sm.start_index + sm.primitive_count * 3) as usize {
            let tri = [vert(ix[k] as usize), vert(ix[k + 1] as usize), vert(ix[k + 2] as usize)];
            k += 3;
            if tri.iter().all(|v| below(v) == 0.0) && tri[0][3] >= 0.0 {
                continue; // on the low cut, looking into the slab
            }
            if tri.iter().all(|v| above(v) == 0.0) && tri[0][3] <= 0.0 {
                continue; // on the high cut, looking into the slab
            }
            let poly = clip(&clip(&tri, &below), &above);
            for q in 1..poly.len().saturating_sub(1) {
                if area2(&poly[0], &poly[q], &poly[q + 1]) < 1e-12 {
                    continue; // a sliver the cut left on its plane
                }
                let tri = [push(&mut out, &poly[0]), push(&mut out, &poly[q]), push(&mut out, &poly[q + 1])];
                out.indices.extend(tri);
            }
        }
        let count = (out.indices.len() - start) / 3;
        if count > 0 {
            out.sub_meshes.push(Sub { tex: sm.tex, start_index: start as u32, primitive_count: count as u32 });
        }
    }
    (!out.indices.is_empty()).then_some(out)
}

/// The wall piece's stand-in out of the player's own wall segment `wall` (the 445), or None without it.
pub fn city_wall_fill_model(wall: &Model) -> Option<Model> {
    if wall.positions.is_empty() {
        return None;
    }
    let half = (CITY_WALL_FILL_LENGTH / 2.0) * U;
    let mut cut = slice_model_x(wall, -half, half)?;
    let d = [CITY_WALL_FILL_X * U, CITY_WALL_FILL_LIFT * U, CITY_WALL_FILL_Z * U];
    for (i, p) in cut.positions.iter_mut().enumerate() {
        *p = (*p as f64 + d[i % 3]) as f32;
    }
    Some(cut)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::makers::meshkit::MeshBuilder;

    #[test]
    fn a_box_cut_keeps_its_middle() {
        let mut m = MeshBuilder::new();
        m.box_([3, 4], [0.0; 3], [4.0, 1.0, 1.0], 1.0);
        let cut = slice_model_x(&m.build(), -1.0, 1.0).expect("a slab of the box");
        assert!(cut.positions.chunks(3).all(|p| p[0].abs() <= 1.0 + 1e-6));
        assert!(slice_model_x(&m.build(), 5.0, 6.0).is_none());
        assert!(city_wall_fill_model(&Model::default()).is_none());
    }
}
