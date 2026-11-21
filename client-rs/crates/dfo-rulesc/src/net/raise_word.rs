//! Which room's word raises a fallen mate (`src/net/raiseWord.js` `sendRaiseWord`): a Super Dungeon's own raise, an
//! Elite Gate's `rz`, or a Ketch's `rz`. The host sends what this answers.

use dfo_events::elite::law::is_eg_room;
use dfo_events::ketch::law::is_ketch_room;
use dfo_events::super_dungeon::law::is_sd_room;

/// The word that raises `to` in a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RaiseWord {
    /// `online.sendSdRaise(to)`.
    Sd(String),
    /// `online.sendEg('rz', { to })`.
    Eg(String),
    /// `online.sendKetch('rz', { to })`.
    Ketch(String),
}

/// `sendRaiseWord`'s choice: None when the room raises no one (or `to` is empty).
pub fn raise_word(room: Option<&str>, to: &str) -> Option<RaiseWord> {
    let room = room.filter(|r| !r.is_empty())?;
    if to.is_empty() {
        return None;
    }
    let to = to.to_owned();
    if is_sd_room(room) {
        Some(RaiseWord::Sd(to))
    } else if is_eg_room(room) {
        Some(RaiseWord::Eg(to))
    } else if is_ketch_room(room) {
        Some(RaiseWord::Ketch(to))
    } else {
        None
    }
}
