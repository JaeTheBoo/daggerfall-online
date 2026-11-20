//! Horses and the Horse Cart and Cargo team, their rules: the look a horse wears and the wire carries ([`coats`]),
//! the mod's law ([`law`]), the follow and hitch steering ([`follow`]) over Unity's quaternion ([`quat`]), the
//! runtime's grounding, collider and park rules ([`cart`]), the trailing pose a dismount parks from ([`pose_cache`])
//! and the team's word on the wire ([`wire`]). The wagon's model taken apart for its wheels and its cargo's table are
//! [`wagon_parts`].
// The JS's NaN-aware comparisons are written as the JS writes them.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod cart;
pub mod coats;
pub mod follow;
pub mod law;
pub mod pose_cache;
pub mod quat;
pub mod wagon_parts;
pub mod wire;
