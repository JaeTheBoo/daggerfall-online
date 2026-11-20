//! Binding a quest's Places and Persons to the world (`place.js` and `person.js`, the paths a parse takes when a world
//! is bound): which town, building or dungeon a Place is, and which NPC a Person is, their name and home.
//!
//! The crate reads no game file. Everything the binding asks of the map, the blocks, the factions and the name
//! generator it asks through [`Places`], one question a method, each as narrow as the JS asks it. With no `Places`
//! bound ([`crate::World::places`] answers `None`) nothing is bound and the quest runs as the JS headless parse does.
//!
//! Every draw is the quest's own dice, tagged as the JS function that draws it (`place._range`, `person._range`,
//! `person._assignGender`, `person._getFactionTypeFactionID`, `person._assignHomeTown`).
//!
//! Not here: the load-time and party paths that choose a site again (`reseatMovedSite`, `repickHomedSite`,
//! `reseatMovedQuestor`, `keepOwnSite`, `mendCuratedMarkers`, `nameSiteAgain`, `fitSiteToBuild`).

use crate::resource::{
    parse_resource, DeclKind, Marker, ParseCtx, Place, Resource, ResourceKind, Scope, Site,
};
use crate::text::{err, parse_int, QResult, Symbol};
use crate::{Dice, Quest, QuestTables};

/// A map pixel.
pub type Pixel = (f64, f64);

/// A location as the binding reads it (a loaded one: the world answers `None` for any other).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Location {
    /// Its region.
    pub region: i32,
    /// Its map id: the whole-Tamriel key the binding keys every other question on.
    pub map_id: i64,
    /// Its exterior record's location id, `None` where it has no exterior record.
    pub location_id: Option<i64>,
    /// Its region's name.
    pub region_name: String,
    /// Its name.
    pub name: String,
    /// Its map table row's pixel, `None` for a row that carries no place.
    pub pixel: Option<Pixel>,
    /// Its pixel where it lies past the Iliac Bay (`siteWorldPixel`), else `None`.
    pub world_pixel: Option<Pixel>,
    /// It has a dungeon.
    pub has_dungeon: bool,
    /// How many buildings its directory lists.
    pub buildings: usize,
    /// The building types its directory lists (MAPS.BSA's, which can be wrong: the block walk decides).
    pub directory: Vec<i64>,
}

/// A row of a region's map table.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RegionRow {
    /// The row's map id.
    pub map_id: i64,
    /// `DFRegion.LocationTypes`.
    pub location_type: i32,
    /// The dungeon type, 0..18 (255 none).
    pub dungeon_type: i32,
    /// The row's pixel, `None` where it carries no place.
    pub pixel: Option<Pixel>,
}

/// A region's map table: `rows.len()` is its location count; a row the table lacks is `None`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Region {
    /// The region's name.
    pub name: String,
    /// Its rows, by location index.
    pub rows: Vec<Option<RegionRow>>,
}

/// A building of a town's blocks, as the site walk sees it (the directory merged with each block's records).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TownBuilding {
    /// Its building key.
    pub key: i64,
    /// `DFLocation.BuildingTypes`.
    pub building_type: i64,
    /// Its faction id, 0 for none.
    pub faction_id: i64,
    /// The seed its name is drawn from.
    pub name_seed: i64,
    /// How many quest spawn markers its interior holds.
    pub spawn: usize,
    /// How many quest item markers its interior holds.
    pub item: usize,
}

/// A building of a capital slice's sites index (`townSitesIndex`): one holding a quest marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SiteEntry {
    /// Its building type.
    pub building_type: i64,
    /// Its faction id.
    pub faction_id: i64,
    /// Its building key.
    pub key: i64,
}

/// A fixed site's building (a Quests-Places `permanent` row naming a building by location id).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct FixedBuilding {
    /// Its key, 0 where its block holds no record of it.
    pub key: i64,
    /// Its quest spawn markers.
    pub spawn: Vec<[f64; 3]>,
    /// Its quest item markers.
    pub item: Vec<[f64; 3]>,
}

/// Where the player is inside.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Inside {
    /// Outdoors.
    #[default]
    Outside,
    /// In a building.
    Building {
        /// Its key.
        key: i64,
        /// Its type.
        building_type: i64,
        /// Its faction id.
        faction_id: i64,
        /// Its name.
        name: String,
    },
    /// In a dungeon.
    Dungeon {
        /// Its name.
        name: String,
        /// Its dungeon type.
        dungeon_type: i32,
    },
}

/// The fields of a FACTION.TXT record the binding reads.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Faction {
    /// Its id.
    pub id: i32,
    /// Its parent's id.
    pub parent: i32,
    /// `FactionFile.FactionTypes`.
    pub faction_type: i32,
    /// Its name.
    pub name: String,
    /// `FactionFile.FactionRaces`.
    pub race: i32,
    /// A male member's flat (archive << 7 | record).
    pub flat1: i32,
    /// A female member's flat.
    pub flat2: i32,
    /// Its children's ids.
    pub children: Vec<i32>,
    /// Its ruler (GetRulerTitle's number; even rulers are female).
    pub ruler: i32,
    /// The seed its ruler's name is drawn from.
    pub ruler_name_seed: i64,
}

/// A static NPC's identity (`StaticNPC.NPCData`): the first four fields are the ones a click is matched on.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct NpcData {
    /// The person record's position hash.
    pub hash: i64,
    /// The location's map id.
    pub map_id: i64,
    /// The name seed.
    pub name_seed: i64,
    /// The building's key, 0 outdoors.
    pub building_key: i64,
    /// Its faction id.
    pub faction_id: i32,
    /// 0 male, 1 female.
    pub gender: i32,
    /// The town layout the building key names a building in, where it is not the classic one.
    pub layout: Option<String>,
    /// Its other fields as the JS keeps them (`flags`, `race`, `context` ...), zero where absent.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A site another quest holds (`getAllActiveQuestSites`): the binding keeps off it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SiteKey {
    /// 1 town, 2 dungeon, 3 building.
    pub site_type: i32,
    /// Its map id.
    pub map_id: i64,
    /// Its building key.
    pub building_key: i64,
    /// Its layout.
    pub layout: Option<String>,
}

/// The world as a quest's binding asks it. Each method mirrors one question of `place.js` / `person.js` to its
/// `world`; the defaults are a world with nothing in it.
/// A building a questor may be seated in (`questorCandidateBuildings`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct QuestorBuilding {
    /// Its key.
    pub building_key: i64,
    /// Its name.
    pub building_name: String,
    /// A named building (`isNamedBuilding`).
    pub is_named_building: bool,
    /// Its faction.
    pub faction_id: i64,
    /// The people standing in it, as a click mints their record (their look in `extra`: `billboardArchiveIndex`,
    /// `billboardRecordIndex`).
    pub npcs: Vec<NpcData>,
}

#[allow(unused_variables)]
pub trait Places {
    // ---- where the player is ----
    /// The location the player stands in (`currentLocation`), `None` in the wilderness.
    fn current_location(&self) -> Option<Location>;
    /// The player's region (`currentRegionIndex`).
    fn current_region_index(&self) -> i32;
    /// The region's name as the world shows it (`currentRegionName`).
    fn current_region_name(&self) -> String {
        String::new()
    }
    /// The player's location's index in its region, -1 for none.
    fn current_location_index(&self) -> i32 {
        -1
    }
    /// The player's map pixel (the travel reckoning's), `None` where it is not known.
    fn player_pixel(&self) -> Option<Pixel> {
        None
    }
    /// What the player is inside.
    fn player_inside(&self) -> Inside {
        Inside::Outside
    }
    /// Inside a location's rectangle.
    fn player_in_location_rect(&self) -> bool {
        false
    }
    /// Nearby quests is on (`questReachOn`): remote sites are drawn near the player.
    fn nearby_quests(&self) -> bool {
        false
    }

