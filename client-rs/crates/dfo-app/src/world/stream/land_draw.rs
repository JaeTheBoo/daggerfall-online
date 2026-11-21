//! The landmarks' and graht-oaks' draw each frame (src/scenes/landPropsHost.js `frame` and src/scenes/grahtHost.js
//! `frame`): dfo-hosts `land::instanced` culls the held sets about the eye and buckets them by look, variant and LOD;
//! the buckets are baked into one mesh, rebuilt only when what is drawn changes. The graht-oaks wear their pictures
//! (dfo-render `graht_oak_art`, src/render/grahtOakArt.js): the bark, and the leaves tinted by variant (GRAHT_TINTS).
//!
//! The reach is the fog's (grahtHost.js fogReach) and the wind leans each tree up its height as BB_VS's low-poly
//! branch does (src/render/renderer.js, WIND3), by its run's sway (GRAHT_DRAW.sway, LAND_KIND_LAW's sway).
//!
//! Departures, named: the renderer has no instanced low-poly pass here, so the instances are baked on the CPU and the
//! lean is moved on the CPU too; no shadow casters are drawn; the graht-oak is a proxy of its skeleton (its trunk on trunkRadius and
//! trunkAxis, its crown one mass), not grahtOakMesh.js's mesh.

use std::collections::HashMap;

use dfo_hosts::land::instanced::{
    fog_reach, graht_frame, land_frame, InstanceFrame, PixelSet, GRAHT_DRAW, GRAHT_LODS, GRAHT_TINTS,
    LPT_INSTANCE_FLOATS,
};
use dfo_render::graht_oak_art::{bark_picture, leaves_picture, Picture};
use dfo_render::{Fog, MeshData, MeshDraw, TexKey};
use dfo_rulesj::graht_oak::{trunk_axis, trunk_radius, GRAHT_DETAIL};
use dfo_scene::jungle::graht::{graht_measures, graht_skeleton, GRAHT_TREE_FLOATS, GRAHT_VARIANTS};
use dfo_scene::lands::mesh::{land_prop_mesh, LandMesh, LAND_LODS};
use dfo_scene::lands::props::{land_measures, LAND_KIND_LAW, LAND_LOOKS, LAND_PROP_FLOATS};

use crate::world::TextureData;

/// The landmarks' colours' archive (landmarks.rs LAND_ARCHIVE): record look * 3 + submesh.
const LAND_ARCHIVE: u16 = 9104;
/// The graht-oaks' pictures' archive: record 0 the bark, 1 + variant its leaves.
const GRAHT_ARCHIVE: u16 = 9107;

/// grahtHost.js fogReach over the frame's fog: where it leaves 1/256 of a tree's light (none: no end).
pub fn reach_of(fog: &Fog) -> f64 {
    match *fog {
        Fog::Off => fog_reach(0, 0.0, 0.0),
        Fog::Linear { end, .. } => fog_reach(1, 0.0, f64::from(end)),
        Fog::Exp { density } => fog_reach(2, f64::from(density), 0.0),
        Fog::Exp2 { density } => fog_reach(3, f64::from(density), 0.0),
    }
}

/// BB_VS's low-poly lean (src/render/renderer.js, WIND3's `uMesh` branch): the xz a vertex moves by under `wind`
/// (uFlatWind: rate x, z, the clock, the gust), its tree's root at `root` and `share` its uSway * uSize.y * aScale *
/// lean * lean (lean its height up the tree, clamped to 0..1).
pub fn sway_offset(wind: [f64; 4], root: [f64; 2], share: f64) -> [f64; 2] {
    let wl = wind[0].hypot(wind[1]);
    let wdir = if wl > 1e-4 { [wind[0] / wl, wind[1] / wl] } else { [1.0, 0.0] };
    let along = root[0] * wdir[0] + root[1] * wdir[1];
    let ph = (root[0] * 0.37 + root[1] * 0.91).rem_euclid(1.0) * std::f64::consts::TAU;
    let gust = (wind[2] * 1.7 - along * 0.35 + ph).sin() * 0.5 + 0.5;
    let push = wl * (0.55 + gust * 0.75) * 0.0015 * share;
    [wdir[0] * push, wdir[1] * push]
}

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
    /// Its run's uSway and uSize.y: the share of the wind's lean, and the height the lean is measured up.
    sway: f64,
    size_y: f64,
}

/// What a frame drew: the landmarks' instances and counts, then the graht-oaks'.
type Drawn = (Vec<f32>, Vec<usize>, Vec<f32>, Vec<usize>);

