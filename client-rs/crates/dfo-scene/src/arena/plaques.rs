//! src/world/arena/arenaPlaques.js: the Hall of Champions' plaque wall: the board (bare or with its picture set in) and the row of
//! plaques about the Keeper, laid off the collider's rays.

use crate::makers::js::{atan2, cos, sin, PI};
use crate::mesh::{js_hypot, ModelMesh, SubMeshDraw};

pub const PLAQUE_MODEL: u32 = 864110;
pub const PLAQUE_BARE_MODEL: u32 = 864111;
pub const PLAQUE_MAX: usize = 10;
pub const PLAQUE_W: f64 = 0.8;
pub const PLAQUE_H: f64 = 0.62;
pub const PLAQUE_D: f64 = 0.05;
/// PLAQUE_PICTURE: archive, record, w, h.
pub const PLAQUE_PICTURE: (u32, u32, f64, f64) = (48, 3, 0.66, 0.48);
pub const PLAQUE_GAP_M: f64 = 1.0;
pub const PLAQUE_UP_M: f64 = 1.65;
pub const PLAQUE_LOOK_M: f64 = 7.0;
pub const PLAQUE_OFF_M: f64 = 0.02;
pub const PLAQUE_FLAT_M: f64 = 0.2;
pub const PLAQUE_WOOD: (u32, u32) = (0, 46);

type V3 = [f64; 3];

struct Group {
    tex: (u32, u32),
    p: Vec<f64>,
    n: Vec<f64>,
    uv: Vec<f64>,
    i: Vec<u32>,
}

/// plaqueModel: a board facing +z, its back's middle at the origin; `picture` set into its face, or bare wood.
pub fn plaque_model(picture: bool) -> ModelMesh {
    let mut groups: Vec<Group> = Vec::new();
    let quad_uv = [[0.0, 0.0], [1.0, 0.0], [1.0, -1.0], [0.0, -1.0]];
    let mut quad = |tex: (u32, u32), pts: [V3; 4], n: V3| {
        let gi = groups.iter().position(|g| g.tex == tex).unwrap_or_else(|| {
            groups.push(Group { tex, p: vec![], n: vec![], uv: vec![], i: vec![] });
            groups.len() - 1
        });
        let g = &mut groups[gi];
        let (a, b, c) = (pts[0], pts[1], pts[2]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let order =
            if cr[0] * n[0] + cr[1] * n[1] + cr[2] * n[2] < 0.0 { [0, 3, 2, 0, 2, 1] } else { [0, 1, 2, 0, 2, 3] };
        let base = (g.p.len() / 3) as u32;
        for k in 0..4 {
            g.p.extend_from_slice(&pts[k]);
            g.n.extend_from_slice(&n);
            g.uv.extend_from_slice(&quad_uv[k]);
        }
        g.i.extend(order.map(|k| base + k));
    };
    let (w, h, d) = (PLAQUE_W / 2.0, PLAQUE_H / 2.0, PLAQUE_D);
    let face = [[w, h, d], [-w, h, d], [-w, -h, d], [w, -h, d]];
    let back = face.map(|[x, y, _]| [x, y, 0.0]);
    if picture {
        let (pw, ph, z) = (PLAQUE_PICTURE.2 / 2.0, PLAQUE_PICTURE.3 / 2.0, d + 0.008);
        quad(
            (PLAQUE_PICTURE.0, PLAQUE_PICTURE.1),
            [[pw, ph, z], [-pw, ph, z], [-pw, -ph, z], [pw, -ph, z]],
            [0.0, 0.0, 1.0],
        );
    }
    quad(PLAQUE_WOOD, face, [0.0, 0.0, 1.0]);
    for k in 0..4 {
        let (a, b, c, dd) = (face[k], face[(k + 1) % 4], back[(k + 1) % 4], back[k]);
        let (mx, my) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
        let l = js_hypot(&[mx, my]);
        let l = if l == 0.0 { 1.0 } else { l };
        quad(PLAQUE_WOOD, [a, b, c, dd], [mx / l, my / l, 0.0]);
    }
    quad(PLAQUE_WOOD, [back[3], back[2], back[1], back[0]], [0.0, 0.0, -1.0]);
    let mut m = ModelMesh::default();
    for g in &groups {
        let (v, i) = ((m.positions.len() / 3) as u32, m.indices.len() as u32);
        m.positions.extend(g.p.iter().map(|&x| x as f32));
        m.normals.extend(g.n.iter().map(|&x| x as f32));
        m.uvs.extend(g.uv.iter().map(|&x| x as f32));
        m.indices.extend(g.i.iter().map(|k| k + v));
        m.draws.push(SubMeshDraw { archive: g.tex.0, record: g.tex.1, start_index: i, index_count: g.i.len() as u32 });
    }
    m
}

/// A plaque of the row: its back's middle, its turn (degrees, its face out of the wall) and its place in the reading.
#[derive(Clone, Debug, PartialEq)]
pub struct Plaque {
    pub pos: V3,
    pub yaw_deg: f64,
    pub k: usize,
}

/// hallPlaquePlan's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaquePlan {
    pub floor: f64,
    pub wall: [f64; 2],
    pub plaques: Vec<Plaque>,
}

