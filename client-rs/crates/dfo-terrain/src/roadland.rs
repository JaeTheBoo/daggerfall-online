//! The land as the road router prices it (`src/world/road/roadLand.js`): the dials, the land's grain, a region's
//! smoothed heights, shores and fords, the carved rivers' crossing prices and one step's cost. Heights, grain and river
//! prices are kept at f32, as the JS's Float32Arrays.

use crate::arena_roads::DIR_DELTA;
use crate::roads::MAP_W;

/// The router's dials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoyagerDials {
    /// per (byte a pixel)^2 of grade
    pub grade_cost: f64,
    /// per byte above `high_above`
    pub high_cost: f64,
    pub high_above: f64,
    /// a step onto land beside water
    pub shore_cost: f64,
    /// a step onto water a ford spans, on top of its length
    pub ford_cost: f64,
    /// the grade is read on the height averaged over (2r + 1)^2 pixels
    pub smooth_r: i32,
    /// a step on a rough patch's heart costs this much more
    pub grain_cost: f64,
    /// a route dearer than this many times its straight length asks the wider box
    pub widen_above: f64,
}

pub const VOYAGER_DIALS: VoyagerDials = VoyagerDials {
    grade_cost: 1.0 / 16.0,
    high_cost: 0.03,
    high_above: 40.0,
    shore_cost: 0.85,
    ford_cost: 12.0,
    smooth_r: 2,
    grain_cost: 2.5,
    widen_above: 2.0,
};

/// The widest run of water a road crosses, pixels.
pub const FORD_SPAN: i32 = 2;
/// The land's grain's lattice, pixels.
pub const GRAIN_PX: f64 = 10.0;
/// The grain's patches: where the lattice's field runs over the first, eased in to whole at the second.
pub const GRAIN_EDGE: [f64; 2] = [0.5, 0.65];

/// A lattice point's hash, 0..1.
fn grain_hash(ix: i32, iy: i32) -> f64 {
    let mut h = (ix as u32).wrapping_mul(0x27d4eb2d) ^ (iy as u32).wrapping_mul(0x165667b1) ^ 0x5bd1e995;
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a2d39);
    (h ^ (h >> 15)) as f64 / 4294967295.0
}

/// landGrain: the land's grain at a pixel, 0 on smooth land and 1 on a rough patch's heart.
pub fn land_grain(x: f64, y: f64) -> f64 {
    let (fx, fy) = (x / GRAIN_PX, y / GRAIN_PX);
    let (ix, iy) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - ix, fy - iy);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let (ix, iy) = (ix as i32, iy as i32);
    let (a, b) = (grain_hash(ix, iy), grain_hash(ix + 1, iy));
    let (c, d) = (grain_hash(ix, iy + 1), grain_hash(ix + 1, iy + 1));
    let v =
        (a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy - GRAIN_EDGE[0]) / (GRAIN_EDGE[1] - GRAIN_EDGE[0]);
    let t = v.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A region's land as the router reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteLand {
    pub height: Vec<f32>,
    pub shore: Vec<u8>,
    pub ford: Vec<u8>,
    pub grain: Option<Vec<f32>>,
    /// each pixel's river crossing price a step (riverFords), set by the caller
    pub river: Option<Vec<f32>>,
    pub d: VoyagerDials,
}

