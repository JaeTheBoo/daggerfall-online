//! The landmarks' and graht-oaks' draw each frame (src/scenes/landPropsHost.js `frame` and src/scenes/grahtHost.js
//! `frame`): dfo-hosts `land::instanced` culls the held sets about the eye and buckets them by look, variant and LOD;
//! the buckets are baked into one mesh, rebuilt only when what is drawn changes. The graht-oaks wear their pictures
//! (dfo-render `graht_oak_art`, src/render/grahtOakArt.js): the bark, and the leaves tinted by variant (GRAHT_TINTS).
//!
//! Departures, named: the renderer has no instanced low-poly pass here, so the instances are baked on the CPU; no
//! sway and no shadow casters are drawn; the graht-oak is a proxy of its skeleton (its trunk on trunkRadius and
//! trunkAxis, its crown one mass), not grahtOakMesh.js's mesh.

use std::collections::HashMap;

use dfo_hosts::land::instanced::{
    graht_frame, land_frame, InstanceFrame, PixelSet, GRAHT_LODS, GRAHT_TINTS, LPT_INSTANCE_FLOATS,
};
use dfo_render::graht_oak_art::{bark_picture, leaves_picture, Picture};
use dfo_render::{MeshData, MeshDraw, TexKey};
use dfo_rulesj::graht_oak::{trunk_axis, trunk_radius, GRAHT_DETAIL};
use dfo_scene::jungle::graht::{graht_skeleton, GRAHT_TREE_FLOATS, GRAHT_VARIANTS};
use dfo_scene::lands::mesh::{land_prop_mesh, LandMesh, LAND_LODS};
use dfo_scene::lands::props::{LAND_LOOKS, LAND_PROP_FLOATS};

use crate::world::TextureData;

/// The landmarks' colours' archive (landmarks.rs LAND_ARCHIVE): record look * 3 + submesh.
const LAND_ARCHIVE: u16 = 9104;
/// The graht-oaks' pictures' archive: record 0 the bark, 1 + variant its leaves.
const GRAHT_ARCHIVE: u16 = 9107;
// shortcut: a fixed reach, not the renderer's fog (instanced.rs fog_reach); read the sky's fog once the app holds it.
pub const DRAW_REACH: f64 = 2400.0;

/// A held pixel's sets: its landmarks, its graht-oaks and its translation.
pub struct HeldSets<'a> {
    pub props: &'a [f32],
    pub graht: &'a [f32],
    pub t: [f64; 3],
}

/// A mesh to stamp: positions, normals and uvs, and its submeshes as [first vertex, count] with their textures.
struct Stamp {
    positions: Vec<f32>,
    normals: Vec<f32>,
    uvs: Vec<f32>,
    subs: Vec<([u32; 2], TexKey)>,
}

/// What a frame drew: the landmarks' instances and counts, then the graht-oaks'.
type Drawn = (Vec<f32>, Vec<usize>, Vec<f32>, Vec<usize>);

/// The draw's state: the last frame's buckets, the meshes made, and whether the pictures went up.
#[derive(Default)]
pub struct LandDraw {
    last: Option<Drawn>,
    mesh: Option<MeshData>,
    land: HashMap<(usize, u32, usize), Option<LandMesh>>,
    oaks: HashMap<(usize, usize), Stamp>,
    sent: bool,
}

impl LandDraw {
    /// A new place: nothing drawn; the pictures go up again.
    pub fn new_place(&mut self) {
        self.last = None;
        self.mesh = None;
        self.sent = false;
    }

    /// The frame about `eye`: the landmarks (landPropsHost.js frame) and the graht-oaks (grahtHost.js frame) culled
    /// and at their LOD. True when what is drawn changed.
    pub fn look(&mut self, held: &[HeldSets], eye: [f64; 3]) -> bool {
        let land_sets: Vec<PixelSet> = held
            .iter()
            .filter(|h| h.props.len() >= LAND_PROP_FLOATS)
            .map(|h| PixelSet { items: h.props, lift: None, t: h.t })
            .collect();
        let oak_sets: Vec<PixelSet> = held
            .iter()
            .filter(|h| h.graht.len() >= GRAHT_TREE_FLOATS)
            .map(|h| PixelSet { items: h.graht, lift: None, t: h.t })
            .collect();
        let lf = land_frame(&land_sets, eye, None, DRAW_REACH, |_| true);
        let gf = graht_frame(&oak_sets, eye, None, DRAW_REACH, None, None);
        let sig = (lf.instances.clone(), lf.counts.clone(), gf.instances.clone(), gf.counts.clone());
        if self.last.as_ref() == Some(&sig) {
            return false;
        }
        self.last = Some(sig);
        let had = self.mesh.is_some();
        self.mesh = self.bake(&lf, &gf);
        had || self.mesh.is_some()
    }

