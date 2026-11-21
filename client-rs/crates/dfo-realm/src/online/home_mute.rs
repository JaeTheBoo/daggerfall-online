//! `src/systems/online/homeMute.js`: a stranger's home hidden for this device's player alone. The list lives on the
//! device, keyed by the town, the building and its owner, so a new owner's home is seen again.

use super::homes::{home_votable, HIDE_ROW, SHOW_ROW};
use crate::js::{to_js_string, utf16_len};
use serde_json::Value;

/// `HOME_MUTE_STORE`: the device's storage key.
pub const HOME_MUTE_STORE: &str = "dfo.homeMute.v1";
/// `HOME_MUTE_MAX`: the most keys kept, the oldest let go past it.
pub const HOME_MUTE_MAX: usize = 500;

/// `homeMuteKey`: a home's key - its town, its building, whoever holds it.
pub fn home_mute_key(map_id: &Value, home: Option<&Value>) -> String {
    let building = to_js_string(home.and_then(|h| h.get("buildingKey")));
    let owner = match home.and_then(|h| h.get("owner")) {
        None | Some(Value::Null) => String::new(),
        o => to_js_string(o),
    };
    format!("{}:{building}:{owner}", to_js_string(Some(map_id)))
}

/// `homeMutable`: `homeVotable`'s law - anybody's home but one's own account's, one's guild's hall, a deed house.
pub fn home_mutable(home: Option<&Value>) -> bool {
    home_votable(home)
}

/// The device's list, oldest first (`keys()` / `keep()`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HomeMutes {
    /// The JS record's `keys`.
    pub keys: Vec<String>,
}

impl HomeMutes {
    /// Reads the stored text: strings of at most 200 characters, the newest `HOME_MUTE_MAX`. Bad text is an empty list.
    pub fn load(raw: Option<&str>) -> HomeMutes {
        let keys = match serde_json::from_str::<Value>(raw.unwrap_or("[]")) {
            Ok(Value::Array(a)) => {
                let k: Vec<String> =
                    a.iter().filter_map(Value::as_str).filter(|s| utf16_len(s) <= 200).map(str::to_string).collect();
                k[k.len().saturating_sub(HOME_MUTE_MAX)..].to_vec()
            }
            _ => vec![],
        };
        HomeMutes { keys }
    }

    /// The text `keep()` stores.
    pub fn to_text(&self) -> String {
        crate::js::stringify(&Value::from(self.keys.clone()))
    }

    /// `homeMuted`: whether I hid this home.
    pub fn muted(&self, map_id: &Value, home: Option<&Value>) -> bool {
        home_mutable(home) && self.keys.contains(&home_mute_key(map_id, home))
    }

    /// `homeDecorShownHere`: the town's vote (`src/net/homeVoteLaw.js homeDecorShown`, the caller's) and mine.
    pub fn decor_shown_here(&self, decor_shown: bool, map_id: &Value, home: Option<&Value>) -> bool {
        decor_shown && !self.muted(map_id, home)
    }

    /// `setHomeMuted`: hides or shows a home for me; answers whether the list changed (the caller then stores it).
    pub fn set(&mut self, map_id: &Value, home: Option<&Value>, on: bool) -> bool {
        if !home_mutable(home) {
            return false;
        }
        let k = home_mute_key(map_id, home);
        let at = self.keys.iter().position(|x| *x == k);
        if on == at.is_some() {
            return false;
        }
        match at {
            Some(i) => {
                self.keys.remove(i);
            }
            None => {
                self.keys.push(k);
                let over = self.keys.len().saturating_sub(HOME_MUTE_MAX);
                self.keys.drain(..over);
            }
        }
        true
    }

    /// `homeMuteRows`' id: hide a home I may hide, or show one I hid.
    pub fn rows(&self, home: Option<&Value>, map_id: &Value) -> Vec<&'static str> {
        if !home_mutable(home) {
            return vec![];
        }
        vec![if self.muted(map_id, home) { SHOW_ROW } else { HIDE_ROW }]
    }

    /// `pressHomeMute`: a press of one of the two rows. `None` for another verb; else whether the list changed and
    /// whether the press hid the home (which line is said).
    pub fn press(&mut self, verb: &str, map_id: &Value, home: Option<&Value>) -> Option<(bool, bool)> {
        let on = match verb {
            HIDE_ROW => true,
            SHOW_ROW => false,
            _ => return None,
        };
        Some((self.set(map_id, home, on), on))
    }
}
