//! The automap's model of a dungeon (`src/systems/automap/automapModel.js`, DFU's Automap.cs): its models' boxes in
//! DFU's walk order, which model a point stands on, and the three groups the map draws (visited this run, revealed
//! before, never found). Drawing is the render thread's; this is the data.

use std::collections::{HashMap, HashSet};

/// The skin on a point-in-box test: a probe's hit point sits on a surface.
pub const AABB_TOLERANCE: f64 = 0.05;
/// The hash grid's cell, world units.
pub const GRID_CELL: f64 = 4.0;
/// A box spanning more cells than this is always scanned instead of indexed.
pub const MAX_CELLS_PER_ROW: f64 = 512.0;
/// DFU's world scale (src/world/meshReader.js `GLOBAL_SCALE`).
pub const GLOBAL_SCALE: f64 = 0.025;
/// A block's two elements, in RDBLayout's order, and a building interior's.
pub const ELEMENT_NAMES: [&str; 2] = ["Models", "Action Models"];
pub const INTERIOR_ELEMENT_NAMES: [&str; 2] = ["Models", "Doors"];

/// `automapWaterLevel(native)`: a block's water level in world Y; `None` for a dry block (10000).
pub fn automap_water_level(native: Option<f64>) -> Option<f64> {
    native.filter(|&w| w != 10000.0).map(|w| -w * GLOBAL_SCALE)
}

/// An axis-aligned box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Aabb {
    /// `normalizeAabb`'s flat six: min then max; `None` for a non-finite value.
    pub fn from_six(a: [f64; 6]) -> Option<Aabb> {
        a.iter().all(|v| v.is_finite()).then_some(Aabb { min: [a[0], a[1], a[2]], max: [a[3], a[4], a[5]] })
    }

    /// `aabbContains(aabb, p, tol)`: the point inside the box grown by `tol`.
    pub fn contains(&self, p: [f64; 3], tol: f64) -> bool {
        (0..3).all(|i| p[i] >= self.min[i] - tol && p[i] <= self.max[i] + tol)
    }

    fn volume(&self) -> f64 {
        (self.max[0] - self.min[0]) * (self.max[1] - self.min[1]) * (self.max[2] - self.min[2])
    }
}

/// A model the host draws, as the automap reads it (the identity fields default to -1 and empty).
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub key: String,
    pub aabb: Aabb,
    pub block_index: i64,
    /// `''` when the host names none.
    pub block_name: String,
    pub element_index: i64,
    pub model_index: i64,
    pub water_level: Option<f64>,
}

/// What the player has found of a dungeon: every model ever revealed, and those visited this run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Discovery {
    pub revealed: HashSet<String>,
    pub visited_this_run: HashSet<String>,
}

/// `buildAutomapModel`: the rows in DFU's walk order (block, element, model; first given first among equals).
#[derive(Clone, Debug, Default)]
pub struct AutomapModel {
    pub rows: Vec<Entry>,
    /// Each block's name, by block index (`None` for a hole).
    pub block_names: Vec<Option<String>>,
    grid: HashMap<(i64, i64, i64), Vec<usize>>,
    oversize: Vec<usize>,
}

fn cell(v: f64) -> i64 {
    (v / GRID_CELL).floor() as i64
}

