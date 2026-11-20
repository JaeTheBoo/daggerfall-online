//! src/systems/travel/seaMark.js: the point a sailed leg into a map pixel is aimed at - its middle where that floats her, else the
//! nearest five-by-five block of water to it - or word that its ground is not built yet, or that nothing in it floats.
//!
//! Full paths of the JS this module ports: `src/systems/travel/seaMark.js`.

use crate::js::jsmath::hypot2;

use super::paths::{map_pixel_world_origin, MP_WORLD_UNITS, T_SIZE as TILE};

/// A map pixel's tiles a side.
pub const PIXEL_TILES: f64 = MP_WORLD_UNITS / TILE;
/// Half the block of water a mark must stand in, tiles.
pub const MARK_BLOCK_HALF: i64 = 2;

/// `seaLegWindow(x, y)`: the window's south-west corner (native) a leg into the pixel is aimed in - the pixel's own
/// on the Bay; past it centred on its byte.
pub fn sea_leg_window(x: f64, y: f64) -> (f64, f64) {
    let o = map_pixel_world_origin(x, y);
    // BAY-OWN: inBay - the Bay's own squares stand on its own pixels
    let in_bay = (0.0..1000.0).contains(&x) && (0.0..500.0).contains(&y);
    if in_bay {
        o
    } else {
        (o.0 + MP_WORLD_UNITS / 2.0, o.1 - MP_WORLD_UNITS / 2.0)
    }
}

/// The water at a native point: `Some(true)` water, `Some(false)` dry, `None` no ground built.
pub type WaterAt<'a> = &'a dyn Fn(f64, f64) -> Option<bool>;

/// `seaLegBuiltAt(origin, waterAt)`: whether the four squares about a window's middle are built.
pub fn sea_leg_built_at(origin: (f64, f64), water_at: WaterAt) -> bool {
    let c = MP_WORLD_UNITS / 2.0;
    [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
        .iter()
        .all(|(a, b)| water_at(origin.0 + c + (a * TILE) / 2.0, origin.1 + c + (b * TILE) / 2.0).is_some())
}

/// What `seaLegMark` answers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SeaLegMark {
    /// The middle floats her: aim as ever.
    Middle,
    /// The point to aim at (native).
    At(f64, f64),
    /// The ground is not built yet.
    Unbuilt,
    /// Nothing in the pixel floats her.
    Dry,
}

/// `seaLegMark(origin, waterAt)`: see [`SeaLegMark`]; no water reader is [`SeaLegMark::Middle`].
pub fn sea_leg_mark(origin: (f64, f64), water_at: Option<WaterAt>) -> SeaLegMark {
    let Some(water_at) = water_at else { return SeaLegMark::Middle };
    let floats = |x: f64, z: f64| {
        for a in -MARK_BLOCK_HALF..=MARK_BLOCK_HALF {
            for b in -MARK_BLOCK_HALF..=MARK_BLOCK_HALF {
                if water_at(x + a as f64 * TILE, z + b as f64 * TILE) != Some(true) {
                    return false;
                }
            }
        }
        true
    };
    let mid = PIXEL_TILES / 2.0;
    let at = |i: f64, j: f64| (origin.0 + (i + 0.5) * TILE, origin.1 + (j + 0.5) * TILE);
    let centre = (origin.0 + MP_WORLD_UNITS / 2.0, origin.1 + MP_WORLD_UNITS / 2.0);
    if !sea_leg_built_at(origin, water_at) {
        return SeaLegMark::Unbuilt;
    }
    if floats(centre.0, centre.1) {
        return SeaLegMark::Middle;
    }
    let (lo, hi) = (MARK_BLOCK_HALF as f64, PIXEL_TILES - 1.0 - MARK_BLOCK_HALF as f64);
    let mut best = None;
    let mut best_d = f64::INFINITY;
    let mut r = 0.0;
    while r <= mid {
        if (r - 1.0) * TILE > best_d {
            break;
        }
        let mut i = mid - 1.0 - r;
        while i <= mid + r {
            let mut j = mid - 1.0 - r;
            while j <= mid + r {
                let on_ring = i == mid - 1.0 - r || i == mid + r || j == mid - 1.0 - r || j == mid + r;
                if on_ring && i >= lo && i <= hi && j >= lo && j <= hi {
                    let p = at(i, j);
                    let d = hypot2(p.0 - centre.0, p.1 - centre.1);
                    if d < best_d && floats(p.0, p.1) {
                        best = Some(p);
                        best_d = d;
                    }
                }
                j += 1.0;
            }
            i += 1.0;
        }
        r += 1.0;
    }
    best.map_or(SeaLegMark::Dry, |(x, z)| SeaLegMark::At(x, z))
}
