//! The region's chase hearing (src/scenes/regionChaseHost.js): a traveller's region frame heard (its bands and its
//! sea raiders chasing, from a sender near enough: dfo-rulesc's `region_chase_heard`), what it no longer names
//! withdrawn from the two books, and a room's list read whole. Whether the wild zone hides the sender is the caller's
//! word (`hidden`): its law is the zone's.

use std::collections::{BTreeSet, HashMap, HashSet};

use dfo_events::raid::sea::{raider_near_me, valid_raider_word, RAIDER_LIFE_MS, RAIDER_WORD_MS};
use dfo_rulesc::systems::travel::bands::{band_near_me, band_pixel_of, valid_band_word, BAND_LIFE_MS, BAND_WORD_MS};
use dfo_sysb::naval::naval_raiders::chase_yields;

use dfo_rulesc::systems::travel::region_chase::{
    region_chase_heard, region_chase_withdraw, PeerChase, TRAV_BAND_HOLD_MS,
};
use serde_json::Value;

pub const UNPORTED: &[(&str, &str)] = &[];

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

// pkg-winrows-econtips: src/scenes/world.js bandHear / seaRaidHear, the hearings regionChaseHost.js calls.

/// What a hearing reads of the world: my id, the clock (`performance.now()`), the bands' and the raiders' clocks
/// (`bandNowMs()`, `raidNowMs()`) and my map pixel.
#[derive(Clone, Copy, Debug, Default)]
pub struct HearClock {
    pub now: f64,
    pub band_ms: f64,
    pub raid_ms: f64,
}

/// A peer's chase as heard (`_bandPeer` / `tvRaid.peer`'s `{ x, z, at }`; `from` and `hold` are the book's).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    pub x: f64,
    pub z: f64,
    pub at: f64,
}

/// One kind's books: the peers' chases, where each was heard, mine spent and mine chasing.
#[derive(Default)]
pub struct ChaseBooks {
    pub marks: HashMap<String, Heard>,
    pub spent: HashSet<String>,
    pub chase: HashSet<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Band,
    Raid,
}

#[derive(Default)]
pub struct RegionChase {
    /// The travelling bands and the sea raiders heard, by id.
    pub bands: HashMap<String, PeerChase>,
    pub raids: HashMap<String, PeerChase>,
    pub band_books: ChaseBooks,
    pub raid_books: ChaseBooks,
    /// My online id (`online?.id ?? ''`), who yields a chase to a peer.
    pub me_id: String,
    /// The clocks a hearing reads, set by the caller each frame (CLIENT-DECIDES: the client's own clocks).
    pub clock: HearClock,
    /// Bands whose chase went to a peer since last drained: the caller forgets their notice (`wildBands.forget`).
    pub yielded: Vec<String>,
}

impl RegionChase {
    /// `world.js:bandHear` / `seaRaidHear`: a peer's word of chases heard - one near me shown where it is, a spent one
    /// spent here too, a chase I also run yielded to the lower id. `hold` how long it stands, `aged` ms of it gone.
    #[allow(clippy::too_many_arguments)]
    fn word_hear(
        &mut self,
        kind: Kind,
        from: &str,
        raw: Option<&Value>,
        hold: f64,
        aged: f64,
        c: &HearClock,
        me: Option<(f64, f64)>,
    ) {
        let raw = raw.cloned().unwrap_or(Value::Null);
        let (word, word_ms) = match kind {
            Kind::Band => (valid_band_word(&raw), BAND_WORD_MS),
            Kind::Raid => (valid_raider_word(&raw), RAIDER_WORD_MS),
        };
        let (peer, books) = match kind {
            Kind::Band => (&mut self.bands, &mut self.band_books),
            Kind::Raid => (&mut self.raids, &mut self.raid_books),
        };
        // shortcut: no pixel (the JS's playerTravelPixel() is always one) hears nothing; upgrade when the caller always has one.
        let Some(me) = me else { return };
        for e in word.as_array().map(Vec::as_slice).unwrap_or_default() {
            let id = e[0].as_str().unwrap_or_default().to_string();
            let near = match kind {
                Kind::Band => band_near_me(&id, band_pixel_of(me.0, me.1), (c.band_ms / BAND_LIFE_MS).floor()),
                Kind::Raid => raider_near_me(&id, me.0, me.1, (c.raid_ms / RAIDER_LIFE_MS).floor()),
            };
            if !near {
                continue;
            }
            if e[3].as_f64() == Some(2.0) {
                books.spent.insert(id.clone());
                books.chase.remove(&id);
                books.marks.remove(&id);
                peer.remove(&id);
                continue;
            }
            if let (Some(cur), Some(m)) = (peer.get(&id), books.marks.get(&id)) {
                if hold > word_ms && cur.hold <= word_ms && c.now - m.at < cur.hold {
                    continue; // AUDIT OW-REVISITED L4-4: a fresh cell word for it says better
                }
            }
            let (x, z) = (e[1].as_f64().unwrap_or(0.0), e[2].as_f64().unwrap_or(0.0));
            peer.insert(id.clone(), PeerChase { from: from.into(), hold });
            books.marks.insert(id.clone(), Heard { x, z, at: c.now - aged });
            if books.chase.contains(&id) && chase_yields(&self.me_id, from) {
                books.chase.remove(&id);
                if kind == Kind::Band {
                    self.yielded.push(id);
                }
            }
        }
    }

