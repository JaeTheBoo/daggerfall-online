//! The places past the Bay by world pixel, in `_locationToBuild`'s order (src/scenes/tamrielPlacesHost.js): a capital's
//! slice, an Arena place, the countryside's. Each is its template's grid (a capital's its plan's), cloned onto its
//! pixel,
//! outlined (`crate::outline`), in its pixel's climate and its province's town look.
//!
//! **Departure:** the world's roll (what stands where) needs the Tamriel trace, the Ghostfence and the continent's
//! plateau, which this client does not port: it is a bake, [`PlacesBake`], written by conformance/assets/places.mjs.
//! Not drawn: the port's own blocks (the open cell, walls, a capital's landmarks, gardens and lakes) and every cell of
//! the Imperial City, whose plan is not ported.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{world_climate_settings, ClimateSettings, Location};
use serde::Deserialize;

use crate::dungeon::{hash32, is_main_story_dungeon};
use crate::outline::{outline_names, radix36, TOWN_OUTLINE_BLOCK};
use crate::rmb::dry_puddles;

/// The bake's file: $DFO_PLACES, else $XDG_CACHE_HOME/dfo/places.json, else ~/.cache/dfo/places.json.
pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("DFO_PLACES") {
        return PathBuf::from(p);
    }
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from(".cache"));
    cache.join("dfo").join("places.json")
}

/// An Arena place as it stands (src/world/arenaPlaces.js standArenaPixels).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaPlace {
    pub bx: i32,
    pub by: i32,
    pub province: String,
    pub province_index: u32,
    pub id: u32,
    /// "city-state", "town" or "village".
    pub kind: String,
    pub name: String,
    pub port: bool,
    /// The pixel's world climate (CLIMATE.PAK's numbering) and its town look's climate type.
    pub climate: i32,
    pub look: i32,
}

/// A capital's centre pixel and each of its slices' pixels, climates and looks (-1: none, the pixel's own climate).
#[derive(Clone, Debug, Deserialize)]
pub struct CapitalPin {
    pub key: String,
    pub px: i32,
    pub py: i32,
    pub slices: Vec<[i32; 4]>,
}

#[derive(Debug, Deserialize)]
struct RawBake {
    version: u32,
    capitals: Vec<Option<CapitalPin>>,
    arena: Vec<ArenaPlace>,
    country: Vec<[i64; 6]>,
}

/// A countryside place: its location type, its template's map id, its climate and its look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountryPlace {
    pub kind: u32,
    pub template: u32,
    pub climate: i32,
    pub look: i32,
}

/// The world's roll past the Bay, as the JS stands it.
pub struct PlacesBake {
    pub capitals: Vec<Option<CapitalPin>>,
    pub arena: Vec<ArenaPlace>,
    arena_at: HashMap<(i32, i32), usize>,
    pub country: HashMap<(i32, i32), CountryPlace>,
}

const BAKE_VERSION: u32 = 1;

