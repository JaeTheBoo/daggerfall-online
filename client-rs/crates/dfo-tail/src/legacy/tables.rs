//! The game's tables the family law reads, restated from their JS homes (each pinned equal by the fixture):
//! `src/systems/chargen.js` CLASS_CAREERS, `src/systems/races.js` RACES and FACES_PER_RACE, `src/systems/statMods.js`
//! STAT_KEYS_ORDER, `src/systems/skills.js` SKILL_COUNT, `src/characters/mobile/mobilePerson.js` PERSON_TEXTURES and
//! PERSON_FACE_RECORDS, `src/systems/races.js` raceArt's heads, `src/systems/livingWorld/relations.js` FRIEND_AT and EVENTS,
//! `src/systems/court.js` the legal bounds, `src/systems/banking.js` HOUSES_PER_REGION.

/// The eighteen stock careers, by index.
pub const CLASS_CAREERS: [&str; 18] = [
    "Mage",
    "Spellsword",
    "Battlemage",
    "Sorcerer",
    "Healer",
    "Nightblade",
    "Bard",
    "Burglar",
    "Rogue",
    "Acrobat",
    "Thief",
    "Assassin",
    "Monk",
    "Archer",
    "Ranger",
    "Barbarian",
    "Warrior",
    "Knight",
];

/// The eight races, in the RACES object's key order, with their ids.
pub const RACES: [(&str, i64); 8] = [
    ("Breton", 1),
    ("Redguard", 2),
    ("Nord", 3),
    ("DarkElf", 4),
    ("HighElf", 5),
    ("WoodElf", 6),
    ("Khajiit", 7),
    ("Argonian", 8),
];

/// `RACES[key]`: a race's id.
pub fn race_id(key: &str) -> Option<i64> {
    RACES.iter().find(|r| r.0 == key).map(|r| r.1)
}

/// `RACE_KEYS.includes(v)`.
pub fn is_race(v: Option<&serde_json::Value>) -> bool {
    v.and_then(serde_json::Value::as_str).is_some_and(|k| race_id(k).is_some())
}

/// The chargen heads a race has.
pub const FACES_PER_RACE: f64 = 10.0;

/// The eight stats, in the sheet's order.
pub const STAT_KEYS_ORDER: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// The thirty-five skills.
pub const SKILL_COUNT: f64 = 35.0;

/// A town walker's outfit archives, by outfit race and sex.
pub fn person_textures(race: &str, female: bool) -> [i64; 4] {
    match (race, female) {
        ("Redguard", false) => [381, 382, 383, 384],
        ("Redguard", true) => [395, 396, 397, 398],
        ("Nord", false) => [387, 388, 389, 390],
        ("Nord", true) => [392, 393, 451, 452],
        (_, false) => [385, 386, 391, 394],
        (_, true) => [453, 454, 455, 456],
    }
}

/// A town walker's first face record, by outfit race, sex and variant.
pub fn person_face_records(race: &str, female: bool) -> [i64; 4] {
    match (race, female) {
        ("Redguard", false) => [336, 312, 336, 312],
        ("Redguard", true) => [144, 144, 120, 96],
        ("Nord", false) => [240, 264, 168, 192],
        ("Nord", true) => [72, 0, 48, 0],
        (_, false) => [192, 216, 288, 240],
        (_, true) => [72, 72, 24, 72],
    }
}

/// `raceArt(race, sex).heads`: the chargen heads file (an unknown race reads as the Breton's).
pub fn heads_of(race: &str, female: bool) -> String {
    let art = RACES.iter().position(|r| r.0 == race).unwrap_or(0);
    format!("FACE{}{art}I0.CIF", if female { 1 } else { 0 })
}

/// The regard a resident counts a friend at.
pub const FRIEND_AT: f64 = 40.0;

/// `EVENTS[k]` of the Living World's relations that the courtship deeds name.
pub fn event_regard(kind: &str) -> Option<f64> {
    Some(match kind {
        "compliment" => 2.0,
        "gift" => 8.0,
        "embrace" => 3.0,
        "kiss" => 4.0,
        _ => return None,
    })
}

/// A region's legal reputation, held to these.
pub const LEGAL_REP_MIN: f64 = -100.0;
pub const LEGAL_REP_MAX: f64 = 100.0;

/// The bank deeds this many houses a region.
pub const HOUSES_PER_REGION: i64 = 3;

/// `GENDERS`: the name banks' male and female.
pub const GENDER_MALE: i64 = 0;
pub const GENDER_FEMALE: i64 = 1;
