//! The region's chase hearing (src/scenes/regionChaseHost.js): a traveller's region frame heard (its bands and its
//! sea raiders chasing, from a sender near enough: dfo-rulesc's `region_chase_heard`), what it no longer names
//! withdrawn from the two books, and a room's list read whole. Whether the wild zone hides the sender is the caller's
//! word (`hidden`): its law is the zone's.

use std::collections::{BTreeSet, HashMap};

use dfo_rulesc::systems::travel::region_chase::{
    region_chase_heard, region_chase_withdraw, PeerChase, TRAV_BAND_HOLD_MS,
};
use serde_json::Value;

pub const UNPORTED: &[(&str, &str)] =
    &[("regionChase", "src/scenes/travelBands.js:bandHear, seaRaidHear (the aged hold of a heard word)")];

/// `chasing(word)`: the ids of a word's entries that chase (`e[3] === 1`).
fn chasing(word: Option<&Value>) -> BTreeSet<String> {
    let rows = word.and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    rows.iter()
        .filter(|e| e.get(3).and_then(Value::as_f64) == Some(1.0))
        .filter_map(|e| e.get(0).map(|id| id.as_str().map_or_else(|| id.to_string(), str::to_string)))
        .collect()
}

/// `host.wildHides(sender)` (src/scenes/world.js `wildHidesPlayer`, through dfo-rulesk): whether the open zone hides
/// this sender's frame, so [`RegionChase::hear`] is passed `hidden`.
pub fn wild_hides(q: &dfo_rulesk::wild_hides::WildHideAsk) -> bool {
    dfo_rulesk::wild_hides::wild_hides_player(q)
}

#[derive(Default)]
pub struct RegionChase {
    /// The travelling bands and the sea raiders heard, by id.
    pub bands: HashMap<String, PeerChase>,
    pub raids: HashMap<String, PeerChase>,
}

impl RegionChase {
    /// `hear(f)`: sender `from`'s frame heard at `me` (the player's map pixel).
    pub fn hear(&mut self, from: &str, frame: &Value, me: Option<(f64, f64)>, hidden: bool) {
        let words = if hidden { None } else { region_chase_heard(frame, me) };
        let keep = |k: &str| words.as_ref().map(|w| chasing(w.get(k)));
        region_chase_withdraw(&mut self.bands, from, keep("bd").as_ref());
        region_chase_withdraw(&mut self.raids, from, keep("sr").as_ref());
        let Some(w) = words else { return };
        for (book, k) in [(&mut self.bands, "bd"), (&mut self.raids, "sr")] {
            for id in chasing(w.get(k)) {
                book.insert(id, PeerChase { from: from.into(), hold: TRAV_BAND_HOLD_MS });
            }
        }
    }

    /// `room(list)`: a room's travellers (id, frame, age in seconds) read whole: one gone from it is withdrawn, an old
    /// frame heard as none.
    pub fn room(&mut self, list: &[(String, Value, f64)], me: Option<(f64, f64)>) {
        let here: BTreeSet<&str> = list.iter().map(|(id, ..)| id.as_str()).collect();
        for book in [&mut self.bands, &mut self.raids] {
            book.retain(|_, p| here.contains(p.from.as_str()) || p.hold != TRAV_BAND_HOLD_MS);
        }
        for (id, frame, age) in list {
            let fresh = age * 1000.0 < TRAV_BAND_HOLD_MS;
            self.hear(id, if fresh { frame } else { &Value::Null }, me, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_band_heard_near_is_kept_and_withdrawn_when_gone() {
        let mut r = RegionChase::default();
        let f = json!({ "p": { "px": 10, "py": 10 }, "bd": [["b1", 0, 0, 1], ["b2", 0, 0, 0]], "sr": [] });
        r.hear("peer", &f, Some((10.0, 10.0)), false);
        assert_eq!(r.bands.keys().collect::<Vec<_>>(), vec!["b1"]);
        r.hear("peer", &f, Some((10.0, 10.0)), true);
        assert!(r.bands.is_empty(), "hidden: withdrawn");
        r.hear("peer", &f, Some((10.0, 10.0)), false);
        r.room(&[], Some((10.0, 10.0)));
        assert!(r.bands.is_empty(), "gone from the room");
    }

    #[test]
    fn the_zone_hides_strangers_online_only() {
        use dfo_rulesk::wild_hides::WildHideAsk;
        let base = WildHideAsk { online: true, mine: true, ..Default::default() };
        assert!(wild_hides(&base));
        assert!(!wild_hides(&WildHideAsk { party: true, ..base }));
        assert!(!wild_hides(&WildHideAsk { guild: true, ..base }));
        assert!(!wild_hides(&WildHideAsk { online: false, ..base }));
        assert!(wild_hides(&WildHideAsk { mine: false, wire_near: true, ..base }));
    }
}