    // ---- the map ----
    /// How many regions the map has (MAPS.BSA's and those past the Bay).
    fn region_count(&self) -> i32 {
        0
    }
    /// A region's map table.
    fn region(&self, region: i32) -> Option<Region>;
    /// A location by region and index, `None` where it is not loaded.
    fn location(&self, region: i32, index: usize) -> Option<Location>;
    /// A location by its location id (`GetQuestLocation`), the first in region order.
    fn location_by_id(&self, location_id: i64) -> Option<Location> {
        None
    }
    /// A start's own site (`startSiteOfId`): `None` when `p1` names no start, `Some(None)` when the world stands no
    /// dungeon for it yet.
    fn start_site(&self, p1: i64) -> Option<Option<Location>> {
        None
    }
    /// A town's buildings, in the walk's order.
    fn town_buildings(&self, map_id: i64) -> Vec<TownBuilding> {
        Vec::new()
    }
    /// A building's quest spawn and item markers (its interior's, where the town packs moved one, the moved spot).
    fn building_markers(&self, map_id: i64, key: i64) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        (Vec::new(), Vec::new())
    }
    /// A fixed site's building: the one of the location whose location id is `location_id`.
    fn fixed_building(&self, map_id: i64, location_id: i64) -> Option<FixedBuilding> {
        None
    }
    /// A dungeon's quest spawn and item markers, as the dungeon is built (a re-laid one's border blocks left out).
    fn dungeon_markers(&self, map_id: i64) -> (Vec<Marker>, Vec<Marker>) {
        (Vec::new(), Vec::new())
    }
    /// A dungeon no random quest may take: the main story's, or one the open zone seals online.
    fn dungeon_barred(&self, map_id: i64) -> bool {
        false
    }
    /// A capital slice's sites index, where the world keeps one for the row (else `None`).
    fn slice_sites(&self, region: i32, index: usize) -> Option<Vec<SiteEntry>> {
        None
    }
    /// The other slices of the capital `map_id` is a slice of, nearest first, that can give a search of `p2`/`p3`
    /// ([`site_index_gives`]).
    fn capital_slices_near(&self, map_id: i64, p2: i64, p3: i64) -> Vec<Location> {
        Vec::new()
    }
    /// The town mods laid this town with fewer buildings a search of `p2`/`p3` could take than its own layout.
    fn mods_took_kind(&self, map_id: i64, p2: i64, p3: i64) -> bool {
        false
    }
    /// The town mods left fewer of the region's towns able to give the site than its own layouts.
    fn mods_took_kind_from_region(&self, region: i32, required: i64, p2: i64, p3: i64) -> bool {
        false
    }
    /// The player owns the house.
    fn house_owned(&self, key: i64) -> bool {
        false
    }
    /// A player's home online.
    fn player_home(&self, map_id: i64, key: i64) -> bool {
        false
    }
    /// The layout the town stands in now, `None` for the classic one.
    fn layout_stamp(&self, map_id: i64) -> Option<String> {
        None
    }
    /// A building site chosen in `layout` names the same building in the town as it stands (`recordStands`).
    fn record_stands(&self, map_id: i64, layout: Option<&str>) -> bool {
        true
    }
    /// The town's pin could not be honoured this session (`recordHeldBack`): its records sleep.
    fn record_held_back(&self, map_id: i64, layout: Option<&str>) -> bool {
        false
    }
    /// The town a site names, as the world serves it now (`siteTown`: its region's name lookup), with an exterior.
    fn site_town(&self, region: i32, name: &str) -> Option<Location> {
        let rows = self.region(region)?.rows.len();
        let index = (0..rows)
            .rev()
            .find(|&i| self.map_name(region, i).as_deref() == Some(name))?;
        self.location(region, index)
            .filter(|l| l.location_id.is_some())
    }
    /// DFRandom's state (`getSeed`), which a shared re-seat's residence name sets and puts back.
    fn name_seed(&self) -> i32 {
        0
    }
    /// Sets DFRandom's state (`setSeed`).
    fn set_name_seed(&mut self, seed: i32) {}
    /// Moves a building site's markers as the marker curation moves them (`curateSiteMarkers`) - `site` is the
    /// `siteDetails` - in the building its key names as its town stands; answers how many moved.
    fn curate_site_markers(&mut self, site: &mut serde_json::Value) -> usize {
        0
    }
    /// The town's people a questor may be seated among, by building (`questorCandidateBuildings`).
    fn questor_candidate_buildings(
        &mut self,
        map_id: i64,
        region: i32,
        location: &str,
    ) -> Vec<QuestorBuilding> {
        Vec::new()
    }
    /// The faction is a guild service's (`hasGuildService`): its questor is found by that service.
    fn has_guild_service(&self, faction_id: i32) -> bool {
        false
    }
    /// A building of the quest's own guild (`_ofQuestGuild`): its faction is the quest's, or that one's parent or child.
    fn of_quest_guild(&self, quest_faction: i32, building_faction: i64) -> bool {
        false
    }

    // ---- names ----
    /// A building's name (`generateBuildingName`), never a residence's.
    fn building_name(
        &self,
        map_id: i64,
        name_seed: i64,
        building_type: i64,
        faction_id: i64,
    ) -> String {
        String::new()
    }
    /// The name bank of a region.
    fn name_bank(&self, region: i32) -> i32 {
        0
    }
    /// A surname drawn from the name generator's running state (DFRandom), `""` for a bank with none.
    fn residence_surname(&mut self, bank: i32) -> String {
        String::new()
    }
    /// A first name drawn from the name generator's running state.
    fn first_name(&mut self, bank: i32, gender: i32) -> String {
        String::new()
    }
    /// A person's full name: the name generator seeded with `seed`.
    fn person_name(&mut self, bank: i32, gender: i32, seed: i64) -> String {
        String::new()
    }
    /// A race's name as shown (`RaceTemplate.Name`).
    fn race_name(&self, race: i32) -> Option<String> {
        None
    }
    /// A flat's caption (FLATS.CFG), `None` where it has none.
    fn flat_caption(&self, archive: i32, record: i32) -> Option<String> {
        None
    }

    // ---- factions ----
    /// A faction's record.
    fn faction(&self, id: i32) -> Option<Faction> {
        None
    }
    /// The ids of every faction of a type, in the store's order.
    fn factions_of_type(&self, faction_type: i32) -> Vec<i32> {
        Vec::new()
    }
    /// The region's people (`currentRegionPeople`), -1 for none.
    fn region_people(&self) -> i32 {
        -1
    }
    /// The region's court, -1 for none.
    fn region_court(&self) -> i32 {
        -1
    }
    /// The region's province faction, -1 for none.
    fn region_faction(&self) -> i32 {
        -1
    }
    /// The region's vampire clan, -1 for none.
    fn region_vampire_clan(&self) -> i32 {
        -1
    }
    /// The player's vampire clan, -1 for none.
    fn player_vampire_clan(&self) -> i32 {
        -1
    }
    /// The region's race (a `RACES` value), -1 for none.
    fn region_race(&self) -> i32 {
        -1
    }

    // ---- what the message macros read ----
    /// A region's name as shown.
    fn region_name(&self, region: i32) -> Option<String> {
        self.region(region).map(|r| r.name)
    }
    /// The region of this name (`getRegionIndex`).
    fn region_index(&self, name: &str) -> Option<i32> {
        None
    }
    /// A province's own name, where `region` is a province's past the Bay (`%lp`).
    fn province_name(&self, region: i32) -> Option<String> {
        None
    }
    /// `FindFactionByTypeAndRegion`: the first faction of the type in the region, else the last of the type in none.
    fn faction_by_type_and_region(&self, faction_type: i32, region: i32) -> Option<Faction> {
        None
    }
    /// The region's dominant temple's faction id (MapsFile.RegionTemples), 0 for none.
    fn region_temple(&self, region: i32) -> i32 {
        0
    }
    /// One line of a TEXT.RSC record (GetRandomText: `%oth` 201 and up, `%jok` 200).
    fn random_text(&mut self, id: i32) -> Option<String> {
        None
    }
    /// The vampire clan of a region, by name.
    fn region_vampire_clan_name(&self, region: i32) -> Option<String> {
        None
    }
    /// The player's vampire clan's name, `None` for no vampire.
    fn player_vampire_clan_name(&self) -> Option<String> {
        None
    }
    /// The compass word from the player to a location of the region (`%di`).
    fn location_compass_direction(&self, location_name: &str) -> Option<String> {
        None
    }
    /// The compass word from the player to a building of the town (`%di`).
    fn building_compass_direction(&self, building_key: i64) -> Option<String> {
        None
    }
    /// The journal shows a clock's time left, not its length.
    fn show_clocks_as_countdown(&self) -> bool {
        false
    }
    /// The player's legal reputation in the region (`%ltn`).
    fn legal_rep_now(&self) -> Option<i32> {
        None
    }
    /// A location's name by region and index (`%cn2`).
    fn map_name(&self, region: i32, index: usize) -> Option<String> {
        None
    }
    /// A world member's text, by the JS member's name: `currentBuildingName`, `randomTavernName`, the talk window's
    /// `factionNPC`, `factionNPCAlly`, `factionNPCEnemy`, `factionName`, `factionPC`, `talkPCGreetingOrFollowUpText`,
    /// `talkHonoric`, `talkLocationOfRegionalBuilding`, `talkKeySubjectType`, `talkKeySubject`, `talkWorkString`,
    /// `talkCurrentQuestionListItem` (its caption), `talkMarkLocationOnMap` (any text for true),
    /// `locationRevealedByMapItem`, and the court's `courtCrimeName`, `courtPenaltyText`, `courtFine`,
    /// `courtDaysInPrison`. `None` for a member the world does not have, or no answer.
    fn world_text(&mut self, member: &str) -> Option<String> {
        None
    }
    /// A faction's lord's name (`old`: the ruler before).
    fn lord_name_for_faction(&self, faction_id: i32, old: bool) -> Option<String> {
        None
    }
    /// An old leader's fate, the fifth `roll` picks (the engine's own where `None`); a world with no fates draws
    /// nothing and answers `None`.
    fn old_leader_fate(&mut self, roll: Option<&mut dyn FnMut() -> f64>) -> Option<String> {
        None
    }
    /// Marks the talk's key subject on the map (`%loc`).
    fn mark_key_subject_location_on_map(&mut self) {}
    /// A full name of the bank drawn from the name generator's running state, its gender the first draw's.
    fn random_full_name(&mut self, bank: i32) -> Option<String> {
        None
    }
    /// A classic full name (`FullName`, not the regional one): the name generator seeded with `seed`.
    fn classic_full_name(&mut self, bank: i32, gender: i32, seed: i64) -> Option<String> {
        None
    }
    /// A monster's name: the generator seeded with `seed` plus a draw of its running state, of monster bank `bank`.
    fn monster_name(&mut self, seed: i64, bank: i32) -> String {
        String::new()
    }
    /// An enemy type's name, `None` for a type the world does not know.
    fn enemy_name(&self, foe_type: i32) -> Option<String> {
        None
    }
}