impl PlacesBake {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let raw: RawBake = serde_json::from_str(text).map_err(|e| format!("places bake: {e}"))?;
        if raw.version != BAKE_VERSION {
            return Err(format!("a places bake of version {}, {BAKE_VERSION} expected", raw.version));
        }
        let mut arena_at = HashMap::new();
        for (i, p) in raw.arena.iter().enumerate() {
            arena_at.entry((p.bx, p.by)).or_insert(i);
        }
        let country = raw
            .country
            .iter()
            .map(|r| {
                let place =
                    CountryPlace { kind: r[2] as u32, template: r[3] as u32, climate: r[4] as i32, look: r[5] as i32 };
                ((r[0] as i32, r[1] as i32), place)
            })
            .collect();
        Ok(Self { capitals: raw.capitals, arena: raw.arena, arena_at, country })
    }

    /// The same bake with its Arena places stood again (src/world/arenaPlaces.js arenaPixels on the live trace).
    pub fn with_arena(mut self, arena: Vec<ArenaPlace>) -> Self {
        self.arena_at.clear();
        for (i, p) in arena.iter().enumerate() {
            self.arena_at.entry((p.bx, p.by)).or_insert(i);
        }
        self.arena = arena;
        self
    }

    pub fn load_default() -> Result<Self, String> {
        let p = default_path();
        let text =
            std::fs::read_to_string(&p).map_err(|e| format!("{}: {e} (node conformance/run-all.mjs)", p.display()))?;
        Self::from_json(&text)
    }

    /// The capital slice on (px, py): the capital's ordinal, the slice's index in its span, and the slice's climate and
    /// look. The first capital in CAPITALS' order whose span holds it.
    pub fn capital_on(&self, px: i32, py: i32) -> Option<(usize, usize, i32, i32)> {
        for (k, pin) in self.capitals.iter().enumerate() {
            let Some(pin) = pin else { continue };
            let d = &CAPITALS[k].dims;
            let (sx, sy) = (px - pin.px + d.mx, py - pin.py + d.my);
            if sx < 0 || sy < 0 || sx >= d.w || sy >= d.h {
                continue;
            }
            let s = (sy * d.w + sx) as usize;
            let [_, _, climate, look] = pin.slices.iter().find(|q| q[0] == px && q[1] == py).copied()?;
            return Some((k, s, climate, look));
        }
        None
    }

    pub fn arena_on(&self, px: i32, py: i32) -> Option<&ArenaPlace> {
        self.arena_at.get(&(px, py)).map(|&i| &self.arena[i])
    }

    /// imperialOutskirts: a pixel of the Imperial City's outskirts (its own pixels aside) - a town there laid round.
    pub fn imperial_outskirts(&self, px: i32, py: i32) -> bool {
        let Some(Some(c)) = self.capitals.first() else { return false };
        let d = (px - c.px).abs().max((py - c.py).abs());
        d > (IMPERIAL_SPAN - 1) / 2 && ((px - c.px) as f64).hypot((py - c.py) as f64) <= IMPERIAL_OUTSKIRTS as f64
    }
}

/// src/world/imperialCity.js IMPERIAL_SPAN, IMPERIAL_OUTSKIRTS.
const IMPERIAL_SPAN: i32 = 25;
const IMPERIAL_OUTSKIRTS: i32 = 2 * IMPERIAL_SPAN;

/// MAPS.BSA location types the places clone (src/formats/mapsFile.js LOCATION_TYPES).
pub mod types {
    pub const TOWN_CITY: u32 = 0;
    pub const TOWN_HAMLET: u32 = 1;
    pub const TOWN_VILLAGE: u32 = 2;
    pub const HOME_FARMS: u32 = 3;
    pub const RELIGION_TEMPLE: u32 = 5;
    pub const TAVERN: u32 = 6;
    pub const HOME_WEALTHY: u32 = 8;
    pub const RELIGION_CULT: u32 = 9;
    pub const HOME_POOR: u32 = 11;
}

/// src/world/tamrielCountry.js COUNTRY_TYPES, COUNTRY_SALT, the ordinal's grid and lane.
pub const COUNTRY_TYPES: [u32; 8] = [
    types::TOWN_HAMLET,
    types::TOWN_VILLAGE,
    types::HOME_FARMS,
    types::RELIGION_TEMPLE,
    types::TAVERN,
    types::HOME_WEALTHY,
    types::RELIGION_CULT,
    types::HOME_POOR,
];
const COUNTRY_SALT: u32 = 0xc0c7;
const COUNTRY_LANE: u32 = 0x300;
/// src/world/arenaLocations.js ARENA_PLACE_SALT, ARENA_PLACE_BASE; src/world/tamrielPlaces.js PLACES_PER_PROVINCE.
const ARENA_PLACE_SALT: u32 = 0xa7;
const ARENA_PLACE_BASE: u32 = 500000;
const PLACES_PER_PROVINCE: u32 = 48;

/// countryOrdinal: a pixel's ordinal on the country grid (Bay pixel + (1024, 1024), 2^13 wide, 2^12 high), or None off
/// it.
pub fn country_ordinal(px: i32, py: i32) -> Option<u32> {
    let (x, y) = (px as i64 + 1024, py as i64 + 1024);
    ((0..1 << 13).contains(&x) && (0..4096).contains(&y)).then_some(((y << 13) | x) as u32)
}
pub fn country_place_id(n: u32) -> u32 {
    ((COUNTRY_LANE + (n >> 19)) << 20) | 0x80000 | (n & 0x7ffff)
}
pub fn arena_place_id(p: &ArenaPlace) -> u32 {
    (ARENA_PLACE_SALT << 20) | (ARENA_PLACE_BASE + p.province_index * PLACES_PER_PROVINCE + p.id)
}

