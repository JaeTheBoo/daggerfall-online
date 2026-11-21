//! A ship's fittings stood in her tree (src/scenes/comeSailAway/deckFittingsHost.js `standFittings`, `fitBoats`): each
//! fitting a classic model hung under one node of hers, [`DECK_FITTINGS_NODE`], under her mesh node (the frame her deck
//! is baked in and the swell rolls), so it draws, collides and rocks with her. A fitting stands on her open deck at its
//! place, its model's foot on the deck and its middle over the place, turned about up. One whose place is off her deck
//! stands nowhere; one whose model is not loaded yet waits, and she is fitted again only as one more comes in.
//!
//! The place, the turn and the key are dfo-scene's `naval::deck_fittings`; which fittings a boat carries is her
//! ledger's (mine) or her owner's word (a peer's).

use dfo_scene::naval::deck_fittings::{fittings_code, yaw_degrees, Fitting, RawFitting};
use dfo_scene::prefab::node::{quat_angle_axis, Node};
use dfo_scene::prefab::{NodeId, PrefabTree};
use serde_json::json;

/// Her fittings' node's name, under her mesh node.
pub const DECK_FITTINGS_NODE: &str = "DeckFittings";

/// A classic model's box `(min, max)`, once it is loaded.
pub type ModelBounds<'a> = &'a dyn Fn(u32) -> Option<([f64; 3], [f64; 3])>;

/// `fittingsKey`: the list's code, comma-joined.
pub fn fittings_key(list: &[Fitting]) -> String {
    let raw: Vec<RawFitting> =
        list.iter().map(|f| RawFitting { m: Some(f.m), x: f.x, z: f.z, yaw: Some(f.yaw) }).collect();
    fittings_code(&raw).iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")
}

/// GameObjectHelper.CreateDaggerfallMeshGameObject (src/systems/comeSailAway/comeSailAwayBoat.js): the classic model under `parent`, a
/// MeshCollider over it.
pub fn daggerfall_mesh_object(tree: &mut PrefabTree, model: u32, parent: NodeId) -> NodeId {
    let go = tree.add(Node::new(&format!("DaggerfallMesh [ID={model}]")));
    tree.set_parent_keep_world(go, Some(parent)).expect("a new node hangs anywhere");
    tree.add_component(go, json!({ "type": "DaggerfallMesh", "modelId": model }));
    tree.add_component(go, json!({ "type": "MeshRenderer", "m_Enabled": true, "classicModel": model }));
    tree.add_component(
        go,
        json!({ "type": "MeshCollider", "m_Enabled": true, "m_Convex": false, "m_IsTrigger": false, "classicModel": model }),
    );
    go
}

/// `standFittings`: her fittings' node made again whole under `frame` (her mesh node). `height_at(x, z)` her open
/// deck's height (NaN off it). Answers whether every one stood or stands nowhere for good - false while a model is
/// not loaded.
pub fn stand_fittings(
    tree: &mut PrefabTree,
    frame: NodeId,
    list: &[Fitting],
    bounds: ModelBounds,
    height_at: &mut dyn FnMut(f64, f64) -> f64,
) -> bool {
    let old = tree.node(frame).children.iter().copied().find(|&c| tree.node(c).name == DECK_FITTINGS_NODE);
    if let Some(old) = old {
        tree.set_parent(old, None).expect("a node can always be let go");
    }
    if list.is_empty() {
        return true;
    }
    let root = tree.add(Node::new(DECK_FITTINGS_NODE));
    tree.set_parent(root, Some(frame)).expect("a new node hangs anywhere");
    let mut all = true;
    for f in list {
        let Some((min, max)) = bounds(f.m) else {
            all = false;
            continue;
        };
        let y = height_at(f.x, f.z);
        if !y.is_finite() {
            continue;
        }
        let mut node = Node::new(&format!("Fitting-{}", f.m));
        node.local_position = [f.x, y, f.z];
        node.local_rotation = quat_angle_axis(yaw_degrees(f.yaw), [0.0, 1.0, 0.0]);
        let node = tree.add(node);
        tree.set_parent(node, Some(root)).expect("a new node hangs anywhere");
        let mesh = daggerfall_mesh_object(tree, f.m, node);
        let m = tree.node_mut(mesh);
        m.local_position = [-(min[0] + max[0]) / 2.0, -min[1], -(min[2] + max[2]) / 2.0];
        m.local_rotation = [0.0, 0.0, 0.0, 1.0];
        m.local_scale = [1.0; 3];
    }
    all
}

