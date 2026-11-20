//! A guild chapter's Season in words (`src/net/chapterEvents.js`, with the parts of `src/net/npcChapterLaw.js` it
//! reads): the sheet's and the notice board's lines, the choices a member may back and the line a backing says.

use serde_json::Value;

use crate::js::is_safe_integer;

/// `CHAPTER_CANDIDATE_SALT`: the candidates' own salt.
pub const CHAPTER_CANDIDATE_SALT: u32 = 0xca7d;
/// `SUCCESSION_CANDIDATES`: a Succession's candidates.
pub const SUCCESSION_CANDIDATES: usize = 3;

/// The guilds that are one guild each, the Divines' temples and the knightly orders, by faction id
/// (`systems/guild/guildFactions.js`), with each hall's name on its writs (`hallPosterName`).
const HALLS: [(f64, &str); 22] = [
    (41.0, "Fighters Guild"),
    (40.0, "Mages Guild"),
    (42.0, "Thieves Guild"),
    (108.0, "Dark Brotherhood"),
    (26.0, "Temple of Akatosh"),
    (21.0, "Temple of Arkay"),
    (29.0, "Temple of Dibella"),
    (27.0, "Temple of Julianos"),
    (35.0, "Temple of Kynareth"),
    (24.0, "Temple of Mara"),
    (33.0, "Temple of Stendarr"),
    (22.0, "Temple of Zenithar"),
    (411.0, "Host of the Horn"),
    (368.0, "Knights of the Dragon"),
    (410.0, "Knights of the Flame"),
    (417.0, "Knights of the Hawk"),
    (413.0, "Knights of the Owl"),
    (409.0, "Knights of the Rose"),
    (415.0, "Knights of the Wheel"),
    (408.0, "Order of the Candle"),
    (414.0, "Order of the Raven"),
    (416.0, "Order of the Scarab"),
];
/// The Thieves Guild's and the Dark Brotherhood's factions: their halls are kept from strangers.
const HIDDEN_HALL_FACTIONS: [f64; 2] = [42.0, 108.0];
const EVENTS: [&str; 5] = ["calm", "schism", "succession", "crackdown", "rivalry"];

/// `isRollFaction`: one of the twenty-two guild factions the Roll keeps.
pub fn is_roll_faction(id: f64) -> bool {
    HALLS.iter().any(|(f, _)| *f == id)
}

/// `hallHidden`.
pub fn hall_hidden(faction: f64) -> bool {
    HIDDEN_HALL_FACTIONS.contains(&faction)
}

/// `hallPosterName`: a chapter's name on its writs, none for no guild faction.
pub fn hall_poster_name(faction: f64) -> Option<&'static str> {
    HALLS.iter().find(|(f, _)| *f == faction).map(|(_, n)| *n)
}

/// `chapterDoctrineWords`: a doctrine in words, none for no doctrine.
pub fn chapter_doctrine_words(d: &str) -> Option<&'static str> {
    match d {
        "training" => Some("cheaper training"),
        "shelf" => Some("a deeper shelf"),
        "writs" => Some("more writs"),
        _ => None,
    }
}

/// `chapterTitleKey`.
pub fn chapter_title_key(faction: f64, region: f64) -> f64 {
    faction * 100.0 + region
}

/// A chapter's Season as the sheet or the board says it (`chapterSeasonOf`): each part checked, anything else none.
#[derive(Debug, Clone, PartialEq)]
pub struct ChapterSeason {
    pub event: Option<String>,
    pub season: Option<f64>,
    pub rival: Option<f64>,
    pub shut: bool,
    pub doctrine: Option<String>,
    pub sides: Option<[String; 2]>,
    pub heir: Option<f64>,
}

fn doctrine_of(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str).filter(|d| chapter_doctrine_words(d).is_some()).map(String::from)
}

/// `chapterSeasonOf(c)`.
pub fn chapter_season_of(c: &Value) -> ChapterSeason {
    let event = c.get("event").and_then(Value::as_str).filter(|e| EVENTS.contains(e)).map(String::from);
    let ev = event.as_deref();
    let num = |k: &str| c.get(k).and_then(Value::as_f64);
    let sides = match (ev, c.get("sides").and_then(Value::as_array)) {
        (Some("schism"), Some(s)) if s.len() == 2 => match (doctrine_of(s.first()), doctrine_of(s.get(1))) {
            (Some(a), Some(b)) => Some([a, b]),
            _ => None,
        },
        _ => None,
    };
    let heir = num("heir")
        .filter(|h| ev == Some("succession") && is_safe_integer(*h) && *h >= 0.0 && *h < SUCCESSION_CANDIDATES as f64);
    ChapterSeason {
        season: num("season").filter(|s| is_safe_integer(*s) && *s >= 0.0),
        rival: num("rival").filter(|r| ev == Some("rivalry") && is_roll_faction(*r)),
        shut: c.get("shut") == Some(&Value::Bool(true)),
        doctrine: doctrine_of(c.get("doctrine")),
        sides,
        heir,
        event,
    }
}

