//! Which texture table a dungeon is drawn with under the player's RandomDungeonTextures video setting:
//! src/world/dungeon/dungeonTextures.js `dungeonTextureTable` (DFU's DaggerfallDungeon.UseLocationDungeonTextureTable,
//! DungeonTextureTables.cs). The table's swap itself (`applyTextureTable`) and the default table (mode 0) are in
//! dfo-scene's climate and dungeon modules; this adds the other four modes. The setting is the viewer's own, so two
//! players in one dungeon may see different walls; it changes nothing but the look.

/// MAIN_STORY_DUNGEON_IDS (DaggerfallDungeon.IsMainStoryDungeon): these keep the classic table unless the mode is
/// 2 or 4.
pub const MAIN_STORY_DUNGEON_IDS: [u32; 14] = [
    187853213, 630439035, 1291010263, 6634853, 19021260, 728811286, 701948302, 83032363, 1001, 207828842, 9570447,
    2352284, 336619236, 43196334,
];

/// RandomTextureTableAlternate's pool: every climate's six archives.
const ALTERNATE_VALID_ARCHIVES: [i32; 24] =
    [19, 20, 22, 23, 24, 68, 119, 120, 122, 123, 124, 168, 319, 320, 322, 323, 324, 368, 419, 420, 422, 423, 424, 468];
const VALID_SEWER_ARCHIVES: [i32; 4] = [68, 168, 368, 468];

/// randomTextureTableClassic with its mode (0 classic, anything else climate-based): DFRandom seeded by the
/// location id, the world climate (223..232) picking the archive set.
pub fn texture_table_classic(seed: u32, world_climate: i32, mode: u8) -> [i32; 6] {
    const CLIMATE_INDICES: [usize; 10] = [0, 0, 0, 1, 2, 3, 4, 5, 5, 5];
    const ARCHIVE_INDICES: [usize; 10] = [0, 0, 1, 4, 4, 0, 3, 3, 3, 0];
    let archives: [i32; 5] = if mode == 0 { [19, 119, 319, 419, 119] } else { [19, 119, 119, 319, 419] };
    // The ocean is drawn as swamp; a climate off the table reads index 0 rather than panicking.
    let climate = if world_climate == 223 { 228 } else { world_climate };
    let at = |list: &[usize; 10], i: i32| usize::try_from(i).ok().and_then(|i| list.get(i).copied()).unwrap_or(0);
    let index = if mode == 0 {
        ARCHIVE_INDICES[at(&CLIMATE_INDICES, climate - 223)]
    } else {
        at(&ARCHIVE_INDICES, climate - 224)
    };
    let mut next = seed;
    let mut rand = || {
        next = next.wrapping_mul(1103515245).wrapping_add(12345);
        (next >> 16) & 0x7fff
    };
    let mut table = [0; 6];
    for t in table.iter_mut().take(5) {
        // randomRangeInclusive(0, 4); offset 2 names no archive and becomes 4.
        let offset = match rand() % 5 {
            2 => 4,
            o => o as i32,
        };
        *t = archives[index] + offset;
    }
    table[5] = 68 + 100 * at(&ARCHIVE_INDICES, climate - 224) as i32;
    table
}

/// randomTextureTableAlternate: six draws from the whole pool (xorshift32, as the JS stands in for Unity's seeded
/// stream), slot 5 forced onto a sewer archive unless it already is one.
pub fn texture_table_alternate(seed: u32) -> [i32; 6] {
    let mut s = if seed == 0 { 1 } else { seed };
    let mut rng = |n: usize| {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s as usize % n
    };
    let mut table = [0; 6];
    for t in table.iter_mut() {
        *t = ALTERNATE_VALID_ARCHIVES[rng(ALTERNATE_VALID_ARCHIVES.len())];
    }
    if table[5] % 100 != 68 {
        table[5] = VALID_SEWER_ARCHIVES[rng(VALID_SEWER_ARCHIVES.len())];
    }
    table
}

/// dungeonTextureTable: the table for a dungeon by the RandomDungeonTextures `mode` (0 classic, 1 by climate with
/// classic for the main story, 2 by climate for all, 3 randomized with classic for the main story, 4 randomized for
/// all; above 4 reads as 4, the setting's clamp).
pub fn dungeon_texture_table(location_id: u32, map_id: u32, world_climate: i32, mode: u8) -> [i32; 6] {
    let mode = mode.min(4);
    if MAIN_STORY_DUNGEON_IDS.contains(&map_id) && mode != 2 && mode != 4 {
        return texture_table_classic(location_id, world_climate, 0);
    }
    if mode < 3 {
        return texture_table_classic(location_id, world_climate, mode);
    }
    texture_table_alternate(map_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_matches_the_js() {
        // src/world/dungeon/dungeonTextures.js dungeonTextureTable in Node, one row a case: (location, map, climate, mode, table).
        let cases: [(u32, u32, i32, u8, [i32; 6]); 8] = [
            (12345, 999, 226, 0, [22, 22, 23, 22, 23, 168]),
            (12345, 999, 226, 1, [122, 122, 123, 122, 123, 168]),
            (777, 999, 231, 1, [323, 323, 320, 319, 323, 368]),
            (12345, 999, 226, 3, [20, 119, 322, 120, 123, 168]),
            (12345, 187853213, 226, 1, [22, 22, 23, 22, 23, 168]),
            (12345, 187853213, 226, 4, [68, 122, 468, 168, 122, 368]),
            (5, 0, 223, 4, [123, 20, 423, 468, 368, 368]),
            (42, 3, 223, 2, [420, 422, 423, 420, 420, 468]),
        ];
        for (loc, map, climate, mode, want) in cases {
            assert_eq!(dungeon_texture_table(loc, map, climate, mode), want, "{loc} {map} {climate} {mode}");
        }
    }

    #[test]
    fn a_climate_off_the_table_does_not_panic() {
        assert_eq!(texture_table_classic(1, 0, 1).len(), 6);
    }
}
