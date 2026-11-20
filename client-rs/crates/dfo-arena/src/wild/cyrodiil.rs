//! Cyrodiil's mask, ported from `src/systems/wild/cyrodiilZone.js`: the province's box on the world map is laid on
//! the world's one lattice of `CYRODIIL_CELL_PX` cells, and every pixel of the province's land (and its inland water)
//! is the zone's.
//!
//! The province's picture, its box and its water are the world crate's (`src/world/tamriel/tamrielLand.js`, `theatreAt`); the caller
//! passes the box and the pixel law. The map's zone line (`zoneLineOf`) is drawing, not ported.

use super::mask::{build_wild_mask, CellBox, MaskSpec, WildMask};
use super::zone::WILD_NEAR_PX;

/// `CYRODIIL_CELL_PX`: a cell's side, map pixels.
pub const CYRODIIL_CELL_PX: i64 = 4;
/// `CYRODIIL_MASK_STEP_ASKS`: pixel asks per step of the stepped build.
pub const CYRODIIL_MASK_STEP_ASKS: u32 = 16384;
/// `PROVINCE_WATER_REACH`: pixels a lake's banks are looked for.
pub const PROVINCE_WATER_REACH: u32 = 12;
/// `ZONE_LINE_STEP`.
pub const ZONE_LINE_STEP: u32 = 4096;

/// The mask's grid over a box of world pixels (`maskSteps`' lattice): origin and size in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CyrodiilGrid {
    pub ox: i64,
    pub oy: i64,
    pub width: usize,
    pub height: usize,
}

/// `maskSteps`' lattice: the box's corner floored to the cell, its size rounded up.
pub fn cyrodiil_grid(b: CellBox) -> CyrodiilGrid {
    let cell = CYRODIIL_CELL_PX;
    let ox = b.x0.div_euclid(cell) * cell;
    let oy = b.y0.div_euclid(cell) * cell;
    let width = (b.x1 + 1 - ox + cell - 1).div_euclid(cell).max(0) as usize;
    let height = (b.y1 + 1 - oy + cell - 1).div_euclid(cell).max(0) as usize;
    CyrodiilGrid { ox, oy, width, height }
}

/// `maskSteps` at once: Cyrodiil's mask over `bbox` (world pixels), `pixel_in(x, y)` the province's law (its theatre
/// or its inland water). `None` for no box, as the JS answers for a province not traced.
pub fn cyrodiil_mask_of(bbox: Option<CellBox>, pixel_in: &dyn Fn(i64, i64) -> bool) -> Option<WildMask> {
    let g = cyrodiil_grid(bbox?);
    Some(build_wild_mask(&MaskSpec {
        width: g.width,
        height: g.height,
        ox: g.ox,
        oy: g.oy,
        cell: CYRODIIL_CELL_PX,
        near_px: WILD_NEAR_PX,
        in_zone: None,
        pixel_in: Some(pixel_in),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_floors_past_the_bay() {
        // west and north of the Bay: negative pixels floor to the lattice too
        let g = cyrodiil_grid(CellBox { x0: -7, y0: -1, x1: 10, y1: 2 });
        assert_eq!(g, CyrodiilGrid { ox: -8, oy: -4, width: 5, height: 2 });
        let g = cyrodiil_grid(CellBox { x0: 1000, y0: 500, x1: 1003, y1: 503 });
        assert_eq!(g, CyrodiilGrid { ox: 1000, oy: 500, width: 1, height: 1 });
    }

    #[test]
    fn mask_of_a_square() {
        let law = |x: i64, y: i64| (2000..2016).contains(&x) && (-30..-14).contains(&y);
        let mk = cyrodiil_mask_of(Some(CellBox { x0: 1998, y0: -32, x1: 2017, y1: -13 }), &law).unwrap();
        assert!(super::super::mask::wild_inside(Some(&mk), 2000.0, -30.0));
        assert!(!super::super::mask::wild_inside(Some(&mk), 1999.0, -30.0));
        assert!(cyrodiil_mask_of(None, &law).is_none());
    }
}
