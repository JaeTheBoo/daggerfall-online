//! The people standing in a building's room and what a press on one opens: the room's people records
//! (src/characters/interiorPeople.js collectInteriorPeople), the eye's ray meeting one (src/player/activate.js
//! STATIC_NPC_ACTIVATION_DISTANCE), and the click's route (src/scenes/npcMarksHost.js staticNpcRouteIn over
//! dfo-society's `static_npc_route`, the building read from the block's FLD building list as DFU's
//! RMBLayout.GetBuildingData reads it).
//!
//! The route only says which window the press opens. The windows' rows and every outcome stay the server's.

use std::path::Path;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::faction::FactionFile;
use dfo_scene::build::read_arena2;
use dfo_scene::GLOBAL_SCALE;
use dfo_society::guild_service_flow::{static_npc_route, NpcRoute, RouteBuilding, RouteFaction};
use dfo_sysa::building_locks::types as bt;

/// src/player/activate.js `STATIC_NPC_ACTIVATION_DISTANCE` (256 classic units).
pub const PERSON_REACH: f64 = 256.0 * GLOBAL_SCALE;
/// src/scenes/townTalk.js `PERSON_HIT_RADIUS` and `PERSON_HIT_HEIGHT`: the box a press meets a person in.
const HIT_RADIUS: f64 = 0.45;
const HIT_HEIGHT: f64 = 1.8;

/// One person of a room, in the room's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Person {
    /// The record's point (the billboard's middle, as dfo-scene lays a room's flats).
    pub at: [f64; 3],
    pub faction_id: i64,
}

/// A room's people and its building's record (`factionId`, `buildingType`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomPeople {
    pub people: Vec<Person>,
    pub building_faction: i64,
    pub building_type: i64,
    /// pkg-dungeon: the building's quality (BuildingSummary.Quality), for the tavern's menu tier.
    pub quality: f64,
}

/// A press on a person: where the click's route goes, and what it read.
#[derive(Clone, Debug, PartialEq)]
pub struct Met {
    pub route: NpcRoute,
    /// The words a talk with them opens on.
    pub greeting: Vec<String>,
    pub npc_faction: i64,
    pub building_type: i64,
    /// pkg-dungeon: the building's quality and the street's region and climate (tavernMenu.js's keys); the region -1
    /// and the climate 232 where the street is not known.
    pub quality: f64,
    pub region: f64,
    pub climate: f64,
    // pkg-winrows-talk: the Living World resident behind this person, and legacyHost.js topicRows' (topic, label)
    // rows the client lays on their talk.
    pub resident: Option<serde_json::Value>,
    pub topics: Vec<(String, String)>,
    /// The building the person stands in (its town's building key), None on the street.
    pub building_key: Option<i64>,
}

