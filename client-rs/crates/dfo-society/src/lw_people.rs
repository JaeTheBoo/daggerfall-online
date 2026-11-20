//! The people who know you (`src/systems/livingWorld/people.js`): the character's regards as a page of the chronicle.
//! Nothing new is saved: a resident's id names their town, roll, slot and generation, and the census mints them
//! again (`resident_of_id`). Also the talk panel's regard badge.

use crate::lw_census::{mint_resident, traveller_roster, CensusWorld, LwTown, MintAt, Resident, Roster};
use crate::lw_companies::{company_of_place, named_in};
use crate::lw_lives::place_key_of;
use crate::regard::{regard_standing, ENEMY_AT, FRIEND_AT, HOSTILE_AT, REGARD_MAX};
use dfo_sheet::js::{number_to_string, round};
use std::collections::HashMap;

/// The most of each standing the page shows.
pub const PEOPLE_MAX: usize = 60;
/// Each standing's name on the talk panel's badge.
pub const STANDING_NAMES: [(&str, &str); 4] =
    [("friend", "Friend"), ("neutral", "Known"), ("enemy", "Enemy"), ("hostile", "Hostile")];

/// An id read as `RESIDENT_ID` reads it (`^L(\d+)\.([tw]?)(\d+)(?:~(\d+))?$`): map id, roll, slot, generation.
pub fn parse_resident_id(id: &str) -> Option<(f64, char, f64, Option<f64>)> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let rest = id.strip_prefix('L')?;
    let (map, rest) = rest.split_once('.')?;
    let (roll, rest) = match rest.chars().next() {
        Some(c @ ('t' | 'w')) => (c, &rest[1..]),
        _ => ('h', rest),
    };
    let (slot, gen) = match rest.split_once('~') {
        Some((s, g)) => (s, Some(g)),
        None => (rest, None),
    };
    if !digits(map) || !digits(slot) || gen.is_some_and(|g| !digits(g)) {
        return None;
    }
    let num = |s: &str| dfo_sheet::js::string_to_number(s);
    Some((num(map), roll, num(slot), gen.map(num)))
}

/// `residentOfId(id, townOf)`: the resident an id names, minted again from their town; none for an id that is not a
/// resident's, or of a town not known.
pub fn resident_of_id(world: &dyn CensusWorld, id: &str, town_of: &dyn Fn(f64) -> Option<LwTown>) -> Option<Resident> {
    let (map, roll, slot, gen) = parse_resident_id(id)?;
    let town = town_of(map)?;
    let job = if roll == 'w' { "guard" } else { "resident" };
    Some(mint_resident(world, &town, roll, slot, job, MintAt { gen, ..MintAt::default() }))
}

/// One known person on the page.
#[derive(Clone, Debug, PartialEq)]
pub struct PersonRow {
    pub id: String,
    pub name: String,
    pub town: String,
    pub standing: &'static str,
    pub regard: f64,
    pub days: f64,
    pub fate: Option<&'static str>,
    pub words: String,
    pub company: String,
}

/// A company on the page: its name, its town and its known members by name.
#[derive(Clone, Debug, PartialEq)]
pub struct PageCompany {
    pub name: String,
    pub town: String,
    pub members: Vec<String>,
}

/// The page: friends, enemies, the known, and the companies the known walk with.
#[derive(Clone, Debug, PartialEq)]
pub struct PeoplePage {
    pub friends: Vec<PersonRow>,
    pub enemies: Vec<PersonRow>,
    pub known: Vec<PersonRow>,
    pub companies: Vec<PageCompany>,
}

/// What the page reads of the character's regards: each entry's id and the day last seen, the regard on a day, and
/// the hand deaths (`died`, then `slain`) as `<place>@<cycle>` and the name the one taken bore.
pub struct Known<'a> {
    pub entries: &'a [(String, f64)],
    pub regard: &'a dyn Fn(&str, f64) -> f64,
    pub died: &'a [(String, String)],
    pub slain: &'a [(String, String)],
}

