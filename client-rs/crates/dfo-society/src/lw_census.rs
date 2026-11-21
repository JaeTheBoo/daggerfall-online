//! The census (`src/systems/livingWorld/census.js`): who lives in a town, minted from the town itself. A town's
//! travellers and watch come from its MAPS row alone; its households from its buildings. Each resident's look, temper
//! and class are drawn once from their own seed, so every reader sees the same person.
//!
//! The world's geography and the name banks come in through [`CensusWorld`]; the provinces' peoples
//! (src/characters/provinceFolk.js) and the walkers' picture tables (src/characters/mobile/mobilePerson.js) are ported here.
//!
//! Full paths of the JS this module ports: `src/characters/areaNameBank.js`.

use crate::lw_seed::{lw_seed, pick_of, pick_weighted, roll_int, SeededRng};
use crate::town_js::{pow, u32_of};
use crate::town_tables::{
    building as bt, mobile as m, name_bank_of_race, theatre_of_region, BANK_IMPERIAL, FEMALE, MALE, THEATRE_KEYS,
};
use dfo_sheet::js::{max, min, number_to_string, to_int32};

/// What the census asks of the world and its name banks (dfo-assets implements it over the JS's own tables).
pub trait CensusWorld {
    /// src/world/worldWide/worldGrid.js `areaRace(a)` for an integer area: the race its people are.
    fn area_race(&self, area: f64) -> Option<String>;
    /// src/world/worldWide/worldGrid.js `theatreOfArea(a)`: 0 the Bay's, 1..9 a province's, else none.
    fn theatre_of_area(&self, area: f64) -> f64;
    /// src/world/tamriel/tamrielBiomes.js `tamrielBiomeAt(px, py)?.key`, at a whole map pixel.
    fn biome_key_at(&self, px: f64, py: f64) -> Option<String>;
    /// src/characters/areaNameBank.js `nameBankOfArea(area)`.
    fn name_bank_of_area(&self, area: f64) -> i32;
    /// src/characters/personNames.js `personName(bank, gender, { race, region, home })` with DFRandom seeded `srand(srand)` and put
    /// back after (`seededPersonName`).
    fn person_name(&self, srand: u32, bank: i32, gender: i32, race: &str, region: f64, home: Option<&str>) -> String;
    /// src/characters/nameHelper.js `fullName(bank, gender)` with DFRandom seeded `srand(srand)` and put back after.
    fn full_name(&self, srand: u32, bank: i32, gender: i32) -> String;
}

/// `CENSUS_MAX`, `CENSUS_PER_BLOCK`, `CENSUS_CAP`: a town keeps 10 a block, never fewer than 260 nor more than 520.
pub const CENSUS_MAX: f64 = 260.0;
pub const CENSUS_PER_BLOCK: f64 = 10.0;
pub const CENSUS_CAP: f64 = 520.0;
/// From this many blocks a town's houses are fuller, to `CENSUS_CROWD_MAX` more each.
pub const CROWD_FROM_BLOCKS: f64 = 16.0;
pub const CENSUS_CROWD_MAX: f64 = 2.0;
const CROWD_SALT: f64 = 0x6372 as f64;
/// A quarter's households' slots begin at its number times this.
pub const QUARTER_SLOTS: f64 = 1000.0;
/// The watch's companies, one to each day of its rotation.
pub const WATCH_COMPANIES: f64 = 4.0;
/// A city keeps a patrol, a noble and a minstrel from this many blocks.
pub const CITY_COURT_BLOCKS: f64 = 16.0;

/// `JOBS`, in the JS's order.
pub const JOBS: [&str; 30] = [
    "keeper",
    "helper",
    "smith",
    "clerk",
    "scholar",
    "innkeeper",
    "server",
    "priest",
    "guildsman",
    "courtier",
    "guard",
    "labourer",
    "farmer",
    "fisher",
    "crafter",
    "homemaker",
    "beggar",
    "merchant",
    "mercenary",
    "adventurer",
    "sailor",
    "pilgrim",
    "courier",
    "pedlar",
    "carter",
    "hunter",
    "patrol",
    "noble",
    "retainer",
    "minstrel",
];
/// The jobs that travel, in the order their slots are dealt; then the road's, the more and the wide ranks.
pub const TRAVELLER_JOBS: [&str; 7] = ["merchant", "mercenary", "adventurer", "sailor", "pilgrim", "courier", "pedlar"];
pub const ROAD_JOBS: [&str; 6] = ["carter", "hunter", "patrol", "noble", "retainer", "minstrel"];
pub const MORE_JOBS: [&str; 3] = ["pedlar", "pilgrim", "courier"];
pub const WIDE_JOBS: [&str; 5] = ["adventurer", "pedlar", "pilgrim", "courier", "hunter"];

