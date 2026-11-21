//! The dungeon's action graph (src/scenes/dungeonContext.js: each block's acting models, special doors and action
//! doors registered on src/world/actionSystem.js `ActionSystem`), held so the automap's reveal reads it each frame:
//! a moved model or an open door is no wall to the reveal's rays, a shut door is one.
//!
//! Each graph key (`act:{block}:{position}`) names the scene mesh its model stands as. The scene's builder
//! (dfo-scene build.rs `dungeon_scene`) lays a block's placements and then its live action doors in object order, one
//! mesh each where the model is read, so the keys are matched to the meshes in that same order by their matrices.

use std::collections::BTreeMap;

use dfo_render::scene::SceneData;
use dfo_rulesq::action_graph::{flag, is_move_flag, ActRecord, ActionGraph, Buckets, Mesh};
use dfo_scene::dungeon::DungeonLayout;
use dfo_scene::rdb::{Action, Placed};

use crate::panels::automap::Reveal;

/// The graph's buckets while it is laid: the scene's own meshes stand in the collider as `m{i}` until [`Acts::hand`]
/// gives each key its own bucket.
struct NoBuckets;

impl Buckets for NoBuckets {
    fn add_mesh(&mut self, _: &str, _: &Mesh, _: &dfo_motor::movers::Mat4) {}
    fn remove_bucket(&mut self, _: &str) {}
    fn restand(&mut self, _: &str, _: &Mesh, _: Option<&dfo_motor::movers::Mat4>) {}
}

/// The dungeon's action graph and each key's scene mesh.
pub struct Acts {
    pub graph: ActionGraph,
    meshes: BTreeMap<String, usize>,
    /// The motor's collider holds each key's own bucket (pkg-worldhosts-passes).
    pub handed: bool,
}

/// rdbLayout.js buildAction's record as the graph reads it.
fn record(a: &Action) -> ActRecord {
    ActRecord {
        action_flag: a.action_flag,
        trigger_flag: a.trigger_flag,
        index: f64::from(a.sound_index),
        magnitude: f64::from(a.magnitude),
        axis_raw: f64::from(a.axis_raw),
        is_flat: a.is_flat,
        duration: f64::from(a.duration),
        rotation: a.rotation,
        translation: a.translation,
        next_object: (a.next_object >= 0).then_some(a.next_object),
    }
}

/// The mesh of the scene a placement stood as: the next from `at` with its world matrix (dfo-scene build.rs `place`).
fn mesh_at(scene: &SceneData, at: &mut usize, p: &Placed, origin: [f64; 2]) -> Option<usize> {
    let mut m = p.matrix;
    m[12] = (f64::from(m[12]) + origin[0]) as f32;
    m[14] = (f64::from(m[14]) + origin[1]) as f32;
    let i = (*at..scene.meshes.len()).find(|&i| scene.meshes[i].model == m)?;
    *at = i + 1;
    Some(i)
}

impl Acts {
    /// The graph of a laid dungeon whose scene is `scene`: its movers (`addAction`), special doors
    /// (`addSpecialDoor`) and live action doors (`addDoor`), each with its mesh. An effect or relay moves nothing
    /// the reveal reads, so neither is registered here.
    pub fn of(laid: &DungeonLayout, scene: &SceneData) -> Acts {
        let mut graph = ActionGraph::new(Default::default());
        let mut meshes = BTreeMap::new();
        let mut at = 0;
        let mut c = NoBuckets;
        let cpu = |i: usize| Mesh {
            positions: scene.meshes[i].positions.iter().map(|&v| f64::from(v)).collect(),
            indices: scene.meshes[i].indices.iter().map(|&v| v as usize).collect(),
        };
        for (bi, b) in laid.blocks.iter().enumerate() {
            let ns = bi.to_string();
            let l = &b.layout;
            for (p, info) in l.placements.iter().zip(&l.placement_info) {
                let Some(i) = mesh_at(scene, &mut at, p, b.origin) else { continue };
                let Some(a) = &info.action else { continue };
                let (rec, pos, base) = (record(a), info.position as i64, scene.meshes[i].model);
                // actionSystem.js classifyPlacementAction on a plain model
                let key = if is_move_flag(a.action_flag) {
                    graph.add_action(&mut c, &ns, pos, cpu(i), base, &rec)
                } else if matches!(a.action_flag, flag::OPEN_DOOR | flag::CLOSE_DOOR) {
                    graph.add_special_door(&mut c, &ns, pos, cpu(i), base, &rec)
                } else {
                    continue;
                };
                meshes.insert(key, i);
            }
            for (p, info) in l.action_doors.iter().zip(&l.door_info).filter(|(_, d)| !d.disabled) {
                let Some(i) = mesh_at(scene, &mut at, p, b.origin) else { continue };
                let rec = info.action.as_ref().map(record);
                let lock = f64::from(info.starting_lock.unwrap_or(0));
                let base = scene.meshes[i].model;
                let pos = Some(info.position as i64);
                let key = graph.add_door(&mut c, cpu(i), base, &ns, pos, rec.as_ref(), lock, info.load_id as f64);
                meshes.insert(key, i);
            }
        }
        Acts { graph, meshes, handed: false }
    }

