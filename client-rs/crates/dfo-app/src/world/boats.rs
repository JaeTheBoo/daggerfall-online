//! Come Sail Away's boats in the world frame (src/scenes/comeSailAway/comeSailAwayPool.js, as the sea hosts drive it): the
//! scene's boats spawned into dfo-hosts' [`BoatPool`] (sea::spawn), stepped each frame, and what the pool answers put on
//! the renderer: its meshes by key (created, re-baked, destroyed), each frame's draws as views at their matrices and
//! their share standing, its billboards as moving flats, its lit lanterns as point lights. ARENA2's models and pictures
//! go up as the pool first asks for them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use dfo_hosts::sea::flags::FlagBoat;
use dfo_hosts::sea::pool::{BoatId, BoatKind, BoatModels, BoatPool, Cull, MeshJob, MeshRef};
use dfo_hosts::sea::spawn::{boat_asset_needs, default_dir, set_boat_variant, spawn_into, ModPrefabs, SpawnCtx};
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::renderer::MAX_POINT_LIGHTS;
use dfo_render::{BillboardBatch, Camera, Gpu, Lighting, MeshData, PointLight, Renderer, TexKey};
use dfo_rulesh::sail_deck::DeckBook;
use dfo_scene::build::Arena2Kit;
use dfo_scene::naval::deck_fittings::Fitting;
use dfo_scene::prefab::cull::bounds_of;
use dfo_scene::sail_away::models::{decode_mesh_geometry, MeshGeometry};

use crate::hosts::exterior2::deck_fittings::{fit_boats, probe_hull, FitSlot};

/// A boat standing in the world: her hull (0 the first of the mod's), her variant, where her root stands (scene
/// metres) and her turn about Y (radians).
#[derive(Clone, Debug, PartialEq)]
pub struct SeaBoat {
    pub hull: i64,
    pub variant: usize,
    pub at: [f64; 3],
    pub yaw: f64,
}

/// The mod's meshes, decoded once (`meshes.json` + `meshes.bin`).
struct Bundle(HashMap<String, MeshGeometry>);

impl BoatModels for Bundle {
    fn geometry(&self, mesh: &str) -> Option<&MeshGeometry> {
        self.0.get(mesh)
    }
}

fn load_bundle(dir: &Path) -> Result<(ModPrefabs, Bundle), String> {
    let prefabs = ModPrefabs::load(dir)?;
    let read = |n: &str| std::fs::read(dir.join(n)).map_err(|e| format!("{n}: {e}"));
    let index: serde_json::Value = serde_json::from_slice(&read("meshes.json")?).map_err(|e| e.to_string())?;
    let bin = read("meshes.bin")?;
    let meshes = index.as_object().into_iter().flatten().map(|(k, e)| (k.clone(), decode_mesh_geometry(e, &bin)));
    Ok((prefabs, Bundle(meshes.collect())))
}

/// The pool and what the renderer holds of it.
pub struct Boats {
    arena2: PathBuf,
    pool: BoatPool,
    mod_data: Option<(ModPrefabs, Bundle)>,
    staged: Vec<SeaBoat>,
    ids: Vec<BoatId>,
    /// Each boat's FlagObject (the flags' reader), as `ids`.
    flag_nodes: Vec<Option<dfo_scene::prefab::node::NodeId>>,
    // naval
    /// Each boat's root, as `ids`: a boat that only moved is posed again, not spawned anew.
    roots: Vec<dfo_scene::prefab::node::NodeId>,
    keys: HashMap<MeshRef, u64>,
    next_key: u64,
    /// A classic model's sphere once it is up (None: ARCH3D has none).
    classic: HashMap<i64, Option<[f32; 4]>>,
    /// How many meshes and flats drew this frame.
    pub drawn: usize,
    /// Each boat's deck fittings, as the boats given to `step` (hosts::exterior2::deck_fittings `fittings_of`).
    pub fittings: Vec<Vec<Fitting>>,
    staged_fittings: Vec<Vec<Fitting>>,
    /// Each staged boat's fitting-out, as `ids`.
    fits: Vec<FitSlot>,
    /// The hulls' decks the fittings stand on, baked once a hull.
    decks: DeckBook,
}

/// Mover keys from here up are the boats' (the renderer's keyed meshes are shared by the hosts).
const KEY_BASE: u64 = 0xB0A7_0000_0000;

