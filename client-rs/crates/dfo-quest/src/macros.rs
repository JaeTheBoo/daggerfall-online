//! Quest message macros (`questMacros.js`): the words a message shows in place of its symbols and `%` tokens.
//!
//! A symbol macro names a quest resource: `_sym_` its name, `__sym_` its building or town, `___sym_` its town,
//! `____sym_` its region, `=sym_` its details, `==sym_` its faction, `=#sym_` a binding (nothing answers it). The
//! resource answers it. A `%` token is a row of MacroHelper's table: a handler reads the quest's macro source, a second
//! source the window gives (`external_mcp`), or the game around the quest through [`World`] and [`Places`].
//!
//! A token the table lacks prints `%x[undefined]`, a row with no handler `%x[unhandled]`, a handler with no answer
//! `%x[nullMCP]`, and a source method neither source has `%x[srcDataUnknown]`: DFU's own error shapes.
//!
//! English only: the language's names, its grammar pass and its strings are the identity here (the JS reads them
//! through the text manager, which answers the English it is given).

use crate::bind::{faction_race_from_race, Faction, Inside, Places, Region};
use crate::message::Token;
use crate::quest::Quest;
use crate::regexes::compile;
use crate::resource::{ResourceKind, Scope};
use crate::text::{err, js_trim, QResult};
use crate::World;

/// `_sym_`: a resource's name.
pub const NAME1: i32 = 1;
/// `__sym_`: a building (a Place) or a person's building.
pub const NAME2: i32 = 2;
/// `___sym_`: a town.
pub const NAME3: i32 = 3;
/// `____sym_`: a region.
pub const NAME4: i32 = 4;
/// `=sym_`: details.
pub const DETAILS: i32 = 5;
/// `==sym_`: a faction.
pub const FACTION: i32 = 6;
/// `%token`.
pub const CONTEXT: i32 = 7;
/// `=#sym_`.
pub const BINDING: i32 = 8;

const RESOLVING_ERROR: &str = "...never mind...";
/// Internal_Strings 424: a comma and two spaces.
const COMMA: &str = ",  ";
const LETTER_PREFIX: &str = "Letter: ";
const THE_FIGHTERS_GUILD: i32 = 41;
const TEMPLE: i64 = 14;
const VAMPIRE_CLAN: i32 = 6;
const INDIVIDUAL: i32 = 4;
const PROVINCE: i32 = 7;
const FEMALE: i32 = 1;
/// The first second of 3E 0 is this far before the classic clock's zero (404 years of 360 days).
const CLASSIC_EPOCH_IN_SECONDS: f64 = 12_566_016_000.0;

/// A macro found in a word (`getMacro`): the matched text, its kind and the symbol inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Macro {
    /// The matched text, prefix to suffix (punctuation around it stays in the word).
    pub token: String,
    /// [`NAME1`] ... [`BINDING`].
    pub kind: i32,
    /// The inner name (`sym`), or the `%` token without its `%`.
    pub symbol: String,
}

/// `getMacro`: the first macro in a word, longest name prefix first. The inner class has no underscore, so
/// `_one_day_` reads as `_one_`, as DFU reads it.
pub fn get_macro(word: &str) -> Option<Macro> {
    let re = compile!(
        r"(?<nm4>____[a-zA-Z0-9.]+_)|(?<nm3>___[a-zA-Z0-9.]+_)|(?<nm2>__[a-zA-Z0-9.]+_)|(?<nm1>_[a-zA-Z0-9.]+_)|(?<fac>==[a-zA-Z0-9.]+_)|(?<bind>=#[a-zA-Z0-9.]+_)|(?<det>=[a-zA-Z0-9.]+_)|(?<ctx>%\w+)"
    );
    let c = re.captures(word)?;
    const GROUPS: [(&str, i32, usize); 8] = [
        ("nm4", NAME4, 4),
        ("nm3", NAME3, 3),
        ("nm2", NAME2, 2),
        ("nm1", NAME1, 1),
        ("fac", FACTION, 2),
        ("bind", BINDING, 2),
        ("det", DETAILS, 1),
        ("ctx", CONTEXT, 1),
    ];
    GROUPS.iter().find_map(|&(g, kind, prefix)| {
        let token = c.name(g)?.as_str();
        let end = if kind == CONTEXT {
            token.len()
        } else {
            token.len() - 1
        };
        Some(Macro {
            token: token.to_string(),
            kind,
            symbol: token.get(prefix..end).unwrap_or("").to_string(),
        })
    })
}

/// A second macro source (C#'s MacroDataSource): the window's own answers, asked by the JS method name. `None`: the
/// source has no such method (NotImplemented); `Some(None)`: it has one and answers nothing.
pub trait MacroSource {
    /// One method's answer.
    fn call(&mut self, method: &str) -> Option<Option<String>>;
}

/// The words of `%str` .. `%luc` and `%ark` (DaggerfallStatsMCP), by stat and band.
pub const STAT_RATINGS: [(&str, [&str; 10]); 8] = [
    (
        "strength",
        [
            "pathetic",
            "frail",
            "weak",
            "below average",
            "about average",
            "fairly strong",
            "athletic",
            "very strong",
            "powerful",
            "superhuman",
        ],
    ),
    (
        "intelligence",
        [
            "vegetable-like",
            "idiotic",
            "half-witted",
            "dim",
            "about average",
            "cunning",
            "fairly clever",
            "very intelligent",
            "brilliant",
            "genius",
        ],
    ),
    (
        "willpower",
        [
            "inane",
            "submissive",
            "passive",
            "distracted",
            "unassertive",
            "stable",
            "confident",
            "strong-willed",
            "very focused",
            "enlightened",
        ],
    ),
    (
        "agility",
        [
            "oafish",
            "bumbling",
            "clumsy",
            "awkward",
            "about average",
            "spry",
            "nimble",
            "dexterous",
            "very agile",
            "acrobatic",
        ],
    ),
    (
        "endurance",
        [
            "sickly",
            "pitiable",
            "unsteady",
            "erratic",
            "about average",
            "above average",
            "very healthy",
            "hardy",
            "titanic",
            "immortal",
        ],
    ),
    (
        "personality",
        [
            "abhorrent",
            "unpopular",
            "anonymous",
            "unassuming",
            "unremarkable",
            "interesting",
            "charming",
            "arresting",
            "authoritative",
            "charismatic",
        ],
    ),
    (
        "speed",
        [
            "inactive",
            "sluggish",
            "very slow",
            "slow",
            "about average",
            "above average",
            "fast",
            "fleet-footed",
            "lightning-fast",
            "meteoric",
        ],
    ),
    (
        "luck",
        [
            "cursed",
            "hopeless",
            "ill-favored",
            "unfortunate",
            "about average",
            "fairly lucky",
            "lucky",
            "fortunate",
            "very auspicious",
            "divinely favored",
        ],
    ),
];
const STAT_RATING_THRESHOLDS: [i32; 10] = [10, 20, 30, 40, 50, 60, 70, 80, 90, 1000];