// ---- the tables' numbers ----

const BT_GUILDHALL: i64 = 11;
const BT_TEMPLE: i64 = 14;
const BT_HOUSE1: i64 = 17;
const BT_HOUSE4: i64 = 20;
const BT_HOUSE6: i64 = 22;
/// Any shop (`BT_ANY_SHOP`).
pub const BT_ANY_SHOP: i64 = 0xfffd;
/// Any house.
pub const BT_ANY_HOUSE: i64 = 0xfffe;
/// Any building a quest may use.
pub const BT_ALL_VALID: i64 = 0xffff;
const VALID_BUILDING_TYPES: [i64; 16] = [0, 2, 3, 5, 6, 8, 9, 11, 12, 13, 14, 15, 17, 18, 19, 20];
const VALID_HOUSE_TYPES: [i64; 4] = [17, 18, 19, 20];
const VALID_SHOP_TYPES: [i64; 9] = [0, 2, 5, 6, 7, 8, 9, 12, 13];
const THIEVES_GUILD: i64 = 42;
const DARK_BROTHERHOOD: i64 = 108;
const REMOTE_DUNGEON_DRAWS: usize = 6;
const REACH_BASE: f64 = 10.0;
const REACH_PER_LEVEL: f64 = 4.0;
const REACH_MIN_CHOICES: usize = 3;
/// `theNamedResidence`'s English (TEXT.RSC's other languages are the host's to give).
const THE_NAMED_RESIDENCE: &str = "The %s Residence";

/// Site types.
pub const SITE_TOWN: i32 = 1;
/// A dungeon site.
pub const SITE_DUNGEON: i32 = 2;
/// A building site.
pub const SITE_BUILDING: i32 = 3;

fn is_dungeon_type(location_type: i32) -> bool {
    matches!(location_type, 4 | 7 | 10 | 12)
}

fn is_residence(building_type: i64) -> bool {
    (BT_HOUSE1..=BT_HOUSE4).contains(&building_type)
}

fn is_house_kind(p2: i64) -> bool {
    (BT_HOUSE1..=BT_HOUSE6).contains(&p2)
}

/// Whether a building of `building_type` and `faction_id` answers a search of `kind` (`buildingAdmits`).
pub fn building_admits(
    building_type: i64,
    faction_id: i64,
    kind: i64,
    guild_hall_faction: i64,
) -> bool {
    let wildcard = match kind {
        BT_ALL_VALID => VALID_BUILDING_TYPES.contains(&building_type),
        BT_ANY_HOUSE => VALID_HOUSE_TYPES.contains(&building_type),
        BT_ANY_SHOP => VALID_SHOP_TYPES.contains(&building_type),
        _ => false,
    };
    if building_type != kind && !wildcard {
        return false;
    }
    if (building_type == BT_GUILDHALL || building_type == BT_TEMPLE)
        && !(guild_hall_faction == 0 || faction_id == guild_hall_faction)
    {
        return false;
    }
    faction_id != DARK_BROTHERHOOD && faction_id != THIEVES_GUILD
}

fn index_admits(index: &[SiteEntry], kind: i64, guild_hall_faction: i64) -> bool {
    index
        .iter()
        .any(|s| building_admits(s.building_type, s.faction_id, kind, guild_hall_faction))
}

/// The search kind `p2`/`p3` asks for (`_searchTownSites`'s wildcards).
fn search_kind(p2: i64, p3: i64) -> i64 {
    match (p2, p3) {
        (-1, 0) => BT_ALL_VALID,
        (-1, 1) => BT_ANY_HOUSE,
        (-1, 2) => BT_ANY_SHOP,
        _ => p2,
    }
}

/// Whether a sites index can give a local search of `p2`/`p3`, its house fallback with it (`siteIndexGives`).
pub fn site_index_gives(index: &[SiteEntry], p2: i64, p3: i64) -> bool {
    index_admits(index, search_kind(p2, p3), p3)
        || (is_house_kind(p2) && index_admits(index, BT_ANY_HOUSE, p3))
}

/// The travel distance between two pixels: the longest axis.
fn distance(a: Pixel, b: Pixel) -> f64 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// The quest reach at a level, map pixels (`questReachPixels`).
fn reach_pixels(level: i32) -> f64 {
    let level = if level >= 1 { level } else { 1 };
    REACH_BASE + REACH_PER_LEVEL * f64::from(level - 1)
}

fn row_pixel(region: &Region, i: usize) -> Option<Pixel> {
    region.rows.get(i)?.as_ref()?.pixel
}

/// `indicesWithin`: the indices within `reach` of `origin`, `None` when one cannot be measured.
fn indices_within(
    region: &Region,
    indices: &[usize],
    origin: Pixel,
    reach: f64,
) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    for &i in indices {
        let px = row_pixel(region, i)?;
        if distance(px, origin) <= reach {
            out.push(i);
        }
    }
    Some(out)
}

/// `nearbyIndices`: the pool a nearby draw takes from.
fn nearby_indices(region: &Region, indices: Vec<usize>, origin: Pixel, reach: f64) -> Vec<usize> {
    let Some(within) = indices_within(region, &indices, origin, reach) else {
        return indices;
    };
    if within.len() >= REACH_MIN_CHOICES || within.len() == indices.len() {
        return within;
    }
    let mut by: Vec<(usize, f64)> = indices
        .iter()
        .map(|&i| {
            (
                i,
                row_pixel(region, i).map_or(f64::INFINITY, |p| distance(p, origin)),
            )
        })
        .collect();
    by.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    by.into_iter()
        .take(REACH_MIN_CHOICES)
        .map(|p| p.0)
        .collect()
}

fn row(region: &Region, i: usize) -> QResult<&RegionRow> {
    match region.rows.get(i) {
        Some(Some(r)) => Ok(r),
        _ => err("Cannot read properties of undefined (reading 'locationType')"),
    }
}

/// What the binding reads past the quest: the world, the dice, the tables and the machine's state.
pub(crate) struct Binder<'a> {
    pub places: &'a mut dyn Places,
    pub dice: &'a mut dyn Dice,
    pub tables: &'a QuestTables,
    pub level: i32,
    pub active_sites: &'a [SiteKey],
    pub last_npc: Option<&'a NpcData>,
    pub quest_name: &'a str,
}

impl Binder<'_> {
    fn range(&mut self, site: &str, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        ((self.dice.draw(site) * n as f64).floor() as usize).min(n - 1)
    }
    fn coin(&mut self, site: &str) -> bool {
        self.dice.draw(site) < 0.5
    }
}

/// A site at a location, its building and markers not yet set.
fn site_at(location: &Location, site_type: i32) -> QResult<Site> {
    let Some(location_id) = location.location_id else {
        return err("Cannot read properties of undefined (reading 'locationId')");
    };
    Ok(Site {
        site_type,
        map_id: location.map_id,
        location_id: Some(location_id),
        region_index: location.region,
        region_name: location.region_name.clone(),
        location_name: location.name.clone(),
        world_pixel: location.world_pixel,
        ..Site::default()
    })
}

