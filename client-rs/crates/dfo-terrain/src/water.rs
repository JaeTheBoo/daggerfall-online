//! The coastline and water tiles as data for the water pass: src/world/water/waterCorners.js. Each converted tile byte
//! (`record << 2 | turn`) maps to the corners of its tile that are water (bit 0 (0,0), bit 1 (1,0), bit 2 (0,1),
//! bit 3 (1,1)); the water sheet stands where any corner is.

use crate::tiles::{convert_tile, lookup_table};

/// The ground record that is bare water.
pub const WATER_TILE_INDEX: u8 = 0;
/// The shore families: one corner, two, three and the saddle of each ground's edge with water.
pub const SHORE_FAMILIES: [[u8; 4]; 3] = [[5, 6, 7, 48], [20, 21, 22, 49], [30, 31, 32, 50]];
/// Docks, moats and puddles: water whole.
pub const SHALLOW_WHOLE: [u8; 6] = [8, 23, 33, 34, 35, 36];
/// The drawn table's extras: what the eye calls water.
pub const SHALLOW_DRAWN: [u8; 1] = [9];
pub const ISLAND_DRAWN: [u8; 3] = [4, 19, 29];
pub const CORNER_DRAWN: [u8; 6] = [37, 38, 40, 41, 43, 44];

/// buildWaterMaskTable: the water corners of each converted byte. `drawn` false is the law's table (what the player
/// swims in), true the water pass's (the law's and what reads as water to the eye).
pub fn water_mask_table(drawn: bool) -> [u8; 256] {
    let mut table = [0u8; 256];
    for t in 0..4 {
        table[(WATER_TILE_INDEX << 2 | t) as usize] = 0xf;
    }
    let lookup = lookup_table();
    for (shape, &raw) in lookup.iter().enumerate().take(16) {
        let record = raw & 0x3f;
        let Some(k) = SHORE_FAMILIES[0].iter().position(|&r| r == record) else { continue };
        let t = convert_tile(raw) & 3;
        // the shape's bits are the dirt corners
        let water = !(shape as u8) & 0xf;
        for family in SHORE_FAMILIES {
            table[(family[k] << 2 | t) as usize] = water;
        }
    }
    let whole = |table: &mut [u8; 256], records: &[u8]| {
        for &r in records {
            for t in 0..4 {
                table[(r << 2 | t) as usize] = 0xf;
            }
        }
    };
    whole(&mut table, &SHALLOW_WHOLE);
    if !drawn {
        return table;
    }
    whole(&mut table, &SHALLOW_DRAWN);
    whole(&mut table, &ISLAND_DRAWN);
    let corner = SHORE_FAMILIES[0][2];
    for &r in &CORNER_DRAWN {
        for t in 0..4 {
            table[(r << 2 | t) as usize] = table[(corner << 2 | t) as usize];
        }
    }
    for family in SHORE_FAMILIES {
        for t in [2u8, 3] {
            table[(family[3] << 2 | t) as usize] = table[(family[3] << 2 | (t - 2)) as usize];
        }
    }
    table
}

/// A pixel's water for the water pass: each tile's water corners (`x + y * 128`, the drawn table) and whether any
/// tile has water at all (a pixel with none needs no sheet).
pub struct WaterTiles {
    pub corners: Vec<u8>,
    pub any: bool,
}

/// The water corners of a pixel's converted tile bytes.
pub fn water_tiles(tilemap_bytes: &[u8]) -> WaterTiles {
    let table = water_mask_table(true);
    let corners: Vec<u8> = tilemap_bytes.iter().map(|&b| table[b as usize]).collect();
    let any = corners.iter().any(|&c| c != 0);
    WaterTiles { corners, any }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_water_is_whole_and_ground_is_dry() {
        let law = water_mask_table(false);
        assert_eq!(law[0..4], [0xf; 4]);
        assert_eq!(law[1 << 2], 0);
        assert_eq!(law[2 << 2], 0);
        // a shore tile has some corners, never all and never none, in each family alike
        for f in SHORE_FAMILIES {
            for t in 0..4u8 {
                let m = law[(f[0] << 2 | t) as usize];
                assert!(m != 0 && m != 0xf);
                assert_eq!(m, law[(SHORE_FAMILIES[0][0] << 2 | t) as usize]);
            }
        }
    }

    #[test]
    fn the_drawn_table_adds_to_the_law() {
        let (law, drawn) = (water_mask_table(false), water_mask_table(true));
        for i in 0..256 {
            assert_eq!(law[i] & !drawn[i], 0, "byte {i}: the eye's water holds the law's");
        }
        assert_eq!(drawn[9 << 2], 0xf);
        assert_eq!(law[9 << 2], 0);
        let w = water_tiles(&[0, 4, 9 << 2]);
        assert_eq!((w.corners, w.any), (vec![0xf, 0, 0xf], true));
        assert!(!water_tiles(&[4, 8]).any);
    }
}