/// `statsMacroSource`: the character sheet's source. `%ark` rates the stat the last `%str` .. `%luc` of the same
/// expansion read (Strength and 0 before any), so one source serves one box. `live` answers a live stat by name.
pub struct StatsMacroSource<F: FnMut(&str) -> i32> {
    live: F,
    last_stat: &'static str,
    last_value: i32,
}

impl<F: FnMut(&str) -> i32> StatsMacroSource<F> {
    /// A source over the entity's live stats.
    pub fn new(live: F) -> Self {
        StatsMacroSource {
            live,
            last_stat: "strength",
            last_value: 0,
        }
    }
}

impl<F: FnMut(&str) -> i32> MacroSource for StatsMacroSource<F> {
    fn call(&mut self, method: &str) -> Option<Option<String>> {
        let stat = match method {
            "str" => "strength",
            "int" => "intelligence",
            "wil" => "willpower",
            "agi" => "agility",
            "end" => "endurance",
            "per" => "personality",
            "spd" => "speed",
            "luck" => "luck",
            "attributeRating" => {
                let i = STAT_RATING_THRESHOLDS
                    .iter()
                    .take_while(|&&t| self.last_value >= t)
                    .count();
                let words = STAT_RATINGS.iter().find(|(s, _)| *s == self.last_stat)?;
                return Some(words.1.get(i).map(|w| w.to_string()));
            }
            _ => return None,
        };
        self.last_stat = stat;
        self.last_value = (self.live)(stat);
        Some(Some(self.last_value.to_string()))
    }
}

// ---- the calendar (gameDate.js) ----

const DAY_NAMES: [&str; 7] = [
    "Sundas", "Morndas", "Tirdas", "Middas", "Turdas", "Fredas", "Loredas",
];
const MONTH_NAMES: [&str; 12] = [
    "Morning Star",
    "Sun's Dawn",
    "First Seed",
    "Rain's Hand",
    "Second Seed",
    "Midyear",
    "Sun's Height",
    "Last Seed",
    "Hearthfire",
    "Frostfall",
    "Sun's Dusk",
    "Evening Star",
];
const BIRTH_SIGN_NAMES: [&str; 12] = [
    "The Ritual",
    "The Lover",
    "The Lord",
    "The Mage",
    "The Shadow",
    "The Steed",
    "The Apprentice",
    "The Warrior",
    "The Lady",
    "The Tower",
    "The Atronach",
    "The Thief",
];

/// A date of the classic calendar: twelve months of thirty days; `day` and `month` count from 0.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Date {
    year: f64,
    month: f64,
    day: f64,
    hour: f64,
    minute: f64,
}

/// `dateFromSeconds`.
fn date_from_seconds(time: f64) -> Date {
    let per_day = 86_400.0;
    let dayclock = time % per_day;
    let mut dayno = (time / per_day).floor();
    let minute = ((dayclock % 3600.0) / 60.0).floor();
    let hour = (dayclock / 3600.0).floor();
    let year = (dayno / 360.0).floor();
    dayno -= year * 360.0;
    let month = (dayno / 30.0).floor();
    Date {
        year,
        month,
        day: dayno - month * 30.0,
        hour,
        minute,
    }
}

fn pick<'a>(list: &[&'a str], i: f64) -> &'a str {
    if i >= 0.0 {
        list.get(i as usize).copied().unwrap_or("undefined")
    } else {
        "undefined"
    }
}
fn day_name(d: Date) -> &'static str {
    pick(&DAY_NAMES, d.day - (d.day / 7.0).floor() * 7.0)
}
fn month_name(d: Date) -> &'static str {
    pick(&MONTH_NAMES, d.month)
}
fn season_name(d: Date) -> &'static str {
    match d.month as i64 {
        11 | 0 | 1 => "Winter",
        2..=4 => "Spring",
        8..=10 => "Fall",
        _ => "Summer",
    }
}
fn day_suffix(day: f64) -> &'static str {
    match day as i64 {
        1 | 21 => "st",
        2 | 22 => "nd",
        3 | 23 => "rd",
        _ => "th",
    }
}
/// `dateString`: "Loredas the 4th of Morning Star".
fn date_string(d: Date) -> String {
    format!(
        "{} the {}{} of {}",
        day_name(d),
        js_num(d.day + 1.0),
        day_suffix(d.day + 1.0),
        month_name(d)
    )
}
fn now_date(w: &dyn World) -> Date {
    date_from_seconds(CLASSIC_EPOCH_IN_SECONDS + w.sky_seconds())
}

/// A number as JS prints it (an integral one without a fraction).
fn js_num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e21 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

// ---- the tables the handlers speak ----

/// GetRandomDivine's names (FactionFile.FactionIDs, so "Zen").
const DIVINES: [&str; 9] = [
    "Arkay", "Zen", "Mara", "Ebonarm", "Akatosh", "Julianos", "Dibella", "Stendarr", "Kynareth",
];

/// Temple.Divines by faction id ("Zenithar" here).
fn divine_of(faction_id: i32) -> Option<&'static str> {
    Some(match faction_id {
        21 => "Arkay",
        22 => "Zenithar",
        24 => "Mara",
        26 => "Akatosh",
        27 => "Julianos",
        29 => "Dibella",
        33 => "Stendarr",
        35 => "Kynareth",
        _ => return None,
    })
}

/// `rulerTitle`: GetRulerTitle, "Lord" for anything else.
fn ruler_title(ruler: i32) -> &'static str {
    match ruler {
        1 => "King",
        2 => "Queen",
        3 => "Duke",
        4 => "Duchess",
        5 => "Marquis",
        6 => "Marquise",
        7 => "Count",
        8 => "Countess",
        9 => "Baron",
        10 => "Baroness",
        12 => "Lady",
        13 => "High King",
        14 => "High Queen",
        15 => "Emperor",
        16 => "Empress",
        _ => "Lord",
    }
}

/// `legalStandingWord`: LegalReputation's fourteen bands.
fn legal_standing_word(rep: i32) -> &'static str {
    match rep {
        r if r > 80 => "revered",
        r if r > 60 => "esteemed",
        r if r > 40 => "honored",
        r if r > 20 => "admired",
        r if r > 10 => "respected",
        r if r > 0 => "dependable",
        0 => "a common citizen",
        r if r < -80 => "hated",
        r if r < -60 => "pond scum",
        r if r < -40 => "a villain",
        r if r < -20 => "a criminal",
        r if r < -10 => "a scoundrel",
        _ => "undependable",
    }
}

/// `%ct`: CityType's words, else the location type's member name, else its number.
fn city_type(t: i32) -> String {
    let word = match t {
        0 => "city",
        1 => "hamlet",
        2 => "village",
        3 => "farm",
        11 => "shack",
        8 => "manor",
        6 => "community",
        5 => "temple",
        9 => "shrine",
        4 => "DungeonLabyrinth",
        7 => "DungeonKeep",
        10 => "DungeonRuin",
        12 => "Graveyard",
        13 => "Coven",
        14 => "HomeYourShips",
        0xffff => "None",
        _ => return t.to_string(),
    };
    word.to_string()
}

