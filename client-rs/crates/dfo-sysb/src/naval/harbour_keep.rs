//! A harbour town's keep, the water no ship may stand on (src/systems/naval/harbourKeep.js): a walled town's raster off
//! its wall line, and a capital's walls as a keep reads them. The capitals' own measures (`CAPITAL_WALLS`'
//! values, `CAPITAL_KEEPS`, `harbourKeep`'s choice) read the capitals' plans, which only the scene crates port.

use dfo_motor::jsmath::{ceil, floor, hypot2, max, min};

/// A block's side (m): spawnedDungeons.js BLOCK_M.
pub const BLOCK_M: f64 = 102.4;
pub const KEEP_SPARE: f64 = 1.0;
pub const TOWN_WALL_KEEP: f64 = 4.8 * std::f64::consts::SQRT_2 + KEEP_SPARE;
pub const TOWN_KEEP_CELL: f64 = 1.6;
pub const TOWN_KEEP_MARGIN: f64 = 2.0 * BLOCK_M;

/// A capital's walls as a keep reads them (`wallsOf`): `x0` west, `x1` east, `z0` north, `z1` south, the band each
/// side, and whether the south side lies open to the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapitalWalls {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub band: f64,
    pub open_south: bool,
}

/// `wallsOf`: the walls from their lines, thickness and a tower's half extent.
pub fn walls_of(
    west: f64,
    east: f64,
    north: f64,
    south: f64,
    thick: f64,
    tower: f64,
    open_south: bool,
) -> CapitalWalls {
    CapitalWalls { x0: west, x1: east, z0: north, z1: south, band: max(thick / 2.0, tower) + KEEP_SPARE, open_south }
}

/// `inCapitalWalls`: inside a capital's walls, or on them.
pub fn in_capital_walls(k: &CapitalWalls, dx: f64, dz: f64) -> bool {
    let b = k.band;
    if dx < k.x0 - b || dx > k.x1 + b || dz < k.z0 - b {
        return false;
    }
    if dz <= if k.open_south { k.z1 } else { k.z1 + b } {
        return true;
    }
    k.open_south && (hypot2(dx - k.x0, dz - k.z1) <= b || hypot2(dx - k.x1, dz - k.z1) <= b)
}

fn seg_distance(x: f64, z: f64, a: [f64; 2], b: [f64; 2]) -> f64 {
    let (ux, uz) = (b[0] - a[0], b[1] - a[1]);
    let l = ux * ux + uz * uz;
    let t = if l > 0.0 { max(0.0, min(1.0, ((x - a[0]) * ux + (z - a[1]) * uz) / l)) } else { 0.0 };
    hypot2(x - a[0] - ux * t, z - a[1] - uz * t)
}

/// A walled town's keep raster: `w` by `h` cells, 1 kept.
#[derive(Clone, Debug, PartialEq)]
pub struct KeepField {
    pub cells: Vec<u8>,
    pub w: usize,
    pub h: usize,
}

/// `townKeepField`: inside the wall's line or within TOWN_WALL_KEEP of it, over a town `w` by `h` blocks (metres off
/// its grid's south-west corner, z north).
pub fn town_keep_field(line: &[[f64; 2]], w: f64, h: f64) -> KeepField {
    let (c, m) = (TOWN_KEEP_CELL, TOWN_KEEP_MARGIN);
    let cols = ceil((w * BLOCK_M + 2.0 * m) / c).max(0.0) as usize;
    let rows = ceil((h * BLOCK_M + 2.0 * m) / c).max(0.0) as usize;
    // a town past any real size (the JS throws a RangeError) gets an empty field
    let (cols, rows) = if cols.checked_mul(rows).is_some_and(|n| n <= 1 << 28) { (cols, rows) } else { (0, 0) };
    let mut cells = vec![0u8; cols * rows];
    let n = line.len();
    let pairs = || (0..n).map(move |i| (line[(i + n - 1) % n], line[i]));
    for j in 0..rows {
        let z = -m + (j as f64 + 0.5) * c;
        let mut xs: Vec<f64> = pairs()
            .filter(|(p, q)| (p[1] > z) != (q[1] > z))
            .map(|(p, q)| p[0] + (z - p[1]) * (q[0] - p[0]) / (q[1] - p[1]))
            .collect();
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for q in xs.chunks_exact(2) {
            let i0 = max(0.0, ceil((q[0] + m) / c - 0.5));
            let i1 = min(cols as f64 - 1.0, floor((q[1] + m) / c - 0.5));
            let mut i = i0;
            while i <= i1 {
                cells[j * cols + i as usize] = 1;
                i += 1.0;
            }
        }
    }
    let r = ceil(TOWN_WALL_KEEP / c) + 1.0;
    for (a, b) in pairs() {
        let gx0 = max(0.0, floor((min(a[0], b[0]) + m) / c) - r);
        let gx1 = min(cols as f64 - 1.0, floor((max(a[0], b[0]) + m) / c) + r);
        let gz0 = max(0.0, floor((min(a[1], b[1]) + m) / c) - r);
        let gz1 = min(rows as f64 - 1.0, floor((max(a[1], b[1]) + m) / c) + r);
        let mut gz = gz0;
        while gz <= gz1 {
            let mut gx = gx0;
            while gx <= gx1 {
                let at = gz as usize * cols + gx as usize;
                if cells[at] == 0 && seg_distance(-m + (gx + 0.5) * c, -m + (gz + 0.5) * c, a, b) <= TOWN_WALL_KEEP {
                    cells[at] = 1;
                }
                gx += 1.0;
            }
            gz += 1.0;
        }
    }
    KeepField { cells, w: cols, h: rows }
}

/// `townKeep`'s ask: whether scene point `(x, z)` lies kept, the field laid off the footprint's south-west corner
/// (`min_x`, `min_z`).
pub fn town_kept(f: &KeepField, min_x: f64, min_z: f64, x: f64, z: f64) -> bool {
    let i = floor((x - min_x + TOWN_KEEP_MARGIN) / TOWN_KEEP_CELL);
    let j = floor((z - min_z + TOWN_KEEP_MARGIN) / TOWN_KEEP_CELL);
    i >= 0.0 && j >= 0.0 && i < f.w as f64 && j < f.h as f64 && f.cells[j as usize * f.w + i as usize] == 1
}