impl Boats {
    pub fn new(arena2: PathBuf) -> Boats {
        Boats {
            arena2,
            pool: BoatPool::new(),
            mod_data: None,
            staged: Vec::new(),
            ids: Vec::new(),
            flag_nodes: Vec::new(),
            roots: Vec::new(),
            keys: HashMap::new(),
            next_key: KEY_BASE,
            classic: HashMap::new(),
            drawn: 0,
            fittings: Vec::new(),
            staged_fittings: Vec::new(),
            fits: Vec::new(),
            decks: DeckBook::new(),
        }
    }

    /// src/scenes/deckPlanDoor.js openDeck's runtimes: her hull's deck (comeSailAwayPool.js `deckOf`, baked off a probe
    /// boat the first time) and each fitting's box on it, `[width, depth]` metres (the door's `footprint`), by model.
    // The JS bakes the deck of a hull only once a boat of hers has stood; here it is baked on the plan's ask, as the
    // mod's prefab and the fittings' models are on hand without a boat standing.
    pub fn deck_plan(
        &mut self,
        hull: i64,
    ) -> Result<(dfo_rulesd::systems::naval::deck::NavalDeck, HashMap<u32, [f64; 2]>), String> {
        if self.mod_data.is_none() {
            self.mod_data = Some(load_bundle(&default_dir())?);
        }
        let (prefabs, bundle) = self.mod_data.as_ref().expect("loaded above");
        let mut kit = Arena2Kit::new(&self.arena2)?;
        let fitted = dfo_scene::naval::deck_fittings::DECK_FITTINGS.iter().map(|f| i64::from(f.0));
        let mut models: HashMap<i64, Option<dfo_scene::mesh::ModelMesh>> = HashMap::new();
        for m in boat_asset_needs(prefabs, hull).1.into_iter().chain(fitted) {
            models.entry(m).or_insert_with(|| u32::try_from(m).ok().and_then(|id| kit.model(id)));
        }
        let box_of = |m: i64| {
            let p = &models.get(&m)?.as_ref()?.positions;
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            for v in p.chunks_exact(3) {
                for k in 0..3 {
                    lo[k] = lo[k].min(f64::from(v[k]));
                    hi[k] = hi[k].max(f64::from(v[k]));
                }
            }
            (!p.is_empty()).then_some((lo, hi))
        };
        let foot = dfo_scene::naval::deck_fittings::DECK_FITTINGS
            .iter()
            .filter_map(|f| box_of(i64::from(f.0)).map(|(lo, hi)| (f.0, [hi[0] - lo[0], hi[2] - lo[2]])))
            .collect();
        let kit = std::cell::RefCell::new(kit);
        let size = |a: i64, r: i64| kit.borrow_mut().billboard_size(a as u16, r as u16);
        let ctx = SpawnCtx {
            prefabs,
            player: ([0.0; 3], [0.0, 0.0, 0.0, 1.0]),
            billboard_size: &size,
            model_bounds: &box_of,
        };
        let classic = |m: i64| {
            let mm = models.get(&m)?.as_ref()?;
            Some((mm.positions.iter().map(|&v| f64::from(v)).collect(), mm.indices.clone()))
        };
        let deck = self.decks.deck_of(hull, true, || probe_hull(hull, &ctx, bundle, &classic));
        Ok((deck.cloned().ok_or("no deck")?, foot))
    }

    /// src/scenes/shipFlagHost.js's boats: each standing boat's deed uid and where her FlagObject flies (its place,
    /// its forward), whether she stands and her fade. The flag itself is the caller's (the Fleet's ledger).
    pub fn flag_boats(&self) -> Vec<(Option<String>, FlagBoat)> {
        let t = &self.pool.tree;
        (self.ids.iter().zip(&self.flag_nodes).enumerate())
            .filter_map(|(i, (id, node))| {
                let b = self.pool.boat(*id)?;
                let phase = b.uid.as_deref().and_then(|u| u.parse().ok()).unwrap_or(i as f64);
                let boat = FlagBoat {
                    hull: usize::try_from(b.hull).unwrap_or(0),
                    top: node.map(|n| t.position(n)),
                    forward: node.map_or([0.0, 0.0, 1.0], |n| t.forward(n)),
                    active: t.active_in_hierarchy(b.root),
                    fade: b.fade,
                    phase,
                    flag: None,
                };
                Some((b.uid.clone(), boat))
            })
            .collect()
    }

    fn key(&mut self, r: &MeshRef) -> u64 {
        let next = &mut self.next_key;
        *self.keys.entry(r.clone()).or_insert_with(|| {
            *next += 1;
            *next
        })
    }

