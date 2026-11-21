//! The covens and what they stand at a star, ported from `src/systems/starfall/starCoven.js` (the members, each
//! wave's roster, the masters and their circles) and `src/systems/starfall/starfallCovens.js` (the Bay's thirteen
//! covens, each province's own, and the night's coven by its shuffle bag). Careers are `src/characters/mobile/mobileTypes.js` numbers.

use serde::Serialize;

use super::law::{gate_hash, star_index_of, star_roll, STAR_SALT, STAR_WAVES};
use crate::js::to_int32;

/// The careers the coven stands (`MOBILE_TYPES`).
pub mod career {
    pub const SPRIGGAN: f64 = 2.0;
    pub const GIANT_BAT: f64 = 3.0;
    pub const SPIDER: f64 = 6.0;
    pub const SKELETAL_WARRIOR: f64 = 15.0;
    pub const ZOMBIE: f64 = 17.0;
    pub const WRAITH: f64 = 23.0;
    pub const FROST_DAEDRA: f64 = 25.0;
    pub const FIRE_DAEDRA: f64 = 26.0;
    pub const DAEDROTH: f64 = 27.0;
    pub const DAEDRA_SEDUCER: f64 = 29.0;
    pub const DAEDRA_LORD: f64 = 31.0;
    pub const ANCIENT_LICH: f64 = 33.0;
    pub const FIRE_ATRONACH: f64 = 35.0;
    pub const IRON_ATRONACH: f64 = 36.0;
    pub const FLESH_ATRONACH: f64 = 37.0;
    pub const ICE_ATRONACH: f64 = 38.0;
    pub const MAGE: f64 = 128.0;
    pub const BATTLEMAGE: f64 = 130.0;
    pub const SORCERER: f64 = 131.0;
    pub const NIGHTBLADE: f64 = 133.0;
    pub const ASSASSIN: f64 = 139.0;
}
use career::*;

/// The coven's members: its witches.
pub const STAR_MEMBERS: [f64; 4] = [MAGE, SORCERER, BATTLEMAGE, NIGHTBLADE];
/// A roster's place for one of the coven's own members.
pub const MEMBER: f64 = -1.0;
/// Each wave's roster, by band (1..3) and wave (1..4).
pub const STAR_ROSTERS: [[&[f64]; 4]; 3] = [
    [&[MEMBER], &[SPIDER, SPRIGGAN, GIANT_BAT], &[SPIDER, SPRIGGAN, MEMBER], &[NIGHTBLADE, SPIDER]],
    [
        &[MEMBER],
        &[SPIDER, SKELETAL_WARRIOR, ZOMBIE, SPRIGGAN],
        &[FIRE_ATRONACH, ICE_ATRONACH, SKELETAL_WARRIOR, MEMBER],
        &[NIGHTBLADE, ASSASSIN, SPIDER],
    ],
    [
        &[MEMBER],
        &[SKELETAL_WARRIOR, WRAITH, IRON_ATRONACH, FLESH_ATRONACH],
        &[FIRE_ATRONACH, ICE_ATRONACH, DAEDROTH, MEMBER],
        &[DAEDRA_SEDUCER, ASSASSIN, FIRE_DAEDRA, FROST_DAEDRA],
    ],
];

/// Does the coven's foe of this career stand as a woman (a member, a Seducer)?
pub fn coven_female(c: f64) -> bool {
    STAR_MEMBERS.contains(&c) || c == DAEDRA_SEDUCER
}
fn band_ok(b: f64) -> usize {
    f64::from(to_int32(b)).clamp(1.0, 3.0) as usize
}
fn pick(roster: &[f64], r: u32) -> f64 {
    let c = roster[r as usize % roster.len()];
    if c == MEMBER {
        STAR_MEMBERS[(r >> 8) as usize % STAR_MEMBERS.len()]
    } else {
        c
    }
}
/// The wave's foes: `size` careers for wave `w` of star `(n, k)` in `band`, each the star's own roll.
pub fn star_wave_foes(n: f64, k: f64, w: f64, size: f64, band: f64) -> Vec<f64> {
    let wi = f64::from(to_int32(w)).clamp(1.0, STAR_WAVES) as usize - 1;
    let roster = STAR_ROSTERS[band_ok(band) - 1][wi];
    let len = f64::from(to_int32(size)).max(0.0) as usize;
    (0..len).map(|i| pick(roster, star_roll(n, k, 300.0 + w * 32.0 + i as f64))).collect()
}
/// The master's circle at its call `call`: `size` careers off the fourth wave's roster.
pub fn star_circle_foes(n: f64, k: f64, call: f64, size: f64, band: f64) -> Vec<f64> {
    let roster = STAR_ROSTERS[band_ok(band) - 1][STAR_WAVES as usize - 1];
    let len = f64::from(to_int32(size)).max(0.0) as usize;
    (0..len).map(|i| pick(roster, star_roll(n, k, 500.0 + call * 16.0 + i as f64))).collect()
}

