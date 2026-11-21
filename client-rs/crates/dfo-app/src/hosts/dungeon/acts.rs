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

/// The graph's buckets are the motor's, which this host does not hold: the reveal reads states only.
// shortcut: a mover's collider bucket is not moved with its model; hand the graph the motor's collider once a host
// steps the graph (its movers, doors and chains).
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
        Acts { graph, meshes }
    }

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
}