/// The draw's state: the last frame's buckets, the meshes made, and whether the pictures went up.
#[derive(Default)]
pub struct LandDraw {
    last: Option<Drawn>,
    /// The baked meshes drawn now: what casts no shadow, then the nearest casters (each with its still positions
    /// and each vertex's lean, and whether it casts).
    baked: Vec<Baked>,
    land: HashMap<(usize, u32, usize), Option<LandMesh>>,
    oaks: HashMap<(usize, usize), Stamp>,
    sent: bool,
    /// The fog's reach and the wind (None: still) this frame.
    reach: Option<f64>,
    wind: Option<[f64; 4]>,
    /// The meshes lean now (their positions are not `still`).
    leaning: bool,
}

impl LandDraw {
    /// A new place: nothing drawn; the pictures go up again.
    pub fn new_place(&mut self) {
        self.last = None;
        self.baked.clear();
        self.sent = false;
    }

    /// The frame's fog and wind (uFlatWind's [rate x, rate z, clock, gust]; None where the flora stands still).
    pub fn sky(&mut self, fog: &Fog, wind: Option<[f64; 4]>) {
        self.reach = Some(reach_of(fog));
        self.wind = wind;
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
        // fogReach(null) is Infinity: a frame with no sky handed draws every held one
        let reach = self.reach.unwrap_or(f64::INFINITY);
        let lf = land_frame(&land_sets, eye, None, reach, |_| true);
        let gf = graht_frame(&oak_sets, eye, None, reach, None, None);
        let sig = (lf.instances.clone(), lf.counts.clone(), gf.instances.clone(), gf.counts.clone());
        let moved = if self.last.as_ref() == Some(&sig) {
            false
        } else {
            self.last = Some(sig);
            let had = !self.baked.is_empty();
            self.baked = self.bake(&lf, &gf);
            self.leaning = false;
            had || !self.baked.is_empty()
        };
        self.lean() || moved
    }

    /// The wind's lean on the baked meshes (or the still meshes back once the wind drops). True when they moved.
    fn lean(&mut self) -> bool {
        let leans = self.baked.iter().any(|b| b.leans.iter().any(|l| l[2] > 0.0));
        let Some(wind) = self.wind.filter(|_| leans) else {
            if std::mem::take(&mut self.leaning) {
                for b in &mut self.baked {
                    b.mesh.positions.clone_from(&b.still);
                }
                return true;
            }
            return false;
        };
        for b in &mut self.baked {
            for (i, l) in b.leans.iter().enumerate() {
                let d = sway_offset(wind, [f64::from(l[0]), f64::from(l[1])], f64::from(l[2]));
                b.mesh.positions[i * 3] = b.still[i * 3] + d[0] as f32;
                b.mesh.positions[i * 3 + 2] = b.still[i * 3 + 2] + d[1] as f32;
            }
        }
        self.leaning = true;
        true
    }

    /// The meshes drawn now.
    pub fn meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.baked.iter().map(|b| &b.mesh)
    }

    /// The meshes drawn now with whether each casts into the sun's maps, in [`Self::meshes`]' order: the nearest
    /// casters (grahtHost.js and landPropsHost.js `castIn`, GRAHT_DRAW and LAND_DRAW's castReach and casters, the
    /// landmarks' bodied kinds only) cast, the rest do not.
    pub fn meshes_casting(&self) -> impl Iterator<Item = (&MeshData, bool)> {
        self.baked.iter().map(|b| (&b.mesh, b.casts))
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

    fn bake(&mut self, lf: &InstanceFrame, gf: &InstanceFrame) -> Vec<Baked> {
        let mut parts = [false, true].map(Baked::new);
        let casters: Vec<[f64; 2]> = lf.casters.kept.iter().chain(&gf.casters.kept).map(|c| [c[2], c[4]]).collect();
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
                sway: LAND_KIND_LAW[kind].sway,
                size_y: land_measures(kind, v).map_or(0.0, |ms| ms.top),
            };
            stamp_all(
                &mut parts,
                &casters,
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
            stamp_all(
                &mut parts,
                &casters,
                stamp,
                &gf.instances[start * LPT_INSTANCE_FLOATS..(start + count) * LPT_INSTANCE_FLOATS],
            );
        }
        parts
            .into_iter()
            .filter(|b| !b.mesh.indices.is_empty())
            .map(|mut b| {
                b.still.clone_from(&b.mesh.positions);
                b
            })
            .collect()
    }
}

/// A baked mesh: its still positions, each vertex's root x, z and lean share (sway_offset's), and whether it casts.
struct Baked {
    mesh: MeshData,
    still: Vec<f32>,
    leans: Vec<[f32; 3]>,
    casts: bool,
}

