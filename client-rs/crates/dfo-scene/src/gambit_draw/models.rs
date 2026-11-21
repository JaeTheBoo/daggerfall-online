//! The game's models (src/render/gambitTableDraw.js matModel, stoneModel, discModel, fxQuadModel, spikesModel,
//! gambitPlateModel, and src/render/cardTableDraw.js plateModel): every one a list of quads on one texture record of
//! [`GAMBIT_ARCHIVE`].

use super::{gambit_atlas_cell, gambit_cell_uv, gambit_fx_uv, GAMBIT_ARCHIVE, GAMBIT_ATLAS, GAMBIT_FX, GAMBIT_MAT};
use crate::cards::motion::{CARD_L, CARD_T, CARD_W};
use crate::gambit::{
    GambitPlaces, GAMBIT_MAT_LIFT, GAMBIT_PILLAR_H, GAMBIT_PILLAR_R, GAMBIT_WALL_H, GAMBIT_WATER_DROP, KG_COLS, KG_ROWS,
};
use crate::makers::js::{cos, sin, PI};
use crate::mesh::{ModelMesh, SubMeshDraw};
use dfo_arena::gambit::law::{TILE_PILLAR, TILE_WALL, TILE_WATER};

type V3 = [f64; 3];
type Uv = [f64; 2];

/// GAMBIT_PILLAR_SIDES and GAMBIT_DISC_SIDES: a column's faces, a stand's.
pub const GAMBIT_PILLAR_SIDES: u32 = 12;
pub const GAMBIT_DISC_SIDES: u32 = 20;

/// builder(): quads wound so cross(b - a, c - a) runs along their normal, whatever order their corners came in.
#[derive(Default)]
struct Builder {
    positions: Vec<f64>,
    normals: Vec<f64>,
    uvs: Vec<f64>,
    indices: Vec<u32>,
}

impl Builder {
    fn quad(&mut self, p: [V3; 4], n: V3, uv: [Uv; 4]) {
        let base = (self.positions.len() / 3) as u32;
        for (q, t) in p.iter().zip(uv) {
            self.positions.extend(q);
            self.normals.extend(n);
            self.uvs.extend(t);
        }
        let [a, b, c, _] = p;
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        if cr[0] * n[0] + cr[1] * n[1] + cr[2] * n[2] >= 0.0 {
            self.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        } else {
            self.indices.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        }
    }
    /// modelOf: the arrays (as Float32Array / Uint32Array), every triangle on `record`.
    fn model(self, record: u32) -> ModelMesh {
        let n = self.indices.len() as u32;
        ModelMesh {
            positions: self.positions.iter().map(|&x| x as f32).collect(),
            normals: self.normals.iter().map(|&x| x as f32).collect(),
            uvs: self.uvs.iter().map(|&x| x as f32).collect(),
            indices: self.indices,
            draws: vec![SubMeshDraw { archive: GAMBIT_ARCHIVE, record, start_index: 0, index_count: n }],
        }
    }
}

fn tile_at(tiles: &[i64], c: i32, r: i32) -> Option<i64> {
    tiles.get((r * KG_COLS + c) as usize).copied()
}

