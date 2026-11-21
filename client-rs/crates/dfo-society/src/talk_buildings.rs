//! A town's buildings as the talk window and the hosts read them (`src/systems/talk/talkTopics.js`, DFU's
//! RMBLayout.GetCompleteBuildingData and TalkManager.GetBuildingList): the named-building pool each block draws
//! from, every building with its key, the building directory the Where-is topics list, and the questor pool's feed.
//!
//! The pool: the location's exterior building list is drawn from in block order. Each named-type block building
//! takes the first unused entry of its type, with that entry's seed, faction and quality. Building names come
//! through [`BuildingNamer`], a building's people through [`BuildingPeople`], and a world-data mod's replacements
//! through [`BuildingReplacements`].

use crate::talk::make_building_key;

/// `BUILDING_TYPES` the pool reads.
pub mod building_type {
    pub const GUILD_HALL: i64 = 11;
}

/// `NAMED_BUILDING_TYPES`: the types that draw from the pool and carry a name.
pub const NAMED_BUILDING_TYPES: [i64; 15] = [0, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
/// `UNCARRIED_GUILD_FACTIONS`: a mod's guild this game has no hall for (the Archaeologists Guild).
pub const UNCARRIED_GUILD_FACTIONS: [i64; 1] = [1000];
/// The Order of the Raven's hall: a block building named this is a guild hall of faction 414.
pub const RAVEN_HALL: &str = "KRAVE01.HS2";
/// `GLOBAL_SCALE`, `RMB_DIMENSION`, `RMB_SIDE`: the block's size in world units.
pub const GLOBAL_SCALE: f64 = 0.025;
pub const RMB_DIMENSION: f64 = 4096.0;
pub const RMB_SIDE: f64 = RMB_DIMENSION * GLOBAL_SCALE;

/// `isNamedBuildingType(t)`.
pub fn is_named_building_type(t: i64) -> bool {
    NAMED_BUILDING_TYPES.contains(&t)
}

/// One DFLocation.BuildingData record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildingData {
    pub name_seed: i64,
    pub service_time_limit: i64,
    pub unknown: i64,
    pub unknown2: i64,
    pub unknown3: i64,
    pub unknown4: i64,
    pub faction_id: i64,
    pub sector: i64,
    pub location_id: i64,
    pub building_type: i64,
    pub quality: i64,
}

/// A block building's first 3D object.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
    pub model_id: String,
    pub model_id_num: i64,
}

/// One RMB subrecord, as the directory reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubRecord {
    pub x_pos: f64,
    pub z_pos: f64,
    pub y_rotation: f64,
    /// The exterior's first 3D object (`None`: it has none).
    pub model: Option<Model>,
    /// The interior was made by the game rather than read.
    pub interior_made: bool,
    /// The interior header's 3D object count (`None`: no header).
    pub interior_models: Option<i64>,
    /// `footprintM2`: a made building's ground, for its home price.
    pub footprint_m2: Option<f64>,
}

/// `hasInteriorModels(sub)`: a room that can be laid out (a crypt's cannot). No subrecord, or no header, reads yes.
pub fn has_interior_models(sub: Option<&SubRecord>) -> bool {
    sub.is_none_or(|s| s.interior_made || s.interior_models != Some(0))
}

fn footprint(sub: Option<&SubRecord>) -> Option<f64> {
    sub.and_then(|s| s.footprint_m2).filter(|f| *f > 0.0)
}

/// One parsed RMB block, shared by every instance of it in a town.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DfBlock {
    pub name: String,
    pub index: i64,
    /// The block names its own buildings (the Imperial City's fabric) and draws nothing from the pool.
    pub own_named_buildings: bool,
    /// The FLD header's 32-slot building list.
    pub building_data_list: Vec<BuildingData>,
    /// `numBlockDataRecords` (`None`: the subrecords' count).
    pub num_block_data_records: Option<usize>,
    pub other_names: Option<Vec<String>>,
    pub sub_records: Vec<SubRecord>,
}

/// `blockBuildingCount(dfBlock)`: the buildings DFU scans, the parsed record count.
pub fn block_building_count(b: &DfBlock) -> usize {
    b.num_block_data_records.unwrap_or(b.sub_records.len())
}

