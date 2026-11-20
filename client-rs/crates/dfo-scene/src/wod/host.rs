//! World of Daggerfall as the streaming host runs it (`src/world/worldOfDaggerfall/worldOfDaggerfall.js` WodWorld):
//! one loader for the game, its prefabs read at Awake, region 17's folder first, then the folder of every region the
//! player enters (region 31 refused), each pixel's picks and what they stand.
//!
//! **Departure:** the JS fetches each region's pack itself (a promise chain, its retries and late landings); here the
//! caller does: [`WodWorld::note_region`] answers the region whose pack to fetch, and [`WodWorld::land`] appends it.
//! A late region is landed by [`WodWorld::land`] too, which rebuilds the list in announcement order. The browser's
//! sources, the mod's settings and the page's one loader are dfo-app's.

use std::collections::HashMap;

use super::data::{load_location_prefab, validate_value, LocationPrefab, Vec3};
use super::loader::{
    pick_locations, LocationSession, Pick, PickEnv, SiteClear, TileInfo, WOD_AWAKE_REGION, WOD_REFUSED_REGION,
};
use super::objects::{classify_object, object_matrix, object_normal_matrix, Classified, Spawner};
use super::pack::{decode_region_pack, RegionPack};

/// The map's pixels (BAY-OWN: the mod's data is the Bay's 1000 x 500).
const WOD_MAP_W: usize = 1000;
const WOD_MAP_H: usize = 500;

/// A prefab name that is a massif (the Mountains layouts).
pub fn is_mountain_prefab(name: &str) -> bool {
    name.starts_with("WOD_Mountain_")
}

/// One pick with its instance's id, name and prefab name.
#[derive(Clone, Debug)]
pub struct SitePick<'p> {
    pub pick: Pick<'p>,
    pub location_id: i32,
    pub name: String,
    pub prefab_name: String,
}

/// A model to stand.
#[derive(Clone, Debug, PartialEq)]
pub struct WodModel {
    pub model_id: u32,
    pub matrix: [f32; 16],
    pub normal_matrix: Option<[f32; 16]>,
    pub object_id: i32,
    pub pick: usize,
}
/// A flat to stand (or a light's or an animal's).
#[derive(Clone, Debug, PartialEq)]
pub struct WodFlat {
    pub archive: f64,
    pub record: f64,
    pub base: [f32; 3],
    pub scale: Vec3,
}
/// A spawn marker.
#[derive(Clone, Debug, PartialEq)]
pub struct WodSpawner {
    pub spawner: Spawner,
    pub archive: f64,
    pub record: f64,
    pub base: [f32; 3],
    pub scale_y: f32,
    pub treasure: bool,
    pub location_id: i32,
    pub object_id: i32,
}
/// Everything a pixel's picks stand; `stopped` where uint.Parse threw on a negative model name and nothing after it
/// on the pixel stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placements {
    pub models: Vec<WodModel>,
    pub flats: Vec<WodFlat>,
    pub lights: Vec<WodFlat>,
    pub animals: Vec<WodFlat>,
    pub spawners: Vec<WodSpawner>,
    pub stopped: bool,
}

/// The loader.
#[derive(Default)]
pub struct WodWorld {
    pub online: bool,
    /// The Mountains layouts stood at all.
    pub mountains: bool,
    pub session: LocationSession,
    /// Name to prefab, or None for a file that failed to read.
    pub prefabs: HashMap<String, Option<LocationPrefab>>,
    announced: Vec<i32>,
    packs: HashMap<i32, RegionPack>,
    last_region: i32,
}

impl WodWorld {
    pub fn new(online: bool, mountains: bool) -> Self {
        WodWorld { online, mountains, last_region: WOD_AWAKE_REGION, ..WodWorld::default() }
    }

    /// Awake: the prefabs (name, text or None for one that did not load); answers the regions to fetch, in order:
    /// 17 (online: 17, then every folder `available` lists).
    pub fn open(&mut self, prefabs: impl IntoIterator<Item = (String, Option<String>)>, available: &[i32]) -> Vec<i32> {
        for (name, text) in prefabs {
            let p = text.and_then(|t| load_location_prefab(&t).ok().flatten());
            self.prefabs.insert(name, p);
        }
        let order: Vec<i32> = if self.online {
            std::iter::once(WOD_AWAKE_REGION)
                .chain(available.iter().copied().filter(|&r| r != WOD_AWAKE_REGION))
                .collect()
        } else {
            vec![WOD_AWAKE_REGION]
        };
        order.into_iter().filter(|&r| self.announce(r)).collect()
    }

    fn announce(&mut self, region: i32) -> bool {
        if self.announced.contains(&region) {
            return false;
        }
        self.announced.push(region);
        true
    }

