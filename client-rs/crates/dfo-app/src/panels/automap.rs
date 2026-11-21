//! The dungeon's automap sheet (dfo-ui-world's `AutomapSheet`, src/ui/automap/automapSheet.js) fed from the loaded level: one
//! dfo-society `FloorRow` per placed mesh (its own positions, indices and model matrix, as the JS hands the reveal
//! index's meshes), and a `SheetWorld` the app refreshes each frame with the player's feet and heading. A placed
//! model is one mesh, so a row is a model, as DFU reveals: the reveal scan (dfo-society `reveal_tick`,
//! src/systems/automap/automap.js automapRevealTick) runs at its own 5 Hz over the rows' triangles and reveals the rows
//! it hits.

use dfo_rulesq::action_graph::{ActionGraph, Kind, St};
use dfo_society::automap::{Aabb, AutomapModel, Entry};
use dfo_society::automap_floors::FloorRow;
use dfo_society::automap_store::{reveal_tick, AutomapRecord, RevealCtx, SCAN_INTERVAL_S};
use dfo_society::party_ping::{RayCollider, RayHit};
use dfo_ui_world::automapsheet::{SheetRow, SheetWorld};

/// The sheet's rows and its world, as the app hands them to the held dungeon map.
#[derive(Debug, Clone, Default)]
pub struct AutomapFeed {
    pub rows: Vec<SheetRow>,
    pub world: SheetWorld,
    pub reveal: Reveal,
}

type Tri = [[f64; 3]; 3];

/// The reveal scan's own half: the model over the rows' boxes, its record, and each row's world triangles.
#[derive(Debug, Clone, Default)]
pub struct Reveal {
    model: AutomapModel,
    record: AutomapRecord,
    rows: Vec<(String, Aabb, Vec<Tri>)>,
    since: f64,
    /// The rows that are closed action doors: the JS's door buckets (dungeonContext.js isDoorBucket).
    doors: std::collections::HashSet<String>,
    /// The rows whose action models stand moved off their start (dungeonContext.js isMovedBucket).
    moved: std::collections::HashSet<String>,
}

/// The rows' triangles as the reveal's collider: the nearest hit, keyed by its row.
struct Tris<'a>(&'a [(String, Aabb, Vec<Tri>)]);

