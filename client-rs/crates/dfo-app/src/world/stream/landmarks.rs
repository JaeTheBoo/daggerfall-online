//! The lands' landmarks and Valenwood's graht-oaks on the streamed ground (src/scenes/landPropsHost.js and
//! src/scenes/grahtHost.js): each built pixel's set is read once from the [`LandSource`] and kept with the pixel.
//! The landmarks' meshes are dfo-scene's `lands::mesh` (landPropMesh.js), placed and coloured by their look; the
//! graht-oaks' sets are kept and framed (dfo-hosts `land::instanced::graht_frame`) but not drawn.
//!
//! Departures, named: a pixel's landmarks are baked into one mesh at one LOD (LAND_DRAW_LOD) when the pixel builds,
//! with no per-frame cull, LOD, sway or shadow casters (dfo-render has no low-poly trees slot); a submesh is drawn in
//! its look's flat colour. The graht-oak mesh (src/world/jungle/grahtOakMesh.js) is not ported, so no oak is drawn.

use std::collections::HashMap;

use dfo_hosts::land::instanced::{graht_frame, InstanceFrame, PixelSet};
use dfo_render::{MeshData, MeshDraw, TexKey};
use dfo_scene::jungle::graht::GRAHT_TREE_FLOATS;
use dfo_scene::lands::mesh::{land_prop_mesh, LandMesh};
use dfo_scene::lands::props::{LAND_LOOKS, LAND_PROP_FLOATS};

use super::{BuiltPixel, PixelHost};
use crate::world::TextureData;

/// The landmarks' colours' texture archive: record look * 3 + submesh.
const LAND_ARCHIVE: u16 = 9104;
/// The one LOD a pixel's landmarks are baked at (LAND_KIND_LAW's middle reach).
pub const LAND_DRAW_LOD: usize = 1;

/// Where a pixel's sets come from: its landmarks (LAND_PROP_FLOATS each: x, y, z, yaw, scale, kind, variant, look,
/// pixel-local) and its graht-oaks (GRAHT_TREE_FLOATS each).
pub trait LandSource {
    fn props(&self, px: i32, py: i32) -> Vec<f32>;
    fn graht(&self, px: i32, py: i32) -> Vec<f32>;
}

/// The seam until the lands' rules land: no pixel has any.
// shortcut: src/world/tamriel/tamrielLands.js's LANDS zones (the owners dfo-scene's `land_sites` reads) and
// src/world/jungle/jungleNature.js's canopy share, trails and land records (graht_sites) are not ported; plug their
// ports in here when dfo-rulesg has them.
pub struct NoLands;

impl LandSource for NoLands {
    fn props(&self, _: i32, _: i32) -> Vec<f32> {
        Vec::new()
    }
    fn graht(&self, _: i32, _: i32) -> Vec<f32> {
        Vec::new()
    }
}

/// A built pixel's landmarks' mesh (None: it has none), its graht-oaks and its translation.
type Held = (Option<MeshData>, Vec<f32>, [f64; 3]);

/// The landmarks and graht-oaks of the built pixels.
pub struct Landmarks {
    pub source: Box<dyn LandSource>,
    /// By pixel key: its landmarks' mesh (None: it has none) and its graht-oaks with its translation.
    pixels: HashMap<u32, Held>,
    /// Each kind's variant's mesh at LAND_DRAW_LOD, made once.
    made: HashMap<(usize, u32), Option<LandMesh>>,
    sent: bool,
    /// Something drawn changed since the last `take_changed`.
    changed: bool,
}

impl Default for Landmarks {
    fn default() -> Landmarks {
        Landmarks {
            source: Box::new(NoLands),
            pixels: HashMap::new(),
            made: HashMap::new(),
            sent: false,
            changed: false,
        }
    }
}

impl PixelHost for Landmarks {
    fn built(&mut self, b: &BuiltPixel) {
        let (x, y) = dfo_travel::world::world_pixel_of_key(b.key as i64);
        let (props, graht) = (self.source.props(x as i32, y as i32), self.source.graht(x as i32, y as i32));
        let mesh = self.bake(&props, b.corner);
        let had = self.pixels.insert(b.key, (mesh, graht, [b.corner[0] as f64, 0.0, b.corner[1] as f64]));
        self.changed |= had.is_some_and(|h| h.0.is_some()) || self.pixels[&b.key].0.is_some();
    }
    fn unbuilt(&mut self, key: u32) {
        self.changed |= self.pixels.remove(&key).is_some_and(|h| h.0.is_some());
    }
}

impl Landmarks {
    /// A new place: nothing of the last one's stands; the colours go up again.
    pub fn new_place(&mut self) {
        self.pixels.clear();
        self.sent = false;
        self.changed = false;
    }