/// A master: its id, career, whether it stands as a woman, its name, its coming's call and its circle's call.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Master {
    pub id: &'static str,
    pub career: f64,
    pub female: bool,
    pub name: String,
    pub call: String,
    pub circle: String,
}
/// `STAR_MASTERS[id]`.
pub fn star_master(id: &str) -> Option<Master> {
    let m = |id, career, female, name: &str, call: &str, circle: &str| Master {
        id,
        career,
        female,
        name: name.into(),
        call: call.into(),
        circle: circle.into(),
    };
    Some(match id {
        "mother" => m(
            "mother",
            SORCERER,
            true,
            "The Coven Mother",
            "The Coven Mother comes for the star!",
            "The Coven Mother calls her circle. Break it!",
        ),
        "flesh" => m(
            "flesh",
            FLESH_ATRONACH,
            false,
            "Flesh Atronach",
            "A Flesh Atronach rises from the crater!",
            "The Flesh Atronach calls its circle. Break it!",
        ),
        "lord" => m(
            "lord",
            DAEDRA_LORD,
            false,
            "Daedra Lord",
            "A Daedra Lord answers the coven!",
            "The Daedra Lord calls its circle. Break it!",
        ),
        "seducer" => m(
            "seducer",
            DAEDRA_SEDUCER,
            true,
            "Daedra Seducer",
            "Mephala sends a Daedra Seducer!",
            "The Daedra Seducer calls her circle. Break it!",
        ),
        "lich" => m(
            "lich",
            ANCIENT_LICH,
            false,
            "Ancient Lich",
            "The chant wakes an Ancient Lich!",
            "The Ancient Lich calls its circle. Break it!",
        ),
        _ => return None,
    })
}
/// Which master comes, by band (1..3) and the star's place in its night.
pub const STAR_MASTER_TABLE: [[&str; 3]; 3] =
    [["mother", "mother", "mother"], ["mother", "flesh", "mother"], ["lord", "seducer", "lich"]];
/// The master of star `k` in `band`: the Coven Mother a province coven's own leader.
pub fn star_master_of(band: f64, k: f64, coven: Option<&Coven>) -> Master {
    let i = star_index_of(f64::from(to_int32(k)).max(0.0)).clamp(0.0, 2.0) as usize;
    let m = star_master(STAR_MASTER_TABLE[band_ok(band) - 1][i]).unwrap_or_else(unreachable_master);
    match coven.and_then(|c| c.leader) {
        Some(leader) if m.id == "mother" => Master {
            id: "leader",
            name: leader.into(),
            call: format!("{leader} comes for the star!"),
            circle: format!("{leader} calls her circle. Break it!"),
            ..m
        },
        _ => m,
    }
}
fn unreachable_master() -> Master {
    Master { id: "", career: 0.0, female: false, name: String::new(), call: String::new(), circle: String::new() }
}