/// `block`'s subrecord `record`: its interior people records and its FLD building record.
pub fn room_people(arena2: &Path, block: &str, record: u32) -> Result<RoomPeople, String> {
    let bytes = read_arena2(arena2, "BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&bytes).map_err(|e| e.0)?;
    let upper = block.to_ascii_uppercase();
    let index = blocks.block_index(&upper).ok_or_else(|| format!("no block {upper}"))?;
    let df = blocks.block(index).map_err(|e| e.0)?;
    let rmb = df.rmb_block.as_ref().ok_or_else(|| format!("{upper} is no RMB block"))?;
    let sub = rmb.sub_records.get(record as usize).ok_or_else(|| format!("{upper} has no record {record}"))?;
    let building = rmb.fld_header.building_data_list.get(record as usize);
    let people = sub.interior.block_people_records.iter().map(|p| Person {
        at: [p.x_pos as f64 * GLOBAL_SCALE, -(p.y_pos as f64) * GLOBAL_SCALE, p.z_pos as f64 * GLOBAL_SCALE],
        faction_id: i64::from(p.faction_id),
    });
    Ok(RoomPeople {
        people: people.collect(),
        building_faction: building.map_or(0, |b| i64::from(b.faction_id)),
        building_type: building.map_or(-1, |b| i64::from(b.building_type)),
        quality: building.map_or(0.0, |b| f64::from(b.quality)),
    })
}

/// FACTION.TXT, read once a run.
pub fn factions(arena2: &Path) -> Result<FactionFile, String> {
    FactionFile::load(&read_arena2(arena2, "FACTION.TXT")?).map_err(|e| e.0)
}

/// The person the ray from `eye` along `dir` meets first, and how far, within the ray's reach.
// shortcut: the person's box stands a hit height around the record's point (a billboard's middle); read each
// person's picture size when the room's people are drawn.
pub fn pick(eye: [f64; 3], dir: [f64; 3], people: &[Person]) -> Option<(usize, f64)> {
    let boxed = |p: &Person| {
        let (min, max) = (
            [p.at[0] - HIT_RADIUS, p.at[1] - HIT_HEIGHT / 2.0, p.at[2] - HIT_RADIUS],
            [p.at[0] + HIT_RADIUS, p.at[1] + HIT_HEIGHT / 2.0, p.at[2] + HIT_RADIUS],
        );
        super::doors::ray_aabb(eye, dir, (min, max))
    };
    let hits = people.iter().enumerate().filter_map(|(i, p)| Some((i, boxed(p)?)));
    hits.filter(|&(_, t)| t <= super::doors::RAY_DISTANCE).min_by(|a, b| a.1.total_cmp(&b.1))
}

// pkg-winrows-streetpress
/// One person's box hit along the ray (`pick`'s box), for the shared aim (hosts/windows/aim.rs).
pub fn hit(p: &Person, eye: [f64; 3], dir: [f64; 3]) -> Option<f64> {
    let (min, max) = (
        [p.at[0] - HIT_RADIUS, p.at[1] - HIT_HEIGHT / 2.0, p.at[2] - HIT_RADIUS],
        [p.at[0] + HIT_RADIUS, p.at[1] + HIT_HEIGHT / 2.0, p.at[2] + HIT_RADIUS],
    );
    super::doors::ray_aabb(eye, dir, (min, max))
}
// pkg-winrows-streetpress end

/// A talk partner who knows nothing of the person: each macro reads its no-source answer.
struct Stranger;
impl dfo_society::talk_macros::TalkContext for Stranger {}

/// The player's standing as a talk reads it (talk.js getReactionToPlayer's inputs): each faction's rep the save
/// holds (`factionRep.dict`), the biography's mod and the per-group arrays.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Standing {
    pub reps: std::collections::HashMap<i64, f64>,
    pub player: dfo_society::talk_world::ReactionPlayer,
}

impl Standing {
    /// The standing a character's save holds.
    pub fn of(save: &serde_json::Value) -> Standing {
        let list = |k: &str| save[k].as_array().map(|a| a.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect());
        let dict = save["factionRep"]["dict"].as_object();
        let reps = dict
            .into_iter()
            .flatten()
            .filter_map(|(k, f)| Some((k.parse::<i64>().ok()?, f["rep"].as_f64()?)))
            .collect();
        let player = dfo_society::talk_world::ReactionPlayer {
            biography_reaction_mod: save["biographyReactionMod"].as_f64(),
            reaction_mods: list("reactionMods"),
            sgroup_reputations: list("sGroupReputations"),
            dress_temple: None,
        };
        Standing { reps, player }
    }

    /// getReactionToPlayer for FACTION.TXT's faction `id` (the save's rep over the file's); 0 for a faction the file
    /// has not.
    // shortcut: the priestly robes' temple bonus (dressTempleBonus) is not read
    pub fn reaction(&self, file: &FactionFile, id: i64) -> f64 {
        let Some(f) = file.factions.iter().find(|f| f.id == id) else { return 0.0 };
        let faction = dfo_society::talk_world::Faction {
            id,
            name: f.name.clone(),
            kind: f.kind,
            region: f.region,
            sgroup: f.sgroup,
            ggroup: f.ggroup,
            rep: self.reps.get(&id).copied().unwrap_or(f.rep as f64),
            children: Vec::new(),
            ruler: f.ruler,
            race: f.race,
            ruler_name_seed: 0,
        };
        dfo_society::talk_world::reaction_to_player(&faction, &mut self.player.clone())
    }
}