    /// `bandPeerChase(id)`-style read: a peer's chase still standing, dropped once its hold is past.
    pub fn peer_chase(&mut self, band: bool, id: &str, now: f64) -> Option<Heard> {
        let (peer, books) =
            if band { (&mut self.bands, &mut self.band_books) } else { (&mut self.raids, &mut self.raid_books) };
        let hold = peer.get(id)?.hold;
        let m = *books.marks.get(id)?;
        if now - m.at > hold {
            peer.remove(id);
            books.marks.remove(id);
            return None;
        }
        Some(m)
    }
}

impl RegionChase {
    /// `hear(f)`: sender `from`'s frame heard at `me` (the player's map pixel).
    pub fn hear(&mut self, from: &str, frame: &Value, me: Option<(f64, f64)>, hidden: bool) {
        self.hear_aged(from, frame, me, hidden, 0.0);
    }

    fn hear_aged(&mut self, from: &str, frame: &Value, me: Option<(f64, f64)>, hidden: bool, aged: f64) {
        let c = self.clock;
        let c = &c;
        let words = if hidden { None } else { region_chase_heard(frame, me) };
        let keep = |k: &str| words.as_ref().map(|w| chasing(w.get(k)));
        region_chase_withdraw(&mut self.bands, from, keep("bd").as_ref());
        region_chase_withdraw(&mut self.raids, from, keep("sr").as_ref());
        let Some(w) = words else { return };
        self.word_hear(Kind::Band, from, w.get("bd"), TRAV_BAND_HOLD_MS, aged, c, me);
        self.word_hear(Kind::Raid, from, w.get("sr"), TRAV_BAND_HOLD_MS, aged, c, me);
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
            let aged = if fresh { age * 1000.0 } else { 0.0 };
            self.hear_aged(id, if fresh { frame } else { &Value::Null }, me, false, aged);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_band_heard_near_is_kept_and_withdrawn_when_gone() {
        let (c, me) = (HearClock::default(), Some((10.0, 10.0)));
        let mut r = RegionChase { clock: c, ..Default::default() };
        let f = json!({ "p": { "px": 10, "py": 10 }, "bd": [["b5.244.0", 0, 0, 1], ["b5.245.0", 0, 0, 2], ["b50.244.0", 0, 0, 1]], "sr": [] });
        r.hear("peer", &f, me, false);
        assert_eq!(r.bands.keys().collect::<Vec<_>>(), vec!["b5.244.0"], "the far one is not about me");
        assert!(r.band_books.spent.contains("b5.245.0"));
        r.hear("peer", &f, me, true);
        assert!(r.bands.is_empty(), "hidden: withdrawn");
        r.hear("peer", &f, me, false);
        r.room(&[], me);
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

    // pkg-winrows-econtips
    #[test]
    fn a_held_chase_yields_to_the_lower_id_and_ages_out() {
        let (c, me) = (HearClock { now: 1000.0, ..Default::default() }, Some((10.0, 10.0)));
        let mut r = RegionChase { me_id: "zz".into(), clock: c, ..Default::default() };
        r.band_books.chase.insert("b5.244.0".into());
        let f = json!({ "p": { "px": 10, "py": 10 }, "bd": [["b5.244.0", 3, 4, 1]], "sr": [] });
        r.hear("aa", &f, me, false);
        let yields = chase_yields("zz", "aa");
        assert_eq!(!r.band_books.chase.contains("b5.244.0"), yields);
        assert_eq!(r.yielded.len(), usize::from(yields));
        assert_eq!(r.peer_chase(true, "b5.244.0", 1000.0), Some(Heard { x: 3.0, z: 4.0, at: 1000.0 }));
        assert_eq!(r.peer_chase(true, "b5.244.0", 1000.0 + TRAV_BAND_HOLD_MS + 1.0), None);
        assert!(r.bands.is_empty());
    }
}
