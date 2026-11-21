//! `src/world/spawnedDungeons.js`: the dry-ground half the hosts were left (dfo-worldrules `spawned` holds the rest):
//! the plateau a location on a pixel would be flattened to (`spawnPlateauFloor`), whether it stands over the beach band
//! (`plateauDry`, read until certain), and `createCountryGround` of `src/world/tamrielCountry.js` over it: the seam
//! dfo-rulesy `country::CountryRoll::ground` takes.
//!
//! Also `spawnGroundDry`, `createSpawnGround` (its Ghostfence and lava tests are closures) and `pathFreePixel`.
//!
//! The plateau is read without the ground noise (`sampleKernel(..., false)`): dfo-terrain's `Kernel::sample` always
//! adds it, so the noiseless sample is built here from the kernel's own `base` and `noise` terms, in the JS's order.

use std::cell::RefCell;
use std::collections::HashMap;

use dfo_terrain::pathdata::{PathType, Paths};
use dfo_terrain::sampler::{
    Kernel, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, SCALED_OCEAN_ELEVATION,
};
use dfo_terrain::{in_bay, HeightSource};

/// terrainTiles.js BEACH_JITTER: the beach band's dirt reaches this far over SCALED_BEACH_ELEVATION.
const BEACH_JITTER: f64 = 1.5;
/// SPAWN_DRY_ELEVATION: the plateau must stand over the beach band's highest dirt, metres.
pub const SPAWN_DRY_ELEVATION: f64 = SCALED_BEACH_ELEVATION + BEACH_JITTER;
/// DRY_COLUMN_STRIDE: plateauDry sums every sixteenth column at a time.
pub const DRY_COLUMN_STRIDE: usize = 16;
const DRY_COLUMN_ORDER: [usize; 16] = [0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15];
/// DRY_MARGIN: how near the threshold, as a part of it, a sum must not stand for plateauDry to answer alone.
pub const DRY_MARGIN: f64 = 1e-9;

const N: usize = HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION;

/// Each pixel's answer, kept.
type Dry = HashMap<(i64, i64), bool>;

/// `sampleKernel(woods, px, py, HEIGHTMAP_DIMENSION, false)`: the normalized sample at (x, y) without the ground noise.
fn noiseless(k: &Kernel, x: usize, y: usize) -> f64 {
    let (fx, fy) = (x as f64, y as f64);
    let mut h = k.base(fx, fy) * 8.0 + k.noise(fx, fy) * 4.0;
    if h < SCALED_OCEAN_ELEVATION {
        h = SCALED_OCEAN_ELEVATION;
    }
    (h / MAX_TERRAIN_HEIGHT).clamp(0.0, 1.0)
}

fn kernel(woods: &impl HeightSource, px: i64, py: i64) -> Kernel {
    Kernel::new(woods, px as i32, py as i32)
}

/// spawnPlateauFloor: the plateau a location on (px, py) would be flattened to, metres (the noiseless lower bound).
pub fn spawn_plateau_floor(woods: &impl HeightSource, px: i64, py: i64) -> f64 {
    let k = kernel(woods, px, py);
    let mut sum = 0.0;
    for x in 0..HEIGHTMAP_DIMENSION {
        for y in 0..HEIGHTMAP_DIMENSION {
            sum += noiseless(&k, x, y);
        }
    }
    (sum / N as f64) * MAX_TERRAIN_HEIGHT
}

/// plateauDry: `spawn_plateau_floor(..) > SPAWN_DRY_ELEVATION`, stopped once the samples left (each between the
/// ocean's clamp and 1) can no longer move the sum across the threshold.
pub fn plateau_dry(woods: &impl HeightSource, px: i64, py: i64) -> bool {
    let k = kernel(woods, px, py);
    let goal = (SPAWN_DRY_ELEVATION / MAX_TERRAIN_HEIGHT) * N as f64;
    let lo = SCALED_OCEAN_ELEVATION / MAX_TERRAIN_HEIGHT;
    let margin = goal * DRY_MARGIN;
    let (mut sum, mut left) = (0.0, N);
    for off in DRY_COLUMN_ORDER {
        for x in (off..HEIGHTMAP_DIMENSION).step_by(DRY_COLUMN_STRIDE) {
            for y in 0..HEIGHTMAP_DIMENSION {
                sum += noiseless(&k, x, y);
            }
            left -= HEIGHTMAP_DIMENSION;
        }
        if sum + left as f64 * lo > goal + margin {
            return true;
        }
        if sum + (left as f64) < goal - margin {
            return false;
        }
    }
    if (sum - goal).abs() > margin {
        sum > goal
    } else {
        spawn_plateau_floor(woods, px, py) > SPAWN_DRY_ELEVATION
    }
}

