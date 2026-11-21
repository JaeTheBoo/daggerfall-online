//! What the town talk reads online (hosts/windows/town_talk.rs): the town's building directory (talkTopics.js
//! buildBuildingDirectory through dfo_society talk_buildings), the town's name, the player's sheet and feet, the
//! person's seed and a resident's regard (regardClock.js characterRelations over the save's `LivingWorld` record).

use std::path::Path;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::MapsFile;
use dfo_intent::{Intent, Place, WorldSource};
use dfo_rulestalk::building_names::{generate_building_name, NameOpts};
use dfo_rulestalk::{Building, TownTalk};
use dfo_society::talk_buildings as tb;
use serde_json::Value;

use super::OnlineWorld;
use crate::hosts::windows::town_talk::{npc_seed, TalkCtx, TownTalkHost};

/// The directory's names (townTalk.js nameOpts over buildingNames.js generateBuildingName): the town, the region's
/// name bank, the province's ruler, the halls' and temples' factions and a capital's palace.
struct TownNamer<'a> {
    town: String,
    bank: usize,
    ruler: i64,
    factions: Option<&'a dfo_assets::faction::FactionFile>,
    palace: Option<String>,
}
impl tb::BuildingNamer for TownNamer<'_> {
    fn name(&mut self, seed: i64, t: i64, faction: i64) -> Option<String> {
        let f = self.factions;
        let hall = |id: i64| f.and_then(|f| f.faction(id)).map(|x| x.name.clone());
        let temple = |id: i64| {
            let first = f.and_then(|f| f.faction(id)).and_then(|x| x.children.as_ref()?.first().copied());
            hall(first.unwrap_or(id))
        };
        let o = NameOpts {
            location_name: self.town.clone(),
            name_bank: self.bank,
            regent_ruler: self.ruler,
            faction_id: faction,
            faction_name: Some(&hall),
            temple_name: Some(&temple),
            palace_name: self.palace.clone(),
        };
        Some(generate_building_name(seed, t, &o)).filter(|n| !n.is_empty())
    }
}

/// townTalk.js nameOpts' `palaceName`: TEXT.RSC 475-477 for the three capitals.
fn palace_of(arena2: &Path, town: &str) -> Option<String> {
    let id = match town {
        "Daggerfall" => 475,
        "Wayrest" => 476,
        "Sentinel" => 477,
        _ => return None,
    };
    let b = dfo_scene::build::read_arena2(arena2, "TEXT.RSC").ok()?;
    let t = dfo_assets::text_rsc::TextRsc::load(&b, true).ok()?;
    let v = t.plain_text(id)?;
    Some(v.first()?.trim().trim_end_matches('.').to_string())
}

/// What the town's talk reads past the directory: the region's name and index, its name bank and the organizations.
#[derive(Clone, Default)]
pub struct TownFacts {
    pub region_name: String,
    pub region: i64,
    pub bank: i64,
    pub orgs: Vec<String>,
    /// The town's discovery book id (discovery.js townBookId).
    pub book: String,
}

