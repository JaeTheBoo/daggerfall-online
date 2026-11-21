//! The places the woods close round or draw back from (src/world/terrain/terrainNature.js placesPull, FOREST's `hide`,
//! `clear` and `edgeFade`): a town's footprint pulls the woods' share in or out near it, and the pull fades out
//! before the pixel's edge.

use crate::gather_stand::LocationRect;

/// A place (terrainGen.js placesFor): its rect (with its outline, for a town) and whether the woods close round it.
#[derive(Clone, Debug, PartialEq)]
pub struct Poi {
    pub rect: LocationRect,
    pub hide: bool,
}

/// FOREST's ring about a place: full inside `near` tiles of its footprint, none past `far`.
struct Ring {
    near: f64,
    far: f64,
    pull: f64,
}

/// FOREST.hide: the woods close round a hidden place.
const HIDE: Ring = Ring { near: 10.0, far: 30.0, pull: 1.0 };
/// FOREST.clear: the woods draw back from an open one.
const CLEAR: Ring = Ring { near: 6.0, far: 26.0, pull: 1.0 };
/// FOREST.edgeFade: the pull fades out over this many tiles before the pixel's edge.
const EDGE_FADE: f64 = 12.0;
/// WORLD_MAP_TILE_DIM.
const TILES: f64 = 128.0;

fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `placesPull(pois, x, y)`: the woods' share added at tile (x, y), positive where a hidden place pulls them in.
pub fn places_pull(pois: &[Poi], x: usize, y: usize) -> f64 {
    if pois.is_empty() {
        return 0.0;
    }
    let (fx, fy) = (x as f64, y as f64);
    let fade = smoothstep(0.0, EDGE_FADE, fx.min(fy).min(TILES - 1.0 - fx).min(TILES - 1.0 - fy));
    if fade <= 0.0 {
        return 0.0;
    }
    let mut pull = 0.0;
    for p in pois {
        let r = &p.rect;
        let dx = (r.x_min - fx).max(0.0).max(fx - (r.x_max - 1.0));
        let dy = (r.y_min - fy).max(0.0).max(fy - (r.y_max - 1.0));
        let ring = if p.hide { &HIDE } else { &CLEAR };
        // a town's distance is from its outline
        let far = r.outline_at(x, y).unwrap_or_else(|| (dx * dx + dy * dy).sqrt());
        let k = (1.0 - smoothstep(ring.near, ring.far, far)) * ring.pull;
        pull += if p.hide { k } else { -k };
    }
    pull * fade
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_pulls_the_woods_near_it_and_none_far_or_at_the_edge() {
        let open = [Poi { rect: LocationRect::new(60.0, 68.0, 60.0, 68.0), hide: false }];
        assert!((places_pull(&open, 64, 64) + 1.0).abs() < 1e-9, "inside an open town the woods draw back whole");
        assert_eq!(places_pull(&open, 64, 20), 0.0, "past `far` none");
        assert_eq!(places_pull(&open, 0, 64), 0.0, "the pixel's edge fades it out");
        let hid = [Poi { rect: LocationRect::new(60.0, 68.0, 60.0, 68.0), hide: true }];
        assert!((places_pull(&hid, 64, 64) - 1.0).abs() < 1e-9, "a hidden place's woods close round it");
        assert_eq!(places_pull(&[], 64, 64), 0.0);
    }

    #[test]
    fn a_town_with_an_outline_is_measured_from_it() {
        let mut shape = vec![0u8; 128 * 128];
        for y in 60..68 {
            for x in 60..68 {
                shape[y * 128 + x] = 1;
            }
        }
        let rect = LocationRect::new(0.0, 128.0, 0.0, 128.0).with_shape(&shape);
        let p = [Poi { rect, hide: false }];
        // the rect covers the pixel, but the outline is far from (20, 64)
        assert_eq!(places_pull(&p, 20, 64), 0.0);
        assert!(places_pull(&p, 64, 64) < -0.99);
    }
}
