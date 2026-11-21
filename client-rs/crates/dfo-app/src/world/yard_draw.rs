//! The merchant yards' timber and the season's Brass Fissures in the world frame, on the renderer's keyed meshes (the
//! lighthouses' way, sections.rs `towers`): merchantYardsHost.js `meshOf`/`draw` (one mesh a kind, at each yard's
//! matrix) and seasonHost.js `ensureMesh` (a fissure's model draped on the ground about its heart, made again when the
//! ground under it moves). The keepers, horses and wagons on show are flats and models this does not draw yet.

use std::collections::HashMap;

use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::{Gpu, Renderer, TexKey};
use dfo_scene::fissure::{fissure_art, FISSURE_ARCHIVE};
use dfo_scene::fissure_model::{build_fissure_model, FissureId, FissureParts};
use dfo_scene::merchant::art::yard_art;
use dfo_scene::merchant::kit::YARD_ARCHIVE;
use dfo_scene::merchant::models::build_yard_model;

use super::sections::{yard_matrix, yard_mesh};

const YARD_KEY: u64 = 0x1164_7100_0000;
const FISSURE_KEY: u64 = 0x1164_7200_0000;
const YARD_KINDS: [&str; 3] = ["stable", "transport", "carpenter"];

/// A yard drawn: its kind, its middle on the ground and its yaw (degrees).
pub struct YardDraw<'a> {
    pub kind: &'a str,
    pub at: [f64; 3],
    pub yaw: f64,
}

/// A fissure drawn: its key and id, its heart on the ground, its yaw (radians) and the ground's height over the heart
/// at a point of its frame.
pub struct FissureDraw<'a> {
    pub key: &'a str,
    pub id: FissureId,
    pub heart: [f64; 3],
    pub yaw: f64,
}

#[derive(Default)]
pub struct YardDraws {
    yard_art: bool,
    fissure_art: bool,
    kinds: Vec<&'static str>,
    /// Each fissure's mesh key and the heart it was draped for.
    fissures: HashMap<String, (u64, [f64; 3])>,
    next: u64,
    // pkg-winrows-yards2: each wagon kind's mesh key and box (None: no model), and whether the horse art is up
    wagons: Vec<(String, u64, Option<[f64; 6]>)>,
    horses: Option<bool>,
}

impl YardDraws {
    /// This frame's views: each yard's timber and each fissure near (`ground(x, z)` the drawn ground's height).
    pub fn views(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        yards: &[YardDraw],
        fissures: &[FissureDraw],
        ground: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Result<Vec<MeshView>, String> {
        let mut out = Vec::new();
        if !yards.is_empty() && !self.yard_art {
            for (rec, p) in yard_art() {
                renderer.add_texture(
                    gpu,
                    TexKey::new(YARD_ARCHIVE as u16, rec as u16, 0),
                    p.width,
                    p.height,
                    &p.rgba,
                    None,
                );
            }
            self.yard_art = true;
        }
        for y in yards {
            let Some(i) = YARD_KINDS.iter().position(|k| *k == y.kind) else { continue };
            let key = YARD_KEY + i as u64;
            if !self.kinds.contains(&YARD_KINDS[i]) {
                renderer.put_mesh(gpu, key, &yard_mesh(build_yard_model(y.kind).mesh))?;
                self.kinds.push(YARD_KINDS[i]);
            }
            out.push(MeshView {
                mesh: ViewOf::Keyed(key),
                model: Some(yard_matrix(y.at, y.yaw)),
                ranges: None,
                keep: 1.0,
            });
        }
        if !fissures.is_empty() && !self.fissure_art {
            for (rec, a) in fissure_art() {
                let key = TexKey::new(FISSURE_ARCHIVE as u16, rec as u16, 0);
                let (al, em) = (&a.albedo, &a.emission);
                renderer.add_texture(gpu, key, al.width, al.height, &al.rgba, Some(&em.rgba));
            }
            self.fissure_art = true;
        }
        // a fissure let go takes its mesh down
        let live: Vec<&str> = fissures.iter().map(|f| f.key).collect();
        self.fissures.retain(|k, (m, _)| {
            let keep = live.contains(&k.as_str());
            if !keep {
                renderer.drop_mesh(*m);
            }
            keep
        });
        for f in fissures {
            let made = self.fissures.get(f.key).filter(|(_, h)| *h == f.heart).map(|(m, _)| *m);
            let m = match made {
                Some(m) => m,
                None => {
                    let m = self.fissures.get(f.key).map(|(m, _)| *m).unwrap_or_else(|| {
                        self.next += 1;
                        FISSURE_KEY + self.next
                    });
                    let (c, s) = (f.yaw.cos(), f.yaw.sin());
                    // seasonHost.js heightAt: the ground over the heart at a point of the fissure's frame
                    let h = |lx: f64, lz: f64| {
                        let (x, z) = (f.heart[0] + c * lx + s * lz, f.heart[2] - s * lx + c * lz);
                        ground(x, z).map_or(0.0, |y| y - f.heart[1])
                    };
                    renderer.put_mesh(gpu, m, &yard_mesh(build_fissure_model(f.id, &h, FissureParts::default())))?;
                    self.fissures.insert(f.key.to_owned(), (m, f.heart));
                    m
                }
            };
            let model = Some(yard_matrix(f.heart, f.yaw.to_degrees()));
            out.push(MeshView { mesh: ViewOf::Keyed(m), model, ranges: None, keep: 1.0 });
        }
        Ok(out)
    }
}

// pkg-winrows-yards2
const WAGON_KEY: u64 = 0x1164_7300_0000;
const HORSE_KEY: u64 = 0x1164_7400_0000;
/// The standing horse's pictures: their own archive key (horseCartPool.js HORSE_ARCHIVE `hcc`, record `h<view>`).
const HORSE_ARCHIVE: u16 = 38190;
/// horseCartPool.js HORSE_VIEWS.
const HORSE_VIEWS: u32 = 5;

/// What a yard stands beside its timber: its wagons on show and its horses, posed by the yards host.
pub struct YardStock<'a> {
    pub kind: &'a str,
    pub at: [f64; 3],
    pub yaw: f64,
    pub horses: &'a [dfo_hosts::land::yards::YardHorse],
}

