//! `src/world/tamrielCountry.js`: the countryside past the Bay. Each climate stands what the Bay stands on its land of
//! that climate (the Bay's count over its land, [`country_counts`], [`bay_land`], [`country_rates`]); a pixel's own hash
//! rolls it kind by kind ([`country_roll`], [`country_pick`]), on dry ground only ([`country_stands_at`]). Also the
//! ids' law (the ordinal on its grid, the map id, the location index, the way back from an id) and every kind's name
//! ([`country_name`]).
//!
//! What the JS reads off the world comes in as closures: the climate, the height byte, the plateau's dry test
//! (`createCountryGround` over spawnedDungeons.js `plateauDry`, the terrain's) and the Ghostfence (ghostfence.js
//! `insideGhostfence`, dfo-rulesj `GhostfenceFrame::inside`). A template list is its length here: the pick answers the
//! kind and the index into its list. The lists themselves (`countryTemplates`) are dfo-scene `places::Templates`'.
//! dfo-scene `places` keeps private copies of `country_ordinal` and `country_place_id`.

use std::collections::BTreeMap;

use dfo_items::dfrandom::DfRandom;
use dfo_js::{hash32, to_uint32};
use dfo_rulesg::tamriel_people::BANK_NORD;
use dfo_tail::revenant::data::NAME_BANKS;
use dfo_tail::revenant::record::first_name;
use dfo_terrain::tamriel_land::{BAY_H, BAY_W};

/// The pixel hash's salt.
pub const COUNTRY_SALT: u32 = 0xc0c7;
/// LOCATION_TYPES (src/formats/mapsFile.js) the countryside reads.
pub const TOWN_HAMLET: u32 = 1;
pub const TOWN_VILLAGE: u32 = 2;
pub const HOME_FARMS: u32 = 3;
pub const RELIGION_TEMPLE: u32 = 5;
pub const TAVERN: u32 = 6;
pub const HOME_WEALTHY: u32 = 8;
pub const RELIGION_CULT: u32 = 9;
pub const HOME_POOR: u32 = 11;
/// The kinds the countryside stands, in the roll's order.
pub const COUNTRY_TYPES: [u32; 8] =
    [TOWN_HAMLET, TOWN_VILLAGE, HOME_FARMS, RELIGION_TEMPLE, TAVERN, HOME_WEALTHY, RELIGION_CULT, HOME_POOR];
/// The id's first lane, and how many.
pub const COUNTRY_LANE: u32 = 0x300;
pub const COUNTRY_LANES: u32 = 64;
/// The location indices count down from here.
pub const COUNTRY_INDEX_BASE: i64 = 2_000_000;
/// The ordinal's grid: a Bay pixel (x, y) is (x + x0, y + y0) on it, 2^W_BITS wide and H high.
pub const GRID_X0: i64 = 1024;
pub const GRID_Y0: i64 = 1024;
pub const GRID_W_BITS: u32 = 13;
pub const GRID_H: i64 = 4096;
/// The lairs' lane, after the country places'.
pub const LAIR_LANE: u32 = COUNTRY_LANE + COUNTRY_LANES;
/// src/world/capitalLane.js CAPITAL_LANE: the capitals' lane, after the lairs'.
pub const CAPITAL_LANE: u32 = 0x341;
/// src/world/roadsProducer.js WATER_BYTE: the beach line a place stands over.
pub const WATER_BYTE: f64 = 5.0;

/// countryOrdinal: a pixel's ordinal on the grid, or -1 off it (or not whole).
pub fn country_ordinal(px: f64, py: f64) -> i64 {
    let (x, y) = (px + GRID_X0 as f64, py + GRID_Y0 as f64);
    if x.fract() != 0.0 || y.fract() != 0.0 || !x.is_finite() || !y.is_finite() {
        return -1;
    }
    let (x, y) = (x as i64, y as i64);
    if x < 0 || y < 0 || x >= 1 << GRID_W_BITS || y >= GRID_H {
        return -1;
    }
    (y << GRID_W_BITS) | x
}

/// countryPlaceId: an ordinal's map id.
pub fn country_place_id(n: i64) -> u32 {
    let n = n as u32;
    ((COUNTRY_LANE + (n >> 19)) << 20) | 0x80000 | (n & 0x7ffff)
}

