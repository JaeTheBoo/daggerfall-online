//! A whole dungeon laid out as the JS lays it out:
//! - which blocks, where: `src/world/smallerDungeons.js` `dungeonLocationFor` (DFU's GenerateSmallerDungeon and the
//!   port's medium size, sized online by `src/world/dungeonSizeDraw.js` `onlineSizeOfId`) and
//!   `src/world/dungeon/curatedSplice.js` `curatedLocation` (a game-made dungeon's curated block);
//! - a dungeon past the Bay: `src/world/tamrielDungeons.js` (`lairTemplates`, `lairPools`, `lairLayout`, the lair
//!   cells and ids), the plan a lair's place host lays (`src/scenes/tamrielPlacesHost.js` `lairBlocksOf`);
//! - the layout: `src/world/dungeon/dungeonLayout.js` `layoutDungeon` (each block at (x, z) * RDB_SIDE, its exit door
//!   only in the starting block, the start and enter markers off the starting block, RemoveOverlappingDoors) and
//!   `src/world/dungeon/dungeonTextures.js` `randomTextureTableClassic` (the table every setting but the alternate
//!   modes picks; those are a player's video setting, and the classic one is their default).
//!
//! A curated block is laid as `src/world/dungeon/curatedBlocks.js` `curatedBlockOf` makes it ([`crate::curated`]).
//!
//! Departure, named: whether a lair stands on a pixel (its climate's rates, the ground, the roads) is the world's
//! roll, so the caller names the cell and its climate.

use std::collections::{HashMap, HashSet};

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::Location;

use crate::curated::{self, CURATED_BLOCK_INDEX, CURATED_POSITION, CURATED_POSITION_STEP};
use crate::doors::transform_point;
use crate::mesh::{js_hypot, DoorType, ModelDoor};
use crate::rdb::{layout_rdb_block_doors, RdbLayout};
use crate::GLOBAL_SCALE;

/// An RDB block's side in metres (src/world/rdbLayout.js RDB_SIDE).
pub const RDB_SIDE: f64 = 2048.0 * GLOBAL_SCALE;

/// DFRandom: DFU's classic generator (`src/formats/dfRandom.js`).
#[derive(Clone, Copy, Debug)]
pub struct DfRandom(pub u32);

impl DfRandom {
    /// The next value in 0..=0x7fff.
    pub fn rand(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345);
        (self.0 >> 16) & 0x7fff
    }
    /// random_range: `min` up to, not including, `max`.
    pub fn range(&mut self, min: u32, max: u32) -> u32 {
        self.rand() % (max - min) + min
    }
}

/// randomTextureTableClassic (mode 0): six archives off the dungeon's location id and its world climate.
pub fn texture_table_classic(seed: u32, world_climate: i32) -> [i32; 6] {
    const CLIMATE_INDICES: [usize; 10] = [0, 0, 0, 1, 2, 3, 4, 5, 5, 5];
    const ARCHIVE_INDICES: [usize; 10] = [0, 0, 1, 4, 4, 0, 3, 3, 3, 0];
    const ARCHIVES: [i32; 5] = [19, 119, 319, 419, 119];
    let climate = if world_climate == 223 { 228 } else { world_climate }; // the ocean is drawn as swamp
    let at = |list: &[usize; 10], i: i32| list.get(i as usize).copied().unwrap_or(0);
    let index = ARCHIVE_INDICES[at(&CLIMATE_INDICES, climate - 223)];
    let mut r = DfRandom(seed);
    let mut table = [0; 6];
    for t in table.iter_mut().take(5) {
        let offset = match r.rand() % 5 {
            2 => 4, // 2 is no archive
            o => o as i32,
        };
        *t = ARCHIVES[index] + offset;
    }
    table[5] = 68 + 100 * at(&ARCHIVE_INDICES, climate - 224) as i32;
    table
}

/// DaggerfallDungeon.IsMainStoryDungeon's fourteen map ids (src/world/dungeon/dungeonTextures.js MAIN_STORY_DUNGEON_IDS).
pub const MAIN_STORY_DUNGEON_IDS: [u32; 14] = [
    187853213, 630439035, 1291010263, 6634853, 19021260, 728811286, 701948302, 83032363, 1001, 207828842, 9570447,
    2352284, 336619236, 43196334,
];

