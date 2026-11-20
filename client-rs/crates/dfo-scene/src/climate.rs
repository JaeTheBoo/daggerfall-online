//! Which texture archive a model or a flat draws: `src/world/climateSwaps.js` (`applyClimate`, `getNatureArchive`,
//! `getTerrainGroundArchive`, after DFU's ClimateSwaps.cs) for a town, and `src/world/dungeon/dungeonTextures.js`
//! (`applyTextureTable`, DFU's DungeonTextureTables.cs) for a dungeon.
//!
//! Only the summer season is used here: the scene has no calendar yet, and summer is the JS's season for a date in it.

/// ClimateBases (DFLocation.ClimateBaseType).
pub const BASE_DESERT: i32 = 0;
pub const BASE_MOUNTAIN: i32 = 100;
pub const BASE_TEMPERATE: i32 = 300;
pub const BASE_SWAMP: i32 = 400;

/// DFU's default dungeon texture table (DungeonTextureTables.DefaultTextureTable), what a block with no dungeon draws.
pub const DEFAULT_TEXTURE_TABLE: [i32; 6] = [119, 120, 122, 123, 124, 168];

// Texture sets (DFLocation.ClimateTextureSet).
const EXTERIOR_TERRAIN: i32 = 2;
const EXTERIOR_CASTLE: i32 = 9;
const EXTERIOR_MAGES_GUILD: i32 = 35;
const EXTERIOR_DOORS: i32 = 74;
const INTERIOR_MARBLE_FLOORS: i32 = 41;
const EXTERIOR_SETS: [i32; 18] = [7, 9, 12, 14, 17, 26, 29, 35, 38, 42, 58, 61, 64, 69, 79, 80, 82, 83];
const INTERIOR_SETS: [i32; 20] = [11, 16, 19, 20, 22, 23, 24, 25, 28, 37, 40, 41, 44, 45, 47, 48, 60, 63, 66, 68];
const NATURE_WINTER_SETS: [i32; 4] = [504, 506, 508, 510];
const NATURE_SETS: [i32; 8] = [500, 501, 502, 503, 504, 506, 508, 510];
const NATURE_TEMPERATE_WOODLAND: i32 = 504;
const WEATHER_RAIN: i32 = 2;

/// The season (src/world/climateSwaps.js SEASON).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    Summer,
    Winter,
    Rain,
}

/// applyClimate: the archive a texture of `archive`/`record` draws in a climate of `climate_base` and a season.
pub fn apply_climate(archive: i32, record: i32, climate_base: i32, season: Season) -> i32 {
    if archive % 100 == 74 && record == 3 {
        return archive;
    }
    // getClimateTextureInfo
    let (mut set, mut supports_winter, mut supports_rain) = (None, false, false);
    if archive > 499 {
        if NATURE_SETS.contains(&archive) {
            set = Some(archive);
            supports_winter = NATURE_WINTER_SETS.contains(&archive);
        }
    } else {
        let s = archive - archive / 100 * 100;
        if s == EXTERIOR_TERRAIN {
            (set, supports_winter, supports_rain) = (Some(s), true, true);
        } else if EXTERIOR_SETS.contains(&s) {
            (set, supports_winter) = (Some(s), true);
        } else if s == EXTERIOR_DOORS || INTERIOR_SETS.contains(&s) {
            set = Some(s);
        }
    }
    let Some(set) = set else { return archive };
    if climate_base == BASE_SWAMP && set == INTERIOR_MARBLE_FLOORS {
        return archive;
    }
    if climate_base == BASE_DESERT
        || (climate_base == BASE_SWAMP && set == EXTERIOR_MAGES_GUILD)
        || (set == EXTERIOR_CASTLE && record > 3)
        || (archive == 82 && record > 1)
        || archive == 77
    {
        supports_winter = false;
    }
    let suppress = matches!(archive, 75 | 76 | 77 | 79 | 80 | 82 | 83);
    if archive < 500 && !suppress {
        let mut i = climate_base + set;
        if season == Season::Winter && supports_winter {
            i += 1;
        } else if season == Season::Rain && supports_rain {
            i += WEATHER_RAIN;
        }
        i
    } else {
        archive + i32::from(season == Season::Winter && supports_winter)
    }
}

