//! The Daedra summoner of every Beautiful Villages temple (src/world/curatedPeople.js): the mod's 24 temple designs
//! leave their deity's summoner out; each listed block (by the name the town lays it under, served by the pack) stands
//! Daggerfall's own summoner of the temple's deity at a measured spot, where the record is a temple of that deity with
//! no summoner already. The table is the JS's own rows (the conformance test holds every field to them).

use dfo_society::guild_services::NPC_SERVICE;

/// The pack whose temples are curated.
pub const TEMPLE_SUMMONER_VENDOR: &str = "beautiful-villages";
/// The Mages Guild's summoner: a DaedraSummoning person of no temple.
const MAGES_GUILD_SUMMONER: i64 = 66;

/// SUMMONER_FACTIONS: the deities' summoners, the factions DaedraSummoning names, the Mages Guild's aside.
pub fn summoner_factions() -> Vec<i64> {
    let mut ids: Vec<i64> = NPC_SERVICE
        .iter()
        .filter(|(id, kind)| *kind == "DaedraSummoning" && *id != MAGES_GUILD_SUMMONER)
        .map(|(id, _)| *id)
        .collect();
    // Object.entries lists integer keys ascending
    ids.sort_unstable();
    ids
}

/// A curated person record, as the block reader's people records read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuratedPerson {
    pub position: i64,
    pub x_pos: i64,
    pub y_pos: i64,
    pub z_pos: i64,
    pub faction_id: i64,
    pub flags: i64,
    pub texture_archive: i64,
    pub texture_record: i64,
}

impl CuratedPerson {
    /// The reader's texture bitfield: the archive over seven bits of record.
    pub fn texture_bitfield(&self) -> i64 {
        ((self.texture_archive << 7) | (self.texture_record & 0x7f)) & 0xffff
    }
}

/// A row: the block, the temple's record, its deity (the building's faction) and the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuratedRow {
    pub block: &'static str,
    pub record: usize,
    pub deity: i64,
    pub person: CuratedPerson,
}

const fn row(block: &'static str, record: usize, deity: i64, p: [i64; 8]) -> CuratedRow {
    CuratedRow {
        block,
        record,
        deity,
        person: CuratedPerson {
            position: p[0],
            x_pos: p[1],
            y_pos: p[2],
            z_pos: p[3],
            faction_id: p[4],
            flags: p[5],
            texture_archive: p[6],
            texture_record: p[7],
        },
    }
}

/// CURATED_TEMPLE_SUMMONERS: the measured rows.
pub const CURATED_TEMPLE_SUMMONERS: [CuratedRow; 24] = [
    row("TEMPASA0.RMB", 24, 21, [8032, -90, 0, -226, 456, 1, 177, 4]),
    row("TEMPASA1.RMB", 21, 21, [8032, -90, 0, -226, 456, 1, 177, 4]),
    row("TEMPASA2.RMB", 25, 21, [8032, -90, 0, -232, 456, 1, 177, 4]),
    row("TEMPASB0.RMB", 9, 22, [49857, 97, 0, 224, 464, 1, 181, 0]),
    row("TEMPASC0.RMB", 9, 24, [50600, -93, 0, 176, 470, 33, 184, 29]),
    row("TEMPASD0.RMB", 13, 26, [49353, 97, 0, 314, 475, 33, 181, 5]),
    row("TEMPASD1.RMB", 11, 26, [49353, 97, 0, 314, 475, 33, 181, 5]),
    row("TEMPASE0.RMB", 26, 29, [8203, 82, 0, 146, 488, 33, 184, 10]),
    row("TEMPASF0.RMB", 12, 27, [54605, 82, 0, 96, 482, 1, 182, 40]),
    row("TEMPASF1.RMB", 12, 27, [54605, 82, 0, 96, 482, 1, 182, 40]),
    row("TEMPASG0.RMB", 18, 33, [43356, 162, 0, -98, 492, 33, 181, 1]),
    row("TEMPASH0.RMB", 11, 35, [36089, -92, 0, 122, 498, 1, 177, 4]),
    row("TEMPASH1.RMB", 13, 35, [36089, -92, 0, 122, 498, 1, 177, 4]),
    row("TEMPASH2.RMB", 12, 35, [36089, -92, 0, 122, 498, 1, 177, 4]),
    row("TEMPASH3.RMB", 3, 35, [36089, -92, 0, 122, 498, 1, 177, 4]),
    row("TEMPASH4.RMB", 4, 35, [36089, -92, 0, 122, 498, 1, 177, 4]),
    row("TEMPBSA0.RMB", 9, 21, [8032, -90, 0, -226, 456, 1, 177, 4]),
    row("TEMPBSB0.RMB", 9, 22, [49857, 97, 0, 224, 464, 1, 181, 0]),
    row("TEMPBSC0.RMB", 12, 24, [50600, -93, 0, 176, 470, 33, 184, 29]),
    row("TEMPBSD0.RMB", 8, 26, [49353, 97, 0, 314, 475, 33, 181, 5]),
    row("TEMPBSE0.RMB", 7, 29, [8203, 82, 0, 146, 488, 33, 184, 10]),
    row("TEMPBSF0.RMB", 12, 27, [54605, 82, 0, 96, 482, 1, 182, 40]),
    row("TEMPBSG0.RMB", 10, 33, [43356, 162, 0, -98, 492, 33, 181, 1]),
    row("TEMPBSH0.RMB", 8, 35, [36089, -92, 0, 122, 498, 1, 177, 4]),
];

/// curatedSummonersOf: the rows a block of `name` served by `vendor` takes.
pub fn curated_summoners_of(name: &str, vendor: &str) -> Vec<&'static CuratedRow> {
    if vendor != TEMPLE_SUMMONER_VENDOR {
        return Vec::new();
    }
    CURATED_TEMPLE_SUMMONERS.iter().filter(|r| r.block == name).collect()
}

/// A block's record as curateBlockPeople reads it: whether it has an interior, its building's faction, and the
/// factions of the people its interior holds.
pub trait CuratedBlock {
    fn has_interior(&self, record: usize) -> bool;
    fn building_faction(&self, record: usize) -> Option<f64>;
    fn people_factions(&self, record: usize) -> Vec<f64>;
    /// Stand the person in the record's interior (pushed last; the header's count follows).
    fn push_person(&mut self, record: usize, person: &CuratedPerson);
}

/// curateBlockPeople: stand each listed temple's summoner in a block `name` (its servedName, else its own) served by
/// `vendor`. Answers how many stood.
pub fn curate_block_people(block: &mut dyn CuratedBlock, name: &str, vendor: &str) -> usize {
    let factions = summoner_factions();
    let mut stood = 0;
    for r in curated_summoners_of(name, vendor) {
        if !block.has_interior(r.record) || block.building_faction(r.record) != Some(r.deity as f64) {
            continue;
        }
        if block.people_factions(r.record).iter().any(|f| factions.iter().any(|g| *g as f64 == *f)) {
            continue;
        }
        block.push_person(r.record, &r.person);
        stood += 1;
    }
    stood
}