/// `peoplePage(rel, day, townOf)`.
pub fn people_page(
    world: &dyn CensusWorld,
    rel: &Known,
    day: f64,
    town_of: &dyn Fn(f64) -> Option<LwTown>,
) -> PeoplePage {
    let mut rosters: HashMap<u32, Roster> = HashMap::new();
    let mut fates: HashMap<String, &'static str> = HashMap::new();
    for (kind, list) in [("died", rel.died), ("slain", rel.slain)] {
        for (key, who) in list {
            if who.is_empty() {
                continue;
            }
            // `key.slice(0, key.lastIndexOf('@'))`: a key with no `@` loses its last character
            let cut = match key.rfind('@') {
                Some(i) => &key[..i],
                None => key.char_indices().last().map_or("", |(i, _)| &key[..i]),
            };
            fates.insert(format!("{cut}|{who}"), kind);
        }
    }
    let mut rows = Vec::new();
    for (id, seen) in rel.entries {
        let Some(res) = resident_of_id(world, id, town_of) else { continue };
        let r = (rel.regard)(id, day);
        let town = town_of(f64::from(res.town));
        let company = match (&town, res.roll) {
            (Some(t), 't') => {
                let roster = rosters.entry(res.town).or_insert_with(|| traveller_roster(world, t));
                roster
                    .list
                    .iter()
                    .find(|p| p.slot == res.slot)
                    .and_then(|p| company_of_place(p, roster))
                    .map(|c| named_in(&c, t.name.as_deref().unwrap_or("")).name)
                    .unwrap_or_default()
            }
            _ => String::new(),
        };
        let mut row = PersonRow {
            id: id.clone(),
            name: res.name.clone(),
            town: town.and_then(|t| t.name).unwrap_or_default(),
            standing: regard_standing(r),
            regard: round(r),
            days: dfo_sheet::js::max(0.0, day - seen),
            fate: fates.get(&format!("{}|{}", place_key_of(&res.id), res.name)).copied(),
            words: String::new(),
            company,
        };
        row.words = person_words(row.fate, row.standing, row.days);
        rows.push(row);
    }
    use crate::town_js::{order, text_order};
    let mut friends: Vec<PersonRow> = rows.iter().filter(|p| p.standing == "friend").cloned().collect();
    dfo_js::sort_by(&mut friends, |a, b| (order(b.regard - a.regard).then(order(a.days - b.days))) as i8 as f64);
    let mut enemies: Vec<PersonRow> =
        rows.iter().filter(|p| p.standing == "enemy" || p.standing == "hostile").cloned().collect();
    dfo_js::sort_by(&mut enemies, |a, b| (order(a.regard - b.regard).then(order(a.days - b.days))) as i8 as f64);
    let mut known: Vec<PersonRow> = rows.iter().filter(|p| p.standing == "neutral").cloned().collect();
    // the JS answers 1 for two equal names (no tie): a stable sort keeps them as given, as V8's does here
    dfo_js::sort_by(&mut known, |a, b| (order(a.days - b.days).then(text_order(&a.name, &b.name))) as i8 as f64);
    let mut companies: Vec<PageCompany> = Vec::new();
    for p in friends.iter().chain(&enemies).chain(&known) {
        if p.company.is_empty() {
            continue;
        }
        match companies.iter_mut().find(|c| c.name == p.company && c.town == p.town) {
            Some(c) => c.members.push(p.name.clone()),
            None => companies.push(PageCompany {
                name: p.company.clone(),
                town: p.town.clone(),
                members: vec![p.name.clone()],
            }),
        }
    }
    friends.truncate(PEOPLE_MAX);
    enemies.truncate(PEOPLE_MAX);
    known.truncate(PEOPLE_MAX);
    PeoplePage { friends, enemies, known, companies }
}

/// `personWords(p)`: their fate, else what their standing means to the player, and when they were last seen.
pub fn person_words(fate: Option<&str>, standing: &str, days: f64) -> String {
    match fate {
        Some("slain") => return "Slain by your hand.".into(),
        Some("died") => return "Fell fighting at your side.".into(),
        _ => {}
    }
    let said = match standing {
        "friend" => "A friend.",
        "hostile" => "Hostile. They mean you harm.",
        "enemy" => "An enemy. They will not speak to you.",
        _ => "Knows you.",
    };
    let seen = if days == 0.0 {
        "Seen today.".to_string()
    } else if days == 1.0 {
        "Last seen yesterday.".to_string()
    } else {
        format!("Last seen {} days ago.", number_to_string(days))
    };
    format!("{said} {seen}")
}

/// The talk panel's regard badge.
#[derive(Clone, Debug, PartialEq)]
pub struct RegardBadge {
    pub standing: &'static str,
    pub label: &'static str,
    pub value: String,
    pub share: f64,
    pub words: String,
}

/// `regardBadge(card)`: the badge for a resident spoken with (`regard`, `standing` the town's answer); none for a
/// regard that is not a finite number.
pub fn regard_badge(regard: f64, standing: &str) -> Option<RegardBadge> {
    if !regard.is_finite() {
        return None;
    }
    let r = regard.trunc() + 0.0;
    let standing = STANDING_NAMES.iter().find(|(k, _)| *k == standing).map_or_else(|| regard_standing(r), |(k, _)| *k);
    let label = STANDING_NAMES.iter().find(|(k, _)| *k == standing).map_or("", |(_, l)| *l);
    let sign = if r > 0.0 { "+" } else { "" };
    let rs = number_to_string(r);
    let n = number_to_string;
    let words = format!(
        "How they regard you: {sign}{rs}, from -{max} to +{max}. A friend from +{friend}; an enemy from {enemy}, who will not speak to you; hostile from {hostile}. {rest}",
        max = n(REGARD_MAX),
        friend = n(FRIEND_AT),
        enemy = n(ENEMY_AT),
        hostile = n(HOSTILE_AT),
        rest = BADGE_REST,
    );
    Some(RegardBadge {
        standing,
        label,
        value: format!("{sign}{rs}"),
        share: (r + REGARD_MAX) / (2.0 * REGARD_MAX),
        words,
    })
}

const BADGE_REST: &str = "Talking once a day, speaking in a tone they like and fighting at their side raise it; with Project Legacy, so do the deeds Tell me about offers a townsperson you could court - a compliment, a gift, and a hug once you are friends - each once a day. A tone they dislike, a crime they see, a blow, and worst of all killing one of their own lower it. Townsfolk prefer Blunt to Polite. It fades back toward 0 by half a point for each of your days apart - time away from the game does not count. A townsperson who is your friend - not one of the watch, a traveller or your own blood - can be courted: ask about Courtship under Tell me about.";
