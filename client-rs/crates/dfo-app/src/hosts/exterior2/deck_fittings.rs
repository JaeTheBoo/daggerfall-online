//! A ship's fittings stood on her deck (src/scenes/comeSailAway/deckFittingsHost.js `fitBoats`, `standFittings`) and the
//! hull's walkable deck they stand on (src/scenes/comeSailAway/comeSailAwayPool.js `deckOf`). The stand itself is
//! dfo-hosts' `sea::fit_stage`; the bake is dfo-rulesh's [`DeckBook`]. This host stands the probe boat the bake reads
//! (her live colliders, src/world/prefabColliders.js `colliderPoses`) and runs the fitting-out over the app's boats.
//!
//! Which fittings a boat carries is her ledger's (mine, src/systems/fleet.js `fleetShip(uid).deck`) or her owner's word
//! (a peer's, the foes frame's `sa` record). The app holds neither yet, and stands only the sea's own ships, which carry
//! none in the JS. So online every boat carries none; offline the sample ship carries [`SAMPLE_FITTINGS`].

use dfo_hosts::sea::fit_stage::{fit_boat, FitBoat, FitState, ModelBounds};
use dfo_hosts::sea::pool::{BoatKind, BoatModels, BoatPool};
use dfo_hosts::sea::spawn::SpawnCtx;
use dfo_rulesh::sail_deck::{ColliderShape, DeckBook, DeckCollider};
use dfo_scene::naval::deck_fittings::Fitting;
use dfo_scene::prefab::{NodeId, PrefabTree};
use dfo_sea::gunnery::{hull_build, HullBuild};
use serde_json::Value;

/// The offline sample ship's fittings: two crates and a chest on her open deck fore and aft of her hold (the sample
/// hull 2's deck is open from x -1.5 to 1.5 there).
pub const SAMPLE_FITTINGS: [Fitting; 3] = [
    Fitting { m: 41815, x: 0.0, z: 5.5, yaw: 0 },
    Fitting { m: 41820, x: 1.0, z: -4.0, yaw: 3 },
    Fitting { m: 41811, x: -1.0, z: -5.5, yaw: 8 },
];

/// Each boat's fittings now, as the boats stand: `offline` the sample ship's, else none (see the module's note).
pub fn fittings_of(boats: usize, offline: bool) -> Vec<Vec<Fitting>> {
    vec![if offline { SAMPLE_FITTINGS.to_vec() } else { Vec::new() }; boats]
}

/// A classic model's triangles (positions, indices) once they are read.
pub type ClassicMesh<'a> = &'a dyn Fn(i64) -> Option<(Vec<f64>, Vec<u32>)>;

fn v3(v: &Value, or: f64) -> [f64; 3] {
    let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(or);
    [n("x"), n("y"), n("z")]
}

/// `colliderPoses` as `deckOf` reads them: every active object's BoxCollider and MeshCollider under `root`, depth
/// first, with its world matrix and the triangles it holds (a box's, a classic model's, a bundle mesh's, a built-in's).
pub fn probe_colliders(
    tree: &PrefabTree,
    root: NodeId,
    bundle: &dyn BoatModels,
    classic: ClassicMesh,
) -> Vec<DeckCollider> {
    let mut out = Vec::new();
    for n in tree.walk(root).into_iter().filter(|&n| tree.active_in_hierarchy(n)) {
        let node = tree.node(n);
        let opens = node.children.iter().any(|&k| tree.node(k).name == "DoorTrigger");
        for c in &node.components {
            let ty = c["type"].as_str();
            if ty != Some("BoxCollider") && ty != Some("MeshCollider") {
                continue;
            }
            let shape = if ty == Some("BoxCollider") {
                ColliderShape::Box { center: v3(&c["m_Center"], 0.0), size: v3(&c["m_Size"], 1.0) }
            } else if let Some(m) = c.get("classicModel").and_then(Value::as_i64) {
                classic(m)
                    .map_or(ColliderShape::None, |(positions, indices)| ColliderShape::Mesh { positions, indices })
            } else if let Some(g) = mesh_name(&c["m_Mesh"]["mesh"]).and_then(|k| bundle.geometry(&k)) {
                let positions = g.positions.iter().map(|&v| f64::from(v)).collect();
                ColliderShape::Mesh { positions, indices: g.indices.clone() }
            } else if let Some(b) = c["m_Mesh"]["builtin"].as_str() {
                ColliderShape::Builtin(b.to_string())
            } else {
                ColliderShape::None
            };
            out.push(DeckCollider {
                is_trigger: c["m_IsTrigger"] == true,
                enabled: c["m_Enabled"] != false,
                opens,
                world: tree.world_matrix(n).map(f64::from),
                shape,
            });
        }
    }
    out
}

