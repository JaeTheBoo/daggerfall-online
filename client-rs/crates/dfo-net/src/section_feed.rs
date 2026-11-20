//! The world's sections from the relay's words: the siege's fighters (`onSiege`, folded as src/net/siege/siegeLink.js
//! foldSiege does for src/net/siege/siegeSession.js), the Dwarven Dragon (`onDragon`, folded as src/net/dragon/dragonLink.js
//! does, and its row as src/scenes/dragonHost.js frame() reads it) and the other players' camps (`onFoes` and `onAct` carry
//! them as `c`; src/scenes/camps.js applyOwner lands them). dfo-app's `world::sections::SectionRows` draws them; its rows
//! are filled from [`SectionBook`].
//!
//! Frames: a siege fighter stands in the battle's room units (siegeNpcShown); a dragon row stands in its site's frame
//! (metres about the site's native point, x east, z north, height over the ground), as planAt answers it - the app maps
//! it to the scene and stands it on the ground, as src/scenes/dragonHost.js scene() and groundY() do; a camp stands where its
//! owner's word put it (the wire's world frame) - the app maps it as src/scenes/world.js campToScene does.
//!
//! Not on the wire: the dragon's site (src/systems/dragon/dragonSite.js picks it off the map's scans; the app passes it
//! in), the lighthouses (src/scenes/portHost.js:256 `sites` are the map's port places, :263 `lit()` the client's lanterns'
//! hours) and the deck fires' places (a peer ship's word carries only her `fire` flag, src/systems/naval/navalWire.js:408;
//! src/scenes/naval/navalHost.js:2174 puts each fire on her built hull's deck).

use std::collections::HashMap;

use dfo_events::dragon::body::{plan_at, Leg};
use dfo_events::dragon::brain::{DRAGON_FAN_R, DRAGON_MODE_GROUND, DRAGON_STATE_SEND_MS};
use dfo_events::dragon::law::{dragon_watches_about, Omen, DRAGON_CLIMB_MS, DRAGON_REMAINS_MS};
use dfo_events::dragon::link::{DragonLink, MySite};
use dfo_events::siege::link::{fold_siege, siege_state_empty, SiegeNpc, SiegeState};
use dfo_hosts::foes::dragon::{dragon_sky_at, sky_watch_at, Blow, DragonShown, SkyWatch};
use dfo_travel::camp::{fire_lit, merge_owner_camps, Camp};
use serde_json::Value;

use crate::js::{number, truthy};

/// A fight unheard this long (three of its whole states) is left (src/scenes/dragonHost.js DRAGON_HEARD_MS).
const DRAGON_HEARD_MS: f64 = 3.0 * DRAGON_STATE_SEND_MS;

/// The Dwarven Dragon as src/scenes/dragonHost.js frame() rows it, in its site's frame: its feet (x, height over the ground, z),
/// its facing, whether it walks, the blow it gives, and when the room last heard it hurt (the relay's clock, ms). With
/// `mine` (the fight is this machine's) the fall's fields are its state's, for [`DragonRow::shown`].
#[derive(Clone, Debug, PartialEq)]
pub struct DragonRow {
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub blow: Option<Blow>,
    pub hurt_at: f64,
    pub mine: bool,
    pub fell_at: Option<f64>,
    pub first_leg: Option<Leg>,
    pub md: f64,
    pub ma: f64,
}

impl DragonRow {
    /// What dragonAct reads of the state: none while the fight is not mine.
    pub fn shown(&self) -> Option<DragonShown<'_>> {
        self.mine.then_some(DragonShown {
            fell_at: self.fell_at,
            first_leg: self.first_leg.as_ref(),
            md: self.md,
            ma: self.ma,
        })
    }
}

/// A camp's fire as src/scenes/camps.js lights it: where it stands (the wire's frame) and whether it burns.
#[derive(Clone, Debug, PartialEq)]
pub struct CampRow {
    pub pos: [f64; 3],
    pub lit: bool,
}

/// The relay's words the sections read.
#[derive(Debug)]
pub struct SectionBook {
    /// This player's id: their own camps are their save's, never a word's.
    pub me: Option<String>,
    siege_room: Option<String>,
    siege: SiegeState,
    link: DragonLink,
    /// Each watch's omen seed as its cell told it (None: none near me).
    omens: HashMap<u64, Option<f64>>,
    /// The site the last frame drew (src/scenes/dragonHost.js `live.site`): the link folds its words alone.
    site: Option<MySite>,
    mem_w: Option<f64>,
    hp_seen: Option<f64>,
    room_at: f64,
    /// The other players' camps, in the order src/scenes/camps.js stands them.
    camps: Vec<Camp>,
    /// Each owner's last foes frame number (src/scenes/exteriorFoes.js ownerOf).
    frame_n: HashMap<String, f64>,
}