/// One block laid out in the town's grid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockInstance {
    pub x: i32,
    pub y: i32,
    pub origin_x: f64,
    pub origin_z: f64,
    /// Its parsed block, an index into the town's [`DfBlock`]s.
    pub df_block: usize,
}

/// A world-data mod's building replacement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Replacement {
    pub faction_id: i64,
    pub quality: i64,
    pub name_seed: i64,
    pub building_type: i64,
}

/// `worldDataDoor().getBuildingReplacementData(blockName, blockIndex, record)`.
pub trait BuildingReplacements {
    fn replacement(&mut self, block_name: &str, block_index: i64, record: usize) -> Option<Replacement>;
}

/// No mod's replacements.
pub struct NoReplacements;
impl BuildingReplacements for NoReplacements {
    fn replacement(&mut self, _: &str, _: i64, _: usize) -> Option<Replacement> {
        None
    }
}

/// The pool's draw: each block instance's merged list, and the location entries each block drew and kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedDraw {
    pub merged: Vec<Vec<BuildingData>>,
    pub drawn: Vec<Vec<BuildingData>>,
}

/// `drawNamedBuildings(exteriorBuildings, blocks, { locationIndex })`: the pool merge, per block instance in order.
pub fn draw_named_buildings(
    exterior: &[BuildingData],
    blocks: &[BlockInstance],
    df_blocks: &[DfBlock],
    location_index: i64,
    mods: &mut dyn BuildingReplacements,
) -> NamedDraw {
    let mut pool: Vec<(&BuildingData, bool)> = exterior
        .iter()
        .filter(|b| is_named_building_type(b.building_type))
        .filter(|b| !(b.building_type == building_type::GUILD_HALL && UNCARRIED_GUILD_FACTIONS.contains(&b.faction_id)))
        .map(|b| (b, false))
        .collect();
    let mut out = NamedDraw::default();
    for b in blocks {
        let Some(df) = df_blocks.get(b.df_block) else {
            out.merged.push(Vec::new());
            out.drawn.push(Vec::new());
            continue;
        };
        let mut list = df.building_data_list.clone();
        let mut drawn_here = Vec::new();
        if df.own_named_buildings {
            out.merged.push(list);
            out.drawn.push(drawn_here);
            continue;
        }
        // DFU scans the parsed records, not the 32 slots: a slot past them must not steal a draw
        let count = list.len().min(block_building_count(df));
        for (i, entry) in list.iter_mut().enumerate().take(count) {
            if !is_named_building_type(entry.building_type) {
                continue;
            }
            let at = pool.iter().position(|(d, used)| !used && d.building_type == entry.building_type);
            if let Some(k) = at {
                pool[k].1 = true;
                let item = pool[k].0;
                entry.name_seed = item.name_seed;
                entry.faction_id = item.faction_id;
                entry.sector = item.sector;
                entry.location_id = item.location_id;
                entry.quality = item.quality;
            }
            // a replacement naming a faction hands its draw back
            if let Some(r) = mods.replacement(&df.name, df.index, i) {
                if r.faction_id != 0 {
                    if let Some(k) = at {
                        pool[k].1 = false;
                    }
                    entry.faction_id = r.faction_id;
                    entry.quality = r.quality;
                    entry.name_seed = (r.name_seed + location_index) & 0xffff;
                }
                entry.building_type = r.building_type;
            }
            if df.other_names.as_ref().and_then(|n| n.get(i)).is_some_and(|n| n == RAVEN_HALL) {
                entry.building_type = building_type::GUILD_HALL;
                entry.faction_id = 414;
            }
            if let Some(k) = at.filter(|&k| pool[k].1) {
                drawn_here.push(pool[k].0.clone());
            }
        }
        out.merged.push(list);
        out.drawn.push(drawn_here);
    }
    out
}

/// `mergeNamedBuildings`: the draw's merged lists.
pub fn merge_named_buildings(
    exterior: &[BuildingData],
    blocks: &[BlockInstance],
    df_blocks: &[DfBlock],
    location_index: i64,
    mods: &mut dyn BuildingReplacements,
) -> Vec<Vec<BuildingData>> {
    draw_named_buildings(exterior, blocks, df_blocks, location_index, mods).merged
}