/// GetNameBank over a FACTION.TXT race (FACTION_RACE_KEYS): an Argonian takes the Imperial bank, anything else Breton.
fn bank_of_faction_race(race: i32) -> i32 {
    match race {
        0 => 2,
        1 => 6,
        2 => 1,
        4 => 7,
        5 => 5,
        6 => 4,
        7 => 3,
        _ => 0,
    }
}

/// CapFirst.
fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

// ---- the ladder ----

/// A handler's answer: `NotImpl` is a source method the source lacks.
#[derive(Clone, Debug, PartialEq)]
enum Ans {
    NotImpl,
    Null,
    Text(String),
}

impl Ans {
    fn of(v: Option<String>) -> Ans {
        v.map_or(Ans::Null, Ans::Text)
    }
}

/// Which source a handler asks: none, the quest's own, or a window's.
enum Mcp<'s> {
    Null,
    Quest,
    Ext(&'s mut dyn MacroSource),
}

/// The rows MacroHelper's table carries with no handler.
pub const NULL_HANDLERS: [&str; 20] = [
    "%1hn", "%2hn", "%3hn", "%cbl", "%dts", "%ef", "%hol", "%hrg", "%htwn", "%key2", "%mit", "%on",
    "%pdg", "%plq", "%pnq", "%ptm", "%qot", "%vn", "%wpn", "%tcn",
];

fn pl(w: &mut dyn World) -> Option<&mut dyn Places> {
    w.places()
}

fn region_index(w: &mut dyn World) -> Option<i32> {
    pl(w).map(|p| p.current_region_index())
}

/// `getNameBankOfRegion`: no region is Breton.
fn bank_of_region(w: &mut dyn World, region: i32) -> i32 {
    if region > -1 {
        pl(w).map_or(0, |p| p.name_bank(region))
    } else {
        0
    }
}

fn faction(w: &mut dyn World, id: i32) -> Option<Faction> {
    pl(w)?.faction(id)
}

fn region_name(w: &mut dyn World, region: i32) -> Option<String> {
    pl(w)?.region_name(region)
}

fn world_text(w: &mut dyn World, member: &str) -> Ans {
    Ans::of(pl(w).and_then(|p| p.world_text(member)))
}

/// `call`: a source method through the source the handler was handed.
fn call(method: &str, mcp: &mut Mcp, q: &mut Quest, w: &mut dyn World) -> QResult<Ans> {
    match mcp {
        Mcp::Null => Ok(Ans::Null),
        Mcp::Ext(s) => Ok(match s.call(method) {
            None => Ans::NotImpl,
            Some(v) => Ans::of(v),
        }),
        Mcp::Quest => quest_source(method, q, w),
    }
}

fn cap(a: Ans) -> Ans {
    match a {
        Ans::Text(t) => Ans::Text(cap_first(&t)),
        other => other,
    }
}

fn pronoun(q: &Quest, male: &str, female: &str) -> Ans {
    let female_last = q
        .last_resource_referenced
        .as_deref()
        .and_then(|n| q.resource(n))
        .is_some_and(|r| resource_gender(&r.kind) == FEMALE);
    Ans::Text(if female_last { female } else { male }.to_string())
}

fn resource_gender(kind: &ResourceKind) -> i32 {
    match kind {
        ResourceKind::Person(p) => p.gender,
        ResourceKind::Foe(f) => f.humanoid_gender,
        _ => 0,
    }
}

/// The Place a Person talks of: the one it stands at, else its home.
fn dialog_place(q: &Quest, person: &crate::resource::Person) -> Option<String> {
    let symbol = person
        .assigned_place
        .as_ref()
        .or(person.home_place.as_ref())?;
    q.resource(&symbol.name)?.place()?;
    Some(symbol.name.clone())
}

/// QuestMacroDataSource: the quest's own answers.
fn quest_source(method: &str, q: &mut Quest, w: &mut dyn World) -> QResult<Ans> {
    let uid = q.uid as u32;
    let a = match method {
        "name" | "femaleName" | "maleName" => {
            let region = region_index(w).unwrap_or(-1);
            let bank = bank_of_region(w, region);
            let (gender, seed) = match method {
                "name" => (None, uid),
                "femaleName" => (Some(FEMALE), uid),
                _ => (Some(0), uid.wrapping_add(3457)),
            };
            Ans::of(w.seeded_person_name(bank, gender, seed))
        }
        "factionOrderName" => match faction(w, q.faction_id) {
            None => Ans::Null,
            Some(f) => Ans::Text(f.name.strip_prefix("The ").unwrap_or(&f.name).to_string()),
        },
        "pronoun" => pronoun(q, "he", "she"),
        "pronoun2" => pronoun(q, "him", "her"),
        "pronoun2self" => pronoun(q, "himself", "herself"),
        "pronoun3" => pronoun(q, "his", "her"),
        "pronoun4" => pronoun(q, "his", "hers"),
        "vampireNpcClan" => {
            let Some(p) = q
                .last_resource_referenced
                .as_deref()
                .and_then(|n| q.resource(n))
                .and_then(|r| r.person())
            else {
                return Ok(Ans::Null);
            };
            let Some(f) = p.faction.clone().filter(|f| f.faction_type == VAMPIRE_CLAN) else {
                return Ok(Ans::Null);
            };
            let home = home_site(q, p).map(|s| s.region_name.clone());
            let mut region = match home {
                Some(name) => pl(w).and_then(|p| p.region_index(&name)).unwrap_or(-1),
                None => -1,
            };
            if region == -1 {
                region = region_index(w).unwrap_or(-1);
            }
            let clan = pl(w).and_then(|p| p.region_vampire_clan_name(region));
            Ans::Text(clan.unwrap_or(f.name))
        }
        "questDate" => {
            let t = q
                .log
                .iter()
                .find(|e| e.message == q.current_log_message_id)
                .map_or(q.start_time, |e| e.time);
            Ans::Text(date_string(date_from_seconds(w.sky_seconds_of_event(t))))
        }
        "oath" => {
            let mut race = -1;
            if let Some(first) = q.questors.first() {
                race = q
                    .resource(&first.symbol.name)
                    .and_then(|r| r.person())
                    .map_or(-1, |p| p.race);
            } else if let Some(r) = w.last_npc_clicked_race() {
                race = r;
            }
            if race == -1 {
                race = pl(w).map_or(-1, |p| p.region_race());
            }
            let id = 201 + faction_race_from_race(race);
            Ans::of(pl(w).and_then(|p| p.random_text(id)))
        }
        "homeRegion" => {
            let p = q
                .last_resource_referenced
                .as_deref()
                .and_then(|n| q.resource(n))
                .and_then(|r| r.person());
            Ans::Text(match p {
                Some(p) => match home_place(q, p) {
                    Some(home) => home
                        .site
                        .as_ref()
                        .map_or_else(String::new, |s| s.region_name.clone()),
                    None => "BLANK".to_string(),
                },
                None => String::new(),
            })
        }
        "god" => {
            let inside = pl(w).map(|p| p.player_inside());
            let faction_id = match inside {
                Some(Inside::Building {
                    building_type,
                    faction_id,
                    ..
                }) if building_type == TEMPLE => faction_id as i32,
                _ => match pl(w) {
                    Some(p) => {
                        let r = p.current_region_index();
                        p.region_temple(r)
                    }
                    None => 0,
                },
            };
            if faction_id == 0 || faction_id == THE_FIGHTERS_GUILD {
                let i = (q.draw("questMacros.god") * 9.0).floor() as usize;
                Ans::Text(DIVINES.get(i).copied().unwrap_or("Arkay").to_string())
            } else if let Some(d) = divine_of(faction_id) {
                Ans::Text(d.to_string())
            } else if let Some(d) = faction(w, faction_id).and_then(|f| divine_of(f.parent)) {
                Ans::Text(d.to_string())
            } else {
                return err(format!(
                    "There is no Divine that matches the factionId: {faction_id}"
                ));
            }
        }
        "direction" => Ans::Text(direction(q, w)),
        _ => Ans::NotImpl,
    };
    Ok(a)
}

