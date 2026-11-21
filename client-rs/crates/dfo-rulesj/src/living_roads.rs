//! The road's people in the player's regard (src/scenes/livingWorld/livingRoads.js talked, caught, slain, toned,
//! regardCard, refuses): a word, a hand in a purse, a traveller struck down, a word's tone, noted in the resident's
//! regard on the road's day; and an enemy who will not talk. The parties' walk, marks and speech are dfo-scenerules'
//! and dfo-hosts' (`foes::roads`); the slay itself is the host's hand-off (`slain` answers whom to slay).
//!
//! CLIENT-DECIDES: the client notes these deeds in its own character's relations, unchecked:
//! src/scenes/livingWorld/livingRoads.js:717 (talked), :724 (caught), :736 (slain), :748 (toned).

use dfo_society::lw_day_plan::{DAY_MIN, DAY_START_MIN};
use dfo_society::lw_lines::{fill_line, first_name_of};
use dfo_society::lw_living_town::LIVING_REFUSAL;

/// The character's relations as the road reads and writes them (src/systems/livingWorld/relations.js).
pub trait RoadRelations {
    fn note(&mut self, id: &str, kind: &str, day: f64);
    fn regard(&self, id: &str, day: f64) -> f64;
    fn standing(&self, id: &str, day: f64) -> &str;
}

impl RoadRelations for dfo_society::lw_relations_full::RelationsFull {
    fn note(&mut self, id: &str, kind: &str, day: f64) {
        dfo_society::lw_relations_full::RelationsFull::note(self, id, kind, day, None);
    }
    fn regard(&self, id: &str, day: f64) -> f64 {
        dfo_society::lw_relations_full::RelationsFull::regard(self, id, day)
    }
    fn standing(&self, id: &str, day: f64) -> &str {
        dfo_society::lw_relations_full::RelationsFull::standing(self, id, day)
    }
}

/// The road's day of a minute.
pub fn road_day_of(t: f64) -> f64 {
    ((t - DAY_START_MIN) / DAY_MIN).floor()
}

fn noted(rel: Option<&mut dyn RoadRelations>, id: Option<&str>, kind: &str, t: f64) -> Option<String> {
    let id = id.filter(|s| !s.is_empty())?;
    if let Some(rel) = rel {
        rel.note(id, kind, road_day_of(t));
    }
    Some(id.to_string())
}

/// talked: the player spoke with a road body (`id` its resident's); answers the id.
/// CLIENT-DECIDES: src/scenes/livingWorld/livingRoads.js:717.
pub fn talked(rel: Option<&mut dyn RoadRelations>, id: Option<&str>, t: f64) -> Option<String> {
    noted(rel, id, "talk", t)
}

/// caught: a hand caught in a road body's purse (no watch on the road: the regard is all that comes of it).
/// CLIENT-DECIDES: src/scenes/livingWorld/livingRoads.js:724.
pub fn caught(rel: Option<&mut dyn RoadRelations>, id: Option<&str>, t: f64) -> Option<String> {
    noted(rel, id, "crime", t)
}

/// toned: a word's tone, as they took it (`taste` > 0 kindly, < 0 ill, 0 nothing noted).
/// CLIENT-DECIDES: src/scenes/livingWorld/livingRoads.js:748.
pub fn toned(rel: Option<&mut dyn RoadRelations>, id: Option<&str>, taste: f64, t: f64) -> Option<String> {
    let kind = if taste > 0.0 {
        "polite"
    } else if taste < 0.0 {
        "insulted"
    } else {
        return None;
    };
    noted(rel, id, kind, t)
}

/// slain: a traveller struck down by the player. The host slays `res_id` (dead from this minute, seen); every other
/// member of their party at `t` (`members`, membersAt) notes it. Answers the resident's id.
/// CLIENT-DECIDES: src/scenes/livingWorld/livingRoads.js:736.
pub fn slain(rel: Option<&mut dyn RoadRelations>, res_id: Option<&str>, members: &[&str], t: f64) -> Option<String> {
    let id = res_id.filter(|s| !s.is_empty())?;
    if let Some(rel) = rel {
        for m in members.iter().filter(|m| **m != id) {
            rel.note(m, "slain", road_day_of(t));
        }
    }
    Some(id.to_string())
}

/// regardCard: a road body's regard and standing as the talk panel shows them, read off its company's head
/// (`head`, None where it walks in no company).
pub fn regard_card(
    rel: Option<&dyn RoadRelations>,
    id: Option<&str>,
    head: Option<&str>,
    t: f64,
) -> Option<(f64, String)> {
    let id = id.filter(|s| !s.is_empty())?;
    let rel = rel?;
    let whom = head.unwrap_or(id);
    let day = road_day_of(t);
    Some((rel.regard(whom, day), rel.standing(whom, day).to_string()))
}

/// refuses: what an enemy (or one hostile) says instead of talking; `name` the body's nameNPC.
pub fn refuses(
    rel: Option<&dyn RoadRelations>,
    id: Option<&str>,
    head: Option<&str>,
    name: &str,
    t: f64,
) -> Option<String> {
    let id = id.filter(|s| !s.is_empty())?;
    let s = rel?.standing(head.unwrap_or(id), road_day_of(t));
    (s == "enemy" || s == "hostile").then(|| fill_line(LIVING_REFUSAL, &[("a", first_name_of(name))]))
}
