//! The starts: the quest a new character begins in and the main quest it hands on to (`src/systems/starts/starts.js`),
//! a province's start dungeon among the land's lairs (`src/systems/starts/startSite.js`) and the starts' Quests-Places rows
//! (`src/systems/starts/startPlaces.js`). Pure tables and picks: every client finds the same dungeon.
//!
//! Full paths of the JS this module ports: `src/systems/starts/startPlaces.js`, `src/systems/starts/startSite.js`.

use dfo_motor::jsmath;

/// `src/systems/starts/starts.js BAY_START_QUEST`.
pub const BAY_START_QUEST: &str = "_STARTIB";
/// `src/systems/starts/starts.js HAND_START_QUEST`: the commission in hand from the first moment.
pub const HAND_START_QUEST: &str = "_STARTHD";
/// `src/systems/starts/starts.js MAIN_QUEST_OPENER`.
pub const MAIN_QUEST_OPENER: &str = "_BRISIEN";
/// `src/systems/starts/starts.js START_SITE_ID_BASE`: a start site's ids lie past every MAPS.BSA location id.
pub const START_SITE_ID_BASE: i64 = 0x5a7000;

/// One start the page offers (`src/systems/starts/starts.js STARTS` row).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    /// The page's answer and its words' key.
    pub key: &'static str,
    /// The start's quest.
    pub quest: &'static str,
    /// src/world/tamriel/tamrielLand.js's province key; `None` for the Bay's.
    pub province: Option<&'static str>,
    /// src/world/tamrielCapitals.js CAPITALS key of the capital its dungeon is found near.
    pub capital: Option<&'static str>,
    /// src/systems/races.js keys whose homeland this is.
    pub homeland: &'static [&'static str],
    /// The dungeons its story wants, `[location type, dungeon type]` by MapsFile's names, `*` any dungeon type.
    pub lair: &'static [[&'static str; 2]],
}

impl Start {
    /// Its Quests-Places row's name: `StartSite<key>` for a province's start, `None` for the Bay's.
    pub fn site(&self) -> Option<String> {
        self.province.map(|_| format!("StartSite{}", self.key))
    }
}

const fn st(
    key: &'static str,
    quest: &'static str,
    province: Option<&'static str>,
    capital: Option<&'static str>,
    homeland: &'static [&'static str],
    lair: &'static [[&'static str; 2]],
) -> Start {
    Start { key, quest, province, capital, homeland, lair }
}

/// `src/systems/starts/starts.js STARTS`, in the page's order: the Bay's first.
pub const STARTS: [Start; 8] = [
    st("IliacBay", BAY_START_QUEST, None, None, &["Breton", "Redguard"], &[]),
    st(
        "Skyrim",
        "_STARTSK",
        Some("Skyrim"),
        Some("solitude"),
        &["Nord"],
        &[
            ["DungeonLabyrinth", "VampireHaunt"],
            ["DungeonLabyrinth", "Crypt"],
            ["DungeonKeep", "VampireHaunt"],
            ["DungeonRuin", "DesecratedTemple"],
        ],
    ),
    st(
        "Morrowind",
        "_STARTMW",
        Some("Morrowind"),
        Some("mournhold"),
        &["DarkElf"],
        &[["DungeonLabyrinth", "Mine"], ["DungeonKeep", "Mine"], ["DungeonLabyrinth", "NaturalCave"]],
    ),
    st(
        "Imperial",
        "_STARTIC",
        Some("Imperial"),
        Some("imperial-city"),
        &[],
        &[["DungeonLabyrinth", "Prison"], ["DungeonKeep", "Prison"]],
    ),
    st("BlackMarsh", "_STARTBM", Some("BlackMarsh"), Some("helstrom"), &["Argonian"], &[["DungeonRuin", "*"]]),
    st(
        "Elsweyr",
        "_STARTEL",
        Some("Elsweyr"),
        Some("torval"),
        &["Khajiit"],
        &[
            ["DungeonLabyrinth", "HumanStronghold"],
            ["DungeonKeep", "HumanStronghold"],
            ["DungeonLabyrinth", "RuinedCastle"],
        ],
    ),
    st(
        "Valenwood",
        "_STARTVW",
        Some("Valenwood"),
        Some("falinesti"),
        &["WoodElf"],
        &[["DungeonLabyrinth", "NaturalCave"], ["DungeonKeep", "NaturalCave"]],
    ),
    st(
        "Sumurset",
        "_STARTSU",
        Some("Sumurset"),
        Some("alinor"),
        &["HighElf"],
        &[
            ["DungeonLabyrinth", "Laboratory"],
            ["DungeonKeep", "Laboratory"],
            ["DungeonRuin", "Laboratory"],
            ["DungeonLabyrinth", "Coven"],
        ],
    ),
];

