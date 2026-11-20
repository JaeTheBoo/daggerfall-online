//! The world host's two repairs to the Bay's data before anything streams (src/world/terrain/terrainHelper.js, DFU's
//! StreamingWorld.ReadyCheck): the coastal climate spread and the smoothing round steep locations. Both write the
//! readers' buffers in place, once.

use std::collections::HashSet;

use dfo_assets::maps::MapsFile;
use dfo_assets::pak::PAK_WIDTH;
use dfo_assets::woods::{MAP_HEIGHT, MAP_WIDTH};

/// CLIMATE.PAK's ocean.
pub const OCEAN_CLIMATE: u8 = 223;
/// A location's 3 x 3 is smoothed when its gradient passes this.
pub const SMOOTH_GRADIENT_THRESHOLD: i32 = 20;

/// dilateCoastalClimate: each pass pushes every land pixel's climate into the ocean pixels round it (read from the
/// pass's start), hiding the raised square coastline. `pak` is CLIMATE.PAK's buffer (1001 wide, x + 1). Keep a copy
/// first where the file's own climates are still wanted (the JS's `undilated`). Answers the pixels changed.
pub fn dilate_coastal_climate(pak: &mut [u8], passes: usize) -> usize {
    if pak.len() < PAK_WIDTH * MAP_HEIGHT {
        return 0;
    }
    let mut changed = 0;
    for _ in 0..passes {
        let src = pak.to_vec();
        let at = |x: usize, y: usize| y * PAK_WIDTH + x + 1;
        for y in 1..MAP_HEIGHT - 1 {
            for x in 1..MAP_WIDTH - 1 {
                let c = src[at(x, y)];
                if c == OCEAN_CLIMATE {
                    continue;
                }
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let d = at((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                    if src[d] != OCEAN_CLIMATE {
                        continue;
                    }
                    if pak[d] != c {
                        changed += 1;
                    }
                    pak[d] = c;
                }
            }
        }
    }
    changed
}

/// The map pixels that hold a location (src/systems/map/mapDirectory.js buildMapDict / hasLocation): each map id's low 20 bits.
pub fn location_pixels(maps: &MapsFile) -> HashSet<i32> {
    let mut out = HashSet::new();
    for r in 0..maps.region_count() {
        if let Ok(region) = maps.region(r) {
            out.extend(region.map_table.iter().map(|e| e.map_id & 0xfffff));
        }
    }
    out
}

/// smoothLocationNeighbourhood: a location pixel whose gradient (|east - own| + |south - own|) passes `threshold` has its
/// 3 x 3 set to their mean, truncated, in scan order. `heights` is WOODS.WLD's height map. Answers the pixels smoothed.
pub fn smooth_location_neighbourhood(locations: &HashSet<i32>, heights: &mut [u8], threshold: i32) -> usize {
    if heights.len() < MAP_WIDTH * MAP_HEIGHT {
        return 0;
    }
    let mut smoothed = 0;
    for y in 1..MAP_HEIGHT - 1 {
        for x in 1..MAP_WIDTH - 1 {
            // BAY-OWN: MapsFile's own pixel id
            if !locations.contains(&((y * 1000 + x) as i32)) {
                continue;
            }
            let h = |x: usize, y: usize| heights[y * MAP_WIDTH + x] as i32;
            let own = h(x, y);
            if (h(x + 1, y) - own).abs() + (h(x, y + 1) - own).abs() <= threshold {
                continue;
            }
            let mut sum = 0i32;
            for yy in y - 1..y + 2 {
                for xx in x - 1..x + 2 {
                    sum += h(xx, yy);
                }
            }
            let b = (sum as f64 / 9.0).trunc() as i32 as u8;
            for yy in y - 1..y + 2 {
                heights[yy * MAP_WIDTH + x - 1..yy * MAP_WIDTH + x + 2].fill(b);
            }
            smoothed += 1;
        }
    }
    smoothed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn land_spreads_two_pixels_into_the_sea() {
        let mut pak = vec![OCEAN_CLIMATE; PAK_WIDTH * MAP_HEIGHT];
        pak[250 * PAK_WIDTH + 500 + 1] = 230;
        let n = dilate_coastal_climate(&mut pak, 2);
        assert_eq!(n, 24);
        assert_eq!(pak[252 * PAK_WIDTH + 502 + 1], 230);
        assert_eq!(pak[253 * PAK_WIDTH + 500 + 1], OCEAN_CLIMATE);
        assert_eq!(dilate_coastal_climate(&mut [230u8; 16], 2), 0);
    }

    #[test]
    fn a_steep_location_takes_its_mean() {
        let mut h = vec![10u8; MAP_WIDTH * MAP_HEIGHT];
        h[100 * MAP_WIDTH + 51] = 40;
        let locs = HashSet::from([100 * 1000 + 50]);
        assert_eq!(smooth_location_neighbourhood(&locs, &mut h, SMOOTH_GRADIENT_THRESHOLD), 1);
        // (8 * 10 + 40) / 9 = 13.3
        assert_eq!(h[99 * MAP_WIDTH + 49], 13);
        assert_eq!(h[100 * MAP_WIDTH + 51], 13);
    }
}