pub fn is_main_story_dungeon(map_id: u32) -> bool {
    MAIN_STORY_DUNGEON_IDS.contains(&map_id)
}

/// src/world/blockHash.js `hash32` (dfo-js) over 32-bit words.
pub fn hash32(ns: &[u32]) -> u32 {
    dfo_js::hash32(&ns.iter().map(|&n| f64::from(n)).collect::<Vec<_>>())
}

/// src/systems/wind/wind.js `seededFirst`: mulberry32's first draw for `seed`, in 0..1.
fn seeded_first(seed: u32) -> f64 {
    let t = seed.wrapping_add(0x6d2b79f5);
    let t = (t ^ (t >> 15)).wrapping_mul(t | 1);
    let t = t ^ t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    (t ^ (t >> 14)) as f64 / 4294967296.0
}

/// The size a dungeon is built at (`dungeonSizeFor`'s words).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DungeonSize {
    Small,
    Medium,
    Full,
}

/// onlineSizeOfId: one draw on the map id, weighted small 1, medium 2, full 1.
pub fn online_size_of_id(map_id: u32) -> DungeonSize {
    const SALT: u32 = 0x5d1e5a2b;
    let roll = seeded_first(map_id ^ SALT) * 4.0;
    if roll < 1.0 {
        DungeonSize::Small
    } else if roll < 3.0 {
        DungeonSize::Medium
    } else {
        DungeonSize::Full
    }
}

/// One block of a dungeon's list: its name, grid cell and whether the player starts in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockRef {
    pub name: String,
    pub x: i32,
    pub z: i32,
    pub starting: bool,
}

/// What lays a dungeon out: its location's ids, climate and block list.
#[derive(Clone, Debug, PartialEq)]
pub struct DungeonSite {
    /// MapTableData.MapId, read as its 32 bits.
    pub map_id: u32,
    /// The dungeon record's location id: the texture table's seed.
    pub location_id: u32,
    pub world_climate: i32,
    /// The climate's base type (desert 0, mountain 100, temperate 300, swamp 400).
    pub climate_base: i32,
    pub dungeon_type: u8,
    pub blocks: Vec<BlockRef>,
    /// A dungeon the port lays itself (a spawn or a lair): one that may take a curated block.
    pub game_made: bool,
    /// The caller's guards that keep it whole: the arena's undercroft, a capital's castle, a Hollow.
    pub keep_whole: bool,
}

impl DungeonSite {
    /// A MAPS.BSA location's dungeon; `None` when it has none.
    pub fn of_location(loc: &Location) -> Option<DungeonSite> {
        let blocks = loc.dungeon.blocks.as_ref().filter(|_| loc.has_dungeon)?;
        Some(DungeonSite {
            map_id: loc.map_table_data.map_id as u32,
            location_id: loc.dungeon.record_element.as_ref().map_or(0, |r| r.header.location_id as u32),
            world_climate: loc.climate.world_climate,
            climate_base: loc.climate.climate_type,
            dungeon_type: loc.map_table_data.dungeon_type,
            blocks: blocks
                .iter()
                .map(|b| BlockRef {
                    name: b.block_name.clone(),
                    x: b.x as i32,
                    z: b.z as i32,
                    starting: b.is_starting_block,
                })
                .collect(),
            game_made: false,
            keep_whole: false,
        })
    }
}

/// The built list: the blocks laid, the size it came out at and the curated record it took.
#[derive(Clone, Debug, PartialEq)]
pub struct DungeonPlan {
    pub blocks: Vec<BlockRef>,
    pub size: DungeonSize,
    pub curated: Option<u32>,
}

const SMALL_ROWS: [(i32, i32, bool); 5] = [(0, 0, false), (0, -1, true), (-1, 0, true), (1, 0, true), (0, 1, true)];
const MEDIUM_ROWS: [(i32, i32, bool); 8] = [
    (0, 0, false),
    (1, 0, false),
    (0, -1, true),
    (1, -1, true),
    (-1, 0, true),
    (2, 0, true),
    (0, 1, true),
    (1, 1, true),
];

