//! Horses and the Horse Cart and Cargo team, their rules: the look a horse wears and the wire carries ([`coats`]),
//! the mod's law ([`law`]), the follow and hitch steering ([`follow`]) over Unity's quaternion ([`quat`]), the
//! runtime's grounding, collider and park rules ([`cart`]), the trailing pose a dismount parks from ([`pose_cache`])
//! and the team's word on the wire ([`wire`]).
// The JS's NaN-aware comparisons are written as the JS writes them.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod cart;
pub mod coats;
pub mod follow;
pub mod law;
pub mod pose_cache;
pub mod quat;
pub mod wire;
