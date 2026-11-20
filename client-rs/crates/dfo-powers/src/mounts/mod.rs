//! Mounts: the horse, the horse cart and the following horse, as the client shows and predicts them. Horse Cart and
//! Cargo's law (`law`), its following and the wagon's shafts (`follow`), the runtime's pose rules and the dismount's
//! park (`cart`), the wagon's word on the wire (`wire`), and the quaternions they run on (`quat`).
//!
//! The ride itself - the transport modes, the mount rig's numbers, the dragon's flight and saddle - is dfo-motor's
//! `ride`; the horse's billboard and the wheels are dfo-hosts' `cart`; the travel predicates and cargo tiers are
//! dfo-travel's `wagon`. This module adds only what those do not hold.

// `!(x > y)` is the JS's NaN rule, kept as written
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod cart;
pub mod follow;
pub mod law;
pub mod quat;
pub mod wire;

use dfo_motor::ride::TransportMode;

/// src/systems/transport.js isOnFoot.
pub fn is_on_foot(m: TransportMode) -> bool {
    m == TransportMode::Foot
}

/// src/systems/transport.js dismountOnTransition: a building or dungeon interior puts the rider on foot; anything else leaves
/// the mode alone.
pub fn dismount_on_transition(m: TransportMode, transition: &str) -> TransportMode {
    if transition == "ToBuildingInterior" || transition == "ToDungeonInterior" {
        TransportMode::Foot
    } else {
        m
    }
}
