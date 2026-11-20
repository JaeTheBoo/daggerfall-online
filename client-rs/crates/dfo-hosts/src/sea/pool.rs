//! Come Sail Away's boats, drawn (src/scenes/comeSailAway/comeSailAwayPool.js `createComeSailAwayPool`): what Unity draws
//! of a built boat - every active object's switched-on MeshRenderer, each sail's FixDeformations bake, each billboard as
//! a flat, each lantern's light - culled as the world's meshes are, her still parts merged into one mesh.
//!
//! - **The walk**: each frame a boat's active objects and their world matrices, depth first, the parent's matrix
//!   carried down (`walkBoat`, `activeObjects`).
//! - **Far life**: past `life::NEAR_LIFE_M` of the eye a boat is walked, baked and lit one frame in four; between,
//!   her last walk is held and carried to where her hull stands now (`lifeOf`, `heldShift`).
//! - **The holders**: FixDeformations.LateUpdate - its timer, and on its frame BakeMesh and RecalculateNormals over
//!   the holder's mesh; an every-frame holder (a galleon's rope) bakes every running frame its bones moved
//!   (`lateUpdateHolder`, `rigStill`).
//! - **The flats**: a billboard a node, its centre on its object, sized by its record and its object's world scale; a
//!   lantern whose SetLights blacked its emission drawn with none; a person's flat named for the people lane
//!   (`syncFlats`).
//! - **The draw**: each part's mesh at its matrix, culled by its sphere against the frame's planes and under a pixel
//!   across; off screen, kept for the shadow maps alone; the parts that hung still in her hull's frame for
//!   [`STILL_FRAMES`] merged into one mesh drawn at her hull's matrix (`draw`, `stillBatch`).
//! - **The lights**: the nearest [`CSA_LIGHTS_MAX`] lit lanterns (`lights`).
//!
//! GPU meshes stay the app's: the pool queues [`MeshJob`]s (create, update, destroy) by [`MeshRef`] and answers each
//! frame's draws by the same refs. A classic model's mesh is the app's pipeline's ([`MeshRef::Classic`]).
//!
//! **Departures:** spawning a boat (src/systems/comeSailAway/comeSailAwayBoat.js `spawnBoat`, the mod's SpawnBoat) is the caller's: it builds
//! her tree in [`BoatPool::tree`] and hands her nodes over ([`PoolBoat`]). The JS's frame-cost caches (the kept walk
//! records, plans, part keys) are not kept: each is the same product of the same values made again. A held boat's flat
//! sizes are read again each frame rather than kept from her last life. Not here: the livery paint and the guild's
//! arms on her sails (src/scenes/comeSailAway/shipLiveryPaint.js), her name boards (src/scenes/comeSailAway/shipPlaque.js) and her figurehead's draw (the fit is
//! [`super::figurehead`]), the sea ship's grafted flag and its particles (src/world/unityParticles.js), the deck and surface
//! probes (`deckOf`, `hullSurface`), the hull rig and portrait probes, and the texture uploads (the app uploads each
//! draw's records, the stern glass as a cut-out with its night twin: [`super::boats::night_key`]).

use std::collections::{HashMap, HashSet};

use dfo_render::MeshData;
use dfo_scene::mat::{multiply, Mat4};
use dfo_scene::prefab::bake::{bake_skinned_mesh, fix_deformations_tick, recalculate_normals};
use dfo_scene::prefab::batch::{BatchModel, StaticBatchBuilder, SubMesh};
use dfo_scene::prefab::cull::{bounds_of, sphere_in_planes, sphere_planes, transform_sphere};
use dfo_scene::prefab::node::{invert_affine, mat4_from_quat_pos_scale, multiply64, quat_rotate, IDENTITY};
use dfo_scene::prefab::{NodeId, PrefabTree};
use dfo_scene::sail_away::models::{bundle_slots, renderer_model, renderer_model_key, MeshGeometry, Slot};
use serde_json::Value;

use super::boats::{
    lantern_light_update, Lantern, CSA_LIGHTS_MAX, CULL_DETAIL_PX, FADE_FLATS, RIG_STILL_M, STILL_FRAMES, STILL_MIN,
};
use super::life::{far_tree_step, Life};

/// The people archives (src/world/npcFlatArchives.js NPC_FLAT_ARCHIVES): a flat in one is a person.
pub const NPC_FLAT_ARCHIVES: [i64; 13] = [334, 346, 357, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184];

/// A boat's handle in the pool.
pub type BoatId = u64;

/// Which list a boat is drawn in (mine, a peer's, a sea ship's): the draw's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BoatKind {
    Mine,
    Peer,
    Sea,
}

/// One lantern of a boat (`boat.Lights`): its object, its switch and its light.
#[derive(Clone, Debug, PartialEq)]
pub struct BoatLight {
    pub node: NodeId,
    pub lantern: Lantern,
    pub range: f64,
    pub color: [f64; 3],
    pub intensity: f64,
}

/// A built boat as the pool reads her: her root (`GameObject`), her mesh node (`MeshObject`), her lanterns, and how
/// much of her stands (`fade`, SHIP-FADE: 0 gone, 1 whole).
#[derive(Clone, Debug, PartialEq)]
pub struct PoolBoat {
    pub root: NodeId,
    pub mesh_object: Option<NodeId>,
    pub lights: Vec<BoatLight>,
    pub fade: f64,
    pub hull: i64,
    /// Her deed's uid (her crew's names), none for a sea ship.
    pub uid: Option<String>,
    /// A concealed owner's look, worn by her flats.
    pub conceal: Option<String>,
}