fn is_border(name: &str) -> bool {
    name.starts_with(['b', 'B'])
}

/// dungeonSizeFor online: whole for the main story, the caller's guards and an instance (`whole`), else the world's
/// draw on the map id.
pub fn online_size(site: &DungeonSite, whole: bool) -> DungeonSize {
    if site.keep_whole || whole || is_main_story_dungeon(site.map_id) {
        DungeonSize::Full
    } else {
        online_size_of_id(site.map_id)
    }
}

/// dungeonLocationFor at `size`: the list laid anew where it is longer than the size's threshold (DFRandom seeded on
/// the map id, no interior block laid twice), then, unless `whole`, a game-made dungeon's curated block in its slot.
pub fn plan_dungeon(site: &DungeonSite, size: DungeonSize, whole: bool) -> DungeonPlan {
    let rows: &[(i32, i32, bool)] = match size {
        DungeonSize::Small => &SMALL_ROWS,
        DungeonSize::Medium => &MEDIUM_ROWS,
        DungeonSize::Full => &[],
    };
    let threshold = if size == DungeonSize::Small { 5 } else { 8 };
    // The JS throws when a pool is empty; the client keeps the dungeon whole rather than fail to show it.
    let pools_full = [true, false].iter().all(|&border| site.blocks.iter().any(|b| is_border(&b.name) == border));
    let (mut blocks, built) = if size != DungeonSize::Full && site.blocks.len() > threshold && pools_full {
        let mut r = DfRandom(site.map_id);
        let mut laid: Vec<BlockRef> = rows
            .iter()
            .enumerate()
            .map(|(i, &(x, z, border))| {
                let pool: Vec<&BlockRef> = site.blocks.iter().filter(|b| is_border(&b.name) == border).collect();
                let b = pool[r.range(0, pool.len() as u32) as usize];
                BlockRef { name: b.name.clone(), x, z, starting: i == 0 }
            })
            .collect();
        distinct_interior(&mut laid, &site.blocks);
        (laid, size)
    } else {
        (site.blocks.clone(), DungeonSize::Full)
    };
    let mut curated = None;
    if !whole {
        if let Some((j, rec)) = curated_slot(site, &blocks) {
            blocks[j].name = format!("NDLV{:04}.RDB", rec.n);
            curated = Some(rec.n);
        }
    }
    DungeonPlan { blocks, size: built, curated }
}

/// distinctInterior: an interior block laid twice takes, in its place, the pool's next block round from the repeated
/// one's first place in it that is not laid yet.
fn distinct_interior(layout: &mut [BlockRef], all: &[BlockRef]) {
    let pool: Vec<&BlockRef> = all.iter().filter(|b| !is_border(&b.name)).collect();
    let mut laid: HashSet<String> = HashSet::new();
    for b in layout.iter_mut().filter(|b| !is_border(&b.name)) {
        if laid.contains(&b.name) {
            let at = pool.iter().position(|p| p.name == b.name).unwrap_or(0);
            if let Some(other) = (1..pool.len()).map(|k| pool[(at + k) % pool.len()]).find(|o| !laid.contains(&o.name))
            {
                b.name = other.name.clone();
            }
        }
        laid.insert(b.name.clone());
    }
}

/// A curated block's record (`src/assets/delve/*.json`): its number, the classic block it is made of and the dungeon
/// types whose pool holds it. The conformance test holds this table to the JS's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuratedRecord {
    pub n: u32,
    pub base: &'static str,
    pub types: &'static [u8],
}

pub const CURATED_RECORDS: [CuratedRecord; 4] = [
    CuratedRecord { n: 1, base: "N0000023.RDB", types: &[0, 4, 8] },
    CuratedRecord { n: 2, base: "W0000016.RDB", types: &[5] },
    CuratedRecord { n: 3, base: "W0000021.RDB", types: &[4, 7] },
    CuratedRecord { n: 4, base: "N0000008.RDB", types: &[1, 2, 11, 13, 15] },
];