/// A boat's fitting-out state (`_fitted`, `_fitList`, `_fitKey`, `_fitStage`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FitState {
    /// The key of the list she stands fitted with (Some("") for none stood).
    pub fitted: Option<String>,
    list: Option<Vec<Fitting>>,
    key: String,
    stage: Option<String>,
}

/// What one boat's fitting-out reads.
pub struct FitBoat<'a> {
    pub state: &'a mut FitState,
    /// Her mesh node (none: she is not fitted).
    pub frame: Option<NodeId>,
    /// Her fittings now (empty: none).
    pub list: &'a [Fitting],
    /// Whether her hull's deck is baked (a deck is asked only for a list).
    pub deck_ready: bool,
}

/// `fitBoats` for one boat, a frame: fitted again when her fittings are not the ones she stands with - every model
/// asked first (`load`, which pins it), her tree made again only as one more model comes in, and marked fitted once
/// every one stood.
pub fn fit_boat(
    tree: &mut PrefabTree,
    b: FitBoat,
    bounds: ModelBounds,
    load: &mut dyn FnMut(u32),
    height_at: &mut dyn FnMut(f64, f64) -> f64,
) {
    let st = b.state;
    let list = b.list;
    let same = st.list.as_deref() == Some(list);
    if list.is_empty() {
        if st.fitted.as_deref().is_none_or(str::is_empty) {
            st.fitted = Some(String::new());
            return;
        }
    } else if same && st.fitted.as_deref() == Some(st.key.as_str()) {
        return;
    }
    let key = if same { st.key.clone() } else { fittings_key(list) };
    st.list = Some(list.to_vec());
    st.key = key.clone();
    if st.fitted.as_deref() == Some(key.as_str()) {
        return;
    }
    let mut loaded = 0;
    for f in list {
        load(f.m);
        if bounds(f.m).is_some() {
            loaded += 1;
        }
    }
    let stage = format!("{key}#{loaded}");
    if st.stage.as_deref() == Some(stage.as_str()) {
        return;
    }
    if !list.is_empty() && !b.deck_ready {
        return;
    }
    st.stage = Some(stage);
    let Some(frame) = b.frame else { return };
    if stand_fittings(tree, frame, list, bounds, height_at) {
        st.fitted = Some(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fitting_waits_for_its_model_then_stands_on_her_deck_once() {
        let mut tree = PrefabTree::new();
        let frame = tree.add(Node::new("MeshObject"));
        let mut st = FitState::default();
        let list = [Fitting { m: 41815, x: 1.0, z: 0.0, yaw: 4 }];
        let mut asks = 0;
        let none = |_: u32| None;
        let mut deck = |_: f64, _: f64| 2.0;
        for _ in 0..3 {
            let b = FitBoat { state: &mut st, frame: Some(frame), list: &list, deck_ready: true };
            fit_boat(&mut tree, b, &none, &mut |_| asks += 1, &mut deck);
        }
        // its model asked every frame while it waits; her node made once for the stage (#0), with nothing in it
        assert_eq!(asks, 3);
        assert_eq!(st.fitted, None);
        let node = tree.find(frame, DECK_FITTINGS_NODE).expect("the node stands, empty");
        assert!(tree.node(node).children.is_empty());
        let some = |_: u32| Some(([-0.5, 0.0, -0.5], [0.5, 1.0, 0.5]));
        let b = FitBoat { state: &mut st, frame: Some(frame), list: &list, deck_ready: true };
        fit_boat(&mut tree, b, &some, &mut |_| {}, &mut deck);
        assert_eq!(st.fitted.as_deref(), Some(fittings_key(&list).as_str()));
        let fit = tree.find(frame, "DeckFittings/Fitting-41815").expect("stood");
        assert_eq!(tree.node(fit).local_position, [1.0, 2.0, 0.0]);
        // yaw 4 of 16 is a quarter turn about up
        let q = tree.node(fit).local_rotation;
        assert!((q[1] - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-15 && q[0] == 0.0);
        let mesh = tree.node(fit).children[0];
        assert_eq!(tree.node(mesh).local_position, [-0.0, -0.0, -0.0]);
        assert!(tree.node(mesh).component("MeshRenderer").is_some());
        // none to fit: her node goes
        let b = FitBoat { state: &mut st, frame: Some(frame), list: &[], deck_ready: true };
        fit_boat(&mut tree, b, &some, &mut |_| {}, &mut deck);
        assert_eq!(st.fitted.as_deref(), Some(""));
        assert!(tree.find(frame, DECK_FITTINGS_NODE).is_none());
    }
}