/// `buildBuildingDirectory(exteriorBuildings, blocks)` for the town at `place`, and its name.
/// Past the Bay the town is the place the world's registry holds there (crate::places::past_location, read on
/// `trace`'s province), not a MAPS row (TAMRIEL-WIDE).
pub fn directory_at(
    arena2: &Path,
    place: &Place,
    save: &Value,
    trace: Option<&crate::world::tamriel_trace::TamrielTrace>,
) -> Option<(String, Vec<Building>, TownFacts)> {
    let Place::Exterior { px, py, region, location } = place else { return None };
    let read = |n: &str| dfo_scene::build::read_arena2(arena2, n).ok();
    let (loc, region_name) = if dfo_terrain::in_bay(*px, *py) {
        // BAY-OWN: a Bay town's own MAPS.BSA row
        let (m, c, p) = (read("MAPS.BSA")?, read("CLIMATE.PAK")?, read("POLITIC.PAK")?);
        let maps = MapsFile::new(&m, &c, &p).ok()?;
        let r = maps.region_index(region)?;
        let reg = maps.region(r).ok()?;
        (maps.location_in(&reg, r, reg.location_by_name(location)?).ok()?, reg.name.clone())
    } else {
        let (loc, r) = crate::places::past_location(arena2, trace, *px, *py).ok()??;
        let name = usize::try_from(r).ok().and_then(|i| dfo_assets::maps::REGION_NAMES.get(i)).map_or("", |n| *n);
        (loc, name.to_string())
    };
    let bb = read("BLOCKS.BSA")?;
    let file = BlocksFile::new(&bb).ok()?;
    let data = |d: &dfo_assets::blocks::BuildingData| tb::BuildingData {
        name_seed: i64::from(d.name_seed),
        service_time_limit: i64::from(d.service_time_limit),
        faction_id: i64::from(d.faction_id),
        sector: i64::from(d.sector),
        location_id: i64::from(d.location_id),
        building_type: i64::from(d.building_type),
        quality: i64::from(d.quality),
        ..Default::default()
    };
    let e = &loc.exterior.exterior_data;
    let (w, h) = (e.width as usize, e.height as usize);
    let (mut blocks, mut dfs) = (Vec::new(), Vec::new());
    for y in 0..h {
        for x in 0..w {
            let Some(df) = e.block_names.get(y * w + x).and_then(|n| file.block_by_name(n).ok()) else { continue };
            let Some(rmb) = df.rmb_block.as_ref() else { continue };
            dfs.push(tb::DfBlock {
                name: df.name.clone(),
                index: df.index as i64,
                own_named_buildings: false,
                building_data_list: rmb.fld_header.building_data_list.iter().map(data).collect(),
                num_block_data_records: Some(usize::from(rmb.fld_header.num_block_data_records)),
                other_names: Some(rmb.fld_header.other_names.clone()),
                sub_records: rmb
                    .sub_records
                    .iter()
                    .map(|s| tb::SubRecord {
                        x_pos: f64::from(s.x_pos),
                        z_pos: f64::from(s.z_pos),
                        ..Default::default()
                    })
                    .collect(),
            });
            // locationLayout.js: a block's origin is its grid cell times RMB_SIDE
            blocks.push(tb::BlockInstance {
                x: x as i32,
                y: y as i32,
                origin_x: x as f64 * tb::RMB_SIDE,
                origin_z: y as f64 * tb::RMB_SIDE,
                df_block: dfs.len() - 1,
            });
        }
    }
    let exterior: Vec<_> = loc.exterior.buildings.iter().map(data).collect();
    let book = super::town::town_book_id(loc.region_index, &loc.name, loc.map_table_data.map_id);
    let found = super::town::found_of(save, &book);
    let factions = crate::hosts::interior::people::factions(arena2).ok();
    // TAMRIEL-WIDE: the region index is 0..70; ship_name_bank reads REGION_NAME_BANKS with Daggerfall's for none
    let region = loc.region_index as i64;
    let bank = dfo_sysb::naval::ship_name_bank::ship_name_bank(region as f64, -1.0, &|_| 0).unwrap_or(0);
    // findFactions(type Province, region)[0].ruler
    let ruler = factions
        .as_ref()
        .and_then(|f| f.factions.iter().find(|x| x.kind == 7 && x.region == region))
        .map_or(0, |x| x.ruler);
    let orgs = dfo_rulesd::systems::topic_tree::INFO_FACTION_IDS
        .iter()
        .map(|id| factions.as_ref().and_then(|f| f.faction(i64::from(*id))).map(|x| x.name.clone()).unwrap_or_default())
        .collect();
    let facts = TownFacts { region_name, region, bank: i64::from(bank), orgs, book: book.clone() };
    let mut namer = TownNamer {
        town: loc.name.clone(),
        bank: bank.max(0) as usize,
        ruler,
        factions: factions.as_ref(),
        palace: palace_of(arena2, &loc.name),
    };
    let dir = tb::build_building_directory(
        &exterior,
        &blocks,
        &dfs,
        loc.location_index as i64,
        &mut tb::NoReplacements,
        &mut namer,
    );
    let out =
        dir.into_iter()
            .map(|d| {
                let key = d.building_key as u32;
                let shown = found.iter().find(|f| f.key == d.building_key).map(|f| {
                    f.custom_name.clone().filter(|_| !f.override_name).unwrap_or_else(|| f.display_name.clone())
                });
                Building {
                    name: shown.or(d.name).unwrap_or_default(),
                    building_type: d.building_type,
                    yard: None,
                    building_key: key,
                    position: d.position,
                }
            })
            .collect();
    Some((loc.name.clone(), out, facts))
}