    /// The landmarks' meshes standing now.
    pub fn meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.pixels.values().filter_map(|p| p.0.as_ref())
    }

    /// Whether a mesh came or went since the last call.
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// The looks' colours, once.
    pub fn textures(&mut self) -> Vec<TextureData> {
        if std::mem::replace(&mut self.sent, true) {
            return Vec::new();
        }
        let rgb = |hex: &str| {
            let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0xffffff);
            vec![(n >> 16) as u8, (n >> 8) as u8, n as u8, 255]
        };
        let mut out = Vec::new();
        for (li, (_, look)) in LAND_LOOKS.iter().enumerate() {
            let subs = [look.body, look.crown, look.detail.unwrap_or(look.crown)];
            for (s, hex) in subs.into_iter().enumerate() {
                out.push(TextureData::plain(key_of(li, s), 1, 1, rgb(hex)));
            }
        }
        out
    }

    /// `grahtHost.frame`: the graht-oaks of every built pixel about `eye` within `reach`, bucketed.
    // shortcut: nothing draws the buckets (no graht-oak mesh, no low-poly pass in dfo-render); call this from the
    // stream's step once both are ported.
    #[allow(dead_code)]
    pub fn graht_frame(&self, eye: [f64; 3], reach: f64) -> InstanceFrame {
        let sets: Vec<PixelSet> = self
            .pixels
            .values()
            .filter(|p| p.1.len() >= GRAHT_TREE_FLOATS)
            .map(|p| PixelSet { items: &p.1, lift: None, t: p.2 })
            .collect();
        graht_frame(&sets, eye, None, reach, None, None)
    }

    /// One pixel's landmarks as one mesh in the scene, each placed by its yaw and scale at the pixel's corner.
    fn bake(&mut self, props: &[f32], corner: [f32; 2]) -> Option<MeshData> {
        let mut m = MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            draws: Vec::new(),
            model: dfo_render::IDENTITY,
        };
        for p in props.chunks_exact(LAND_PROP_FLOATS) {
            let (kind, variant, look) = (p[5] as usize, p[6] as u32, p[7] as usize);
            let made = self.made.entry((kind, variant)).or_insert_with(|| land_prop_mesh(kind, variant, LAND_DRAW_LOD));
            let Some(lm) = made.as_ref() else { continue };
            let (c, s, k) = (p[3].cos(), p[3].sin(), p[4]);
            for (sub, &[first, count]) in lm.subs.iter().enumerate() {
                if count == 0 {
                    continue;
                }
                let at = m.indices.len() as u32;
                for v in first as usize..(first + count) as usize {
                    let (x, y, z) = (lm.positions[v * 3], lm.positions[v * 3 + 1], lm.positions[v * 3 + 2]);
                    let (nx, ny, nz) = (lm.normals[v * 3], lm.normals[v * 3 + 1], lm.normals[v * 3 + 2]);
                    m.indices.push(m.positions.len() as u32 / 3);
                    m.positions.extend([
                        corner[0] + p[0] + k * (x * c + z * s),
                        p[1] + k * y,
                        corner[1] + p[2] + k * (z * c - x * s),
                    ]);
                    m.normals.extend([nx * c + nz * s, ny, nz * c - nx * s]);
                    m.uvs.extend([lm.uvs[v * 2], lm.uvs[v * 2 + 1]]);
                }
                m.draws.push(MeshDraw { first_index: at, index_count: count, texture: key_of(look, sub) });
            }
        }
        (!m.indices.is_empty()).then_some(m)
    }
}

fn key_of(look: usize, sub: usize) -> TexKey {
    TexKey::new(LAND_ARCHIVE, (look * 3 + sub) as u16, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::world_pixel_key;

    /// One parasol (look 0) and one grove tree (look 24) on pixel (-60, 300), past the Bay; graht-oaks there too.
    struct One;
    impl LandSource for One {
        fn props(&self, px: i32, py: i32) -> Vec<f32> {
            if (px, py) != (-60, 300) {
                return Vec::new();
            }
            vec![10.0, 5.0, 20.0, 0.0, 1.0, 0.0, 0.0, 0.0, 300.0, 7.0, 400.0, 1.5, 0.9, 5.0, 0.0, 24.0]
        }
        fn graht(&self, px: i32, py: i32) -> Vec<f32> {
            if (px, py) != (-60, 300) {
                return Vec::new();
            }
            vec![50.0, 0.0, 50.0, 0.0, 1.0, 0.0]
        }
    }

    #[test]
    fn a_pixel_past_the_bay_stands_its_landmarks_and_they_leave_with_it() {
        let mut h = Landmarks { source: Box::new(One), ..Landmarks::default() };
        let key = world_pixel_key(-60, 300);
        let corner = [-1000.0, 2000.0];
        h.built(&BuiltPixel { key, corner, pit: None });
        assert!(h.take_changed());
        let m: Vec<_> = h.meshes().collect();
        assert_eq!(m.len(), 1, "one mesh a pixel");
        assert!(m[0].check().is_ok());
        let tex: Vec<TexKey> = m[0].draws.iter().map(|d| d.texture).collect();
        assert!(tex.contains(&key_of(0, 0)) && tex.contains(&key_of(24, 1)), "each look in its colours");
        // the parasol's foot at its place by the corner
        let first = &m[0].positions[..3];
        assert!((first[0] - (-990.0)).abs() < 40.0 && (first[2] - 2020.0).abs() < 40.0, "{first:?}");
        assert_eq!(h.textures().len(), LAND_LOOKS.len() * 3);
        assert!(h.textures().is_empty());
        let f = h.graht_frame([-950.0, 0.0, 2050.0], 1000.0);
        assert_eq!((f.sets, f.total), (1, 1));
        h.unbuilt(key);
        assert!(h.take_changed());
        assert_eq!(h.meshes().count(), 0);
        // the stub seam: no pixel has any
        let mut none = Landmarks::default();
        none.built(&BuiltPixel { key, corner, pit: None });
        assert!(!none.take_changed() && none.meshes().count() == 0);
    }
}