/// matModel: the mat's top a quad a cell (a water cell GAMBIT_WATER_DROP under the rest, its recess walled where its
/// neighbour is dry) and its four edges down to the felt; UVs the mat canvas's. No `tiles`: the whole mat level.
pub fn mat_model(places: &GambitPlaces, tiles: Option<&[i64]>) -> ModelMesh {
    let mut b = Builder::default();
    let top = places.top;
    let felt = top - GAMBIT_MAT_LIFT;
    let water = |c: i32, r: i32| {
        tiles.is_some_and(|t| {
            (0..KG_COLS).contains(&c) && (0..KG_ROWS).contains(&r) && tile_at(t, c, r) == Some(TILE_WATER)
        })
    };
    let pt = |ce: f64, re: f64, y: f64| {
        let p = places.at_f(ce - 0.5, re - 0.5);
        [p[0], y, p[2]]
    };
    let uv = |ce: f64, re: f64| [ce / KG_COLS as f64, 1.0 - re / KG_ROWS as f64];
    let up = [0.0, 1.0, 0.0];
    let (rt, th) = (places.right, places.to_host);
    for r in 0..KG_ROWS {
        for c in 0..KG_COLS {
            let (cf, rf) = (c as f64, r as f64);
            let y = if water(c, r) { top - GAMBIT_WATER_DROP } else { top };
            b.quad(
                [pt(cf, rf + 1.0, y), pt(cf + 1.0, rf + 1.0, y), pt(cf + 1.0, rf, y), pt(cf, rf, y)],
                up,
                [uv(cf, rf + 1.0), uv(cf + 1.0, rf + 1.0), uv(cf + 1.0, rf), uv(cf, rf)],
            );
            if !water(c, r) {
                continue;
            }
            let mid = [(cf + 0.5) / KG_COLS as f64, 1.0 - (rf + 0.5) / KG_ROWS as f64];
            let walls: [(i32, i32, Uv, Uv); 4] = [
                (1, 0, [cf + 1.0, rf], [cf + 1.0, rf + 1.0]),
                (-1, 0, [cf, rf], [cf, rf + 1.0]),
                (0, 1, [cf, rf + 1.0], [cf + 1.0, rf + 1.0]),
                (0, -1, [cf, rf], [cf + 1.0, rf]),
            ];
            for (dc, dr, a, e) in walls {
                if water(c + dc, r + dr) {
                    continue;
                }
                let (dcf, drf) = (dc as f64, dr as f64);
                let n = [-(rt[0] * dcf + th[0] * drf), 0.0, -(rt[1] * dcf + th[1] * drf)];
                b.quad([pt(a[0], a[1], y), pt(e[0], e[1], y), pt(e[0], e[1], top), pt(a[0], a[1], top)], n, [mid; 4]);
            }
        }
    }
    let (cols, rows) = (KG_COLS as f64, KG_ROWS as f64);
    let edges: [(Uv, Uv, V3); 4] = [
        ([0.0, rows], [cols, rows], [th[0], 0.0, th[1]]),
        ([cols, 0.0], [0.0, 0.0], [-th[0], 0.0, -th[1]]),
        ([cols, rows], [cols, 0.0], [rt[0], 0.0, rt[1]]),
        ([0.0, 0.0], [0.0, rows], [-rt[0], 0.0, -rt[1]]),
    ];
    for (a, e, n) in edges {
        b.quad(
            [pt(a[0], a[1], felt), pt(e[0], e[1], felt), pt(e[0], e[1], top), pt(a[0], a[1], top)],
            n,
            [uv(a[0], a[1]), uv(e[0], e[1]), uv(e[0], e[1]), uv(a[0], a[1])],
        );
    }
    b.model(GAMBIT_MAT)
}

/// stoneModel: every wall a stone block a cell square GAMBIT_WALL_H tall, every pillar a column; None for a board
/// with neither.
pub fn stone_model(places: &GambitPlaces, tiles: &[i64]) -> Option<ModelMesh> {
    let mut b = Builder::default();
    let top = places.top;
    let ut = gambit_fx_uv("stone-top", 0.05);
    let us = gambit_fx_uv("stone-side", 0.05);
    let rr = [places.right[0], 0.0, places.right[1]];
    let tt = [places.to_host[0], 0.0, places.to_host[1]];
    let at = |c: i32, r: i32, du: f64, dv: f64, y: f64| {
        let o = places.at(c, r);
        [o[0] + (rr[0] * du + tt[0] * dv) * places.cell, y, o[2] + (rr[2] * du + tt[2] * dv) * places.cell]
    };
    let side_uv = [[us[0], us[1]], [us[2], us[1]], [us[2], us[3]], [us[0], us[3]]];
    let top_uv = [[ut[0], ut[1]], [ut[2], ut[1]], [ut[2], ut[3]], [ut[0], ut[3]]];
    let mut any = false;
    for r in 0..KG_ROWS {
        for c in 0..KG_COLS {
            let t = tile_at(tiles, c, r);
            if t == Some(TILE_WALL) {
                any = true;
                let (h, e) = (top + GAMBIT_WALL_H, 0.5);
                b.quad(
                    [at(c, r, -e, e, h), at(c, r, e, e, h), at(c, r, e, -e, h), at(c, r, -e, -e, h)],
                    [0.0, 1.0, 0.0],
                    top_uv,
                );
                for (du, dv) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    let n = [rr[0] * du + tt[0] * dv, 0.0, rr[2] * du + tt[2] * dv];
                    let (a, q) = if du != 0.0 { ([du * e, -e], [du * e, e]) } else { ([-e, dv * e], [e, dv * e]) };
                    b.quad(
                        [
                            at(c, r, a[0], a[1], top),
                            at(c, r, q[0], q[1], top),
                            at(c, r, q[0], q[1], h),
                            at(c, r, a[0], a[1], h),
                        ],
                        n,
                        side_uv,
                    );
                }
            } else if t == Some(TILE_PILLAR) {
                any = true;
                let (h, rad, nn) = (top + GAMBIT_PILLAR_H, GAMBIT_PILLAR_R, GAMBIT_PILLAR_SIDES as f64);
                let ring = |k: f64| [cos((k / nn) * 2.0 * PI) * rad, sin((k / nn) * 2.0 * PI) * rad];
                let centre = at(c, r, 0.0, 0.0, h);
                let (mu, mv) = ((ut[0] + ut[2]) / 2.0, (ut[1] + ut[3]) / 2.0);
                for k in 0..GAMBIT_PILLAR_SIDES {
                    let k = k as f64;
                    let ([x0, z0], [x1, z1], [xm, zm]) = (ring(k), ring(k + 1.0), ring(k + 0.5));
                    let n = [rr[0] * xm + tt[0] * zm, 0.0, rr[2] * xm + tt[2] * zm];
                    let u0 = us[0] + ((us[2] - us[0]) * k) / nn;
                    let u1 = us[0] + ((us[2] - us[0]) * (k + 1.0)) / nn;
                    b.quad(
                        [at(c, r, x0, z0, top), at(c, r, x1, z1, top), at(c, r, x1, z1, h), at(c, r, x0, z0, h)],
                        n,
                        [[u0, us[1]], [u1, us[1]], [u1, us[3]], [u0, us[3]]],
                    );
                    b.quad(
                        [centre, at(c, r, x0, z0, h), at(c, r, x1, z1, h), centre],
                        [0.0, 1.0, 0.0],
                        [[mu, mv], [ut[0], ut[1]], [ut[2], ut[1]], [mu, mv]],
                    );
                }
            }
        }
    }
    any.then(|| b.model(GAMBIT_FX))
}