/// hallPlaquePlan: the row of plaques about the Keeper at `at` (`ray(origin, dir, max)` the collider's distance to the
/// first surface, or infinity); None where no floor stands under her or no wall is near.
pub fn hall_plaque_plan(at: V3, ray: impl Fn(V3, V3, f64) -> f64, max: usize) -> Option<PlaquePlan> {
    if !at.iter().all(|v| v.is_finite()) {
        return None;
    }
    let drop = ray([at[0], at[1] + 0.5, at[2]], [0.0, -1.0, 0.0], 8.0);
    if !drop.is_finite() {
        return None;
    }
    let floor = at[1] + 0.5 - drop;
    let y = floor + PLAQUE_UP_M;
    let ways: [[f64; 2]; 8] = std::array::from_fn(|i| {
        let a = (i as f64 * PI) / 4.0;
        [sin(a), cos(a)]
    });
    let (mut way, mut dist) = (None, f64::INFINITY);
    for w in ways {
        let d = ray([at[0], y, at[2]], [w[0], 0.0, w[1]], PLAQUE_LOOK_M);
        if d.is_finite() && d < dist - 1e-6 {
            dist = d;
            way = Some(w);
        }
    }
    let way = way?;
    let right = [way[1], -way[0]];
    let yaw_deg = (atan2(-way[0], -way[1]) * 180.0) / PI;
    let mut spots: Vec<(f64, V3)> = Vec::new();
    let n = max;
    let mut t = 0usize;
    while spots.len() < n && t < n * 2 + 1 {
        let s = if t % 2 == 1 { 1.0 } else { -1.0 } * (t as f64 / 2.0).ceil() * PLAQUE_GAP_M;
        t += 1;
        let lat = s.abs();
        let sg = if s > 0.0 {
            1.0
        } else if s < 0.0 {
            -1.0
        } else {
            1.0
        };
        let dir = [right[0] * sg, right[1] * sg];
        if lat > 0.0 {
            let clear = ray([at[0], y, at[2]], [dir[0], 0.0, dir[1]], lat + PLAQUE_W / 2.0);
            if clear.is_finite() && clear < lat + PLAQUE_W / 2.0 {
                continue;
            }
        }
        let (x0, z0) = (at[0] + right[0] * s, at[2] + right[1] * s);
        let d = ray([x0, y, z0], [way[0], 0.0, way[1]], dist + PLAQUE_FLAT_M + 0.5);
        if !d.is_finite() || (d - dist).abs() > PLAQUE_FLAT_M {
            continue;
        }
        let back = d - PLAQUE_OFF_M;
        spots.push((s, [x0 + way[0] * back, y, z0 + way[1] * back]));
    }
    dfo_js::sort_by(&mut spots, |a, b| a.0 - b.0);
    Some(PlaquePlan {
        floor,
        wall: way,
        plaques: spots.into_iter().enumerate().map(|(k, (_, pos))| Plaque { pos, yaw_deg, k }).collect(),
    })
}