/// A GPU mesh the pool asks for or draws.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MeshRef {
    /// A bundle mesh with its slots' textures (rendererModelKey).
    Model(String),
    /// A sail's baked mesh, by its holder.
    Bake(NodeId),
    /// A boat's batch of still parts.
    Still(BoatId),
    /// A classic model, the app's pipeline's.
    Classic(i64),
}

/// What the app's GPU side does for the pool, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum MeshJob {
    Create(MeshRef, MeshData),
    /// New positions and normals over a created mesh (renderer.updateMeshVertices).
    Update(MeshRef, Vec<f32>, Vec<f32>),
    Destroy(MeshRef),
}

/// One mesh drawn this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct BoatDraw {
    pub boat: BoatId,
    pub mesh: MeshRef,
    pub matrix: Mat4,
    /// Her share standing (the renderer's dissolve under 1).
    pub fade: f64,
    /// The stern glass drawn as its night twin (the lanterns are lit).
    pub night: bool,
    /// Off screen: recorded for the shadow maps alone, if its box `[min, max]` reaches them.
    pub shadow_only: Option<[f32; 6]>,
}

/// One billboard of a boat this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct PoolFlat {
    pub boat: BoatId,
    pub node: NodeId,
    pub archive: i64,
    pub record: i64,
    /// Width and height in the world.
    pub size: [f64; 2],
    /// Its base (the quad's centre stands on its object).
    pub origin: [f64; 3],
    pub emission_off: bool,
    pub conceal: Option<String>,
    /// A person's flat: the people lane's id for her (`csa:<uid or h<hull>>:<walk index>`).
    pub person: Option<String>,
}

/// A lit lantern for the light list.
#[derive(Clone, Debug, PartialEq)]
pub struct PoolLight {
    pub position: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
    pub node: NodeId,
}

/// The frame's cull (the renderer's matrices): the planes, the eye and a metre's pixels a metre off.
#[derive(Clone, Debug, PartialEq)]
pub struct Cull {
    pub planes: [f32; 24],
    pub eye: [f64; 3],
    pub px_per_m: f64,
}

impl Cull {
    /// From the projection, the view and the drawing buffer's height in pixels.
    pub fn new(proj: &Mat4, view: &Mat4, height: f64, eye: [f64; 3]) -> Cull {
        Cull { planes: sphere_planes(&multiply(proj, view)), eye, px_per_m: proj[5] as f64 * height / 2.0 }
    }
}

/// The meshes the extractor's files hold (src/systems/comeSailAway/comeSailAwayModels.js `models.geometry`).
pub trait BoatModels {
    fn geometry(&self, mesh: &str) -> Option<&MeshGeometry>;
}

struct Walk {
    stamp: u64,
    nodes: Vec<NodeId>,
    mats: Vec<Mat4>,
    at: HashMap<NodeId, usize>,
}

#[derive(Default)]
struct Still {
    parts: HashMap<NodeId, (Vec<f64>, u32)>,
    members: Vec<(NodeId, String)>,
    nodes: HashSet<NodeId>,
    mesh: bool,
}

struct Entry {
    id: BoatId,
    kind: BoatKind,
    boat: PoolBoat,
    life: Life,
    walk: Option<Walk>,
    held_at: u64,
    still: Still,
}

struct Bake {
    created: bool,
    positions: Vec<f32>,
    normals: Vec<f32>,
    rig: Option<Vec<f64>>,
}

/// A part this frame: its node, its walk index, its mesh, and (a bundle mesh in her hull's frame) its chain.
struct Part {
    node: NodeId,
    i: usize,
    mesh: MeshRef,
    key: Option<(String, Vec<Slot>, String)>,
    chain: Option<Vec<NodeId>>,
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64()
}
fn mesh_key(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}
/// A slot record (`dfMaterial`, `{ bundle }`, null) as the models' Slot.
fn slot_of(v: &Value) -> Slot {
    match (v.get("archive").and_then(Value::as_i64), v.get("record").and_then(Value::as_i64)) {
        (Some(archive), Some(record)) => Slot::Df { archive, record },
        _ => match v.get("bundle").and_then(Value::as_str) {
            Some(b) => Slot::Bundle(b.to_string()),
            None => Slot::Empty,
        },
    }
}
/// A renderer's slots: its own materials, else the bundle's.
fn slots_of(renderer: &Value) -> Vec<Slot> {
    match renderer.get("materials").and_then(Value::as_array) {
        Some(m) => m.iter().map(slot_of).collect(),
        None => bundle_slots(renderer),
    }
}
fn enabled(r: &Value) -> bool {
    r.get("m_Enabled") != Some(&Value::Bool(false))
}
fn billboard_material(r: &Value) -> bool {
    r["materials"][0]["billboard"].as_bool().unwrap_or(false)
}
/// A geometry's model with a renderer's slots on it, None when nothing draws.
fn model_of(g: &MeshGeometry, slots: &[Slot]) -> Option<BatchModel> {
    let subs = renderer_model(g, slots)?;
    Some(BatchModel {
        positions: g.positions.clone(),
        normals: g.normals.clone(),
        uvs: g.uvs.clone(),
        indices: g.indices.clone(),
        sub_meshes: subs
            .iter()
            .map(|s| SubMesh {
                archive: s.archive,
                record: s.record,
                start_index: s.start_index,
                primitive_count: s.primitive_count,
            })
            .collect(),
    })
}