const ID: [f64; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn mesh_name(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// `deckOf`'s probe: hull `hull` spawned at rest at the origin in a pool of her own, her build, her mesh node's world
/// matrix and her live colliders. A hull that will not spawn gives no colliders (an empty deck: nothing stands on it).
pub fn probe_hull(
    hull: i64,
    ctx: &SpawnCtx,
    bundle: &dyn BoatModels,
    classic: ClassicMesh,
) -> (&'static HullBuild, [f64; 16], Vec<DeckCollider>) {
    let ctx = SpawnCtx { player: ([0.0; 3], [0.0, 0.0, 0.0, 1.0]), ..*ctx };
    let mut pool = BoatPool::new();
    let spawned = dfo_hosts::sea::spawn::spawn_into(&mut pool, BoatKind::Sea, hull, 0, None, &ctx);
    let (Ok((_, boat)), build) = (spawned, hull_build(hull)) else {
        return (hull_build(hull), ID, Vec::new());
    };
    let (Some(root), Some(mesh)) = (boat.game_object, boat.mesh_object) else {
        return (build, ID, Vec::new());
    };
    (build, pool.tree.world_matrix(mesh).map(f64::from), probe_colliders(&pool.tree, root, bundle, classic))
}

/// One boat's slot in the fitting-out: her state, her mesh node and her hull.
#[derive(Clone, Debug, Default)]
pub struct FitSlot {
    pub state: FitState,
    pub frame: Option<NodeId>,
    pub hull: i64,
}

/// `fitBoats`: each boat fitted with `lists[i]` (none past the list's end) on her hull's deck, baked from `probe` the
/// first time a hull is asked. Every model is loaded before the stand asks (boats.rs `stage`), so `load` is nobody's.
pub fn fit_boats(
    tree: &mut PrefabTree,
    slots: &mut [FitSlot],
    lists: &[Vec<Fitting>],
    decks: &mut DeckBook,
    probe: &dyn Fn(i64) -> (&'static HullBuild, [f64; 16], Vec<DeckCollider>),
    bounds: ModelBounds,
) {
    for (i, s) in slots.iter_mut().enumerate() {
        let list = lists.get(i).map_or(&[][..], Vec::as_slice);
        let deck = if list.is_empty() { None } else { decks.deck_of(s.hull, true, || probe(s.hull)) };
        let mut height = |x: f64, z: f64| deck.map_or(f64::NAN, |d| d.height_at(x, z, None, None));
        let b = FitBoat { state: &mut s.state, frame: s.frame, list, deck_ready: deck.is_some() };
        fit_boat(tree, b, bounds, &mut |_| {}, &mut height);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scene::prefab::node::Node;
    use serde_json::json;

    struct NoBundle;
    impl BoatModels for NoBundle {
        fn geometry(&self, _: &str) -> Option<&dfo_scene::sail_away::models::MeshGeometry> {
            None
        }
    }

    #[test]
    fn the_probe_reads_live_colliders_and_their_shapes() {
        let mut t = PrefabTree::new();
        let root = t.add(Node::new("Boat"));
        let door = t.add(Node::new("Door"));
        t.set_parent(door, Some(root)).unwrap();
        t.node_mut(door).local_position = [1.0, 2.0, 3.0];
        t.add_component(door, json!({ "type": "BoxCollider", "m_Center": { "x": 0.5, "y": 0, "z": 0 } }));
        let trig = t.add(Node::new("DoorTrigger"));
        t.set_parent(trig, Some(door)).unwrap();
        let bed = t.add(Node::new("Bed"));
        t.set_parent(bed, Some(root)).unwrap();
        t.add_component(bed, json!({ "type": "MeshCollider", "m_Enabled": false, "classicModel": 41000 }));
        let off = t.add(Node::new("Off"));
        t.set_parent(off, Some(root)).unwrap();
        t.node_mut(off).active_self = false;
        t.add_component(off, json!({ "type": "MeshCollider", "m_Mesh": { "builtin": "Cube" } }));
        let tri = |m: i64| (m == 41000).then(|| (vec![0.0; 9], vec![0, 1, 2]));
        let c = probe_colliders(&t, root, &NoBundle, &tri);
        assert_eq!(c.len(), 2, "the inactive object's collider is not read");
        assert_eq!(c[0].shape, ColliderShape::Box { center: [0.5, 0.0, 0.0], size: [1.0; 3] });
        assert!(c[0].opens && c[0].enabled && !c[0].is_trigger);
        assert_eq!(c[0].world[12..15], [1.0, 2.0, 3.0]);
        assert!(!c[1].enabled);
        assert_eq!(c[1].shape, ColliderShape::Mesh { positions: vec![0.0; 9], indices: vec![0, 1, 2] });
    }

    #[test]
    fn offline_the_sample_ship_carries_fittings_online_none() {
        assert_eq!(fittings_of(2, true), vec![SAMPLE_FITTINGS.to_vec(); 2]);
        assert_eq!(fittings_of(1, false), vec![Vec::<Fitting>::new()]);
    }
}