/// A resident's regard of the character today (regardClock.js characterRelations(rec, ownMinutes, online).regard).
fn regard_of(save: &Value, id: &str) -> Option<f64> {
    let rec = save.pointer("/modData/LivingWorld").filter(|v| !v.is_null())?;
    let own = dfo_sysa::guild_acts::own_minutes(save);
    let rel =
        dfo_society::lw_relations_full::CharacterRelations::new(&rec.to_string(), Box::new(move || own), true, &|| own);
    Some(rel.regard(id))
}

/// discovery.js discoverBuilding's record for a building the talk marked.
pub fn discovery_record(b: &Building) -> Value {
    serde_json::json!({
        "buildingKey": b.building_key,
        "displayName": b.name,
        "factionId": 0,
        "quality": 0,
        "buildingType": b.building_type,
        "lastLockpickAttempt": 0,
        "customUserDisplayName": "",
        "isOverrideName": false,
        "oldDisplayName": null,
    })
}

/// The directory cached by place.
#[derive(Default)]
pub struct TalkDirectory {
    at: Option<Place>,
    town: Option<(String, Vec<Building>, TownFacts)>,
    rsc: Option<&'static [u8]>,
    /// The traced map, for the province past the Bay (read once; None inside when it will not read).
    trace: Option<Option<crate::world::tamriel_trace::TamrielTrace>>,
    /// The rumor mill the talk's "Any news?" reads (read once).
    rumours: Option<Option<crate::panels::rumour_open::TownRumours>>,
}

/// world.js `nameBankHere`: past the Bay the province's bank (tamrielPeople.js `provinceNameBank` over
/// `provinceKeyBeyondBay`), else the region's.
pub fn bank_here(trace: Option<&crate::world::tamriel_trace::TamrielTrace>, px: i32, py: i32, region_bank: i64) -> i64 {
    trace
        .and_then(|t| t.law.province_key_beyond_bay(&t.fit, px, py))
        .and_then(dfo_rulesg::tamriel_people::province_name_bank)
        .map_or(region_bank, i64::from)
}

/// world.js `raceOfCurrentRegion`: the race of the bank (nameHelper.js BANK_TYPES inverted), else Breton.
pub fn race_of_bank(bank: i64) -> &'static str {
    const RACES: [&str; 8] = ["Breton", "Redguard", "Nord", "DarkElf", "HighElf", "WoodElf", "Khajiit", "Imperial"];
    usize::try_from(bank).ok().and_then(|b| RACES.get(b)).copied().unwrap_or("Breton")
}