/// curatedSlot: half the game-made dungeons whose type's pool holds a record take the heaviest record (by its weight
/// off the map id) into one interior block that is not the start. Never a zone hall's (map id lane 0xf).
fn curated_slot(site: &DungeonSite, blocks: &[BlockRef]) -> Option<(usize, CuratedRecord)> {
    const LANE: u32 = 0xd1f5;
    if !site.game_made || site.keep_whole || site.map_id >> 28 == 0xf || blocks.is_empty() {
        return None;
    }
    let pool: Vec<CuratedRecord> =
        CURATED_RECORDS.iter().copied().filter(|r| r.types.contains(&site.dungeon_type)).collect();
    let id = site.map_id;
    if pool.is_empty() || hash32(&[id, LANE, 0]) as f64 / 4294967296.0 >= 0.5 {
        return None;
    }
    let slots: Vec<usize> = (0..blocks.len()).filter(|&j| !is_border(&blocks[j].name) && !blocks[j].starting).collect();
    if slots.is_empty() {
        return None;
    }
    let weight = |r: &CuratedRecord| hash32(&[id, LANE, 0x100 + r.n]);
    let rec = pool.iter().copied().reduce(|best, r| {
        if weight(&r) > weight(&best) || (weight(&r) == weight(&best) && r.n < best.n) {
            r
        } else {
            best
        }
    })?;
    Some((slots[(hash32(&[id, LANE, 2]) % slots.len() as u32) as usize], rec))
}

// --- Dungeons past the Bay: the lairs. ---

/// src/world/tamrielCountry.js COUNTRY_GRID: the grid's origin and size in world pixels.
const GRID_X0: i32 = 1024;
const GRID_Y0: i32 = 1024;
const GRID_W: i32 = 1 << 13;
const GRID_H: i32 = 4096;
const LAIR_SALT: u32 = 0xd0c7;
/// LAIR_LANE = COUNTRY_LANE (0x300) + COUNTRY_LANES (64).
const LAIR_LANE: u32 = 0x300 + 64;
pub const LAIR_CELL: i32 = 8;
const LAIR_COLS: i32 = GRID_W / LAIR_CELL;
const LAIR_ROWS: i32 = GRID_H / LAIR_CELL;
/// The location kinds a lair is made of: labyrinth, keep, ruin, graveyard (`LAIR_TYPES`).
pub const LAIR_TYPES: [u32; 4] = [4, 7, 10, 12];

/// lairCellOf: the cell a world pixel is in, or `None` off the grid.
pub fn lair_cell_of(px: i32, py: i32) -> Option<u32> {
    let (x, y) = (px + GRID_X0, py + GRID_Y0);
    if x < 0 || y < 0 || x >= LAIR_COLS * LAIR_CELL || y >= LAIR_ROWS * LAIR_CELL {
        return None;
    }
    Some(((y / LAIR_CELL) * LAIR_COLS + x / LAIR_CELL) as u32)
}

/// lairSite: the one world pixel of a cell a lair may stand on.
pub fn lair_site(c: u32) -> (i32, i32) {
    let (cx, cy) = (c % LAIR_COLS as u32, c / LAIR_COLS as u32);
    let h = hash32(&[LAIR_SALT, cx, cy, 1]);
    let px = (cx * LAIR_CELL as u32 + h % LAIR_CELL as u32) as i32 - GRID_X0;
    let py = (cy * LAIR_CELL as u32 + (h >> 3) % LAIR_CELL as u32) as i32 - GRID_Y0;
    (px, py)
}

/// lairPlaceId: a lair cell's map id.
pub fn lair_place_id(c: u32) -> u32 {
    (LAIR_LANE << 20) | 0x80000 | c
}