fn home_place<'q>(q: &'q Quest, p: &crate::resource::Person) -> Option<&'q crate::resource::Place> {
    q.resource(&p.home_place.as_ref()?.name)?.place()
}

fn home_site<'q>(q: &'q Quest, p: &crate::resource::Person) -> Option<&'q crate::resource::Site> {
    home_place(q, p)?.site.as_ref()
}

/// `%di`: the compass word to the Place last named, or to the place a quest Person is to be found at.
fn direction(q: &Quest, w: &mut dyn World) -> String {
    let mut place = q
        .last_place_referenced
        .as_deref()
        .and_then(|n| q.resource(n))
        .and_then(|r| r.place());
    if place.is_none() {
        for r in &q.resources {
            let Some(p) = r.person().filter(|p| !p.is_questor) else {
                continue;
            };
            if let Some(at) = dialog_place(q, p)
                .and_then(|n| q.resource(&n))
                .and_then(|r| r.place())
                .filter(|pl| pl.site.is_some())
            {
                place = Some(at);
            }
        }
    }
    let Some(place) = place else {
        return RESOLVING_ERROR.to_string();
    };
    let site = place.site.as_ref();
    let location_name = site.map_or("", |s| s.location_name.as_str());
    match place.scope {
        Scope::Remote => pl(w)
            .and_then(|p| p.location_compass_direction(location_name))
            .unwrap_or_else(|| RESOLVING_ERROR.to_string()),
        Scope::Local => {
            let here = pl(w).and_then(|p| p.current_location()).map(|l| l.name);
            if site.is_some() && here.as_deref() == Some(location_name) {
                let key = site.map_or(0, |s| s.building_key);
                pl(w)
                    .and_then(|p| p.building_compass_direction(key))
                    .unwrap_or_else(|| RESOLVING_ERROR.to_string())
            } else {
                let compass = pl(w)
                    .and_then(|p| p.location_compass_direction(location_name))
                    .unwrap_or_else(|| RESOLVING_ERROR.to_string());
                format!("{location_name}{COMMA}{compass}")
            }
        }
        _ => RESOLVING_ERROR.to_string(),
    }
}

/// The source methods each row asks (`call(mcp, ...)`); the rows that read the world are in [`handle`].
fn source_method(token: &str) -> Option<&'static str> {
    Some(match token {
        "%G" | "%G1" | "%g" | "%g1" => "pronoun",
        "%G2" | "%g2" => "pronoun2",
        "%G2self" | "%g2self" => "pronoun2self",
        "%G3" | "%g3" => "pronoun3",
        "%G4" | "%g4" => "pronoun4",
        "%n" | "%nam" | "%bn" => "name",
        "%fn" | "%fn2" => "femaleName",
        "%mn" | "%mn2" => "maleName",
        "%kno" | "%fon" => "factionOrderName",
        "%oth" => "oath",
        "%god" => "god",
        "%di" => "direction",
        "%qdt" | "%qdat" => "questDate",
        "%vcn" => "vampireNpcClan",
        "%hrn" => "homeRegion",
        "%str" => "str",
        "%int" => "int",
        "%wil" => "wil",
        "%agi" => "agi",
        "%end" => "end",
        "%per" => "per",
        "%spd" => "spd",
        "%luc" => "luck",
        "%ark" => "attributeRating",
        "%imp" => "imperialName",
        "%ml" => "maxLoan",
        "%r1" => "commonersRep",
        "%r2" => "merchantsRep",
        "%r3" => "scholarsRep",
        "%r4" => "nobilityRep",
        "%r5" => "underworldRep",
        "%gdd" => "godDesc",
        "%dae" => "daedra",
        "%dng" => "dungeon",
        "%hpn" => "homeProvinceName",
        "%hpw" => "geographicalFeature",
        "%1am" => "magnitudePlusMin",
        "%1bm" => "magnitudeBaseMin",
        "%2am" => "magnitudePlusMax",
        "%2bm" => "magnitudeBaseMax",
        "%ach" => "chancePlus",
        "%adr" => "durationPlus",
        "%bch" => "chanceBase",
        "%bdr" => "durationBase",
        "%clc" => "chancePerLevel",
        "%cld" => "durationPerLevel",
        "%clm" => "magnitudePerLevel",
        "%mpw" => "magicPowers",
        "%it" | "%wep" | "%arm" | "%bt" => "itemName",
        "%ba" => "bookAuthor",
        "%mat" => "material",
        "%qua" => "condition",
        "%kg" => "weight",
        "%wdm" => "weaponDamage",
        "%mod" => "armourMod",
        "%wth" => "worth",
        "%hs" => "heldSoul",
        "%po" => "potion",
        "%adj" => "paintingAdjective",
        "%an" => "artistName",
        "%pp1" => "paintingPrefix1",
        "%pp2" => "paintingPrefix2",
        "%sub" => "paintingSubject",
        "%a" => "amount",
        "%cpn" => "shopName",
        "%dwr" => "roomHoursLeft",
        "%hnt" => "dialogHint",
        "%hnt2" => "dialogHint2",
        "%pqn" => "potentialQuestorName",
        "%pqp" => "potentialQuestorLocation",
        _ => return q_method(token),
    })
}

/// `%q1` .. `%q12`, each with `a` and `b`: the biography source's.
fn q_method(token: &str) -> Option<&'static str> {
    const Q: [&str; 36] = [
        "q1", "q1a", "q1b", "q2", "q2a", "q2b", "q3", "q3a", "q3b", "q4", "q4a", "q4b", "q5",
        "q5a", "q5b", "q6", "q6a", "q6b", "q7", "q7a", "q7b", "q8", "q8a", "q8b", "q9", "q9a",
        "q9b", "q10", "q10a", "q10b", "q11", "q11a", "q11b", "q12", "q12a", "q12b",
    ];
    let m = token.strip_prefix('%')?;
    Q.iter().find(|q| **q == m).copied()
}