/// getNatureArchive: the climate's flora archive in a season.
pub fn nature_archive(base: i32, season: Season) -> i32 {
    if !NATURE_SETS.contains(&base) {
        return if base > 511 { base } else { NATURE_TEMPERATE_WOODLAND };
    }
    base + i32::from(season == Season::Winter && NATURE_WINTER_SETS.contains(&base))
}

/// getTerrainGroundArchive: the ground's archive; snowy (+1) in winter except in a desert.
pub fn ground_archive(ground: i32, climate_base: i32, season: Season) -> i32 {
    ground + i32::from(climate_base != BASE_DESERT && season == Season::Winter)
}

/// applyTextureTable: a dungeon wall/floor archive through the dungeon's table; 74 (exit doors) by the climate.
pub fn apply_texture_table(archive: i32, table: &[i32; 6], climate_base: i32) -> i32 {
    match archive {
        74 => archive + climate_base,
        119 => table[0],
        120 => table[1],
        122 => table[2],
        123 => table[3],
        124 => table[4],
        168 => table[5],
        _ => archive,
    }
}

/// `src/world/urban/townLook.js` TOWN_LOOK: a province's towns' building set past the Bay (its climate base). A town
/// past the Bay wears its province's stone, its ground still its zone's; the Bay's towns keep Daggerfall's.
pub const TOWN_LOOK: [(&str, i32); 9] = [
    ("Skyrim", BASE_MOUNTAIN),
    ("HighRock", BASE_TEMPERATE),
    ("Hammerfell", BASE_DESERT),
    ("Sumurset", BASE_DESERT),
    ("Valenwood", BASE_SWAMP),
    ("Elsweyr", BASE_DESERT),
    ("BlackMarsh", BASE_SWAMP),
    ("Morrowind", BASE_DESERT),
    ("Imperial", BASE_TEMPERATE),
];

/// TOWN_LOOK_ZONES: the zones (src/world/tamriel/tamrielBiomes.js keys) whose own country is another set's than their province's.
pub const TOWN_LOOK_ZONES: [(&str, i32); 6] = [
    ("highRockWrothgar", BASE_MOUNTAIN),
    ("morrowindAshlands", BASE_MOUNTAIN),
    ("morrowindRedMountain", BASE_MOUNTAIN),
    ("morrowindVelothi", BASE_MOUNTAIN),
    ("cyrodiilJerall", BASE_MOUNTAIN),
    ("cyrodiilBlackwood", BASE_SWAMP),
];

/// townLookBase: a town's building set by its zone where the zone has one, else by its province, else None.
pub fn town_look_base(province: Option<&str>, zone: Option<&str>) -> Option<i32> {
    let find = |t: &[(&str, i32)], k: Option<&str>| t.iter().find(|e| Some(e.0) == k).map(|e| e.1);
    find(&TOWN_LOOK_ZONES, zone).or_else(|| find(&TOWN_LOOK, province))
}

/// withTownLook on a location's climate base: the base its buildings wear and the zone's own it keeps for the ground
/// (`zoneClimateType`, None where nothing moved).
pub fn with_town_look(climate_type: i32, base: Option<i32>) -> (i32, Option<i32>) {
    match base {
        Some(b) if b != climate_type => (b, Some(climate_type)),
        _ => (climate_type, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn town_walls_take_the_climate_and_doors_their_own() {
        // A temperate tavern wall (058 set) is 358; record 3 of a door set never swaps.
        assert_eq!(apply_climate(58, 0, 300, Season::Summer), 358);
        assert_eq!(apply_climate(58, 0, 300, Season::Winter), 359);
        assert_eq!(apply_climate(174, 3, 300, Season::Summer), 174);
        assert_eq!(apply_climate(5, 0, 300, Season::Summer), 5);
        assert_eq!(nature_archive(504, Season::Winter), 505);
        assert_eq!(apply_texture_table(74, &DEFAULT_TEXTURE_TABLE, 300), 374);
    }
}
