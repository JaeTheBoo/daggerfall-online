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

/// npcChapterLaw.js chapterHallFactor for the maker (`spells`): the chapter's band price, 1 with no chapter.
// shortcut: a patron's members' price (chapterPatronMember) is not read; upgrade when the client knows its guild id
pub fn hall_factor(faction: f64, region: i64, answer: Option<&Value>, now: f64) -> f64 {
    let mut sheet = dfo_netrest::side::chapter_sheet::ChapterSheet::new();
    sheet.refresh(now);
    sheet.answer(answer);
    match sheet.chapter_of(faction, region as f64, now).0 {
        Some(c) => band_price(c["strength"].as_f64()),
        None => 1.0,
    }
}

/// `chapterPriceFactor`.
fn band_price(strength: Option<f64>) -> f64 {
    match band_of(strength).0 {
        "failing" => 1.25,
        "thriving" => 0.9,
        "ascendant" => 0.8,
        _ => 1.0,
    }
}

/// The maker's rows (`MAKER_ROWS`: the price factor, the hall's word, the spells made), while its door stands.
pub fn maker_rows(world: &mut NetWorld, factor: f64, hall: &str, made: u32) {
    let at =
        world.player_mut().filter(|p| p.door.as_deref() == Some(crate::screens::mounted::widgets::SPELLMAKER_DOOR));
    if let Some(p) = at {
        p.door_rows = vec![factor.to_string(), hall.to_string(), made.to_string()];
    }
}

/// A spell made: the count on the maker's rows moves, which the window reads as its inscribed box.
pub fn maker_made(world: &mut NetWorld, made: u32) {
    if let Some(r) = world.player_mut().and_then(|p| p.door_rows.get_mut(2)) {
        *r = made.to_string();
    }
}

/// chapterEvents.js's candidates' names: the census's residentName on the region's bank.
struct Names;

impl dfo_events::board::chapter::ResidentNames for Names {
    fn resident_name(&self, seed: u32, region: f64, female: bool) -> String {
        use dfo_society::lw_census::CensusWorld;
        let census = crate::hosts::living::AppCensus;
        let bank = census.name_bank_of_area(region);
        dfo_society::lw_census::resident_name(&census, f64::from(seed), bank, i32::from(female))
    }
}

/// The save's `guildMemberships` as the rules read them (`activeMemberships`: the mortal's book of a split one).
// shortcut: a vampire's own book is not chosen; upgrade when the client reads the curse.
pub fn memberships(v: Option<&Value>) -> dfo_society::guilds::Memberships {
    let v = v.map(|v| v.get("mortal").unwrap_or(v));
    let rows = v.and_then(Value::as_object).into_iter().flatten();
    rows.filter_map(|(k, m)| {
        let m = dfo_society::guilds::Membership {
            guild: m["guild"].as_str()?.to_string(),
            rank: m["rank"].as_i64().unwrap_or(0),
            last_rank_change: m["lastRankChange"].as_f64().unwrap_or(f64::NAN),
            probation: m["probation"].as_bool().unwrap_or(false),
        };
        Some((k.parse().ok()?, m))
    })
    .collect()
}

/// worldModes.js openBookshelf's gate: the refusal's words for a shelf the character may not read (bookshelfAccess).
pub fn refusal(
    building_type: f64,
    guild: Option<&dfo_society::guilds::GuildDef>,
    members: Option<&Value>,
) -> Option<&'static str> {
    let books = memberships(members);
    let can = guild
        .map(|g| dfo_society::guild_services::can_access_library(g, dfo_society::guilds::membership_of(&books, g)));
    dfo_sysa::bookshelf::bookshelf_access(building_type, can)
}

/// The sheet's answer: the roll opened at its door (a refused reader's words under it), or the shelf's words said.
pub fn open_roll(
    world: &mut NetWorld,
    faction: f64,
    region: i64,
    refused: Option<&str>,
    answer: Option<&Value>,
    now: f64,
) {
    let mut sheet = dfo_netrest::side::chapter_sheet::ChapterSheet::new();
    sheet.refresh(now);
    sheet.answer(answer);
    let (chapter, _) = sheet.chapter_of(faction, region as f64, now);
    let (Some(title), Some(c)) = (roll_title(faction, region), chapter) else {
        world.notice(refused.unwrap_or("The shelf holds no roll of this hall."));
        return;
    };
    let season = dfo_events::board::chapter::chapter_season_lines(&Names, faction, region as f64, &c);
    let rows =
        std::iter::once(title).chain(roll_lines(faction, &c)).chain(season).chain(refused.map(String::from)).collect();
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
        let hall = dfo_sysa::building_locks::types::GUILD_HALL;
        let mages = dfo_society::guilds::create_guild_for_group(dfo_society::guilds::GUILD_GROUP_MAGES_GUILD, 40, None);
        assert!(refusal(hall, mages.as_ref(), None).is_some(), "a stranger reads the roll alone");
        let member = json!({ "1": { "guild": "MagesGuild", "rank": 5 } });
        let g = mages.map(|g| g.guild_group).unwrap_or(0);
        let member = json!({ g.to_string(): member["1"].clone() });
        assert_eq!(refusal(hall, mages.as_ref(), Some(&member)), None);
    }
}
