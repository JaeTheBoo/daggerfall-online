//! The quest machine's stands in a building (src/systems/quest/sceneMount.js addQuestResourceObjects over the
//! world's adapter, src/scenes/worldModes.js questAdapter `standNPC`): each Person a site link at this building holds
//! is stood once in the room's people lane (InteriorHosts::stand_quest_person) and freed when its quest no longer
//! holds it.
//!
//! CLIENT-DECIDES: none; where the person stands is the quest's marker, what it says the quest's.
// shortcut: a foe and an item at a marker are not stood here (standFoe, standItem): the room's foe pool and the quest
// item's ground sprite are other hosts'.

use dfo_quest::quest::Quest;
use dfo_rulesd::systems::quest::scene_mount::{
    add_quest_resource_objects, MountHost, MountSwitches, Stand, StandKind, Standing,
};

use super::InteriorHosts;

/// A quest's person standing in the room: its quest, its symbol and its index among the room's people.
#[derive(Clone, Debug, PartialEq)]
pub struct Stood {
    pub quest_uid: u64,
    pub symbol: String,
    pub person: usize,
}

/// The mount's view of the host: the map, the standings and the Person stands it made.
struct Mount<'a> {
    map_id: i64,
    stood: &'a [Stood],
    made: Vec<(Stand, Option<i32>)>,
    quests: &'a [Quest],
}

impl MountHost for Mount<'_> {
    fn current_map_id(&self) -> i64 {
        self.map_id
    }
    fn behaviours(&mut self) -> Vec<Standing> {
        let made = self.made.iter().map(|(s, _)| (s.quest_uid, s.symbol.clone()));
        let all = self.stood.iter().map(|s| (s.quest_uid, s.symbol.clone())).chain(made);
        all.map(|(quest_uid, symbol)| Standing { quest_uid, symbol, destroyed: false }).collect()
    }
    fn stand(&mut self, stand: Stand) {
        if !matches!(stand.kind, StandKind::Person { .. }) {
            return;
        }
        let q = self.quests.iter().find(|q| q.uid == stand.quest_uid);
        // an ended quest's links stand nothing more
        if q.is_none_or(|q| q.tombstoned) {
            return;
        }
        let faction = q.and_then(|q| q.resource(&stand.symbol)).and_then(|r| r.person()).and_then(|p| p.faction_id);
        self.made.push((stand, faction));
    }
}

impl InteriorHosts {
    /// addQuestResourceObjects at the building stood in (the Building site, its key): each new Person stood through
    /// standNPC, each stood one whose quest let it go freed.
    pub fn mount_quests(&mut self, quests: &[Quest]) {
        let Some((map_id, key)) = self.inside.as_ref().and_then(|i| i.building) else { return };
        if !matches!(self.shown, Some(dfo_intent::Place::Interior { .. })) {
            return;
        }
        // a person whose quest is gone (ended or dropped) or no longer holds the resource goes
        let held =
            |s: &Stood| quests.iter().any(|q| q.uid == s.quest_uid && !q.tombstoned && q.resource(&s.symbol).is_some());
        for s in std::mem::take(&mut self.quest_stood) {
            if held(&s) {
                self.quest_stood.push(s);
            } else {
                self.free_quest_person(s.person);
            }
        }
        let mut m = Mount { map_id: i64::from(map_id), stood: &self.quest_stood, made: Vec::new(), quests };
        let site = dfo_quest::bind::SITE_BUILDING;
        if let Err(e) = add_quest_resource_objects(quests, &mut m, site, key, MountSwitches::default()) {
            eprintln!("dfo-app: the quest's stands at this building were not stood ({e:?})");
        }
        for (s, faction) in m.made {
            let StandKind::Person { flat: (archive, record) } = s.kind else { continue };
            let hash = s.marker.pos.map(|v| (v / dfo_scene::GLOBAL_SCALE).round() as i32);
            let faction = f64::from(faction.unwrap_or(0));
            let person = self.stand_quest_person(archive as u16, record as u16, s.position, faction, hash);
            self.quest_stood.push(Stood { quest_uid: s.quest_uid, symbol: s.symbol, person });
        }
    }
}