/// The boats' pool.
#[derive(Default)]
pub struct BoatPool {
    /// Every boat's node tree (the caller builds a boat in it, then [`BoatPool::add`]s her).
    pub tree: PrefabTree,
    entries: Vec<Entry>,
    next_id: BoatId,
    life_seq: u32,
    walk_stamp: u64,
    bakes: HashMap<NodeId, Bake>,
    /// A bundle model's sphere by its key; None: it draws nothing.
    meshes: HashMap<String, Option<[f32; 4]>>,
    jobs: Vec<MeshJob>,
    city_lights: bool,
    life_eye: Option<[f64; 3]>,
    flats: Vec<PoolFlat>,
    still_bounds: HashMap<BoatId, [f32; 4]>,
}

impl BoatPool {
    pub fn new() -> BoatPool {
        BoatPool::default()
    }

    /// A built boat drawn from now on (spawnNow, spawnPeerNow, spawnSeaNow once her tree stands).
    pub fn add(&mut self, kind: BoatKind, boat: PoolBoat) -> BoatId {
        self.next_id += 1;
        let life = Life::new(self.life_seq);
        self.life_seq += 1;
        let id = self.next_id;
        self.entries.push(Entry { id, kind, boat, life, walk: None, held_at: 0, still: Still::default() });
        self.entries.sort_by_key(|e| e.kind);
        id
    }
    pub fn boat(&self, id: BoatId) -> Option<&PoolBoat> {
        self.entries.iter().find(|e| e.id == id).map(|e| &e.boat)
    }
    /// A boat to pose or change; a variant set or a re-dress walks her again (`setVariant`).
    pub fn boat_mut(&mut self, id: BoatId) -> Option<&mut PoolBoat> {
        self.entries.iter_mut().find(|e| e.id == id).map(|e| &mut e.boat)
    }
    pub fn boats(&self) -> impl Iterator<Item = (BoatId, BoatKind, &PoolBoat)> {
        self.entries.iter().map(|e| (e.id, e.kind, &e.boat))
    }
    /// What the GPU side must do, in order, since the last ask.
    pub fn take_jobs(&mut self) -> Vec<MeshJob> {
        std::mem::take(&mut self.jobs)
    }
    /// The eye the last frame read the boats' range from (the peers' boats' law).
    pub fn life_eye(&self) -> Option<[f64; 3]> {
        self.life_eye
    }