/// The classes each armed traveller walks out in.
pub const ADVENTURER_CLASSES: [i32; 18] =
    [128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145];
pub const MERCENARY_CLASSES: [i32; 7] =
    [m::WARRIOR, m::KNIGHT, m::BARBARIAN, m::ARCHER, m::RANGER, m::SPELLSWORD, m::BATTLEMAGE];
pub const COURIER_CLASSES: [i32; 3] = [m::ACROBAT, m::RANGER, m::ROGUE];
pub const HUNTER_CLASSES: [i32; 2] = [m::ARCHER, m::RANGER];
pub const RETAINER_CLASSES: [i32; 3] = [m::KNIGHT, m::WARRIOR, m::ARCHER];

/// The walkers' outfits by race and sex (src/characters/mobile/mobilePerson.js `PERSON_TEXTURES`), and the watch's.
pub const PERSON_TEXTURES: [(&str, [i32; 4], [i32; 4]); 3] = [
    ("Redguard", [381, 382, 383, 384], [395, 396, 397, 398]),
    ("Nord", [387, 388, 389, 390], [392, 393, 451, 452]),
    ("Breton", [385, 386, 391, 394], [453, 454, 455, 456]),
];
pub const GUARD_TEXTURE: i32 = 399;
/// The talk portrait's first record by race, sex and outfit (`PERSON_FACE_RECORDS`), and the variants after it.
pub const PERSON_FACE_RECORDS: [(&str, [i32; 4], [i32; 4]); 3] = [
    ("Redguard", [336, 312, 336, 312], [144, 144, 120, 96]),
    ("Nord", [240, 264, 168, 192], [72, 0, 48, 0]),
    ("Breton", [192, 216, 288, 240], [72, 72, 24, 72]),
];
pub const NUM_PERSON_FACE_VARIANTS: f64 = 24.0;

/// A people: its key and its races by weight (out of 100), its own race first.
#[derive(Debug, PartialEq)]
pub struct Folk {
    pub key: &'static str,
    pub rows: &'static [(&'static str, u32)],
}

/// src/characters/provinceFolk.js `PROVINCE_FOLK`: each province's people past the Bay.
pub const PROVINCE_FOLK: [Folk; 9] = [
    Folk {
        key: "HighRock",
        rows: &[("Breton", 82), ("Redguard", 5), ("Nord", 4), ("Imperial", 4), ("HighElf", 3), ("WoodElf", 2)],
    },
    Folk {
        key: "Hammerfell",
        rows: &[("Redguard", 82), ("Breton", 6), ("Imperial", 5), ("Khajiit", 3), ("Nord", 2), ("DarkElf", 2)],
    },
    Folk {
        key: "Skyrim",
        rows: &[("Nord", 84), ("Imperial", 5), ("Breton", 4), ("DarkElf", 4), ("Khajiit", 2), ("Redguard", 1)],
    },
    Folk {
        key: "Morrowind",
        rows: &[("DarkElf", 82), ("Imperial", 6), ("Argonian", 4), ("Nord", 3), ("Breton", 3), ("Khajiit", 2)],
    },
    Folk { key: "Sumurset", rows: &[("HighElf", 92), ("WoodElf", 4), ("Imperial", 3), ("Breton", 1)] },
    Folk { key: "Valenwood", rows: &[("WoodElf", 82), ("HighElf", 6), ("Khajiit", 5), ("Imperial", 5), ("Breton", 2)] },
    Folk {
        key: "Elsweyr",
        rows: &[("Khajiit", 84), ("WoodElf", 6), ("Imperial", 5), ("Argonian", 3), ("Redguard", 2)],
    },
    Folk {
        key: "BlackMarsh",
        rows: &[("Argonian", 84), ("Imperial", 7), ("DarkElf", 5), ("Khajiit", 2), ("Breton", 2)],
    },
    Folk {
        key: "Imperial",
        rows: &[
            ("Imperial", 64),
            ("Breton", 6),
            ("Nord", 6),
            ("Redguard", 6),
            ("DarkElf", 4),
            ("WoodElf", 4),
            ("Khajiit", 4),
            ("HighElf", 3),
            ("Argonian", 3),
        ],
    },
];
/// src/characters/provinceFolk.js `ZONE_FOLK`: the zones whose people differ from their province's.
pub const ZONE_FOLK: [Folk; 4] = [
    Folk {
        key: "skyrimReach",
        rows: &[("Breton", 60), ("Nord", 28), ("Imperial", 4), ("Redguard", 3), ("DarkElf", 3), ("Khajiit", 2)],
    },
    Folk {
        key: "valenwoodReapersMarch",
        rows: &[("WoodElf", 55), ("Khajiit", 35), ("Imperial", 5), ("HighElf", 3), ("Breton", 2)],
    },
    Folk {
        key: "blackMarshGloomire",
        rows: &[("Argonian", 60), ("Imperial", 30), ("DarkElf", 4), ("Khajiit", 3), ("Breton", 3)],
    },
    Folk {
        key: "cyrodiilBlackwood",
        rows: &[
            ("Imperial", 60),
            ("Argonian", 16),
            ("Khajiit", 12),
            ("Breton", 4),
            ("Redguard", 3),
            ("WoodElf", 3),
            ("DarkElf", 2),
        ],
    },
];