/// The rows that read the player or the world, by token (the source rows are [`source_method`]'s).
const WORLD_ROWS: [&str; 71] = [
    "%pcn", "%pcf", "%pct", "%lev", "%ra", "%reg", "%crn", "%rn", "%rt", "%t", "%nrn", "%vam",
    "%jok", "%cn", "%dat", "%pg3", "%spc", "%spt", "%enc", "%mad", "%thd", "%dam", "%hea", "%hmd",
    "%ski", "%hour", "%min", "%tim", "%day", "%dayn", "%days", "%mon", "%monn", "%year", "%sea",
    "%sign", "%pcl", "%pg", "%pg1", "%pg2", "%pg2self", "%pg4", "%ln", "%ltn", "%lp", "%ct",
    "%cn2", "%cbd", "%nt", "%fa", "%fae", "%fe", "%fea", "%fnpc", "%fpa", "%fpc", "%fx1", "%fx2",
    "%fl1", "%fl2", "%lt1", "%ol1", "%olf", "%", "%gii", "%map", "%1com", "%hnr", "%fcn", "%key",
    "%loc",
];
const COURT_ROWS: [&str; 4] = ["%cri", "%pen", "%gtp", "%dip"];

/// Whether MacroHelper's table has a handler for the token.
pub fn is_handled(token: &str) -> bool {
    source_method(token).is_some() || WORLD_ROWS.contains(&token) || COURT_ROWS.contains(&token)
}

/// Every token the table carries a handler for, in no particular order (the coverage a probe walks).
pub fn handled_tokens() -> Vec<String> {
    const SOURCE_ROWS: [&str; 82] = [
        "%G", "%G1", "%g", "%g1", "%G2", "%g2", "%G2self", "%g2self", "%G3", "%g3", "%G4", "%g4",
        "%n", "%nam", "%bn", "%fn", "%fn2", "%mn", "%mn2", "%kno", "%fon", "%oth", "%god", "%di",
        "%qdt", "%qdat", "%vcn", "%hrn", "%str", "%int", "%wil", "%agi", "%end", "%per", "%spd",
        "%luc", "%ark", "%imp", "%ml", "%r1", "%r2", "%r3", "%r4", "%r5", "%gdd", "%dae", "%dng",
        "%hpn", "%hpw", "%1am", "%1bm", "%2am", "%2bm", "%ach", "%adr", "%bch", "%bdr", "%clc",
        "%cld", "%clm", "%mpw", "%it", "%wep", "%arm", "%bt", "%ba", "%mat", "%qua", "%kg", "%wdm",
        "%mod", "%wth", "%hs", "%po", "%adj", "%an", "%pp1", "%pp2", "%sub", "%a", "%cpn", "%dwr",
    ];
    let mut out: Vec<String> = SOURCE_ROWS
        .iter()
        .chain(["%hnt", "%hnt2", "%pqn", "%pqp"].iter())
        .chain(WORLD_ROWS.iter())
        .chain(COURT_ROWS.iter())
        .map(|s| s.to_string())
        .collect();
    for n in 1..=12 {
        for s in ["", "a", "b"] {
            out.push(format!("%q{n}{s}"));
        }
    }
    out
}

fn signed(n: i32) -> String {
    if n > 0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}

