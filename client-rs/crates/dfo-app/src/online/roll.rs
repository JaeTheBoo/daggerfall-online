//! The hall's roll on its bookshelf (worldModes.js openBookshelf's first book, world.js `chapterRoll`): the chapter
//! sheet read from the account service (`accountRoll.list`), the hall's chapter in the region stood in, and its title
//! and lines (npcChapterLaw.js chapterRollTitle, chapterRollLines) at the chapter roll's door.

use dfo_events::board::chapter::{hall_hidden, hall_poster_name, is_roll_faction};
use dfo_net::intent::NetWorld;
use serde_json::Value;

/// npcChapterLaw.js CHAPTER_BANDS: each band's name and the Strength it stands from.
const BANDS: [(&str, &str, f64); 4] = [
    ("failing", "Failing", 0.0),
    ("steady", "Steady", 20.0),
    ("thriving", "Thriving", 70.0),
    ("ascendant", "Ascendant", 90.0),
];

/// `chapterBandOf`: Steady's for a number that is none.
fn band_of(strength: Option<f64>) -> (&'static str, &'static str) {
    let Some(s) = strength.filter(|s| s.is_finite()) else { return (BANDS[1].0, BANDS[1].1) };
    let b = BANDS.iter().rev().find(|b| s >= b.2).unwrap_or(&BANDS[0]);
    (b.0, b.1)
}

/// `namesListed`: "a", "a and b", "a, b and c".
fn names_listed(n: &[String]) -> String {
    match n {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// `chapterRollTitle`: None for a hidden guild, no guild, no region.
pub fn roll_title(faction: f64, region: i64) -> Option<String> {
    if !is_roll_faction(faction) || hall_hidden(faction) {
        return None;
    }
    let r = dfo_assets::maps::REGION_NAMES.get(usize::try_from(region).ok()?)?;
    Some(format!("The Roll of the {}, {r}", hall_poster_name(faction)?))
}

/// `chapterRollLines`: the chapter's state, its Master, its council.
pub fn roll_lines(faction: f64, chapter: &Value) -> Vec<String> {
    let seats = dfo_netrest::side::chapter_sheet::chapter_roll_seats_of(chapter.get("seats"));
    let strength = chapter["strength"].as_f64().filter(|s| s.is_finite());
    let mut out = Vec::new();
    if let Some(s) = strength {
        let guild = hall_poster_name(faction).unwrap_or("guild");
        out.push(format!("The chapter of the {guild} here is {} (Strength {s}).", band_of(Some(s)).1));
    }
    let master = seats.iter().find(|s| s.0 == "master");
    let officers: Vec<String> = seats.iter().filter(|s| s.0 == "officer").map(|s| s.1.clone()).collect();
    out.push(match master {
        Some((_, n)) if band_of(strength).0 == "ascendant" => format!("High Master of the chapter: {n}."),
        Some((_, n)) => format!("Master of the chapter: {n}."),
        None => "The Master's chair stands empty.".into(),
    });
    out.push(match officers.is_empty() {
        true => "No council chair is held.".into(),
        false => format!("Its council: {}.", names_listed(&officers)),
    });
    out
}

/// The sheet's answer: the roll opened at its door, or the shelf's refusal said.
// shortcut: the Season's lines (chapterSeasonLines) and the shelf's other books are not shown; upgrade with the
// book reader and the residents' names.
pub fn open_roll(world: &mut NetWorld, faction: f64, region: i64, answer: Option<&Value>, now: f64) {
    let mut sheet = dfo_netrest::side::chapter_sheet::ChapterSheet::new();
    sheet.refresh(now);
    sheet.answer(answer);
    let (chapter, _) = sheet.chapter_of(faction, region as f64, now);
    let (Some(title), Some(c)) = (roll_title(faction, region), chapter) else {
        world.notice("The shelf holds no roll of this hall.");
        return;
    };
    let rows = std::iter::once(title).chain(roll_lines(faction, &c)).collect();
    if let Some(p) = world.player_mut() {
        p.door_rows = rows;
    }
    world.set_door(Some(crate::screens::mounted::doors::CHAPTER_ROLL_DOOR.into()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_roll_names_its_master_and_council() {
        let c = json!({ "strength": 92, "seats": [
            { "seat": "master", "name": "Ada" }, { "seat": "officer", "name": "Bo" }, { "seat": "officer", "name": "Cy" }
        ] });
        let l = roll_lines(40.0, &c);
        assert_eq!(l[1], "High Master of the chapter: Ada.");
        assert_eq!(l[2], "Its council: Bo and Cy.");
        assert_eq!(roll_lines(40.0, &json!({}))[0], "The Master's chair stands empty.");
        assert!(roll_title(40.0, 17).is_some_and(|t| t.starts_with("The Roll of the ")));
        assert_eq!(roll_title(40.0, 900), None);
    }
}