impl OnlineWorld {
    /// The tick's presses through the town talk's own rows (hosts/windows/town_talk.rs), over the talk the counter
    /// opened. A tavern's drinks are the counter's.
    pub fn town_talk(
        &mut self,
        intents: Vec<Intent>,
        tt: &mut TownTalk,
        host: &mut TownTalkHost,
        dir: &mut TalkDirectory,
        work: &mut crate::hosts::interior::work::Work,
    ) -> Vec<Intent> {
        let Some(met) = self.counter.talk_met().cloned() else {
            return host.step(intents, tt, None, &TalkCtx::default(), None, 0);
        };
        let place = self.world.view().place.clone();
        let save = self.driver.entity.clone().unwrap_or(Value::Null);
        let arena2 = dfo_assets::arena2_path();
        if dir.at != place {
            if let Some(a) = arena2.as_ref() {
                dir.trace.get_or_insert_with(|| crate::world::tamriel_trace::TamrielTrace::load(a).ok());
            }
            let t = dir.trace.as_ref().and_then(Option::as_ref);
            dir.town = match (&arena2, &place) {
                (Some(a), Some(p)) => directory_at(a, p, &save, t),
                _ => None,
            };
            dir.at = place.clone();
        }
        if dir.rsc.is_none() {
            if let Some(b) = arena2.as_ref().and_then(|a| dfo_scene::build::read_arena2(a, "TEXT.RSC").ok()) {
                dir.rsc = Some(Box::leak(b.into_boxed_slice()));
            }
        }
        let rsc = dir.rsc.and_then(|b| dfo_assets::text_rsc::TextRsc::load(b, true).ok());
        let eye = self.world.view().pose.eye;
        let res_id = met.resident.as_ref().and_then(|r| r["id"].as_str()).map(str::to_string);
        let (town_name, directory, mut facts) = dir.town.clone().unwrap_or_default();
        if let Some(a) = arena2.as_ref() {
            let t = dir.trace.get_or_insert_with(|| crate::world::tamriel_trace::TamrielTrace::load(a).ok());
            if let Some((px, py)) = place.as_ref().and_then(Place::pixel) {
                facts.bank = bank_here(t.as_ref(), px, py, facts.bank);
            }
            let m = dir.rumours.get_or_insert_with(|| crate::panels::rumour_open::TownRumours::load(a).ok());
            if let Some(m) = m.as_mut() {
                m.step((self.world.sky_clock().0 / 86_400_000.0).floor() as i64);
            }
        }
        let news = match dir.rumours.as_ref().and_then(Option::as_ref) {
            Some(m) if dir.town.is_some() => m.talk(facts.region),
            _ => Vec::new(),
        };
        let Some(p) = self.world.player_mut() else { return intents };
        let skill = |n: &str| p.skills.iter().find(|s| s.name == n).map_or(0.0, |s| f64::from(s.value));
        let questors: Vec<(String, String)> = work
            .questors(usize::try_from(facts.bank).unwrap_or(0))
            .into_iter()
            .map(|(name, key)| {
                let b = directory.iter().find(|b| i64::from(b.building_key) == key);
                (name, b.map(|b| b.name.clone()).unwrap_or_default())
            })
            .collect();
        let ctx = TalkCtx {
            directory,
            town_name,
            // shortcut: the feet are read in the town's frame as the world's, as town_feed does
            player_pos: [f64::from(eye[0]), f64::from(eye[1]), f64::from(eye[2])],
            personality: f64::from(p.stats[5].0),
            etiquette: skill("Etiquette"),
            streetwise: skill("Streetwise"),
            player_name: p.name.clone(),
            female: p.female,
            race: p.race.clone(),
            regard: res_id.as_deref().and_then(|id| regard_of(&save, id)),
            npc_seed: npc_seed(res_id.as_deref(), met.npc_faction, met.building_type, met.quality),
            npc_name: met.resident.as_ref().and_then(|r| r["name"].as_str()).unwrap_or_default().to_string(),
            region_name: facts.region_name,
            region: facts.region,
            name_bank: facts.bank,
            // talkMacros.js oath: the person's race, else raceOfCurrentRegion
            npc_race: met
                .resident
                .as_ref()
                .and_then(|r| r["race"].as_str())
                .filter(|r| !r.is_empty())
                .map_or_else(|| race_of_bank(facts.bank).to_string(), str::to_string),
            orgs: facts.orgs,
            // the town's questor pool (npcSession.js npcsWithWork), named, each building by the directory's word
            work_available: !questors.is_empty(),
            questors,
            questor: work.selected(),
            news,
        };
        let seed = self.born.elapsed().as_nanos() as u64;
        let out = host.step(intents, tt, p.talk.as_mut(), &ctx, rsc.as_ref(), seed);
        // setRandomQuestor: the talk's draw is the pool's standing questor (and the quest stands' person)
        if let Some(i) = host.questor_drawn {
            work.select(i);
        }
        let found: Vec<u32> = std::mem::take(&mut host.discovered);
        if !found.is_empty() {
            self.discover(dir, &found);
        }
        out
    }