/// Where a ray from `o` along `d` enters box `b`, within `max` (the slab test).
fn box_hit(b: &Aabb, o: [f64; 3], d: [f64; 3], max: f64) -> bool {
    let (mut t0, mut t1) = (0.0f64, max);
    for i in 0..3 {
        let inv = 1.0 / d[i];
        let (a, c) = ((b.min[i] - o[i]) * inv, (b.max[i] - o[i]) * inv);
        let (a, c) = if a < c { (a, c) } else { (c, a) };
        (t0, t1) = (t0.max(a), t1.min(c));
        if t0 > t1 {
            return false;
        }
    }
    true
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Moller-Trumbore, both faces (the level's collider takes either side).
fn tri_hit(t: &Tri, o: [f64; 3], d: [f64; 3]) -> Option<f64> {
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = sub(o, t[0]);
    let u = dot(s, p) / det;
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    let dist = dot(e2, q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && dist >= 0.0).then_some(dist)
}

impl RayCollider for Tris<'_> {
    fn raycast_hit(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<RayHit> {
        let mut best: Option<(f64, &str)> = None;
        for (key, _, tris) in self.0.iter().filter(|(_, b, _)| box_hit(b, o, d, max)) {
            for t in tris {
                if let Some(dist) = tri_hit(t, o, d).filter(|&x| x <= max && best.is_none_or(|(b, _)| x < b)) {
                    best = Some((dist, key));
                }
            }
        }
        best.map(|(dist, key)| RayHit { dist, key: Some(key.to_string()), normal: None })
    }
    fn raycast(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> f64 {
        self.raycast_hit(o, d, max).map_or(f64::INFINITY, |h| h.dist)
    }
}

impl Reveal {
    /// The action doors' meshes (`Loaded::door_meshes`): a ray that meets one stops and reveals nothing
    /// (automap.js scanRay, `isDoorBucket(hit.key)`; dungeonContext.js isDoorBucket: kind door, not special).
    // CLIENT-DECIDES: the door is a bucket while it stands; no dungeon door opens in the port yet (the action system's
    // _settleDoorBucket), so a door stays a bucket the whole run.
    pub fn set_doors(&mut self, meshes: &[usize]) {
        self.doors = meshes.iter().map(|i| format!("m{i}")).collect();
    }

    /// The meshes of the action models standing off their start: any acting model whose state is not `start`, a
    /// special door among them (dungeonContext.js isMovedBucket: `state != null && state !== 'start' && (kind !==
    /// 'door' || special)`). A ray that meets one reveals nothing, as a door's.
    pub fn set_moved(&mut self, meshes: &[usize]) {
        self.moved = meshes.iter().map(|i| format!("m{i}")).collect();
    }

    /// Read the dungeon's action graph (dfo-rulesq, actionSystem.js): its moved models (isMovedBucket), and its
    /// action doors as buckets only while shut (_settleDoorBucket). `mesh_of` names a graph key's scene mesh.
    // CLIENT-DECIDES: a door off its start is open, so a ray passes it and reveals what lies beyond.
    #[allow(dead_code)] // shortcut: no host owns the dungeon's ActionGraph yet; call this each frame once one does
    pub fn follow_graph(&mut self, g: &ActionGraph, mesh_of: impl Fn(&str) -> Option<usize>) {
        let mut moved = Vec::new();
        let mut doors = Vec::new();
        for o in &g.objects {
            let Some(m) = mesh_of(&o.key) else { continue };
            let off = o.state != St::Start;
            if off && (o.kind != Kind::Door || o.special) {
                moved.push(m);
            }
            if o.kind == Kind::Door && !o.special && !off {
                doors.push(m);
            }
        }
        self.set_moved(&moved);
        self.set_doors(&doors);
    }

    /// One frame of `dt` s at the eye looking along `fwd`: a scan each SCAN_INTERVAL_S, its reveal put on `world`.
    pub fn tick(&mut self, world: &mut SheetWorld, dt: f64, eye: [f64; 3], fwd: [f64; 3]) {
        self.since += dt;
        if self.since < SCAN_INTERVAL_S {
            return;
        }
        self.since = 0.0;
        let mut col = Tris(&self.rows);
        let doors = &self.doors;
        let is_door = |k: &str| doors.contains(k);
        let moved = &self.moved;
        let is_moved = |k: &str| moved.contains(k);
        let mut ctx = RevealCtx {
            collider: &mut col,
            model: &self.model,
            is_door_bucket: (!doors.is_empty()).then_some(&is_door as &dyn Fn(&str) -> bool),
            is_moved_bucket: (!moved.is_empty()).then_some(&is_moved as &dyn Fn(&str) -> bool),
            rays: 0,
        };
        reveal_tick(&mut self.record, eye, fwd, &mut ctx);
        for k in self.record.revealed.iter() {
            if !world.record.revealed.contains(k) {
                world.record.revealed.insert(k.clone());
            }
        }
        for k in self.record.visited_this_run.iter() {
            if !world.record.visited_this_run.contains(k) {
                world.record.visited_this_run.insert(k.clone());
            }
        }
    }
}

/// One row a mesh (a placed model): its key (its place in the level), its geometry and its world box. The record
/// starts empty; the reveal scan fills it.
pub fn feed_of(scene: &dfo_render::scene::SceneData) -> AutomapFeed {
    let mut reveal = Reveal::default();
    let mut entries = Vec::new();
    let rows: Vec<SheetRow> = scene
        .meshes
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.indices.is_empty())
        .map(|(i, m)| {
            let key = format!("m{i}");
            let matrix = m.model.map(f64::from);
            let aabb = world_box(&m.positions, &matrix);
            if let Some((lo, hi)) = aabb {
                let b = Aabb { min: lo, max: hi };
                let at = |v: u32| {
                    let p = &m.positions[v as usize * 3..v as usize * 3 + 3];
                    std::array::from_fn(|r| {
                        matrix[r] * p[0] as f64
                            + matrix[4 + r] * p[1] as f64
                            + matrix[8 + r] * p[2] as f64
                            + matrix[12 + r]
                    })
                };
                let tris = m.indices.chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).collect();
                reveal.rows.push((key.clone(), b, tris));
                entries.push(Entry {
                    key: key.clone(),
                    aabb: b,
                    block_index: -1,
                    block_name: String::new(),
                    element_index: -1,
                    model_index: i as i64,
                    water_level: None,
                });
            }
            SheetRow {
                key,
                geom: FloorRow {
                    positions: Some(m.positions.iter().map(|&v| v as f64).collect()),
                    indices: Some(m.indices.clone()),
                    normals: None,
                    matrix: Some(matrix),
                },
                aabb,
            }
        })
        .collect();
    reveal.model = AutomapModel::new(entries);
    AutomapFeed { rows, world: SheetWorld::default(), reveal }
}

/// The world box of `positions` placed by column-major `m`.
fn world_box(positions: &[f32], m: &[f64; 16]) -> Option<([f64; 3], [f64; 3])> {
    let mut b: Option<([f64; 3], [f64; 3])> = None;
    for p in positions.chunks_exact(3) {
        let w: [f64; 3] =
            std::array::from_fn(|r| m[r] * p[0] as f64 + m[4 + r] * p[1] as f64 + m[8 + r] * p[2] as f64 + m[12 + r]);
        let (lo, hi) = b.get_or_insert((w, w));
        for r in 0..3 {
            lo[r] = lo[r].min(w[r]);
            hi[r] = hi[r].max(w[r]);
        }
    }
    b
}

/// `EYE_HEIGHT` (src/player/motor.js): the eye stands this far over the feet.
const EYE_HEIGHT: f64 = 1.7;

/// The player's feet (the eye less its height) and heading, for this frame's sheet.
pub fn player_of(pose: &dfo_intent::Pose) -> ([f64; 3], f64) {
    let [x, y, z] = pose.eye.map(f64::from);
    ([x, y - EYE_HEIGHT, z], pose.yaw as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoBuckets;
    impl dfo_rulesq::action_graph::Buckets for NoBuckets {
        fn add_mesh(&mut self, _: &str, _: &dfo_rulesq::action_graph::Mesh, _: &dfo_motor::movers::Mat4) {}
        fn remove_bucket(&mut self, _: &str) {}
        fn restand(&mut self, _: &str, _: &dfo_rulesq::action_graph::Mesh, _: Option<&dfo_motor::movers::Mat4>) {}
    }

    #[test]
    fn the_graph_names_moved_models_and_open_doors_pass() {
        let mut g = ActionGraph::new(Default::default());
        let rec = dfo_rulesq::action_graph::ActRecord::default();
        let base = dfo_motor::movers::Mat4::default();
        // shut door, open door, moving lift, resting lift, open special door
        let set = [
            (Kind::Door, St::Start, false),
            (Kind::Door, St::End, false),
            (Kind::Action, St::Forward, false),
            (Kind::Action, St::Start, false),
            (Kind::Door, St::End, true),
        ];
        let mut keys = Vec::new();
        for (p, &(kind, state, special)) in set.iter().enumerate() {
            let k = g.add_action(&mut NoBuckets, "t", p as i64, Default::default(), base, &rec);
            let o = g.get_mut(&k).unwrap();
            (o.kind, o.state, o.special) = (kind, state, special);
            keys.push(k);
        }
        let mut r = Reveal::default();
        r.follow_graph(&g, |k| keys.iter().position(|n| n == k));
        assert!(r.doors.contains("m0") && !r.doors.contains("m1"));
        assert!(r.moved.contains("m2") && r.moved.contains("m4") && !r.moved.contains("m3"));
    }

    #[test]
    fn a_mesh_is_a_revealed_row_with_its_world_box() {
        let mut model = dfo_render::scene::IDENTITY;
        model[12] = 10.0;
        let mesh = dfo_render::scene::MeshData {
            positions: vec![0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 3.0],
            normals: vec![],
            uvs: vec![],
            indices: vec![0, 1, 2],
            draws: vec![],
            model,
        };
        let mut f = feed_of(&dfo_render::scene::SceneData { meshes: vec![mesh.clone(), mesh], billboards: vec![] });
        assert_eq!(f.rows.len(), 2);
        assert_eq!(f.rows[0].aabb, Some(([10.0, 0.0, 0.0], [12.0, 0.0, 3.0])));
        assert!(f.world.record.revealed.is_empty(), "nothing seen yet");
        // standing over the floor: the down scan reveals its row at the scan's next beat, and only then
        let eye = [10.5, 1.7, 0.5];
        f.reveal.tick(&mut f.world, 0.1, eye, [0.0, 0.0, 1.0]);
        assert!(f.world.record.revealed.is_empty());
        f.reveal.tick(&mut f.world, 0.1, eye, [0.0, 0.0, 1.0]);
        assert!(f.world.record.revealed.contains("m0") || f.world.record.revealed.contains("m1"));
        assert_eq!(f.world.record.revealed.len(), 1, "the one row the rays agree on");
    }

    #[test]
    fn a_door_bucket_reveals_nothing() {
        let mesh = dfo_render::scene::MeshData {
            positions: vec![-5.0, 0.0, -5.0, 5.0, 0.0, -5.0, 0.0, 0.0, 5.0],
            normals: vec![],
            uvs: vec![],
            indices: vec![0, 1, 2],
            draws: vec![],
            model: dfo_render::scene::IDENTITY,
        };
        let mut f = feed_of(&dfo_render::scene::SceneData { meshes: vec![mesh], billboards: vec![] });
        f.reveal.set_doors(&[0]);
        let mut g = f.clone();
        g.reveal.set_doors(&[]);
        g.reveal.set_moved(&[0]);
        for _ in 0..3 {
            g.reveal.tick(&mut g.world, 0.2, [0.0, 1.7, 0.0], [0.0, 0.0, 1.0]);
        }
        assert!(g.world.record.revealed.is_empty(), "a moved model's row stays hidden");
        for _ in 0..3 {
            f.reveal.tick(&mut f.world, 0.2, [0.0, 1.7, 0.0], [0.0, 0.0, 1.0]);
        }
        assert!(f.world.record.revealed.is_empty(), "the door's row stays hidden");
    }

    #[test]
    fn a_ray_meets_the_nearer_triangle() {
        let t = |y: f64| [[0.0, y, 0.0], [1.0, y, 0.0], [0.0, y, 1.0]];
        let b = Aabb { min: [0.0, -1.0, 0.0], max: [1.0, 0.0, 1.0] };
        let rows = vec![("a".to_string(), b, vec![t(-1.0)]), ("b".to_string(), b, vec![t(0.0)])];
        let h = Tris(&rows).raycast_hit([0.2, 1.0, 0.2], [0.0, -1.0, 0.0], 3.0).unwrap();
        assert_eq!((h.dist, h.key.as_deref()), (1.0, Some("b")));
        assert!(Tris(&rows).raycast_hit([0.2, 1.0, 0.2], [0.0, -1.0, 0.0], 0.5).is_none());
    }
}
