//! The quest lens's target and journal (src/ui/quest/questLens.js `entryTarget`, `saidOf`,
//! `lastPlaceMentionedInMessage`): where a quest's latest journal entry sends the player, as the map marks and the
//! tracker read it. The lens reads the quiet roll: variant 0, no draw.

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_quest::bind::{Location, Places, Region, RegionRow, TownBuilding};
use dfo_quest::macros::{get_macro, message_resources, NAME1, NAME2, NAME3, NAME4};
use dfo_quest::resource::Marker;
use dfo_quest::resource::ResourceKind;
use dfo_quest::Quest;
use dfo_ui_marks::quest::{Find, Target};

/// The world's two gates the lens asks (`where`): is a place on the player's map, and the town the player is in.
/// The streamed world answers it; [`MapsWhere`] is the classic map's answer.
pub trait QuestWhere: Places {
    /// `canFindPlace(regionName, locationName)`: None where no map is asked.
    fn can_find(&self, region: &str, location: &str, world_pixel: Option<(i64, i64)>) -> Option<bool>;
    /// `currentLocationName()`.
    fn current_location_name(&self) -> Option<String>;
    /// `questPlacePixel(maps, region, location)`: the place's world pixel, None where the map names none.
    fn pixel_of(&self, region: &str, location: &str) -> Option<(i64, i64)>;
    /// The place the player stands at now.
    fn stand(&mut self, _place: Option<&dfo_intent::Place>) {}
}

/// No map: every place's map answer is None, as the JS's fixed-town route.
pub struct NoWhere;

impl Places for NoWhere {
    fn current_location(&self) -> Option<Location> {
        None
    }
    fn current_region_index(&self) -> i32 {
        -1
    }
    fn region(&self, _: i32) -> Option<Region> {
        None
    }
    fn location(&self, _: i32, _: usize) -> Option<Location> {
        None
    }
}

impl QuestWhere for NoWhere {
    fn can_find(&self, _: &str, _: &str, _: Option<(i64, i64)>) -> Option<bool> {
        None
    }
    fn current_location_name(&self) -> Option<String> {
        None
    }
    fn pixel_of(&self, _: &str, _: &str) -> Option<(i64, i64)> {
        None
    }
}

/// `saidOf`: the name macros (`_s_` .. `____s_`) the message's quiet variant names `symbol` with.
fn said_of(q: &Quest, message_id: i32, symbol: &str) -> [bool; 5] {
    let mut said = [false; 5];
    let Some(m) = q.message(message_id) else { return said };
    for t in m.variants.first().into_iter().flatten().filter(|t| !t.text.is_empty()) {
        for m in t.text.split(' ').filter_map(get_macro) {
            if m.symbol == symbol && (NAME1..=NAME4).contains(&m.kind) {
                said[m.kind as usize] = true;
            }
        }
    }
    said
}

/// `entryTarget(message, where)` for message `message_id` of `q`; None where it names no place with a site.
pub fn entry_target(q: &Quest, message_id: i32, w: &dyn QuestWhere) -> Option<Target> {
    // shortcut: QUEST-TOWN's moved site (a person standing at a site taken in another town) is not read yet;
    // port movedSiteOf when the machine's people stand in the app.
    let names = message_resources(q, message_id, 0.0)?;
    let place = names.iter().rev().find_map(|n| match &q.resource(n)?.kind {
        ResourceKind::Place(p) => Some((n.as_str(), p)),
        _ => None,
    })?;
    let site = place.1.site.as_ref().filter(|s| !s.location_name.is_empty())?;
    let said = said_of(q, message_id, place.0);
    let pixel = site.world_pixel.map(|(x, y)| (x as i64, y as i64));
    let on_map = w.can_find(&site.region_name, &site.location_name, pixel);
    let here_by_name = w.current_location_name().as_deref() == Some(site.location_name.as_str());
    let here = here_by_name && (on_map != Some(false) || pixel.is_some());
    let named = on_map == Some(true) || here || said[NAME2 as usize] || said[NAME3 as usize];
    // shortcut: the region's name is the site's own; the JS reads REGION_NAMES after patchRegionIndex's
    // legacy-save fix, which only an old save needs.
    let region_named = on_map == Some(true) || here || said[NAME4 as usize];
    Some(Target {
        location_name: named.then(|| site.location_name.clone()),
        region_name: region_named.then(|| site.region_name.clone()),
        building_name: if said[NAME1 as usize] { site.building_name.clone() } else { None },
        on_map,
        here,
        past_bay: pixel.is_some(),
        find: (on_map == Some(true) && !here_by_name).then(|| Find {
            region_index: site.region_index as i64,
            region_name: site.region_name.clone(),
            location_name: site.location_name.clone(),
            world_pixel: pixel,
        }),
    })
}