/// A town as its MAPS row says it (or a place past the Bay): `area` what it is grouped by, `region` MapsFile's (-1
/// past the Bay), `blocks` its RMB grid's cells, `people` the climate's (0 Nord, 2 Redguard, 3 Breton).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LwTown {
    pub map_id: f64,
    pub name: Option<String>,
    pub px: Option<f64>,
    pub py: Option<f64>,
    pub kind: Option<f64>,
    pub region: Option<f64>,
    pub area: Option<f64>,
    pub people: Option<f64>,
    pub blocks: f64,
    pub port: bool,
}

/// A building summary's own columns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LwBuilding {
    pub key: f64,
    pub kind: f64,
    pub quality: Option<f64>,
    pub faction_id: Option<f64>,
}

/// One resident. `gender` GENDERS' number, `sex` the class sprites' word; `temper` 0 a lark, 1 the day's own, 2 a night
/// owl; `cls` the class sprite beyond the walls; `civvies` one of the watch's own outfits, off duty.
#[derive(Clone, Debug, PartialEq)]
pub struct Resident {
    pub id: String,
    pub town: u32,
    pub slot: f64,
    pub roll: char,
    pub name: String,
    pub gender: i32,
    pub sex: &'static str,
    pub race: String,
    pub variant: f64,
    pub archive: i32,
    pub face: f64,
    pub guard: bool,
    pub job: String,
    pub home: Option<f64>,
    pub work: Option<f64>,
    pub temper: u8,
    pub social: f64,
    pub pious: f64,
    pub drink: f64,
    pub cls: Option<i32>,
    pub level: f64,
    pub faction: f64,
    pub civvies: Option<i32>,
}

/// `censusMaxOf(town)`: the most people a town keeps, by its size.
pub fn census_max_of(town: &LwTown) -> f64 {
    max(CENSUS_MAX, min(CENSUS_CAP, CENSUS_PER_BLOCK * max(1.0, f64::from(to_int32(town.blocks)))))
}

fn blocks_of(town: &LwTown) -> f64 {
    max(1.0, f64::from(to_int32(town.blocks)))
}

/// `houseCrowdOf(town)`: how many more each house holds on average.
pub fn house_crowd_of(town: &LwTown) -> f64 {
    let b = blocks_of(town);
    if b < CROWD_FROM_BLOCKS {
        0.0
    } else {
        min(CENSUS_CROWD_MAX, (b - CROWD_FROM_BLOCKS) / CROWD_FROM_BLOCKS)
    }
}

/// `isHome(type)`: House1-House6.
pub fn is_home(kind: f64) -> bool {
    kind >= bt::HOUSE1 && kind <= bt::HOUSE6
}

/// `SHOP_JOB[type]`: the trade a shop makes its keeper.
pub fn shop_job(kind: f64) -> Option<&'static str> {
    match kind {
        k if k == bt::ALCHEMIST => Some("keeper"),
        k if k == bt::ARMORER => Some("smith"),
        k if k == bt::BANK => Some("clerk"),
        k if k == bt::BOOKSELLER => Some("scholar"),
        k if k == bt::CLOTHING_STORE => Some("keeper"),
        k if k == bt::FURNITURE_STORE => Some("keeper"),
        k if k == bt::GEM_STORE => Some("keeper"),
        k if k == bt::GENERAL_STORE => Some("keeper"),
        k if k == bt::LIBRARY => Some("scholar"),
        k if k == bt::PAWN_SHOP => Some("keeper"),
        k if k == bt::WEAPON_SMITH => Some("smith"),
        _ => None,
    }
}

/// `hasShopJob(type)`.
pub fn has_shop_job(kind: f64) -> bool {
    shop_job(kind).is_some()
}

/// `raceOfPeople(people)`: the climate's people as the walkers' table.
pub fn race_of_people(people: Option<f64>) -> &'static str {
    match people {
        Some(0.0) => "Nord",
        Some(2.0) => "Redguard",
        Some(3.0) => "Breton",
        _ => "Breton",
    }
}