impl Default for SectionBook {
    fn default() -> Self {
        SectionBook {
            me: None,
            siege_room: None,
            siege: siege_state_empty(),
            link: DragonLink::new(),
            omens: HashMap::new(),
            site: None,
            mem_w: None,
            hp_seen: None,
            room_at: f64::NEG_INFINITY,
            camps: Vec::new(),
            frame_n: HashMap::new(),
        }
    }
}

impl SectionBook {
    /// A word the relay told (`relay::Event::Feature`) at `now`, the relay's clock (ms): whether it was the sections'.
    pub fn heard(&mut self, on: &str, args: &[Value], now: f64) -> bool {
        let a0 = args.first().unwrap_or(&Value::Null);
        let a1 = args.get(1).unwrap_or(&Value::Null);
        match on {
            "onSiege" => {
                // src/net/siege/siegeSession.js keeps one battle's room; a word of another room is another battle
                let room = a1.as_str().map(str::to_string);
                if room != self.siege_room {
                    self.siege = siege_state_empty();
                    self.siege_room = room;
                }
                self.siege = fold_siege(&self.siege, Some(a0), now);
            }
            "onDragon" => {
                if a0.get("k").and_then(Value::as_str) == Some("omen") {
                    // src/scenes/dragonHost.js omen(): a watch's seed is the host's, never the fight's
                    if let Some(w) = a0.get("w").and_then(Value::as_f64) {
                        self.omens.insert(w.to_bits(), a0.get("s").and_then(Value::as_f64));
                    }
                } else {
                    self.link.word(a0, self.site, now);
                }
            }
            "onFoes" => {
                let (Some(from), true) = (a0.as_str(), a1.get("f").is_some_and(Value::is_array)) else { return false };
                // src/scenes/exteriorFoes.js applyFoes: an owner's frame older than the last heard is dropped
                if let Some(n) = a1.get("n").and_then(Value::as_f64) {
                    let o = self.frame_n.entry(from.to_string()).or_insert(-1.0);
                    if n <= *o {
                        return true;
                    }
                    *o = n;
                }
                if a1.get("c").is_some_and(Value::is_array) {
                    self.apply_owner(from, &a1["c"]);
                }
            }
            "onAct" => match (a0.as_str(), a1.get("c")) {
                (Some(from), Some(c)) if c.is_array() => {
                    self.apply_owner(from, c);
                }
                _ => return false,
            },
            _ => return false,
        }
        true
    }

    /// The room's memory (`relay::Event::World`): its camps, each with its owner `o` (src/scenes/dungeonContext.js
    /// applyCampMemory). Whether the memory is this place's is the scene's (its `locationKey`).
    pub fn room_memory(&mut self, shared: &Value) {
        let Some(list) = shared.pointer("/world/camps").and_then(Value::as_array) else { return };
        let mut by_owner: Vec<(String, Vec<Value>)> = Vec::new();
        for raw in list {
            let Some(o) = raw.get("o").and_then(Value::as_str) else { continue };
            if dfo_travel::camp::valid_camp_record(raw).is_none() {
                continue;
            }
            match by_owner.iter_mut().find(|(k, _)| k == o) {
                Some((_, v)) => v.push(raw.clone()),
                None => by_owner.push((o.to_string(), vec![raw.clone()])),
            }
        }
        for (owner, recs) in by_owner {
            self.apply_owner(&owner, &Value::Array(recs));
        }
    }

    /// src/scenes/camps.js applyOwner: an owner's word replaces their camps and no one else's; a camp unchanged keeps its place
    /// in the list and takes the word's fire, wear and facing.
    fn apply_owner(&mut self, owner: &str, records: &Value) -> bool {
        if owner.is_empty() || Some(owner) == self.me.as_deref() {
            return false;
        }
        let mut fresh = merge_owner_camps(&[], Some(owner), records, &|p| p, self.me.as_deref());
        let moved = |r: &Camp, c: &Camp| match (&r.deck, &c.deck) {
            (None, None) => r.pos.iter().zip(c.pos).any(|(a, b)| (a - b).abs() > 0.01),
            (Some(a), Some(b)) => {
                a.mine != b.mine
                    || a.peer != b.peer
                    || a.uid != b.uid
                    || a.local.iter().zip(b.local).any(|(x, y)| (x - y).abs() > 0.01)
            }
            _ => true,
        };
        self.camps.retain_mut(|c| {
            if c.owner.as_deref() != Some(owner) {
                return true;
            }
            let Some(i) = fresh.iter().position(|r| r.id == c.id) else { return false };
            let r = &fresh[i];
            if r.kind != c.kind || moved(r, c) {
                return false;
            }
            c.lit_until = r.lit_until;
            c.wear = r.wear;
            if c.deck.is_none() {
                c.yaw = r.yaw;
            }
            fresh.remove(i);
            true
        });
        self.camps.extend(fresh);
        true
    }