/// The classic map's answer (MAPS.BSA): every Bay place is on the map; a place past the Bay is found by its own
/// pixel. It also answers the binding's map questions (dfo-quest `bind::Places`: the regions' tables and their
/// locations, where the player stands). Read once.
pub struct MapsWhere {
    maps: MapsFile<'static>,
    blocks: Option<BlocksFile<'static>>,
    /// (region name, place name, pixel).
    rows: Vec<(String, String, (i64, i64))>,
    /// Each map id's (region, location index).
    by_map_id: std::collections::HashMap<i64, (usize, usize)>,
    /// The place the player stands at: (region name, location name).
    here: Option<(String, String)>,
    /// FACTION.TXT, read once (factionDict: a quest's Person and Foe records).
    factions: Option<dfo_assets::faction::FactionFile>,
}

impl MapsWhere {
    /// MAPS.BSA's places, None without the game's data.
    pub fn load() -> Option<MapsWhere> {
        let a2 = dfo_assets::arena2_path()?;
        let read = |n: &str| std::fs::read(a2.join(n)).ok();
        // MapsFile borrows its archive's bytes: read once, they live as long as the client.
        static MAPS: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
        static BLOCKS: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
        let leak = |n: &str| read(n).map(|b| &*Box::leak(b.into_boxed_slice()));
        let mb = (*MAPS.get_or_init(|| leak("MAPS.BSA")))?;
        let blocks = BLOCKS.get_or_init(|| leak("BLOCKS.BSA")).and_then(|b| BlocksFile::new(b).ok());
        let (cb, pb) = (read("CLIMATE.PAK")?, read("POLITIC.PAK")?);
        let maps = MapsFile::new(mb, &cb, &pb).ok()?;
        let (mut rows, mut by_map_id) = (Vec::new(), std::collections::HashMap::new());
        // BAY-OWN: MAPS.BSA's own table is the Bay's; places past the Bay carry their pixel on the site.
        for r in 0..maps.region_count() {
            let Ok(reg) = maps.region(r) else { continue };
            let region = maps.region_name(r as i32).to_string();
            for (l, (name, row)) in reg.map_names.iter().zip(&reg.map_table).enumerate() {
                let (px, py) = longitude_latitude_to_map_pixel(row.longitude as i32, row.latitude as i32);
                rows.push((region.clone(), name.clone(), (px as i64, py as i64)));
                by_map_id.entry(row.map_id as i64).or_insert((r, l));
            }
        }
        let factions = crate::hosts::interior::people::factions(&a2).ok();
        Some(MapsWhere { maps, blocks, rows, by_map_id, here: None, factions })
    }

    fn region_of(&self, name: &str) -> Option<usize> {
        (0..self.maps.region_count()).find(|&r| self.maps.region_name(r as i32) == name)
    }
}

impl QuestWhere for MapsWhere {
    fn can_find(&self, region: &str, location: &str, world_pixel: Option<(i64, i64)>) -> Option<bool> {
        Some(world_pixel.is_some() || self.pixel_of(region, location).is_some())
    }
    fn current_location_name(&self) -> Option<String> {
        self.here.as_ref().map(|h| h.1.clone())
    }
    fn pixel_of(&self, region: &str, location: &str) -> Option<(i64, i64)> {
        self.rows.iter().find(|(r, n, _)| r == region && n == location).map(|(_, _, p)| *p)
    }
    fn stand(&mut self, place: Option<&dfo_intent::Place>) {
        use dfo_intent::Place;
        self.here = match place {
            Some(Place::Exterior { region, location, .. } | Place::Dungeon { region, location, .. }) => {
                Some((region.clone(), location.clone()))
            }
            // a building stands in the place last walked: its region and location stay the player's current ones
            Some(Place::Interior { .. }) => self.here.take(),
            _ => None,
        };
    }
}

