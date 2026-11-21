//! The prefab runtime against Node runs of the JS (src/world/prefabNode.js, src/render/staticBatch.js, src/world/skinnedBake.js):
//! `prefab_pins.json` holds what the JS made of the same tree, quads and bones (f32s as their bits, f64s as JS
//! printed them). No game data.

use dfo_scene::prefab::bake::{bake_skinned_mesh, fix_deformations_tick, recalculate_normals};
use dfo_scene::prefab::batch::{BatchModel, StaticBatchBuilder, SubMesh};
use dfo_scene::prefab::node::Node;
use dfo_scene::prefab::PrefabTree;
use serde_json::{json, Value};

fn pins() -> Value {
    serde_json::from_str(include_str!("prefab_pins.json")).expect("pins")
}
fn bits(v: &Value) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect()
}
fn of(a: &[f32]) -> Vec<u32> {
    a.iter().map(|v| v.to_bits()).collect()
}
fn f64s(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().parse().unwrap()).collect()
}

fn tree() -> (PrefabTree, usize, usize, usize) {
    let t = json!({ "name": "Root", "active": true, "layer": 0, "tag": 0, "position": [3.5, -1.25, 7],
        "rotation": [0.1, 0.7, -0.2, 0.67], "scale": [1.5, 0.75, 2], "components": [0], "children": [
        { "name": "Mast", "active": true, "layer": 0, "tag": 0, "position": [0.3, 4, -1.1],
          "rotation": [0.3, 0.1, 0.2, 0.92], "scale": [0.5, 1.25, 1], "components": [1], "children": [
            { "name": "Yard", "active": false, "layer": 0, "tag": 0, "position": [1, 0.5, 0.25],
              "rotation": [0, 0, 0.38, 0.92], "scale": [1, 1, 1], "components": [], "children": [] } ] } ] });
    let comps = [json!({ "type": "A" }), json!({ "type": "B", "m_Bones": [{ "node": "Root/Mast/Yard" }] })];
    let mut tree = PrefabTree::new();
    let root = tree.instantiate(&t, &comps);
    let mast = tree.node(root).children[0];
    let yard = tree.node(mast).children[0];
    (tree, root, mast, yard)
}

#[test]
fn the_tree_reads_as_the_js_reads_it() {
    let p = pins();
    let (mut tree, root, mast, yard) = tree();
    assert_eq!(of(&tree.world_matrix(yard)), bits(&p["yardWorld"]));
    assert_eq!(tree.rotation(mast).to_vec(), f64s(&p["mastRot"]));
    assert_eq!(tree.lossy_scale(mast).to_vec(), f64s(&p["mastLossy"]));
    assert_eq!(tree.inverse_transform_point(mast, [1.0, 2.0, 3.0]).to_vec(), f64s(&p["inv"]));
    let bones = tree.node(mast).component("B").unwrap()["m_Bones"][0].clone();
    assert_eq!(tree.resolve_node_pointer(mast, &bones), Some(yard));
    assert!(!tree.active_in_hierarchy(yard) && tree.active_in_hierarchy(mast));
    assert_eq!(tree.find(root, "Mast/Yard"), Some(yard));
    assert_eq!(tree.path_from(yard, root), "Mast/Yard");

    let mut h = Node::new("Helper");
    h.local_position = [2.0, 1.0, -3.0];
    h.local_rotation = [0.2, -0.1, 0.4, 0.89];
    h.local_scale = [1.0, 2.0, 0.5];
    let h = tree.add(h);
    let shape = tree.shape_stamp(root);
    tree.set_parent_keep_world(h, Some(mast)).unwrap();
    assert_ne!(tree.shape_stamp(root), shape, "a node hung in her tree reshapes it");
    let n = tree.node(h);
    let local: Vec<f64> = n.local_position.iter().chain(&n.local_rotation).chain(&n.local_scale).copied().collect();
    assert_eq!(local, f64s(&p["helperLocal"]));
    assert_eq!(of(&tree.world_matrix(h)), bits(&p["helperWorld"]));
    assert!(tree.set_parent(root, Some(h)).is_err(), "a node never hangs under its own");
    let on = tree.switch_stamp(root);
    tree.set_active(yard, false);
    assert_eq!(tree.switch_stamp(root), on, "setting what it reads is no switch");
    tree.set_active(yard, true);
    assert_ne!(tree.switch_stamp(root), on);
}