/// A coven: its id, its MAPS.BSA region, location and quest-table place, its FACTION.TXT record and witches' name,
/// what one of them is called; a province's own carries its theatre, its words and its leader.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Coven {
    pub id: &'static str,
    pub region: f64,
    pub location: Option<&'static str>,
    pub place: Option<&'static str>,
    #[serde(rename = "factionId")]
    pub faction_id: Option<f64>,
    pub witches: &'static str,
    #[serde(skip)]
    pub member: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theatre: Option<f64>,
    #[serde(skip)]
    pub name: Option<&'static str>,
    #[serde(skip)]
    pub leader: Option<&'static str>,
}
const fn bay(
    id: &'static str,
    region: f64,
    location: &'static str,
    place: Option<&'static str>,
    faction: f64,
    witches: &'static str,
    member: &'static str,
) -> Coven {
    Coven {
        id,
        region,
        location: Some(location),
        place,
        faction_id: Some(faction),
        witches,
        member,
        theatre: None,
        name: None,
        leader: None,
    }
}
const fn province(
    id: &'static str,
    theatre: f64,
    witches: &'static str,
    name: &'static str,
    member: &'static str,
    leader: &'static str,
) -> Coven {
    // A province's region is its theatre's (src/formats/mapsTables.js regionOfTheatre: 61 + theatre).
    Coven {
        id,
        region: 61.0 + theatre,
        location: None,
        place: None,
        faction_id: None,
        witches,
        member,
        theatre: Some(theatre),
        name: Some(name),
        leader: Some(leader),
    }
}
/// The Bay's thirteen, in MAPS.BSA's region order.
pub const STAR_COVENS: [Coven; 13] = [
    bay(
        "marsh",
        0.0,
        "Coven_in_the_Marsh",
        Some("Coven_in_the_Marsh"),
        426.0,
        "The_Witches_of_the_Marsh",
        "Witch of the Marsh",
    ),
    bay(
        "devilrock",
        1.0,
        "Devilrock_Coven",
        Some("DevilRockCoven"),
        421.0,
        "The_Witches_of_Devilrock",
        "Witch of Devilrock",
    ),
    bay(
        "peaks",
        1.0,
        "Coven_of_the_Peaks",
        Some("Coven_of_the_Peaks"),
        427.0,
        "The_Mountain_Witches",
        "Mountain Witch",
    ),
    bay("kykos", 11.0, "Kykos_Coven", Some("KykosCoven"), 430.0, "The_Sisters_of_Kykos", "Sister of Kykos"),
    bay("wroth", 16.0, "Wroth_Coven", Some("WrothCoven"), 424.0, "The_Daughters_of_Wroth", "Daughter of Wroth"),
    bay(
        "bluff",
        17.0,
        "Coven_on_the_Bluff",
        Some("BluffCoven"),
        423.0,
        "The_Sisters_of_the_Bluff",
        "Sister of the Bluff",
    ),
    bay(
        "tamarilyn",
        33.0,
        "Tamarilyn_Coven",
        Some("TamarilynCoven"),
        422.0,
        "The_Tamarilyn_Witches",
        "Tamarilyn Witch",
    ),
    bay("alcaire", 34.0, "Alcaire_Coven", Some("AlcaireCoven"), 432.0, "The_Witches_of_Alcaire", "Witch of Alcaire"),
    bay(
        "skeffington",
        38.0,
        "Skeffington_Coven",
        Some("SkeffingtonCoven"),
        425.0,
        "The_Skeffington_Witches",
        "Skeffington Witch",
    ),
    bay("beldama", 41.0, "Beldama_Coven", Some("BeldamaCoven"), 429.0, "The_Beldama", "Beldam"),
    bay("daggerfall", 42.0, "Daggerfall_Coven", None, 428.0, "The_Daggerfall_Witches", "Daggerfall Witch"),
    bay("tide", 46.0, "Coven_of_the_Tide", Some("MyrkwasaCoven"), 431.0, "The_Tide_Witches", "Tide Witch"),
    bay("dust", 55.0, "Coven_of_Dust", Some("Coven_of_Dust"), 420.0, "The_Dust_Witches", "Dust Witch"),
];
/// The provinces' covens, theatre 1..8.
pub const STAR_PROVINCE_COVENS: [Coven; 8] = [
    province(
        "moor",
        1.0,
        "The_Sisters_of_the_Moor",
        "The Sisters of the Moor",
        "Sister of the Moor",
        "Mother Gwenllian",
    ),
    province("sand", 2.0, "The_Sand_Witches", "The Sand Witches", "Sand Witch", "Mother Adara"),
    province("rime", 3.0, "The_Witches_of_the_Rime", "The Witches of the Rime", "Witch of the Rime", "Mother Hjordis"),
    province("ash", 4.0, "The_Ash_Witches", "The Ash Witches", "Ash Witch", "Wise Woman Ulyne"),
    province("dusk", 5.0, "The_Sisters_of_Dusk", "The Sisters of Dusk", "Sister of Dusk", "Mother Calanwe"),
    province("briar", 6.0, "The_Briar_Witches", "The Briar Witches", "Briar Witch", "Mother Thaewen"),
    province(
        "mafala",
        7.0,
        "The_Daughters_of_Mafala",
        "The Daughters of Mafala",
        "Daughter of Mafala",
        "Clan Mother Ri'shazra",
    ),
    province("fen", 8.0, "The_Fen_Witches", "The Fen Witches", "Fen Witch", "Mother Neeta-Hei"),
];
/// The one left out: Hircine's own.
pub const STAR_COVENS_APART: [Coven; 1] =
    [bay("glenmoril", 60.0, "Glenmoril_Coven", Some("GlenmorilCoven"), 419.0, "The_Glenmoril_Witches", "")];

/// The covens whose rite a theatre's night is.
pub fn covens_of_lane(lane: f64) -> Vec<&'static Coven> {
    if lane == 0.0 {
        STAR_COVENS.iter().collect()
    } else {
        STAR_PROVINCE_COVENS.iter().filter(|c| c.theatre == Some(lane)).collect()
    }
}
/// The coven's MAPS.BSA location name, spaces for underscores ('' for a province coven, which has none).
pub fn coven_location(c: &Coven) -> String {
    c.location.unwrap_or("").replace('_', " ")
}
/// The witches' FACTION.TXT name, spaces for underscores.
pub fn coven_faction_name(c: &Coven) -> String {
    c.witches.replace('_', " ")
}
/// The witches' name as the player reads it: a province coven's own words, a Bay coven's faction's.
pub fn coven_witches(c: &Coven) -> String {
    c.name.map_or_else(|| coven_faction_name(c), str::to_string)
}

fn bag_round(round: f64, n: usize) -> Vec<usize> {
    let mut a: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = gate_hash(&[STAR_SALT, round, 11.0, i as f64]) as usize % (i + 1);
        a.swap(i, j);
    }
    a
}
/// The night's coven on `lane`: a shuffle bag over its covens, none on a lane with no coven.
pub fn star_coven_of(n: f64, lane: f64) -> Option<&'static Coven> {
    let covens = covens_of_lane(lane);
    let len = covens.len();
    if len <= 1 {
        return covens.first().copied();
    }
    let round = (n / len as f64).floor();
    let at = n - round * len as f64;
    let mut bag = bag_round(round, len);
    if bag[0] == bag_round(round - 1.0, len)[len - 1] {
        bag.swap(0, 1);
    }
    if !(at >= 0.0 && at < len as f64) {
        return None;
    }
    covens.get(bag[at as usize]).copied()
}
