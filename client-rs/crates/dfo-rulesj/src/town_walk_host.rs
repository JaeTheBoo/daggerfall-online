//! The town a journey walks (src/scenes/townWalkHost.js), the rule half: the most the clock runs in a town's streets
//! (paceAt) and whether a point's pace is the town's at all (townPace: a walled city's fields are not). The grid's
//! search, gate passages and carving are dfo-rulesc `systems::travel::town_walk`'s (carveNav is PORTED ELSEWHERE there);
//! the host's native-to-cell placing and its kept journey grids are wiring.

use dfo_rulesc::systems::travel::town_walk::{
    components_of, edge_pieces, snap_cell, Cell, IMPERIAL_PACE_MAX, TOWN_PACE_MAX, TOWN_SNAP_CELLS,
};
use dfo_society::lw_town_paths::NavGrid;

/// WAY_STEPS_AN_ASK: how many steps of a way's search one ask walks.
pub const WAY_STEPS_AN_ASK: usize = 6;
/// JOURNEY_GRIDS_MAX: how many towns' journey grids are kept at once.
pub const JOURNEY_GRIDS_MAX: usize = 4;

/// paceAt: the most a journey's clock runs in the streets of the town on a map pixel, by the capital standing there
/// (world/tamrielCapitals.js capitalOnPixel's key, None where none does).
pub fn pace_of(capital_key: Option<&str>) -> f64 {
    if capital_key == Some("imperial-city") {
        IMPERIAL_PACE_MAX
    } else {
        TOWN_PACE_MAX
    }
}

/// townPace: the town's pace at `cell` of its grid, or None off the grid or in a walled city's fields (the piece that
/// reaches the grid's edge, its doorsteps read as their street). `gated`: the town has city gates.
pub fn town_pace(nav: &dyn NavGrid, cell: Cell, gated: bool, pace: f64) -> Option<f64> {
    let (w, h) = (nav.width() as i64, nav.height() as i64);
    if cell[0] < 0 || cell[1] < 0 || cell[0] >= w || cell[1] >= h {
        return None;
    }
    let label = components_of(nav);
    let pieces = edge_pieces(nav.width(), nav.height(), &label);
    if !gated || pieces.edge.len() as i32 >= pieces.all {
        return Some(pace);
    }
    match snap_cell(nav, cell, TOWN_SNAP_CELLS, None) {
        Some([x, y]) if pieces.edge.contains(&label[(y * w + x) as usize]) => None,
        _ => Some(pace),
    }
}