    /// An owner gone from the room takes their camps with them (src/scenes/camps.js sweepOwners).
    pub fn owner_gone(&mut self, owner: &str) {
        self.camps.retain(|c| c.owner.as_deref() != Some(owner));
        self.frame_n.remove(owner);
    }

    /// The other players' camps as they stand.
    pub fn camp_records(&self) -> &[Camp] {
        &self.camps
    }

    /// The camps' fires at `minutes`, the world's minute (src/systems/worldTick.js worldMinutes, the shared clock online):
    /// each camp's spot and whether its fire burns (src/systems/survival/camp.js fireLit).
    pub fn camps(&self, minutes: f64) -> Vec<CampRow> {
        self.camps.iter().map(|c| CampRow { pos: c.pos, lit: fire_lit(c, minutes) }).collect()
    }

    /// The siege's own fighters (the state's `npcs`).
    pub fn siege(&self) -> &[SiegeNpc] {
        &self.siege.npcs
    }

    /// The siege's state as its words left it (src/net/siege/siegeLink.js foldSiege).
    pub fn siege_state(&self) -> &SiegeState {
        &self.siege
    }

    /// Out of the battle: its state forgotten (src/net/siege/siegeSession.js leave).
    pub fn siege_leave(&mut self) {
        self.siege = siege_state_empty();
        self.siege_room = None;
    }

    /// The dragon a screen draws at `t` (src/scenes/dragonHost.js skyWatchAt over the omens its cells told), whose site the app
    /// finds (src/systems/dragon/dragonSite.js dragonSiteOf over its scans) and hands to [`SectionBook::dragon`].
    pub fn dragon_watch(&self, t: f64) -> Option<SkyWatch> {
        sky_watch_at(t, |w| self.omens.get(&w.to_bits()).copied().flatten())
    }

    /// The fight's state as its words left it (src/net/dragon/dragonLink.js state()).
    pub fn dragon_state(&self) -> &Value {
        self.link.state()
    }