fn markers_at(positions: Vec<[f64; 3]>) -> Vec<Marker> {
    positions
        .into_iter()
        .map(|pos| Marker {
            pos,
            ..Marker::default()
        })
        .collect()
}

/// A candidate building site: the site, and the building its markers come from once chosen.
struct Candidate {
    site: Site,
    markers: (usize, usize),
}

/// One Place's binding.
struct PlaceBind<'p, 'b, 'a> {
    b: &'b mut Binder<'a>,
    place: &'p mut Place,
    symbol: &'p Symbol,
    /// The quest's Places so far (`parentQuestPlaces`).
    others: &'p [Resource],
    near_towns: bool,
    /// A shared copy's re-seat: a residence is named from the share and the building (`_getBuildingName`).
    share_names: Option<&'p str>,
    /// The re-seat's own origin for a dungeon's draw: the nearest few to the dungeon left (`{ origin }`).
    origin: Option<Pixel>,
}

impl PlaceBind<'_, '_, '_> {
    fn range(&mut self, n: usize) -> usize {
        self.b.range("place._range", n)
    }

    fn other_sites(&self) -> impl Iterator<Item = &Site> {
        self.others.iter().filter_map(|r| r.place()?.site.as_ref())
    }

    fn setup(&mut self, line: &str) -> QResult<()> {
        match self.place.scope {
            Scope::Local => self.setup_local(line),
            Scope::Remote => self.setup_remote(line),
            _ => self.setup_fixed(),
        }?;
        self.stamp_layout();
        Ok(())
    }

    /// A building site carries the layout its town stood in: its key names a building only there.
    fn stamp_layout(&mut self) {
        let Some(site) = self.place.site.as_mut() else {
            return;
        };
        if site.site_type == SITE_BUILDING && site.building_key > 0 {
            site.layout = self.b.places.layout_stamp(site.map_id);
        }
    }

    fn choose(&mut self, mut found: Vec<Candidate>, near: bool) -> QResult<()> {
        let i = self.range(found.len());
        if i >= found.len() {
            return err("Cannot read properties of undefined");
        }
        let c = found.swap_remove(i);
        let mut site = c.site;
        if c.markers != (0, 0) {
            let (spawn, item) = self
                .b
                .places
                .building_markers(site.map_id, site.building_key);
            site.spawn_markers = markers_at(spawn);
            site.item_markers = markers_at(item);
        }
        site.near_site = near;
        self.place.site = Some(site);
        Ok(())
    }

    // ---- local (Place.cs:701-747) ----

    fn setup_local(&mut self, line: &str) -> QResult<()> {
        if self.place.p1 == 1 {
            return self.setup_remote(line);
        }
        let Some(location) = self.b.places.current_location() else {
            return err("Tried to setup a local site but player is not in a location (i.e. player in wilderness).");
        };
        let (p2, p3) = (self.place.p2, self.place.p3);
        let (found, house_fallback) = self.search_town(&location, p2, p3)?;
        if house_fallback {
            self.place.p2 = -1;
        }
        if !found.is_empty() {
            return self.choose(found, false);
        }
        if let Some((found, fallback)) = self.city_sites(&location, p2, p3)? {
            self.place.p2 = if fallback { -1 } else { p2 };
            return self.choose(found, true);
        }
        if self.near_towns && self.b.places.mods_took_kind(location.map_id, p2, p3) {
            if let Some((found, fallback)) = self.near_town_sites(&location, p2, p3)? {
                self.place.p2 = if fallback { -1 } else { p2 };
                return self.choose(found, true);
            }
        }
        err(format!(
            "Could not find local site for {} with P2={} in {}/{}.",
            self.symbol.original, self.place.p2, location.region_name, location.name
        ))
    }

    /// `_searchTownSites`: one town by `p2`/`p3`, and any house where a house kind finds none.
    fn search_town(
        &mut self,
        location: &Location,
        p2: i64,
        p3: i64,
    ) -> QResult<(Vec<Candidate>, bool)> {
        let found = self.collect_sites(location, search_kind(p2, p3), p3)?;
        if found.is_empty() && is_house_kind(p2) {
            return Ok((self.collect_sites(location, BT_ANY_HOUSE, p3)?, true));
        }
        Ok((found, false))
    }

    /// `_citySites`: the capital's other slices, nearest first.
    fn city_sites(
        &mut self,
        location: &Location,
        p2: i64,
        p3: i64,
    ) -> QResult<Option<(Vec<Candidate>, bool)>> {
        for slice in self.b.places.capital_slices_near(location.map_id, p2, p3) {
            let (found, fallback) = self.search_town(&slice, p2, p3)?;
            if !found.is_empty() {
                return Ok(Some((found, fallback)));
            }
        }
        Ok(None)
    }

    /// `_nearTownSites`: the nearest town of any region that has the kind.
    fn near_town_sites(
        &mut self,
        location: &Location,
        p2: i64,
        p3: i64,
    ) -> QResult<Option<(Vec<Candidate>, bool)>> {
        let Some(origin) = location.pixel else {
            return Ok(None);
        };
        if location.map_id == 0 {
            return Ok(None);
        }
        let named = p2 >= 0 && !is_house_kind(p2);
        let mut towns = Vec::new();
        for r in 0..self.b.places.region_count() {
            let Some(region) = self.b.places.region(r) else {
                continue;
            };
            for (i, row) in region.rows.iter().enumerate() {
                let Some(row) = row else { continue };
                if row.map_id == location.map_id || is_dungeon_type(row.location_type) {
                    continue;
                }
                if let Some(px) = row.pixel {
                    towns.push((r, i, distance(px, origin)));
                }
            }
        }
        towns.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
        for (r, i, _) in towns {
            let Some(near) = self.b.places.location(r, i) else {
                continue;
            };
            if named && !near.directory.contains(&p2) {
                continue;
            }
            let (found, fallback) = self.search_town(&near, p2, p3)?;
            if !found.is_empty() {
                return Ok(Some((found, fallback)));
            }
        }
        Ok(None)
    }

    /// `_collectQuestSitesOfBuildingType`: the block walk, its exclusions, its markers and each site's name.
    fn collect_sites(
        &mut self,
        location: &Location,
        kind: i64,
        guild_hall_faction: i64,
    ) -> QResult<Vec<Candidate>> {
        let mut found = Vec::new();
        for b in self.b.places.town_buildings(location.map_id) {
            if !building_admits(b.building_type, b.faction_id, kind, guild_hall_faction) {
                continue;
            }
            if self.b.places.house_owned(b.key) || self.b.places.player_home(location.map_id, b.key)
            {
                continue;
            }
            if self.building_assigned(location.map_id, b.building_type, b.key) {
                continue;
            }
            if b.spawn == 0 && b.item == 0 {
                continue;
            }
            let mut site = site_at(location, SITE_BUILDING)?;
            site.building_key = b.key;
            site.building_name = Some(self.building_name(location, &b));
            found.push(Candidate {
                site,
                markers: (b.spawn, b.item),
            });
        }
        Ok(found)
    }

    /// `_isBuildingAssigned`: a building this quest's other Places or another quest holds (a guild hall is shared
    /// within the quest).
    fn building_assigned(&self, map_id: i64, building_type: i64, key: i64) -> bool {
        let stands = |s_map: i64, layout: Option<&str>| self.b.places.record_stands(s_map, layout);
        if building_type != BT_GUILDHALL
            && self.other_sites().any(|s| {
                s.site_type == SITE_BUILDING
                    && s.map_id == map_id
                    && s.building_key == key
                    && stands(s.map_id, s.layout.as_deref())
            })
        {
            return true;
        }
        self.b.active_sites.iter().any(|s| {
            s.site_type == SITE_BUILDING
                && s.map_id == map_id
                && s.building_key == key
                && stands(s.map_id, s.layout.as_deref())
        })
    }

    /// `_getBuildingName`: a residence draws a surname (a bank without one a first name), every other building is
    /// named by its seed.
    fn building_name(&mut self, location: &Location, b: &TownBuilding) -> String {
        if is_residence(b.building_type) {
            let bank = self.b.places.name_bank(location.region);
            let was = self.share_names.map(|id| {
                let was = self.b.places.name_seed();
                let seed = crate::share::string_hash(&format!(
                    "{id}|residence|{}|{}",
                    location.map_id, b.key
                ));
                self.b.places.set_name_seed(seed);
                was
            });
            let mut name = self.b.places.residence_surname(bank);
            if name.is_empty() {
                // C#'s Range(0, 1): always the male name, but it draws
                self.range(1);
                name = self.b.places.first_name(bank, 0);
            }
            if let Some(was) = was {
                self.b.places.set_name_seed(was);
            }
            return THE_NAMED_RESIDENCE.replace("%s", &name);
        }
        self.b
            .places
            .building_name(location.map_id, b.name_seed, b.building_type, b.faction_id)
    }

    // ---- remote (Place.cs:755-990) ----

    fn setup_remote(&mut self, line: &str) -> QResult<()> {
        let p2 = self.place.p2;
        let mut result = match self.place.p1 {
            0 => self.remote_town(p2)?,
            1 => self.remote_dungeon_site(p2)?,
            2 => self.remote_exterior(p2)?,
            p1 => {
                return err(format!(
                    "An unknown P1 value of {p1} was encountered for Place {}",
                    self.symbol.original
                ))
            }
        };
        if !result && self.place.p1 == 1 {
            result = self.remote_dungeon_site(-1)?;
        }
        if !result && self.place.p1 == 0 && self.near_towns {
            result = self.near_region_town(self.place.p2)?;
        }
        if !result {
            return err(format!(
                "Search failed to locate matching remote site for Place {} in region {}. Resource source: '{line}'",
                self.symbol.original,
                self.b.places.current_region_name()
            ));
        }
        Ok(())
    }

    /// `_questReach`: the origin and the reach remote sites are drawn within, `None` for the region-wide draw.
    fn quest_reach(&self) -> Option<(Pixel, f64)> {
        if let Some(origin) = self.origin {
            return Some((origin, 0.0));
        }
        if !self.b.places.nearby_quests() {
            return None;
        }
        let origin = self
            .b
            .places
            .player_pixel()
            .or_else(|| self.b.places.current_location()?.pixel)?;
        if !origin.0.is_finite() || !origin.1.is_finite() {
            return None;
        }
        Some((origin, reach_pixels(self.b.level)))
    }

    /// `_selectRemoteTownSite`: the near towns first (Nearby quests), then DFU's darts.
    fn remote_town(&mut self, mut required: i64) -> QResult<bool> {
        let r = self.b.places.current_region_index();
        let Some(region) = self.b.places.region(r) else {
            return Ok(false);
        };
        let player_index = self.b.places.current_location_index();
        if region.rows.is_empty() {
            return Ok(false);
        }
        if let Some((origin, reach)) = self.quest_reach() {
            let mut towns = Vec::new();
            for i in 0..region.rows.len() {
                if i as i32 != player_index && !is_dungeon_type(row(&region, i)?.location_type) {
                    towns.push(i);
                }
            }
            let mut measured = Vec::new();
            for reach in [reach, reach * 2.0] {
                match indices_within(&region, &towns, origin, reach) {
                    Some(pool) => measured.push(pool),
                    None => break,
                }
            }
            for pool in &measured {
                if self.try_town_pool(r, pool, required)? {
                    return Ok(true);
                }
            }
            if is_house_kind(required) {
                required = BT_ANY_HOUSE;
                self.place.p2 = -1;
                for pool in &measured {
                    if self.try_town_pool(r, pool, required)? {
                        return Ok(true);
                    }
                }
            }
        }
        let mut attempts = 0;
        loop {
            attempts += 1;
            if attempts >= 250 && is_house_kind(required) {
                required = BT_ANY_HOUSE;
                self.place.p2 = -1;
            }
            if attempts >= 500 {
                return Ok(false);
            }
            let i = self.range(region.rows.len());
            if i as i32 == player_index || is_dungeon_type(row(&region, i)?.location_type) {
                continue;
            }
            if self.try_town(r, i, required)? {
                return Ok(true);
            }
        }
    }

    /// `_tryTownPool`: each town of the pool once, in an order the dice draw (Fisher-Yates).
    fn try_town_pool(&mut self, r: i32, pool: &[usize], required: i64) -> QResult<bool> {
        let mut order = pool.to_vec();
        for i in (1..order.len()).rev() {
            let j = self.range(i + 1);
            order.swap(i, j);
        }
        for i in order {
            if self.try_town(r, i, required)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `_dartIndexGives`.
    fn dart_index_gives(&self, index: &[SiteEntry], required: i64) -> bool {
        let (p2, p3) = (self.place.p2, self.place.p3);
        if required == BT_ANY_HOUSE {
            return index_admits(index, BT_ANY_HOUSE, p3);
        }
        index_admits(index, search_kind_dart(p2, p3), p3)
    }

    /// `_tryTownLocation`: one dart's landing.
    fn try_town(&mut self, r: i32, i: usize, required: i64) -> QResult<bool> {
        if let Some(index) = self.b.places.slice_sites(r, i) {
            if !self.dart_index_gives(&index, required) {
                return Ok(false);
            }
        }
        let Some(location) = self.b.places.location(r, i) else {
            return Ok(false);
        };
        let (p2, p3) = (self.place.p2, self.place.p3);
        let found = if required == BT_ANY_HOUSE {
            self.collect_sites(&location, BT_ANY_HOUSE, p3)?
        } else if p2 == -1 && p3 == 0 {
            self.collect_sites(&location, BT_ALL_VALID, p3)?
        } else if p2 == -1 && p3 == 1 {
            self.collect_sites(&location, BT_ANY_HOUSE, p3)?
        } else {
            if !location.directory.contains(&required) {
                return Ok(false);
            }
            self.collect_sites(&location, p2, p3)?
        };
        if found.is_empty() {
            return Ok(false);
        }
        self.choose(found, false)?;
        Ok(true)
    }

    /// `_nearRegionTownSite`: where the town mods took the kind from the region, its towns nearest first, then the
    /// nearest of another region.
    fn near_region_town(&mut self, required: i64) -> QResult<bool> {
        let r = self.b.places.current_region_index();
        if !self
            .b
            .places
            .mods_took_kind_from_region(r, required, self.place.p2, self.place.p3)
        {
            return Ok(false);
        }
        let origin = self
            .b
            .places
            .player_pixel()
            .or_else(|| self.b.places.current_location()?.pixel);
        let Some(origin) = origin.filter(|o| o.0.is_finite() && o.1.is_finite()) else {
            return Ok(false);
        };
        let player_index = self.b.places.current_location_index();
        let nearest = |places: &dyn Places, regions: &[i32]| -> Vec<(i32, usize)> {
            let mut towns = Vec::new();
            for &rr in regions {
                let Some(region) = places.region(rr) else {
                    continue;
                };
                for (i, row) in region.rows.iter().enumerate() {
                    let Some(row) = row else { continue };
                    if is_dungeon_type(row.location_type) || (rr == r && i as i32 == player_index) {
                        continue;
                    }
                    if let Some(px) = row.pixel {
                        towns.push((rr, i, distance(px, origin)));
                    }
                }
            }
            towns.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
            towns.into_iter().map(|t| (t.0, t.1)).collect()
        };
        for (rr, i) in nearest(&*self.b.places, &[r]) {
            if self.try_town(rr, i, required)? {
                return Ok(true);
            }
        }
        let others: Vec<i32> = (0..self.b.places.region_count())
            .filter(|&x| x != r)
            .collect();
        for (rr, i) in nearest(&*self.b.places, &others) {
            if self.try_town(rr, i, required)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn remote_dungeon_site(&mut self, dungeon_type: i64) -> QResult<bool> {
        let r = self.b.places.current_region_index();
        match self.remote_dungeon(r, dungeon_type)? {
            Some(site) => {
                self.place.site = Some(site);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// `_remoteDungeonSite`: a dungeon of the type in the region, near the player where Nearby quests is on, with a
    /// quest marker.
    fn remote_dungeon(&mut self, r: i32, dungeon_type: i64) -> QResult<Option<Site>> {
        let Some(region) = self.b.places.region(r) else {
            return Ok(None);
        };
        if region.rows.is_empty() {
            return Ok(None);
        }
        let mut found = Vec::new();
        for i in 0..region.rows.len() {
            let row = row(&region, i)?;
            if !is_dungeon_type(row.location_type) || self.b.places.dungeon_barred(row.map_id) {
                continue;
            }
            if self.dungeon_assigned(row.map_id) {
                continue;
            }
            let t = i64::from(row.dungeon_type);
            if (dungeon_type == -1 && (0..=16).contains(&t)) || t == dungeon_type {
                found.push(i);
            }
        }
        if found.is_empty() {
            return Ok(None);
        }
        if let Some((origin, reach)) = self.quest_reach() {
            found = nearby_indices(&region, found, origin, reach);
        }
        let mut pool = found;
        for _ in 0..REMOTE_DUNGEON_DRAWS {
            if pool.is_empty() {
                break;
            }
            let at = self.range(pool.len());
            let drawn = pool.remove(at.min(pool.len() - 1));
            let Some(location) = self.b.places.location(r, drawn) else {
                return Ok(None);
            };
            let (spawn, item) = self.b.places.dungeon_markers(location.map_id);
            if spawn.is_empty() && item.is_empty() {
                continue;
            }
            let mut site = site_at(&location, SITE_DUNGEON)?;
            site.spawn_markers = spawn;
            site.item_markers = item;
            return Ok(Some(site));
        }
        Ok(None)
    }

    fn dungeon_assigned(&self, map_id: i64) -> bool {
        self.other_sites()
            .any(|s| s.site_type == SITE_DUNGEON && s.map_id == map_id)
            || self
                .b
                .active_sites
                .iter()
                .any(|s| s.site_type == SITE_DUNGEON && s.map_id == map_id)
    }

    /// `_selectRemoteLocationExteriorSite`: a location's exterior, no markers.
    fn remote_exterior(&mut self, location_type: i64) -> QResult<bool> {
        let r = self.b.places.current_region_index();
        let Some(region) = self.b.places.region(r) else {
            return Ok(false);
        };
        let mut found = Vec::new();
        for i in 0..region.rows.len() {
            if location_type == -1 || i64::from(row(&region, i)?.location_type) == location_type {
                found.push(i);
            }
        }
        if found.is_empty() {
            return Ok(false);
        }
        if let Some((origin, reach)) = self.quest_reach() {
            found = nearby_indices(&region, found, origin, reach);
        }
        let i = self.range(found.len());
        let Some(location) = found.get(i).and_then(|&i| self.b.places.location(r, i)) else {
            return Ok(false);
        };
        self.place.site = Some(site_at(&location, SITE_TOWN)?);
        Ok(true)
    }

    // ---- fixed (Place.cs:992-1105) ----

    fn setup_fixed(&mut self) -> QResult<()> {
        let p1 = self.place.p1;
        let (location, site_type) = match self.b.places.start_site(p1) {
            Some(Some(l)) if l.has_dungeon => (l, SITE_DUNGEON),
            Some(_) => {
                return err(format!(
                    "Could not find the start site '{}': the world stands no dungeon for it yet",
                    self.place.name
                ))
            }
            None => match self.b.places.location_by_id(p1) {
                Some(l) => (l, if p1 == 50000 { SITE_DUNGEON } else { SITE_TOWN }),
                None => match self.b.places.location_by_id(p1 - 1) {
                    Some(l) => {
                        let t = if l.has_dungeon {
                            SITE_DUNGEON
                        } else {
                            SITE_BUILDING
                        };
                        (l, t)
                    }
                    None => {
                        return err(format!(
                            "Could not find locationId from p1 using: '{p1}' or '{}'",
                            p1 - 1
                        ))
                    }
                },
            },
        };
        let mut site = site_at(&location, site_type)?;
        if site_type == SITE_DUNGEON {
            let (spawn, item) = self.b.places.dungeon_markers(location.map_id);
            if p1 == 50000 {
                if spawn.is_empty() {
                    return err("Could not find spawn marker in MantellanCrux");
                }
            } else if spawn.is_empty() && item.is_empty() {
                return err(format!(
                    "Could not find any quest markers in random dungeon {}",
                    location.name
                ));
            }
            site.spawn_markers = spawn;
            site.item_markers = item;
            if self.place.p2 >> 8 == 0xfa {
                site.magic_number_index = self.place.p2 & 0xff;
            }
        } else if site_type == SITE_BUILDING {
            if let Some(b) = self.b.places.fixed_building(location.map_id, p1) {
                site.building_key = b.key;
                site.spawn_markers = markers_at(b.spawn);
                site.item_markers = markers_at(b.item);
            }
        }
        self.place.site = Some(site);
        Ok(())
    }
}

/// `_tryTownLocation`'s kinds for a dart that is not the house fallback.
fn search_kind_dart(p2: i64, p3: i64) -> i64 {
    match (p2, p3) {
        (-1, 0) => BT_ALL_VALID,
        (-1, 1) => BT_ANY_HOUSE,
        _ => p2,
    }
}

/// `configureFromPlayerLocation`: a Place made where the player stands (a questor's hall). No markers.
pub fn configure_from_player_location(places: &dyn Places) -> Option<Site> {
    let location = places.current_location()?;
    let mut site = Site {
        site_type: SITE_TOWN,
        map_id: location.map_id,
        location_id: location.location_id,
        region_index: location.region,
        region_name: location.region_name.clone(),
        location_name: location.name.clone(),
        world_pixel: location.world_pixel,
        building_name: Some(String::new()),
        ..Site::default()
    };
    match places.player_inside() {
        Inside::Dungeon { name, .. } => {
            site.site_type = SITE_DUNGEON;
            site.building_name = Some(name);
        }
        Inside::Building { key, name, .. } => {
            site.site_type = SITE_BUILDING;
            site.building_key = key;
            site.building_name = Some(name);
        }
        Inside::Outside => {}
    }
    if site.site_type == SITE_BUILDING && site.building_key > 0 {
        site.layout = places.layout_stamp(site.map_id);
    }
    Some(site)
}

/// `isPlayerHere`: the player stands at the site.
pub fn is_player_here(site: &Site, places: &dyn Places) -> bool {
    let inside = places.player_inside();
    let here = || {
        places
            .current_location()
            .is_some_and(|l| l.map_id == site.map_id)
    };
    match site.site_type {
        SITE_BUILDING => match inside {
            Inside::Building { key, .. } => here() && key == site.building_key,
            _ => false,
        },
        SITE_TOWN => inside == Inside::Outside && places.player_in_location_rect() && here(),
        SITE_DUNGEON => matches!(inside, Inside::Dungeon { .. }) && here(),
        _ => false,
    }
}

/// A Place's macro (`expandMacro` 1-4): its building, its town (2 and 3) and its region. `None` where the JS answers
/// `false` (no site, or an unknown macro); `Some(None)` for a building name the site does not have.
pub fn place_macro(place: &Place, macro_type: i32, places: &dyn Places) -> Option<Option<String>> {
    let site = place.site.as_ref()?;
    match macro_type {
        1 => Some(site.building_name.clone()),
        2 | 3 => Some(Some(site.location_name.clone())),
        4 => {
            // an older save's region 0 that is not Alik'r Desert names its region by name alone
            let name = if site.region_index == 0 && site.region_name != "Alik'r Desert" {
                site.region_name.clone()
            } else {
                places
                    .region_name(site.region_index)
                    .unwrap_or_else(|| site.region_name.clone())
            };
            Some(Some(name))
        }
        _ => None,
    }
}

// ---- persons (Person.cs) ----

const FT_DAEDRA: i32 = 0;
const FT_INDIVIDUAL: i32 = 4;
const FT_VAMPIRE_CLAN: i32 = 6;
const FT_PROVINCE: i32 = 7;
const FT_WITCHES_COVEN: i32 = 8;
const FT_TEMPLE: i32 = 9;
const FT_KNIGHTLY_GUARD: i32 = 10;
const FT_MAGIC_USER: i32 = 11;
const FT_GENERIC: i32 = 12;
const FT_THIEVES: i32 = 13;
const FT_COURTS: i32 = 14;
const FT_PEOPLE: i32 = 15;
/// The knightly orders' faction ids, by value (KnightlyOrder.Orders in `Enum.GetValues` order).
const KNIGHTLY_ORDERS: [i32; 10] = [368, 408, 409, 410, 411, 413, 414, 415, 416, 417];
const FACE_COUNT: usize = 10;

/// `GetRaceFromFactionRace`: FACTION.TXT's race as a `RACES` value; `None` for none and the odd ones.
fn race_from_faction_race(race: i32) -> Option<i32> {
    Some(match race {
        0 => 3,
        1 => 7,
        2 => 2,
        3 => 1,
        4 => 8,
        5 => 6,
        6 => 5,
        7 => 4,
        _ => return None,
    })
}

pub(crate) fn faction_race_from_race(race: i32) -> i32 {
    match race {
        3 => 0,
        7 => 1,
        2 => 2,
        1 => 3,
        8 => 4,
        6 => 5,
        5 => 6,
        4 => 7,
        _ => -1,
    }
}

/// An Individual or a Daedra is named after its record, never the zero record a failed lookup leaves.
fn named_by_faction(f: Option<&Faction>) -> bool {
    f.is_some_and(|f| (f.faction_type == FT_INDIVIDUAL || f.faction_type == FT_DAEDRA) && f.id != 0)
}

/// `getFactionDataOrThrow`: a missing record throws, but for id 0, the zero record.
fn faction_or_throw(places: &dyn Places, id: i32) -> QResult<Faction> {
    match places.faction(id) {
        Some(f) => Ok(f),
        None if id == 0 => Ok(Faction::default()),
        None => err(format!("Could not find faction data for FactionID {id}")),
    }
}

fn table_int(tables: &QuestTables, column: &str, key: &str) -> QResult<i32> {
    parse_int(Some(tables.factions()?.value(column, key)?))
}

/// `getIndividualFactionID`: Quests-Factions p3, -1 for a name the table lacks.
fn individual_faction_id(tables: &QuestTables, name: &str) -> QResult<i32> {
    if tables.factions()?.has_value(name) {
        table_int(tables, "p3", name)
    } else {
        Ok(-1)
    }
}

/// Binds a resource the parse just read: a Place to its site, a Person to its NPC (adding its home Place to the
/// quest first). Nothing happens without a bound world.
pub(crate) fn bind_resource(
    quest: &mut Quest,
    res: &mut Resource,
    line: &str,
    ctx: &mut ParseCtx,
) -> QResult<()> {
    if ctx.headless {
        return Ok(());
    }
    if let ResourceKind::Foe(foe) = &mut res.kind {
        if let Some(places) = ctx.world.places() {
            name_foe(foe, places, &mut *ctx.dice);
        }
        return Ok(());
    }
    if !matches!(res.kind, ResourceKind::Place(_) | ResourceKind::Person(_)) {
        return Ok(());
    }
    let level = ctx.world.player_level();
    let Some(places) = ctx.world.places() else {
        return Ok(());
    };
    let quest_name = quest.name.clone();
    let mut b = Binder {
        places,
        dice: &mut *ctx.dice,
        tables: ctx.tables,
        level,
        active_sites: ctx.active_sites,
        last_npc: ctx.last_npc,
        quest_name: &quest_name,
    };
    let symbol = res.symbol.clone();
    match &mut res.kind {
        ResourceKind::Place(place) => {
            bind_place(&mut b, place, &symbol, &quest.resources, line, true)
        }
        _ => bind_person(&mut b, quest, res),
    }
}

/// `_setFoeName`: a monster draws a monster's name (always male), a class enemy a gender (55% male) and a person's
/// name of the region's bank. DFU's wall-clock seeds are the quest's dice (0..999).
fn name_foe(foe: &mut crate::resource::Foe, places: &mut dyn Places, dice: &mut dyn Dice) {
    let range = |dice: &mut dyn Dice, n: f64| (dice.draw("foe._range") * n).floor() as i64;
    foe.type_name = places
        .enemy_name(foe.foe_type)
        .unwrap_or_else(|| foe.foe_type.to_string());
    if foe.foe_type & 128 == 0 {
        let seed = range(dice, 1000.0);
        let bank = 8 + (dice.draw("foe._setFoeName") * 2.0).floor() as i32;
        foe.display_name = places.monster_name(seed, bank);
        return;
    }
    foe.humanoid_gender = i32::from(dice.draw("foe._setFoeName") >= 0.55);
    let seed = range(dice, 1000.0);
    let region = places.current_region_index();
    let bank = if region > -1 {
        places.name_bank(region)
    } else {
        0
    };
    foe.display_name = places.person_name(bank, foe.humanoid_gender, seed);
}

fn bind_place(
    b: &mut Binder,
    place: &mut Place,
    symbol: &Symbol,
    others: &[Resource],
    line: &str,
    near_towns: bool,
) -> QResult<()> {
    PlaceBind {
        b,
        place,
        symbol,
        others,
        near_towns,
        share_names: None,
        origin: None,
    }
    .setup(line)
}

fn bind_person(b: &mut Binder, quest: &mut Quest, res: &mut Resource) -> QResult<()> {
    let symbol = res.symbol.clone();
    let Some(p) = res.person_mut() else {
        return Ok(());
    };
    // the identification ladder: named > group > factionType > faction
    if !p.individual_name.is_empty() {
        let name = p.individual_name.clone();
        let id = individual_faction_id(b.tables, &name)?;
        if id != -1 {
            let f = faction_or_throw(&*b.places, id)?;
            if f.faction_type != FT_INDIVIDUAL && f.faction_type != FT_DAEDRA {
                return err(format!(
                    "Named NPC {name} with FactionID {id} is not an individual NPC or Daedra"
                ));
            }
            p.is_individual = true;
            p.faction_table_key = name;
            p.faction = Some(f);
        } else {
            p.faction = Some(Faction::default());
        }
    } else if !p.group_name.is_empty() {
        let name = p.group_name.clone();
        let mut questor = false;
        if name.eq_ignore_ascii_case("questor") {
            if let Some(clicked) = b.last_npc {
                let mut data = clicked.clone();
                data.layout = if data.building_key > 0 {
                    b.places.layout_stamp(data.map_id)
                } else {
                    None
                };
                p.faction = Some(faction_or_throw(&*b.places, clicked.faction_id)?);
                p.name_seed = clicked.name_seed;
                p.gender = clicked.gender;
                p.questor_data = data;
                p.is_questor = true;
                questor = true;
            }
        }
        if !questor {
            let id = career_faction_id(b, &name)?;
            p.faction = Some(if id != -1 {
                p.faction_table_key = name;
                faction_or_throw(&*b.places, id)?
            } else {
                Faction::default()
            });
        }
    } else if !p.faction_type_name.is_empty() {
        let name = p.faction_type_name.clone();
        let id = faction_type_faction_id(b, &name)?;
        p.faction = Some(if id != -1 {
            p.faction_table_key = name;
            faction_or_throw(&*b.places, id)?
        } else {
            Faction::default()
        });
    } else {
        let name = p.faction_name.clone();
        let id = individual_faction_id(b.tables, &name)?;
        p.faction = Some(if id != -1 {
            p.faction_table_key = name;
            faction_or_throw(&*b.places, id)?
        } else {
            Faction::default()
        });
    }

    // AssignRace
    let raw = p.faction.as_ref().map_or(-1, |f| f.race);
    p.race = race_from_faction_race(raw).unwrap_or_else(|| b.places.region_race());
    p.faction_race = faction_race_from_race(p.race);
    p.name_bank = Some(b.places.name_bank(b.places.current_region_index()));
    // AssignGender: a questor keeps the clicked NPC's
    if !p.is_questor {
        p.gender = match p.gender_name.as_str() {
            "female" => 1,
            "male" => 0,
            _ => i32::from(!b.coin("person._assignGender")),
        };
    }
    // AssignHUDFace: the parsed face is ignored (C#'s own quirk)
    p.face_index = b.range("person._range", FACE_COUNT) as i32;
    // AssignDisplayName
    let f = p.faction.clone().unwrap_or_default();
    if f.faction_type == FT_WITCHES_COVEN || f.id == 512 {
        p.gender = 1;
    }
    if named_by_faction(Some(&f)) {
        p.display_name = f.name.clone();
    } else {
        if p.name_seed == -1 {
            p.name_seed = b.range("person._range", 1000) as i64;
        }
        p.display_name = b
            .places
            .person_name(p.name_bank.unwrap_or(0), p.gender, p.name_seed);
    }
    p.faction_id = Some(f.id);
    let home = assign_home_town(b, quest, &symbol, p)?;
    if let (Some(home), Some(p)) = (home, res.person_mut()) {
        p.home_place = Some(home);
    }
    if let Some(p) = res.person_mut() {
        // C#'s order: set after AssignHomeTown, so its at-home arm never fires during setup
        p.individual_at_home = p.at_home;
    }
    Ok(())
}

/// `GetCareerFactionID`.
fn career_faction_id(b: &mut Binder, name: &str) -> QResult<i32> {
    if !b.tables.factions()?.has_value(name) {
        return Ok(-1);
    }
    let mut id = table_int(b.tables, "p2", name)?;
    if id < 0 {
        id = table_int(b.tables, "p3", name)?;
    }
    if id == 10000 {
        id = 0;
    }
    Ok(match id {
        0..=3 | 5..=10 | 12 | 13 | 15 => 510,
        11 => 40,
        14 => 450,
        16 => 242,
        _ => b.places.region_people(),
    })
}

/// `GetFactionTypeFactionID`.
fn faction_type_faction_id(b: &mut Binder, name: &str) -> QResult<i32> {
    if !b.tables.factions()?.has_value(name) {
        return Ok(-1);
    }
    let mut t = table_int(b.tables, "p3", name)?;
    if t == -1 {
        // C#'s bug kept: the raw Range(0, 4) index is the type
        t = b.range("person._range", 4) as i32;
    }
    Ok(match t {
        0..=5 | FT_TEMPLE | FT_WITCHES_COVEN => {
            let mut ids = b.places.factions_of_type(t);
            if t == FT_TEMPLE {
                ids.retain(|&id| id != 450);
            }
            if ids.is_empty() {
                return err("GetRandomFactionOfType() found 0 matches.");
            }
            let i = b.range("person._range", ids.len());
            ids[i.min(ids.len() - 1)]
        }
        FT_VAMPIRE_CLAN => {
            if b.quest_name.starts_with("P0") || b.quest_name.starts_with("$CUREVAM") {
                b.places.player_vampire_clan()
            } else {
                b.places.region_vampire_clan()
            }
        }
        FT_PROVINCE => b.places.region_faction(),
        FT_KNIGHTLY_GUARD => KNIGHTLY_ORDERS[b.range("person._range", KNIGHTLY_ORDERS.len())],
        FT_MAGIC_USER => 40,
        FT_GENERIC => {
            if b.coin("person._getFactionTypeFactionID") {
                450
            } else {
                844
            }
        }
        FT_THIEVES => 42,
        FT_COURTS => b.places.region_court(),
        FT_PEOPLE => b.places.region_people(),
        _ => -1,
    })
}

/// `AssignHomeTown`: a questor's hall where the player stands; an individual has none; anyone else a Place of their
/// faction's building (else a house), local or remote. Answers the home's symbol.
fn assign_home_town(
    b: &mut Binder,
    quest: &mut Quest,
    symbol: &Symbol,
    p: &crate::resource::Person,
) -> QResult<Option<Symbol>> {
    let home = Symbol::new(&format!("_{}_home_", symbol.name));
    // the at-home individual arm reads the field set after this returns: it never fires here (C#'s order)
    if p.is_questor && b.places.current_location().is_some() {
        let Some(site) = configure_from_player_location(&*b.places) else {
            return err("AssignHomeTown() could not configure questor/individual home from current player location.");
        };
        quest.add_resource(home_resource(
            &home,
            Scope::None,
            String::new(),
            (0, 0, 0),
            Some(site),
        ))?;
        return Ok(Some(home));
    }
    if p.is_individual {
        return Ok(None);
    }
    let mut scope = p.scope_name.clone();
    if scope.is_empty() {
        let has_buildings = b.places.current_location().is_some_and(|l| l.buildings > 0);
        scope = if has_buildings && b.coin("person._assignHomeTown") {
            "local".into()
        } else {
            "remote".into()
        };
    }
    let mut building = "house".to_string();
    if !p.faction_table_key.is_empty() {
        let key = &p.faction_table_key;
        let (p1, p2, p3) = (
            table_int(b.tables, "p1", key)?,
            table_int(b.tables, "p2", key)?,
            table_int(b.tables, "p3", key)?,
        );
        if p1 == 0 && (0..=20).contains(&p2) && p3 == 0 {
            building = b
                .tables
                .places()?
                .key_for_value("p2", &p2.to_string())?
                .unwrap_or("null")
                .to_string();
        }
    }
    let first = format!("Place {} {scope} {building}", home.original);
    let place = match new_place(b, quest, &first, false) {
        Ok(r) => r,
        Err(_) => new_place(
            b,
            quest,
            &format!("Place {} {scope} house", home.original),
            true,
        )?,
    };
    let sym = place.symbol.clone();
    quest.add_resource(place)?;
    Ok(Some(sym))
}

fn home_resource(
    symbol: &Symbol,
    scope: Scope,
    name: String,
    p: (i64, i64, i64),
    site: Option<Site>,
) -> Resource {
    Resource {
        symbol: symbol.clone(),
        info_message_id: -1,
        used_message_id: -1,
        rumors_message_id: -1,
        hidden: false,
        player_clicked: false,
        kind: ResourceKind::Place(Place {
            scope,
            name,
            p1: p.0,
            p2: p.1,
            p3: p.2,
            site,
        }),
    }
}

/// `new Place(quest, line)`: read and bound.
fn new_place(b: &mut Binder, quest: &Quest, line: &str, near_towns: bool) -> QResult<Resource> {
    let mut headless = crate::Headless;
    let mut ctx = ParseCtx {
        uid: quest.uid,
        tables: b.tables,
        world: &mut headless,
        dice: &mut *b.dice,
        faction_id: 0,
        active_sites: &[],
        last_npc: None,
        headless: false,
    };
    let mut res = parse_resource(DeclKind::Place, line, &mut ctx)?;
    let symbol = res.symbol.clone();
    if let Some(place) = res.place_mut() {
        bind_place(b, place, &symbol, &quest.resources, line, near_towns)?;
    }
    Ok(res)
}

/// A Person's macro (`expandMacro` 1-6): its name, its dialog place's building, town and region, its flat's caption
/// and its faction. `None` where the JS answers `false`; `Some(None)` for a building name the site does not have.
pub fn person_macro(
    quest: &Quest,
    res: &Resource,
    macro_type: i32,
    places: &dyn Places,
) -> Option<Option<String>> {
    let p = res.person()?;
    let place = p
        .assigned_place
        .as_ref()
        .or(p.home_place.as_ref())
        .and_then(|s| quest.resource(&s.name)?.place());
    let site = place.and_then(|pl| pl.site.as_ref());
    let blank = || "BLANK".to_string();
    let text = match macro_type {
        1 => Some(p.display_name.clone()),
        2 => {
            return Some(match place {
                Some(_) => site.and_then(|s| s.building_name.clone()),
                None => Some(blank()),
            })
        }
        3 => Some(site.map_or_else(blank, |s| s.location_name.clone())),
        4 => Some(match site {
            Some(s) => places.region_name(s.region_index).unwrap_or_else(blank),
            None => blank(),
        }),
        5 => {
            let f = p.faction.clone().unwrap_or_default();
            let flat = if p.gender == 0 { f.flat1 } else { f.flat2 };
            let (archive, record) = (flat >> 7, flat & 0x7f);
            places
                .flat_caption(archive, record)
                .or_else(|| places.race_name(p.race))
        }
        6 => {
            if p.is_questor {
                places.faction(quest.faction_id).map(|f| f.name)
            } else {
                p.faction.as_ref().map(|f| f.name.clone())
            }
        }
        _ => None,
    };
    text.map(Some)
}

/// A re-seat's search over one Place: the candidates `_searchTownSites` (and `_nearTownSites` with `near`) offers,
/// and the remote dungeon `_remoteDungeonSite` draws.
pub(crate) struct Reseek<'p, 'b, 'a> {
    bind: PlaceBind<'p, 'b, 'a>,
}

impl<'p, 'b, 'a> Reseek<'p, 'b, 'a> {
    pub(crate) fn mods_took_kind(&self, map_id: i64, p2: i64, p3: i64) -> bool {
        self.bind.b.places.mods_took_kind(map_id, p2, p3)
    }

    pub(crate) fn new(
        b: &'b mut Binder<'a>,
        place: &'p mut Place,
        symbol: &'p Symbol,
        others: &'p [Resource],
        share_names: Option<&'p str>,
        origin: Option<Pixel>,
    ) -> Self {
        Reseek {
            bind: PlaceBind {
                b,
                place,
                symbol,
                others,
                near_towns: true,
                share_names,
                origin,
            },
        }
    }
    /// `_searchTownSites`: the town's sites of the kind, and whether the house fallback ran.
    pub(crate) fn search_town(
        &mut self,
        location: &Location,
        p2: i64,
        p3: i64,
    ) -> QResult<Vec<Site>> {
        let (found, _) = self.bind.search_town(location, p2, p3)?;
        Ok(found.into_iter().map(|c| c.site).collect())
    }
    /// `_nearTownSites`: the nearest town's.
    pub(crate) fn near_town_sites(
        &mut self,
        location: &Location,
        p2: i64,
        p3: i64,
    ) -> QResult<Vec<Site>> {
        Ok(self
            .bind
            .near_town_sites(location, p2, p3)?
            .map(|(found, _)| found.into_iter().map(|c| c.site).collect())
            .unwrap_or_default())
    }
    /// `_remoteDungeonSite`.
    pub(crate) fn remote_dungeon(
        &mut self,
        region: i32,
        dungeon_type: i64,
    ) -> QResult<Option<Site>> {
        self.bind.remote_dungeon(region, dungeon_type)
    }
    /// `Random.Range(0, n)` on the re-seat's die.
    pub(crate) fn range(&mut self, n: usize) -> usize {
        self.bind.range(n)
    }
}

/// A chosen building site's markers, from its building (`_enumerateBuildingQuestMarkers`).
pub(crate) fn fill_building_markers(places: &dyn Places, site: &mut Site) {
    let (spawn, item) = places.building_markers(site.map_id, site.building_key);
    site.spawn_markers = markers_at(spawn);
    site.item_markers = markers_at(item);
}