impl Places for MapsWhere {
    fn current_location(&self) -> Option<Location> {
        let (region, name) = self.here.as_ref()?;
        let r = self.region_of(region)?;
        self.location(r as i32, self.maps.region(r).ok()?.location_by_name(name)?)
    }
    fn current_region_index(&self) -> i32 {
        self.here.as_ref().and_then(|h| self.region_of(&h.0)).map_or(-1, |r| r as i32)
    }
    fn region_count(&self) -> i32 {
        self.maps.region_count() as i32
    }
    fn region(&self, region: i32) -> Option<Region> {
        let reg = self.maps.region(usize::try_from(region).ok()?).ok()?;
        let rows = reg
            .map_table
            .iter()
            .map(|row| {
                let (px, py) = longitude_latitude_to_map_pixel(row.longitude as i32, row.latitude as i32);
                Some(RegionRow {
                    map_id: row.map_id as i64,
                    location_type: row.location_type as i32,
                    dungeon_type: row.dungeon_type as i32,
                    pixel: Some((px as f64, py as f64)),
                })
            })
            .collect();
        Some(Region { name: reg.name, rows })
    }
    fn location(&self, region: i32, index: usize) -> Option<Location> {
        let l = self.maps.location(usize::try_from(region).ok()?, index).ok()?;
        let (px, py) =
            longitude_latitude_to_map_pixel(l.map_table_data.longitude as i32, l.map_table_data.latitude as i32);
        let ext = &l.exterior;
        Some(Location {
            region,
            map_id: l.map_table_data.map_id as i64,
            location_id: Some(ext.exterior_data.location_id as i64),
            region_name: l.region_name.clone(),
            name: l.name.clone(),
            pixel: Some((px as f64, py as f64)),
            world_pixel: None,
            has_dungeon: l.has_dungeon,
            buildings: ext.buildings.len(),
            directory: ext.buildings.iter().map(|b| b.building_type as i64).collect(),
        })
    }
    fn location_by_id(&self, location_id: i64) -> Option<Location> {
        // GetQuestLocation: the first location in region order whose exterior record carries the id.
        let (r, l) = (0..self.maps.region_count()).find_map(|r| {
            let n = self.maps.region(r).ok()?.location_count as usize;
            (0..n)
                .find(|&l| self.maps.read_location_id_fast(r, l).ok().map(i64::from) == Some(location_id))
                .map(|l| (r, l))
        })?;
        self.location(r as i32, l)
    }
    fn dungeon_markers(&self, map_id: i64) -> (Vec<Marker>, Vec<Marker>) {
        // src/systems/quest/place.js _enumerateDungeonQuestMarkersOf: the editor flats of every block of the dungeon.
        // shortcut: the smaller-dungeon law's re-laid dungeons (QUEST-CAPS) are read whole, as the classic layout.
        const EDITOR_FLAT_ARCHIVE: u16 = 199;
        const SPAWN_MARKER_RECORD: u16 = 11;
        const ITEM_MARKER_RECORD: u16 = 18;
        const RDB_FLAT: u8 = 3;
        const GLOBAL_SCALE: f64 = 0.025;
        let (mut spawn, mut item) = (Vec::new(), Vec::new());
        let (Some(blocks), Some(&(r, l))) = (self.blocks.as_ref(), self.by_map_id.get(&map_id)) else {
            return (spawn, item);
        };
        let Ok(loc) = self.maps.location(r, l) else { return (spawn, item) };
        for db in loc.dungeon.blocks.iter().flatten() {
            let Ok(block) = blocks.block_by_name(&db.block_name) else { continue };
            let Some(rdb) = block.rdb_block.as_ref() else { continue };
            for obj in rdb.object_root_list.iter().filter_map(|g| g.rdb_objects.as_ref()).flatten() {
                let flat = &obj.resources.flat_resource;
                if obj.object_type != RDB_FLAT || flat.texture_archive != EDITOR_FLAT_ARCHIVE {
                    continue;
                }
                let marker = Marker {
                    pos: [
                        obj.x_pos as f64 * GLOBAL_SCALE,
                        -obj.y_pos as f64 * GLOBAL_SCALE,
                        obj.z_pos as f64 * GLOBAL_SCALE,
                    ],
                    dungeon_x: db.x as i32,
                    dungeon_z: db.z as i32,
                    marker_id: (block.position + obj.position) as i64,
                    ..Marker::default()
                };
                match flat.texture_record {
                    SPAWN_MARKER_RECORD => spawn.push(marker),
                    ITEM_MARKER_RECORD => item.push(marker),
                    _ => {}
                }
            }
        }
        (spawn, item)
    }
    fn faction(&self, id: i32) -> Option<dfo_quest::bind::Faction> {
        let f = self.factions.as_ref()?.faction(i64::from(id))?;
        Some(dfo_quest::bind::Faction {
            id: f.id as i32,
            parent: f.parent as i32,
            faction_type: f.kind as i32,
            name: f.name.clone(),
            race: f.race as i32,
            flat1: f.flat1 as i32,
            flat2: f.flat2 as i32,
            children: f.children.iter().flatten().map(|c| *c as i32).collect(),
            ruler: f.ruler as i32,
            ruler_name_seed: f.ruler_name_seed,
        })
    }
    fn factions_of_type(&self, faction_type: i32) -> Vec<i32> {
        let Some(file) = self.factions.as_ref() else { return Vec::new() };
        file.factions.iter().filter(|f| f.kind == i64::from(faction_type)).map(|f| f.id as i32).collect()
    }
    fn town_buildings(&self, map_id: i64) -> Vec<TownBuilding> {
        self.town_walk(map_id)
            .into_iter()
            .map(|(key, data, markers)| {
                let (spawn, item) = markers;
                TownBuilding {
                    key,
                    building_type: data.building_type,
                    faction_id: data.faction_id,
                    name_seed: data.name_seed,
                    spawn: spawn.len(),
                    item: item.len(),
                }
            })
            .collect()
    }
    fn building_markers(&self, map_id: i64, key: i64) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        self.town_walk(map_id).into_iter().find(|(k, _, _)| *k == key).map(|(_, _, m)| m).unwrap_or_default()
    }
    // shortcut: a town pack's curated marker spots (curatedMarkerSpot) and the capitals' generated fabric cells are
    // not read; a building's markers are its classic interior's.
}