impl Baked {
    fn new(casts: bool) -> Baked {
        let mesh = MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            draws: Vec::new(),
            model: dfo_render::IDENTITY,
        };
        Baked { mesh, still: Vec::new(), leans: Vec::new(), casts }
    }
}

/// Every instance ([x, y, z, yaw, scale] in the scene) of one mesh, turned by its yaw and scaled, into the casting
/// part where it stands at one of `casters` (x, z), else the other. Each vertex's lean is its root's x, z and its
/// share (BB_VS's uSway * uSize.y * aScale * lean²).
// shortcut: a caster casts at its drawn LOD as part of the drawn mesh, not as grahtHost.js's own LOD 0 caster
// meshes; a caster culled from the view casts nothing. Split them once the renderer draws shadow-only meshes.
fn stamp_all(parts: &mut [Baked; 2], casters: &[[f64; 2]], s: &Stamp, rows: &[f32]) {
    for r in rows.chunks_exact(LPT_INSTANCE_FLOATS) {
        let (x0, z0) = (f64::from(r[0]), f64::from(r[2]));
        let casts = casters.iter().any(|c| (c[0] - x0).abs() < 1e-3 && (c[1] - z0).abs() < 1e-3);
        let Baked { mesh: m, leans, .. } = &mut parts[usize::from(casts)];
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
                let tall = (s.size_y * f64::from(k)).max(1e-3);
                let lean = (f64::from(k * y) / tall).clamp(0.0, 1.0);
                leans.push([r[0], r[2], (s.sway * s.size_y * f64::from(k) * lean * lean) as f32]);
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
        sway: GRAHT_DRAW.sway,
        size_y: graht_measures()[v.min(GRAHT_VARIANTS - 1)].height,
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
        for m in d.meshes() {
            assert!(m.check().is_ok());
            assert!(m.draws.iter().all(|dr| dr.texture.archive == GRAHT_ARCHIVE));
        }
        assert!(!d.look(&held, [0.0, 2.0, 0.0]), "nothing changed, nothing rebuilt");
        assert_eq!(d.textures().len(), 1 + GRAHT_VARIANTS);
        assert!(d.textures().is_empty());
    }

    #[test]
    fn the_fog_sets_the_reach_and_the_wind_leans_the_crown_not_the_root() {
        assert_eq!(reach_of(&Fog::Linear { start: 10.0, end: 900.0 }), 900.0);
        assert!((reach_of(&Fog::Exp { density: 0.01 }) - 256f64.ln() / f64::from(0.01f32)).abs() < 1e-6);
        assert!(reach_of(&Fog::Off).is_infinite());
        let trees = [10.0f32, 0.0, 10.0, 0.0, 1.0, 1.0, 3000.0, 0.0, 3000.0, 0.0, 1.0, 2.0];
        let held = [HeldSets { props: &[], graht: &trees, t: [0.0; 3] }];
        let mut d = LandDraw::default();
        d.sky(&Fog::Linear { start: 0.0, end: 5000.0 }, None);
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        let total = |d: &LandDraw| d.meshes().map(|m| m.positions.len()).sum::<usize>();
        let far = total(&d);
        assert_eq!(d.meshes_casting().map(|(_, c)| c).collect::<Vec<_>>(), [false, true], "the far oak casts none");
        d.sky(&Fog::Linear { start: 0.0, end: 500.0 }, None);
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        assert!(total(&d) < far, "the far oak is past the nearer fog");
        let still = d.meshes().next().unwrap().positions.clone();
        d.sky(&Fog::Linear { start: 0.0, end: 500.0 }, Some([3.0, 0.0, 1.0, 1.0]));
        assert!(d.look(&held, [0.0, 2.0, 0.0]), "the wind moves it every frame");
        let blown = &d.meshes().next().unwrap().positions;
        let (mut root, mut top) = (0.0f32, 0.0f32);
        for i in 0..still.len() / 3 {
            let dx = (blown[i * 3] - still[i * 3]).abs();
            if still[i * 3 + 1] < 0.5 {
                root = root.max(dx);
            } else {
                top = top.max(dx);
            }
        }
        assert!(root < 1e-3 && top > 0.0, "root {root} top {top}");
        d.sky(&Fog::Linear { start: 0.0, end: 500.0 }, None);
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        assert_eq!(d.meshes().next().unwrap().positions, still, "the wind dropped, the tree stands");
        assert!(!d.look(&held, [0.0, 2.0, 0.0]));
    }
}