/// The greeting a talk with a person opens on (talkSession.js startMobileTalk): the refusal under
/// REFUSE_TALK_REACTION, else TEXT.RSC's greeting for the reaction's band; a variant picked by `roll` (0..1, the JS's
/// Math.random), its macros read with no source.
pub fn greeting(arena2: &Path, reaction: f64, roll: f64) -> Vec<String> {
    use dfo_society::talk_session::{greeting_text_id, NO_RESPONSE_TEXT_ID, REFUSE_TALK_REACTION};
    let id = if reaction < REFUSE_TALK_REACTION { NO_RESPONSE_TEXT_ID } else { greeting_text_id(reaction) };
    let bytes = read_arena2(arena2, "TEXT.RSC").unwrap_or_default();
    let variants = dfo_assets::text_rsc::TextRsc::load(&bytes, true).ok().and_then(|t| t.plain_text(id as u32));
    let variants = variants.unwrap_or_default();
    let i = ((roll * variants.len() as f64).floor() as usize).min(variants.len().saturating_sub(1));
    let first = variants.get(i).cloned().unwrap_or_default();
    let tokens: Vec<_> =
        first.lines().map(|l| dfo_society::talk_text::TextToken { text: Some(l.to_string()) }).collect();
    let said = dfo_society::talk_macros::expand_message_box_tokens(
        &tokens,
        &mut Stranger,
        &mut dfo_society::talk_macros::NoGlobals,
    );
    said.into_iter().filter_map(|t| t.text).filter(|l| !l.trim().is_empty()).collect()
}

struct Shops;

impl RouteBuilding for Shops {
    fn is_shop(&self, t: i64) -> bool {
        dfo_sysa::building_locks::is_shop(t as f64)
    }
    /// src/systems/shopStock.js isRepairShop.
    fn is_repair_shop(&self, t: i64) -> bool {
        [bt::ARMORER, bt::GENERAL_STORE, bt::WEAPON_SMITH].contains(&(t as f64))
    }
    fn is_bank(&self, t: i64) -> bool {
        t as f64 == bt::BANK
    }
    /// BUILDING_TYPES.Tavern.
    fn is_tavern(&self, t: i64) -> bool {
        t == 15
    }
}

fn route_faction(dict: &FactionFile, id: i64) -> Option<RouteFaction> {
    dict.factions.iter().find(|f| f.id == id).map(|f| RouteFaction {
        id: f.id,
        ggroup: f.ggroup,
        sgroup: f.sgroup,
        faction_type: f.kind,
    })
}

/// staticNpcRouteIn for a person of faction `npc` inside `room`'s building.
pub fn route_in(dict: &FactionFile, npc: i64, room: &RoomPeople) -> NpcRoute {
    let building = (room.building_faction != 0).then(|| route_faction(dict, room.building_faction)).flatten();
    static_npc_route(npc, route_faction(dict, npc).as_ref(), building.as_ref(), room.building_type, true, &Shops)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ray_meets_the_nearer_person_within_its_reach() {
        let people = [
            Person { at: [0.0, 1.0, 5.0], faction_id: 1 },
            Person { at: [0.0, 1.0, 2.0], faction_id: 2 },
            Person { at: [3.0, 1.0, 2.0], faction_id: 3 },
        ];
        let (i, t) = pick([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &people).unwrap();
        assert_eq!(i, 1);
        assert!((t - (2.0 - HIT_RADIUS)).abs() < 1e-9);
        assert!(pick([0.0, 1.0, 0.0], [0.0, 0.0, -1.0], &people).is_none());
    }

    #[test]
    fn a_merchant_in_a_shop_sells_a_smith_repairs_a_teller_banks_and_a_stranger_talks() {
        // FACTION.TXT's shape: a merchants' social group (sgroup 1), and a commoner
        let dict = FactionFile::parse("#2000\nname: Merchant\ntype: 4\nsgroup: 1\nggroup: 4\n#2001\nname: Commoner\ntype: 4\nsgroup: 0\nggroup: 4\n").unwrap();
        let room =
            |t: f64| RoomPeople { people: Vec::new(), building_faction: 0, building_type: t as i64, quality: 0.0 };
        assert_eq!(route_in(&dict, 2000, &room(bt::ALCHEMIST)), NpcRoute::Merchant { service: "sell" });
        assert_eq!(route_in(&dict, 2000, &room(bt::ARMORER)), NpcRoute::Merchant { service: "repair" });
        assert_eq!(route_in(&dict, 2000, &room(bt::BANK)), NpcRoute::Merchant { service: "banking" });
        assert_eq!(route_in(&dict, 2001, &room(bt::BANK)), NpcRoute::Talk { spymaster: false });
        assert_eq!(route_in(&dict, 9999, &room(bt::BANK)), NpcRoute::Talk { spymaster: false });
    }
}
