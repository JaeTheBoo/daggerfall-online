//! `src/systems/chapterAct.js`: the chapter sheet the page holds (each roll guild's chapter strength by region) and
//! the check before a hall's priced act: the price the act carries must be one the sheet allows.

use std::collections::HashMap;

use serde_json::{json, Value};

use dfo_events::board::chapter::{chapter_season_of, is_roll_faction};

use crate::js::{finite, safe_int};

/// The refusal while no sheet is held.
pub const SHEET_WAIT: &str = "sheet";
/// The refusal for an act whose seat is not placed.
pub const SEAT_UNPLACED: &str = "seat";
/// The price moved under the window.
pub const MOVED_TEXT: &str = "The prices here have changed. Open the window again.";
/// The hall is shut for the Season.
pub const SHUT_TEXT: &str = "The hall is shut this Season, by the watch's order.";

/// `src/net/npcChapterLaw.js` chapterPatronOf(p)?.id: a guild id `g` + ten of 0-9a-z, with a non-blank name.
pub fn chapter_patron_id(p: &Value) -> Option<String> {
    let id = p.get("id")?.as_str()?;
    let name = p.get("name")?.as_str()?;
    let id_ok =
        id.len() == 11 && id.starts_with('g') && id[1..].bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase());
    (id_ok && !crate::js::trim(name).is_empty()).then(|| id.to_string())
}

/// `chapterSheetWire(answer, rev)`: the account service's chapters as the sheet's wire, or None.
pub fn chapter_sheet_wire(answer: &Value, rev: &Value) -> Option<Value> {
    let rev = safe_int(Some(rev))?;
    if answer.get("error").and_then(Value::as_str) == Some("chapters-closed") {
        return Some(json!({ "rev": crate::js::jnum(rev), "closed": true, "dev": false, "rows": [] }));
    }
    let chapters = answer.get("chapters")?.as_array()?;
    let mut rows = Vec::new();
    for c in chapters {
        if safe_int(c.get("f")).is_none() || safe_int(c.get("region")).is_none() || finite(c.get("strength")).is_none()
        {
            continue;
        }
        let s = chapter_season_of(c);
        let patron = c.get("patron").and_then(chapter_patron_id);
        rows.push(json!([c["f"], c["region"], c["strength"], s.doctrine, patron, s.shut]));
    }
    Some(
        json!({ "rev": crate::js::jnum(rev), "closed": false, "dev": answer.get("dev") == Some(&Value::Bool(true)), "rows": rows }),
    )
}

/// A chapter as the sheet holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldChapter {
    pub strength: f64,
    pub doctrine: Option<String>,
    pub patron: Option<String>,
    pub shut: bool,
}

impl HeldChapter {
    /// The chapter as `chapterHallFactor` and `chapterHallShut` read it.
    pub fn as_value(&self) -> Value {
        json!({
            "strength": self.strength,
            "doctrine": self.doctrine,
            "patron": self.patron.as_ref().map(|id| json!({ "id": id })),
            "shut": self.shut,
        })
    }
}

/// The held sheet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChapterSheet {
    pub rev: f64,
    pub closed: bool,
    pub dev: bool,
    /// By `faction|region`.
    pub of: HashMap<String, HeldChapter>,
}

fn row_ok(r: &Value) -> bool {
    let Some(r) = r.as_array() else { return false };
    let opt_str = |v: &Value| v.is_null() || v.is_string();
    r.len() == 6
        && safe_int(r.first()).is_some()
        && safe_int(r.get(1)).is_some()
        && finite(r.get(2)).is_some()
        && opt_str(&r[3])
        && opt_str(&r[4])
        && r[5].is_boolean()
}

/// What `setChapterSheet(wire)` does with a wire.
#[derive(Debug, Clone, PartialEq)]
pub enum SheetRead {
    /// `null`: the sheet is forgotten.
    Forget,
    /// The sheet to hold.
    Hold(ChapterSheet),
    /// Refused: the held sheet stays.
    Refused,
}