/// `walkerRace(people, region)`: a Redguard area's walkers are Redguards, else the climate's.
pub fn walker_race(world: &dyn CensusWorld, people: Option<f64>, region: Option<f64>) -> String {
    let redguard = region
        .filter(|r| r.is_finite() && r.fract() == 0.0)
        .is_some_and(|r| world.area_race(r).as_deref() == Some("Redguard"));
    if redguard {
        "Redguard".into()
    } else {
        race_of_people(people).into()
    }
}

fn textures_of(race: &str) -> Option<&'static (&'static str, [i32; 4], [i32; 4])> {
    PERSON_TEXTURES.iter().find(|(r, _, _)| *r == race)
}

/// `spriteRaceOf(race, fallback)`: a race's own picture where Daggerfall draws one, else the town's.
pub fn sprite_race_of(race: &str, fallback: &str) -> String {
    if textures_of(race).is_some() {
        race.into()
    } else {
        fallback.into()
    }
}

fn folk_of_theatre(t: f64) -> Option<&'static Folk> {
    if !(t.is_finite() && t.fract() == 0.0 && t > 0.0) {
        return None;
    }
    let key = THEATRE_KEYS.get(t as usize)?;
    PROVINCE_FOLK.iter().find(|f| f.key == *key)
}

/// `folkOfRegion(r)`: a province's people, or none on the Bay.
pub fn folk_of_region(r: f64) -> Option<&'static Folk> {
    folk_of_theatre(theatre_of_region(r))
}

/// `folkOfArea(a)`.
pub fn folk_of_area(world: &dyn CensusWorld, a: f64) -> Option<&'static Folk> {
    folk_of_theatre(world.theatre_of_area(a))
}

/// `withZone(people, px, py)`: the zone's people where it names its own.
pub fn with_zone(
    world: &dyn CensusWorld,
    people: Option<&'static Folk>,
    px: Option<f64>,
    py: Option<f64>,
) -> Option<&'static Folk> {
    let (Some(p), Some(x), Some(y)) = (people, px, py) else { return people };
    if !(x.is_finite() && y.is_finite()) {
        return Some(p);
    }
    let key = world.biome_key_at(x.floor(), y.floor());
    Some(key.and_then(|k| ZONE_FOLK.iter().find(|z| z.key == k)).unwrap_or(p))
}

fn folk_mix(h: u32) -> u32 {
    let h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    let h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}

/// `folkRace(people, seed)`: one of a people by a whole-number seed, by weight.
pub fn folk_race(people: Option<&Folk>, seed: u32) -> Option<&'static str> {
    let p = people?;
    let first = p.rows.first()?;
    let total: u32 = p.rows.iter().map(|(_, w)| w).sum();
    let mut r = folk_mix(seed ^ 0x70f01c) % total.max(1);
    for (race, w) in p.rows {
        if r < *w {
            return Some(race);
        }
        r -= w;
    }
    Some(first.0)
}

/// `folkNameBank(race)`.
pub fn folk_name_bank(race: &str) -> i32 {
    if race == "Imperial" {
        BANK_IMPERIAL
    } else {
        name_bank_of_race(race)
    }
}

/// `residentName(seed, bank, gender)`: FullName on the bank, on the seed's own stream.
pub fn resident_name(world: &dyn CensusWorld, seed: f64, bank: i32, gender: i32) -> String {
    world.full_name(srand_of(u32_of(seed)), bank, gender)
}

fn srand_of(s: u32) -> u32 {
    if s == 0 {
        1
    } else {
        s
    }
}

/// The tempers by job: lark, day, owl weights.
fn temper_of(job: &str) -> [f64; 3] {
    match job {
        "farmer" | "fisher" | "carter" | "hunter" => [6.0, 3.0, 0.0],
        "minstrel" => [0.0, 3.0, 6.0],
        "innkeeper" | "server" => [0.0, 2.0, 6.0],
        "guard" => [2.0, 6.0, 2.0],
        "beggar" => [1.0, 4.0, 3.0],
        "adventurer" | "mercenary" => [1.0, 5.0, 3.0],
        "sailor" => [4.0, 4.0, 1.0],
        "priest" => [5.0, 4.0, 0.0],
        _ => [2.0, 7.0, 1.0],
    }
}

/// Where a resident is minted: their home and work, their faction, and a newcomer's generation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MintAt {
    pub home: Option<f64>,
    pub work: Option<f64>,
    pub faction: Option<f64>,
    pub gen: Option<f64>,
}

