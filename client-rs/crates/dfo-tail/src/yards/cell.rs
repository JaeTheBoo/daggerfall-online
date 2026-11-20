//! `src/net/yardCellLaw.js`: a town's yards kept one RMB block (a cell) at a time - the law the account service and
//! the client's yard sync both read. With the sync's timings (`src/scenes/yardCellSync.js`) and the draw range
//! (`src/net/yardRange.js`).

use serde_json::Value;

use crate::decor::val::{fin, safe_int};
use crate::decor::DECOR_YARD_CAP;

/// `src/net/homeLaw.js` HOME_TOWN_BLOCKS_MAX and HOME_KEY_MAX (BUILDING_KEY_0, 1 << 24).
pub const HOME_TOWN_BLOCKS_MAX: f64 = 64.0;
pub const HOME_KEY_MAX: f64 = 16_777_216.0;

/// `yardCellOf(buildingKey)`: the cell a building's yard is kept in.
pub fn yard_cell_of(building_key: f64) -> f64 {
    (building_key / 256.0).floor()
}
/// The widest cell a building key can name.
pub const YARD_CELL_MAX: f64 = 65_536.0;
/// `yardCellOk(cell)`.
pub fn yard_cell_ok(cell: Option<&Value>) -> bool {
    safe_int(cell).is_some_and(|c| (0.0..=YARD_CELL_MAX).contains(&c))
}
/// `yardCellKeys(cell)`: the building keys of one cell, inclusive.
pub fn yard_cell_keys(cell: f64) -> [f64; 2] {
    let first = cell * 256.0;
    [first, first + 255.0]
}
/// The most cells one request may ask: a whole town and BUILDING_KEY_0's cell.
pub const YARD_CELLS_ASK_MAX: usize = 65;
/// The most yard pieces one cell can hold by the key's law (the read's bound).
pub const YARD_CELL_PIECES_MAX: f64 = 256.0 * DECOR_YARD_CAP;

/// A request for cells: the town, and each cell asked with the version the asker holds (nearest first).
#[derive(Debug, Clone, PartialEq)]
pub struct YardCellAsk {
    pub map_id: f64,
    pub cells: Vec<(f64, f64)>,
}
/// `yardCellAskOf(raw)`: the request as the service takes it, or None.
pub fn yard_cell_ask_of(raw: Option<&Value>) -> Option<YardCellAsk> {
    let o = raw?.as_object()?;
    let map_id = safe_int(o.get("mapId")).filter(|m| *m > 0.0 && *m <= 4_294_967_295.0)?;
    let list = o.get("cells")?.as_array().filter(|c| !c.is_empty() && c.len() <= YARD_CELLS_ASK_MAX)?;
    let mut cells: Vec<(f64, f64)> = Vec::with_capacity(list.len());
    for entry in list {
        let e = entry.as_array().filter(|e| e.len() == 2)?;
        if !yard_cell_ok(e.first()) {
            return None;
        }
        let ver = safe_int(e.get(1)).filter(|v| *v >= 0.0)?;
        let cell = fin(e.first())?;
        if cells.iter().any(|(c, _)| *c == cell) {
            return None;
        }
        cells.push((cell, ver));
    }
    Some(YardCellAsk { map_id, cells })
}

/// `YARD_DRAW_M`: how far from the eye a yard's pieces are drawn (a stranger's at most, one's own always).
pub const YARD_DRAW_M: f64 = 300.0;
/// `YARD_RANGE_TIERS`: the Other players card's choices (0: no stranger's yard stands).
pub const YARD_RANGE_TIERS: [f64; 4] = [0.0, 75.0, 150.0, YARD_DRAW_M];
pub const YARD_RANGE_DEFAULT: f64 = YARD_DRAW_M;
/// `yardRangeOf(v)`: a stored choice's range - one of the tiers (the value itself), else the default.
pub fn yard_range_of(v: Option<&Value>) -> f64 {
    match fin(v) {
        Some(x) if YARD_RANGE_TIERS.contains(&x) => x,
        _ => YARD_RANGE_DEFAULT,
    }
}

/// `src/scenes/yardCellSync.js`'s timings.
pub const YARD_TOWN_TTL_MS: f64 = 60_000.0;
pub const YARD_SLOW_POLL_MS: f64 = 300_000.0;
pub const YARD_SLOW_POLL_MAX_MS: f64 = 1_200_000.0;
pub const YARD_PUSH_WAIT_MS: f64 = 2_000.0;
pub const YARD_PUSH_RETRY_MS: f64 = 15_000.0;
pub const YARD_PUSH_TRIES: f64 = 3.0;
pub const YARD_RETRY_MS: f64 = 10_000.0;
pub const YARD_RETRY_MAX_MS: f64 = 300_000.0;
pub const YARD_WRITE_HOLD_MS: f64 = 60_000.0;
pub const YARD_ASK_M: f64 = YARD_DRAW_M + 200.0;
pub const YARD_KEEP_MARGIN_M: f64 = 100.0;
/// `yardRetryMs(n)`: the wait before the `n`th retry, doubling to its most.
pub fn yard_retry_ms(n: f64) -> f64 {
    let e = dfo_motor::jsmath::max(0.0, n - 1.0);
    let pow = if e.fract() == 0.0 && e < 1100.0 { 2f64.powi(e as i32) } else { 2f64.powf(e) };
    dfo_motor::jsmath::min(YARD_RETRY_MAX_MS, YARD_RETRY_MS * pow)
}