/// A town building's key, merged data and quest markers (spawn, item).
type Walked = (i64, dfo_society::talk_buildings::BuildingData, (Vec<[f64; 3]>, Vec<[f64; 3]>));

impl MapsWhere {
    /// place.js townBuildings over townBlockGrid: the location's directory merged with each block's records
    /// (mergeNamedBuildings), each building with its key and its interior's quest markers
    /// (_enumerateBuildingQuestMarkers).
    fn town_walk(&self, map_id: i64) -> Vec<Walked> {
        use dfo_society::talk_buildings as tb;
        const EDITOR_FLAT_ARCHIVE: u16 = 199;
        const SPAWN_MARKER_RECORD: u16 = 11;
        const ITEM_MARKER_RECORD: u16 = 18;
        const GLOBAL_SCALE: f64 = 0.025;
        let (Some(file), Some(&(r, l))) = (self.blocks.as_ref(), self.by_map_id.get(&map_id)) else {
            return Vec::new();
        };
        let Ok(loc) = self.maps.location(r, l) else { return Vec::new() };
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
        let (mut blocks, mut dfs, mut rmbs) = (Vec::new(), Vec::new(), Vec::new());
        for y in 0..h {
            for x in 0..w {
                let Some(df) = e.block_names.get(y * w + x).and_then(|n| file.block_by_name(n).ok()) else { continue };
                let Some(rmb) = df.rmb_block.clone() else { continue };
                dfs.push(tb::DfBlock {
                    name: df.name.clone(),
                    index: df.index as i64,
                    building_data_list: rmb.fld_header.building_data_list.iter().map(data).collect(),
                    num_block_data_records: Some(usize::from(rmb.fld_header.num_block_data_records)),
                    other_names: Some(rmb.fld_header.other_names.clone()),
                    sub_records: vec![tb::SubRecord::default(); rmb.sub_records.len()],
                    ..Default::default()
                });
                blocks.push(tb::BlockInstance {
                    x: x as i32,
                    y: y as i32,
                    origin_x: x as f64 * tb::RMB_SIDE,
                    origin_z: y as f64 * tb::RMB_SIDE,
                    df_block: dfs.len() - 1,
                });
                rmbs.push(rmb);
            }
        }
        let exterior: Vec<_> = loc.exterior.buildings.iter().map(data).collect();
        let merged =
            tb::merge_named_buildings(&exterior, &blocks, &dfs, loc.location_index as i64, &mut tb::NoReplacements);
        let mut out = Vec::new();
        for (bi, b) in blocks.iter().enumerate() {
            let list = merged.get(bi).cloned().unwrap_or_default();
            let count = list.len().min(tb::block_building_count(&dfs[b.df_block]));
            for (i, d) in list.into_iter().take(count).enumerate() {
                let (mut spawn, mut item) = (Vec::new(), Vec::new());
                let flats = rmbs[bi].sub_records.get(i).map(|s| &s.interior.block_flat_object_records);
                for obj in flats.into_iter().flatten().filter(|o| o.texture_archive == EDITOR_FLAT_ARCHIVE) {
                    let at = [
                        f64::from(obj.x_pos) * GLOBAL_SCALE,
                        -f64::from(obj.y_pos) * GLOBAL_SCALE,
                        f64::from(obj.z_pos) * GLOBAL_SCALE,
                    ];
                    match obj.texture_record {
                        SPAWN_MARKER_RECORD => spawn.push(at),
                        ITEM_MARKER_RECORD => item.push(at),
                        _ => {}
                    }
                }
                let key = dfo_society::talk::make_building_key(b.x, b.y, i as i32);
                out.push((key, d, (spawn, item)));
            }
        }
        out
    }
}