/// An exterior door: its block, its building's record and where it stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Door {
    pub df_block: usize,
    pub record_index: usize,
    pub position: [f64; 3],
}

/// Which block instance a door belongs to: repeated blocks share one parse, so the position picks.
fn block_instance_of(blocks: &[BlockInstance], d: &Door) -> Option<usize> {
    let cands: Vec<usize> = (0..blocks.len()).filter(|&i| blocks[i].df_block == d.df_block).collect();
    if cands.len() == 1 {
        return cands.first().copied();
    }
    let inside = |b: &BlockInstance| {
        d.position[0] >= b.origin_x - 1.0
            && d.position[0] < b.origin_x + RMB_SIDE + 1.0
            && d.position[2] >= b.origin_z - 1.0
            && d.position[2] < b.origin_z + RMB_SIDE + 1.0
    };
    cands.iter().copied().find(|&i| inside(&blocks[i])).or_else(|| cands.first().copied())
}

/// A building found at its door: its merged data, key, model, whether its room can be laid out, its ground.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoorBuilding {
    pub data: BuildingData,
    pub building_key: i64,
    pub model_id_num: Option<i64>,
    pub has_interior: bool,
    pub footprint_m2: Option<f64>,
}

/// `buildingDataForDoor(exteriorBuildings, blocks, door, { locationIndex })`: the shop identity behind a door.
pub fn building_data_for_door(
    exterior: &[BuildingData],
    blocks: &[BlockInstance],
    df_blocks: &[DfBlock],
    door: &Door,
    location_index: i64,
    mods: &mut dyn BuildingReplacements,
) -> Option<DoorBuilding> {
    let merged = merge_named_buildings(exterior, blocks, df_blocks, location_index, mods);
    let inst = block_instance_of(blocks, door)?;
    let data = merged.get(inst)?.get(door.record_index)?.clone();
    let b = blocks.get(inst)?;
    let sub = df_blocks.get(b.df_block).and_then(|d| d.sub_records.get(door.record_index));
    Some(DoorBuilding {
        data,
        building_key: make_building_key(b.x, b.y, door.record_index as i32),
        model_id_num: sub.and_then(|s| s.model.as_ref()).map(|m| m.model_id_num),
        has_interior: has_interior_models(sub),
        footprint_m2: footprint(sub),
    })
}

/// One building of a location, with its key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocationBuilding {
    pub data: BuildingData,
    pub building_key: i64,
    pub record_index: usize,
    pub model_id: Option<String>,
    pub model_id_num: Option<i64>,
    pub has_interior: bool,
    pub footprint_m2: Option<f64>,
}

/// Each block's buildings in order: its index, its merged list's records up to the parsed count.
fn each_building<'a>(
    merged: &'a [Vec<BuildingData>],
    blocks: &'a [BlockInstance],
    df_blocks: &'a [DfBlock],
) -> impl Iterator<Item = (&'a BlockInstance, Option<&'a DfBlock>, usize, &'a BuildingData)> {
    blocks.iter().enumerate().flat_map(move |(bi, b)| {
        let list = merged.get(bi).map_or(&[][..], |l| &l[..]);
        let df = df_blocks.get(b.df_block);
        let count = list.len().min(df.map_or(list.len(), block_building_count));
        list.iter().take(count).enumerate().map(move |(i, d)| (b, df, i, d))
    })
}

/// `locationBuildings(exteriorBuildings, blocks, { locationIndex })`: every building, each with its key.
pub fn location_buildings(
    exterior: &[BuildingData],
    blocks: &[BlockInstance],
    df_blocks: &[DfBlock],
    location_index: i64,
    mods: &mut dyn BuildingReplacements,
) -> Vec<LocationBuilding> {
    let merged = merge_named_buildings(exterior, blocks, df_blocks, location_index, mods);
    each_building(&merged, blocks, df_blocks)
        .map(|(b, df, i, d)| {
            let sub = df.and_then(|x| x.sub_records.get(i));
            let model = sub.and_then(|s| s.model.as_ref());
            LocationBuilding {
                data: d.clone(),
                building_key: make_building_key(b.x, b.y, i as i32),
                record_index: i,
                model_id: model.map(|m| m.model_id.clone()),
                model_id_num: model.map(|m| m.model_id_num),
                has_interior: has_interior_models(sub),
                footprint_m2: footprint(sub),
            }
        })
        .collect()
}

