//! A standing person's identity (src/characters/staticNpc.js, DFU's StaticNPC.cs): derived from the position and the
//! faction, never stored. The name draw itself (`personName` off the seeded stream) is the caller's `NameDraw`;
//! dfo-quest and dfo-society hold the name banks.

/// StaticNPC.Context.
pub mod context {
    pub const CUSTOM: i32 = 0;
    pub const DUNGEON: i32 = 1;
    pub const BUILDING: i32 = 2;
}

/// The Races enum (src/systems/races.js).
pub mod races {
    pub const BRETON: i32 = 1;
    pub const REDGUARD: i32 = 2;
    pub const NORD: i32 = 3;
    pub const DARK_ELF: i32 = 4;
    pub const HIGH_ELF: i32 = 5;
    pub const WOOD_ELF: i32 = 6;
    pub const KHAJIIT: i32 = 7;
    pub const ARGONIAN: i32 = 8;
}

/// FactionFile.FactionTypes.Individual.
pub const FACTION_INDIVIDUAL: i32 = 4;
pub const CHILDREN_FACTION_ID: i32 = 514;
/// BankTypes.Breton: GetNameBankOfCurrentRegion's fallback.
pub const BANK_BRETON: i32 = 0;

/// StaticNPC.NPCData; `Default` is C#'s all-zero struct (`ZERO_NPC_DATA`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NpcData {
    pub hash: i32,
    pub flags: i32,
    pub faction_id: i32,
    pub name_seed: i32,
    /// 0 male, 1 female.
    pub gender: i32,
    pub race: i32,
    pub context: i32,
    pub map_id: i32,
    pub location_id: i32,
    pub building_key: i32,
    pub name_bank: i32,
    pub billboard_archive_index: i32,
    pub billboard_record_index: i32,
    /// A name a caller set (`personName`), shown in place of the drawn one.
    pub person_name: Option<String>,
}

/// `positionHash(x, y, z)`: Int32 arithmetic.
pub fn position_hash(x: i32, y: i32, z: i32) -> i32 {
    x ^ y.wrapping_shl(2) ^ (z >> 2)
}

/// A block's person record, as staticNpcData reads it (`None` reads 0).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PersonRecord {
    pub raw_x: i32,
    pub raw_y: i32,
    pub raw_z: i32,
    pub flags: i32,
    pub faction_id: i32,
    pub texture_archive: i32,
    pub texture_record: i32,
    pub position: i32,
}

/// The faction lookup the identity reads: a faction's FACTION.TXT race, its type and its name.
pub trait FactionLookup {
    fn faction(&self, id: i32) -> Option<FactionRow>;
}

/// One FACTION.TXT row's fields the identity reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FactionRow {
    pub race: i32,
    pub kind: i32,
    pub name: String,
}

/// `staticNpcData(pn, { mapId, locationIndex, buildingKey, getFaction, raceOfCurrentRegion, context })`.
pub fn static_npc_data(
    pn: &PersonRecord,
    map_id: i32,
    location_index: i32,
    building_key: i32,
    factions: Option<&dyn FactionLookup>,
    region_race: i32,
    context: i32,
) -> NpcData {
    NpcData {
        hash: position_hash(pn.raw_x, pn.raw_y, pn.raw_z),
        flags: pn.flags,
        faction_id: pn.faction_id,
        billboard_archive_index: pn.texture_archive,
        billboard_record_index: pn.texture_record,
        name_seed: pn.position ^ building_key.wrapping_add(location_index),
        gender: if pn.flags & 32 == 32 { 1 } else { 0 },
        race: race_from_faction(pn.faction_id, factions, region_race),
        context,
        building_key,
        map_id,
        ..NpcData::default()
    }
}

/// `exteriorNpcFlags(flags, flatData)`: a street flat's gender is FLATS.CFG's (`gender` its column, `None` when the
/// flat is not in FLATS.CFG).
pub fn exterior_npc_flags(flags: i32, flat_gender: Option<&str>) -> i32 {
    match flat_gender {
        None => flags,
        Some(g) if g.contains('2') => flags | 32,
        Some(_) => flags & 223,
    }
}

