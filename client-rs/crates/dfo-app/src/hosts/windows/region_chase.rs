//! The region's chase hearing (src/scenes/regionChaseHost.js): a traveller's region frame heard (its bands and its
//! sea raiders chasing, from a sender near enough: dfo-rulesc's `region_chase_heard`), what it no longer names
//! withdrawn from the two books, and a room's list read whole. Whether the wild zone hides the sender is the caller's
//! word (`hidden`): its law is the zone's.

use std::collections::BTreeSet;

use dfo_events::raid::sea::{raider_life_of, RAIDER_LIFE_MS};
use dfo_rulesac::band_chase::{peer_chase, BandBook, PeerWord, RaidBook};
use dfo_rulesc::systems::travel::bands::BAND_LIFE_MS;
use dfo_rulesc::systems::travel::region_chase::{region_chase_heard, TRAV_BAND_HOLD_MS};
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

/// `regionChaseWithdraw(peers, from, keep)` (dfo-rulesc `region_chase_withdraw`) over the book's own peer words.
fn withdraw(peer: &mut indexmap::IndexMap<String, PeerWord>, from: &str, keep: Option<&BTreeSet<String>>) {
    peer.retain(|id, p| !(p.from == from && p.hold == TRAV_BAND_HOLD_MS && !keep.is_some_and(|k| k.contains(id))));
}

/// `host.wildHides(sender)` (src/scenes/world.js `wildHidesPlayer`, through dfo-rulesk): whether the open zone hides
/// this sender's frame, so [`RegionChase::hear`] is passed `hidden`.
pub fn wild_hides(q: &dfo_rulesk::wild_hides::WildHideAsk) -> bool {
    dfo_rulesk::wild_hides::wild_hides_player(q)
}

/// What a hearing reads of the world: the clock (`performance.now()`) and the bands' and the raiders' clocks
/// (`bandNowMs()`, `raidNowMs()`).
#[derive(Clone, Copy, Debug, Default)]
pub struct HearClock {
    pub now: f64,
    pub band_ms: f64,
    pub raid_ms: f64,
}

/// A peer's chase as heard (`_bandPeer` / `tvRaid.peer`'s `{ x, z, at }`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    pub x: f64,
    pub z: f64,
    pub at: f64,
}

/// The region's chase hearing over the world host's two chase books (dfo-rulesac `band_chase`, src/scenes/world.js
/// bandHear, seaRaidHear, bandPeerChase, seaRaidPeerChase, bandPrune).
#[derive(Default)]
pub struct RegionChase {
    pub bands: BandBook<Value, ()>,
    pub raids: RaidBook<Value>,
    /// My online id (`online?.id ?? ''`), who yields a chase to a peer.
    pub me_id: String,
    /// The clocks a hearing reads, set by the caller each frame (CLIENT-DECIDES: the client's own clocks).
    pub clock: HearClock,
    /// Bands whose chase went to a peer since last drained. The band book's own notice (`wildBands`) forgets them.
    pub yielded: Vec<String>,
    /// The band and raider lives last pruned at.
    lives: (f64, f64),
}

impl RegionChase {
    /// `bandPrune(life)` and `travelViewRaiders`' new life: what is said or heard of lives gone goes.
    fn prune(&mut self) {
        let band = (self.clock.band_ms / BAND_LIFE_MS).floor();
        let raid = (self.clock.raid_ms / RAIDER_LIFE_MS).floor();
        if band != self.lives.0 {
            self.bands.prune(band);
        }
        if raid != self.lives.1 {
            let old = |id: &str| raider_life_of(id) < raid - 1.0;
            self.raids.spent_at.retain(|id| !old(id));
            self.raids.peer.retain(|id, _| !old(id));
        }
        self.lives = (band, raid);
    }

    /// `bandPeerChase(id)` / `seaRaidPeerChase(id)`: a peer's chase still standing at `now`, dropped once its hold is past.
    pub fn peer_chase(&mut self, band: bool, id: &str, now: f64) -> Option<Heard> {
        let peer = if band { &mut self.bands.peer } else { &mut self.raids.peer };
        peer_chase(peer, id, now).map(|p| Heard { x: p.x, z: p.z, at: p.at })
    }

    /// The peers' chases standing now (bands, then raiders): what the travel view stands where the word said.
    pub fn peer_marks(&mut self) -> Vec<(String, Heard)> {
        let now = self.clock.now;
        let ids: Vec<(bool, String)> = (self.bands.peer.keys().map(|k| (true, k.clone())))
            .chain(self.raids.peer.keys().map(|k| (false, k.clone())))
            .collect();
        ids.into_iter().filter_map(|(b, id)| self.peer_chase(b, &id, now).map(|h| (id, h))).collect()
    }