    /// discovery.js `discoverBuilding(townBookId(...), building)` for each building a `%hnt` marked: the record
    /// written to the save's discovery book (a client field) and checkpointed home. One already found is kept.
    fn discover(&mut self, dir: &TalkDirectory, keys: &[u32]) {
        let Some((_, directory, facts)) = dir.town.as_ref() else { return };
        let book = facts.book.clone();
        let Some(save) = self.driver.entity_mut() else { return };
        for k in keys {
            let Some(b) = directory.iter().find(|b| b.building_key == *k) else { continue };
            let slot = &mut save["discovery"]["buildings"][book.as_str()][k.to_string()];
            if slot.is_object() {
                continue;
            }
            *slot = discovery_record(b);
        }
        let now = self.driver.clock();
        self.driver.checkpoint(now);
    }

    // pkg-winrows-talkctx
    /// The talk's resident regard and the town's name, for the legacy press's ctx (legacyHost.js topicRows).
    pub fn talk_ctx_of(&self, talk: Option<&dfo_intent::Talk>, dir: &TalkDirectory) -> (f64, String) {
        let res: Option<Value> = talk.and_then(|t| t.resident.as_deref()).and_then(|r| serde_json::from_str(r).ok());
        let regard = res.as_ref().and_then(|r| self.resident_regard(r));
        let town = dir.town.as_ref().map(|t| t.0.clone()).unwrap_or_default();
        (regard.unwrap_or(0.0), town)
    }
    // pkg-winrows-talkctx end

    /// A resident's regard of the character today, for the legacy rows (talkTopics' `lay`).
    pub fn resident_regard(&self, res: &Value) -> Option<f64> {
        let save = self.driver.entity.as_ref()?;
        regard_of(save, res["id"].as_str()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bank_and_race_past_the_bay() {
        assert_eq!((race_of_bank(2), race_of_bank(7), race_of_bank(-1)), ("Nord", "Imperial", "Breton"));
        assert_eq!(bank_here(None, 1600, -300, 0), 0);
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Ok(t) = crate::world::tamriel_trace::TamrielTrace::load(&a).map_err(|e| eprintln!("trace: {e}, skipped"))
        else {
            return;
        };
        // Skyrim's people are Nords; a Bay pixel keeps its region's bank
        assert_eq!(bank_here(Some(&t), 1600, -300, 0), 2);
        assert_eq!(bank_here(Some(&t), 207, 213, 1), 1);
    }

    // pkg-winrows-pastbay
    #[test]
    fn a_town_past_the_bay_has_its_directory() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Ok(bake) = dfo_scene::places::PlacesBake::load_default() else { return };
        let t = crate::world::tamriel_trace::TamrielTrace::load(&a).ok();
        // an Arena city-state past the Bay: its template's buildings named under its own name and province
        let p = bake.arena.iter().find(|p| p.kind == "city-state" && !dfo_terrain::in_bay(p.bx, p.by)).unwrap();
        let place = Place::Exterior { px: p.bx, py: p.by, region: String::new(), location: p.name.clone() };
        let (name, dir, facts) = directory_at(&a, &place, &Value::Null, t.as_ref()).expect("a directory");
        assert_eq!(name, p.name);
        assert!(!dir.is_empty(), "buildings listed");
        if t.is_some() {
            assert!((62..=70).contains(&facts.region), "a province's region, not the Bay's: {}", facts.region);
        }
        // a Bay town still reads its MAPS.BSA row
        let bay = Place::Exterior { px: 207, py: 213, region: "Daggerfall".into(), location: "Daggerfall".into() };
        assert!(directory_at(&a, &bay, &Value::Null, None).is_some_and(|d| !d.1.is_empty()));
    }
}