    // pkg-worldhosts-passes
    /// The motor's collider takes the graph's movers: each key's scene mesh (`m{i}`, collider_of) is stood again
    /// under its key at its object's matrix, so the graph's `restand` moves the bucket the body walks.
    pub fn hand(&mut self, c: &mut dfo_motor::collider::Collider) {
        for o in &self.graph.objects {
            let (Some(&i), Some(mesh)) = (self.meshes.get(&o.key), o.mesh.as_ref()) else { continue };
            c.remove_bucket(&format!("m{i}"));
            Buckets::add_mesh(c, &o.key, mesh, &o.matrix);
        }
        self.handed = true;
    }

    /// One step of the graph's tweens on the motor's collider (dungeonContext.js `actions.update(dt)`).
    // shortcut: no body rides a mover here (the motor is the source's); hand it in when the source lends it.
    pub fn step(&mut self, c: &mut dfo_motor::collider::Collider, dt: f64) {
        self.graph.update(c, dt, None);
    }

    /// An Activate along the view (player/activate.js): the first thing the ray meets within `reach`, when it is one of
    /// the graph's movers or special doors, is activated. An action door is the world's (lock_meet.rs). Answers
    /// whether the graph took it.
    pub fn press(
        &mut self,
        c: &mut dfo_motor::collider::Collider,
        eye: [f64; 3],
        dir: [f64; 3],
        reach: f64,
        steal: bool,
    ) -> bool {
        let hit = c.raycast_hit(eye, dir, reach, false);
        let Some(key) = hit.bucket.filter(|_| hit.dist.is_finite()).map(|b| c.key(b).to_owned()) else { return false };
        let ours = self.graph.objects.iter().any(|o| o.key == key && !o.is_action_door());
        ours && self.graph.activate(c, &key, steal, None)
    }
    // pkg-worldhosts-passes end

