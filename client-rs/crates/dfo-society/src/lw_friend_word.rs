//! A friend made, said (`src/systems/livingWorld/friendWord.js`): the HUD's line when a resident's regard reaches
//! friendship, and where the house can court them, where to ask. The English is the JS's fallback; a locale's table
//! (src/systems/textManager.js `t`) comes in through `text`, keyed as the JS keys it.

use crate::lw_census::{CensusWorld, LwTown, Resident};
use crate::lw_people::resident_of_id;

const FRIEND_TEXT: &str = "{name} counts you a friend now.";
const FRIEND_COURT_TEXT: &str =
    "{name} counts you a friend now. You can court them: ask about Courtship under Tell me about.";

/// `friendLine({ name, court })`: `text(key)` a locale's pattern for the key, none for the English.
pub fn friend_line(name: &str, court: bool, text: &dyn Fn(&str) -> Option<String>) -> String {
    let (key, en) =
        if court { ("livingWorld.friend.court", FRIEND_COURT_TEXT) } else { ("livingWorld.friend.made", FRIEND_TEXT) };
    text(key).unwrap_or_else(|| en.to_string()).replace("{name}", name)
}

/// A friend made as the line names them: their name, and whether the house's Courtship row is theirs.
#[derive(Clone, Debug, PartialEq)]
pub struct FriendCard {
    pub name: String,
    pub court: bool,
}

/// `friendCards(ids, townOf, topicsOf)`: each id the relations counted, minted again from their town; `court_of(res)`
/// whether the legacy's Tell me about rows for them hold the `court` topic. An id that names no resident of a town
/// known is not said.
pub fn friend_cards(
    world: &dyn CensusWorld,
    ids: &[String],
    town_of: &dyn Fn(f64) -> Option<LwTown>,
    court_of: &dyn Fn(&Resident) -> bool,
) -> Vec<FriendCard> {
    ids.iter()
        .filter_map(|id| resident_of_id(world, id, town_of))
        .map(|res| FriendCard { court: court_of(&res), name: res.name })
        .collect()
}