/// `setChapterSheet(wire)`.
pub fn read_chapter_sheet(wire: &Value) -> SheetRead {
    if wire.is_null() {
        return SheetRead::Forget;
    }
    read_sheet(wire).map_or(SheetRead::Refused, SheetRead::Hold)
}

fn read_sheet(wire: &Value) -> Option<ChapterSheet> {
    let rows = wire.get("rows").and_then(Value::as_array)?;
    let rev = safe_int(wire.get("rev"))?;
    let closed = wire.get("closed").and_then(Value::as_bool)?;
    if !rows.iter().all(row_ok) {
        return None;
    }
    let mut of = HashMap::new();
    for r in rows {
        let key = format!("{}|{}", crate::js::js_string(&r[0]), crate::js::js_string(&r[1]));
        let ch = HeldChapter {
            strength: r[2].as_f64().unwrap_or(0.0),
            doctrine: r[3].as_str().map(String::from),
            patron: r[4].as_str().filter(|s| !s.is_empty()).map(String::from),
            shut: r[5].as_bool().unwrap_or(false),
        };
        of.insert(key, ch);
    }
    Some(ChapterSheet { rev, closed, dev: wire.get("dev") == Some(&Value::Bool(true)), of })
}

/// `hallFactionOfKey(g)`: a temple's divine or a guild's key, as its faction id.
pub fn hall_faction_of_key(g: &str) -> Option<i64> {
    if let Some((_, f)) = dfo_society::guilds::DIVINES.iter().find(|(d, _)| *d == g) {
        return Some(*f);
    }
    dfo_society::guilds::GUILDS.iter().find(|x| x.name == g).map(|x| x.faction_id)
}

/// Where the act is seated (`src/systems/actPlace.js` actPlaceOf): None for an act with no seat.
#[derive(Debug, Clone, PartialEq)]
pub enum ActPlace {
    /// The seat's reader found no place.
    Unplaced,
    /// The region and the building's faction id (None for none).
    At { region: Value, building_faction: Value },
}

/// `chapterFactorRefusal(a, service, { hall, guild })`: None when the act's price `f` is one the sheet allows.
/// `hall`: None for `undefined` (the building's faction), else the hall's faction. `guild`: None for `undefined`
/// (the chapter's patron's price also counts), Some(None) for `null`. `factor(chapter, service, guild)` is
/// `src/net/npcChapterLaw.js` chapterHallFactor.
pub fn chapter_factor_refusal(
    sheet: Option<&ChapterSheet>,
    place: Option<&ActPlace>,
    f: &Value,
    service: &str,
    hall: Option<&Value>,
    guild: Option<Option<&str>>,
    factor: impl Fn(Option<&Value>, &str, Option<&str>) -> f64,
) -> Option<String> {
    let place = place?;
    let ActPlace::At { region, building_faction } = place else { return Some(SEAT_UNPLACED.into()) };
    let regions = dfo_events::starfall::sites::REGION_NAMES.len() as f64;
    if !safe_int(Some(region)).is_some_and(|r| r >= 0.0 && r < regions) {
        return Some(SEAT_UNPLACED.into());
    }
    let Some(sheet) = sheet else { return Some(SHEET_WAIT.into()) };
    let faction = hall.unwrap_or(building_faction);
    let chapter = match faction.as_f64() {
        Some(fx) if !sheet.closed && is_roll_faction(fx) => {
            sheet.of.get(&format!("{}|{}", crate::js::js_string(faction), crate::js::js_string(region)))
        }
        _ => None,
    };
    if chapter.is_some_and(|c| c.shut) {
        return Some(SHUT_TEXT.into());
    }
    let cv = chapter.map(HeldChapter::as_value);
    let mut factors = vec![factor(cv.as_ref(), service, guild.flatten())];
    if guild.is_none() {
        if let Some(p) = chapter.and_then(|c| c.patron.as_deref()) {
            factors.push(factor(cv.as_ref(), service, Some(p)));
        }
    }
    if sheet.dev {
        factors.push(1.0);
    }
    let allowed = f.as_f64().is_some_and(|x| factors.contains(&x));
    (!allowed).then(|| MOVED_TEXT.into())
}
