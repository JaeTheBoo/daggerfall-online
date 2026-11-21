//! A raided town's streets (src/scenes/raidSitesHost.js): the streets off a town's walk grid where its living town names
//! none (`gridStreets`), the street a point stands on (`streetCellAt`), a side's edge cell (`streetEdgeCell`, where the
//! refugees' way starts) and whether a raid's monster can walk to the player or its leader (`createRaidSites`'
//! `reachable`). The components are dfo-society's (`lw_places::street_net`); a living town's own net, square and exits
//! (`places.js`) are handed in as `Streets` the same way.
//!
//! Left to the host: the town found at a scene point (`townAt`, `townAtPixel`), the way's path (`findTownPath`,
//! dfo-society's `lw_town_paths`), and standing the bearer and the refugees (the street's pools).

use dfo_motor::jsmath::floor;
use dfo_society::lw_places::{street_net, Nav};

/// The least a component holds to be the town's streets where its living town names none (cells).
pub const RAID_STREETS_MIN: usize = 400;
/// How far round a player's feet (cells) its street is sought.
pub const RAID_REACH_RING: i64 = 4;
/// The walk grid's cell (m).
pub const NAV_CELL: f64 = 1.6;

/// A town's streets: each cell's component label (0 none), the streets' label and its square's cell.
#[derive(Clone, Debug, PartialEq)]
pub struct Streets {
    pub label: Vec<i32>,
    pub id: i32,
    pub square: [i64; 2],
}

/// `streetCellAt(nav, label, local, ring)`: the street label nearest a location-frame point within `ring` cells (0 none).
pub fn street_cell_at(width: usize, height: usize, label: &[i32], local: [f64; 2], ring: i64) -> i32 {
    let (w, h) = (width as i64, height as i64);
    let (gx, gy) = (floor(local[0] / NAV_CELL), floor(local[1] / NAV_CELL));
    // a point off any grid (NaN, or past i64) finds no cell
    if !(gx.is_finite() && gy.is_finite()) || gx.abs() > 1e12 || gy.abs() > 1e12 {
        return 0;
    }
    let (gx, gy) = (gx as i64, gy as i64);
    for r in 0..=ring {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (gx + dx, gy + dy);
                if dx.abs().max(dy.abs()) != r || x < 0 || y < 0 || x >= w || y >= h {
                    continue;
                }
                let l = label[(y * w + x) as usize];
                if l != 0 {
                    return l;
                }
            }
        }
    }
    0
}

/// `gridStreets(nav)`: the component of the cell nearest the grid's middle that holds RAID_STREETS_MIN cells (or the
/// largest's whole, a smaller town), that cell its square; None for a grid with no walkable cell.
pub fn grid_streets(nav: &Nav) -> Option<Streets> {
    let label = street_net(nav).label;
    let mut size = std::collections::HashMap::new();
    for &l in label.iter().filter(|&&l| l != 0) {
        *size.entry(l).or_insert(0usize) += 1;
    }
    let biggest = size.values().copied().max().unwrap_or(0);
    let least = RAID_STREETS_MIN.min(biggest);
    let (w, h) = (nav.width as i64, nav.height as i64);
    let (mx, my) = (w / 2, h / 2);
    if biggest == 0 {
        return None;
    }
    for r in 0..w.max(h) {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (mx + dx, my + dy);
                if dx.abs().max(dy.abs()) != r || x < 0 || y < 0 || x >= w || y >= h {
                    continue;
                }
                let id = label[(y * w + x) as usize];
                if id != 0 && size[&id] >= least {
                    return Some(Streets { label, id, square: [x, y] });
                }
            }
        }
    }
    None
}

/// `streetEdgeCell(nav, label, id, side)`: the street cell nearest the middle of side `side` (0 north - the far rows -
/// then east, south, west), on the line nearest that edge holding one.
pub fn street_edge_cell(width: usize, height: usize, label: &[i32], id: i32, side: i32) -> Option<[i64; 2]> {
    let (w, h) = (width as i64, height as i64);
    let k = side.rem_euclid(4);
    let rows = k == 0 || k == 2;
    let (lines, along) = if rows { (h, w) } else { (w, h) };
    let half = along as f64 / 2.0;
    for n in 0..lines {
        let i = match k {
            0 => h - 1 - n,
            1 => w - 1 - n,
            _ => n,
        };
        let (mut best, mut best_mid) = (None, f64::INFINITY);
        for j in 0..along {
            let (x, y) = if rows { (j, i) } else { (i, j) };
            if label[(y * w + x) as usize] != id {
                continue;
            }
            let mid = (j as f64 - half).abs();
            if mid < best_mid {
                best_mid = mid;
                best = Some([x, y]);
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// `reachable(spot, from)`: can a raid's monster at a point walk to `from`? `spot_local` the point in its town's frame
/// (None off any town's grid: it can), `streets` that town's (None: it can), `from_local` `from` in the same town's
/// frame (None when `from` is in no town or another). Its cell must be a street on `from`'s streets, else the town's.
pub fn reachable(
    width: usize,
    height: usize,
    streets: Option<&Streets>,
    spot_local: Option<[f64; 2]>,
    from_local: Option<[f64; 2]>,
) -> bool {
    let (Some(local), Some(s)) = (spot_local, streets) else { return true };
    let cell = street_cell_at(width, height, &s.label, local, 0);
    if cell == 0 {
        return false;
    }
    let goal = from_local.map_or(0, |f| street_cell_at(width, height, &s.label, f, RAID_REACH_RING));
    cell == if goal != 0 { goal } else { s.id }
}

/// The walk grid read as dfo-society's `Nav` from its weights (a cell walks with weight over 0).
pub fn nav_of(width: usize, height: usize, weight_at: impl Fn(i64, i64) -> f64) -> Nav {
    let walk = (0..width * height).map(|i| weight_at((i % width) as i64, (i / width) as i64) > 0.0).collect();
    Nav { width, height, walk }
}
