//! The marks over the heads of the people who do something, stood in the client (src/scenes/npcMarksHost.js
//! createNpcMarks; its law dfo-hosts `npc_marks`): each frame the people offered are placed, nearest first, while the
//! player's setting has them on (npcMarksOn: `npcMarks` not false).
//!
//! A room's people are offered ([`room_candidates`]: markKindOf over each one's click route, staticNpcRouteIn and
//! routeMark, against FACTION.TXT and the room's building). Only bodies the people lane stands are marked (a classic
//! sprite's picture is its own mark): each candidate's height is its body's (bodies.rs), 0 for a billboard.

use std::collections::BTreeMap;

use dfo_hosts::npc_marks::{mark_kind, place_marks, MarkAsk, MarkCandidate, MarkKind, NpcMark};
use dfo_society::guild_service_flow::{static_npc_route, NpcRoute, RouteBuilding, RouteFaction};

use crate::hosts::exterior::HostFrame;

/// The people offered this frame and the marks placed.
#[derive(Debug, Default)]
pub struct NpcMarks {
    pub people: Vec<MarkCandidate>,
    pub marks: Vec<NpcMark>,
}

/// npcMarksOn: the player's `npcMarks` setting, on unless set false.
pub fn marks_on(store: &crate::store::Store) -> bool {
    !store.get("pref:npcMarks", "true").eq_ignore_ascii_case("false")
}

/// FACTION.TXT as the route and the guilds read it.
pub type FactionDict = BTreeMap<i64, dfo_sheet::faction::Faction>;

/// FACTION.TXT: the sheet's records (the guilds' dict) and each one's social group (the route's).
#[derive(Clone, Debug, Default)]
pub struct Factions {
    pub dict: FactionDict,
    pub sgroup: BTreeMap<i64, i64>,
}

/// FACTION.TXT's records in the sheet's shape.
pub fn factions(file: &dfo_assets::faction::FactionFile) -> Factions {
    let f = |a: &dfo_assets::faction::Faction| dfo_sheet::faction::Faction {
        id: a.id,
        rep: a.rep as f64,
        power: a.power as f64,
        flags: a.flags,
        parent: a.parent,
        faction_type: a.kind,
        ggroup: a.ggroup,
        ally1: a.ally1,
        ally2: a.ally2,
        ally3: a.ally3,
        enemy1: a.enemy1,
        enemy2: a.enemy2,
        enemy3: a.enemy3,
        children: a.children.clone(),
    };
    Factions {
        dict: file.factions.iter().map(|a| (a.id, f(a))).collect(),
        sgroup: file.factions.iter().map(|a| (a.id, a.sgroup)).collect(),
    }
}

/// staticNpcRouteIn's building doors (shopStock.js isShop, isRepairShop; the bank and the tavern).
struct RoomBuilding;
impl RouteBuilding for RoomBuilding {
    fn is_shop(&self, t: i64) -> bool {
        dfo_sysa::building_locks::is_shop(t as f64)
    }
    fn is_repair_shop(&self, t: i64) -> bool {
        // BUILDING_TYPES Armorer, GeneralStore, WeaponSmith
        matches!(t, 2 | 9 | 13)
    }
    fn is_bank(&self, t: i64) -> bool {
        t == 3
    }
    fn is_tavern(&self, t: i64) -> bool {
        t == 15
    }
}

/// npcMarksHost.js staticNpcRouteIn then routeMark: a merchant's coin, a guild's gem where a guild answers, the
/// coven's gem, none for talk. None too before the person's faction row is in (L1).
pub fn route_mark(npc_faction_id: i64, building: Option<super::context::Building>, fs: &Factions) -> Option<MarkKind> {
    let dict = &fs.dict;
    let row = |id: i64| {
        let sgroup = fs.sgroup.get(&id).copied().unwrap_or(0);
        dict.get(&id).map(|f| RouteFaction { id: f.id, ggroup: f.ggroup, sgroup, faction_type: f.faction_type })
    };
    let npc = row(npc_faction_id)?;
    let bf = building.map_or(0, |b| b.faction_id as i64);
    let route = static_npc_route(
        npc_faction_id,
        Some(&npc),
        if bf != 0 { row(bf) } else { None }.as_ref(),
        building.map_or(-1, |b| b.building_type as i64),
        building.is_some(),
        &RoomBuilding,
    );
    match route {
        NpcRoute::Merchant { .. } => Some(MarkKind::Merchant),
        NpcRoute::GuildService { guild_group, building_faction_id } => {
            dfo_society::guilds::create_guild_for_group(guild_group, building_faction_id, Some(dict))
                .map(|_| MarkKind::Service)
        }
        NpcRoute::WitchesCoven => Some(MarkKind::Service),
        NpcRoute::Talk { .. } => None,
    }
}

/// arenaCity.js ARENA_GATE_PEOPLE whose role is among npcMarksHost.js ARENA_OFFICES: (position, archive, record).
const ARENA_OFFICE_PEOPLE: [(u32, u16, u16); 4] =
    [(0x4152_4e01, 183, 5), (0x4152_4e04, 182, 25), (0x4152_4e05, 182, 28), (0x4152_4e06, 182, 24)];