/// createCountryGround (src/world/tamrielCountry.js): plateauDry kept per pixel, cleared whenever `version` (the
/// JS's tamrielFit and tamrielLandVersion: the ground past the Bay) answers anew. Hand `&|x, y| g.dry(x, y)` to
/// dfo-rulesy `CountryRoll::ground`.
pub struct CountryGround<'a, W: HeightSource, K: PartialEq, V: Fn() -> K> {
    woods: &'a W,
    version: V,
    seen: RefCell<(Option<K>, Dry)>,
}

impl<'a, W: HeightSource, K: PartialEq, V: Fn() -> K> CountryGround<'a, W, K, V> {
    pub fn new(woods: &'a W, version: V) -> Self {
        CountryGround { woods, version, seen: RefCell::new((None, HashMap::new())) }
    }

    /// Would a place on (px, py) stand on dry ground?
    pub fn dry(&self, px: i64, py: i64) -> bool {
        let mut seen = self.seen.borrow_mut();
        let now = (self.version)();
        if seen.0.as_ref() != Some(&now) {
            seen.1.clear();
            seen.0 = Some(now);
        }
        *seen.1.entry((px, py)).or_insert_with(|| plateau_dry(self.woods, px, py))
    }
}

/// spawnGroundDry: the same answer as `spawn_plateau_floor(..) > SPAWN_DRY_ELEVATION` to the bit, read column by
/// column only until the running average is over the line (every sample is at least 0, so the sum never falls). The
/// JS's `kernelOf` argument only lets its pins count the kernel's reads; it has no Rust half.
pub fn spawn_ground_dry(woods: &impl HeightSource, px: i64, py: i64) -> bool {
    let k = kernel(woods, px, py);
    let mut sum = 0.0;
    for x in 0..HEIGHTMAP_DIMENSION {
        for y in 0..HEIGHTMAP_DIMENSION {
            sum += noiseless(&k, x, y);
        }
        if (sum / N as f64) * MAX_TERRAIN_HEIGHT > SPAWN_DRY_ELEVATION {
            return true;
        }
    }
    false
}

/// createSpawnGround: would a ruin on (px, py) stand on dry ground, kept per pixel (the height map does not change
/// under a session). Never on the Ghostfence's line (`on_fence`: dfo-rulesj `GhostfenceFrame::on`, false with no
/// frame) nor where Red Mountain's lava runs (`lava_in`: dfo-rulesj `RedMountainFrame::lava_in`).
pub struct SpawnGround<'a, W: HeightSource, F: Fn(i64, i64) -> bool, L: Fn(i64, i64) -> bool> {
    woods: &'a W,
    on_fence: F,
    lava_in: L,
    dry: RefCell<Dry>,
}

impl<'a, W: HeightSource, F: Fn(i64, i64) -> bool, L: Fn(i64, i64) -> bool> SpawnGround<'a, W, F, L> {
    pub fn new(woods: &'a W, on_fence: F, lava_in: L) -> Self {
        SpawnGround { woods, on_fence, lava_in, dry: RefCell::new(HashMap::new()) }
    }

    /// Would a ruin on (px, py) stand on dry ground?
    pub fn dry(&self, px: i64, py: i64) -> bool {
        if let Some(&d) = self.dry.borrow().get(&(px, py)) {
            return d;
        }
        let d = !(self.on_fence)(px, py) && !(self.lava_in)(px, py) && spawn_ground_dry(self.woods, px, py);
        self.dry.borrow_mut().insert((px, py), d);
        d
    }
}

/// pathFreePixel: is (px, py) off every path? On the Bay that is the four arrays (roads, tracks, rivers, streams);
/// past it the road layer's roads and tracks (`paths.past`), which lays no river or stream.
pub fn path_free_pixel(paths: &Paths, px: i64, py: i64) -> bool {
    let (x, y) = (px as i32, py as i32);
    if !in_bay(x, y) {
        return paths.past.map_or(0, |l| l.paths_at(x, y)) == 0;
    }
    [PathType::Roads, PathType::Tracks, PathType::Rivers, PathType::Streams]
        .iter()
        .all(|&t| paths.data_point(t, x, y) == 0)
}