/// `src/systems/starts/starts.js BAY_START`.
pub const BAY_START: &Start = &STARTS[0];

/// `src/systems/starts/starts.js START_QUESTS`: every start's quest, then the one handed to a character born at no start.
pub fn start_quests() -> Vec<&'static str> {
    STARTS.iter().map(|s| s.quest).chain([HAND_START_QUEST]).collect()
}

/// `src/systems/starts/starts.js isStartQuestName`: case-insensitive, as C#'s IsProtectedQuest. Takes JS's `String(name ?? '')`.
pub fn is_start_quest_name(name: &str) -> bool {
    let n = name.to_uppercase();
    start_quests().iter().any(|s| s.to_uppercase() == n)
}

/// `src/systems/starts/starts.js carriesWrit`: a start's commission carries the Crown's writ of passage unless it is the Bay's.
pub fn carries_writ(name: &str) -> bool {
    is_start_quest_name(name) && name.to_uppercase() != BAY_START_QUEST
}

/// `src/systems/starts/starts.js startByKey`.
pub fn start_by_key(key: &str) -> Option<&'static Start> {
    STARTS.iter().find(|s| s.key == key)
}

/// `src/systems/starts/starts.js homelandStart`: the first start whose homeland the race's is, else the Bay's.
pub fn homeland_start(race_key: &str) -> &'static Start {
    STARTS.iter().find(|s| s.homeland.contains(&race_key)).unwrap_or(BAY_START)
}

/// `src/systems/starts/starts.js startSiteId`: the start's index past the base (`-1` past the base for a start not in STARTS).
pub fn start_site_id(start: &Start) -> i64 {
    START_SITE_ID_BASE + STARTS.iter().position(|s| s == start).map_or(-1, |i| i as i64)
}

/// `src/systems/starts/starts.js startOfSiteId`: the province start a Place's p1 names; the Bay's start has no site of its own.
pub fn start_of_site_id(id: f64) -> Option<&'static Start> {
    let i = id - START_SITE_ID_BASE as f64;
    if !crate::js::is_integer(i) || i < 0.0 {
        return None;
    }
    STARTS.get(i as usize).filter(|s| s.province.is_some())
}

/// `src/systems/starts/startPlaces.js START_PLACE_ROWS`: `<site>, 0x<id>, 0x0001, -1` for each province start.
pub fn start_place_rows() -> Vec<String> {
    STARTS.iter().filter_map(|s| s.site().map(|site| format!("{site}, 0x{:x}, 0x0001, -1", start_site_id(s)))).collect()
}

/// `src/systems/starts/startSite.js START_SITE_MIN`: the nearest a start dungeon stands to its capital, Bay pixels.
pub const START_SITE_MIN: f64 = 3.0;
/// `src/systems/starts/startSite.js START_SITE_REACH`: the farthest it is looked for.
pub const START_SITE_REACH: i64 = 48;

/// MapsFile.js `LOCATION_TYPES` by name (the kinds a start wants).
pub fn location_type(name: &str) -> Option<i64> {
    Some(match name {
        "TownCity" => 0,
        "TownHamlet" => 1,
        "TownVillage" => 2,
        "HomeFarms" => 3,
        "DungeonLabyrinth" => 4,
        "ReligionTemple" => 5,
        "Tavern" => 6,
        "DungeonKeep" => 7,
        "HomeWealthy" => 8,
        "ReligionCult" => 9,
        "DungeonRuin" => 10,
        "HomePoor" => 11,
        "Graveyard" => 12,
        "Coven" => 13,
        "HomeYourShips" => 14,
        "None" => 0xffff,
        _ => return None,
    })
}