impl AutomapModel {
    pub fn new(entries: Vec<Entry>) -> AutomapModel {
        let mut rows = entries;
        rows.sort_by_key(|r| (r.block_index, r.element_index, r.model_index));
        let mut grid: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
        let mut oversize = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let (lo, hi) = (row.aabb.min, row.aabb.max);
            let a: Vec<i64> = (0..3).map(|k| cell(lo[k] - AABB_TOLERANCE)).collect();
            let b: Vec<i64> = (0..3).map(|k| cell(hi[k] + AABB_TOLERANCE)).collect();
            // in f64: a huge box's cells saturate as i64, and their difference would overflow
            let span = (0..3)
                .map(|k| {
                    ((hi[k] + AABB_TOLERANCE) / GRID_CELL).floor() - ((lo[k] - AABB_TOLERANCE) / GRID_CELL).floor()
                        + 1.0
                })
                .product::<f64>();
            if span > MAX_CELLS_PER_ROW {
                oversize.push(i);
                continue;
            }
            for gx in a[0]..=b[0] {
                for gy in a[1]..=b[1] {
                    for gz in a[2]..=b[2] {
                        grid.entry((gx, gy, gz)).or_default().push(i);
                    }
                }
            }
        }
        let mut block_names: Vec<Option<String>> = Vec::new();
        for row in &rows {
            let Ok(b) = usize::try_from(row.block_index) else { continue };
            if block_names.len() <= b {
                block_names.resize(b + 1, None);
            }
            if block_names[b].is_none() {
                block_names[b] = Some(row.block_name.clone());
            }
        }
        AutomapModel { rows, block_names, grid, oversize }
    }

    /// The first row of a key.
    pub fn by_key(&self, key: &str) -> Option<&Entry> {
        self.rows.iter().find(|r| r.key == key)
    }

    /// `queryPoint(p, tol)`: every row whose box, grown by `tol`, holds the point: the point's cell first, then the
    /// always-scanned.
    pub fn query_point(&self, p: [f64; 3], tol: f64) -> Vec<&Entry> {
        let near = self.grid.get(&(cell(p[0]), cell(p[1]), cell(p[2])));
        near.into_iter()
            .flatten()
            .chain(self.oversize.iter())
            .map(|&i| &self.rows[i])
            .filter(|r| r.aabb.contains(p, tol))
            .collect()
    }

    /// `resolveAt(p, tol)`: the tightest box holding the point; the walk order breaks a tie.
    pub fn resolve_at(&self, p: [f64; 3], tol: f64) -> Option<&Entry> {
        let mut best = None;
        let mut best_vol = f64::INFINITY;
        for row in self.query_point(p, tol) {
            let v = row.aabb.volume();
            if v < best_vol {
                best = Some(row);
                best_vol = v;
            }
        }
        best
    }

    /// `partition(rec)`: (visited this run, revealed before, never found), a total and disjoint cover.
    pub fn partition(&self, rec: &Discovery) -> (Vec<&Entry>, Vec<&Entry>, Vec<&Entry>) {
        let (mut visited, mut revealed, mut undiscovered) = (Vec::new(), Vec::new(), Vec::new());
        for row in &self.rows {
            if !rec.revealed.contains(&row.key) {
                undiscovered.push(row);
            } else if rec.visited_this_run.contains(&row.key) {
                visited.push(row);
            } else {
                revealed.push(row);
            }
        }
        (visited, revealed, undiscovered)
    }

    /// `exploredPercentage(rec)`: the rows revealed over all of them, whole per cent.
    pub fn explored_percentage(&self, rec: &Discovery) -> f64 {
        if self.rows.is_empty() {
            return 0.0;
        }
        let n = self.rows.iter().filter(|r| rec.revealed.contains(&r.key)).count() as f64;
        ((n / self.rows.len() as f64) * 100.0).floor()
    }

    /// `restoreMatchesLayout(model, saved)`: whether a saved discovery's block names match this layout; a save that
    /// kept no names matches.
    pub fn restore_matches_layout(&self, saved: Option<&[Option<String>]>) -> bool {
        let Some(saved) = saved else { return true };
        saved.len() == self.block_names.len() && self.block_names.iter().zip(saved).all(|(a, b)| a == b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_huge_box_is_scanned_not_indexed() {
        let aabb = Aabb::from_six([-1e300, 0.0, 0.0, 1e300, 1.0, 1.0]).unwrap();
        let e = Entry {
            key: "k".into(),
            aabb,
            block_index: 0,
            block_name: String::new(),
            element_index: 0,
            model_index: 0,
            water_level: None,
        };
        let m = AutomapModel::new(vec![e]);
        assert_eq!(m.query_point([5.0, 0.5, 0.5], AABB_TOLERANCE).len(), 1);
    }
}