/// lairTemplates: the dungeons a lair copies, per kind (LAIR_TYPES order), in map-id order: a dungeon with blocks and
/// an interior block, never the main story's.
pub fn lair_templates(rows: &[Location]) -> Vec<(u32, Vec<&Location>)> {
    let list: Vec<&Location> = rows
        .iter()
        .filter(|l| {
            l.has_dungeon
                && l.dungeon.blocks.as_ref().is_some_and(|b| b.iter().any(|b| !is_border(&b.block_name)))
                && !is_main_story_dungeon(l.map_table_data.map_id as u32)
        })
        .collect();
    LAIR_TYPES
        .iter()
        .map(|&t| {
            let mut of: Vec<&Location> = list.iter().copied().filter(|l| l.map_table_data.location_type == t).collect();
            of.sort_by_key(|l| l.map_table_data.map_id as u32);
            (t, of)
        })
        .collect()
}

/// lairPick's template half: the cell's hash picks one of its kind's templates. (Its other half, whether the cell
/// stands a lair and of which kind, rolls on the climate's rates: the world's.)
pub fn lair_template_at<'a>(templates: &[(u32, Vec<&'a Location>)], kind: u32, c: u32) -> Option<&'a Location> {
    let list = &templates.iter().find(|(t, _)| *t == kind)?.1;
    let (cx, cy) = (c % LAIR_COLS as u32, c / LAIR_COLS as u32);
    (!list.is_empty()).then(|| list[(hash32(&[LAIR_SALT, cx, cy, 3]) % list.len() as u32) as usize])
}

/// A dungeon type's block pools: its interior blocks, the blocks a dungeon starts in and its border blocks, each name
/// once as first met.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LairPool {
    pub interior: Vec<BlockRef>,
    pub start: Vec<BlockRef>,
    pub border: Vec<BlockRef>,
}

/// lairPools: every template's blocks in map-id order, pooled by dungeon type.
pub fn lair_pools(templates: &[(u32, Vec<&Location>)]) -> HashMap<u8, LairPool> {
    let mut all: Vec<&Location> = templates.iter().flat_map(|(_, l)| l.iter().copied()).collect();
    all.sort_by_key(|l| l.map_table_data.map_id as u32);
    let mut out: HashMap<u8, (LairPool, HashSet<String>)> = HashMap::new();
    for l in all {
        let (pool, seen) = out.entry(l.map_table_data.dungeon_type).or_default();
        for b in l.dungeon.blocks.iter().flatten() {
            let r =
                BlockRef { name: b.block_name.clone(), x: b.x as i32, z: b.z as i32, starting: b.is_starting_block };
            let border = is_border(&b.block_name);
            let tag = if border {
                'b'
            } else if b.is_starting_block {
                's'
            } else {
                'i'
            };
            if seen.insert(format!("{tag}:{}", b.block_name)) {
                match tag {
                    'b' => pool.border.push(r.clone()),
                    's' => pool.start.push(r.clone()),
                    _ => pool.interior.push(r.clone()),
                }
            }
            if !border && b.is_starting_block && seen.insert(format!("i:{}", b.block_name)) {
                pool.interior.push(r);
            }
        }
    }
    out.into_iter().map(|(t, (p, _))| (t, p)).collect()
}

/// lairLayout: `count` interior blocks grown from (0, 0) on DFRandom seeded on `seed` (the lair's map id), the first
/// from the starting pool, each block once while the pool has another; then every open side closed by a border block.
/// `None` for a pool that cannot lay one.
pub fn lair_layout(pool: &LairPool, count: usize, seed: u32) -> Option<Vec<BlockRef>> {
    const SIDES: [(i32, i32); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];
    if pool.interior.is_empty() || pool.start.is_empty() || pool.border.is_empty() || count < 1 {
        return None;
    }
    let mut r = DfRandom(seed);
    let mut cells = vec![(0, 0)];
    let mut at: HashSet<(i32, i32)> = HashSet::from([(0, 0)]);
    let mut guard = 0;
    while cells.len() < count && guard < count * 64 {
        let (x, z) = cells[r.rand() as usize % cells.len()];
        let (dx, dz) = SIDES[r.rand() as usize % 4];
        if at.insert((x + dx, z + dz)) {
            cells.push((x + dx, z + dz));
        }
        guard += 1;
    }
    let mut laid: HashSet<String> = HashSet::new();
    let mut blocks: Vec<BlockRef> = Vec::new();
    for (i, &(x, z)) in cells.iter().enumerate() {
        let list = if i == 0 { &pool.start } else { &pool.interior };
        let mut j = r.rand() as usize % list.len();
        for _ in 0..list.len() {
            if !laid.contains(&list[j].name) {
                break;
            }
            j = (j + 1) % list.len();
        }
        laid.insert(list[j].name.clone());
        blocks.push(BlockRef { name: list[j].name.clone(), x, z, starting: i == 0 });
    }
    let mut closed: HashSet<(i32, i32)> = HashSet::new();
    for &(x, z) in &cells {
        for (dx, dz) in SIDES {
            let k = (x + dx, z + dz);
            if at.contains(&k) || !closed.insert(k) {
                continue;
            }
            let b = &pool.border[r.rand() as usize % pool.border.len()];
            blocks.push(BlockRef { name: b.name.clone(), x: k.0, z: k.1, starting: false });
        }
    }
    Some(blocks)
}

