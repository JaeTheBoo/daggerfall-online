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
    /// The site the quest mount reads here: (map id, site type, building key).
    fn quest_site_here(&mut self) -> Option<(u32, i32, i64)> {
        match self.shown.clone()? {
            dfo_intent::Place::Interior { .. } => {
                let (map_id, key) = self.inside.as_ref()?.building?;
                Some((map_id, dfo_quest::bind::SITE_BUILDING, key))
            }
            place @ dfo_intent::Place::Dungeon { .. } => {
                if self.dungeon_map.as_ref().is_none_or(|(p, _)| *p != place) {
                    let id = self.arena2.as_deref().and_then(|a| super::doors::dungeon_identity(a, &place));
                    let id = id.and_then(|v| v["mapId"].as_u64()).map(|m| m as u32);
                    self.dungeon_map = Some((place, id));
                }
                Some((self.dungeon_map.as_ref()?.1?, dfo_quest::bind::SITE_DUNGEON, 0))
            }
            _ => None,
        }
    }

    /// addQuestResourceObjects at the site stood in: a building's room (the Building site, its key) or a dungeon (the
    /// Dungeon site, key 0, its map's id); each new Person stood through standNPC, each stood one whose quest let it go
    /// freed.
    pub fn mount_quests(&mut self, quests: &[Quest]) {
        let Some((map_id, site, key)) = self.quest_site_here() else { return };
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

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_quest::quest::SiteLink;
    use dfo_quest::resource::{Marker, ResourceKind, Site};
    use dfo_quest::Symbol;

    struct Headless;
    impl dfo_quest::World for Headless {}
    struct Zero;
    impl dfo_quest::Dice for Zero {
        fn draw(&mut self, _: &str) -> f64 {
            0.0
        }
    }

    /// A vendored quest whose questor and inn are bound by hand: the inn a site (its type, map and key) whose marker
    /// holds the questor.
    fn quest(site_type: i32, map: i64, key: i64) -> Option<Quest> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/dfu-quests");
        let tables = dfo_quest::QuestTables::from_dir(&root.join("Tables")).ok()?;
        let text = std::fs::read_to_string(root.join("Quests/A0C00Y00.txt")).ok()?;
        let lines: Vec<String> = text.trim_start_matches('\u{feff}').lines().map(str::to_string).collect();
        let mut uid = 0;
        let mut q = dfo_quest::parser::parse(&lines, 0, &tables, &mut Headless, Box::new(Zero), &mut uid).ok()?;
        q.marker_lists.push(vec![Symbol::new("_qgiver_")]);
        let held = q.marker_lists.len() - 1;
        for r in &mut q.resources {
            match &mut r.kind {
                ResourceKind::Person(p) if r.symbol.name == "qgiver" => {
                    p.is_questor = true;
                    p.questor_data.extra.insert("billboardArchiveIndex".into(), 182.into());
                    p.questor_data.extra.insert("billboardRecordIndex".into(), 3.into());
                }
                ResourceKind::Place(p) if r.symbol.name == "inn" => {
                    let selected = Marker { targets: Some(held), pos: [1.0, 0.0, 2.0], ..Marker::default() };
                    p.site = Some(Site { site_type, selected, ..Site::default() });
                }
                _ => {}
            }
        }
        q.site_links.push(SiteLink { place: Symbol::new("_inn_"), site: Some((site_type, map, key, 0)), seq: 0 });
        Some(q)
    }

    #[test]
    fn a_site_links_questor_stands_once_in_its_building() {
        let Some(q) = quest(dfo_quest::bind::SITE_BUILDING, 7, 300) else {
            eprintln!("skipped: the vendored quests are not here");
            return;
        };
        let mut h = InteriorHosts::new(None);
        h.factions = Some(Default::default());
        h.enter_for_test((7, 300));
        let quests = [q];
        h.mount_quests(&quests);
        h.mount_quests(&quests);
        assert_eq!(h.quest_stood.len(), 1, "stood once, however often the mount runs");
        let (p, _) = &h.people[h.quest_stood[0].person];
        assert!(p.quest_person && (p.archive, p.record) == (182, 3) && p.pos == [1.0, 0.0, 2.0]);
    }

    /// A person a quest stands in a dungeon (the Dungeon site, key 0, the map's id) stands there, and nowhere else.
    #[test]
    fn a_site_links_questor_stands_in_its_dungeon() {
        let Some(q) = quest(dfo_quest::bind::SITE_DUNGEON, 9, 0) else {
            eprintln!("skipped: the vendored quests are not here");
            return;
        };
        let mut h = InteriorHosts::new(None);
        h.factions = Some(Default::default());
        let place =
            dfo_intent::Place::Dungeon { px: 2, py: 2, kind: 0, region: String::new(), location: String::new() };
        h.shown = Some(place.clone());
        h.dungeon_map = Some((place, Some(8)));
        let quests = [q];
        h.mount_quests(&quests);
        assert!(h.quest_stood.is_empty(), "another dungeon's person stands nothing here");
        h.dungeon_map.as_mut().unwrap().1 = Some(9);
        h.mount_quests(&quests);
        assert_eq!(h.quest_stood.len(), 1);
        assert!(h.people[h.quest_stood[0].person].0.quest_person);
    }
}