    /// The scene's boats spawned anew when they changed (every boat let go first, her meshes with her).
    /// Answers the pictures the classic models wear.
    fn stage(&mut self, gpu: &Gpu, renderer: &mut Renderer, boats: &[SeaBoat]) -> Result<Vec<(TexKey, bool)>, String> {
        let mut wanted = Vec::new();
        // shortcut: new fittings respawn every boat (her rig reset), not her tree alone; refit in place if refits come mid-voyage
        if boats == self.staged.as_slice() && self.fittings == self.staged_fittings {
            return Ok(wanted);
        }
        // naval: the same hulls in the same order (the naval host's ships under way) are only posed where they sail
        let same = |a: &SeaBoat, b: &SeaBoat| (a.hull, a.variant) == (b.hull, b.variant);
        if !boats.is_empty()
            && boats.len() == self.roots.len()
            && boats.iter().zip(&self.staged).all(|(a, b)| same(a, b))
        {
            for (b, &root) in boats.iter().zip(&self.roots) {
                self.pool.tree.set_position(root, b.at);
                self.pool.tree.set_rotation(root, [0.0, (b.yaw / 2.0).sin(), 0.0, (b.yaw / 2.0).cos()]);
            }
            self.staged = boats.to_vec();
            return Ok(wanted);
        }
        self.pool.destroy_all();
        self.ids.clear();
        self.flag_nodes.clear();
        self.fits.clear();
        self.roots.clear();
        self.staged = boats.to_vec();
        self.staged_fittings = self.fittings.clone();
        for job in self.pool.take_jobs() {
            if let MeshJob::Destroy(r) = job {
                renderer.drop_mesh(self.key(&r));
            }
        }
        if boats.is_empty() {
            return Ok(wanted);
        }
        if self.mod_data.is_none() {
            self.mod_data = Some(load_bundle(&default_dir())?);
        }
        let (prefabs, bundle) = self.mod_data.as_ref().expect("loaded above");
        let mut kit = Arena2Kit::new(&self.arena2)?;
        let mut models: HashMap<i64, Option<dfo_scene::mesh::ModelMesh>> = HashMap::new();
        // her helpers' classic models, and her deck fittings' (deckFittingsHost.js `load`)
        let fitted = self.fittings.iter().take(boats.len()).flatten().map(|f| i64::from(f.m));
        for m in boats.iter().flat_map(|b| boat_asset_needs(prefabs, b.hull).1).chain(fitted) {
            models.entry(m).or_insert_with(|| u32::try_from(m).ok().and_then(|id| kit.model(id)));
        }
        let kit = std::cell::RefCell::new(kit);
        let size = |a: i64, r: i64| kit.borrow_mut().billboard_size(a as u16, r as u16);
        let bounds = |m: i64| {
            let p = &models.get(&m)?.as_ref()?.positions;
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            for v in p.chunks_exact(3) {
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k] as f64);
                    hi[k] = hi[k].max(v[k] as f64);
                }
            }
            (!p.is_empty()).then_some((lo, hi))
        };
        for b in boats {
            let ctx = SpawnCtx {
                prefabs,
                player: (b.at, [0.0, (b.yaw / 2.0).sin(), 0.0, (b.yaw / 2.0).cos()]),
                billboard_size: &size,
                model_bounds: &bounds,
            };
            let (id, mut boat) = spawn_into(&mut self.pool, BoatKind::Sea, b.hull, 0, None, &ctx)?;
            if b.variant != 0 {
                set_boat_variant(&mut self.pool.tree, &mut boat, b.variant, &ctx)?;
            }
            let root = boat.game_object.expect("spawned");
            self.pool.tree.set_position(root, b.at);
            self.pool.tree.set_rotation(root, ctx.player.1);
            self.ids.push(id);
            self.flag_nodes.push(boat.flag_object);
            self.fits.push(FitSlot { frame: boat.mesh_object, hull: b.hull, ..FitSlot::default() });
            self.roots.push(root);
        }
        // her fittings stood on her hull's deck, baked off a probe the first time a hull carries any
        let classic = |m: i64| {
            let mm = models.get(&m)?.as_ref()?;
            Some((mm.positions.iter().map(|&v| f64::from(v)).collect(), mm.indices.clone()))
        };
        let ctx = SpawnCtx {
            prefabs,
            player: ([0.0; 3], [0.0, 0.0, 0.0, 1.0]),
            billboard_size: &size,
            model_bounds: &bounds,
        };
        let probe = |hull: i64| probe_hull(hull, &ctx, bundle, &classic);
        let fit_bounds = |m: u32| bounds(i64::from(m));
        fit_boats(&mut self.pool.tree, &mut self.fits, &self.fittings, &mut self.decks, &probe, &fit_bounds);
        // the classic models her helpers stand go up as keyed meshes now, their spheres kept for the cull
        for (id, m) in models {
            let key = self.key(&MeshRef::Classic(id));
            let b = m.map(|m| {
                let draws = (m.draws.iter())
                    .map(|d| dfo_render::MeshDraw {
                        first_index: d.start_index,
                        index_count: d.index_count,
                        texture: TexKey::new(d.archive as u16, d.record as u16, 0),
                    })
                    .collect();
                let b = bounds_of(&m.positions);
                let (positions, normals, uvs, indices) = (m.positions, m.normals, m.uvs, m.indices);
                let md = MeshData { positions, normals, uvs, indices, draws, model: dfo_render::IDENTITY };
                (md, b)
            });
            if let Some((md, _)) = &b {
                wanted.extend(md.draws.iter().map(|d| (d.texture, false)));
                renderer.put_mesh(gpu, key, md)?;
            }
            self.classic.insert(id, b.map(|(_, b)| b));
        }
        Ok(wanted)
    }

    /// One frame: the boats staged, the pool stepped with `dt` seconds, its jobs and draws put on the renderer, its
    /// lanterns joined to `lighting`'s points.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        boats: &[SeaBoat],
        extra: &[MeshView],
        cam: &Camera,
        height: u32,
        dt: f64,
        night: bool,
        lighting: &mut Lighting,
    ) -> Result<usize, String> {
        let wanted = self.stage(gpu, renderer, boats)?;
        if self.ids.is_empty() {
            if self.drawn > 0 || !extra.is_empty() {
                renderer.set_views(gpu, extra);
                renderer.set_mover_flats(gpu, &[]);
                self.drawn = 0;
            }
            return Ok(0);
        }
        let eye = cam.eye.map(|v| v as f64);
        // held out of self while the pool reads it and the keys are handed out
        let md = self.mod_data.take().expect("staged");
        let out = self.step_staged(gpu, renderer, &md.1, extra, cam, height, dt, night, lighting, wanted, eye);
        self.mod_data = Some(md);
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn step_staged(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        bundle: &Bundle,
        extra: &[MeshView],
        cam: &Camera,
        height: u32,
        dt: f64,
        night: bool,
        lighting: &mut Lighting,
        mut wanted: Vec<(TexKey, bool)>,
        eye: [f64; 3],
    ) -> Result<usize, String> {
        self.pool.frame(dt, night, Some(eye), bundle);
        let cull = Cull::new(&cam.proj(), &cam.view(), height as f64, eye);
        let classic = &self.classic;
        let draws = self.pool.draw(Some(&cull), &|id| classic.get(&id).copied().flatten(), bundle);
        // the pool builds a bundle model the first time it draws it: its jobs go up before the views name them
        for job in self.pool.take_jobs() {
            match job {
                MeshJob::Create(r, md) => {
                    wanted.extend(md.draws.iter().map(|d| (d.texture, false)));
                    let k = self.key(&r);
                    renderer.put_mesh(gpu, k, &md)?;
                }
                MeshJob::Update(r, p, n) => {
                    let k = self.key(&r);
                    renderer.move_vertices(gpu, k, &p, &n)?;
                }
                MeshJob::Destroy(r) => {
                    let k = self.key(&r);
                    renderer.drop_mesh(k);
                }
            }
        }
        let mut views = extra.to_vec();
        for d in draws.iter().filter(|d| d.shadow_only.is_none()) {
            let k = self.key(&d.mesh);
            // shortcut: the stern glass's night twin (boats::night_key) is not swapped; it wears its day picture.
            views.push(MeshView { mesh: ViewOf::Keyed(k), model: Some(d.matrix), ranges: None, keep: d.fade as f32 });
        }
        renderer.set_views(gpu, &views);
        // the flats a batch a picture and a size, standing on their bases
        let mut batches: Vec<BillboardBatch> = Vec::new();
        for f in self.pool.flats() {
            let texture = TexKey::new(f.archive as u16, f.record as u16, 0);
            let size = f.size.map(|v| v as f32);
            let base = f.origin.map(|v| v as f32);
            match batches.iter_mut().find(|b| b.texture == texture && b.size == size) {
                Some(b) => b.bases.push(base),
                None => batches.push(BillboardBatch { texture, size, bases: vec![base] }),
            }
            wanted.push((texture, true));
        }
        renderer.set_mover_flats(gpu, &batches);
        self.upload(gpu, renderer, wanted);
        // the nearest lit lanterns join the frame's lights, after the place's and the hosts' own
        let room = MAX_POINT_LIGHTS.saturating_sub(lighting.points.len());
        for l in self.pool.lights(Some(eye)).into_iter().take(room) {
            let color = l.color.map(|c| c as f32);
            lighting.points.push(PointLight { pos: l.position.map(|v| v as f32), range: l.range as f32, color });
        }
        self.drawn = views.len() - extra.len() + batches.iter().map(|b| b.bases.len()).sum::<usize>();
        Ok(self.drawn)
    }

    /// The pictures not up yet, decoded from ARENA2 (a flat's cut out, a mesh's whole).
    fn upload(&mut self, gpu: &Gpu, renderer: &mut Renderer, wanted: Vec<(TexKey, bool)>) {
        let missing: Vec<(TexKey, bool)> = wanted.into_iter().filter(|(k, _)| !renderer.has_texture(*k)).collect();
        if missing.is_empty() {
            return;
        }
        let Ok(mut kit) = Arena2Kit::new(&self.arena2) else { return };
        for (key, cut) in missing {
            if renderer.has_texture(key) {
                continue;
            }
            if let Some(t) = kit.texture(key, cut) {
                renderer.add_texture(gpu, key, t.width, t.height, &t.rgba, None);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_staged_boat_puts_her_meshes_and_draws_them() {
        let (Ok(gpu), Some(arena2)) = (Gpu::headless(), std::env::var_os("ARENA2_PATH")) else { return };
        if !default_dir().join("prefabs.json").exists() {
            return;
        }
        let mut r = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut b = Boats::new(arena2.into());
        let mut cam = Camera::new(1.0);
        cam.eye = [0.0, 1.7, -40.0];
        let boat = SeaBoat { hull: 2, variant: 0, at: [0.0; 3], yaw: 0.0 };
        let mut light = Lighting::default();
        b.step(&gpu, &mut r, std::slice::from_ref(&boat), &[], &cam, 64, 0.0, false, &mut light).unwrap();
        let n = b.step(&gpu, &mut r, &[boat], &[], &cam, 64, 0.016, false, &mut light).unwrap();
        assert!(n > 0, "her parts draw");
        assert!(b.keys.values().any(|&k| r.has_mesh(k)), "her meshes are up");
        assert_eq!(b.step(&gpu, &mut r, &[], &[], &cam, 64, 0.016, false, &mut light).unwrap(), 0, "let go");
        assert_eq!(b.drawn, 0);
    }

    #[test]
    fn the_sample_fittings_stand_on_her_deck() {
        let (Ok(gpu), Some(arena2)) = (Gpu::headless(), std::env::var_os("ARENA2_PATH")) else { return };
        if !default_dir().join("prefabs.json").exists() {
            return;
        }
        let mut r = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut b = Boats::new(arena2.into());
        let mut cam = Camera::new(1.0);
        cam.eye = [0.0, 1.7, -40.0];
        let boat = SeaBoat { hull: 2, variant: 0, at: [0.0; 3], yaw: 0.0 };
        b.fittings = crate::hosts::exterior2::deck_fittings::fittings_of(1, true);
        let mut light = Lighting::default();
        b.step(&gpu, &mut r, &[boat], &[], &cam, 64, 0.0, false, &mut light).unwrap();
        let frame = b.fits[0].frame.expect("her mesh node");
        let node = b.pool.tree.find(frame, "DeckFittings").expect("her fittings' node");
        assert_eq!(b.pool.tree.node(node).children.len(), 3, "every sample fitting stands on her deck");
        assert!(b.fits[0].state.fitted.as_deref().is_some_and(|k| !k.is_empty()), "fitted");
        for &f in &b.pool.tree.node(node).children {
            assert!(b.pool.tree.node(f).local_position[1].is_finite());
        }
        assert!(r.has_mesh(b.keys[&MeshRef::Classic(41811)]), "the chest's model is up");
    }

    #[test]
    fn her_sails_bake_after_the_holders_interval() {
        let (Ok(gpu), Some(arena2)) = (Gpu::headless(), std::env::var_os("ARENA2_PATH")) else { return };
        if !default_dir().join("prefabs.json").exists() {
            return;
        }
        let mut r = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut b = Boats::new(arena2.into());
        let mut cam = Camera::new(1.0);
        cam.eye = [0.0, 1.7, -40.0];
        let boat = SeaBoat { hull: 2, variant: 0, at: [0.0; 3], yaw: 0.0 };
        let mut light = Lighting::default();
        for _ in 0..20 {
            b.step(&gpu, &mut r, std::slice::from_ref(&boat), &[], &cam, 64, 0.05, false, &mut light).unwrap();
        }
        let baked = b.keys.iter().filter(|(m, k)| matches!(m, MeshRef::Bake(_)) && r.has_mesh(**k)).count();
        assert!(baked > 0, "a second on: her sails' bakes are up");
    }
}