/// A meshkit model as the renderer's mesh, one draw a sub-mesh.
fn kit_mesh(m: &dfo_scene::makers::meshkit::Model) -> dfo_render::MeshData {
    let draws = (m.sub_meshes.iter())
        .map(|d| dfo_render::MeshDraw {
            first_index: d.start_index,
            index_count: d.primitive_count * 3,
            texture: TexKey::new(d.tex[0] as u16, d.tex[1] as u16, 0),
        })
        .collect();
    dfo_render::MeshData {
        positions: m.positions.clone(),
        normals: m.normals.clone(),
        uvs: m.uvs.clone(),
        indices: m.indices.clone(),
        draws,
        model: dfo_render::IDENTITY,
    }
}

/// A wagon kind's whole model (wagonModels.js over its bake, wagonIconModel: the wheels in place) and its box.
fn wagon_model(kind: &str) -> Option<(dfo_scene::makers::meshkit::Model, [f64; 6])> {
    use dfo_scene::wagons::model::{bake, wagon_geometry, wagon_icon_model};
    let m = wagon_icon_model(&wagon_geometry(&bake(kind)?).ok()?);
    let mut b = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for p in m.positions.chunks_exact(3) {
        for k in 0..3 {
            b[k] = b[k].min(f64::from(p[k]));
            b[3 + k] = b[3 + k].max(f64::from(p[k]));
        }
    }
    b[0].is_finite().then_some((m, b))
}

/// The standing horse's billboard: a quad on its feet, both faces, uv'd to its picture.
fn horse_quad(view: u32) -> dfo_render::MeshData {
    use dfo_hosts::cart::{HORSE_SPRITE_HEIGHT, HORSE_SPRITE_WIDTH};
    let (w, h) = (
        (HORSE_SPRITE_WIDTH * dfo_scene::GLOBAL_SCALE / 2.0) as f32,
        (HORSE_SPRITE_HEIGHT * dfo_scene::GLOBAL_SCALE) as f32,
    );
    let positions = vec![-w, 0.0, 0.0, w, 0.0, 0.0, w, h, 0.0, -w, h, 0.0];
    let normals = [0.0, 0.0, 1.0].repeat(4);
    let uvs = vec![0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0];
    let indices = vec![0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2];
    let texture = TexKey::new(HORSE_ARCHIVE, view as u16, 0);
    let draws = vec![dfo_render::MeshDraw { first_index: 0, index_count: 12, texture }];
    dfo_render::MeshData { positions, normals, uvs, indices, draws, model: dfo_render::IDENTITY }
}

/// Horse Cart and Cargo's standing horse pictures (horseCartPool.js horseStillFile).
// shortcut: read from the vendored mod beside the crate; ship the art with the app when it is packaged.
fn horse_still(view: u32) -> Option<dfo_ui::image::UiImage> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/horse-cart-and-cargo/Textures");
    crate::panels::decode_png(&dir.join(format!("horse{}.png", view + 1))).ok()
}

