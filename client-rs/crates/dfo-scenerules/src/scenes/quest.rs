//! The rules of `src/scenes/quest/*.js` the client keeps: the quest foe's gender word, the occupancy a placement tests,
//! who stands a shared quest's wave and who adopts an orphaned foe, the kept-kill ledger the party's poses carry, the
//! quest box's hold on foes, a province's MapTable row and the questline offer's answer. The quest machine itself is
//! dfo-quest's.

use serde_json::{json, Value};

use crate::js::{t, to_uint32};

/// src/scenes/quest/questFoeHost.js `questFoeGender`: a Foe resource's gender word (`GENDERS.Female` is 1).
pub fn quest_foe_gender(gender: f64) -> &'static str {
    if gender == 1.0 {
        "female"
    } else {
        "male"
    }
}

/// A live foe for `entity_occupancy`: its feet, its height (None reads 1.8) and whether it is dead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OccupyFoe {
    pub feet: Option<[f64; 3]>,
    pub height: Option<f64>,
    pub dead: bool,
}

/// The capsule radius the pools stand foes at (src/scenes/quest/questFoeHost.js `entityOccupancy`).
pub const OCCUPY_CAPSULE_R: f64 = 0.45;

/// src/scenes/quest/questFoeHost.js `entityOccupancy`: whether a sphere of radius `r` at `p` meets the player's capsule or a live foe's.
pub fn entity_occupancy(foes: &[OccupyFoe], player_feet: Option<[f64; 3]>, p: [f64; 3], r: f64) -> bool {
    let hit = |feet: Option<[f64; 3]>, half: f64| {
        let Some(feet) = feet else { return false };
        let (dx, dy, dz) = (feet[0] - p[0], feet[1] + half - p[1], feet[2] - p[2]);
        dx * dx + dy * dy + dz * dz < (r + OCCUPY_CAPSULE_R) * (r + OCCUPY_CAPSULE_R)
    };
    if hit(player_feet, 0.9) {
        return true;
    }
    foes.iter().any(|f| !f.dead && hit(f.feet, f.height.unwrap_or(1.8) / 2.0))
}

/// `QUEST_SHARE_RADIUS` (src/scenes/quest/questFoeHost.js): the party's reach for a shared quest's wave, metres.
pub const QUEST_SHARE_RADIUS: f64 = 100.0;

/// A party member's place: its id and feet.
#[derive(Clone, Debug, PartialEq)]
pub struct PeerFeet {
    pub id: String,
    pub feet: Option<[f64; 3]>,
}

/// A puppet foe in this pool, as `partnerStandsQuestFoes` reads it: dead, its quest word (`_pupQuest`: quest, symbol)
/// and its owner (`puppet`, else `_ownFrom`).
#[derive(Clone, Debug, PartialEq)]
pub struct PuppetFoe {
    pub dead: bool,
    pub quest: Option<(String, String)>,
    pub owner: Option<String>,
}

/// src/scenes/quest/questFoeHost.js `partnerStandsQuestFoes`: whether the member who shared quest `quest_name` (still in my party)
/// stands within `radius` of me and that member's copy stands a foe of the wave's Foe `symbol` here; then my copy
/// stands none. `sharer_of`, `in_my_party` and `account_of_peer` are the host's lookups.
#[allow(clippy::too_many_arguments)]
pub fn partner_stands_quest_foes(
    quest_name: Option<&str>,
    symbol: &str,
    sharer_of: impl Fn(&str) -> Option<String>,
    in_my_party: impl Fn(&str) -> bool,
    peers: &[PeerFeet],
    account_of_peer: impl Fn(Option<&str>) -> Option<String>,
    my_feet: Option<[f64; 3]>,
    foes: &[PuppetFoe],
    radius: f64,
) -> bool {
    let sharer = quest_name.filter(|q| !q.is_empty()).and_then(&sharer_of);
    let (Some(sharer), Some(me)) = (sharer.filter(|s| !s.is_empty()), my_feet) else { return false };
    if !in_my_party(&sharer) {
        return false;
    }
    let quest_name = quest_name.unwrap_or_default();
    for p in peers {
        let Some(feet) = p.feet else { continue };
        if account_of_peer(Some(&p.id)).as_deref() != Some(sharer.as_str()) {
            continue;
        }
        let (dx, dz) = (feet[0] - me[0], feet[2] - me[2]);
        if dx * dx + dz * dz <= radius * radius {
            return foes.iter().any(|f| {
                !f.dead
                    && f.quest.as_ref().is_some_and(|(q, s)| q == quest_name && s == symbol)
                    && account_of_peer(f.owner.as_deref()).as_deref() == Some(sharer.as_str())
            });
        }
    }
    false
}