/// One row of the table. `None`: the table has no handler for the token.
fn handle(token: &str, mcp: &mut Mcp, q: &mut Quest, w: &mut dyn World) -> Option<QResult<Ans>> {
    if let Some(method) = source_method(token) {
        let a = call(method, mcp, q, w);
        return Some(if token.starts_with("%G") {
            a.map(cap)
        } else {
            a
        });
    }
    let (id_region, id_faction1, id_faction2) = w.macro_ids();
    let a = match token {
        "%pcn" => Ans::of(w.player_name()),
        "%pcf" => Ans::of(
            w.player_name()
                .map(|n| n.split(' ').next().unwrap_or("").to_string()),
        ),
        "%pcl" => Ans::of(w.player_name().map(|n| {
            let parts: Vec<&str> = n.split(' ').collect();
            parts.get(1).map_or(n.clone(), |s| s.to_string())
        })),
        // GuildTitle: no source answers the player's name
        "%pct" | "%lev" => {
            if matches!(mcp, Mcp::Null) {
                Ans::of(w.player_name())
            } else {
                return Some(call("guildTitle", mcp, q, w));
            }
        }
        "%ra" => Ans::of(w.player_race_name()),
        "%reg" | "%crn" => {
            if token == "%reg" && id_region != -1 {
                Ans::of(region_name(w, id_region))
            } else {
                match region_index(w) {
                    Some(r) => Ans::of(region_name(w, r)),
                    None => Ans::Null,
                }
            }
        }
        "%rn" => {
            let Some(r) = region_index(w) else {
                return Some(Ok(Ans::Null));
            };
            let region = pl(w).and_then(|p| p.faction_by_type_and_region(PROVINCE, r));
            for child in region.map(|f| f.children).unwrap_or_default() {
                if let Some(c) = faction(w, child).filter(|c| c.faction_type == INDIVIDUAL) {
                    return Some(Ok(Ans::Text(c.name)));
                }
            }
            let bank = bank_of_region(w, r);
            Ans::of(pl(w).and_then(|p| p.random_full_name(bank)))
        }
        "%rt" | "%t" => match pl(w) {
            None => Ans::Null,
            Some(p) => {
                let r = p.current_region_index();
                let ruler = p
                    .faction_by_type_and_region(PROVINCE, r)
                    .map_or(0, |f| f.ruler);
                Ans::Text(ruler_title(ruler).to_string())
            }
        },
        "%nrn" => {
            let Some(p) = pl(w) else {
                return Some(Ok(Ans::Null));
            };
            let id = p.region_faction();
            let fd = p.faction(id);
            if let Some(first) = fd.as_ref().and_then(|f| f.children.first()) {
                if let Some(c) = p.faction(*first).filter(|c| c.faction_type == INDIVIDUAL) {
                    return Some(Ok(Ans::Text(c.name)));
                }
            }
            let fd = fd.unwrap_or_default();
            let gender = (fd.ruler + 1).rem_euclid(2);
            let bank = bank_of_faction_race(fd.race);
            Ans::of(p.classic_full_name(bank, gender, fd.ruler_name_seed & 0xffff))
        }
        "%vam" => Ans::Text(
            pl(w)
                .and_then(|p| p.player_vampire_clan_name())
                .unwrap_or_else(|| "%vam[ERROR: PC not a vampire]".to_string()),
        ),
        "%jok" => return Some(joke(mcp, q, w)),
        "%cn" => match pl(w) {
            None => Ans::Null,
            Some(p) => match p.current_location() {
                Some(l) => Ans::Text(l.name),
                None => {
                    let r = p.current_region_index();
                    Ans::of(p.region_name(r))
                }
            },
        },
        "%dat" => Ans::Text(date_string(now_date(w))),
        "%pg3" => Ans::Text(
            if w.player_gender() == FEMALE {
                "her"
            } else {
                "his"
            }
            .into(),
        ),
        "%pg" | "%pg1" => Ans::Text(
            if w.player_gender() == FEMALE {
                "she"
            } else {
                "he"
            }
            .into(),
        ),
        "%pg2" => Ans::Text(
            if w.player_gender() == FEMALE {
                "her"
            } else {
                "him"
            }
            .into(),
        ),
        "%pg2self" => Ans::Text(
            if w.player_gender() == FEMALE {
                "herself"
            } else {
                "himself"
            }
            .into(),
        ),
        "%pg4" => Ans::Text(
            if w.player_gender() == FEMALE {
                "hers"
            } else {
                "his"
            }
            .into(),
        ),
        "%spc" => Ans::of(w.player_entity().and_then(|e| e.magicka).map(js_num)),
        "%spt" => Ans::of(w.player_entity().and_then(|e| e.max_magicka).map(js_num)),
        "%enc" => Ans::of(w.player_entity().map(|e| js_num(e.max_encumbrance))),
        "%mad" => Ans::of(
            w.player_entity()
                .map(|e| js_num((f64::from(e.willpower) / 10.0).floor())),
        ),
        "%thd" => Ans::of(w.player_entity().map(|e| signed(e.to_hit_modifier))),
        "%dam" => Ans::of(w.player_entity().map(|e| signed(e.damage_modifier))),
        "%hea" => Ans::of(w.player_entity().map(|e| signed(e.hit_points_modifier))),
        "%hmd" => Ans::of(w.player_entity().map(|e| signed(e.healing_rate_modifier))),
        "%ski" => match w.player_entity().and_then(|e| e.primary_skills) {
            None => Ans::Null,
            Some(skills) => Ans::Text(
                skills
                    .into_iter()
                    .find(|(_, v)| *v == 100)
                    .map_or_else(|| "BLANK".to_string(), |(name, _)| name),
            ),
        },
        "%hour" => Ans::Text(js_num(now_date(w).hour)),
        "%min" => Ans::Text(js_num(now_date(w).minute)),
        "%tim" => {
            let d = now_date(w);
            Ans::Text(format!("{:0>2}:{:0>2}", js_num(d.hour), js_num(d.minute)))
        }
        "%day" => Ans::Text(js_num(now_date(w).day + 1.0)),
        "%dayn" => Ans::Text(day_name(now_date(w)).into()),
        "%days" => {
            let d = now_date(w).day + 1.0;
            Ans::Text(format!("{}{}", js_num(d), day_suffix(d)))
        }
        "%mon" => Ans::Text(js_num(now_date(w).month + 1.0)),
        "%monn" => Ans::Text(month_name(now_date(w)).into()),
        "%year" => Ans::Text(js_num(now_date(w).year)),
        "%sea" => Ans::Text(season_name(now_date(w)).into()),
        "%sign" => Ans::Text(pick(&BIRTH_SIGN_NAMES, now_date(w).month).into()),
        "%ln" => Ans::of(w.random_surname()),
        "%ltn" => Ans::of(
            pl(w)
                .and_then(|p| p.legal_rep_now())
                .map(|r| legal_standing_word(r).to_string()),
        ),
        "%lp" => {
            let r = region_index(w);
            if let Some(name) = r.and_then(|r| pl(w).and_then(|p| p.province_name(r))) {
                Ans::Text(name)
            } else {
                match pl(w).map(|p| p.region_race()) {
                    None => Ans::Null,
                    Some(1) => Ans::Text("High Rock".into()),
                    Some(_) => Ans::Text("Hammerfell".into()),
                }
            }
        }
        "%ct" => {
            if pl(w).is_none() {
                Ans::Null
            } else {
                Ans::of(w.current_location_type().map(city_type))
            }
        }
        "%cn2" => match pl(w) {
            None => Ans::Null,
            Some(p) => {
                let r = p.current_region_index();
                match p.region(r) {
                    None => Ans::Null,
                    Some(region) => Ans::Text(other_city(p, r, &region)),
                }
            }
        },
        "%cbd" => match pl(w) {
            None => Ans::Null,
            Some(p) => Ans::Text(
                p.world_text("currentBuildingName")
                    .unwrap_or_else(|| "[invalid]".into()),
            ),
        },
        "%nt" => world_text(w, "randomTavernName"),
        "%fa" | "%fea" => world_text(w, "factionNPCAlly"),
        "%fae" | "%fe" => world_text(w, "factionNPCEnemy"),
        "%fnpc" => world_text(w, "factionNPC"),
        "%fpa" => world_text(w, "factionName"),
        "%fpc" => world_text(w, "factionPC"),
        "%fx1" | "%fx2" => {
            let id = if token == "%fx1" {
                id_faction1
            } else {
                id_faction2
            };
            if id == -1 {
                Ans::Null
            } else {
                Ans::of(faction(w, id).map(|f| f.name))
            }
        }
        "%fl1" => Ans::of(pl(w).and_then(|p| p.lord_name_for_faction(id_faction1, false))),
        "%fl2" => Ans::of(pl(w).and_then(|p| p.lord_name_for_faction(id_faction2, false))),
        "%ol1" => Ans::of(pl(w).and_then(|p| p.lord_name_for_faction(id_faction1, true))),
        "%lt1" => match pl(w) {
            None => Ans::Null,
            Some(p) => Ans::Text(ruler_title(p.faction(id_faction1).map_or(0, |f| f.ruler)).into()),
        },
        // UnityEngine.Random.Range(0, 5): the quest's dice, where a quest asks
        // UnityEngine.Random.Range(0, 5) on the quest's dice where a quest asks; the world draws only when it has the
        // fates (`oldLeaderFate?.(...)`), and draws its own engine roll for a window with no quest
        "%olf" => {
            let quest_asks = matches!(mcp, Mcp::Quest);
            match w.places() {
                None => Ans::Null,
                Some(p) if quest_asks => {
                    Ans::of(p.old_leader_fate(Some(&mut || q.draw("questMacros.getMacroValue"))))
                }
                Some(p) => Ans::of(p.old_leader_fate(None)),
            }
        }
        "%" => Ans::Text("%".into()),
        "%gii" => Ans::Text(w.gold_pieces().to_string()),
        "%map" => world_text(w, "locationRevealedByMapItem"),
        "%1com" => world_text(w, "talkPCGreetingOrFollowUpText"),
        "%hnr" => world_text(w, "talkHonoric"),
        "%fcn" => world_text(w, "talkLocationOfRegionalBuilding"),
        "%key" => match pl(w) {
            None => Ans::Null,
            Some(p) => match p.world_text("talkKeySubjectType").as_deref() {
                None => Ans::Null,
                Some("Building" | "Person" | "Thing" | "Organization") => {
                    Ans::of(p.world_text("talkKeySubject"))
                }
                Some("Work") => Ans::of(p.world_text("talkWorkString")),
                Some("QuestTopic") => Ans::of(
                    p.world_text("talkCurrentQuestionListItem")
                        .or_else(|| p.world_text("talkKeySubject")),
                ),
                Some(_) => Ans::Text(String::new()),
            },
        },
        "%loc" => match pl(w) {
            None => Ans::Null,
            Some(p) => match p.world_text("talkKeySubject") {
                None => Ans::Null,
                Some(subject) => {
                    if p.world_text("talkMarkLocationOnMap").is_some() {
                        p.mark_key_subject_location_on_map();
                    }
                    Ans::Text(subject)
                }
            },
        },
        "%cri" => world_text(w, "courtCrimeName"),
        "%pen" => world_text(w, "courtPenaltyText"),
        "%gtp" => world_text(w, "courtFine"),
        "%dip" => world_text(w, "courtDaysInPrison"),
        _ => return None,
    };
    Some(Ok(a))
}