/// The templates the places clone, off every MAPS.BSA row (countryTemplates, arenaTemplates, capitalBase's cities'
/// blocks): each kind's rows with an exterior and no dungeon, never a main-story place, in map-id order.
pub struct Templates {
    pub by_type: BTreeMap<u32, Vec<Location>>,
    /// cityBlockNames: every block a TownCity row lays, by its first four letters (no wall, no palace), sorted.
    pub city_blocks: BTreeMap<String, Vec<String>>,
}

impl Templates {
    pub fn new(rows: &[Location]) -> Self {
        let mut by_type: BTreeMap<u32, Vec<Location>> = BTreeMap::new();
        for l in rows {
            if l.has_dungeon || is_main_story_dungeon(l.map_table_data.map_id as u32) {
                continue;
            }
            by_type.entry(l.map_table_data.location_type).or_default().push(l.clone());
        }
        for list in by_type.values_mut() {
            list.sort_by_key(|l| l.map_table_data.map_id as u32);
        }
        let mut city: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
        for l in rows.iter().filter(|l| l.map_table_data.location_type == types::TOWN_CITY) {
            for n in &l.exterior.exterior_data.block_names {
                let kind: String = n.chars().take(4).collect();
                if kind != "WALL" && kind != "PALA" {
                    city.entry(kind).or_default().insert(n.clone());
                }
            }
        }
        let city_blocks = city.into_iter().map(|(k, s)| (k, s.into_iter().collect())).collect();
        Self { by_type, city_blocks }
    }

    fn list(&self, t: u32) -> &[Location] {
        self.by_type.get(&t).map_or(&[], |v| v.as_slice())
    }

    /// countryPick's template: the kind's list off the pixel's hash.
    pub fn country_template(&self, kind: u32, px: i32, py: i32) -> Option<&Location> {
        let list = self.list(kind);
        (!list.is_empty()).then(|| &list[(hash32(&[COUNTRY_SALT, px as u32, py as u32, 2]) as usize) % list.len()])
    }

    /// arenaTemplateOf: an Arena place's kind's list off its province and slot.
    pub fn arena_template(&self, p: &ArenaPlace) -> Option<&Location> {
        let t = match p.kind.as_str() {
            "city-state" => types::TOWN_CITY,
            "town" => types::TOWN_HAMLET,
            "village" => types::TOWN_VILLAGE,
            _ => return None,
        };
        let list = self.list(t);
        (!list.is_empty())
            .then(|| &list[(hash32(&[ARENA_PLACE_SALT, p.province_index, p.id, 3]) as usize) % list.len()])
    }
}

/// A place's exterior: its grid of block names (row-major, row 0 the south) and the climate it stands in.
#[derive(Clone, Debug, PartialEq)]
pub struct TownGrid {
    pub width: usize,
    pub height: usize,
    pub block_names: Vec<String>,
    pub climate: ClimateSettings,
}

/// What stands on a pixel past the Bay, in the world host's order.
#[derive(Clone, Debug, PartialEq)]
pub enum Stand {
    Capital { k: usize, s: usize },
    Arena { place: usize, template: u32 },
    Country { kind: u32, template: u32 },
}

/// The climate a place stands in: its pixel's, its town look's building set where it has one.
fn climate_of(climate: i32, look: i32) -> ClimateSettings {
    let mut c = world_climate_settings(climate);
    if look >= 0 {
        c.climate_type = look;
    }
    c
}

/// A template cloned and outlined onto a pixel, `map_id` its own (the outline's seed).
fn outlined(t: &Location, map_id: u32, blocks: &BlocksFile, round: bool, climate: ClimateSettings) -> TownGrid {
    let ed = &t.exterior.exterior_data;
    let (w, h) = (ed.width as usize, ed.height as usize);
    TownGrid {
        width: w,
        height: h,
        block_names: outline_names(&ed.block_names, w, h, map_id, &t.exterior.buildings, blocks, round),
        climate,
    }
}

/// THE PLACE ON A PIXEL PAST THE BAY (`_locationToBuild`'s order: a capital, an Arena place, the countryside) and its
/// grid; None where none of them stands (a lair or bare ground). Not on the Bay: the caller asks only past it.
pub fn place_at(bake: &PlacesBake, t: &Templates, blocks: &BlocksFile, px: i32, py: i32) -> Option<(Stand, TownGrid)> {
    place_at_with(bake, t, blocks, px, py, &|x, y| bake.country.get(&(x, y)).cloned())
}