/// `mintResident(town, roll, slot, job, at)`: one resident from the town, the roll, the slot and the job.
pub fn mint_resident(world: &dyn CensusWorld, town: &LwTown, roll: char, slot: f64, job: &str, at: MintAt) -> Resident {
    let map = u32_of(town.map_id);
    let code = f64::from(roll as u32);
    let seed = match at.gen {
        None => lw_seed(&[f64::from(map), code, slot]),
        Some(g) => lw_seed(&[f64::from(map), code, slot, f64::from(0x67656e), g]),
    };
    let mut rng = SeededRng::new(seed);
    let climate = walker_race(world, town.people, town.area.or(town.region));
    let people = with_zone(
        world,
        match town.area {
            Some(a) => folk_of_area(world, a),
            None => folk_of_region(town.region.unwrap_or(-1.0)),
        },
        town.px,
        town.py,
    );
    let race: String = folk_race(people, lw_seed(&[f64::from(seed), f64::from(0x666f6c6b)]))
        .map(String::from)
        .unwrap_or_else(|| climate.clone());
    let sprite = sprite_race_of(&race, &climate);
    let guard = job == "guard";
    let female = !guard && rng.next_f64() < 0.5;
    let tables = textures_of(&sprite).unwrap_or(&PERSON_TEXTURES[2]);
    let set = if female { &tables.2 } else { &tables.1 };
    let variant = if guard { 0.0 } else { (rng.next_f64() * set.len() as f64).floor() };
    let faces = PERSON_FACE_RECORDS.iter().find(|(r, _, _)| *r == sprite).unwrap_or(&PERSON_FACE_RECORDS[2]);
    let face_set = if female { &faces.2 } else { &faces.1 };
    let face = f64::from(face_set.get(variant as usize).copied().unwrap_or(0))
        + (rng.next_f64() * NUM_PERSON_FACE_VARIANTS).floor();
    let gender = if female { FEMALE } else { MALE };
    let w = temper_of(job);
    let temper = pick_weighted(&mut rng, &[(0u8, w[0]), (1, w[1]), (2, w[2])]).copied().unwrap_or(1);
    let social = rng.next_f64();
    let pious = rng.next_f64();
    let drink = rng.next_f64();
    let mut cls = None;
    let mut level = roll_int(&mut rng, 1.0, 5.0);
    let pick = |rng: &mut SeededRng, list: &[i32]| pick_of(rng, list).copied();
    match job {
        "adventurer" => {
            cls = pick(&mut rng, &ADVENTURER_CLASSES);
            level = 1.0 + (19.0 * pow(rng.next_f64(), 1.6)).floor();
        }
        "mercenary" => {
            cls = pick(&mut rng, &MERCENARY_CLASSES);
            level = roll_int(&mut rng, 3.0, 14.0);
        }
        "courier" => {
            cls = pick(&mut rng, &COURIER_CLASSES);
            level = roll_int(&mut rng, 2.0, 8.0);
        }
        "hunter" => {
            cls = pick(&mut rng, &HUNTER_CLASSES);
            level = roll_int(&mut rng, 2.0, 8.0);
        }
        "patrol" => {
            cls = Some(m::KNIGHT);
            level = roll_int(&mut rng, 6.0, 14.0);
        }
        "retainer" => {
            cls = pick(&mut rng, &RETAINER_CLASSES);
            level = roll_int(&mut rng, 4.0, 12.0);
        }
        "minstrel" => {
            cls = Some(m::BARD);
            level = roll_int(&mut rng, 2.0, 8.0);
        }
        "guard" => level = roll_int(&mut rng, 5.0, 15.0),
        _ => {}
    }
    let region = town.area.or(town.region).unwrap_or(-1.0);
    let bank = if people.is_some() { folk_name_bank(&race) } else { world.name_bank_of_area(region) };
    // `seed ^ 0x5eed1e55` is an int32 in the JS; seededPersonName reads it `>>> 0 || 1`
    let name = world.person_name(srand_of(seed ^ 0x5eed1e55), bank, gender, &race, region, people.map(|p| p.key));
    let roll_part = if roll == 'h' { String::new() } else { roll.to_string() };
    let gen_part = at.gen.map(|g| format!("~{}", number_to_string(g))).unwrap_or_default();
    let civvies = guard.then(|| {
        let i = lw_seed(&[f64::from(seed), f64::from(0x63697673)]) as usize % tables.1.len();
        tables.1[i]
    });
    Resident {
        id: format!("L{map}.{roll_part}{}{gen_part}", number_to_string(slot)),
        town: map,
        slot,
        roll,
        name,
        gender,
        sex: if female { "female" } else { "male" },
        race,
        variant,
        archive: if guard { GUARD_TEXTURE } else { set.get(variant as usize).copied().unwrap_or(0) },
        face,
        guard,
        job: job.into(),
        home: at.home,
        work: at.work,
        temper,
        social,
        pious,
        drink,
        cls,
        level,
        faction: at.faction.unwrap_or(0.0),
        civvies,
    }
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    max(lo, min(hi, v))
}

/// A location type: a city, a hamlet, a village, a farm.
const CITY: f64 = 0.0;
const HAMLET: f64 = 1.0;
const VILLAGE: f64 = 2.0;
const FARM: f64 = 3.0;