/// arenaOfficer: the person holds an arena office (arenaGatePersonOf's role among ARENA_OFFICES).
pub fn arena_officer(p: &super::doors::RoomPerson) -> bool {
    ARENA_OFFICE_PEOPLE.iter().any(|&(pos, a, r)| p.position == pos && p.archive == a && p.record == r)
}

/// The pools a person's mark is read against beyond the route: the factions a live quest holds a person of
/// (questMarked: an Individual's QuestResourceBehaviour, DaggerfallInterior.AddPeople).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pools {
    pub quest_factions: Vec<i64>,
}

/// FactionFile.FactionTypes.Individual.
const INDIVIDUAL: i64 = 4;

/// The room's people as the marks' candidates, standing ones only, each with no body height (no lane).
pub fn room_candidates(
    people: &[(super::doors::RoomPerson, super::context::InteriorPerson)],
    building: Option<super::context::Building>,
    fs: &Factions,
    pools: &Pools,
    work: &super::work::Work,
) -> Vec<MarkCandidate> {
    people
        .iter()
        .enumerate()
        .filter_map(|(i, (p, host))| {
            let ask = MarkAsk {
                unreachable: !host.is_active(),
                route: route_mark(p.faction_id as i64, building, fs),
                arena_officer: arena_officer(p),
                quest: {
                    let id = p.faction_id as i64;
                    let individual = fs.dict.get(&id).is_some_and(|f| f.faction_type == INDIVIDUAL);
                    // a person a quest stood wears the quest's mark (npcMarks.gather's questFlats)
                    p.quest_person || (individual && pools.quest_factions.contains(&id))
                },
                // the work pool's questor (world.js offersWork), where the person's faction is known
                offers_work: fs.dict.contains_key(&(p.faction_id as i64)) && work.offers(p.position),
            };
            let kind = mark_kind(&ask)?;
            Some(MarkCandidate { id: format!("room:{i}"), kind, feet: p.pos, height: 0.0 })
        })
        .collect()
}

impl NpcMarks {
    pub fn step(&mut self, f: &HostFrame) {
        self.marks = match marks_on(f.store) {
            // shortcut: the bob runs still under neither reduced-motion reader; read the setting once the client has one.
            true => place_marks(&self.people, f.eye, f.wall_ms / 1000.0, false),
            false => Vec::new(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_hosts::npc_marks::MarkKind;

    #[test]
    fn a_rooms_merchant_is_offered_with_no_body_and_so_no_mark() {
        let mut fs = Factions::default();
        let f = dfo_sheet::faction::Faction { id: 500, ..Default::default() };
        fs.dict.insert(500, f);
        fs.sgroup.insert(500, 1);
        let shop = Some(super::super::context::Building {
            building_type: 2.0,
            faction_id: 0.0,
            quality: 1.0,
            ..Default::default()
        });
        assert_eq!(route_mark(500, shop, &fs), Some(MarkKind::Merchant));
        assert_eq!(route_mark(501, shop, &fs), None, "no faction row: no mark");
        let tavern = Some(super::super::context::Building {
            building_type: 15.0,
            faction_id: 0.0,
            quality: 1.0,
            ..Default::default()
        });
        assert_eq!(route_mark(500, tavern, &fs), Some(MarkKind::Merchant));
        let p = super::super::doors::RoomPerson {
            pos: [0.0, 0.0, 3.0],
            archive: 182,
            record: 0,
            faction_id: 500.0,
            position: 0,
            raw: [0; 3],
            flags: 0,
            quest_person: false,
        };
        let host = super::super::context::InteriorPerson { faction_id: 500.0, active: Some(true) };
        let c = room_candidates(&[(p.clone(), host.clone())], shop, &fs, &Pools::default(), &Default::default());
        assert_eq!((c.len(), c[0].height), (1, 0.0));
        assert!(place_marks(&c, [0.0, 1.7, 0.0], 0.0, false).is_empty(), "a classic sprite wears no mark");
        // an Individual a live quest holds is the quest's; the arena's herald holds an office
        fs.dict.insert(600, dfo_sheet::faction::Faction { id: 600, faction_type: 4, ..Default::default() });
        let q = super::super::doors::RoomPerson { faction_id: 600.0, ..p.clone() };
        let pools = Pools { quest_factions: vec![600] };
        let c = room_candidates(&[(q, host.clone())], None, &fs, &pools, &Default::default());
        assert_eq!(c[0].kind, MarkKind::Quest);
        let herald = super::super::doors::RoomPerson { archive: 183, record: 5, position: 0x4152_4e01, ..p.clone() };
        assert!(arena_officer(&herald) && !arena_officer(&p));
    }

    #[test]
    fn an_offered_person_is_marked_until_the_setting_is_off() {
        let view = dfo_intent::WorldView::default();
        let mut store = crate::store::Store::default();
        let mut m = NpcMarks::default();
        m.people.push(MarkCandidate { id: "a".into(), kind: MarkKind::Merchant, feet: [0.0, 0.0, 5.0], height: 1.8 });
        let f = crate::hosts::interior::tests::frame(&view, &store, [0.0, 1.7, 0.0]);
        m.step(&f);
        assert_eq!(m.marks.len(), 1);
        store.set("pref:npcMarks", "false".into());
        let f = crate::hosts::interior::tests::frame(&view, &store, [0.0, 1.7, 0.0]);
        m.step(&f);
        assert!(m.marks.is_empty());
    }
}
