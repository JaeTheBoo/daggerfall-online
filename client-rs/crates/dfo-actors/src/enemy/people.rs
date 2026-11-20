//! The people who stand in a block: src/characters/exteriorNpcs.js (a street flat with a faction is a person) and
//! src/characters/interiorPeople.js (a building's people, and whether they stand now). The shop test and the
//! building's open hours (`isShop`, `isBuildingOpen`, the online relief shift) are the caller's answers.
//! `setupExteriorQuestStaticNpcs` hands each person to the quest machine (dfo-quest's); it is not ported here.

use super::static_npc::{context, exterior_npc_flags};

/// src/world/meshReader.js `GLOBAL_SCALE`: classic units to metres.
pub const GLOBAL_SCALE: f64 = 0.025;
pub const HOUSE_FOR_SALE: i64 = 1;
pub const GUILD_HALL: i64 = 11;
pub const HOUSE2: i64 = 18;
pub const HOUSE4: i64 = 20;
/// BUILDING_TYPES.None.
pub const NO_BUILDING: i64 = -1;

/// A person record the hosts stand (the fields both people paths mint for `staticNpcData`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PersonStand {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub texture_archive: i64,
    pub texture_record: i64,
    /// `None`: the flat carried no faction field.
    pub faction_id: Option<i64>,
    pub flags: i64,
    pub raw_x: f64,
    pub raw_y: f64,
    pub raw_z: f64,
    pub position: Option<f64>,
    /// `context` (Custom on the street); `None` for a building's, which the caller's derivation sets.
    pub context: Option<i32>,
}

/// One block flat as collectBlockFlats hands it on (the fields the street rule reads).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockFlat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub archive: i64,
    pub record: i64,
    /// `None`: the flat carries no faction field.
    pub faction_id: Option<i64>,
    pub flags: Option<i64>,
    pub raw_x: f64,
    pub raw_y: f64,
    pub raw_z: f64,
    pub record_position: Option<f64>,
}

/// `collectExteriorNpcs(flats)`: the flats with a faction are people.
pub fn collect_exterior_npcs(flats: &[BlockFlat]) -> Vec<&BlockFlat> {
    flats.iter().filter(|f| f.faction_id.is_some_and(|id| id != 0)).collect()
}

/// `exteriorNpcRecord(flat, flatData)`: the stood record, its gender FLATS.CFG's (`flat_gender`, `None` when the flat
/// has no FLATS.CFG row).
pub fn exterior_npc_record(flat: &BlockFlat, flat_gender: Option<&str>) -> PersonStand {
    PersonStand {
        x: flat.x,
        y: flat.y,
        z: flat.z,
        texture_archive: flat.archive,
        texture_record: flat.record,
        faction_id: flat.faction_id,
        flags: exterior_npc_flags(flat.flags.unwrap_or(0) as i32, flat_gender) as i64,
        raw_x: flat.raw_x,
        raw_y: flat.raw_y,
        raw_z: flat.raw_z,
        position: flat.record_position,
        context: Some(context::CUSTOM),
    }
}

/// A building's people record (`interior.blockPeopleRecords[i]`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PeopleRecord {
    pub x_pos: f64,
    pub y_pos: f64,
    pub z_pos: f64,
    pub texture_archive: i64,
    pub texture_record: i64,
    pub faction_id: i64,
    pub flags: i64,
    /// The cast's own position, where the record carries one.
    pub cast_pos: Option<[f64; 3]>,
    pub position: Option<f64>,
}

/// `collectInteriorPeople(recordData)`: the people in the interior's frame, the y axis flipped.
pub fn collect_interior_people(records: &[PeopleRecord]) -> Vec<PersonStand> {
    records
        .iter()
        .map(|o| {
            let raw = o.cast_pos.unwrap_or([o.x_pos, o.y_pos, o.z_pos]);
            PersonStand {
                x: o.x_pos * GLOBAL_SCALE,
                y: -o.y_pos * GLOBAL_SCALE,
                z: o.z_pos * GLOBAL_SCALE,
                texture_archive: o.texture_archive,
                texture_record: o.texture_record,
                faction_id: Some(o.faction_id),
                flags: o.flags,
                raw_x: raw[0],
                raw_y: raw[1],
                raw_z: raw[2],
                position: o.position,
                context: None,
            }
        })
        .collect()
}

/// What `peopleAreVisible` asks of the world about one building.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildingAsk {
    pub building_type: Option<i64>,
    pub faction_id: i64,
    /// `isShop(type)`.
    pub shop: bool,
    /// `isBuildingOpen(type, hour)`.
    pub open: bool,
    /// The player owns this house.
    pub owned: bool,
    /// The building's guild lets its members in at any hour.
    pub hall_anytime: bool,
    /// The player is a member of the building's guild.
    pub member: bool,
}

/// `peopleAreVisible(building, ctx)`: whether a person stands as the player walks in.
pub fn people_are_visible(b: &BuildingAsk, inside_open_shop: bool) -> bool {
    let t = b.building_type.unwrap_or(NO_BUILDING);
    if b.owned {
        return false;
    }
    if b.shop {
        return inside_open_shop;
    }
    let tgdb_member = t == HOUSE2 && b.faction_id != 0 && b.member;
    !(t <= HOUSE4 && !b.open && !(t == GUILD_HALL && b.hall_anytime) && !tgdb_member)
}

/// `updateNpcPresence(buildingType, ctx)`: after a rest, whether the people who were not standing come back.
pub fn update_npc_presence(building_type: Option<i64>, shop: bool, open: bool, inside_open_shop: bool) -> bool {
    let t = building_type.unwrap_or(NO_BUILDING);
    let gate = (shop && !inside_open_shop) || (!shop && t <= HOUSE4 && t != HOUSE_FOR_SALE);
    gate && open
}
