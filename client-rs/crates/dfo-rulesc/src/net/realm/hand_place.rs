//! The places a hand of goods may be laid (`src/net/realm/handPlace.js`): the rooms a character set them down in, newest
//! last, at most [`HAND_PLACES_MAX`].

use serde_json::Value;

use crate::net::v::len16;

/// `HAND_PLACES_MAX`.
pub const HAND_PLACES_MAX: usize = 8;
const ROOM_MAX: usize = 160;

/// `roomOf`: a room key `kind:rest` with no control character in the rest, at most [`ROOM_MAX`] long.
fn room_of(v: Option<&Value>) -> Option<&str> {
    let s = v?.as_str()?;
    let (kind, rest) = s.split_once(':')?;
    let ok = len16(s) <= ROOM_MAX
        && !kind.is_empty()
        && kind.bytes().all(|b| b.is_ascii_lowercase())
        && !rest.is_empty()
        && !rest.chars().any(|c| (c as u32) < 0x20);
    ok.then_some(s)
}

/// `handPlacesOf`: the lawful rooms, each once in first-seen order, the last [`HAND_PLACES_MAX`]; None when none.
pub fn hand_places_of(v: Option<&Value>) -> Option<Vec<String>> {
    let a = v?.as_array()?;
    let mut out: Vec<String> = Vec::new();
    for r in a.iter().filter_map(|x| room_of(Some(x))) {
        if !out.iter().any(|o| o == r) {
            out.push(r.to_owned());
        }
    }
    let out = out.split_off(out.len().saturating_sub(HAND_PLACES_MAX));
    (!out.is_empty()).then_some(out)
}

/// `handPlaced`: `room` laid last on the places.
pub fn hand_placed(places: Option<&Value>, room: Option<&Value>) -> Option<Vec<String>> {
    let was = hand_places_of(places).unwrap_or_default();
    let Some(r) = room_of(room) else { return (!was.is_empty()).then_some(was) };
    let mut all: Vec<Value> = was.into_iter().filter(|x| x != r).map(Value::String).collect();
    all.push(Value::String(r.to_owned()));
    hand_places_of(Some(&Value::Array(all)))
}

/// `handPlaceRefused`: None when `at` is one of the places, "none" for no room, else "place".
pub fn hand_place_refused(places: Option<&Value>, at: Option<&Value>) -> Option<&'static str> {
    let Some(r) = room_of(at) else { return Some("none") };
    if hand_places_of(places).unwrap_or_default().iter().any(|x| x == r) {
        None
    } else {
        Some("place")
    }
}