    /// The reveal follows the graph (automap `follow_graph`): its moved models and its shut doors by their meshes.
    pub fn reveal(&self, r: &mut Reveal) {
        r.follow_graph(&self.graph, |k| self.meshes.get(k).copied());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_render::scene::MeshData;
    use dfo_rulesq::action_graph::{Kind, St};
    use dfo_scene::dungeon::LaidBlock;
    use dfo_scene::rdb::{DoorInfo, ObjectInfo, RdbLayout};

    fn placed(x: f32) -> Placed {
        let mut matrix = dfo_render::IDENTITY;
        matrix[12] = x;
        Placed { model_id: 1, matrix }
    }

    fn mover() -> Action {
        Action {
            description: String::new(),
            sound_index: 0,
            duration: 20,
            magnitude: 0,
            axis_raw: 0,
            trigger_flag: 0,
            action_flag: 0x01,
            is_flat: false,
            rotation: [0.0; 3],
            translation: [0.0, 2.0, 0.0],
            next_object: -1,
            previous_object: -1,
        }
    }

    #[test]
    fn each_key_names_its_mesh_in_the_builders_order() {
        // block 1 at x 100: a plain model, a model that did not load, a mover, then a live and a disabled door
        let layout = RdbLayout {
            placements: vec![placed(1.0), placed(2.0), placed(3.0)],
            placement_info: vec![
                ObjectInfo { position: 0, action: None },
                ObjectInfo { position: 1, action: Some(mover()) },
                ObjectInfo { position: 2, action: Some(mover()) },
            ],
            action_doors: vec![placed(4.0), placed(5.0)],
            door_info: vec![
                DoorInfo { position: 3, load_id: 7, starting_lock: None, action: None, disabled: false },
                DoorInfo { position: 4, load_id: 8, starting_lock: None, action: None, disabled: true },
            ],
            ..RdbLayout::default()
        };
        let block =
            |origin| LaidBlock { name: "B".into(), block_index: 0, origin, starting: false, layout: layout.clone() };
        let laid = DungeonLayout {
            blocks: vec![block([0.0, 0.0]), block([100.0, 0.0])],
            texture_table: [0; 6],
            start_marker: None,
            enter_marker: None,
        };
        let mesh = |x: f32| {
            let mut model = dfo_render::IDENTITY;
            model[12] = x;
            MeshData {
                positions: vec![0.0; 9],
                normals: vec![],
                uvs: vec![],
                indices: vec![0, 1, 2],
                draws: vec![],
                model,
            }
        };
        // each block stands its first, third and fourth model (the second is not read)
        let scene = SceneData {
            meshes: [0.0, 100.0].iter().flat_map(|o| [1.0, 3.0, 4.0].map(|x| mesh(x + o))).collect(),
            billboards: vec![],
        };
        let a = Acts::of(&laid, &scene);
        assert_eq!(a.meshes.get("act:1:2"), Some(&4), "the second block's mover");
        assert_eq!(a.meshes.get("act:1:3"), Some(&5), "the second block's live door");
        assert!(!a.meshes.contains_key("act:0:1") && !a.meshes.contains_key("act:0:4"), "unread and disabled");
        let door = a.graph.get("act:0:3").unwrap();
        assert_eq!((door.kind, door.state), (Kind::Door, St::Start));
        let mut r = Reveal::default();
        a.reveal(&mut r);
    }

    // pkg-worldhosts-passes
    #[test]
    fn a_handed_mover_is_pressed_and_its_bucket_moves_with_it() {
        let layout = RdbLayout {
            placements: vec![placed(0.0)],
            placement_info: vec![ObjectInfo {
                position: 0,
                action: Some(Action { trigger_flag: dfo_rulesq::action_graph::trigger::DIRECT, ..mover() }),
            }],
            ..RdbLayout::default()
        };
        let block = LaidBlock { name: "B".into(), block_index: 0, origin: [0.0, 0.0], starting: false, layout };
        let laid = DungeonLayout { blocks: vec![block], texture_table: [0; 6], start_marker: None, enter_marker: None };
        // a wall facing -z at z = 2, 2 m square
        let wall = MeshData {
            positions: vec![-1.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 2.0, 2.0, -1.0, 2.0, 2.0],
            normals: vec![],
            uvs: vec![],
            indices: vec![0, 1, 2, 0, 2, 3],
            draws: vec![],
            model: dfo_render::IDENTITY,
        };
        let scene = SceneData { meshes: vec![wall], billboards: vec![] };
        let mut a = Acts::of(&laid, &scene);
        let mut c = crate::hosts::dungeon::collider_of(&scene);
        a.hand(&mut c);
        assert!(c.bucket_of("m0").is_none() && c.bucket_of("act:0:0").is_some(), "the key holds the bucket");
        let (eye, fwd) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        assert!(a.press(&mut c, eye, fwd, 3.0, false), "the mover is met and pressed");
        for _ in 0..200 {
            a.step(&mut c, 0.05);
        }
        assert_ne!(a.graph.get("act:0:0").unwrap().state, St::Start, "it moved");
        assert!(c.raycast(eye, fwd, 3.0, false) > 3.0, "its bucket rose out of the way");
    }
    // pkg-worldhosts-passes end
}