    /// Object.Destroy(boat.GameObject): her still batch, bakes and flats go with her.
    pub fn remove(&mut self, id: BoatId) {
        let Some(i) = self.entries.iter().position(|e| e.id == id) else { return };
        let e = self.entries.remove(i);
        if e.still.mesh {
            self.jobs.push(MeshJob::Destroy(MeshRef::Still(id)));
        }
        self.still_bounds.remove(&id);
        for n in self.tree.walk(e.boat.root) {
            if let Some(b) = self.bakes.remove(&n) {
                if b.created {
                    self.jobs.push(MeshJob::Destroy(MeshRef::Bake(n)));
                }
            }
        }
        self.flats.retain(|f| f.boat != id);
    }
    pub fn destroy_all(&mut self) {
        for id in self.entries.iter().map(|e| e.id).collect::<Vec<_>>() {
            self.remove(id);
        }
    }
    /// FloatingOrigin moved the world: every boat of mine follows (`offsetAll`).
    pub fn offset_all(&mut self, offset: [f64; 3]) {
        for e in self.entries.iter_mut().filter(|e| e.kind == BoatKind::Mine) {
            let p = &mut self.tree.node_mut(e.boat.root).local_position;
            *p = [p[0] + offset[0], p[1] + offset[1], p[2] + offset[2]];
            e.walk = None;
        }
    }
    /// SetBoatVariant: other objects active now - walked again.
    pub fn rewalk(&mut self, id: BoatId) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.id == id) {
            e.walk = None;
        }
    }

    /// A boat's active objects and their matrices (`walkBoat`): depth first, the parent's matrix carried down.
    fn walk(tree: &PrefabTree, root: NodeId, stamp: u64) -> Walk {
        let mut w = Walk { stamp, nodes: Vec::new(), mats: Vec::new(), at: HashMap::new() };
        if !tree.node(root).active_self {
            return w;
        }
        let mut stack = vec![(root, tree.local_matrix(root))];
        while let Some((n, m)) = stack.pop() {
            w.at.insert(n, w.nodes.len());
            w.nodes.push(n);
            w.mats.push(m);
            for &c in tree.node(n).children.iter().rev() {
                if tree.node(c).active_self {
                    stack.push((c, multiply(&m, &tree.local_matrix(c))));
                }
            }
        }
        w
    }

    /// A boat's frame of the far-life law (`lifeOf`): the time her walk, bakes and lanterns step by, or None: held.
    fn life_of(tree: &PrefabTree, e: &mut Entry, dt: f64, eye: Option<[f64; 3]>, stamp: u64) -> Option<f64> {
        let root = e.boat.root;
        let kept = e.walk.as_ref().is_some_and(|w| w.stamp > 0);
        let pos = kept.then(|| {
            if tree.node(root).parent.is_some() {
                tree.position(root)
            } else {
                tree.node(root).local_position
            }
        });
        let (shape, on) = (tree.shape_stamp(root) as i64, tree.switch_stamp(root) as i64);
        let lived = far_tree_step(&mut e.life, dt, shape, on, pos, eye);
        if lived.is_none() {
            e.held_at = stamp;
        }
        lived
    }

    /// One frame, after the boats moved (`frame`): each boat's life, her walk, her holders' LateUpdate and her
    /// lanterns, then the flats. `game_dt` Time.deltaTime (zero while paused); `player` the eye her range is read from.
    pub fn frame(&mut self, game_dt: f64, city_lights_on: bool, player: Option<[f64; 3]>, models: &dyn BoatModels) {
        self.city_lights = city_lights_on;
        self.walk_stamp += 1;
        let stamp = self.walk_stamp;
        self.life_eye = player;
        let at = player.unwrap_or([0.0; 3]);
        for k in 0..self.entries.len() {
            let Some(dt) = Self::life_of(&self.tree, &mut self.entries[k], game_dt, player, stamp) else { continue };
            let w = Self::walk(&self.tree, self.entries[k].boat.root, stamp);
            let holders: Vec<NodeId> = w
                .nodes
                .iter()
                .copied()
                .filter(|&n| self.tree.node(n).components.iter().any(|c| c["type"] == "FixDeformations"))
                .collect();
            for h in holders {
                self.late_update_holder(h, dt, models, &w);
            }
            self.entries[k].walk = Some(w);
            let tree = &self.tree;
            for l in &mut self.entries[k].boat.lights {
                l.lantern.active = tree.active_in_hierarchy(l.node);
                l.lantern.position = tree.position(l.node);
                lantern_light_update(&mut l.lantern, dt, city_lights_on, at);
            }
        }
        self.sync_flats();
    }

    /// A node's matrix in its boat's frame: this frame's walk's where it went, else its own.
    fn world_of(&self, w: &Walk, n: NodeId) -> Mat4 {
        match w.at.get(&n) {
            Some(&i) if w.stamp == self.walk_stamp => w.mats[i],
            _ => self.tree.world_matrix(n),
        }
    }

    /// FixDeformations.LateUpdate over one holder (`lateUpdateHolder`).
    fn late_update_holder(&mut self, holder: NodeId, dt: f64, models: &dyn BoatModels, w: &Walk) {
        let Some(ci) = self.tree.node(holder).component_index("FixDeformations") else { return };
        let script = &mut self.tree.node_mut(holder).components[ci];
        let every_frame = script["everyFrame"].as_bool().unwrap_or(false);
        if every_frame {
            // NaN-safe: a NaN dt stands still, as the JS's `!(dt > 0)`.
            if dt.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
                return;
            }
        } else {
            let mut timer = num(&script["timer"]).unwrap_or(0.0) as f32;
            let tick = fix_deformations_tick(&mut timer, num(&script["interval"]), dt);
            script["timer"] = Value::from(timer as f64);
            if !tick {
                return;
            }
        }
        let Some(skinned) = self.tree.node(holder).parent else { return };
        let Some(smr) = self.tree.node(skinned).component("SkinnedMeshRenderer").cloned() else { return };
        let Some(g) = mesh_key(&smr["m_Mesh"]["mesh"]).and_then(|k| models.geometry(&k)) else { return };
        let Some(bind_poses) = g.bind_poses.as_ref() else { return };
        let bones: Vec<Option<Mat4>> = smr["m_Bones"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|b| self.tree.resolve_node_pointer(skinned, b).map(|n| self.world_of(w, n)))
            .collect();
        let sw = self.world_of(w, skinned);
        let (pos, rot) = ([sw[12] as f64, sw[13] as f64, sw[14] as f64], self.tree.rotation(skinned));
        let k = self.bakes.entry(holder).or_insert_with(|| Bake {
            created: false,
            positions: vec![0.0; g.vertex_count * 3],
            normals: vec![0.0; g.vertex_count * 3],
            rig: None,
        });
        if every_frame && rig_still(k, &bones, rot, pos) {
            return;
        }
        bake_skinned_mesh(&g.positions, g.blend_indices.as_deref(), &bones, bind_poses, rot, pos, &mut k.positions);
        recalculate_normals(&k.positions, &g.indices, &g.sub_meshes, &mut k.normals);
        if k.created {
            self.jobs.push(MeshJob::Update(MeshRef::Bake(holder), k.positions.clone(), k.normals.clone()));
            return;
        }
        let Some(mr) = self.tree.node(holder).component("MeshRenderer") else { return };
        let Some(mut model) = model_of(g, &slots_of(mr)) else { return };
        model.positions = k.positions.clone();
        model.normals = k.normals.clone();
        k.created = true;
        self.jobs.push(MeshJob::Create(MeshRef::Bake(holder), model.to_mesh_data(IDENTITY)));
    }

    /// A held boat's move since her held walk (`heldShift`): her hull's matrix now times the inverse of the one her
    /// walk made; None when walked this frame or standing where her walk left her.
    fn held_shift(&self, e: &Entry) -> Option<Mat4> {
        let w = e.walk.as_ref()?;
        if w.stamp == self.walk_stamp || e.held_at != self.walk_stamp {
            return None;
        }
        let node = e.boat.mesh_object.filter(|m| w.at.contains_key(m)).unwrap_or(e.boat.root);
        let was = w.mats[*w.at.get(&node)?];
        let now = self.tree.world_matrix(node);
        if was == now {
            return None;
        }
        let inv = invert_affine(&was)?;
        Some(multiply64(&now.map(|v| v as f64), &inv))
    }

    /// The flats (`syncFlats`): a billboard a node of each boat standing over [`FADE_FLATS`].
    fn sync_flats(&mut self) {
        let mut out = Vec::new();
        for e in &self.entries {
            if e.boat.fade < FADE_FLATS {
                continue;
            }
            let Some(w) = e.walk.as_ref() else { continue };
            let shift = self.held_shift(e);
            for (i, &n) in w.nodes.iter().enumerate() {
                let node = self.tree.node(n);
                let (Some(bb), Some(r)) = (node.component("DaggerfallBillboard"), node.component("MeshRenderer"))
                else {
                    continue;
                };
                if !enabled(r) {
                    continue;
                }
                let size = &bb["Summary"]["Size"];
                let (sw, sh) = (num(&size[0]).unwrap_or(0.0), num(&size[1]).unwrap_or(0.0));
                if !(sw > 0.0 && sh > 0.0) {
                    continue;
                }
                let m = shift.map_or(w.mats[i], |s| multiply(&s, &w.mats[i]));
                let s = self.tree.lossy_scale_of(n, &m);
                let size = [sw * s[0].abs(), sh * s[1].abs()];
                let archive = bb["Summary"]["Archive"].as_i64().unwrap_or(-1);
                let ec = &r["emissionColor"];
                let emission_off = ec.is_array() && (0..3).all(|k| num(&ec[k]) == Some(0.0));
                let person = NPC_FLAT_ARCHIVES.contains(&archive).then(|| {
                    let who = e.boat.uid.clone().filter(|u| !u.is_empty()).unwrap_or(format!("h{}", e.boat.hull));
                    format!("csa:{who}:{i}")
                });
                out.push(PoolFlat {
                    boat: e.id,
                    node: n,
                    archive,
                    record: bb["Summary"]["Record"].as_i64().unwrap_or(0),
                    size,
                    origin: [m[12] as f64, m[13] as f64 - size[1] / 2.0, m[14] as f64],
                    emission_off,
                    conceal: e.boat.conceal.clone(),
                    person,
                });
            }
        }
        self.flats = out;
    }
    /// The boats' billboards this frame (`batches`); a person's flat carries her people-lane id (`people`).
    pub fn flats(&self) -> &[PoolFlat] {
        &self.flats
    }

    /// The lit lanterns for the host's light list: the nearest [`CSA_LIGHTS_MAX`] to `eye` (`lights`).
    pub fn lights(&self, eye: Option<[f64; 3]>) -> Vec<PoolLight> {
        let mut out: Vec<(f64, PoolLight)> = Vec::new();
        for e in self.entries.iter().filter(|e| e.boat.fade >= FADE_FLATS) {
            for l in &e.boat.lights {
                if !l.lantern.enabled || !self.tree.active_in_hierarchy(l.node) {
                    continue;
                }
                let p = self.tree.position(l.node);
                let d = eye.map_or(0.0, |q| dfo_scene::events::hypot3([p[0] - q[0], p[1] - q[1], p[2] - q[2]]));
                let color = l.color.map(|c| c * l.intensity);
                out.push((d, PoolLight { position: p, range: l.range, color, node: l.node }));
            }
        }
        out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        out.into_iter().take(CSA_LIGHTS_MAX).map(|(_, l)| l).collect()
    }

    /// A bundle model built once (`meshFor`): queued for the GPU, its sphere kept; None when nothing draws.
    fn mesh_for(&mut self, key: &str, g: Option<&MeshGeometry>, slots: &[Slot]) -> Option<[f32; 4]> {
        if let Some(b) = self.meshes.get(key) {
            return *b;
        }
        let model = g.and_then(|g| model_of(g, slots));
        let b = model.as_ref().map(|m| bounds_of(&m.positions));
        if let Some(m) = model {
            self.jobs.push(MeshJob::Create(MeshRef::Model(key.to_string()), m.to_mesh_data(IDENTITY)));
        }
        self.meshes.insert(key.to_string(), b);
        b
    }

    /// The boats' meshes this frame, culled (`draw`). `classic_bounds(id)` a classic model's sphere once the app's
    /// pipeline holds it (None: not loaded, not drawn); `cull` none draws everything (`?cull=off`).
    pub fn draw(
        &mut self,
        cull: Option<&Cull>,
        classic_bounds: &dyn Fn(i64) -> Option<[f32; 4]>,
        models: &dyn BoatModels,
    ) -> Vec<BoatDraw> {
        let mut out = Vec::new();
        let night = self.city_lights;
        for k in 0..self.entries.len() {
            let fade = self.entries[k].boat.fade.clamp(0.0, 1.0);
            if fade <= 0.0 {
                continue;
            }
            let id = self.entries[k].id;
            if self.entries[k].walk.is_none() {
                self.entries[k].walk = Some(Self::walk(&self.tree, self.entries[k].boat.root, 0));
            }
            let shift = self.held_shift(&self.entries[k]);
            let e = &self.entries[k];
            let w = e.walk.as_ref().expect("walked above");
            let mesh_object = e.boat.mesh_object;
            let place = |m: &Mat4| shift.map_or(*m, |s| multiply(&s, m));
            let mut parts: Vec<Part> = Vec::new();
            for (i, &n) in w.nodes.iter().enumerate() {
                let node = self.tree.node(n);
                let Some(mr) = node.component("MeshRenderer") else { continue };
                if !enabled(mr) || billboard_material(mr) {
                    continue;
                }
                if let Some(id) = mr.get("classicModel").and_then(Value::as_i64) {
                    parts.push(Part { node: n, i, mesh: MeshRef::Classic(id), key: None, chain: None });
                    continue;
                }
                let mf = node.component("MeshFilter");
                if mf.is_some_and(|f| f["baked"].as_bool().unwrap_or(false)) {
                    if self.bakes.get(&n).is_some_and(|b| b.created) {
                        parts.push(Part { node: n, i, mesh: MeshRef::Bake(n), key: None, chain: None });
                    }
                    continue;
                }
                let Some(mesh) = mf.and_then(|f| mesh_key(&f["m_Mesh"]["mesh"])) else { continue };
                let slots = slots_of(mr);
                let key = renderer_model_key(&mesh, &slots);
                let chain = mesh_object.and_then(|frame| self.still_chain(frame, n));
                parts.push(Part {
                    node: n,
                    i,
                    mesh: MeshRef::Model(key.clone()),
                    key: Some((key, slots, mesh)),
                    chain,
                });
            }
            // each bundle model built once, before it is drawn
            let mut drawn: Vec<(Part, [f32; 4])> = Vec::new();
            for p in parts {
                let b = match (&p.mesh, &p.key) {
                    (MeshRef::Classic(c), _) => classic_bounds(*c),
                    (MeshRef::Model(_), Some((key, slots, mesh))) => self.mesh_for(key, models.geometry(mesh), slots),
                    _ => Some([0.0; 4]),
                };
                if let Some(b) = b {
                    drawn.push((p, b));
                }
            }
            let e = &self.entries[k];
            let w = e.walk.as_ref().expect("walked above");
            let mut list: Vec<(MeshRef, Mat4, [f32; 4])> = Vec::new();
            let mut still: Vec<(Part, [f32; 4])> = Vec::new();
            for (p, b) in drawn {
                if p.chain.is_some() {
                    still.push((p, b));
                } else {
                    list.push((p.mesh.clone(), place(&w.mats[p.i]), b));
                }
            }
            let frame = mesh_object.and_then(|m| {
                if shift.is_some() {
                    Some(self.tree.world_matrix(m))
                } else {
                    w.at.get(&m).map(|&i| w.mats[i])
                }
            });
            let mats: Vec<Mat4> = still.iter().map(|(p, _)| place(&w.mats[p.i])).collect();
            let batched = self.still_batch(k, &still, models);
            let id_bounds = self.still_bounds.get(&id).copied();
            if let (true, Some(f), Some(b)) = (batched, frame, id_bounds) {
                list.push((MeshRef::Still(id), f, b));
            }
            let members = &self.entries[k].still.nodes;
            for ((p, b), m) in still.into_iter().zip(mats) {
                if !batched || frame.is_none() || !members.contains(&p.node) {
                    list.push((p.mesh, m, b));
                }
            }
            for (mesh, matrix, b) in list {
                let mut d = BoatDraw { boat: id, mesh, matrix, fade, night, shadow_only: None };
                if let Some(c) = cull.filter(|_| b[3] > 0.0) {
                    let sp = transform_sphere(&matrix, &b);
                    let s = sp.map(|v| v as f64);
                    let dist = dfo_scene::events::hypot3([s[0] - c.eye[0], s[1] - c.eye[1], s[2] - c.eye[2]]);
                    if c.px_per_m > 0.0 && 2.0 * s[3] * c.px_per_m < CULL_DETAIL_PX * dist {
                        continue;
                    }
                    if !sphere_in_planes(&c.planes, s[0], s[1], s[2], s[3]) {
                        let r = sp[3];
                        d.shadow_only = Some([sp[0] - r, sp[1] - r, sp[2] - r, sp[0] + r, sp[1] + r, sp[2] + r]);
                    }
                }
                out.push(d);
            }
        }
        out
    }

    /// The nodes from `frame`'s child down to `node` (empty: it is `frame`), None when it does not hang under it.
    fn still_chain(&self, frame: NodeId, node: NodeId) -> Option<Vec<NodeId>> {
        let mut chain = Vec::new();
        let mut at = Some(node);
        while let Some(n) = at {
            if n == frame {
                chain.reverse();
                return Some(chain);
            }
            chain.push(n);
            at = self.tree.node(n).parent;
        }
        None
    }
    fn chain_snap(&self, chain: &[NodeId]) -> Vec<f64> {
        let mut out = Vec::with_capacity(chain.len() * 10);
        for &c in chain {
            let n = self.tree.node(c);
            out.extend_from_slice(&n.local_rotation);
            out.extend_from_slice(&n.local_position);
            out.extend_from_slice(&n.local_scale);
        }
        out
    }

    /// Her still parts read and her batch of those still long enough (`stillBatch`): the one made while its members
    /// are the same parts, else made again. False: no batch (fewer than [`STILL_MIN`]).
    fn still_batch(&mut self, k: usize, still: &[(Part, [f32; 4])], models: &dyn BoatModels) -> bool {
        let snaps: Vec<Vec<f64>> =
            still.iter().map(|(p, _)| self.chain_snap(p.chain.as_deref().unwrap_or(&[]))).collect();
        let id = self.entries[k].id;
        let st = &mut self.entries[k].still;
        let mut calm: Vec<&Part> = Vec::new();
        for ((p, _), snap) in still.iter().zip(snaps) {
            match st.parts.get_mut(&p.node) {
                None => {
                    st.parts.insert(p.node, (snap, 0));
                }
                Some(rec) if rec.0 == snap => rec.1 += 1,
                Some(rec) => *rec = (snap, 0),
            }
            if st.parts[&p.node].1 >= STILL_FRAMES {
                calm.push(p);
            }
        }
        let key_of = |p: &Part| p.key.as_ref().map(|k| k.0.clone()).unwrap_or_default();
        let same = st.mesh
            && calm.len() == st.members.len()
            && calm.iter().zip(&st.members).all(|(p, (n, key))| p.node == *n && key_of(p) == *key);
        if same {
            return true;
        }
        if st.mesh {
            self.jobs.push(MeshJob::Destroy(MeshRef::Still(id)));
            st.mesh = false;
        }
        st.members.clear();
        st.nodes.clear();
        if calm.len() < STILL_MIN {
            return false;
        }
        let mut builder = StaticBatchBuilder::new(0.0);
        for p in &calm {
            let Some((key, slots, mesh)) = p.key.as_ref() else { continue };
            let Some(model) = models.geometry(mesh).and_then(|g| model_of(g, slots)) else { continue };
            let mut rel = IDENTITY;
            for &c in p.chain.as_deref().unwrap_or(&[]) {
                let n = self.tree.node(c);
                rel = multiply(&rel, &mat4_from_quat_pos_scale(n.local_rotation, n.local_position, n.local_scale));
            }
            builder.add(&model, &rel, |a, r| format!("{a}_{r}"), None);
            st.members.push((p.node, key.clone()));
            st.nodes.insert(p.node);
        }
        let merged = if st.members.len() >= STILL_MIN { builder.finish() } else { None };
        let Some(merged) = merged else {
            st.members.clear();
            st.nodes.clear();
            return false;
        };
        st.mesh = true;
        self.still_bounds.insert(id, bounds_of(&merged.model.positions));
        self.jobs.push(MeshJob::Create(MeshRef::Still(id), merged.model.to_mesh_data(IDENTITY)));
        true
    }
}

