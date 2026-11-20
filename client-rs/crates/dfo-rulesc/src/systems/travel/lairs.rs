//! src/systems/travel/travelLairs.js: the lairs past the Bay the Overworld marks - a few cells read a call, kept until what
//! stands the places changes - and the lair a pixel holds, laid out unstood. Also `lairCellOf` and `lairSite`
//! (src/world/tamrielDungeons.js), the lattice the lairs stand on.
//!
//! Full paths of the JS this module ports: `src/systems/travel/travelLairs.js`.

use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};

use crate::js::jsmath::hypot2;

/// The cells a call reads that no call has read before.
pub const TV_LAIR_READS: usize = 4;
/// The cell hash's salt.
pub const LAIR_SALT: f64 = 53447.0;
/// A cell's side, pixels.
pub const LAIR_CELL: f64 = 8.0;
/// The country grid's corner (src/world/tamrielCountry.js COUNTRY_GRID x0, y0) and size (2^13 wide, 4096 high).
const GRID_X0: f64 = 1024.0;
const GRID_Y0: f64 = 1024.0;
/// The cells' grid.
pub const LAIR_COLS: f64 = 8192.0 / LAIR_CELL;
pub const LAIR_ROWS: f64 = 4096.0 / LAIR_CELL;

/// `lairCellOf(px, py)`: the cell a pixel is in, -1 off the grid.
pub fn lair_cell_of(px: f64, py: f64) -> f64 {
    let (x, y) = (px + GRID_X0, py + GRID_Y0);
    if x.fract() != 0.0
        || y.fract() != 0.0
        || x < 0.0
        || y < 0.0
        || x >= LAIR_COLS * LAIR_CELL
        || y >= LAIR_ROWS * LAIR_CELL
    {
        return -1.0;
    }
    (y / LAIR_CELL).floor() * LAIR_COLS + (x / LAIR_CELL).floor()
}

/// `lairSite(c)`: the one pixel of a cell a dungeon may stand on.
pub fn lair_site(c: f64) -> (f64, f64) {
    let (cx, cy) = (c % LAIR_COLS, (c / LAIR_COLS).floor());
    let h = dfo_society::lw_seed::hash32(&[LAIR_SALT, cx, cy, 1.0]);
    (cx * LAIR_CELL + f64::from(h % 8) - GRID_X0, cy * LAIR_CELL + f64::from((h >> 3) % 8) - GRID_Y0)
}

/// A lair the places host answers: `{ mapId, name, px, py, type }` (kept whole as the host gives it).
pub type LairRow = Value;

/// What the places host answers for the lairs.
pub trait LairHost {
    /// Its lair on a cell's site, or none.
    fn lair_at(&mut self, px: f64, py: f64) -> Option<LairRow>;
    /// That lair laid out unstood.
    fn clone_at(&mut self, px: f64, py: f64) -> Option<Value>;
    /// The politic map's region.
    fn region_at(&mut self, px: f64, py: f64) -> f64;
    /// The stamp of what stands the places.
    fn version(&mut self) -> String;
}

/// `createTravelLairs`: the cells read so far, the lairs laid out, and the generation what was built on them reads.
#[derive(Clone, Debug, Default)]
pub struct TravelLairs {
    ver: Option<String>,
    pub gen: u64,
    cells: HashMap<i64, Option<LairRow>>,
    laid: HashMap<(i64, i64), Option<Value>>,
    pub reads: usize,
}

impl TravelLairs {
    /// A fresh reader reading at most `reads` new cells a call.
    pub fn new(reads: usize) -> Self {
        TravelLairs { reads, ..Default::default() }
    }

    fn fresh(&mut self, host: &mut dyn LairHost) {
        let v = host.version();
        if self.ver.as_deref() != Some(v.as_str()) {
            self.ver = Some(v);
            self.cells.clear();
            self.laid.clear();
            self.gen += 1;
        }
    }

    /// `rowsNear(at, range, budget)`: the lairs within `range` whose cell's site lies past the Bay, nearest first, as
    /// `{ x, y, row: { mapID, regionIndex, locationType }, lair }`, of the cells read so far (at most `budget` new).
    pub fn rows_near(
        &mut self,
        host: &mut dyn LairHost,
        at: (f64, f64),
        range: f64,
        budget: Option<usize>,
    ) -> Vec<Value> {
        self.fresh(host);
        let budget = budget.unwrap_or(self.reads);
        let r = range.ceil();
        let mut seen = HashSet::new();
        let mut near = Vec::new();
        if r.is_finite() {
            let mut y = at.1 - r;
            while y <= at.1 + r {
                let mut x = at.0 - r;
                while x <= at.0 + r {
                    let c = lair_cell_of(x, y);
                    if c >= 0.0 && seen.insert(c as i64) {
                        let s = lair_site(c);
                        let d = hypot2(s.0 - at.0, s.1 - at.1);
                        // BAY-OWN: inBay - the Bay's own places are its table's, never a lair's
                        let in_bay = (0.0..1000.0).contains(&s.0) && (0.0..500.0).contains(&s.1);
                        if d <= range && !in_bay {
                            near.push((c, s, d));
                        }
                    }
                    x += 1.0;
                }
                y += 1.0;
            }
        }
        dfo_js::sort_by(&mut near, |a, b| {
            (a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal).then(a.0.total_cmp(&b.0))) as i8 as f64
        });
        let (mut read, mut owed) = (0, false);
        let mut out = Vec::new();
        for (c, s, _) in near {
            let key = c as i64;
            if let std::collections::hash_map::Entry::Vacant(e) = self.cells.entry(key) {
                if read >= budget {
                    owed = true;
                    continue;
                }
                read += 1;
                e.insert(host.lair_at(s.0, s.1));
            }
            if let Some(Some(row)) = self.cells.get(&key) {
                let (px, py) = (crate::js::to_number(row.get("px")), crate::js::to_number(row.get("py")));
                let region = host.region_at(px, py);
                out.push(json!({
                    "x": row.get("px"), "y": row.get("py"),
                    "row": { "mapID": row.get("mapId"), "regionIndex": crate::js::number(region),
                             "locationType": row.get("type") },
                    "lair": row,
                }));
            }
        }
        if owed {
            self.gen += 1;
        }
        out
    }

    /// `lairPlaceAt(x, y)`: the lair a pixel past the Bay holds, laid out and never stood, or none.
    pub fn lair_place_at(&mut self, host: &mut dyn LairHost, x: f64, y: f64) -> Option<Value> {
        self.fresh(host);
        let key = (x as i64, y as i64);
        if let std::collections::hash_map::Entry::Vacant(e) = self.laid.entry(key) {
            e.insert(if host.lair_at(x, y).is_some() { host.clone_at(x, y) } else { None });
        }
        self.laid.get(&key).cloned().flatten()
    }
}
