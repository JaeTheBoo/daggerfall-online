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