/// The lair of cell `c` copying `template` (synthesizeLairLocation's dungeon fields): its own map id (the texture
/// table's seed too), the climate where it stands and its plan (lairBlocksOf). `None` when its type's pool cannot
/// lay it.
pub fn lair_site_of(
    template: &Location,
    pools: &HashMap<u8, LairPool>,
    c: u32,
    world_climate: i32,
    climate_base: i32,
) -> Option<DungeonSite> {
    let count = template.dungeon.blocks.iter().flatten().filter(|b| !is_border(&b.block_name)).count();
    let map_id = lair_place_id(c);
    let blocks = lair_layout(pools.get(&template.map_table_data.dungeon_type)?, count, map_id)?;
    Some(DungeonSite {
        map_id,
        location_id: map_id,
        world_climate,
        climate_base,
        dungeon_type: template.map_table_data.dungeon_type,
        blocks,
        game_made: true,
        keep_whole: false,
    })
}

// --- The layout. ---

/// One laid block: its name, BLOCKS.BSA index, origin (x, z metres) and layout.
#[derive(Clone, Debug, PartialEq)]
pub struct LaidBlock {
    pub name: String,
    pub block_index: usize,
    pub origin: [f64; 2],
    pub starting: bool,
    pub layout: RdbLayout,
}

/// layoutDungeon's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct DungeonLayout {
    pub blocks: Vec<LaidBlock>,
    pub texture_table: [i32; 6],
    pub start_marker: Option<[f64; 3]>,
    pub enter_marker: Option<[f64; 3]>,
}

/// layoutDungeon over a plan's blocks. `doors_of` answers a model's door faces. A curated block lays its record's
/// base (named departure, module docs).
pub fn layout_dungeon(
    blocks_file: &BlocksFile,
    site: &DungeonSite,
    plan: &[BlockRef],
    mut doors_of: impl FnMut(u32) -> Vec<ModelDoor>,
) -> Result<DungeonLayout, String> {
    let mut out = DungeonLayout {
        blocks: Vec::new(),
        texture_table: texture_table_classic(site.location_id, site.world_climate),
        start_marker: None,
        enter_marker: None,
    };
    for b in plan {
        // a curated block is made of its base (curatedBlockOf) and laid under its own index and position
        let rec = curated::curated_by_name(&b.name, curated::curated_records());
        let name = rec.map_or(b.name.as_str(), |r| r.base.as_str());
        let base_index = blocks_file.block_index(name).ok_or_else(|| format!("block not found: {}", b.name))?;
        let df = blocks_file.block(base_index).map_err(|e| e.0)?;
        let rdb = df.rdb_block.as_ref().ok_or_else(|| format!("{name} is no RDB block"))?;
        let layout = match rec {
            Some(r) => {
                let n = r.n as usize;
                let made = curated::curated_block_of(rdb, r);
                let (index, position) = (CURATED_BLOCK_INDEX + n, CURATED_POSITION + n * CURATED_POSITION_STEP);
                (index, layout_rdb_block_doors(&made, index, position, b.starting, &mut doors_of))
            }
            None => (base_index, layout_rdb_block_doors(rdb, base_index, df.position, b.starting, &mut doors_of)),
        };
        let (index, layout) = layout;
        let origin = [b.x as f64 * RDB_SIDE, b.z as f64 * RDB_SIDE];
        if b.starting {
            let moved = |m: [f64; 3]| [m[0] + origin[0], m[1], m[2] + origin[1]];
            out.start_marker = layout.start_marker.map(moved).or(out.start_marker);
            out.enter_marker = layout.enter_marker.map(moved).or(out.enter_marker);
        }
        out.blocks.push(LaidBlock { name: b.name.clone(), block_index: index, origin, starting: b.starting, layout });
    }
    remove_overlapping_doors(&mut out.blocks);
    Ok(out)
}