    /// PlayerGPS.OnRegionIndexChanged: the region under the player; answers a region whose pack to fetch.
    pub fn note_region(&mut self, region: i32) -> Option<i32> {
        if region == self.last_region {
            return None;
        }
        self.last_region = region;
        if region == WOD_REFUSED_REGION || self.online {
            return None;
        }
        self.announce(region).then_some(region)
    }

    /// A fetched pack lands: appended where every region announced before it has landed, else the list is built
    /// again in announcement order (a late region). An error where the pack does not read.
    pub fn land(&mut self, region: i32, bytes: &[u8]) -> Result<(), String> {
        let pack = decode_region_pack(bytes)?;
        self.packs.insert(region, pack);
        let landed: Vec<i32> = self.announced.iter().copied().filter(|r| self.packs.contains_key(r)).collect();
        if self.session.regions.len() + 1 == landed.len() && landed.last() == Some(&region) {
            self.session.append_region(region, &self.packs[&region]);
        } else {
            let mut session = LocationSession::default();
            for r in landed {
                session.append_region(r, &self.packs[&r]);
            }
            self.session = session;
        }
        Ok(())
    }

    fn prefab_of(&self, name: &str) -> Option<&LocationPrefab> {
        if !self.mountains && is_mountain_prefab(name) {
            return None;
        }
        self.prefabs.get(name)?.as_ref()
    }

    /// AddLocation's decision for one pixel.
    pub fn picks_for(
        &self,
        tile: &TileInfo,
        paths_point: Option<&dyn Fn(i32, i32) -> i32>,
        site_clear: Option<SiteClear<'_>>,
    ) -> Vec<SitePick<'_>> {
        let get = |n: &str| self.prefab_of(n);
        let env = PickEnv { get_prefab: &get, paths_point, site_clear };
        let s = &self.session;
        pick_locations(tile, s, &env)
            .into_iter()
            .map(|pick| SitePick {
                location_id: s.location_id[pick.index],
                name: s.name[pick.index].clone(),
                prefab_name: s.prefab[pick.index].clone(),
                pick,
            })
            .collect()
    }

    /// The pixels a Mountains layout names (x + y * 1000), every instance the list holds.
    pub fn mountain_pixels(&self) -> Vec<u8> {
        let mut table = vec![0u8; WOD_MAP_W * WOD_MAP_H];
        if !self.mountains {
            return table;
        }
        let s = &self.session;
        for i in 0..s.count {
            if !is_mountain_prefab(&s.prefab[i]) {
                continue;
            }
            let (x, y) = (s.world_x[i], s.world_y[i]);
            if x >= 0 && y >= 0 && (x as usize) < WOD_MAP_W && (y as usize) < WOD_MAP_H {
                table[x as usize + y as usize * WOD_MAP_W] = 1;
            }
        }
        table
    }

    /// AddLocation's object loop for a pixel's picks, through LoadObject (`averages` the kernel's, one per pick).
    pub fn placements(picks: &[SitePick], averages: &[f32]) -> Placements {
        let mut out = Placements::default();
        for (i, sp) in picks.iter().enumerate() {
            for (obj, pos) in super::loader::place_objects(&sp.pick, averages[i], validate_value) {
                match classify_object(obj.kind, &obj.name) {
                    Classified::Model { model_id: None } => {
                        out.stopped = true;
                        return out;
                    }
                    Classified::Model { model_id: Some(model_id) } => out.models.push(WodModel {
                        model_id,
                        matrix: object_matrix(pos, obj.rot, obj.scale),
                        normal_matrix: object_normal_matrix(obj.rot, obj.scale),
                        object_id: obj.object_id,
                        pick: i,
                    }),
                    Classified::Flat { archive, record, visible, light, animal, treasure, spawners } => {
                        let flat = WodFlat { archive, record, base: pos, scale: obj.scale };
                        if visible {
                            out.flats.push(flat.clone());
                        }
                        if light {
                            out.lights.push(flat.clone());
                        }
                        if animal {
                            out.animals.push(flat);
                        }
                        for s in spawners {
                            out.spawners.push(WodSpawner {
                                spawner: s,
                                archive,
                                record,
                                base: pos,
                                scale_y: obj.scale.y,
                                treasure,
                                location_id: sp.location_id,
                                object_id: obj.object_id,
                            });
                        }
                    }
                }
            }
        }
        out
    }
}

/// The per-light colours of a composed light set: the player's lights (first `n_player`) wear the shared colour, the
/// selection behind them its own.
pub fn wod_light_colors(count: usize, n_player: usize, sel_colors: &[f32], shared: [f32; 3]) -> Vec<f32> {
    let mut out = vec![0f32; count * 3];
    let lead = n_player.min(count);
    for i in 0..lead {
        out[i * 3..i * 3 + 3].copy_from_slice(&shared);
    }
    // the JS's typed-array set: a shorter selection leaves the rest zero
    let n = ((count - lead) * 3).min(sel_colors.len());
    out[lead * 3..lead * 3 + n].copy_from_slice(&sel_colors[..n]);
    out
}
