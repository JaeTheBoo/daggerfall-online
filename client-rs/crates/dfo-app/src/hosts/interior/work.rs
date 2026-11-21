//! The town's work pool, as the marks read it: npcSession's npcsWithWork (src/systems/npcSession.js
//! buildQuestorPool over townTalk.js questorCandidateBuildings), built once a location from the town's buildings and
//! their people, and the mark's question isNpcOfferingQuest (src/scenes/world.js the marks' `offersWork`).
//!
//! CLIENT-DECIDES: none. The pool only says which people wear the work mark; the quest a talk offers stays the
//! server's.
// shortcut: each building's name is left empty here: the talk names it from its own directory by the building key.

use std::path::Path;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::faction::FactionFile;
use dfo_intent::Place;
use dfo_scene::build::read_arena2;
use dfo_sysb::nr::npc_session::{Faction, NpcDeps, NpcSession};
use serde_json::{json, Value};

/// The town's pool: the session holding npcsWithWork and the location it was built for.
#[derive(Debug, Default)]
pub struct Work {
    pub session: NpcSession,
    /// The location index the pool and the marks' seeds read; None until a town is read.
    pub location: Option<i64>,
}

/// The session's host: FACTION.TXT and the town's region and location.
struct Deps<'a> {
    file: &'a FactionFile,
    region: i64,
    location: i64,
}

impl NpcDeps for Deps<'_> {
    fn faction(&self, id: f64) -> Option<Faction> {
        let f = self.file.factions.iter().find(|f| f.id as f64 == id)?;
        let n = |v: i64| v as f64;
        Some(Faction {
            id: n(f.id),
            parent: n(f.parent),
            kind: n(f.kind),
            rep: n(f.rep),
            sgroup: n(f.sgroup),
            ggroup: n(f.ggroup),
            name: f.name.clone(),
            allies: [n(f.ally1), n(f.ally2), n(f.ally3)],
            enemies: [n(f.enemy1), n(f.enemy2), n(f.enemy3)],
            face: n(f.face),
            flat1: n(f.flat1),
            flat2: n(f.flat2),
        })
    }
    // getPeopleOfCurrentRegion and getCourtOfCurrentRegion: the region's one such faction, else 0
    fn people_of_current_region(&self) -> f64 {
        self.one(dfo_society::talk_world::people_of_region)
    }
    fn court_of_current_region(&self) -> f64 {
        self.one(dfo_society::talk_world::court_of_region)
    }
    fn current_location_index(&self) -> f64 {
        self.location as f64
    }
}

impl Deps<'_> {
    fn one(
        &self,
        pick: for<'f> fn(&'f [dfo_society::talk_world::Faction], i64) -> Option<&'f dfo_society::talk_world::Faction>,
    ) -> f64 {
        let list: Vec<_> = self
            .file
            .factions
            .iter()
            .map(|f| dfo_society::talk_world::Faction {
                id: f.id,
                name: f.name.clone(),
                kind: f.kind,
                region: f.region,
                sgroup: f.sgroup,
                ggroup: f.ggroup,
                rep: f.rep as f64,
                children: f.children.clone().unwrap_or_default(),
                ruler: f.ruler,
                race: f.race,
                ruler_name_seed: 0,
            })
            .collect();
        pick(&list, self.region).map_or(0.0, |f| f.id as f64)
    }
}

/// staticNpcData's nameSeed: the record's position over the building key and the location index.
pub fn name_seed(position: u32, building_key: i64, location: i64) -> i64 {
    i64::from((position as i32) ^ (building_key.wrapping_add(location) as i32))
}

impl Work {
    /// Builds the pool for the town `street` (buildQuestorPool: once a location). A town that will not read leaves
    /// the pool as it was.
    pub fn read_town(&mut self, arena2: &Path, street: &Place, file: &FactionFile, rolls: &mut dyn FnMut() -> f64) {
        let Ok(Some(loc)) = crate::places::bay_row(arena2, street) else { return };
        let location = loc.location_index as i64;
        if self.location == Some(location) {
            return;
        }
        let Ok(buildings) = town_buildings(arena2, &loc, location) else { return };
        let deps = Deps { file, region: loc.region_index as i64, location };
        self.session.build_questor_pool(&deps, &buildings, rolls);
        self.location = Some(location);
    }