/// src/scenes/quest/questFoeHost.js `adoptsOrphanQuestFoe`: whether I take an orphaned quest foe: I stand within `radius` of it and no
/// party member within `radius` of it has a lower id.
pub fn adopts_orphan_quest_foe(
    my_id: Option<&str>,
    my_feet: Option<[f64; 3]>,
    foe_feet: Option<[f64; 3]>,
    party_peers: &[PeerFeet],
    radius: f64,
) -> bool {
    let (Some(me), Some(mine), Some(foe)) = (my_id, my_feet, foe_feet) else { return false };
    let near = |a: [f64; 3]| {
        let (dx, dz) = (a[0] - foe[0], a[2] - foe[2]);
        dx * dx + dz * dz <= radius * radius
    };
    if !near(mine) {
        return false;
    }
    // JS string `<` compares UTF-16 code units; ids are ASCII
    !party_peers.iter().any(|p| p.feet.is_some_and(near) && utf16_less(&p.id, me))
}

fn utf16_less(a: &str, b: &str) -> bool {
    a.encode_utf16().lt(b.encode_utf16())
}

/// src/scenes/quest/questFoeHost.js `questBoxHoldsFoes`: offline, an open quest box on top of its slot holds every foe.
pub fn quest_box_holds_foes(win_open: bool, win_done: bool, online: bool, on_top: bool) -> bool {
    !online && win_open && !win_done && on_top
}

/// `KEPT_KILL_HOLD_MS` / `KEPT_KILL_MEMORY_MS` (src/scenes/quest/questFoeHost.js): how long a said kill rides the pose, and how long a
/// counted one is remembered.
pub const KEPT_KILL_HOLD_MS: f64 = 5.0 * 60.0 * 1000.0;
pub const KEPT_KILL_MEMORY_MS: f64 = 2.0 * KEPT_KILL_HOLD_MS;

/// A kill said on the pose: the quest, the Foe's symbol and the foe's number.
#[derive(Clone, Debug, PartialEq)]
pub struct KeptKillRow {
    pub q: String,
    pub s: String,
    pub i: f64,
}

/// src/scenes/quest/questFoeHost.js `KeptKillLedger`: both ends of a kept quest foe's kill - the rows my pose carries (the heir's half)
/// and what my copy has counted (a member's half), so a kill counts once whichever way it arrives.
#[derive(Clone, Debug)]
pub struct KeptKillLedger {
    pub max: usize,
    pub hold_ms: f64,
    pub memory_ms: f64,
    said: Vec<(KeptKillRow, f64)>,
    counted: Vec<(String, f64)>,
}

impl Default for KeptKillLedger {
    fn default() -> Self {
        Self::new(8, KEPT_KILL_HOLD_MS, KEPT_KILL_MEMORY_MS)
    }
}

impl KeptKillLedger {
    pub fn new(max: usize, hold_ms: f64, memory_ms: f64) -> Self {
        KeptKillLedger { max, hold_ms, memory_ms, said: Vec::new(), counted: Vec::new() }
    }