/// [`place_at`] with the countryside's row read from `country` (a live roll) in place of the bake's.
pub fn place_at_with(
    bake: &PlacesBake,
    t: &Templates,
    blocks: &BlocksFile,
    px: i32,
    py: i32,
    country: &dyn Fn(i32, i32) -> Option<CountryPlace>,
) -> Option<(Stand, TownGrid)> {
    if let Some((k, s, climate, look)) = bake.capital_on(px, py) {
        if let Some(grid) = capital_grid(t, blocks, k, s, climate_of(climate, look)) {
            return Some((Stand::Capital { k, s }, grid));
        }
    }
    let round = bake.imperial_outskirts(px, py);
    if let Some(p) = bake.arena_on(px, py) {
        if let Some(tl) = t.arena_template(p) {
            let grid = outlined(tl, arena_place_id(p), blocks, round, climate_of(p.climate, p.look));
            let place = bake.arena_at[&(px, py)];
            return Some((Stand::Arena { place, template: tl.map_table_data.map_id as u32 }, grid));
        }
    }
    let c = country(px, py)?;
    let tl = t.country_template(c.kind, px, py)?;
    let grid = outlined(tl, country_place_id(country_ordinal(px, py)?), blocks, round, climate_of(c.climate, c.look));
    Some((Stand::Country { kind: c.kind, template: tl.map_table_data.map_id as u32 }, grid))
}

// ---------------------------------------------------------------- the capitals

/// capitalDims: a capital's span of slices and its own slice in it.
#[derive(Clone, Copy, Debug)]
pub struct Dims {
    pub w: i32,
    pub h: i32,
    pub mx: i32,
    pub my: i32,
}

/// A capital (src/world/tamrielCapitals.js CAPITALS): its tag, whether it stands on the shore, its span and its plan (rows north
/// to south, cells west to east; src/world/capitalPlans.js and src/world/capitalSolitude.js). The Imperial City's plan is its own law
/// (src/world/imperialCity.js cellOf), not ported: `plan` empty.
pub struct Capital {
    pub key: &'static str,
    pub tag: &'static str,
    pub shore: bool,
    pub dims: Dims,
    pub plan: &'static [&'static str],
}

const ONE: Dims = Dims { w: 1, h: 1, mx: 0, my: 0 };
const SEA_SOUTH: Dims = Dims { w: 1, h: 2, mx: 0, my: 0 };
const SEA_ROWS: [&str; 8] = [
    "L L L S0 L L L L",
    "L L L L L L L L",
    "L L L L L L L L",
    "L L L L L L L L",
    "L L L L L L L L",
    "L L L L L L L L",
    "L L L L L L L L",
    "L L L L L L L L",
];