/// landForRoutes: the heights averaged over the dials' box, the shores (land beside wet water), the fords (wet water a
/// short span across, dry both ends, never a `still` lake's) and the grain where `grain_of` is given. `water` 1 is wet;
/// any other nonzero is water no ford spans; `keep` pixels are neither dry nor wet.
#[allow(clippy::too_many_arguments)]
pub fn land_for_routes(
    heights: &[f64],
    water: &[u8],
    keep: Option<&[u8]>,
    w: i32,
    h: i32,
    d: VoyagerDials,
    grain_of: Option<&dyn Fn(i32, i32) -> f64>,
    still: Option<&[u8]>,
) -> RouteLand {
    let r = d.smooth_r;
    let (wu, hu) = (w as usize, h as usize);
    let mut sum = vec![0.0f64; (wu + 1) * (hu + 1)];
    for y in 0..hu {
        let mut row = 0.0;
        for x in 0..wu {
            row += heights[y * wu + x];
            sum[(y + 1) * (wu + 1) + x + 1] = sum[y * (wu + 1) + x + 1] + row;
        }
    }
    let mut height = vec![0.0f32; wu * hu];
    for y in 0..h {
        let (y0, y1) = ((y - r).max(0) as usize, (y + r + 1).min(h) as usize);
        for x in 0..w {
            let (x0, x1) = ((x - r).max(0) as usize, (x + r + 1).min(w) as usize);
            let s =
                sum[y1 * (wu + 1) + x1] - sum[y0 * (wu + 1) + x1] - sum[y1 * (wu + 1) + x0] + sum[y0 * (wu + 1) + x0];
            height[y as usize * wu + x as usize] = (s / ((x1 - x0) * (y1 - y0)) as f64) as f32;
        }
    }
    let kept = |i: usize| keep.is_some_and(|k| k[i] != 0);
    let inside = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h;
    let dry = |x: i32, y: i32| inside(x, y) && water[(y * w + x) as usize] == 0 && !kept((y * w + x) as usize);
    let wet = |x: i32, y: i32| inside(x, y) && water[(y * w + x) as usize] == 1 && !kept((y * w + x) as usize);
    let (mut shore, mut ford) = (vec![0u8; wu * hu], vec![0u8; wu * hu]);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if water[i] == 0 {
                if DIR_DELTA.iter().any(|&(_, dx, dy)| wet(x + dx, y + dy)) {
                    shore[i] = 1;
                }
                continue;
            }
            // a lake's water is never a ford's
            if !wet(x, y) || still.is_some_and(|s| s[i] != 0) {
                continue;
            }
            for (dx, dy) in [(1, 0), (0, 1), (1, 1), (1, -1)] {
                let (mut a, mut b) = (1, 1);
                while a <= FORD_SPAN && wet(x - dx * a, y - dy * a) {
                    a += 1;
                }
                while b <= FORD_SPAN && wet(x + dx * b, y + dy * b) {
                    b += 1;
                }
                if a + b - 1 <= FORD_SPAN && dry(x - dx * a, y - dy * a) && dry(x + dx * b, y + dy * b) {
                    ford[i] = 1;
                    break;
                }
            }
        }
    }
    let grain = grain_of.map(|g| {
        let mut out = vec![0.0f32; wu * hu];
        for y in 0..h {
            for x in 0..w {
                if water[(y * w + x) as usize] == 0 {
                    out[(y * w + x) as usize] = g(x, y) as f32;
                }
            }
        }
        out
    });
    RouteLand { height, shore, ford, grain, river: None, d }
}

/// A carved river's crossing: a ford's price and a price a metre of the channel's width.
pub const RIVER_FORD_COST: f64 = 12.0;
pub const RIVER_FORD_PER_M: f64 = 0.05;

/// riverFords: each pixel's crossing price a step (0 none), off a river raster's directions and widths.
pub fn river_fords(dir: &[u8], width: &[f64]) -> Vec<f32> {
    dir.iter()
        .zip(width)
        .map(|(&d, &wd)| if d != 0 { (RIVER_FORD_COST + RIVER_FORD_PER_M * wd) as f32 } else { 0.0 })
        .collect()
}

/// landStep: one step's cost from (cx, cy) to (nx, ny), `len` long, on a grid the map's width wide.
pub fn land_step(t: &RouteLand, cx: i32, cy: i32, nx: i32, ny: i32, len: f64) -> f64 {
    let d = &t.d;
    let at = |x: i32, y: i32| y as usize * MAP_W + x as usize;
    let i = at(nx, ny);
    let hn = t.height[i] as f64;
    let g = (hn - t.height[at(cx, cy)] as f64) / len;
    let mut c = len * (1.0 + d.grade_cost * g * g);
    if hn > d.high_above {
        c *= 1.0 + (hn - d.high_above) * d.high_cost;
    }
    if t.shore[i] != 0 {
        c *= d.shore_cost;
    }
    if let Some(gr) = &t.grain {
        c *= 1.0 + d.grain_cost * gr[i] as f64;
    }
    if t.ford[i] != 0 {
        c += len * d.ford_cost;
    }
    if let Some(rv) = &t.river {
        let r = if rv[i] != 0.0 {
            rv[i]
        } else if cx != nx && cy != ny {
            rv[at(nx, cy)].min(rv[at(cx, ny)])
        } else {
            0.0
        };
        if r != 0.0 {
            c += len * r as f64;
        }
    }
    c
}