/// The names the region's bank gives a resident (`systems/livingWorld/census.js` residentName over
/// `characters/nameHelper.js`): the name data is the living world's, so the host hands it in.
pub trait ResidentNames {
    /// The full name drawn on `seed` from `region`'s name bank, of the gender given.
    fn resident_name(&self, seed: u32, region: f64, female: bool) -> String;
}

/// `gateHash(...ns)` (`net/gate/gateLaw.js`): FNV-style mixing of each number's `>>> 0`.
fn gate_hash(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &n in ns {
        h ^= crate::js::to_uint32(n);
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}

/// `chapterCandidateName(season, faction, region, index)`: a Schism's side or a Succession's candidate, by name.
pub fn chapter_candidate_name(names: &dyn ResidentNames, season: f64, faction: f64, region: f64, index: f64) -> String {
    let h = gate_hash(&[f64::from(CHAPTER_CANDIDATE_SALT), season, chapter_title_key(faction, region), index]);
    names.resident_name(h, region, (h >> 16) & 1 == 1)
}

/// A rival named: the guild, or a hidden one's words, or none known.
fn rival_of(f: Option<f64>) -> String {
    match f {
        None => "a rival chapter".into(),
        Some(f) if is_roll_faction(f) && !hall_hidden(f) => format!("the {}", hall_poster_name(f).unwrap_or("")),
        Some(_) => "a rival in the shadows".into(),
    }
}

fn listed(n: &[String]) -> String {
    match n.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => n.join(""),
    }
}

/// `chapterSeasonLines(faction, region, c)`: the event's line, the doctrine holding, its halls shut; none for Calm.
pub fn chapter_season_lines(names: &dyn ResidentNames, faction: f64, region: f64, c: &Value) -> Vec<String> {
    let s = chapter_season_of(c);
    let name = |i: usize| s.season.map(|season| chapter_candidate_name(names, season, faction, region, i as f64));
    let words = |d: &str| chapter_doctrine_words(d).unwrap_or("");
    let mut out = Vec::new();
    match s.event.as_deref() {
        Some("schism") => out.push(match (&s.sides, name(0), name(1)) {
            (Some([da, db]), Some(a), Some(b)) => {
                format!("The chapter is split this Season: {a} stands for {}, {b} for {}.", words(da), words(db))
            }
            _ => "The chapter is split this Season.".into(),
        }),
        Some("succession") => {
            let names: Vec<Option<String>> = (0..SUCCESSION_CANDIDATES).map(name).collect();
            let heir = s.heir.and_then(|h| names.get(h as usize).cloned().flatten());
            out.push(match heir {
                Some(h) => format!("{h} is the hall's new head."),
                None => match names.iter().cloned().collect::<Option<Vec<String>>>() {
                    Some(all) => format!("The hall's head steps down this Season: {} stand to follow.", listed(&all)),
                    None => "The hall's head steps down this Season.".into(),
                },
            });
        }
        Some("crackdown") => {
            out.push("The watch hunts the chapter this Season: its members' own writs earn half again Merit.".into())
        }
        Some("rivalry") => out.push(format!("The chapter races {} for Merit this Season.", rival_of(s.rival))),
        _ => {}
    }
    if let Some(d) = &s.doctrine {
        out.push(format!("The chapter holds to {} this Season.", words(d)));
    }
    if s.shut {
        out.push("The chapter's halls are shut this Season, by the watch's order.".into());
    }
    out
}

/// One choice a member may back: its side and its label.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct BackChoice {
    pub side: usize,
    pub label: String,
}

/// `chapterBackChoices(faction, region, c)`: a Schism's two, a Succession's three until its heir is named; none else.
pub fn chapter_back_choices(names: &dyn ResidentNames, faction: f64, region: f64, c: &Value) -> Vec<BackChoice> {
    let s = chapter_season_of(c);
    let Some(season) = s.season else { return Vec::new() };
    let name = |i: usize| chapter_candidate_name(names, season, faction, region, i as f64);
    match (s.event.as_deref(), &s.sides) {
        (Some("schism"), Some(sides)) => sides
            .iter()
            .enumerate()
            .map(|(side, d)| BackChoice {
                side,
                label: format!("{}, for {}", name(side), chapter_doctrine_words(d).unwrap_or("")),
            })
            .collect(),
        (Some("succession"), _) if s.heir.is_none() => {
            (0..SUCCESSION_CANDIDATES).map(|side| BackChoice { side, label: name(side) }).collect()
        }
        _ => Vec::new(),
    }
}

/// `chapterBackedLine(faction, region, c, side)`: what a backing says once it lands; none for a choice that is none.
pub fn chapter_backed_line(
    names: &dyn ResidentNames,
    faction: f64,
    region: f64,
    c: &Value,
    side: f64,
) -> Option<String> {
    let choice = chapter_back_choices(names, faction, region, c).into_iter().find(|x| x.side as f64 == side)?;
    Some(if chapter_season_of(c).event.as_deref() == Some("schism") {
        format!("You back {}.", choice.label)
    } else {
        format!("You name {} to follow as the hall's head.", choice.label)
    })
}