    /// src/scenes/dragonHost.js frame()'s row at `t` (the relay's clock, ms): `site` the watch's site (None while the scan has
    /// none), `far` how far the eye's feet stand from it (m, infinite when unknown). A fight left (too far, or unheard
    /// DRAGON_HEARD_MS) is forgotten here as the host forgets it. The row's `hurt_at` is the room's word on its hurt;
    /// the host's own blows' moment (src/scenes/dragonHost.js:212) is the app's to take the later of.
    pub fn dragon(&mut self, t: f64, site: Option<MySite>, far: f64) -> Option<DragonRow> {
        // src/scenes/dragonHost.js ask(t): the omens of any watch but this one and the last let go
        let about = dragon_watches_about(t);
        self.omens.retain(|w, _| about.contains(&f64::from_bits(*w)));
        self.site = None;
        let d = self.dragon_watch(t)?;
        let site = site.filter(|s| s.w == d.w)?;
        if self.mem_w != Some(site.w) {
            self.mem_w = Some(site.w);
            self.hp_seen = None;
        }
        self.site = Some(site);
        let same = |s: &Value| s.get("w").and_then(Value::as_f64) == Some(d.w);
        let on = |s: &Value, k: &str| s.get(k).is_some_and(truthy);
        let s = self.link.state();
        if same(s)
            && (far > DRAGON_FAN_R + 600.0
                || (!on(s, "fell") && !on(s, "gone") && t - number(s.get("heardAt")) > DRAGON_HEARD_MS))
        {
            self.link.leave();
        }
        let s = self.link.state().clone();
        let mine = same(&s);
        let end = if mine && on(&s, "fell") {
            number(s["fell"].get("at")) + DRAGON_REMAINS_MS
        } else if mine && on(&s, "gone") {
            number(s.get("gone")) + DRAGON_CLIMB_MS
        } else {
            d.leave_at + DRAGON_CLIMB_MS
        };
        if t >= end {
            return None;
        }
        let legs: Vec<Leg> = s["legs"].as_array().map(|a| a.iter().map(Leg::from_json).collect()).unwrap_or_default();
        let p = mine.then(|| plan_at(&legs, t)).flatten().unwrap_or_else(|| dragon_sky_at(Omen { w: d.w, s: d.s }, t));
        let mut blow: Option<Blow> = None;
        if mine {
            for q in s["blows"].as_array().into_iter().flatten() {
                let b = Blow { at: number(q.get("at")), wu: number(q.get("wu")) };
                if t >= b.at - b.wu && t < b.at + 600.0 && blow.is_none_or(|x| b.at < x.at) {
                    blow = Some(b);
                }
            }
        }
        let md = s.get("md").and_then(Value::as_f64).unwrap_or(f64::NAN);
        let ahead = if mine { plan_at(&legs, t + 100.0) } else { None };
        let moving =
            mine && md == DRAGON_MODE_GROUND && p.a < 1.0 && ahead.is_some_and(|q| (q.x - p.x).hypot(q.z - p.z) > 0.05);
        let row = DragonRow {
            feet: [p.x, p.a.max(0.0), p.z],
            yaw: p.yw,
            moving,
            blow,
            hurt_at: self.room_at,
            mine,
            fell_at: on(&s, "fell").then(|| number(s["fell"].get("at"))),
            first_leg: legs.first().copied(),
            md,
            ma: s.get("ma").and_then(Value::as_f64).unwrap_or(0.0),
        };
        // src/scenes/dragonHost.js tellings: its hurt heard off the state's vitality, after this frame's act
        if mine {
            let hp = number(s.get("hp"));
            if self.hp_seen.is_some_and(|seen| hp < seen) {
                self.room_at = t;
            }
            self.hp_seen = Some(hp);
        }
        Some(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_sections_hear_only_their_own_words() {
        let mut b = SectionBook::default();
        assert!(!b.heard("onStar", &[json!({"k": "st"})], 0.0));
        assert!(!b.heard("onAct", &[json!("p1"), json!({"a": []})], 0.0), "an act with no camps is the doors'");
        assert!(b.heard("onDragon", &[json!({"k": "omen", "w": 7, "s": null}), json!("cell")], 0.0));
        assert_eq!(b.omens.get(&7f64.to_bits()), Some(&None));
        // a word of no site I hold folds nothing
        b.heard("onDragon", &[json!({"k": "st", "w": 7, "sx": 0, "sz": 0, "legs": []}), json!("cell")], 0.0);
        assert!(b.dragon_state()["w"].is_null());
        assert!(b.dragon(0.0, None, 0.0).is_none());
    }

    #[test]
    fn a_camp_word_replaces_its_owners_alone_and_never_mine() {
        let mut b = SectionBook { me: Some("me".into()), ..SectionBook::default() };
        let rec = |i: &str, x: f64, u: f64| json!({"i": i, "k": 1, "p": [x, 0, 5], "y": 0, "u": u, "w": 2});
        b.heard(
            "onFoes",
            &[json!("a"), json!({"n": 2, "f": [], "c": [rec("a1", 1.0, 100.0), rec("a2", 2.0, -1.0)]})],
            0.0,
        );
        b.heard("onAct", &[json!("b"), json!({"c": [rec("b1", 3.0, 50.0)]})], 0.0);
        b.heard("onAct", &[json!("me"), json!({"c": [rec("m1", 3.0, 50.0)]})], 0.0);
        // an older frame of a's is dropped; a newer one replaces a's camps only
        b.heard("onFoes", &[json!("a"), json!({"n": 1, "f": [], "c": []})], 0.0);
        assert_eq!(b.camps(60.0).iter().map(|c| c.lit).collect::<Vec<_>>(), [true, false, false]);
        b.heard("onFoes", &[json!("a"), json!({"n": 3, "f": [], "c": [rec("a2", 2.0, 70.0)]})], 0.0);
        let ids: Vec<&str> = b.camp_records().iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["a2", "b1"], "a2 unchanged keeps its place, a1 went");
        assert!(b.camps(60.0)[0].lit, "the word's fire is taken");
        b.owner_gone("b");
        assert_eq!(b.camp_records().len(), 1);
    }

    #[test]
    fn an_omen_of_a_watch_long_past_is_let_go() {
        let mut b = SectionBook::default();
        let t = 1.0e12;
        let w = dfo_events::dragon::law::dragon_watch_at(t);
        for x in [w - 5.0, w - 1.0, w] {
            b.heard("onDragon", &[json!({"k": "omen", "w": x, "s": null}), json!("cell")], t);
        }
        assert_eq!(b.omens.len(), 3);
        b.dragon(t, None, f64::INFINITY);
        let mut kept: Vec<f64> = b.omens.keys().map(|k| f64::from_bits(*k)).collect();
        kept.sort_by(f64::total_cmp);
        assert_eq!(kept, [w - 1.0, w], "dragonHost.js ask: this watch and the last");
    }
}