/// MapsFile.js `DUNGEON_TYPES` by name.
pub fn dungeon_type(name: &str) -> Option<i64> {
    const NAMES: [&str; 20] = [
        "Crypt",
        "OrcStronghold",
        "HumanStronghold",
        "Prison",
        "DesecratedTemple",
        "Mine",
        "NaturalCave",
        "Coven",
        "VampireHaunt",
        "Laboratory",
        "HarpyNest",
        "RuinedCastle",
        "SpiderNest",
        "GiantStronghold",
        "DragonsDen",
        "BarbarianStronghold",
        "VolcanicCaves",
        "ScorpionNest",
        "Cemetery",
        "NoDungeon",
    ];
    NAMES.iter().position(|n| *n == name).map(|i| if i == 19 { 255 } else { i as i64 })
}

/// `src/systems/starts/startSite.js wantMatches`: does a lair of `ty`/`dungeon_type` answer `want`?
pub fn want_matches(want: &[&str; 2], ty: i64, dungeon_ty: i64) -> bool {
    location_type(want[0]) == Some(ty) && (want[1] == "*" || dungeon_type(want[1]) == Some(dungeon_ty))
}

/// A lair's kind as the world rolls it on a pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LairRoll {
    /// The JS record's `ty`.
    pub ty: i64,
    /// The JS record's `dungeonType`.
    pub dungeon_type: i64,
}

/// A start dungeon candidate: its pixel and the index of the kind it answers (`-1`: no wanted kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LairSite {
    /// The JS record's `px`.
    pub px: i64,
    /// The JS record's `py`.
    pub py: i64,
    /// The JS record's `want`.
    pub want: i64,
}

/// The world's reads `startLairSites` takes. `cell_of`/`site` are src/world/tamrielDungeons.js lairCellOf (`None` off the
/// grid) and lairSite, the scene crate's; they are handed in so this crate needs no renderer.
pub trait StartWorld {
    fn cell_of(&self, px: i64, py: i64) -> Option<i64>;
    fn site(&self, cell: i64) -> (i64, i64);
    fn roll_at(&self, px: i64, py: i64) -> Option<LairRoll>;
    fn free(&self, px: i64, py: i64) -> bool;
    fn province_at(&self, px: i64, py: i64) -> Option<String>;
}

/// `src/systems/starts/startSite.js startLairSites`: each kind the start wants in its order, nearest first, then every other lair in
/// reach, nearest first (a tie by the pixel). Empty for the Bay's start or without a capital.
pub fn start_lair_sites(
    start: &Start,
    centre: Option<(i64, i64)>,
    world: &dyn StartWorld,
    min: f64,
    reach: i64,
) -> Vec<LairSite> {
    let (Some(province), Some((cx, cy))) = (start.province, centre) else {
        return Vec::new();
    };
    let mut found: Vec<(i64, i64, f64, LairRoll)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let Some(c) = world.cell_of(cx + dx, cy + dy) else { continue };
            if !seen.insert(c) {
                continue;
            }
            let (px, py) = world.site(c);
            let d = jsmath::hypot2((px - cx) as f64, (py - cy) as f64);
            if d < min
                || d > reach as f64
                || world.province_at(px, py).as_deref() != Some(province)
                || !world.free(px, py)
            {
                continue;
            }
            if let Some(at) = world.roll_at(px, py) {
                found.push((px, py, d, at));
            }
        }
    }
    dfo_js::sort_by(&mut found, |a, b| {
        [a.2 - b.2, (a.1 - b.1) as f64, (a.0 - b.0) as f64]
            .into_iter()
            .find(|d| *d != 0.0 && !d.is_nan())
            .unwrap_or(0.0)
    });
    let mut taken = vec![false; found.len()];
    let mut out = Vec::new();
    for (i, w) in start.lair.iter().enumerate() {
        for (j, f) in found.iter().enumerate() {
            if !taken[j] && want_matches(w, f.3.ty, f.3.dungeon_type) {
                taken[j] = true;
                out.push(LairSite { px: f.0, py: f.1, want: i as i64 });
            }
        }
    }
    for (j, f) in found.iter().enumerate() {
        if !taken[j] {
            out.push(LairSite { px: f.0, py: f.1, want: -1 });
        }
    }
    out
}
