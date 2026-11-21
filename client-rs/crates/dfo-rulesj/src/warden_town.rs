//! The town a watch keeps under a scene point (src/scenes/wagon/wagonWardenHost.js wardenTownIn): the built pixel the
//! point stands on, and its town's walk grid where the point is inside it. The watch's book and throws are
//! dfo-trades `wagon::warden`'s.

/// The walk grid's cell, metres (src/world/city/cityNavigation.js NAV_CELL).
pub const NAV_CELL: f64 = 1.6;

/// A built pixel as the streaming host keeps it: its map pixel, the town a watch keeps there (None: no watch), the
/// location's origin in the pixel and its walk grid's size in cells.
#[derive(Clone, Debug, PartialEq)]
pub struct BuiltPixel {
    pub px: i64,
    pub py: i64,
    pub town: Option<f64>,
    pub loc_origin: Option<[f64; 3]>,
    pub nav: Option<(usize, usize)>,
}

/// What stands under the point.
#[derive(Clone, Debug, PartialEq)]
pub enum WardenTown {
    /// nothing is built there (the JS's undefined)
    Unbuilt,
    /// built ground no watch keeps, or past the town's grid (null)
    NoWatch,
    /// a town a watch keeps: which built pixel (its index), its town, the point in the grid's frame, and that frame's
    /// origin in the scene (toScene adds it)
    Town { at: usize, town: f64, local: [f64; 2], origin: [f64; 2] },
}

/// wardenTownIn: `translate(px, py)` the scene's corner of a pixel, `size` metres a side.
pub fn warden_town_in(
    built: &[BuiltPixel],
    translate: impl Fn(i64, i64) -> [f64; 3],
    size: f64,
    x: f64,
    z: f64,
) -> WardenTown {
    let mut ground = false;
    for (at, p) in built.iter().enumerate() {
        let t = translate(p.px, p.py);
        if x < t[0] || z < t[2] || x >= t[0] + size || z >= t[2] + size {
            continue;
        }
        ground = true;
        let (Some(town), Some(o), Some((w, h))) = (p.town, p.loc_origin, p.nav) else { continue };
        let (ox, oz) = (t[0] + o[0], t[2] + o[2]);
        let (u, v) = (x - ox, z - oz);
        if u < 0.0 || v < 0.0 || u >= w as f64 * NAV_CELL || v >= h as f64 * NAV_CELL {
            continue;
        }
        return WardenTown::Town { at, town, local: [u, v], origin: [ox, oz] };
    }
    if ground {
        WardenTown::NoWatch
    } else {
        WardenTown::Unbuilt
    }
}
