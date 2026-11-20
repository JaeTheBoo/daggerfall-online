//! The yards: the merchant yards and the shipyard a town stands ([`merchant`], [`shipyard`]), the fleet's acts where
//! the server holds them ([`acts`]), and a home's yard - its cells' law, the push of its writes and its words
//! ([`cell`], [`push`], [`home`]).
//!
//! Yard deals are the server's to price and pay: the client shows the counter's figures and sends the act.
//! `notes/yards.md` lists what the client still decides.

// `!(x > 0.0)` is kept where the JS reads NaN as a refusal
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod acts;
pub mod cell;
pub mod home;
pub mod merchant;
pub mod push;
pub mod shipyard;