/// countryPixelOfId: a country place's map id read back to its pixel; None for any other id.
pub fn country_pixel_of_id(id: f64) -> Option<(i64, i64)> {
    let v = to_uint32(id);
    let lane = (v >> 20) & 0xfff;
    if !(COUNTRY_LANE..COUNTRY_LANE + COUNTRY_LANES).contains(&lane) || v & 0x80000 == 0 {
        return None;
    }
    let n = (((lane - COUNTRY_LANE) << 19) | (v & 0x7ffff)) as i64;
    Some(((n & ((1 << GRID_W_BITS) - 1)) - GRID_X0, (n >> GRID_W_BITS) - GRID_Y0))
}

/// isCountryPlaceId: a map id of a place the port made past the Bay (a country place's, a lair's or a capital's).
pub fn is_country_place_id(id: f64) -> bool {
    let v = to_uint32(id);
    let lane = (v >> 20) & 0xfff;
    (COUNTRY_LANE..=CAPITAL_LANE).contains(&lane) && v & 0x80000 != 0
}

/// countryLocationIndex: an ordinal's location index, its own negative.
pub fn country_location_index(n: i64) -> i64 {
    -(COUNTRY_INDEX_BASE + n)
}

/// countryNameSeed: a pixel's name seed.
pub fn country_name_seed(px: f64, py: f64) -> u32 {
    hash32(&[f64::from(COUNTRY_SALT), px, py, 3.0])
}

/// countryRoll: a pixel's roll, [0, 1).
pub fn country_roll(px: f64, py: f64) -> f64 {
    f64::from(hash32(&[f64::from(COUNTRY_SALT), px, py, 1.0])) / 4_294_967_296.0
}

/// Of each climate, how many of each kind.
pub type Counts = BTreeMap<i64, BTreeMap<u32, u32>>;
/// Of each climate, its kinds' ceilings in the roll's order.
pub type Rates = BTreeMap<i64, Vec<(u32, f64)>>;

/// countryCounts: of each climate, how many templates of each kind stand on a pixel of it. `templates` is each
/// template's kind and its pixel (its longitude and latitude read to a map pixel).
pub fn country_counts(templates: &[(u32, i64, i64)], climate_at: impl Fn(i64, i64) -> i64) -> Counts {
    let mut out = Counts::new();
    for &(kind, x, y) in templates {
        *out.entry(climate_at(x, y)).or_default().entry(kind).or_default() += 1;
    }
    out
}

/// bayLand: of each climate, how many of the Bay's pixels are land of it.
pub fn bay_land(climate_at: impl Fn(i64, i64) -> i64, is_water: impl Fn(i64, i64, i64) -> bool) -> BTreeMap<i64, u32> {
    let mut out = BTreeMap::new();
    for y in 0..BAY_H as i64 {
        for x in 0..BAY_W as i64 {
            let c = climate_at(x, y);
            if !is_water(x, y, c) {
                *out.entry(c).or_default() += 1;
            }
        }
    }
    out
}

/// countryRates: of each climate with land on the Bay, its kinds' roll ceilings in `types` order (the counted kinds
/// only); a climate none of whose kinds count stands none.
pub fn country_rates(counts: &Counts, land: &BTreeMap<i64, u32>, types: &[u32]) -> Rates {
    let mut out = Rates::new();
    for (&c, row) in counts {
        let n = land.get(&c).copied().unwrap_or(0);
        if n == 0 {
            continue;
        }
        let mut ceiling = 0.0;
        let mut steps = Vec::new();
        for &kind in types {
            let k = row.get(&kind).copied().unwrap_or(0);
            if k == 0 {
                continue;
            }
            ceiling += f64::from(k) / f64::from(n);
            steps.push((kind, ceiling));
        }
        if !steps.is_empty() {
            out.insert(c, steps);
        }
    }
    out
}