/// `%cn2`: the region's first other city, "Daggerfall" where it has none.
fn other_city(p: &mut dyn Places, region: i32, table: &Region) -> String {
    let here = p.current_location_index();
    for (i, row) in table.rows.iter().enumerate() {
        let Some(row) = row else { continue };
        if i as i64 != i64::from(here) && row.location_type == 0 {
            return p.map_name(region, i).unwrap_or_else(|| "Daggerfall".into());
        }
    }
    "Daggerfall".into()
}

/// `%jok`: a TEXT.RSC joke with its own macros read through the table; a name that brings its own "the" drops it
/// after the joke's "the ".
fn joke(mcp: &mut Mcp, q: &mut Quest, w: &mut dyn World) -> QResult<Ans> {
    let Some(joke) = pl(w).and_then(|p| p.random_text(200)) else {
        return Ok(Ans::Null);
    };
    let re = compile!(r"%[a-zA-Z][a-zA-Z0-9]*");
    let the = compile!(r"(^|[^a-zA-Z])[tT][hH][eE] $");
    let mut out = String::new();
    let mut last = 0;
    for m in re.find_iter(&joke) {
        out.push_str(&joke[last..m.start()]);
        last = m.end();
        let tok = m.as_str();
        if tok == "%jok" || !is_handled(tok) {
            out.push_str(tok);
            continue;
        }
        let v = macro_value(tok, mcp, q, w, None)?;
        if v.starts_with(&format!("{tok}[")) {
            out.push_str(tok);
        } else if the.is_match(&joke[..m.start()]) {
            let lower = v.get(..4).map(str::to_ascii_lowercase);
            out.push_str(if lower.as_deref() == Some("the ") {
                &v[4..]
            } else {
                &v
            });
        } else {
            out.push_str(&v);
        }
    }
    out.push_str(&joke[last..]);
    Ok(Ans::Text(out))
}

/// `getMacroValue`: the error-shape ladder over one token. A NotImplemented answer asks the second source with the
/// same handler (a handler with no source falls to its own no-source arm).
fn macro_value(
    token: &str,
    mcp: &mut Mcp,
    q: &mut Quest,
    w: &mut dyn World,
    mcp2: Option<&mut dyn MacroSource>,
) -> QResult<String> {
    if NULL_HANDLERS.contains(&token) {
        return Ok(format!("{token}[unhandled]"));
    }
    let Some(try1) = handle(token, mcp, q, w) else {
        return Ok(format!("{token}[undefined]"));
    };
    match try1? {
        Ans::Text(t) => return Ok(t),
        Ans::Null => return Ok(format!("{token}[nullMCP]")),
        Ans::NotImpl => {}
    }
    let mut second = match mcp2 {
        Some(s) => Mcp::Ext(s),
        None => Mcp::Null,
    };
    match handle(token, &mut second, q, w) {
        Some(Ok(Ans::Text(t))) => Ok(t),
        Some(Err(e)) => Err(e),
        _ => Ok(format!("{token}[srcDataUnknown]")),
    }
}

/// `getContextValue`: one `%` token in the quest's context, the window's source (`external_mcp`) second.
pub fn context_value(token: &str, q: &mut Quest, w: &mut dyn World) -> QResult<String> {
    let mut ext = q.external_mcp.take();
    let v = macro_value(
        token,
        &mut Mcp::Quest,
        q,
        w,
        ext.as_deref_mut().map(|s| s as &mut dyn MacroSource),
    );
    q.external_mcp = ext;
    v
}

/// `getMacroValue` with a window's own source first and no quest's (`mcp` of `None`: no source at all).
pub fn source_value(
    token: &str,
    source: Option<&mut dyn MacroSource>,
    q: &mut Quest,
    w: &mut dyn World,
) -> QResult<String> {
    let mut mcp = match source {
        Some(s) => Mcp::Ext(s),
        None => Mcp::Null,
    };
    macro_value(token, &mut mcp, q, w, None)
}

// ---- the resources' macros ----

/// A resource's answer to a symbol macro (`expandMacro`), with what it latches on the quest. `None`: the resource does
/// not expand it; `Some(None)`: it expands to nothing (the token goes).
fn resource_macro(
    q: &mut Quest,
    name: &str,
    kind: i32,
    w: &mut dyn World,
) -> QResult<Option<Option<String>>> {
    let Some(ri) = q.resource_index(name) else {
        return Ok(None);
    };
    let mut nothing = NoPlaces;
    let r = q.resources[ri].clone();
    Ok(match &r.kind {
        ResourceKind::Place(p) => {
            q.last_place_referenced = Some(name.to_string());
            let places: &mut dyn Places = match w.places() {
                Some(p) => p,
                None => &mut nothing,
            };
            crate::bind::place_macro(p, kind, places)
        }
        ResourceKind::Person(p) => {
            q.last_resource_referenced = Some(name.to_string());
            if let Some(at) = dialog_place(q, p) {
                q.last_place_referenced = Some(at);
            }
            let places: &mut dyn Places = match w.places() {
                Some(p) => p,
                None => &mut nothing,
            };
            crate::bind::person_macro(q, &r, kind, places)
        }
        ResourceKind::Foe(f) => {
            q.last_resource_referenced = Some(name.to_string());
            match kind {
                NAME1 => Some(Some(f.type_name.clone())),
                DETAILS => Some(Some(f.display_name.clone())),
                _ => None,
            }
        }
        ResourceKind::Clock(c) => {
            if kind != DETAILS {
                return Ok(None);
            }
            let countdown = w.places().is_some_and(|p| p.show_clocks_as_countdown());
            let secs = if countdown {
                c.remaining_seconds
            } else {
                c.starting_seconds
            };
            Some(Some(js_num((secs as f64 / 86_400.0).ceil())))
        }
        ResourceKind::Item(it) => {
            if kind != NAME1 && kind != DETAILS {
                return Ok(None);
            }
            if it.is_gold {
                return Ok(Some(Some(it.gold.unwrap_or(0).to_string())));
            }
            let Some(minted) = &it.minted else {
                return Ok(None);
            };
            if !it.artifact && minted.parchment && it.quest_linked {
                if let Some(letter) = letter_name(q, r.used_message_id, w)? {
                    return Ok(Some(Some(letter)));
                }
            }
            minted.name.clone().filter(|n| !n.is_empty()).map(Some)
        }
    })
}