    /// The mesh drawn now.
    pub fn meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.mesh.iter()
    }

    /// The graht-oaks' pictures, once.
    pub fn textures(&mut self) -> Vec<TextureData> {
        if std::mem::replace(&mut self.sent, true) {
            return Vec::new();
        }
        let up = |r: u16, p: Picture| {
            TextureData::plain(TexKey::new(GRAHT_ARCHIVE, r, 0), p.width as u32, p.height as u32, p.data)
        };
        let mut out = vec![up(0, bark_picture())];
        let leaves = leaves_picture();
        for (v, tint) in GRAHT_TINTS.iter().enumerate() {
            let mut p = leaves.clone();
            for px in p.data.chunks_exact_mut(4) {
                for c in 0..3 {
                    px[c] = (f64::from(px[c]) * tint[c]).round().clamp(0.0, 255.0) as u8;
                }
            }
            out.push(up(1 + v as u16, p));
        }
        out
    }

    fn bake(&mut self, lf: &InstanceFrame, gf: &InstanceFrame) -> Option<MeshData> {
        let mut m = MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            draws: Vec::new(),
            model: dfo_render::IDENTITY,
        };
        let maxv = dfo_hosts::land::instanced::land_max_variants();
        let lods = LAND_LODS as usize;
        for (b, (&start, &count)) in lf.starts.iter().zip(&lf.counts).enumerate() {
            if count == 0 {
                continue;
            }
            let (li, v, lod) = (b / lods / maxv, (b / lods % maxv) as u32, b % lods);
            let kind = LAND_LOOKS[li].1.kind;
            let made = self.land.entry((kind, v, lod)).or_insert_with(|| land_prop_mesh(kind, v, lod));
            let Some(lm) = made.as_ref() else { continue };
            let stamp = Stamp {
                positions: lm.positions.clone(),
                normals: lm.normals.clone(),
                uvs: lm.uvs.clone(),
                subs: (0..3).map(|s| (lm.subs[s], TexKey::new(LAND_ARCHIVE, (li * 3 + s) as u16, 0))).collect(),
            };
            stamp_all(
                &mut m,
                &stamp,
                &lf.instances[start * LPT_INSTANCE_FLOATS..(start + count) * LPT_INSTANCE_FLOATS],
            );
        }
        for (b, (&start, &count)) in gf.starts.iter().zip(&gf.counts).enumerate() {
            if count == 0 {
                continue;
            }
            let (v, lod) = (b / GRAHT_LODS, b % GRAHT_LODS);
            let stamp = self.oaks.entry((v, lod)).or_insert_with(|| oak_proxy(v, lod));
            stamp_all(&mut m, stamp, &gf.instances[start * LPT_INSTANCE_FLOATS..(start + count) * LPT_INSTANCE_FLOATS]);
        }
        (!m.indices.is_empty()).then_some(m)
    }
}

/// Every instance ([x, y, z, yaw, scale] in the scene) of one mesh, turned by its yaw and scaled, into `m`.
fn stamp_all(m: &mut MeshData, s: &Stamp, rows: &[f32]) {
    for r in rows.chunks_exact(LPT_INSTANCE_FLOATS) {
        let (c, sn, k) = (r[3].cos(), r[3].sin(), r[4]);
        for &([first, count], tex) in &s.subs {
            if count == 0 {
                continue;
            }
            let at = m.indices.len() as u32;
            for v in first as usize..(first + count) as usize {
                let (x, y, z) = (s.positions[v * 3], s.positions[v * 3 + 1], s.positions[v * 3 + 2]);
                let (nx, ny, nz) = (s.normals[v * 3], s.normals[v * 3 + 1], s.normals[v * 3 + 2]);
                m.indices.push(m.positions.len() as u32 / 3);
                m.positions.extend([r[0] + k * (x * c + z * sn), r[1] + k * y, r[2] + k * (z * c - x * sn)]);
                m.normals.extend([nx * c + nz * sn, ny, nz * c - nx * sn]);
                m.uvs.extend([s.uvs[v * 2], s.uvs[v * 2 + 1]]);
            }
            m.draws.push(MeshDraw { first_index: at, index_count: count, texture: tex });
        }
    }
}