    /// isNpcOfferingQuest for a room's person: the seed the marks mint (world.js `offersWork`: staticNpcData with the
    /// location index and no building key).
    pub fn offers(&self, position: u32) -> bool {
        let Some(location) = self.location else { return false };
        let file = FactionFile::default();
        let deps = Deps { file: &file, region: -1, location };
        self.session.is_npc_offering_quest(&deps, name_seed(position, 0, location) as f64)
    }
}

impl Work {
    /// The pool's questors in its order: each one's name (getQuestorName: srand(nameSeed), then fullName over the
    /// region's bank and the questor's gender) and the building key the talk names its building by.
    pub fn questors(&self, bank: usize) -> Vec<(String, i64)> {
        let pool = &self.session.npcs_with_work;
        pool.iter()
            .map(|(seed, q)| {
                let mut rng = dfo_items::dfrandom::DfRandom::new(*seed as i64 as u32);
                let female = q.npc["gender"] == 1;
                let name = dfo_items::painting::full_name(&mut rng, bank, female, "sen");
                (name, q.npc["buildingKey"].as_i64().unwrap_or(0))
            })
            .collect()
    }

    /// The index of the standing questor (selectedNpcWorkKey) in the pool.
    pub fn selected(&self) -> usize {
        let s = &self.session;
        s.npcs_with_work.iter().position(|(k, _)| *k == s.selected_npc_work_key).unwrap_or(0)
    }

    /// The talk drew questor `i` (setRandomQuestor's pick): it stands.
    pub fn select(&mut self, i: usize) {
        if let Some((k, _)) = self.session.npcs_with_work.get(i) {
            self.session.selected_npc_work_key = *k;
        }
    }
}

/// questorCandidateBuildings' feed in the JSON buildQuestorPool reads: each building of the town's blocks with its
/// people (`nameSeed`, `factionID`, `isChild`).
fn town_buildings(arena2: &Path, loc: &dfo_assets::maps::Location, location: i64) -> Result<Vec<Value>, String> {
    let grid = dfo_scene::build::bay_town_grid(loc);
    let bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&bytes).map_err(|e| e.0)?;
    let mut out = Vec::new();
    for y in 0..grid.height {
        for x in 0..grid.width {
            let Some(raw) = grid.block_names.get(y * grid.width + x) else { continue };
            let name = blocks.check_name(raw);
            let Some(index) = (!name.is_empty()).then(|| blocks.block_index(&name)).flatten() else { continue };
            let Ok(block) = blocks.block(index) else { continue };
            let Some(rmb) = &block.rmb_block else { continue };
            let fh = &rmb.fld_header;
            let n = fh.building_data_list.len().min(fh.num_block_data_records as usize);
            for (i, b) in fh.building_data_list[..n].iter().enumerate() {
                let key = dfo_society::talk::make_building_key(x as i32, y as i32, i as i32);
                let people = rmb.sub_records.get(i).map_or(&[][..], |s| &s.interior.block_people_records[..]);
                let npcs: Vec<Value> = people
                    .iter()
                    .map(|p| {
                        let child = dfo_actors::enemy::static_npc::is_child_npc_texture(
                            i32::from(p.texture_archive),
                            i32::from(p.texture_record),
                        ) || p.faction_id == 514;
                        json!({ "nameSeed": name_seed(p.position as u32, key, location),
                            "factionID": p.faction_id, "isChild": child,
                            "gender": if p.flags & 32 == 32 { 1 } else { 0 } })
                    })
                    .collect();
                let bt = i64::from(b.building_type);
                out.push(json!({
                    "buildingType": bt,
                    "buildingKey": key,
                    "isNamedBuilding": dfo_society::talk_buildings::is_named_building_type(bt),
                    "buildingName": "",
                    "factionId": b.faction_id,
                    "npcs": npcs,
                }));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seed_is_the_position_over_the_key_and_the_location() {
        assert_eq!(name_seed(0x1234, 0, 7), 0x1234 ^ 7);
        assert_eq!(name_seed(5, 100, 7), 5 ^ 107);
    }

    #[test]
    fn a_seed_in_the_pool_offers_work_and_no_town_offers_none() {
        let mut w = Work::default();
        assert!(!w.offers(5));
        w.location = Some(7);
        let q = dfo_sysb::nr::npc_session::Questor { npc: json!({}), social_group: 0.0, building_name: String::new() };
        w.session.npcs_with_work.push((name_seed(5, 0, 7) as f64, q));
        assert!(w.offers(5) && !w.offers(6));
    }
}