pub const CAPITALS: [Capital; 7] = [
    Capital { key: "imperial-city", tag: "IC", shore: false, dims: Dims { w: 25, h: 25, mx: 12, my: 12 }, plan: &[] },
    Capital {
        key: "solitude",
        tag: "SO",
        shore: true,
        dims: ONE,
        plan: &[
            "L L L L L L L L",
            "L L L Q0 Q1 Q2 L L",
            "L L P0 MAGE GENR TVRN RESI G",
            "L L P1 LIBR ALCH GEMS RESI G",
            "L L GRVE BOOK ARMR BANK TEMP G",
            "L L RESI FIGH PAWN D0 D1 G",
            "L L RESI RESI TVRN D2 D3 G",
            "L L G G G G G G",
        ],
    },
    Capital {
        key: "mournhold",
        tag: "MH",
        shore: false,
        dims: ONE,
        plan: &[
            "G G G G G G G G",
            "G RESI TEMP F0 F1 RESI RESI G",
            "G RESI RESI F2 F3 LIBR RESI G",
            "G TVRN RESI R0 R1 GENR ARMR G",
            "G MAGE RESI R2 R3 B0 ALCH G",
            "G RESI LIBR P0 P1 B1 GEMS G",
            "G BOOK FIGH P2 P3 BANK PAWN G",
            "G G G G G G G G",
        ],
    },
    Capital {
        key: "alinor",
        tag: "AL",
        shore: true,
        dims: SEA_SOUTH,
        plan: &[
            "G G G G G G G G",
            "G RESI MAGE P0 P1 LIBR RESI G",
            "G RESI GENR P2 P3 GEMS RESI G",
            "G ALCH TVRN RESI RESI TEMP BANK G",
            "G RESI ARMR BOOK FIGH PAWN THIE G",
            "L L L L L L L L",
            "G Q0 Q1 Q2 Q3 Q4 Q5 L",
            "L L L L L L L L",
            SEA_ROWS[0],
            SEA_ROWS[1],
            SEA_ROWS[2],
            SEA_ROWS[3],
            SEA_ROWS[4],
            SEA_ROWS[5],
            SEA_ROWS[6],
            SEA_ROWS[7],
        ],
    },
    Capital {
        key: "falinesti",
        tag: "FA",
        shore: false,
        dims: ONE,
        plan: &[
            "G G G G G G G G",
            "G RESI RESI MAGE LIBR RESI RESI G",
            "G RESI TVRN GENR ALCH TEMP RESI G",
            "G ARMR RESI T0 T1 GEMS RESI G",
            "G BOOK RESI T2 T3 TVRN BANK G",
            "G RESI FIGH GENR PAWN RESI THIE G",
            "G RESI RESI CUST RESI RESI RESI G",
            "G G G G G G G G",
        ],
    },
    Capital {
        key: "torval",
        tag: "TO",
        shore: true,
        dims: SEA_SOUTH,
        plan: &[
            "G G G G G G G G",
            "G RESI RESI P0 P1 RESI RESI G",
            "G MAGE TVRN P2 P3 GEMS LIBR G",
            "G ALCH GENR M0 M1 TEMP RESI G",
            "G RESI ARMR M2 M3 BANK RESI G",
            "G RESI FIGH PAWN TVRN THIE RESI G",
            "L Q0 Q1 Q2 Q3 Q4 Q5 L",
            "L L L L L L L L",
            SEA_ROWS[0],
            SEA_ROWS[1],
            SEA_ROWS[2],
            SEA_ROWS[3],
            SEA_ROWS[4],
            SEA_ROWS[5],
            SEA_ROWS[6],
            SEA_ROWS[7],
        ],
    },
    Capital {
        key: "helstrom",
        tag: "HE",
        shore: false,
        dims: ONE,
        plan: &[
            "L L G G G G L L",
            "L RESI RESI RESI MAGE RESI RESI L",
            "G TVRN GENR X0 X1 ALCH RESI G",
            "L RESI ARMR X2 X3 TEMP RESI L",
            "L L L H0 L L L L",
            "G GEMS FIGH PAWN BANK TVRN RESI G",
            "L RESI BOOK RESI THIE RESI RESI L",
            "L L G G G G L L",
        ],
    },
];

/// src/world/tamrielCapitals.js CAPITAL_SALT; the kinds a cell falls back to; the wet kinds an inland capital keeps dry.
const CAPITAL_SALT: u32 = 0xca9c;
const FALLBACK_KINDS: [&str; 2] = ["RESI", "GENR"];
const WET_KINDS: [&str; 1] = ["CUST"];
const WET_TILES: usize = 8;

/// A capital's own block of a kind at its plan's (cx, r) (capitalCellName): `TES<kind><tag><row><column>.RMB`.
fn capital_cell_name(kind: char, tag: &str, cx: usize, r: usize) -> String {
    format!("TES{kind}{tag}{}{}.RMB", radix36(r), radix36(cx))
}

/// dryKinds: an inland capital's wet kinds kept to their blocks whose ground holds fewer than WET_TILES water tiles
/// (the
/// list whole where none of it is dry).
fn dry_kinds(names: &BTreeMap<String, Vec<String>>, blocks: &BlocksFile) -> BTreeMap<String, Vec<String>> {
    let mut out = names.clone();
    for kind in WET_KINDS {
        let Some(list) = names.get(kind).filter(|l| !l.is_empty()) else { continue };
        let wet = |name: &String| {
            let Ok(b) = blocks.block_by_name(name) else { return false };
            // getBlockByName serves a block with its puddles dried (src/world/puddleDry.js)
            let mut tiles = b.rmb_block.map(|r| r.fld_header.ground_data.ground_tiles).unwrap_or_default();
            dry_puddles(&mut tiles);
            tiles.iter().flatten().filter(|t| t.texture_record == 0).count() >= WET_TILES
        };
        let dry: Vec<String> = list.iter().filter(|n| !wet(n)).cloned().collect();
        if !dry.is_empty() {
            out.insert(kind.to_string(), dry);
        }
    }
    out
}