/// discModel: a stand, a turned disc of radius 1 from y 0 to 1 (scaled where drawn), its top the stand's cell seen
/// from above and its side its band. `key` a stand key.
pub fn disc_model(key: &str) -> ModelMesh {
    let mut b = Builder::default();
    let uv = gambit_fx_uv(key, 0.02);
    let nn = GAMBIT_DISC_SIDES as f64;
    let (mu, mv) = ((uv[0] + uv[2]) / 2.0, (uv[1] + uv[3]) / 2.0);
    let (ru, rv) = ((uv[2] - uv[0]) / 2.0, (uv[3] - uv[1]) / 2.0);
    let band = [uv[0], uv[3] - (uv[3] - uv[1]) * 0.06];
    for k in 0..GAMBIT_DISC_SIDES {
        let k = k as f64;
        let a0 = (k / nn) * 2.0 * PI;
        let a1 = ((k + 1.0) / nn) * 2.0 * PI;
        let am = (a0 + a1) / 2.0;
        let p0 = [cos(a0), sin(a0)];
        let p1 = [cos(a1), sin(a1)];
        b.quad(
            [[p0[0], 0.0, p0[1]], [p1[0], 0.0, p1[1]], [p1[0], 1.0, p1[1]], [p0[0], 1.0, p0[1]]],
            [cos(am), 0.0, sin(am)],
            [band; 4],
        );
        b.quad(
            [[0.0, 1.0, 0.0], [p0[0], 1.0, p0[1]], [p1[0], 1.0, p1[1]], [0.0, 1.0, 0.0]],
            [0.0, 1.0, 0.0],
            [[mu, mv], [mu + p0[0] * ru, mv + p0[1] * rv], [mu + p1[0] * ru, mv + p1[1] * rv], [mu, mv]],
        );
    }
    b.model(GAMBIT_FX)
}

/// fxQuadModel: a unit quad (X and Y 0..1, facing +Z) on an effects' cell; `flat` lays it in X and Z facing up,
/// centred.
pub fn fx_quad_model(key: &str, flat: bool) -> ModelMesh {
    let mut b = Builder::default();
    let [u0, v0, u1, v1] = gambit_fx_uv(key, 0.0);
    let uv = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    if flat {
        b.quad([[-0.5, 0.0, 0.5], [0.5, 0.0, 0.5], [0.5, 0.0, -0.5], [-0.5, 0.0, -0.5]], [0.0, 1.0, 0.0], uv);
    } else {
        b.quad([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]], [0.0, 0.0, 1.0], uv);
    }
    b.model(GAMBIT_FX)
}

/// spikesModel: six spikes over a cell of side 1, from y 0 to 1 (scaled where drawn).
pub fn spikes_model() -> ModelMesh {
    let mut b = Builder::default();
    let [u0, v0, u1, v1] = gambit_fx_uv("steel", 0.1);
    for k in 0..6 {
        let cx = -0.28 + (k % 3) as f64 * 0.28;
        let cz = -0.18 + (k / 3) as f64 * 0.36;
        let w = 0.1;
        let apex = [cx, 1.0, cz];
        for (dx, dz) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
            let a = [cx + (dx - dz) * w, 0.0, cz + (dz + dx) * w];
            let e = [cx + (dx + dz) * w, 0.0, cz + (dz - dx) * w];
            let mid = (u0 + u1) / 2.0;
            b.quad([a, e, apex, apex], [dx, 0.4, dz], [[u0, v0], [u1, v0], [mid, v1], [mid, v1]]);
        }
    }
    b.model(GAMBIT_FX)
}