impl YardDraws {
    /// merchantYardsHost.js `draw` past the timber: each Wagon Yard's wagons on show (tendWagons' place,
    /// horseCartPool.js drawShowWagon: Mac's wagon of the kind in its own paint, unhitched) and each Stable's horses
    /// (standHorses: the standing horse's view toward the eye, mirrored for the far side).
    pub fn stock(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        yards: &[YardStock],
        eye: [f64; 3],
    ) -> Result<Vec<MeshView>, String> {
        let mut out = Vec::new();
        for y in yards {
            for (i, &(kind, x, z)) in dfo_scene::merchant::models::yard_points(y.kind).wagons.iter().enumerate() {
                let Some(b) = self.wagon_box(gpu, renderer, kind, i)? else { continue };
                let (o, _) = dfo_hosts::land::yards::wagon_on_show(x, z, b.1);
                let at = dfo_hosts::land::yards::yard_to_scene(y.at, y.yaw, o[0], o[1], o[2]);
                let model = Some(yard_matrix(at, y.yaw));
                out.push(MeshView { mesh: ViewOf::Keyed(b.0), model, ranges: None, keep: 1.0 });
            }
            if y.horses.is_empty() || !self.horse_art(gpu, renderer)? {
                continue;
            }
            for h in y.horses {
                let Some((view, flip)) = h.view else { continue };
                // the quad turned to the eye about y, flipped for a mirrored view
                let a = (eye[0] - h.pos[0]).atan2(eye[2] - h.pos[2]);
                let mut m = yard_matrix(h.pos, a.to_degrees());
                if flip {
                    m[0..3].iter_mut().for_each(|v| *v = -*v);
                }
                out.push(MeshView {
                    mesh: ViewOf::Keyed(HORSE_KEY + u64::from(view)),
                    model: Some(m),
                    ranges: None,
                    keep: 1.0,
                });
            }
        }
        Ok(out)
    }

    /// A wagon kind's mesh key and box, its model and art put up the first time it is asked.
    fn wagon_box(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        kind: &str,
        i: usize,
    ) -> Result<Option<(u64, [f64; 6])>, String> {
        if let Some(&(_, k, b)) = self.wagons.iter().find(|w| w.0 == kind) {
            return Ok(b.map(|b| (k, b)));
        }
        if self.wagons.is_empty() {
            use dfo_scene::wagons::art::{wagon_art, WAGON_ARCHIVE};
            for (rec, p) in wagon_art() {
                renderer.add_texture(
                    gpu,
                    TexKey::new(WAGON_ARCHIVE as u16, rec as u16, 0),
                    p.width,
                    p.height,
                    &p.rgba,
                    None,
                );
            }
        }
        let key = WAGON_KEY + i as u64;
        let made = match wagon_model(kind) {
            Some((m, b)) => {
                renderer.put_mesh(gpu, key, &kit_mesh(&m))?;
                Some(b)
            }
            None => None,
        };
        self.wagons.push((kind.to_owned(), key, made));
        Ok(made.map(|b| (key, b)))
    }

    /// The standing horse's five views up, once; false while they are not (the art missing).
    fn horse_art(&mut self, gpu: &Gpu, renderer: &mut Renderer) -> Result<bool, String> {
        if let Some(up) = self.horses {
            return Ok(up);
        }
        let pics: Option<Vec<_>> = (0..HORSE_VIEWS).map(horse_still).collect();
        let up = pics.is_some();
        for (v, p) in pics.into_iter().flatten().enumerate() {
            renderer.add_texture(gpu, TexKey::new(HORSE_ARCHIVE, v as u16, 0), p.width, p.height, &p.rgba, None);
            renderer.put_mesh(gpu, HORSE_KEY + v as u64, &horse_quad(v as u32))?;
        }
        self.horses = Some(up);
        Ok(up)
    }
}

#[cfg(test)]
mod yards2_tests {
    use super::*;

    #[test]
    fn the_wagons_and_horse_art_are_there() {
        for kind in ["cart", "openWagon", "caravan"] {
            let (m, b) = wagon_model(kind).expect(kind);
            let mesh = kit_mesh(&m);
            assert!(!mesh.draws.is_empty() && b[3] > b[0] && b[4] > b[1], "{kind}");
            let n: u32 = mesh.draws.iter().map(|d| d.index_count).sum();
            assert_eq!(n as usize, mesh.indices.len());
        }
        assert!((0..HORSE_VIEWS).all(|v| horse_still(v).is_some()), "the vendored horse pictures");
        assert_eq!(horse_quad(0).indices.len(), 12);
    }
}
// pkg-winrows-yards2 end
