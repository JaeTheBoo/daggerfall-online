//! What the town talk reads online (hosts/windows/town_talk.rs): the town's building directory (talkTopics.js
//! buildBuildingDirectory through dfo_society talk_buildings), the town's name, the player's sheet and feet, the
//! person's seed and a resident's regard (regardClock.js characterRelations over the save's `LivingWorld` record).

use std::path::Path;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::MapsFile;
use dfo_intent::{Intent, Place, WorldSource};
use dfo_rulestalk::{Building, TownTalk};
use dfo_society::talk_buildings as tb;
use serde_json::Value;

use super::OnlineWorld;
use crate::hosts::windows::town_talk::{npc_seed, TalkCtx, TownTalkHost};

/// The directory's names: a found building's from the discovery book.
// shortcut: generateBuildingName (buildingNames.js) is not ported; a building not found yet is named by its group.
// Name every building once the namer reaches Rust.
struct GroupNames;
impl tb::BuildingNamer for GroupNames {
    fn name(&mut self, _seed: i64, t: i64, _faction: i64) -> Option<String> {
        let label = dfo_society::talk::TOPIC_CATEGORIES.iter().find(|(k, _)| *k == t).map(|(_, c)| *c);
        Some(label.unwrap_or("Building").to_string())
    }
}

/// `buildBuildingDirectory(exteriorBuildings, blocks)` for the town at `place`, and its name.
pub fn directory_here(arena2: &Path, place: &Place, save: &Value) -> Option<(String, Vec<Building>)> {
    let Place::Exterior { region, location, .. } = place else { return None };
    let read = |n: &str| dfo_scene::build::read_arena2(arena2, n).ok();
    let (m, c, p) = (read("MAPS.BSA")?, read("CLIMATE.PAK")?, read("POLITIC.PAK")?);
    let maps = MapsFile::new(&m, &c, &p).ok()?;
    let r = maps.region_index(region)?;
    let reg = maps.region(r).ok()?;
    let loc = maps.location_in(&reg, r, reg.location_by_name(location)?).ok()?;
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
    let mut namer = GroupNames;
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
    Some((loc.name.clone(), out))
}

/// A resident's regard of the character today (regardClock.js characterRelations(rec, ownMinutes, online).regard).
fn regard_of(save: &Value, id: &str) -> Option<f64> {
    let rec = save.pointer("/modData/LivingWorld").filter(|v| !v.is_null())?;
    let own = dfo_sysa::guild_acts::own_minutes(save);
    let rel =
        dfo_society::lw_relations_full::CharacterRelations::new(&rec.to_string(), Box::new(move || own), true, &|| own);
    Some(rel.regard(id))
}

/// The directory cached by place.
#[derive(Default)]
pub struct TalkDirectory {
    at: Option<Place>,
    town: Option<(String, Vec<Building>)>,
    rsc: Option<&'static [u8]>,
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
    ) -> Vec<Intent> {
        let Some(met) = self.counter.talk_met().cloned() else {
            return host.step(intents, tt, None, &TalkCtx::default(), None, 0);
        };
        let place = self.world.view().place.clone();
        let save = self.driver.entity.clone().unwrap_or(Value::Null);
        let arena2 = dfo_assets::arena2_path();
        if dir.at != place {
            dir.town = match (&arena2, &place) {
                (Some(a), Some(p)) => directory_here(a, p, &save),
                _ => None,
            };
            dir.at = place;
        }
        if dir.rsc.is_none() {
            if let Some(b) = arena2.as_ref().and_then(|a| dfo_scene::build::read_arena2(a, "TEXT.RSC").ok()) {
                dir.rsc = Some(Box::leak(b.into_boxed_slice()));
            }
        }
        let rsc = dir.rsc.and_then(|b| dfo_assets::text_rsc::TextRsc::load(b, true).ok());
        let eye = self.world.view().pose.eye;
        let res_id = met.resident.as_ref().and_then(|r| r["id"].as_str()).map(str::to_string);
        let (town_name, directory) = dir.town.clone().unwrap_or_default();
        let Some(p) = self.world.player_mut() else { return intents };
        let skill = |n: &str| p.skills.iter().find(|s| s.name == n).map_or(0.0, |s| f64::from(s.value));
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
        };
        let seed = self.born.elapsed().as_nanos() as u64;
        host.step(intents, tt, p.talk.as_mut(), &ctx, rsc.as_ref(), seed)
    }
}
