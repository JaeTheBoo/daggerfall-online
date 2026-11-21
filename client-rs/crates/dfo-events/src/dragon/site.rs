//! An omen's site (`src/systems/dragon/dragonSite.js`): the ground its cell holds, sorted by world pixel key, and the
//! one its seed picks. The scans of the Bay and of the theatres past it are the host's; this reads what they found.

use super::law::{dragon_cell_of, dragon_site_pick, pixel_centre_native, Omen, DRAGON_CELL_PX};

/// `src/world/worldWide/worldGrid.js`: the world's pixel grid's span either side of the Bay's corner, and its side.
const WORLD_PIXEL_SPAN: f64 = 8192.0;
const SIDE: f64 = 2.0 * WORLD_PIXEL_SPAN;
/// Bay pixel ids are MapsFile's `y * 1000 + x` (BAY-OWN: the Bay's own scan lists them so).
const BAY_ROW: f64 = 1000.0;
const BAY_W: f64 = 1000.0;
const BAY_H: f64 = 500.0;

/// `worldPixelKey`.
pub fn world_pixel_key(px: f64, py: f64) -> f64 {
    (py + WORLD_PIXEL_SPAN) * SIDE + (px + WORLD_PIXEL_SPAN)
}
/// `worldPixelOfKey`.
pub fn world_pixel_of_key(key: f64) -> (f64, f64) {
    ((key % SIDE) - WORLD_PIXEL_SPAN, (key / SIDE).floor() - WORLD_PIXEL_SPAN)
}
/// `src/world/tamriel/tamrielFrame.js inBay` (BAY-OWN: the Bay's own rectangle).
pub fn in_bay(x: f64, y: f64) -> bool {
    x >= 0.0 && y >= 0.0 && x < BAY_W && y < BAY_H
}

/// An omen's site: its watch, map pixel, native point and the town it lies near.
#[derive(Clone, Debug, PartialEq)]
pub struct DragonSite {
    pub w: f64,
    pub px: f64,
    pub py: f64,
    pub sx: f64,
    pub sz: f64,
    pub near: String,
}

/// What `dragonSiteOf` answers: a site, a scan not yet whole (ask again), or a cell with no ground.
#[derive(Clone, Debug, PartialEq)]
pub enum SiteAnswer {
    Site(DragonSite),
    NotYet,
    NoGround,
}

/// `dragonSiteOf`. `bay_ground` lists the Bay scan's ground as (Bay pixel id, its town's name), None while the scan is
/// not whole; `theatre_ground(x0, y0, side)` lists the theatres' ground in the cell as (world pixel key, town's name).
pub fn dragon_site_of(
    o: Omen,
    bay_ground: &mut dyn FnMut() -> Option<Vec<(f64, String)>>,
    theatre_ground: &mut dyn FnMut(f64, f64, f64) -> Option<Vec<(f64, String)>>,
) -> SiteAnswer {
    let c = dragon_cell_of(o);
    let (x0, y0, side) = (c.cx * DRAGON_CELL_PX, c.cy * DRAGON_CELL_PX, DRAGON_CELL_PX);
    let in_cell = |x: f64, y: f64| x >= x0 && y >= y0 && x < x0 + side && y < y0 + side;
    let mut ground: Vec<(f64, String)> = Vec::new();
    let on_bay = [(x0, y0), (x0 + side - 1.0, y0), (x0, y0 + side - 1.0), (x0 + side - 1.0, y0 + side - 1.0)]
        .map(|(x, y)| in_bay(x, y));
    if on_bay.iter().any(|b| *b) {
        let Some(scan) = bay_ground() else { return SiteAnswer::NotYet };
        for (id, name) in scan {
            let (x, y) = (id % BAY_ROW, (id / BAY_ROW).floor());
            if in_cell(x, y) {
                ground.push((world_pixel_key(x, y), name));
            }
        }
    }
    if ground.is_empty() && !on_bay.iter().all(|b| *b) {
        let Some(g) = theatre_ground(x0, y0, side) else { return SiteAnswer::NotYet };
        ground.extend(g);
    }
    if ground.is_empty() {
        return SiteAnswer::NoGround;
    }
    dfo_js::sort_by(&mut ground, |a, b| a.0 - b.0);
    let (k, near) = ground[(dragon_site_pick(o) as usize) % ground.len()].clone();
    let (px, py) = world_pixel_of_key(k);
    let (sx, sz) = pixel_centre_native(px, py);
    SiteAnswer::Site(DragonSite { w: o.w, px, py, sx, sz, near })
}