fn is_rural(town: &LwTown) -> bool {
    matches!(town.kind, Some(k) if k == HAMLET || k == VILLAGE || k == FARM)
}

/// `travellerCounts(town)`: how many of each traveller a town keeps, in TRAVELLER_JOBS' order.
pub fn traveller_counts(town: &LwTown) -> [f64; 7] {
    let b = blocks_of(town);
    let f = |x: f64| x.floor();
    [
        if b >= 4.0 {
            clamp(1.0 + f(b / 8.0), 1.0, 5.0)
        } else if b >= 2.0 {
            1.0
        } else {
            0.0
        },
        if b >= 9.0 { clamp(f(b / 8.0), 1.0, 6.0) } else { 0.0 },
        if b >= 4.0 { clamp(1.0 + f(b / 10.0), 1.0, 6.0) } else { 0.0 },
        if town.port { clamp(2.0 + f(b / 10.0), 2.0, 6.0) } else { 0.0 },
        if b >= 2.0 { 1.0 + if b >= 16.0 { 1.0 } else { 0.0 } } else { 0.0 },
        if b >= 16.0 { 1.0 + if b >= 36.0 { 1.0 } else { 0.0 } } else { 0.0 },
        clamp(1.0 + f(b / 6.0), 1.0, 6.0),
    ]
}

/// `roadCounts(town)`, in ROAD_JOBS' order.
pub fn road_counts(town: &LwTown) -> [f64; 6] {
    let b = blocks_of(town);
    let rural = is_rural(town);
    let city = town.kind == Some(CITY);
    let court = city && b >= CITY_COURT_BLOCKS;
    [
        if town.kind == Some(FARM) {
            1.0
        } else if rural {
            clamp(1.0 + (b / 4.0).floor(), 1.0, 3.0)
        } else {
            0.0
        },
        if rural { 1.0 } else { 0.0 },
        if court { clamp(2.0 + (b / 32.0).floor(), 2.0, 4.0) } else { 0.0 },
        if court { 1.0 } else { 0.0 },
        if court { 2.0 } else { 0.0 },
        if city && b >= 9.0 { 1.0 } else { 0.0 },
    ]
}

/// `moreCounts(town)`, in MORE_JOBS' order.
pub fn more_counts(town: &LwTown) -> [f64; 3] {
    let b = blocks_of(town);
    [
        if b >= 2.0 { max(1.0, min(4.0, (b / 6.0).floor())) } else { 0.0 },
        if b >= 4.0 { 1.0 } else { 0.0 },
        if b >= 9.0 { 1.0 } else { 0.0 },
    ]
}

/// `wideCounts(town)`, in WIDE_JOBS' order.
pub fn wide_counts(town: &LwTown) -> [f64; 5] {
    let b = blocks_of(town);
    let rural = is_rural(town);
    [
        if b >= 2.0 { clamp(1.0 + (b / 5.0).floor(), 1.0, 10.0) } else { 0.0 },
        if b >= 2.0 { clamp(1.0 + (b / 8.0).floor(), 1.0, 6.0) } else { 0.0 },
        if b >= 4.0 { 1.0 + (b / 24.0).floor() } else { 0.0 },
        if b >= 9.0 { 1.0 + (b / 30.0).floor() } else { 0.0 },
        if rural {
            if b >= 4.0 {
                2.0
            } else {
                1.0
            }
        } else {
            0.0
        },
    ]
}

/// `watchShiftSize(town)`: the watch a shift.
pub fn watch_shift_size(town: &LwTown) -> f64 {
    let b = blocks_of(town);
    if b >= 2.0 {
        max(1.0, min(6.0, 1.0 + (b / 9.0).floor()))
    } else {
        0.0
    }
}

/// `watchExtraOf(town)`: a city's extra patrols a shift.
pub fn watch_extra_of(town: &LwTown) -> f64 {
    let b = blocks_of(town);
    if b >= 25.0 {
        2.0 * min(3.0, (b / 20.0).floor())
    } else {
        0.0
    }
}

/// `townWatchCount(town)`.
pub fn town_watch_count(town: &LwTown) -> f64 {
    WATCH_COMPANIES * (watch_shift_size(town) + watch_extra_of(town))
}

/// A town's travellers and the first slot of its fourth (wide) rank.
#[derive(Clone, Debug, PartialEq)]
pub struct Roster {
    pub list: Vec<Resident>,
    pub wide_from: f64,
}

