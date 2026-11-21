//! A guild chapter's Chronicle line (src/net/npcChapterLaw.js `chapterChronicleLine`, with the `chapterSeasonLine`
//! and `chapterPatronLine` it hands Season and patron rows to): the line the Hall of Records' chapters section says.
//! The factions' tables are dfo-events `board::chapter`'s; the Season's name and the Chronicle's when are dfo-seats'.
//! A row is the service's JSON `{ kind, faction, week, name, data }`.

use dfo_events::board::chapter::{hall_hidden, hall_poster_name, is_roll_faction};
use dfo_items::js::{gt, slice_units, template_string, trim, truthy};
use dfo_seats::seat_law::{chronicle_when, seat_season_name};
use serde_json::Value;

/// `GUILD_NAME_MAX` (src/net/guild/guildLaw.js): a guild name's most UTF-16 units.
const GUILD_NAME_MAX: usize = 32;

/// `isRollFaction` over a JSON value: a number among the Roll's factions.
fn roll_faction(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|f| is_roll_faction(*f))
}

/// The faction a public line may name: a Roll faction that keeps no hidden hall.
fn shown_faction(row: &Value) -> Option<f64> {
    roll_faction(row.get("faction")).filter(|f| !hall_hidden(*f))
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
}

/// The row's Season, named (`seatSeasonName(row.data.season)`).
fn season_name(row: &Value) -> Option<String> {
    safe_int(row.get("data").and_then(|d| d.get("season"))).and_then(seat_season_name)
}

/// `typeof v === 'string' && v`.
fn text(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// `rivalWords`: "the Thieves Guild", or for a hidden guild "its rival in the shadows".
fn rival_words(v: Option<&Value>) -> String {
    match roll_faction(v).filter(|f| !hall_hidden(*f)) {
        Some(f) => format!("the {}", hall_poster_name(f).unwrap_or_default()),
        None => "its rival in the shadows".into(),
    }
}

/// `DOCTRINE_WORDS`, for a doctrine `chapterDoctrineOk` takes.
fn doctrine_words(v: Option<&Value>) -> Option<&'static str> {
    match v.and_then(Value::as_str)? {
        "training" => Some("cheaper training"),
        "shelf" => Some("a deeper shelf"),
        "writs" => Some("more writs"),
        _ => None,
    }
}

/// `chapterSeasonLine`: a Season's 'season' row (the Master who held the chair) or 'event' row in words, or None.
pub fn chapter_season_line(row: &Value) -> Option<String> {
    let guild = format!("the {}", hall_poster_name(shown_faction(row)?)?);
    let season = season_name(row)?;
    if row.get("kind").and_then(Value::as_str) == Some("season") {
        let who = text(row.get("name")).unwrap_or("A member since gone");
        return Some(format!("Through {season}, {who} held the Master's chair of {guild}."));
    }
    let d = row.get("data")?;
    let at = |k: &str| d.get(k);
    let did = match at("event").and_then(Value::as_str) {
        Some("decline") if gt(at("fell"), Some(&Value::from(0))) => {
            format!("{guild}'s decline cost it {} Strength", template_string(at("fell")))
        }
        Some("decline") => format!("{guild} held against its decline"),
        Some("crackdown") if truthy(at("shut")) => {
            format!("a crackdown shut the halls of {guild} for the Season after")
        }
        Some("crackdown") => format!("{guild} weathered a crackdown"),
        Some("rivalry") => {
            let rival = rival_words(at("rival"));
            match at("won").and_then(Value::as_bool) {
                Some(true) => format!("{guild} won its rivalry with {rival}"),
                Some(false) => format!("{guild} lost its rivalry with {rival}"),
                None => format!("{guild}'s rivalry with {rival} ended even"),
            }
        }
        Some("ascendancy") => format!("{guild} stood ascendant"),
        Some("schism") => match doctrine_words(at("doctrine")) {
            Some(w) => format!("{guild}'s schism ended, and it holds to {w} for the Season after"),
            None => format!("{guild}'s schism ended with neither side carried"),
        },
        Some("succession") if safe_int(at("heir")).is_some() => format!("{guild}'s hall took a new head"),
        _ => return None,
    };
    Some(format!("At the end of {season}, {did}."))
}

/// `chapterPatronLine`: "For the Season of Morning Star, the Silver Hand took the patronage of the Fighters Guild."
pub fn chapter_patron_line(row: &Value) -> Option<String> {
    if row.get("kind").and_then(Value::as_str) != Some("patron") {
        return None;
    }
    let poster = hall_poster_name(shown_faction(row)?)?;
    let season = season_name(row)?;
    let name = row.get("data").and_then(|d| d.get("name")).and_then(Value::as_str).unwrap_or("");
    let name = slice_units(trim(name), GUILD_NAME_MAX);
    if name.is_empty() {
        return None;
    }
    Some(format!("For {season}, {name} took the patronage of the {poster}."))
}

/// `SEAT_WORDS[s]`.
fn seat_words(v: Option<&Value>) -> Option<&'static str> {
    match v.and_then(Value::as_str)? {
        "master" => Some("the Master's chair"),
        "officer" => Some("a council chair"),
        _ => None,
    }
}

/// `chapterChronicleLine(row, zero)`: a chapter's Chronicle row in words - a seat taken, risen to, given up or lost, a
/// Season's line or its patron - or None for a row it has no words for and a hidden guild's. `zero` the week Season 0
/// began, or None.
pub fn chapter_chronicle_line(row: &Value, zero: Option<f64>) -> Option<String> {
    match row.get("kind").and_then(Value::as_str) {
        Some("event" | "season") => return chapter_season_line(row),
        Some("patron") => return chapter_patron_line(row),
        Some("seat") => {}
        _ => return None,
    }
    let guild = format!("the {}", hall_poster_name(shown_faction(row)?)?);
    let data = row.get("data");
    // `row.data.from ?? null`: an absent key reads as null
    let from = data.and_then(|d| d.get("from")).filter(|v| !v.is_null());
    let to = data.and_then(|d| d.get("to")).filter(|v| !v.is_null());
    let is = |v: Option<&Value>, s: &str| v.and_then(Value::as_str) == Some(s);
    let did = if let (false, Some(w)) = (truthy(from), seat_words(to)) {
        format!("took {w} of {guild}")
    } else if is(from, "officer") && is(to, "master") {
        format!("rose to the Master's chair of {guild}")
    } else if is(from, "master") && is(to, "officer") {
        format!("gave the Master's chair of {guild} up, and kept a council chair")
    } else if let (Some(w), false) = (seat_words(from), truthy(to)) {
        format!("lost {w} of {guild}")
    } else {
        return None;
    };
    let who = text(row.get("name")).unwrap_or("A member since gone");
    let when = safe_int(row.get("week")).map(|w| format!("{}, ", chronicle_when(w, zero))).unwrap_or_default();
    Some(format!("{when}{who} {did}."))
}