/// A graht-oak variant's proxy at `lod`, three vertices a face: its trunk rings on trunkRadius about trunkAxis
/// (GRAHT_DETAIL's trunk sides) in bark, and its crown one mass in its variant's leaves.
// shortcut: a proxy, not grahtOakMesh.js (limbs, masses, fins, roots, cards and lianas); port that mesh (a flag-back,
// over 700 lines) and stamp it here instead.
fn oak_proxy(v: usize, lod: usize) -> Stamp {
    let sk = graht_skeleton(v.min(GRAHT_VARIANTS - 1));
    let t = &sk.trunk;
    let sides = GRAHT_DETAIL[lod].trunk_sides as usize;
    let rings = [12usize, 7, 4][lod];
    let (mut pos, mut nor, mut uv) = (Vec::new(), Vec::new(), Vec::new());
    let ring = |y: f64, a: f64| {
        let (ax, r) = (trunk_axis(t, y), trunk_radius(t, y));
        ([ax[0] + r * a.cos(), y, ax[2] + r * a.sin()], [a.cos(), 0.0, a.sin()])
    };
    let mut quad = |p: [([f64; 3], [f64; 3], [f64; 2]); 4]| {
        for i in [0, 1, 2, 0, 2, 3] {
            pos.extend(p[i].0.map(|c| c as f32));
            nor.extend(p[i].1.map(|c| c as f32));
            uv.extend(p[i].2.map(|c| c as f32));
        }
    };
    let top = sk.height.min(t.leader_top);
    for j in 0..rings {
        let (y0, y1) = (top * j as f64 / rings as f64, top * (j + 1) as f64 / rings as f64);
        for i in 0..sides {
            let (a0, a1) = (
                std::f64::consts::TAU * i as f64 / sides as f64,
                std::f64::consts::TAU * (i + 1) as f64 / sides as f64,
            );
            let (p00, n00) = ring(y0, a0);
            let (p10, n10) = ring(y0, a1);
            let (p11, n11) = ring(y1, a1);
            let (p01, n01) = ring(y1, a0);
            let (u0, u1) = (i as f64 / sides as f64 * 4.0, (i + 1) as f64 / sides as f64 * 4.0);
            let (w0, w1) = (y0 / 16.0, y1 / 16.0);
            quad([(p00, n00, [u0, w0]), (p01, n01, [u0, w1]), (p11, n11, [u1, w1]), (p10, n10, [u1, w0])]);
        }
    }
    let bark = (rings * sides * 6) as u32;
    let (cy, ry, rh) = ((t.crown_from + sk.height) * 0.5, (sk.height - t.crown_from) * 0.5, sk.crown_r);
    let cax = trunk_axis(t, cy);
    let (lat, lon) = (rings.max(4), sides.max(6));
    let pt = |i: usize, j: usize| {
        let (th, ph) = (std::f64::consts::PI * i as f64 / lat as f64, std::f64::consts::TAU * j as f64 / lon as f64);
        let n = [th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()];
        (
            [cax[0] + rh * n[0], cy + ry * n[1], cax[2] + rh * n[2]],
            n,
            [j as f64 / lon as f64 * 6.0, i as f64 / lat as f64 * 4.0],
        )
    };
    for i in 0..lat {
        for j in 0..lon {
            quad([pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j)]);
        }
    }
    let all = bark + (lat * lon * 6) as u32;
    Stamp {
        positions: pos,
        normals: nor,
        uvs: uv,
        subs: vec![
            ([0, bark], TexKey::new(GRAHT_ARCHIVE, 0, 0)),
            ([bark, all - bark], TexKey::new(GRAHT_ARCHIVE, 1 + v as u16, 0)),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oak_near_is_drawn_finer_than_one_far_and_both_wear_their_pictures() {
        let near = oak_proxy(0, 0);
        let far = oak_proxy(0, 2);
        assert!(near.positions.len() > far.positions.len());
        assert!(near.positions.len().is_multiple_of(9) && near.subs.iter().all(|s| s.0[1] > 0));
        let trees = [10.0f32, 0.0, 10.0, 0.0, 1.0, 1.0, 3000.0, 0.0, 3000.0, 0.0, 1.0, 2.0];
        let held = [HeldSets { props: &[], graht: &trees, t: [0.0; 3] }];
        let mut d = LandDraw::default();
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        let m = d.meshes().next().expect("the near oak");
        assert!(m.check().is_ok());
        assert!(m.draws.iter().all(|dr| dr.texture.archive == GRAHT_ARCHIVE), "the far one is past the reach");
        assert!(!d.look(&held, [0.0, 2.0, 0.0]), "nothing changed, nothing rebuilt");
        assert_eq!(d.textures().len(), 1 + GRAHT_VARIANTS);
        assert!(d.textures().is_empty());
    }
}
