//! The room's people lane (src/scenes/worldModes.js the people's `createPopulationLane({ laneName: 'people' })` and
//! its frame's offer loop; src/characters/npcBodies.js NPC_BODY_TIERS; src/characters/peopleBodies.js personLook): the
//! nearest of the room's people stand in a dressed body, the rest keep their billboard, and the marks read each
//! body's height (npcBodies.js lane `heightOf`).
//!
//! The JS stands a Morrowind rig (net/peer/peerBodies.js); this client has no rig lane, so a body is the peers' doll
//! (crate::sprites dolls, doll.rs peer_player) dressed from the same look, and its height is the doll's.
// shortcut: the doll stands for the Morrowind rig, so the height is the peers' PEER_HEIGHT and not the rig's
// `size.h + xml.y / xml.scale`; the tier is Near (the JS default) until the client has the Features page's setting.

use dfo_actors::enemy::static_npc::{static_npc_data, FactionLookup, FactionRow, PersonRecord};
use dfo_assets::faction::FactionFile;
use dfo_mobiles::people_bodies::{self as pb, PersonData};
use serde_json::{json, Value};

use super::doors::RoomPerson;

/// NPC_BODY_TIERS.near: the most bodies and the range they stand to (scene metres).
pub const NEAR_MAX: usize = 12;
pub const NEAR_RANGE: f64 = 30.0;
/// StaticNPC.IsChildNPCData's children faction.
const CHILDREN_FACTION_ID: i32 = 514;

/// The room's lane: each person's look (None: they keep their billboard), and who stands this frame.
#[derive(Debug, Default)]
pub struct Bodies {
    pub looks: Vec<Option<Value>>,
    pub standing: Vec<bool>,
}

struct Lookup<'a>(&'a FactionFile);
impl FactionLookup for Lookup<'_> {
    fn faction(&self, id: i32) -> Option<FactionRow> {
        let f = self.0.factions.iter().find(|f| f.id == i64::from(id))?;
        Some(FactionRow { race: f.race as i32, kind: f.kind as i32, name: f.name.clone() })
    }
}

/// The where of the room: the street's map, location and region, and the building's key.
#[derive(Clone, Copy, Debug, Default)]
pub struct RoomKeys {
    pub map_id: i32,
    pub location: i32,
    pub building_key: i32,
    /// REGION_RACES' race of the street's region (+1), 0 where it is not known.
    pub region_race: i32,
}

/// personLook over a room's person: staticNpcData with the room's keys, then the wardrobe's dress.
pub fn look_of(p: &RoomPerson, file: &FactionFile, k: RoomKeys) -> Option<Value> {
    let pn = PersonRecord {
        raw_x: p.raw[0],
        raw_y: p.raw[1],
        raw_z: p.raw[2],
        flags: i32::from(p.flags),
        faction_id: p.faction_id as i32,
        texture_archive: i32::from(p.archive),
        texture_record: i32::from(p.record),
        position: p.position as i32,
    };
    let d = static_npc_data(&pn, k.map_id, k.location, k.building_key, Some(&Lookup(file)), k.region_race, 0);
    let child = dfo_actors::enemy::static_npc::is_child_npc_texture(pn.texture_archive, pn.texture_record)
        || d.faction_id == CHILDREN_FACTION_ID;
    let data = PersonData {
        child,
        quest_person: p.quest_person,
        npc_flat: dfo_scene::castles::is_npc_flat(p.archive),
        female: d.gender == 1,
        name_seed: d.name_seed,
        hash: d.hash,
        race: i64::from(d.race),
    };
    let row = file.factions.iter().find(|f| f.id == i64::from(d.faction_id)).map(|f| pb::FactionRow {
        ty: Some(f.kind as i32),
        sgroup: Some(f.sgroup as i32),
        ggroup: Some(f.ggroup as i32),
        race: Some(f.race as f64),
        region: Some(f.region as f64),
    });
    let ask = pb::person_look(Some(&data), row.as_ref(), None)?;
    let dressed =
        dfo_rulesc::characters::wardrobe::dress_person(Some(ask.role), Some(ask.gender), f64::from(ask.seed), ask.cut)?;
    Some(json!({ "race": ask.race, "gender": ask.gender, "faceIndex": ask.face_index, "items": dressed.items }))
}

impl Bodies {
    /// The room's people read once: each one's look.
    pub fn of(people: &[RoomPerson], file: &FactionFile, k: RoomKeys) -> Bodies {
        let looks: Vec<_> = people.iter().map(|p| look_of(p, file, k)).collect();
        Bodies { standing: vec![false; looks.len()], looks }
    }

    /// The lane's frame: the nearest NEAR_MAX people with a look, within NEAR_RANGE of the eye, stand.
    pub fn frame(&mut self, people: &[RoomPerson], active: &[bool], eye: [f64; 3]) {
        let mut near: Vec<(usize, f64)> = people
            .iter()
            .enumerate()
            .filter(|(i, _)| self.looks.get(*i).is_some_and(Option::is_some) && active.get(*i) == Some(&true))
            .map(|(i, p)| (i, (0..3).map(|c| (p.pos[c] - eye[c]).powi(2)).sum::<f64>().sqrt()))
            .filter(|(_, d)| *d <= NEAR_RANGE)
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        self.standing = vec![false; people.len()];
        for (i, _) in near.into_iter().take(NEAR_MAX) {
            self.standing[i] = true;
        }
    }

    /// The lane's `heightOf`: the standing body's height, 0 for one who keeps a billboard.
    pub fn height_of(&self, i: usize) -> f64 {
        if self.standing.get(i) == Some(&true) {
            crate::hosts::peers::PEER_HEIGHT
        } else {
            0.0
        }
    }

    /// The standing bodies as the peers' dolls draw them: (id, look, feet).
    pub fn dolls(&self, people: &[RoomPerson]) -> Vec<(String, Value, [f64; 3])> {
        let stood = self.standing.iter().enumerate().filter(|(_, s)| **s);
        stood
            .filter_map(|(i, _)| Some((format!("room:{i}"), self.looks.get(i)?.clone()?, people.get(i)?.pos)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_with_a_look_stand_and_only_they_have_a_height() {
        let p = |z: f64| RoomPerson { pos: [0.0, 0.0, z], ..test_person() };
        let people: Vec<_> = (0..20).map(|i| p(i as f64)).chain([p(40.0)]).collect();
        let mut b = Bodies { looks: vec![Some(json!({})); people.len()], standing: vec![] };
        b.looks[0] = None;
        b.frame(&people, &vec![true; people.len()], [0.0; 3]);
        assert_eq!(b.height_of(0), 0.0);
        assert!((1..=NEAR_MAX).all(|i| b.height_of(i) > 0.0));
        assert_eq!(b.height_of(NEAR_MAX + 1), 0.0);
        assert_eq!(b.height_of(20), 0.0);
        assert_eq!(b.dolls(&people).len(), NEAR_MAX);
    }

    #[test]
    fn a_child_keeps_its_billboard() {
        let child = RoomPerson { faction_id: 514.0, ..test_person() };
        assert_eq!(look_of(&child, &FactionFile::default(), RoomKeys::default()), None);
    }

    fn test_person() -> RoomPerson {
        RoomPerson {
            pos: [0.0; 3],
            archive: 182,
            record: 0,
            faction_id: 0.0,
            position: 0,
            raw: [0; 3],
            flags: 0,
            quest_person: false,
        }
    }
}