/// countryPick: the kind a pixel's roll lands in and its template's index in that kind's list (`lens`: each kind's
/// list length) - None past the climate's chance, for a climate with none, a kind with no template, or a pixel within
/// the Ghostfence.
pub fn country_pick(
    rates: Option<&Rates>,
    lens: Option<&BTreeMap<u32, usize>>,
    climate: i64,
    px: i64,
    py: i64,
    inside_ghostfence: impl Fn(i64, i64) -> bool,
) -> Option<(u32, usize)> {
    let steps = rates?.get(&climate)?;
    if inside_ghostfence(px, py) {
        return None;
    }
    let r = country_roll(px as f64, py as f64);
    let &(kind, _) = steps.iter().find(|(_, ceiling)| r < *ceiling)?;
    let n = lens?.get(&kind).copied().unwrap_or(0);
    if n == 0 {
        return None;
    }
    Some((kind, hash32(&[f64::from(COUNTRY_SALT), px as f64, py as f64, 2.0]) as usize % n))
}

/// What the countryside's roll reads: the rates, the lists' lengths, and the world's reads.
pub struct CountryRoll<'a> {
    pub rates: &'a Rates,
    pub lens: &'a BTreeMap<u32, usize>,
    pub climate_at: &'a dyn Fn(i64, i64) -> i64,
    pub height_at: &'a dyn Fn(i64, i64) -> f64,
    /// createCountryGround: the plateau's noiseless floor above the beach band (spawnedDungeons.js plateauDry).
    pub ground: &'a dyn Fn(i64, i64) -> bool,
    pub inside_ghostfence: &'a dyn Fn(i64, i64) -> bool,
}

impl CountryRoll<'_> {
    fn pick(&self, px: i64, py: i64) -> Option<(u32, usize)> {
        country_pick(Some(self.rates), Some(self.lens), (self.climate_at)(px, py), px, py, self.inside_ghostfence)
    }

    /// countryStandsAt: the pick on dry ground (over the beach line and its plateau clear of the sea), or None.
    pub fn stands_at(&self, px: i64, py: i64) -> Option<(u32, usize)> {
        self.pick(px, py).filter(|_| (self.height_at)(px, py) > WATER_BYTE && (self.ground)(px, py))
    }

    /// countryMayStandAt: the pick over the beach line, without the plateau.
    pub fn may_stand_at(&self, px: i64, py: i64) -> bool {
        self.pick(px, py).is_some() && (self.height_at)(px, py) > WATER_BYTE
    }
}

/// A temple's epithet, noun and god (one of the Eight), and an inn's last word.
pub const TEMPLE_EPITHETS: [&str; 12] = [
    "Sacred",
    "Holy",
    "Blessed",
    "Eternal",
    "Perpetual",
    "Singing",
    "Weeping",
    "Wailing",
    "Burning",
    "Gentle",
    "Silent",
    "Shining",
];
pub const TEMPLE_NOUNS: [&str; 12] =
    ["Oracle", "Omen", "Relic", "Idol", "Prophet", "Soul", "Star", "Rebirth", "Ascension", "Flame", "Vigil", "Tree"];
pub const TEMPLE_GODS: [&str; 8] =
    ["Akatosh", "Arkay", "Dibella", "Julianos", "Kynareth", "Mara", "Stendarr", "Zenithar"];
pub const TAVERN_KINDS: [&str; 5] = ["Tavern", "Inn", "Pub", "Hostel", "Lodge"];
/// src/world/buildingNames.js tavernsA and tavernsB in DFU's own English (withBaseText).
pub const TAVERNS_A: [&str; 36] = [
    "The Queen's",
    "The King's",
    "The Dirty",
    "The Black",
    "The Mole and",
    "The Green",
    "The Red",
    "The Gold",
    "The White",
    "The Silver",
    "The Crimson",
    "The Flying",
    "The Dancing",
    "The Laughing",
    "The Restless",
    "The Thirsty",
    "The Unfortunate",
    "The Lucky",
    "The Devil's",
    "The Rusty",
    "The Howling",
    "The Screaming",
    "The Bat and",
    "The Lion and",
    "The Lynx and",
    "The Dwarf and",
    "The Beaver and",
    "The Fox and",
    "The Mouse and",
    "The Pig and",
    "The Feather and",
    "The Toad and",
    "The Rat and",
    "The Savage",
    "The Knave and",
    "The Dead",
];
pub const TAVERNS_B: [&str; 36] = [
    "Chasm",
    "Mug",
    "Pit",
    "Cat",
    "Dog",
    "Goblin",
    "Griffin",
    "Dragon",
    "Ogre",
    "Giant",
    "Djinn",
    "Wolf",
    "Huntsman",
    "Dagger",
    "Skull",
    "Sword",
    "Guard",
    "Dungeon",
    "Helm",
    "Castle",
    "Jug",
    "Bird",
    "Gnome",
    "Hedgehog",
    "Muskrat",
    "Woodchuck",
    "Scorpion",
    "Badger",
    "Goat",
    "Porcupine",
    "Priest",
    "Fawn",
    "Stag",
    "Barbarian",
    "Rascal",
    "Fairy",
];

