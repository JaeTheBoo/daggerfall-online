//! The helm's view of a spawned boat: what of Come Sail Away's `Boat` (src/systems/comeSailAway/comeSailAwayBoat.js)
//! the runtime's helm step reads (src/systems/comeSailAway/comeSailAway.js updateSailing, lateUpdateSailing), taken off
//! her built tree as [`dfo_sea::boat::Hull`]: her modifiers, her sails by kind and size with the chain of local
//! rotations each hangs from (a boom's own turn read live), her booms with the sail that stows each, and where her
//! five nodes and her DrivePosition stand in her root's frame.

use dfo_scene::prefab::node::{NodeId, PrefabTree};
use dfo_sea::boat::{Boom, BoomKind, Hull, Link, Modifiers, Sail, SailKind};

use super::spawn::Boat;

/// The nodes from her MeshObject's child down to `n` (the MeshObject itself left out), top first.
fn under(tree: &PrefabTree, boat: &Boat, mut n: Option<NodeId>) -> Vec<NodeId> {
    let mut chain = Vec::new();
    while let Some(id) = n.filter(|id| Some(*id) != boat.mesh_object) {
        chain.push(id);
        n = tree.node(id).parent;
    }
    chain.reverse();
    chain
}

fn has_animator(tree: &PrefabTree, n: NodeId) -> bool {
    tree.node(n).component("Animator").is_some()
}

fn sail_kind(boat: &Boat, s: NodeId) -> SailKind {
    if boat.sails_square.contains(&s) {
        SailKind::Square
    } else if boat.sails_lateen.contains(&s) {
        SailKind::Lateen
    } else if boat.sails_gaff.contains(&s) {
        SailKind::Gaff
    } else if boat.sails_stay.contains(&s) {
        SailKind::Stay
    } else {
        SailKind::Other
    }
}

fn boom_kind(name: &str) -> BoomKind {
    if name.contains("Square") {
        BoomKind::Square
    } else if name.contains("Lateen") {
        BoomKind::Lateen
    } else if name.contains("Gaff") {
        BoomKind::Gaff
    } else {
        BoomKind::Other
    }
}

/// The sail a boom's Stowed is read off: her first active child, when it carries an Animator (none: read as stowed).
fn stow_from(tree: &PrefabTree, boat: &Boat, m: NodeId) -> Option<usize> {
    let c = *tree.node(m).children.iter().find(|c| tree.node(**c).active_self)?;
    has_animator(tree, c).then(|| boat.sails.iter().position(|s| *s == c)).flatten()
}

/// `boat` at the helm: her Hull with her root's place and turn, her MeshObject's turn, her sails (each stowed when it
/// carries an Animator, as SpawnBoat leaves them) and booms, nodes on water and no way yet.
pub fn hull_of(tree: &PrefabTree, boat: &Boat) -> Hull {
    let m = &boat.modifiers;
    let sails = (boat.sails.iter())
        .map(|&s| Sail {
            kind: sail_kind(boat, s),
            small: boat.sails_small.contains(&s),
            large: boat.sails_large.contains(&s),
            stowed: has_animator(tree, s),
            has_animator: has_animator(tree, s),
            chain: (under(tree, boat, Some(s)).into_iter())
                .map(|n| match boat.booms.iter().position(|b| *b == n) {
                    Some(i) => Link::Boom(i),
                    None => Link::Fixed(tree.node(n).local_rotation),
                })
                .collect(),
        })
        .collect();
    let booms = (boat.booms.iter())
        .map(|&b| Boom {
            kind: boom_kind(&tree.node(b).name),
            above: (under(tree, boat, tree.node(b).parent).into_iter()).map(|n| tree.node(n).local_rotation).collect(),
            local: tree.node(b).local_rotation,
            stow_from: stow_from(tree, boat, b),
        })
        .collect();
    let root = boat.game_object;
    Hull {
        hull: boat.hull,
        variant: boat.variant as i64,
        crewed: boat.crewed,
        mods: Modifiers {
            move_speed_oar: m.move_speed_oar,
            move_accel_oar: m.move_acceleration_oar,
            move_speed_sail: m.move_speed_sail,
            move_accel_sail: m.move_acceleration_sail,
            turn_speed_oar: m.turn_speed_oar,
            turn_accel_oar: m.turn_acceleration_oar,
            turn_speed_sail: m.turn_speed_sail,
            turn_accel_sail: m.turn_acceleration_sail,
            animation: m.animation,
            rudder: m.rudder,
            cargo_threshold: m.cargo_threshold,
        },
        pos: root.map_or([0.0; 3], |r| tree.position(r)),
        rot: root.map_or([0.0, 0.0, 0.0, 1.0], |r| tree.rotation(r)),
        mesh_rot: boat.mesh_object.map_or([0.0, 0.0, 0.0, 1.0], |n| tree.node(n).local_rotation),
        nodes: [0.0; 5],
        sails,
        booms,
        way: 0.0,
    }
}

/// Where `n` stands in her root's frame (her root's inverse on its world place), or None without either.
fn in_root(tree: &PrefabTree, boat: &Boat, n: Option<NodeId>) -> Option<[f64; 3]> {
    let (root, n) = (boat.game_object?, n?);
    Some(tree.inverse_transform_point(root, tree.position(n)))
}

/// Her five nodes (Center, Fore, Aft, Starboard, Port) and her DrivePosition in her root's frame: the points her
/// helm reads the water at and stands her helmsman on, carried by her root's pose.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HelmPoints {
    pub nodes: [[f64; 3]; 5],
    pub drive: Option<[f64; 3]>,
}

pub fn helm_points(tree: &PrefabTree, boat: &Boat) -> HelmPoints {
    let mut nodes = [[0.0; 3]; 5];
    for (k, n) in boat.nodes.iter().enumerate() {
        nodes[k] = in_root(tree, boat, *n).unwrap_or_default();
    }
    HelmPoints { nodes, drive: in_root(tree, boat, boat.drive_position) }
}