/// `travellerRoster(town)`: the travellers, minted from the town's row alone.
pub fn traveller_roster(world: &dyn CensusWorld, town: &LwTown) -> Roster {
    let mut list = Vec::new();
    let mut slot = 0.0;
    let mut deal = |list: &mut Vec<Resident>, jobs: &[&str], counts: &[f64]| {
        for (job, n) in jobs.iter().zip(counts) {
            let mut i = 0.0;
            while i < *n {
                list.push(mint_resident(world, town, 't', slot, job, MintAt::default()));
                slot += 1.0;
                i += 1.0;
            }
        }
    };
    deal(&mut list, &TRAVELLER_JOBS, &traveller_counts(town));
    deal(&mut list, &ROAD_JOBS, &road_counts(town));
    deal(&mut list, &MORE_JOBS, &more_counts(town));
    let wide_from = list.len() as f64;
    deal(&mut list, &WIDE_JOBS, &wide_counts(town));
    Roster { list, wide_from }
}

/// `isWidePlace(res, roster)`.
pub fn is_wide_place(slot: f64, roster: Option<&Roster>) -> bool {
    slot >= roster.map_or(f64::INFINITY, |r| r.wide_from)
}

/// `watchRoster(town)`: the town's watch.
pub fn watch_roster(world: &dyn CensusWorld, town: &LwTown) -> Vec<Resident> {
    let n = town_watch_count(town);
    let mut out = Vec::new();
    let mut i = 0.0;
    while i < n {
        out.push(mint_resident(world, town, 'w', i, "guard", MintAt::default()));
        i += 1.0;
    }
    out
}

struct Placed {
    job: &'static str,
    home: Option<f64>,
    work: Option<f64>,
    faction: f64,
}

/// `householdCensus(town, buildings, { quarter })`: the households, minted from the town's buildings.
pub fn household_census(
    world: &dyn CensusWorld,
    town: &LwTown,
    buildings: &[LwBuilding],
    quarter: f64,
) -> Vec<Resident> {
    let map = f64::from(u32_of(town.map_id));
    let mut rng = SeededRng::new(if quarter != 0.0 {
        lw_seed(&[map, f64::from(0x686f), quarter])
    } else {
        lw_seed(&[map, f64::from(0x686f)])
    });
    let mut list: Vec<&LwBuilding> = buildings.iter().filter(|b| b.key.is_finite()).collect();
    dfo_js::sort_by(&mut list, |a, b| (crate::town_js::order(a.key - b.key)) as i8 as f64);
    let houses: Vec<&LwBuilding> = list.iter().copied().filter(|b| is_home(b.kind)).collect();
    struct Trade {
        job: &'static str,
        work: f64,
        faction: f64,
        lives_at: Option<f64>,
    }
    let mut trades = Vec::new();
    for b in &list {
        let q = b.quality.unwrap_or(0.0);
        let faction = b.faction_id.unwrap_or(0.0);
        let mut add = |job, lives_at| trades.push(Trade { job, work: b.key, faction, lives_at });
        if let Some(job) = shop_job(b.kind) {
            add(job, None);
            if q >= 12.0 && rng.next_f64() < 0.5 {
                add("helper", None);
            }
        } else if b.kind == bt::TAVERN {
            add("innkeeper", Some(b.key));
            for _ in 0..if q >= 12.0 { 2 } else { 1 } {
                add("server", Some(b.key));
            }
        } else if b.kind == bt::TEMPLE {
            add("priest", Some(b.key));
            add("priest", Some(b.key));
        } else if b.kind == bt::GUILD_HALL {
            add("guildsman", None);
            add("guildsman", None);
        } else if b.kind == bt::PALACE {
            add("courtier", Some(b.key));
            add("courtier", Some(b.key));
        }
    }
    let mut people = Vec::new();
    for h in &houses {
        let r = rng.next_f64();
        let n = if r < 0.25 {
            1
        } else if r < 0.75 {
            2
        } else {
            3
        };
        for _ in 0..n {
            people.push(h.key);
        }
    }
    let mut order: Vec<usize> = (0..people.len()).collect();
    for i in (1..order.len()).rev() {
        let j = (rng.next_f64() * (i as f64 + 1.0)).floor() as usize;
        order.swap(i, j.min(i));
    }
    let blocks = blocks_of(town);
    let common_job = |r: &mut SeededRng| -> &'static str {
        let w = [
            ("labourer", if blocks >= 9.0 { 5.0 } else { 2.0 }),
            ("farmer", if blocks >= 16.0 { 0.5 } else { 5.0 }),
            ("fisher", if town.port { 3.0 } else { 0.0 }),
            ("crafter", 3.0),
            ("homemaker", 4.0),
            ("beggar", if blocks >= 16.0 { 0.6 } else { 0.0 }),
        ];
        pick_weighted(r, &w).copied().unwrap_or("labourer")
    };
    let mut placed = Vec::new();
    let mut k = 0;
    for t in &trades {
        if t.lives_at.is_some() {
            placed.push(Placed { job: t.job, home: t.lives_at, work: Some(t.work), faction: t.faction });
        } else if k < order.len() {
            placed.push(Placed { job: t.job, home: Some(people[order[k]]), work: Some(t.work), faction: t.faction });
            k += 1;
        } else {
            placed.push(Placed { job: t.job, home: Some(t.work), work: Some(t.work), faction: t.faction });
        }
    }
    let mut common = Vec::new();
    while k < order.len() {
        common.push(Placed { job: common_job(&mut rng), home: Some(people[order[k]]), work: None, faction: 0.0 });
        k += 1;
    }
    let cap = census_max_of(town);
    let room = max(0.0, cap - placed.len() as f64) as usize;
    let mut keep = placed;
    keep.extend(common.into_iter().take(room));
    let crowd = house_crowd_of(town);
    if crowd > 0.0 && (keep.len() as f64) < cap {
        let mut crng = SeededRng::new(if quarter != 0.0 {
            lw_seed(&[map, CROWD_SALT, quarter])
        } else {
            lw_seed(&[map, CROWD_SALT])
        });
        for h in &houses {
            let n = crowd.floor() + if crng.next_f64() < crowd % 1.0 { 1.0 } else { 0.0 };
            let mut i = 0.0;
            while i < n && (keep.len() as f64) < cap {
                keep.push(Placed { job: common_job(&mut crng), home: Some(h.key), work: None, faction: 0.0 });
                i += 1.0;
            }
        }
    }
    let roll = if quarter != 0.0 { 'q' } else { 'h' };
    keep.iter()
        .enumerate()
        .map(|(slot, p)| {
            let at = MintAt { home: p.home, work: p.work, faction: Some(p.faction), gen: None };
            mint_resident(world, town, roll, quarter * QUARTER_SLOTS + slot as f64, p.job, at)
        })
        .collect()
}