/// COUNTRY_NAME_FRAMES: a kind's frames (%s a stem, %f a first name, %t a town's stem, %v an inn's name, %e %n %g a
/// temple's epithet, noun and god); empty for a kind with none.
pub fn country_name_frames(kind: u32) -> &'static [&'static str] {
    match kind {
        TOWN_HAMLET | TOWN_VILLAGE => &["%t"],
        HOME_FARMS => &["The %s Farmstead", "Old %f's Farm", "%s Orchard", "%s Grange"],
        RELIGION_TEMPLE => &["%e %n of %g"],
        TAVERN => &["%v"],
        HOME_WEALTHY => &["%s Manor", "%s Hall", "%s Court"],
        RELIGION_CULT => &["Shrine of %f", "Altar of %f", "Reliquary of %f", "%f Lodge", "%f Haven", "Shelter of %f"],
        HOME_POOR => &[
            "The Old %s Place",
            "Old %f's Place",
            "Old %f's Hovel",
            "Old %f's Shack",
            "The Old %s Hovel",
            "The %s Cabin",
        ],
        _ => &[],
    }
}

fn draw<'a>(rng: &mut DfRandom, list: &[&'a str]) -> &'a str {
    list[rng.rand() as usize % list.len()]
}

fn female(rng: &mut DfRandom) -> bool {
    rng.rand() & 1 != 0
}

/// NameHelper's `surname(type)` on the game's banks: two parts, a Nord's first two and "sen"; a Redguard's none.
fn surname(rng: &mut DfRandom, bank: u8) -> String {
    let set = |i: usize| NAME_BANKS[bank as usize][i];
    match bank {
        0 | 3..=7 => draw(rng, set(4)).to_string() + draw(rng, set(5)),
        BANK_NORD => draw(rng, set(0)).to_string() + draw(rng, set(1)) + "sen",
        _ => String::new(),
    }
}

/// The bank's surname-like stem: a Nord's without the 'sen', a bank with no surnames a first name.
fn stem(rng: &mut DfRandom, bank: u8) -> String {
    let s = surname(rng, bank);
    if s.is_empty() {
        let f = female(rng);
        return first_name(rng, bank as usize, f);
    }
    if bank == BANK_NORD && s.ends_with("sen") && s.encode_utf16().count() > 3 {
        return s[..s.len() - 3].to_string();
    }
    s
}

/// countryName: a kind's frame round the province's stems, drawn on DFRandom off `seed` (the JS puts the global
/// stream back after; this stream is its own). Empty for a kind with no frame.
pub fn country_name(kind: u32, bank: u8, seed: u32) -> String {
    let frames = country_name_frames(kind);
    if frames.is_empty() {
        return String::new();
    }
    let mut rng = DfRandom::new(seed);
    let frame = draw(&mut rng, frames);
    let mut out = String::new();
    let mut chars = frame.chars().peekable();
    while let Some(c) = chars.next() {
        let code = chars.peek().copied().filter(|n| c == '%' && "sftvecng".contains(*n));
        let Some(code) = code else {
            out.push(c);
            continue;
        };
        chars.next();
        match code {
            's' | 't' => out += &stem(&mut rng, bank),
            'f' => {
                let f = female(&mut rng);
                out += &first_name(&mut rng, bank as usize, f);
            }
            'v' => {
                let (a, b) = (draw(&mut rng, &TAVERNS_A), draw(&mut rng, &TAVERNS_B));
                out += &format!("{a} {b} {}", draw(&mut rng, &TAVERN_KINDS));
            }
            'e' => out += draw(&mut rng, &TEMPLE_EPITHETS),
            'n' => out += draw(&mut rng, &TEMPLE_NOUNS),
            _ => out += draw(&mut rng, &TEMPLE_GODS),
        }
    }
    out
}
