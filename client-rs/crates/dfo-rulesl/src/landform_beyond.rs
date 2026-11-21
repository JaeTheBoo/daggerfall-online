//! The landform sites past the Bay (src/world/landforms.js `landformSitesBeyond`): every place past the Bay every client
//! stands alike (world/pastBayRows.js pastBaySites), keyed by its world pixel key, its footprint rect packed a byte a
//! side (terrainTiles.js `locationFootprintRect`, biased by SITE_BIAS) - the second site table the terrain kernel levels
//! a town's ground by. Never a Bay pixel, nor one within a site's reach of the Bay. The kernel's use of the table, and
//! the rebuild when it moves (src/scenes/landformSitesHost.js), are dfo-terrain's and dfo-hosts' (`land::landform_sites`).

use std::collections::BTreeMap;

use dfo_intent::world_pixel_key;
use dfo_terrain::continent::bay_edge_distance;
use dfo_terrain::in_world_grid;

/// A site's bias in the packed rect.
pub const SITE_BIAS: i32 = 16;
/// How far a site moves the ground, pixels.
pub const SITE_REACH_PIXELS: i32 = 2;
const RMB_TILES_PER_BLOCK: i32 = 16;
const RMB_TILES_PER_TERRAIN: i32 = 128;

/// A place as the table reads it: its pixel, its exterior's blocks across and down and its first block's name, and
/// whether it is a city (a wider clearance). `exterior` false for a place with no exterior or no map table row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteRow<'a> {
    pub px: i32,
    pub py: i32,
    pub exterior: bool,
    pub width: i32,
    pub height: i32,
    pub first_block: &'a str,
    pub town_city: bool,
}

/// `locationFootprintRect`: [x_min, x_max, y_min, y_max] in the pixel's tiles.
pub fn footprint_rect(r: &SiteRow) -> [i32; 4] {
    let (ox, oy) = if r.width == 1 && r.height == 1 && r.first_block.starts_with("CUST") {
        (72, 55)
    } else {
        (
            (RMB_TILES_PER_TERRAIN - r.width * RMB_TILES_PER_BLOCK) / 2,
            (RMB_TILES_PER_TERRAIN - r.height * RMB_TILES_PER_BLOCK) / 2,
        )
    };
    let c = if r.town_city { 3 } else { 2 };
    [ox - c, ox + r.width * RMB_TILES_PER_BLOCK - 1 + c, oy - c, oy + r.height * RMB_TILES_PER_BLOCK - 1 + c]
}

/// `landformSitesBeyond(rows)`: world pixel key to the packed rect (a later row on the same pixel wins, as a Map set).
pub fn landform_sites_beyond<'a>(rows: impl IntoIterator<Item = SiteRow<'a>>) -> BTreeMap<u32, u32> {
    let b = |v: i32| (v + SITE_BIAS).clamp(1, 255) as u32;
    let mut out = BTreeMap::new();
    for r in rows {
        if !r.exterior || !in_world_grid(r.px, r.py) || bay_edge_distance(r.px, r.py) <= SITE_REACH_PIXELS {
            continue;
        }
        let [x0, x1, y0, y1] = footprint_rect(&r);
        out.insert(world_pixel_key(r.px, r.py), b(x0) | (b(x1) << 8) | (b(y0) << 16) | (b(y1) << 24));
    }
    out
}
