//! Roleplay & Realism's NPC variants (`src/systems/roleplayRealism/rrVariants.js`): a shop or tavern keeper's
//! picture by the building's quality, a resident's by its name seed. The art's registration is the render track's.

use super::ModSwitches;

/// `RR_NPC_XML_SCALE`: the 197 archive's billboard scales by record.
pub const RR_NPC_XML_SCALE: [[f64; 2]; 7] =
    [[1.205, 0.987], [1.516, 0.95], [1.205, 0.938], [1.237, 1.333], [1.0, 0.98], [1.2, 1.03], [3.0, 0.8]];
/// `RR_NPC_ARCHIVE`.
pub const RR_NPC_ARCHIVE: i64 = 197;
/// `RR_BUTTON_RECORDS`.
pub const RR_BUTTON_RECORDS: [i64; 17] = [21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37];
/// `RR_ART_DIR`.
pub const RR_ART_DIR: &str = "art/roleplay-realism";

/// `rrRecord182_0(quality)`.
pub fn rr_record_182_0(quality: f64) -> i64 {
    match quality {
        q if (6.0..=9.0).contains(&q) => 0,
        q if (10.0..=13.0).contains(&q) => 1,
        q if (14.0..=17.0).contains(&q) => 2,
        q if (18.0..=20.0).contains(&q) => 3,
        _ => -1,
    }
}

// shortcut: private copy of src/world/buildingNames.js:BUILDING_TYPES (Tavern, the houses) and src/systems/shopStock.js:isShop, dedupe at merge.
const TAVERN: f64 = 15.0;
const SHOPS: [f64; 9] = [0.0, 2.0, 5.0, 6.0, 7.0, 8.0, 9.0, 12.0, 13.0];

/// `isShop(buildingType)` (src/systems/shopStock.js).
pub fn is_shop(t: f64) -> bool {
    SHOPS.contains(&t)
}

/// `isResidence(t)` (src/world/buildingNames.js): House1..House4.
pub fn is_residence(t: f64) -> bool {
    (17.0..=20.0).contains(&t)
}

/// `rrShopTavernRecord(archive, record, buildingType, quality)`: the 197 record, or -1.
pub fn rr_shop_tavern_record(archive: f64, record: f64, building_type: f64, quality: f64) -> i64 {
    if archive != 182.0 || !(building_type == TAVERN || is_shop(building_type)) {
        return -1;
    }
    match record {
        r if r == 0.0 => rr_record_182_0(quality),
        r if r == 1.0 => {
            if quality < 12.0 {
                4
            } else if quality > 14.0 {
                5
            } else {
                -1
            }
        }
        r if r == 2.0 => {
            if quality > 12.0 {
                6
            } else {
                -1
            }
        }
        _ => -1,
    }
}

const GENDER_182_F: [f64; 5] = [10.0, 12.0, 28.0, 41.0, 45.0];
const GENDER_182_M: [f64; 7] = [15.0, 17.0, 19.0, 20.0, 35.0, 39.0, 46.0];
const GENDER_184_F: [f64; 12] = [1.0, 7.0, 9.0, 10.0, 19.0, 22.0, 23.0, 26.0, 28.0, 29.0, 30.0, 33.0];
const GENDER_184_M: [f64; 8] = [0.0, 4.0, 16.0, 17.0, 20.0, 21.0, 24.0, 25.0];

/// `rrResidentGender(archive, record)`: 1 a woman, 0 a man, -1 not a person to replace.
pub fn rr_resident_gender(archive: f64, record: f64) -> i64 {
    let (f, m): (&[f64], &[f64]) = if archive == 182.0 {
        (&GENDER_182_F, &GENDER_182_M)
    } else if archive == 184.0 {
        (&GENDER_184_F, &GENDER_184_M)
    } else {
        return -1;
    };
    if f.contains(&record) {
        1
    } else if m.contains(&record) {
        0
    } else {
        -1
    }
}

/// `raceOfPeople(people)` (src/characters/mobile/mobilePerson.js): Nord (0), Redguard (2), else Breton.
pub fn race_of_people(people: Option<f64>) -> &'static str {
    match people {
        Some(p) if p == 0.0 => "Nord",
        Some(p) if p == 2.0 => "Redguard",
        _ => "Breton",
    }
}

