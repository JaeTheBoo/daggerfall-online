//! Port of src/render/roadEdgeGlsl.js: a road's edge blended into its ground, the WGSL twin of the law in dfo-terrain
//! roadedge.rs (src/world/road/roadEdge.js). [`ROAD_EDGE_WGSL`] is a chunk the terrain program includes (its header
//! names what the program declares for it); dfo-terrain's `road_edge_wgsl` test runs it on the GPU against the law.
// shortcut: the terrain programs (renderer.js TERRAIN_FS, the lane's EL_TERRAIN_FS) are not ported, so no program
// includes the chunk yet; splice it in with them. roadEdgesOn (the Enhanced skin and `?roadedges=off`) is their switch.

/// The chunk: `road_edge` (the edge's picture) and `road_amt` (the stones' share, WET1d).
pub const ROAD_EDGE_WGSL: &str = include_str!("shaders/road_edge.wgsl");

/// roadEdgesOn: the Enhanced skin draws the edges unless the page says `?roadedges=off`.
pub fn road_edges_on(page_param: Option<&str>, enhanced: bool) -> bool {
    page_param != Some("off") && enhanced
}