/// `layoutNpcData({ hash, gender, factionID, nameSeed })`: the direct overload a quest Person's click runs through.
pub fn layout_npc_data(
    hash: i32,
    gender: i32,
    faction_id: i32,
    name_seed: i32,
    factions: Option<&dyn FactionLookup>,
    region_race: i32,
) -> NpcData {
    NpcData {
        hash,
        flags: if gender == 0 { 0 } else { 32 },
        faction_id,
        name_seed: if name_seed == -1 { hash } else { name_seed },
        gender,
        race: race_from_faction(faction_id, factions, region_race),
        context: context::CUSTOM,
        ..NpcData::default()
    }
}

/// `raceFromFaction(factionId, getFaction, raceOfCurrentRegion)`: a named faction lends its race, else the region's.
pub fn race_from_faction(faction_id: i32, factions: Option<&dyn FactionLookup>, region_race: i32) -> i32 {
    if faction_id != 0 {
        let race = factions.and_then(|f| f.faction(faction_id)).map_or(0, |r| r.race);
        if let Some(r) = race_from_faction_race(race) {
            return r;
        }
    }
    region_race
}

/// `factionRaceFromRace(race)`: Races to FACTION.TXT's own numbering, -1 for none.
pub fn faction_race_from_race(race: i32) -> i32 {
    use races::*;
    match race {
        NORD => 0,
        KHAJIIT => 1,
        REDGUARD => 2,
        BRETON => 3,
        ARGONIAN => 4,
        WOOD_ELF => 5,
        HIGH_ELF => 6,
        DARK_ELF => 7,
        _ => -1,
    }
}

/// `raceFromFactionRace(factionRace)`: FACTION.TXT's race to Races, `None` for None, Skakmat, Orc, Vampire, Fey.
pub fn race_from_faction_race(faction_race: i32) -> Option<i32> {
    use races::*;
    Some(match faction_race {
        0 => NORD,
        1 => KHAJIIT,
        2 => REDGUARD,
        3 => BRETON,
        4 => ARGONIAN,
        5 => WOOD_ELF,
        6 => HIGH_ELF,
        7 => DARK_ELF,
        _ => return None,
    })
}

/// The seeded name draw: `srand(seed)` then `personName(bank, gender)`.
pub trait NameDraw {
    fn draw(&mut self, seed: i32, bank: i32, gender: i32) -> String;
}

/// `staticNpcName(data, { getFaction, nameBank })`: an Individual faction's own name, else the seeded draw (a set
/// `person_name` shown over it). The draw is made either way, as the JS draws it.
pub fn static_npc_name(
    data: &NpcData,
    factions: Option<&dyn FactionLookup>,
    name_bank: Option<i32>,
    names: &mut dyn NameDraw,
) -> String {
    if let Some(fd) = factions.and_then(|f| f.faction(data.faction_id)) {
        if fd.kind == FACTION_INDIVIDUAL {
            return fd.name;
        }
    }
    let drawn = names.draw(data.name_seed, name_bank.unwrap_or(BANK_BRETON), data.gender);
    match &data.person_name {
        Some(p) if !p.is_empty() => p.clone(),
        _ => drawn,
    }
}

/// `isChildNPCTexture(archive, record)`.
pub fn is_child_npc_texture(archive: i32, record: i32) -> bool {
    let records: &[i32] = match archive {
        181 | 197 => &[3],
        182 => &[4, 5, 6, 18, 36, 37, 38, 42, 43, 52, 53],
        184 => &[15],
        186 => &[4, 5, 6, 7, 19, 37, 38, 39, 43, 44, 53, 54],
        334 => &[2, 3, 6, 9, 12],
        346 => &[2, 3, 12, 15, 16, 18],
        357 => &[5, 6, 7, 8],
        _ => &[],
    };
    records.contains(&record)
}

/// `isChildNPCData(data)`.
pub fn is_child_npc_data(data: Option<&NpcData>) -> bool {
    data.is_some_and(|d| {
        is_child_npc_texture(d.billboard_archive_index, d.billboard_record_index) || d.faction_id == CHILDREN_FACTION_ID
    })
}