    /// `hear(f)`: sender `from`'s frame heard at `me` (the player's map pixel).
    pub fn hear(&mut self, from: &str, frame: &Value, me: Option<(f64, f64)>, hidden: bool) {
        self.hear_aged(from, frame, me, hidden, 0.0);
    }

    fn hear_aged(&mut self, from: &str, frame: &Value, me: Option<(f64, f64)>, hidden: bool, aged: f64) {
        self.prune();
        let c = self.clock;
        let words = if hidden { None } else { region_chase_heard(frame, me) };
        let keep = |k: &str| words.as_ref().map(|w| chasing(w.get(k)));
        withdraw(&mut self.bands.peer, from, keep("bd").as_ref());
        withdraw(&mut self.raids.peer, from, keep("sr").as_ref());
        let Some(w) = words else { return };
        // shortcut: no pixel (the JS's playerTravelPixel() is always one) hears nothing; upgrade when the caller always has one.
        let Some(me) = me else { return };
        let null = Value::Null;
        let before: Vec<String> = self.bands.chase.keys().cloned().collect();
        let (bd, sr) = (w.get("bd").unwrap_or(&null), w.get("sr").unwrap_or(&null));
        self.bands.hear(from, bd, TRAV_BAND_HOLD_MS, aged, c.now, me, c.band_ms, &self.me_id);
        self.raids.hear(from, sr, TRAV_BAND_HOLD_MS, aged, c.now, me, c.raid_ms, &self.me_id);
        let spent = &self.bands.spent;
        let chase = &self.bands.chase;
        self.yielded.extend(before.into_iter().filter(|id| !chase.contains_key(id) && !spent.contains(id)));
    }

    /// `room(list)`: a room's travellers (id, frame, age in seconds) read whole: one gone from it is withdrawn, an old
    /// frame heard as none.
    pub fn room(&mut self, list: &[(String, Value, f64)], me: Option<(f64, f64)>) {
        let here: BTreeSet<&str> = list.iter().map(|(id, ..)| id.as_str()).collect();
        for peer in [&mut self.bands.peer, &mut self.raids.peer] {
            peer.retain(|_, p| here.contains(p.from.as_str()) || p.hold != TRAV_BAND_HOLD_MS);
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
        assert_eq!(r.bands.peer.keys().collect::<Vec<_>>(), vec!["b5.244.0"], "the far one is not about me");
        assert!(r.bands.spent.contains("b5.245.0"));
        r.hear("peer", &f, me, true);
        assert!(r.bands.peer.is_empty(), "hidden: withdrawn");
        r.hear("peer", &f, me, false);
        r.room(&[], me);
        assert!(r.bands.peer.is_empty(), "gone from the room");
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
        let b = json!({ "id": "b5.244.0" });
        let chase = dfo_rulesac::band_chase::BandChase {
            band: b,
            pos: (0.0, 0.0),
            gain_at: 0.0,
            best: 0.0,
            dist: 0.0,
            tries: 0.0,
            retry_at: 0.0,
            yaw: None,
        };
        r.bands.chase.insert("b5.244.0".into(), chase);
        let f = json!({ "p": { "px": 10, "py": 10 }, "bd": [["b5.244.0", 3, 4, 1]], "sr": [] });
        r.hear("aa", &f, me, false);
        let yields = dfo_sysb::naval::naval_raiders::chase_yields("zz", "aa");
        assert_eq!(!r.bands.chase.contains_key("b5.244.0"), yields);
        assert_eq!(r.yielded.len(), usize::from(yields));
        assert_eq!(r.peer_chase(true, "b5.244.0", 1000.0), Some(Heard { x: 3.0, z: 4.0, at: 1000.0 }));
        assert_eq!(r.peer_chase(true, "b5.244.0", 1000.0 + TRAV_BAND_HOLD_MS + 1.0), None);
        assert!(r.bands.peer.is_empty());
    }

    // pkg-winrows-relayfeeds
    #[test]
    fn a_new_life_prunes_the_words_of_lives_gone() {
        let me = Some((10.0, 10.0));
        let life = 7.0;
        let mut r = RegionChase {
            clock: HearClock { now: 0.0, band_ms: life * BAND_LIFE_MS, raid_ms: 0.0 },
            ..Default::default()
        };
        let f = json!({ "p": { "px": 10, "py": 10 }, "bd": [["b5.244.7", 1, 2, 1]], "sr": [] });
        r.hear("peer", &f, me, false);
        assert_eq!(r.peer_marks().len(), 1);
        r.clock.band_ms = (life + 3.0) * BAND_LIFE_MS;
        r.hear("other", &json!({}), me, false);
        assert!(r.bands.peer.is_empty(), "a life two gone is pruned");
    }
}
