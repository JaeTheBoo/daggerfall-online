//! The Elite Breach's laws the earlier port (`dfo_events::elite`) left: THE ROUTE (`route`), its links' law
//! (`route_proof`), the academy's rooms (`room`), and the readers of the ascent, the receipt and the call.

// `!(x > y)` is the JS's own test and is true for NaN, which the rules rely on.
// The rooms' builder keeps the JS's own argument lists (a wall's segment, heights and holes) so each call reads as it.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::too_many_arguments)]

pub mod hall;
pub mod receipt;
pub mod room;
pub mod route;
pub mod route_proof;