/// ResolveItemLongName's quest-letter arm: `Letter: ` and the last line of the item's `used` message.
fn letter_name(q: &mut Quest, used: i32, w: &mut dyn World) -> QResult<Option<String>> {
    if used < 0 {
        return Ok(None);
    }
    let Some(m) = q.message(used) else {
        return Ok(None);
    };
    let variant = m.variant_of(w.engine_roll());
    let tokens = m.variants.get(variant).cloned().unwrap_or_default();
    expand_letter_signoff(q, &tokens, w).map(Some)
}

fn reveal(q: &Quest, name: &str, w: &mut dyn World) {
    let kind = match q.resource(name).map(|r| &r.kind) {
        Some(ResourceKind::Place(_)) => 1,
        Some(ResourceKind::Person(_)) => 2,
        Some(ResourceKind::Item(_)) => 3,
        _ => return,
    };
    w.reveal_dialog(q.uid, name, kind);
}

/// `expandQuestMessage`: expands each token's macros in place; `reveal` opens the talk topic of each `_symbol_`
/// (popups and talk answers do).
pub fn expand_quest_message(
    q: &mut Quest,
    tokens: &mut [Token],
    reveal_links: bool,
    w: &mut dyn World,
) -> QResult<()> {
    for token in tokens.iter_mut() {
        if token.text.is_empty() {
            continue;
        }
        let mut words: Vec<String> = token.text.split(' ').map(str::to_string).collect();
        for word in words.iter_mut() {
            let Some(m) = get_macro(word) else { continue };
            if m.kind == CONTEXT {
                let v = context_value(&m.token, q, w)?;
                *word = word.replace(&m.token, &v);
                continue;
            }
            if q.resource(&m.symbol).is_none() {
                continue;
            }
            if let Some(v) = resource_macro(q, &m.symbol, m.kind, w)? {
                *word = word.replace(&m.token, v.as_deref().unwrap_or(""));
            }
            if reveal_links && m.kind == NAME1 {
                reveal(q, &m.symbol, w);
            }
        }
        token.text = words.join(" ");
    }
    Ok(())
}

/// `expandLetterSignoff`: names a quest letter after the last non-empty line of its message; a location macro there
/// reads `...`, and a `_symbol_` there always opens its talk topic.
pub fn expand_letter_signoff(
    q: &mut Quest,
    tokens: &[Token],
    w: &mut dyn World,
) -> QResult<String> {
    let mut signoff = String::new();
    let mut lines = 0;
    for token in tokens.iter().rev() {
        let mut words: Vec<String> = token.text.split(' ').map(str::to_string).collect();
        for word in words.iter_mut() {
            let Some(m) = get_macro(word) else { continue };
            match m.kind {
                CONTEXT => {
                    let v = context_value(&m.token, q, w)?;
                    *word = word.replace(&m.token, &v);
                }
                NAME2 | NAME3 | NAME4 => *word = "...".to_string(),
                _ => {
                    if q.resource(&m.symbol).is_none() {
                        continue;
                    }
                    if let Some(v) = resource_macro(q, &m.symbol, m.kind, w)? {
                        *word = word.replace(&m.token, v.as_deref().unwrap_or(""));
                    }
                    if m.kind == NAME1 {
                        reveal(q, &m.symbol, w);
                    }
                }
            }
        }
        let line = words.join(" ");
        if !line.is_empty() {
            signoff = format!("{} {signoff}", js_trim(&line));
            lines += 1;
        }
        if lines >= 1 {
            break;
        }
    }
    Ok(format!("{LETTER_PREFIX}{signoff}"))
}

/// `expandQuestString`: one `%` macro in a bare string.
pub fn expand_quest_string(q: &mut Quest, text: &str, w: &mut dyn World) -> QResult<String> {
    match get_macro(text) {
        Some(m) if m.kind == CONTEXT => {
            let v = context_value(&m.token, q, w)?;
            Ok(text.replace(&m.token, &v))
        }
        _ => Ok(text.to_string()),
    }
}

/// `getMessageResources`: the names of the resources a message's macros reference, in word order (repeats kept), of
/// the variant `u` (a uniform draw) picks; `None` where the quest has no such message.
pub fn message_resources(q: &Quest, message_id: i32, u: f64) -> Option<Vec<String>> {
    let m = q.message(message_id)?;
    let tokens = m.variants.get(m.variant_of(u))?;
    let mut out = Vec::new();
    for t in tokens.iter().filter(|t| !t.text.is_empty()) {
        for word in t.text.split(' ') {
            let symbol = get_macro(word).map(|m| m.symbol).unwrap_or_default();
            if let Some(r) = q.resource(&symbol) {
                out.push(r.symbol.name.clone());
            }
        }
    }
    Some(out)
}

/// The world with no places bound, for the resource macros' headless answers.
struct NoPlaces;

impl Places for NoPlaces {
    fn current_location(&self) -> Option<crate::bind::Location> {
        None
    }
    fn current_region_index(&self) -> i32 {
        -1
    }
    fn region(&self, _: i32) -> Option<Region> {
        None
    }
    fn location(&self, _: i32, _: usize) -> Option<crate::bind::Location> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_macro_takes_the_longest_prefix_and_keeps_punctuation() {
        let m = get_macro("(____home_),").unwrap();
        assert_eq!(
            (m.token.as_str(), m.kind, m.symbol.as_str()),
            ("____home_", NAME4, "home")
        );
        assert_eq!(get_macro("==guild_.").unwrap().kind, FACTION);
        assert_eq!(get_macro("=#bind_").unwrap().kind, BINDING);
        assert_eq!(get_macro("=thing_").unwrap().kind, DETAILS);
        let c = get_macro("%pcn's").unwrap();
        assert_eq!((c.token.as_str(), c.symbol.as_str()), ("%pcn", "pcn"));
        // no underscore inside: `_one_day_` is `_one_`
        assert_eq!(get_macro("_one_day_").unwrap().symbol, "one");
        assert!(get_macro("plain").is_none());
    }

    #[test]
    fn stats_source_rates_the_last_stat_read() {
        let mut s = StatsMacroSource::new(|stat| if stat == "luck" { 95 } else { 42 });
        assert_eq!(s.call("attributeRating"), Some(Some("pathetic".into())));
        assert_eq!(s.call("luck"), Some(Some("95".into())));
        assert_eq!(
            s.call("attributeRating"),
            Some(Some("divinely favored".into()))
        );
        assert_eq!(s.call("str"), Some(Some("42".into())));
        assert_eq!(
            s.call("attributeRating"),
            Some(Some("about average".into()))
        );
        assert_eq!(s.call("nope"), None);
    }

    #[test]
    fn calendar() {
        let d = date_from_seconds(CLASSIC_EPOCH_IN_SECONDS + 523_530.0 * 60.0);
        assert_eq!(date_string(d), "Middas the 4th of Morning Star");
        assert_eq!((d.year, d.hour, d.minute), (405.0, 13.0, 30.0));
        assert_eq!(legal_standing_word(0), "a common citizen");
        assert_eq!(legal_standing_word(-5), "undependable");
        assert_eq!(city_type(13), "Coven");
        assert_eq!(city_type(77), "77");
    }
}