#[test]
fn a_batch_merges_as_the_js_merges_a_mirror_and_a_stretch_included() {
    let p = pins();
    let (tree, _, _, yard) = tree();
    let quad = BatchModel {
        positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.5],
        normals: vec![0.0, 0.0, 1.0, 0.0, 0.6, 0.8, 0.0, 0.0, 1.0, 0.1, 0.0, 0.99],
        uvs: vec![0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0],
        indices: vec![0, 1, 2, 0, 2, 3],
        sub_meshes: vec![
            SubMesh { archive: 38, record: 2, start_index: 0, primitive_count: 1 },
            SubMesh { archive: 38, record: 3, start_index: 3, primitive_count: 1 },
        ],
    };
    let mut b = StaticBatchBuilder::new(0.5);
    b.add(&quad, &tree.world_matrix(yard), |a, r| format!("{a}_{r}"), None);
    let mir = [-1.57, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 2.5, 0.0, 4.0, 5.0, 6.0, 1.0];
    b.add(&quad, &mir, |a, r| if r == 3 { "38_2".into() } else { format!("{a}_{r}") }, None);
    let m = b.finish().expect("merged");
    let pb = &p["batch"];
    assert_eq!(of(&m.model.positions), bits(&pb["positions"]));
    assert_eq!(of(&m.model.normals), bits(&pb["normals"]));
    assert_eq!(m.model.indices, bits(&pb["indices"]));
    let subs: Vec<Vec<u32>> = m
        .model
        .sub_meshes
        .iter()
        .map(|s| vec![s.archive as u32, s.record as u32, s.start_index, s.primitive_count])
        .collect();
    let want: Vec<Vec<u32>> = pb["subs"].as_array().unwrap().iter().map(bits).collect();
    assert_eq!(subs, want);
    let (shadow, cells) = m.shadow.expect("cells");
    assert_eq!(shadow, bits(&pb["shadow"]));
    let want: Vec<(u32, u32)> = pb["cells"].as_array().unwrap().iter().map(|c| (bits(c)[0], bits(c)[1])).collect();
    assert_eq!(cells, want);
    assert!(b.finish().is_none(), "a builder's inputs are spent");
}

#[test]
fn a_sail_bakes_and_its_normals_recalculate_as_the_js_bakes_them() {
    let p = pins();
    let (tree, root, mast, yard) = tree();
    let positions = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0];
    let bind = [
        [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 0.0, 0.0, 1.0],
        [0.8, 0.6, 0.0, 0.0, -0.6, 0.8, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -2.0, 0.25, 1.0],
    ];
    let bones = [Some(tree.world_matrix(mast)), Some(tree.world_matrix(yard))];
    let mut out = [0f32; 12];
    let at = tree.position(root);
    bake_skinned_mesh(&positions, Some(&[0, 1, 1, 0]), &bones, &bind, tree.rotation(root), at, &mut out);
    assert_eq!(of(&out), bits(&p["baked"]));
    let mut normals = [0f32; 12];
    recalculate_normals(&out, &[0, 1, 2, 0, 2, 3], &[(0, 2)], &mut normals);
    assert_eq!(of(&normals), bits(&p["normals"]));
    let mut timer = 0f32;
    let ticks: Vec<bool> = (0..8).map(|_| fix_deformations_tick(&mut timer, None, 1.0 / 60.0 + 0.01)).collect();
    let want: Vec<bool> = p["ticks"].as_array().unwrap().iter().map(|v| v.as_bool().unwrap()).collect();
    assert_eq!(ticks, want);
}