/// `walkerRace(people, region)` (src/characters/mobile/mobilePerson.js): a Redguard region's folk are Redguards (`redguard_region`, the world
/// grid's areaRace - TAMRIEL-WIDE), else the climate's.
pub fn walker_race(people: Option<f64>, redguard_region: bool) -> &'static str {
    if redguard_region {
        "Redguard"
    } else {
        race_of_people(people)
    }
}

// shortcut: private copy of src/characters/mobile/mobilePerson.js:PERSON_TEXTURES, PERSON_FACE_RECORDS,
// PERSON_IDLE_RECORD and NUM_PERSON_FACE_VARIANTS, dedupe at merge.
const PERSON_IDLE_RECORD: i64 = 5;
const NUM_PERSON_FACE_VARIANTS: f64 = 24.0;
fn person_tables(race: &str) -> ([[i64; 4]; 2], [[i64; 4]; 2]) {
    match race {
        "Redguard" => ([[381, 382, 383, 384], [395, 396, 397, 398]], [[336, 312, 336, 312], [144, 144, 120, 96]]),
        "Nord" => ([[387, 388, 389, 390], [392, 393, 451, 452]], [[240, 264, 168, 192], [72, 0, 48, 0]]),
        _ => ([[385, 386, 391, 394], [453, 454, 455, 456]], [[192, 216, 288, 240], [72, 72, 24, 72]]),
    }
}

/// `rrResidentVariant`'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResidentVariant {
    /// The JS record's `textureArchive`.
    pub texture_archive: i64,
    /// The JS record's `textureRecord`.
    pub texture_record: i64,
    /// The JS record's `faceIndex`.
    pub face_index: f64,
    /// The JS record's `gender`.
    pub gender: i64,
}

/// `rrResidentVariant({ archive, record, factionID, nameSeed }, race)`.
pub fn rr_resident_variant(
    archive: f64,
    record: f64,
    faction_id: f64,
    name_seed: f64,
    race: &str,
) -> Option<ResidentVariant> {
    let gender = rr_resident_gender(archive, record);
    if gender == -1 || faction_id != 0.0 {
        return None;
    }
    let face_variant = name_seed % 29.0;
    if face_variant >= NUM_PERSON_FACE_VARIANTS {
        return None;
    }
    let outfit = name_seed % 4.0;
    let sex = if gender == 0 { 0 } else { 1 };
    let (tex, faces) = person_tables(race);
    // a negative or fractional seed indexes nothing in the JS (an undefined archive): no variant here
    let o = (outfit >= 0.0 && outfit.fract() == 0.0).then_some(outfit as usize)?;
    Some(ResidentVariant {
        texture_archive: tex[sex][o],
        texture_record: PERSON_IDLE_RECORD,
        face_index: faces[sex][o] as f64 + face_variant,
        gender,
    })
}

/// The interior person (`pn`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InteriorPerson {
    /// The JS record's `textureArchive`.
    pub texture_archive: f64,
    /// The JS record's `textureRecord`.
    pub texture_record: f64,
    /// The JS record's `factionId`.
    pub faction_id: f64,
}

/// `rrVariantPerson`'s answer: the new picture, and (a resident) the face to write for the flat it was born as.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VariantPick {
    /// The JS record's `textureArchive`.
    pub texture_archive: i64,
    /// The JS record's `textureRecord`.
    pub texture_record: i64,
    /// The JS record's `faceOverride`.
    pub face_override: Option<f64>,
}

/// `rrVariantPerson(pn, { buildingType, quality, nameSeed, worldClimate, region })`: the keeper's swap in a tavern or
/// shop, the resident's in a house. `people` is the climate's People, `redguard_region` the region's race.
pub fn rr_variant_person(
    rr: &ModSwitches,
    pn: &InteriorPerson,
    building_type: f64,
    quality: f64,
    name_seed: f64,
    people: Option<f64>,
    redguard_region: bool,
) -> Option<VariantPick> {
    if rr.module("variantNpcs") {
        let r = rr_shop_tavern_record(pn.texture_archive, pn.texture_record, building_type, quality);
        if r > -1 {
            return Some(VariantPick { texture_archive: RR_NPC_ARCHIVE, texture_record: r, face_override: None });
        }
    }
    if rr.module("variantResidents") && is_residence(building_type) {
        let race = walker_race(people, redguard_region);
        if let Some(v) = rr_resident_variant(pn.texture_archive, pn.texture_record, pn.faction_id, name_seed, race) {
            return Some(VariantPick {
                texture_archive: v.texture_archive,
                texture_record: v.texture_record,
                face_override: Some(v.face_index),
            });
        }
    }
    None
}