/// RemoveOverlappingDoors: seeded with each block's first dungeon-exit door centre (its building matrix only, no block
/// origin, as DFU has it), every action door within 1.4 m of a kept one is disabled; the rest join the registry.
fn remove_overlapping_doors(blocks: &mut [LaidBlock]) {
    let mut registry: Vec<[f64; 3]> = blocks
        .iter()
        .filter_map(|b| b.layout.exit_doors.iter().find(|d| d.door_type == DoorType::DungeonExit))
        .map(|d| transform_point(&d.matrix, d.centre))
        .collect();
    for b in blocks.iter_mut() {
        let origin = b.origin;
        for (door, info) in b.layout.action_doors.iter().zip(b.layout.door_info.iter_mut()) {
            let m = door.matrix;
            let pos = [m[12] as f64 + origin[0], m[13] as f64, m[14] as f64 + origin[1]];
            let near = registry.iter().any(|p| js_hypot(&[pos[0] - p[0], pos[1] - p[1], pos[2] - p[2]]) < 1.4);
            if near {
                info.disabled = true;
            } else {
                registry.push(pos);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dfrandom_is_dfus() {
        // srand(1): next = 1103515245 + 12345 = 1103527590 -> bits 16..30 = 16838 (C's own first rand()).
        assert_eq!(DfRandom(1).rand(), 16838);
    }

    #[test]
    fn lair_ids_round_their_cells() {
        let c = lair_cell_of(1400, 250).unwrap();
        let (px, py) = lair_site(c);
        assert_eq!(lair_cell_of(px, py), Some(c));
        assert_eq!(lair_place_id(c) >> 20, 0x340);
        assert_eq!(lair_cell_of(-2000, 0), None);
    }

    #[test]
    fn small_plan_is_the_plus() {
        let b = |n: &str, s| BlockRef { name: n.into(), x: 0, z: 0, starting: s };
        let blocks = vec![b("N1.RDB", true), b("N2.RDB", false), b("N3.RDB", false)]
            .into_iter()
            .chain((0..6).map(|i| b(&format!("B{i}.RDB"), false)))
            .collect();
        let site = DungeonSite {
            map_id: 42,
            location_id: 7,
            world_climate: 231,
            climate_base: 300,
            dungeon_type: 0,
            blocks,
            game_made: false,
            keep_whole: false,
        };
        let p = plan_dungeon(&site, DungeonSize::Small, false);
        assert_eq!(p.size, DungeonSize::Small);
        let cells: Vec<_> = p.blocks.iter().map(|b| (b.x, b.z, is_border(&b.name))).collect();
        assert_eq!(cells, vec![(0, 0, false), (0, -1, true), (-1, 0, true), (1, 0, true), (0, 1, true)]);
        assert!(p.blocks[0].starting && p.blocks[1..].iter().all(|b| !b.starting));
        // Eight blocks or fewer: medium keeps the list whole.
        let mut short = site.clone();
        short.blocks.truncate(8);
        assert_eq!(plan_dungeon(&short, DungeonSize::Medium, false).size, DungeonSize::Full);
        // No border block to draw from: kept whole, never a panic.
        let mut inner = site.clone();
        inner.blocks.retain(|b| !is_border(&b.name));
        inner.blocks.extend((0..4).map(|i| b(&format!("N{i}X.RDB"), false)));
        assert_eq!(plan_dungeon(&inner, DungeonSize::Small, false).size, DungeonSize::Full);
    }
}