/// A capital's slice `s` laid out by its plan (synthesizeCapitalLocation, capitalBlockNames): its eight rows of the
/// plan,
/// the grid's rows from the south, each classic cell a city block of its kind off the cell's hash; None where a kind
/// has no block (nor its fallbacks). The Imperial City's slice: an 8 x 8 of its own blocks, none of them BLOCKS.BSA's.
pub fn capital_grid(
    t: &Templates,
    blocks: &BlocksFile,
    k: usize,
    s: usize,
    climate: ClimateSettings,
) -> Option<TownGrid> {
    let cap = CAPITALS.get(k)?;
    if cap.plan.is_empty() {
        let (sx, sy) = (s % cap.dims.w as usize, s / cap.dims.w as usize);
        let block_names = (0..64)
            .map(|i| {
                let (r, c) = (sy * 8 + 7 - i / 8, sx * 8 + i % 8);
                format!("TESAI{:0>2}{:0>2}.RMB", radix36(r), radix36(c))
            })
            .collect();
        return Some(TownGrid { width: 8, height: 8, block_names, climate });
    }
    let (sx, sy) = (s % cap.dims.w as usize, s / cap.dims.w as usize);
    let many = cap.dims.w * cap.dims.h > 1;
    let rows: Vec<Vec<&str>> =
        cap.plan.iter().skip(if many { sy * 8 } else { 0 }).take(8).map(|r| r.split(' ').collect()).collect();
    let (x0, r0) = if many { (sx * 8, sy * 8) } else { (0, 0) };
    let dry;
    let names = if cap.shore {
        &t.city_blocks
    } else {
        dry = dry_kinds(&t.city_blocks, blocks);
        &dry
    };
    let mut out = Vec::new();
    for r in (0..rows.len()).rev() {
        for (x, &cell) in rows[r].iter().enumerate() {
            let (cx, cr) = (x0 + x, r0 + r);
            let name = match cell {
                // its own on its plan's outer ring (Solitude's everywhere: its relief's ground), else the shared lake
                "L" if cr == 0 || cx == 0 || cr == cap.plan.len() - 1 || cx == 7 || cap.key == "solitude" => {
                    capital_cell_name('L', cap.tag, cx, cr)
                }
                "L" => "TESALAKE.RMB".to_string(),
                "O" => TOWN_OUTLINE_BLOCK.to_string(),
                "G" => capital_cell_name('G', cap.tag, cx, cr),
                own if own.len() != 4 => format!("TESA{}{own}.RMB", cap.tag),
                kind => {
                    let list = [kind, FALLBACK_KINDS[0], FALLBACK_KINDS[1]]
                        .iter()
                        .find_map(|k| names.get(*k).filter(|l| !l.is_empty()))?;
                    list[hash32(&[CAPITAL_SALT, k as u32, cx as u32, cr as u32]) as usize % list.len()].clone()
                }
            };
            out.push(name);
        }
    }
    Some(TownGrid { width: rows[0].len(), height: rows.len(), block_names: out, climate })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn country_ids_follow_the_ordinal_grid() {
        assert_eq!(country_ordinal(-1024, -1024), Some(0));
        assert_eq!(country_ordinal(-1025, 0), None);
        assert_eq!(country_ordinal(0, 3072), None);
        let n = country_ordinal(1583, -433).unwrap();
        assert_eq!(n, ((1024 - 433) << 13) | (1583 + 1024));
        assert_eq!(country_place_id(n) >> 20, COUNTRY_LANE + (n >> 19));
    }

    #[test]
    fn a_capital_cell_is_named_in_base_36() {
        assert_eq!(capital_cell_name('G', "MH", 7, 0), "TESGMH07.RMB");
        assert_eq!(capital_cell_name('L', "SO", 0, 7), "TESLSO70.RMB");
        assert_eq!(radix36(91), "2j");
    }

    #[test]
    fn the_capitals_plans_are_eight_wide_and_a_slice_of_eight_rows_each() {
        for c in CAPITALS.iter().skip(1) {
            assert_eq!(c.plan.len(), 8 * c.dims.h as usize, "{}", c.key);
            assert!(c.plan.iter().all(|r| r.split(' ').count() == 8), "{}", c.key);
        }
    }
}