/// cardTableDraw.js plateModel: the card's body (its face +Y, its back -Y, its four edges), each face on its UV
/// rectangle `[u0, v0, u1, v1]`, every quad wound counter-clockwise about its normal; one submesh on `record`.
pub fn plate_model(face: [f64; 4], back: [f64; 4], edge: [f64; 4], record: u32) -> ModelMesh {
    let (w, l, t) = (CARD_W / 2.0, CARD_L / 2.0, CARD_T / 2.0);
    let mut b = Builder::default();
    let mut quad = |p: [V3; 4], n: V3, uv: [Uv; 4]| {
        let base = (b.positions.len() / 3) as u32;
        for (q, u) in p.iter().zip(uv) {
            b.positions.extend(q);
            b.normals.extend(n);
            b.uvs.extend(u);
        }
        b.indices.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    };
    let [fu0, fv0, fu1, fv1] = face;
    let [bu0, bv0, bu1, bv1] = back;
    let [su0, sv0, su1, sv1] = edge;
    quad(
        [[-w, t, -l], [w, t, -l], [w, t, l], [-w, t, l]],
        [0.0, 1.0, 0.0],
        [[fu0, fv0], [fu1, fv0], [fu1, fv1], [fu0, fv1]],
    );
    quad(
        [[-w, -t, l], [w, -t, l], [w, -t, -l], [-w, -t, -l]],
        [0.0, -1.0, 0.0],
        [[bu0, bv1], [bu1, bv1], [bu1, bv0], [bu0, bv0]],
    );
    let s = [[su0, sv0], [su1, sv0], [su1, sv1], [su0, sv1]];
    quad([[w, -t, -l], [w, -t, l], [w, t, l], [w, t, -l]], [1.0, 0.0, 0.0], s);
    quad([[-w, -t, l], [-w, -t, -l], [-w, t, -l], [-w, t, l]], [-1.0, 0.0, 0.0], s);
    quad([[-w, -t, l], [-w, t, l], [w, t, l], [w, -t, l]], [0.0, 0.0, 1.0], s);
    quad([[w, -t, -l], [w, t, -l], [-w, t, -l], [-w, -t, -l]], [0.0, 0.0, -1.0], s);
    b.model(record)
}

/// gambitPlateModel: a piece's standee on the atlas - its picture on both faces (the back's turned to read the right
/// way round from behind), the back's stock on its edges.
pub fn gambit_plate_model(key: &str) -> ModelMesh {
    let [u0, v0, u1, v1] = gambit_cell_uv(gambit_atlas_cell(key));
    plate_model([u0, v0, u1, v1], [u1, v0, u0, v1], gambit_cell_uv(gambit_atlas_cell("back")), GAMBIT_ATLAS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gambit::gambit_places;

    #[test]
    fn counts() {
        let p = gambit_places([0.0, 0.8, 0.0], 0.3, [0.0, 0.0, 2.0], false);
        let flat = mat_model(&p, None);
        assert_eq!(flat.positions.len() / 3, 4 * (15 * 13 + 4) as usize);
        let mut tiles = vec![0i64; 195];
        tiles[20] = TILE_WATER;
        tiles[21] = TILE_WALL;
        tiles[40] = TILE_PILLAR;
        assert_eq!(mat_model(&p, Some(&tiles)).positions.len(), flat.positions.len() + 4 * 4 * 3);
        let s = stone_model(&p, &tiles).expect("a wall and a pillar");
        assert_eq!(s.positions.len() / 3, 4 * (5 + 2 * 12));
        assert!(stone_model(&p, &[0; 195]).is_none());
        assert_eq!(disc_model("stand-0").indices.len(), 6 * 40);
        assert_eq!(spikes_model().indices.len(), 6 * 24);
        assert_eq!(gambit_plate_model("back").draws[0].record, GAMBIT_ATLAS);
    }

    #[test]
    fn a_quad_faces_its_normal_either_way_round() {
        let mut b = Builder::default();
        let p = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        b.quad(p, [0.0, 0.0, 1.0], [[0.0; 2]; 4]);
        b.quad(p, [0.0, 0.0, -1.0], [[0.0; 2]; 4]);
        assert_eq!(b.indices, [0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6]);
    }
}