/// AUDIT GN2-RG1 (`rigStill`): does every bone stand against its renderer (its matrix with the renderer's place and
/// turn undone) within [`RIG_STILL_M`] of where it stood at the last bake? Not: this frame's is kept.
fn rig_still(k: &mut Bake, bones: &[Option<Mat4>], q: [f64; 4], p: [f64; 3]) -> bool {
    let n = bones.len() * 12;
    let mut still = k.rig.as_ref().is_some_and(|r| r.len() == n);
    let back = [-q[0], -q[1], -q[2], q[3]];
    let mut now = vec![0f64; n];
    for (b, m) in bones.iter().enumerate() {
        let Some(m) = m else {
            k.rig = None;
            return false;
        };
        let m = m.map(|v| v as f64);
        for c in 0..4 {
            let v = if c < 3 {
                quat_rotate(back, [m[c * 4], m[c * 4 + 1], m[c * 4 + 2]])
            } else {
                quat_rotate(back, [m[12] - p[0], m[13] - p[1], m[14] - p[2]])
            };
            for (j, &vj) in v.iter().enumerate() {
                let o = b * 12 + c * 3 + j;
                now[o] = vj;
                if still && (vj - k.rig.as_ref().map_or(0.0, |r| r[o])).abs() > RIG_STILL_M {
                    still = false;
                }
            }
        }
    }
    if still {
        return true;
    }
    k.rig = Some(now);
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scene::prefab::node::Node;
    use serde_json::json;

    struct Quads(MeshGeometry);
    impl BoatModels for Quads {
        fn geometry(&self, mesh: &str) -> Option<&MeshGeometry> {
            (mesh == "quad").then_some(&self.0)
        }
    }
    fn quads() -> Quads {
        Quads(MeshGeometry {
            vertex_count: 3,
            positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            normals: vec![0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0],
            uvs: vec![0.0; 6],
            indices: vec![0, 1, 2],
            sub_meshes: vec![(0, 1)],
            blend_indices: None,
            bind_poses: None,
        })
    }
    fn part(tree: &mut PrefabTree, parent: NodeId, x: f64) -> NodeId {
        let mut n = Node::new("Plank");
        n.local_position = [x, 0.0, 0.0];
        let n = tree.add(n);
        tree.set_parent(n, Some(parent)).unwrap();
        tree.add_component(n, json!({ "type": "MeshFilter", "m_Mesh": { "mesh": "quad" } }));
        tree.add_component(
            n,
            json!({ "type": "MeshRenderer", "m_Enabled": true, "materials": [{ "archive": 38, "record": 2 }] }),
        );
        n
    }
    fn boat(pool: &mut BoatPool) -> (BoatId, NodeId, NodeId) {
        let root = pool.tree.add(Node::new("Boat"));
        let hull = pool.tree.add(Node::new("MeshObject"));
        pool.tree.set_parent(hull, Some(root)).unwrap();
        part(&mut pool.tree, hull, 0.0);
        let oar = part(&mut pool.tree, hull, 2.0);
        let flat = pool.tree.add(Node::new("Hand"));
        pool.tree.set_parent(flat, Some(hull)).unwrap();
        pool.tree.node_mut(flat).local_scale = [2.0, 1.0, 1.0];
        pool.tree.add_component(
            flat,
            json!({ "type": "DaggerfallBillboard", "Summary": { "Archive": 182, "Record": 1, "Size": [0.5, 1.8] } }),
        );
        pool.tree.add_component(flat, json!({ "type": "MeshRenderer", "m_Enabled": true, "materials": [{ "archive": 182, "record": 1, "billboard": true }], "emissionColor": null }));
        let b =
            PoolBoat { root, mesh_object: Some(hull), lights: vec![], fade: 1.0, hull: 2, uid: None, conceal: None };
        (pool.add(BoatKind::Sea, b), hull, oar)
    }

    #[test]
    fn her_still_parts_merge_after_twenty_still_frames_and_a_moved_one_leaves_the_batch() {
        let models = quads();
        let mut pool = BoatPool::new();
        let (id, _, oar) = boat(&mut pool);
        pool.frame(0.016, false, None, &models);
        let draws = pool.draw(None, &|_| None, &models);
        assert_eq!(draws.len(), 2, "two planks, the flat is no mesh");
        let jobs = pool.take_jobs();
        assert_eq!(jobs.len(), 1, "one model built once for both: {jobs:?}");
        let flat = &pool.flats()[0];
        assert_eq!(flat.size, [1.0, 1.8], "its record's size times its object's scale");
        assert_eq!(flat.origin, [0.0, -0.9, 0.0], "its centre on its object");
        assert_eq!(flat.person.as_deref(), Some("csa:h2:4"), "her walk: root, hull, two planks, the hand");
        for _ in 0..STILL_FRAMES {
            pool.frame(0.016, false, None, &models);
            pool.draw(None, &|_| None, &models);
        }
        let draws = pool.draw(None, &|_| None, &models);
        assert_eq!(draws.iter().map(|d| &d.mesh).collect::<Vec<_>>(), vec![&MeshRef::Still(id)]);
        assert!(
            matches!(pool.take_jobs().as_slice(), [MeshJob::Create(MeshRef::Still(i), m)] if *i == id && m.indices.len() == 6)
        );
        pool.tree.node_mut(oar).local_position[1] = 0.5;
        pool.frame(0.016, false, None, &models);
        let draws = pool.draw(None, &|_| None, &models);
        assert_eq!(draws.len(), 2, "the batch fell under two parts: each alone");
        assert_eq!(pool.take_jobs(), vec![MeshJob::Destroy(MeshRef::Still(id))]);
    }

    #[test]
    fn a_far_boat_is_held_three_frames_in_four_and_her_draw_follows_her_hull() {
        let models = quads();
        let mut pool = BoatPool::new();
        let (_, _, _) = boat(&mut pool);
        let root = pool.boats().next().unwrap().2.root;
        pool.tree.node_mut(root).local_position = [700.0, 0.0, 0.0];
        let eye = Some([0.0; 3]);
        pool.frame(0.016, false, eye, &models);
        let mut held = 0;
        for k in 0..4 {
            pool.tree.node_mut(root).local_position[2] = k as f64 + 1.0;
            pool.frame(0.016, false, eye, &models);
            let d = pool.draw(None, &|_| None, &models);
            assert!(d.iter().all(|d| d.matrix[14] == k as f32 + 1.0), "drawn where she stands now");
            held += pool.entries[0].held_at.eq(&pool.walk_stamp) as u32;
        }
        assert_eq!(held, 3);
    }

    #[test]
    fn a_mesh_off_screen_is_kept_for_the_shadows_and_one_under_a_pixel_is_not_drawn() {
        let models = quads();
        let mut pool = BoatPool::new();
        boat(&mut pool);
        pool.frame(0.016, false, None, &models);
        // a view down -z from the origin; the boat stands at the origin, the eye 1 m off
        let (n, f) = (0.1f32, 100.0f32);
        let proj = [
            1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            -(f + n) / (f - n),
            -1.0,
            0.0,
            0.0,
            -2.0 * f * n / (f - n),
            0.0,
        ];
        let behind = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -50.0, 1.0];
        let c = Cull::new(&proj, &behind, 720.0, [0.0, 0.0, 50.0]);
        let d = pool.draw(Some(&c), &|_| None, &models);
        assert!(d.iter().all(|d| d.shadow_only.is_none()), "in view");
        let away = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 50.0, 1.0];
        let c = Cull::new(&proj, &away, 720.0, [0.0, 0.0, -50.0]);
        let d = pool.draw(Some(&c), &|_| None, &models);
        assert!(!d.is_empty() && d.iter().all(|d| d.shadow_only.is_some()), "behind the eye");
        let c = Cull::new(&proj, &behind, 0.5, [0.0, 0.0, 50.0]);
        assert!(pool.draw(Some(&c), &|_| None, &models).is_empty(), "under a pixel across");
    }
}