/// `quarterCensus(town, buildings, opens)`: a town of quarters' people, `opens` each quarter's building keys, the
/// town's own first.
pub fn quarter_census(
    world: &dyn CensusWorld,
    town: &LwTown,
    buildings: &[LwBuilding],
    opens: &[Vec<f64>],
) -> Vec<Resident> {
    let elsewhere = |b: &LwBuilding| opens.iter().enumerate().any(|(q, keys)| q > 0 && keys.contains(&b.key));
    let own: Vec<LwBuilding> = buildings.iter().filter(|b| !elsewhere(b)).cloned().collect();
    let mut out = town_census(world, town, &own, opens.first().map(|v| v.as_slice()));
    for (q, keys) in opens.iter().enumerate().skip(1) {
        let mine: Vec<LwBuilding> = buildings.iter().filter(|b| keys.contains(&b.key)).cloned().collect();
        out.extend(household_census(world, town, &mine, q as f64));
    }
    out
}

/// `townCensus(town, buildings, opens)`: the households, the watch and the travellers, every one of the watch and every
/// traveller given a home among the buildings whose doors open onto the street (`opens`, all where none is given).
pub fn town_census(
    world: &dyn CensusWorld,
    town: &LwTown,
    buildings: &[LwBuilding],
    opens: Option<&[f64]>,
) -> Vec<Resident> {
    let households = household_census(world, town, buildings, 0.0);
    let open = |b: &LwBuilding| opens.is_none_or(|o| o.contains(&b.key));
    let mut houses: Vec<f64> = buildings.iter().filter(|b| is_home(b.kind) && open(b)).map(|b| b.key).collect();
    dfo_js::sort_by(&mut houses, |a, b| (crate::town_js::order(a - b)) as i8 as f64);
    let palace = buildings.iter().find(|b| b.kind == bt::PALACE && open(b)).map(|b| b.key);
    let mut tavern: Vec<f64> = buildings.iter().filter(|b| b.kind == bt::TAVERN && open(b)).map(|b| b.key).collect();
    dfo_js::sort_by(&mut tavern, |a, b| (crate::town_js::order(a - b)) as i8 as f64);
    let home_of = |r: &Resident| -> Option<f64> {
        let pick = lw_seed(&[f64::from(r.town), f64::from(r.roll as u32), r.slot, f64::from(0x686d)]) as usize;
        if r.guard && palace.is_some() {
            return palace;
        }
        if r.job == "adventurer" && !tavern.is_empty() && (houses.is_empty() || pick & 3 == 0) {
            return Some(tavern[pick % tavern.len()]);
        }
        if !houses.is_empty() {
            Some(houses[pick % houses.len()])
        } else if !tavern.is_empty() {
            Some(tavern[pick % tavern.len()])
        } else {
            None
        }
    };
    let mut out = households;
    for mut r in watch_roster(world, town).into_iter().chain(traveller_roster(world, town).list) {
        r.home = home_of(&r);
        out.push(r);
    }
    out
}