/// `generateBuildingName(seed, type, { ...nameOpts, factionId })`: the town's names (the location, region and
/// ruler the caller closed over).
pub trait BuildingNamer {
    fn name(&mut self, name_seed: i64, building_type: i64, faction_id: i64) -> Option<String>;
}

/// A building's people (`staticNpcData` over the interior cast's people records), as the questor pool reads them.
pub trait BuildingPeople {
    type Npc;
    /// The people of a block's building `record`, keyed `building_key` (empty for a room with no cast).
    fn people(&mut self, df_block: &DfBlock, record: usize, building_key: i64) -> Vec<Self::Npc>;
}

/// One building of the questor pool's feed.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestorBuilding<N> {
    pub building_type: i64,
    pub building_key: i64,
    pub is_named_building: bool,
    pub building_name: Option<String>,
    pub faction_id: i64,
    pub npcs: Vec<N>,
}

/// `questorCandidateBuildings(exteriorBuildings, blocks, opts)`: every building with its people, the feed the "any
/// work" pool is built from.
pub fn questor_candidate_buildings<P: BuildingPeople>(
    exterior: &[BuildingData],
    blocks: &[BlockInstance],
    df_blocks: &[DfBlock],
    location_index: i64,
    mods: &mut dyn BuildingReplacements,
    namer: &mut dyn BuildingNamer,
    people: &mut P,
) -> Vec<QuestorBuilding<P::Npc>> {
    let merged = merge_named_buildings(exterior, blocks, df_blocks, location_index, mods);
    let mut out = Vec::new();
    for (b, df, i, d) in each_building(&merged, blocks, df_blocks) {
        let building_key = make_building_key(b.x, b.y, i as i32);
        let npcs = df.map_or_else(Vec::new, |df| people.people(df, i, building_key));
        out.push(QuestorBuilding {
            building_type: d.building_type,
            building_key,
            is_named_building: is_named_building_type(d.building_type),
            building_name: namer.name(d.name_seed, d.building_type, d.faction_id),
            faction_id: d.faction_id,
            npcs,
        });
    }
    out
}

/// One row of the talk window's building directory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirectoryBuilding {
    pub name: Option<String>,
    pub building_type: i64,
    pub faction_id: i64,
    pub quality: i64,
    /// Location-local world units: the block's origin plus the subrecord's position.
    pub position: [f64; 3],
    pub building_key: i64,
}

/// `buildingPosition(sub)`: a subrecord's position in its block.
pub fn building_position(sub: Option<&SubRecord>) -> [f64; 3] {
    let (x, z) = sub.map_or((0.0, 0.0), |s| (s.x_pos, s.z_pos));
    [x * GLOBAL_SCALE, 0.0, (RMB_DIMENSION - z) * GLOBAL_SCALE]
}

/// `buildBuildingDirectory(exteriorBuildings, blocks, nameOpts)`: every building of the location, named, keyed and
/// placed, as the Where-is topics list them.
pub fn build_building_directory(
    exterior: &[BuildingData],
    blocks: &[BlockInstance],
    df_blocks: &[DfBlock],
    location_index: i64,
    mods: &mut dyn BuildingReplacements,
    namer: &mut dyn BuildingNamer,
) -> Vec<DirectoryBuilding> {
    let merged = merge_named_buildings(exterior, blocks, df_blocks, location_index, mods);
    let mut out = Vec::new();
    for (b, df, i, d) in each_building(&merged, blocks, df_blocks) {
        let p = building_position(df.and_then(|x| x.sub_records.get(i)));
        // the directory places a building by the last block laid at its grid cell
        let at = blocks.iter().rev().find(|o| o.x == b.x && o.y == b.y).unwrap_or(b);
        out.push(DirectoryBuilding {
            name: namer.name(d.name_seed, d.building_type, d.faction_id),
            building_type: d.building_type,
            faction_id: d.faction_id,
            quality: d.quality,
            position: [at.origin_x + p[0], p[1], at.origin_z + p[2]],
            building_key: make_building_key(b.x, b.y, i as i32),
        });
    }
    out
}
