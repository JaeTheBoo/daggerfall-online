//! A capital slice's walkers kept off its works (src/world/capitalWalks.js): each capital's rects (Alinor's bridge
//! abutments, dfo-scene `makers::alinor`), closed on the slice's navgrid in the location's frame.

use dfo_scene::makers::alinor::abutments;
use dfo_scene::makers::town_fabric::NAV_CELL;
use dfo_scene::places::CAPITALS;
use dfo_worldrules::spawned::BLOCK_M;

/// src/world/tamrielCapitals.js CAPITALS' anchors (the capital's own block in its plan, x and y), by CAPITALS' order.
pub const CAPITAL_ANCHORS: [[f64; 2]; 7] =
    [[100.0, 100.0], [2.0, 3.0], [4.0, 4.0], [4.0, 2.0], [4.0, 4.0], [4.0, 3.0], [4.0, 3.0]];

/// capitalWalkShut: a capital's rects ([x0, z0, x1, z1], its anchor's metres, z south) its walkers keep off.
pub fn capital_walk_shut(key: &str) -> Vec<[f64; 4]> {
    if key == "alinor" {
        abutments()
    } else {
        Vec::new()
    }
}

/// carveCapitalWalks: close capital `k`'s slice `s` (its centre where none) walkers' cells under its works on `grid`
/// (`width` x `height` cells); `ext_height` the slice's exterior height in blocks (8 where none). Answers how many
/// cells it closed.
pub fn carve_capital_walks(
    grid: &mut [u8],
    width: usize,
    height: usize,
    k: Option<usize>,
    s: Option<f64>,
    ext_height: Option<f64>,
) -> usize {
    let Some(i) = k.filter(|i| *i < CAPITALS.len()) else { return 0 };
    let cap = &CAPITALS[i];
    let rects = capital_walk_shut(cap.key);
    if rects.is_empty() {
        return 0;
    }
    let d = &cap.dims;
    let w = f64::from(d.w);
    let s = s.unwrap_or(f64::from(d.my * d.w + d.mx));
    let h = ext_height.unwrap_or(8.0);
    let anchor = CAPITAL_ANCHORS[i];
    let ox = (anchor[0] - (s % w) * 8.0) * BLOCK_M;
    let oz = ((s / w).floor() * 8.0 + h - anchor[1]) * BLOCK_M;
    // a rect's edge on a cell's line closes no cell past it
    let lo = |v: f64| (v / NAV_CELL + 1e-6).floor() as i64;
    let hi = |v: f64| (v / NAV_CELL - 1e-6).ceil() as i64;
    let mut n = 0;
    for [x0, z0, x1, z1] in rects {
        for gy in lo(oz - z1)..hi(oz - z0) {
            for gx in lo(x0 + ox)..hi(x1 + ox) {
                if gx < 0 || gy < 0 || gx as usize >= width || gy as usize >= height {
                    continue;
                }
                let c = &mut grid[gy as usize * width + gx as usize];
                if *c != 0 {
                    *c = 0;
                    n += 1;
                }
            }
        }
    }
    n
}