    /// `said`: a foe kept on the partner's word (`q`, `s`) died here, number `i` on my stream; false for a bad word.
    pub fn said(&mut self, q: Option<&str>, s: Option<&str>, i: f64, now: f64) -> bool {
        let (Some(q), Some(s)) = (q, s) else { return false };
        if !(i.is_finite() && i.fract() == 0.0) {
            return false;
        }
        self.said.push((KeptKillRow { q: q.into(), s: s.into(), i }, now));
        if self.said.len() > self.max {
            let cut = self.said.len() - self.max;
            self.said.drain(..cut);
        }
        true
    }

    /// `rows`: the kills said within the hold, or None.
    pub fn rows(&mut self, now: f64) -> Option<Vec<KeptKillRow>> {
        let hold = self.hold_ms;
        self.said.retain(|(_, at)| now - at < hold);
        (!self.said.is_empty()).then(|| self.said.iter().map(|(r, _)| r.clone()).collect())
    }

    /// `credit`: true the first time my copy counts owner `owner`'s foe `i` of quest `q`'s Foe `s`; false after.
    ///
    /// CLIENT-DECIDES (src/scenes/quest/questFoeHost.js:487): this client grants itself the kill's credit on a kept copy. The server
    /// needs to count the kill for the owner's quest itself.
    pub fn credit(&mut self, owner: &str, q: &str, s: &str, i: &str, now: f64) -> bool {
        let mem = self.memory_ms;
        self.counted.retain(|(_, at)| !(now - at >= mem));
        let k = format!("{owner}|{q}|{s}|{i}");
        if self.counted.iter().any(|(c, _)| *c == k) {
            return false;
        }
        self.counted.push((k, now));
        true
    }
}

/// A place past the Bay for `province_row` (src/scenes/quest/questProvinceSites.js's `p`).
#[derive(Clone, Debug, PartialEq)]
pub struct ProvincePlace {
    pub map_id: f64,
    pub name: String,
    pub px: f64,
    pub py: f64,
    pub kind: f64,
    pub dungeon_type: Option<f64>,
    pub has_dungeon: Option<bool>,
    pub table_key: Option<f64>,
}

/// `DUNGEON_TYPES.NoDungeon` (src/formats/mapsFile.js).
pub const NO_DUNGEON: f64 = 255.0;

/// src/scenes/quest/questProvinceSites.js `provinceRow`: a MapTable row for a place past the Bay, as the quest layer reads it (JSON, the
/// JS's field names). TAMRIEL-WIDE: the pixel is a world pixel; longitude and latitude are MapsFile's formula over it.
pub fn province_row(p: &ProvincePlace) -> Value {
    let dungeon_type = if p.has_dungeon == Some(false) { NO_DUNGEON } else { p.dungeon_type.unwrap_or(NO_DUNGEON) };
    json!({
        "mapId": to_uint32(p.map_id),
        "name": p.name,
        "px": p.px,
        "py": p.py,
        "locationType": p.kind,
        "dungeonType": dungeon_type,
        "key": to_uint32(p.table_key.unwrap_or(0.0)),
        "longitude": p.px * 128.0,
        "latitude": (499.0 - p.py) * 128.0,
        "discovered": false,
    })
}

/// src/scenes/quest/questlineOffers.js `takeWords`: the answer to taking up questline `title` (`ok`, or the refusal's `reason`).
pub fn take_words(ok: bool, reason: Option<&str>, title: &str) -> String {
    if ok {
        return t(
            "ql.offer.taken",
            "You took up {title}. It is on the Quests tab of the pause menu.",
            &json!({ "title": title }),
        );
    }
    if reason == Some("noplace") {
        return t(
            "ql.offer.noPlace",
            "It cannot be taken up here. Try again in a town, or in another region.",
            &json!({}),
        );
    }
    t("ql.offer.notOnOffer", "That questline is not on offer now.", &json!({}))
}
