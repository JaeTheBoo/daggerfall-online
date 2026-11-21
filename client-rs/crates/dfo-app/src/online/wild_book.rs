//! The open zone's book online (pkg-winrows-spawnsrc): the sources the spawn and hall hosts read, made once off the
//! player's ARENA2 on a worker thread, and the drive words due as the player walks.
//!
//! - Cyrodiil's mask: src/systems/wild/cyrodiilZone.js `cyrodiilMask` (world.js `wildMapMask` online), through
//!   dfo-arena's `cyrodiil_mask_of` / `build_wild_mask`, the province's law off the traced picture
//!   (src/ui/tamrielTrace.js traceTamrielPicture, src/world/worldWide/worldGrid.js theatreAt).
//! - The location index: src/scenes/world.js's fill of `locationIndex` (every MAPS.BSA location with an exterior),
//!   keyed by `worldPixelKey`.
//! - The moments: spawnGroundHost.js `_spawnCloneAt` at a pixel's build, zoneHallsHost.js `activeOf` on the day's
//!   turn and `standOf` when the player stands on a hall.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use dfo_arena::wild::mask::{wild_inside, CellBox, WildMask};
use dfo_assets::maps::{longitude_latitude_to_map_pixel, world_climate_settings, MapsFile, REGION_NAMES};
use dfo_intent::world_pixel_key;
use dfo_terrain::tamriel_land::{Fit, LandLaw, Trace, IMPERIAL_ID, PICTURE_H, PICTURE_W};
use serde_json::{json, Value};

use crate::hosts::windows::feed::DriveWord;

/// src/net/wire.js WDUN_DAY_MS: a hall day.
pub const WDUN_DAY_MS: f64 = 86_400_000.0;
/// src/net/wire.js WDUN_SALT: the halls' salt.
pub const WDUN_SALT: f64 = 7.0;
const WDUN_WORLD_LANE: u32 = 15;
const WORLD_PIXEL_BOUND: i64 = 8192;

/// src/net/wire.js `spawnedHallMapId`: a hall's map id on the halls' own lane over the world's pixel key.
pub fn spawned_hall_map_id(x: i64, y: i64) -> f64 {
    let span = 2 * WORLD_PIXEL_BOUND;
    let low = ((y + WORLD_PIXEL_BOUND) * span + (x + WORLD_PIXEL_BOUND)) as u32;
    f64::from((WDUN_WORLD_LANE << 28) | low)
}

/// What the worker thread makes once: the location index and the province's law.
pub struct WildSources {
    /// Every location with an exterior (world.js's fill), JSON as MapsFile serializes it.
    pub locations: Vec<Value>,
    /// worldPixelKey -> index into `locations`.
    pub at: HashMap<u32, usize>,
    /// The main story's dungeon map ids (dungeonTextures.js MAIN_STORY_DUNGEON_IDS).
    pub main: Vec<f64>,
    /// The Bay's climate and politic paks, for a place's `where`.
    maps: Option<[Vec<u8>; 3]>,
    /// The traced picture's law and the fit, for a pixel past the Bay.
    land: Option<(LandLaw, Fit)>,
    /// Cyrodiil's mask, None where the picture is not traced (cyrodiilZone.js: online, no zone without the trace).
    pub mask: Option<WildMask>,
}

impl WildSources {
    /// src/world/worldWide/worldGrid.js theatreAt past the Bay: the picker's province id under the pixel's middle.
    fn province_at(&self, x: i64, y: i64) -> Option<u8> {
        let (law, fit) = self.land.as_ref()?;
        let (qx, qy) = fit.bay_to_picture(x as f64 + 0.5, y as f64 + 0.5);
        Some(law.label_at(qx, qy)).filter(|&p| (1..=IMPERIAL_ID).contains(&p))
    }

    /// The location standing on a pixel, if any.
    pub fn location_at(&self, x: i64, y: i64) -> Option<&Value> {
        self.at.get(&world_pixel_key(x as i32, y as i32)).map(|&i| &self.locations[i])
    }

    /// The `where` synthesizeDungeonLocation dresses a clone in (spawnGroundHost.js `_spawnCloneAt`, zoneHallsHost.js
    /// `standOf`): region, its name, politic and climate. Past the Bay the region is the province's
    /// (mapsTables.js regionOfTheatre) and the politic `128 + region`.
    // shortcut: past the Bay the climate is DEFAULT_CLIMATE, not tamrielClimateAt (the continent's bake is not read
    // here); read dfo-terrain's Continent once the app loads it.
    pub fn place_at(&self, x: i64, y: i64) -> Value {
        let bay = dfo_terrain::in_bay(x as i32, y as i32);
        let maps = self.maps.as_ref().and_then(|b| MapsFile::new(&b[0], &b[1], &b[2]).ok());
        let (region, politic, climate) = match (bay, maps.as_ref()) {
            // BAY-OWN: the Bay's own paks answer only on the Bay
            (true, Some(m)) => {
                let (xi, yi) = (x as i32, y as i32);
                (m.region_index_at(xi, yi) as i64, m.politic_index(xi, yi) as i64, m.climate_index(xi, yi))
            }
            _ => {
                let r =
                    self.province_at(x, y).map_or(-1, |p| dfo_assets::maps::BAY_REGION_COUNT as i64 - 1 + i64::from(p));
                (r, 128 + r, dfo_assets::maps::DEFAULT_CLIMATE)
            }
        };
        let name = usize::try_from(region).ok().and_then(|r| REGION_NAMES.get(r)).copied().unwrap_or("");
        json!({ "regionIndex": region, "regionName": name, "politic": politic,
            "climate": serde_json::to_value(world_climate_settings(climate)).unwrap_or(Value::Null) })
    }
}

/// The traced picture off the player's TMAP00I0.IMG and TAMRIEL2.IMG (src/ui/tamrielTrace.js preloadTamrielTrace).
fn trace_of(arena2: &Path) -> Option<Trace> {
    use dfo_assets::img::ImgFile;
    use dfo_assets::palette::DfPalette;
    let read = |n: &str| dfo_scene::build::read_arena2(arena2, n).ok();
    let art = DfPalette::from_file(&read("ART_PAL.COL")?, "ART_PAL.COL").ok()?;
    let picture = ImgFile::load(&read("TMAP00I0.IMG")?, "TMAP00I0.IMG", Some(art.clone())).ok()?;
    let picker = ImgFile::load(&read("TAMRIEL2.IMG")?, "TAMRIEL2.IMG", Some(art)).ok()?;
    let own_name = picture.palette_name();
    let own = DfPalette::from_file(&read(own_name)?, own_name).ok()?;
    let blue = dfo_ui_intro::tamriel_trace::sea_indices(&|i| [own.red(i), own.green(i), own.blue(i)]);
    let (pk, pc) = (picker.bitmap(0, 0)?, picture.bitmap(0, 0)?);
    let t = dfo_ui_intro::tamriel_trace::trace_tamriel_picture(
        &pk.data,
        &pc.data,
        pk.width as usize,
        pk.height as usize,
        &blue,
        true,
    )?;
    Some(Trace { w: t.w, h: t.h, land: t.land, province: t.province })
}

/// cyrodiilZone.js `cyrodiilBox`: every picture unit whose middle is the Imperial Province's, widened a unit each way.
fn cyrodiil_box(law: &LandLaw, fit: &Fit) -> Option<CellBox> {
    let (mut x0, mut y0, mut x1, mut y1) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
    for py in 0..PICTURE_H as i64 {
        for px in 0..PICTURE_W as i64 {
            if law.label_at(px as f64 + 0.5, py as f64 + 0.5) != IMPERIAL_ID {
                continue;
            }
            (x0, y0, x1, y1) = (x0.min(px), y0.min(py), x1.max(px), y1.max(py));
        }
    }
    if x1 < x0 {
        return None;
    }
    let (ax, ay) = fit.picture_to_bay((x0 - 1) as f64, (y0 - 1) as f64);
    let (bx, by) = fit.picture_to_bay((x1 + 2) as f64, (y1 + 2) as f64);
    Some(CellBox { x0: ax.floor() as i64, y0: ay.floor() as i64, x1: bx.ceil() as i64, y1: by.ceil() as i64 })
}

/// Make the sources off a data folder (the worker's job).
pub fn make_sources(arena2: &Path) -> WildSources {
    let maps = crate::places::maps_bytes(arena2).ok();
    let (mut locations, mut at) = (Vec::new(), HashMap::new());
    if let Some(m) = maps.as_ref().and_then(|b| MapsFile::new(&b[0], &b[1], &b[2]).ok()) {
        // world.js: every region, every location with an exterior (all kinds), one per map pixel
        for r in 0..m.region_count() {
            let Ok(reg) = m.region(r) else { continue };
            for l in 0..reg.map_table.len() {
                let Ok(loc) = m.location_in(&reg, r, l) else { continue };
                let Ok(v) = serde_json::to_value(&loc) else { continue };
                if v.pointer("/exterior/exteriorData").is_none_or(Value::is_null) {
                    continue;
                }
                let e = &reg.map_table[l];
                let (px, py) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                at.insert(world_pixel_key(px, py), locations.len());
                locations.push(v);
            }
        }
    }
    let main = dfo_hosts::dungeon::MAIN_STORY_DUNGEON_IDS.iter().map(|&i| f64::from(i)).collect();
    // shortcut: the fit is the authored default (tamrielFrame.js BAY_ORIGIN, PIXELS_PER_PICTURE_UNIT), not the
    // picture's own (bayFitKept.js fitBayToPicture); run the fit here once its inputs are read online.
    let fit = Fit { ox: 862.0, oy: 975.0, ppu: 18.75 };
    let land = trace_of(arena2).map(|t| (LandLaw::new(&t), fit));
    let mut s = WildSources { locations, at, main, maps, land, mask: None };
    if let Some((law, fit)) = s.land.as_ref() {
        // shortcut: the province's inland water (cyrodiilZone.js NIBEN-SEA) is not the zone's; the mask's
        // fill_enclosed takes the lakes the land rings.
        let pixel_in = |x: i64, y: i64| {
            let (qx, qy) = fit.bay_to_picture(x as f64 + 0.5, y as f64 + 0.5);
            !dfo_terrain::in_bay(x as i32, y as i32) && law.label_at(qx, qy) == IMPERIAL_ID
        };
        s.mask = dfo_arena::wild::cyrodiil::cyrodiil_mask_of(cyrodiil_box(law, fit), &pixel_in);
    }
    s
}

type Made = Arc<OnceLock<Arc<WildSources>>>;

/// The sources for a data folder, made once on a worker thread: None until it is done.
fn sources(arena2: &Path) -> Option<Arc<WildSources>> {
    static ONE: OnceLock<Mutex<HashMap<PathBuf, Made>>> = OnceLock::new();
    let cell = {
        let mut m = ONE.get_or_init(Default::default).lock().ok()?;
        if let Some(c) = m.get(arena2) {
            c.clone()
        } else {
            let c: Arc<OnceLock<Arc<WildSources>>> = Arc::default();
            m.insert(arena2.to_path_buf(), c.clone());
            let (c2, p) = (c.clone(), arena2.to_path_buf());
            std::thread::spawn(move || {
                let _ = c2.set(Arc::new(make_sources(&p)));
            });
            c
        }
    };
    cell.get().cloned()
}

/// The open zone's halls of the day online (their pixels), as the book last picked them; empty offline.
static DAY_HALLS: Mutex<Vec<(i64, i64)>> = Mutex::new(Vec::new());

/// spawnStandHost.js `_locationToBuild`'s hall source: online, the open zone's hall of the day stands on the pixel
/// (zoneHallsHost.js standIn), asked before a capital, an Arena place or the countryside past the Bay.
pub fn hall_stands(px: i32, py: i32) -> bool {
    DAY_HALLS.lock().is_ok_and(|h| h.contains(&(i64::from(px), i64::from(py))))
}

/// The book: what moments were already driven.
#[derive(Default)]
pub struct WildBook {
    src: Option<Arc<WildSources>>,
    /// The last pixel stood on (a new pixel is a build).
    last: Option<(i64, i64)>,
    /// The hall day picked.
    day: Option<f64>,
    /// The halls of the day (the picks, kept to know a hall is entered).
    pub halls: Vec<dfo_arena::wild::halls::WildHall>,
}

impl WildBook {
    /// Hand in sources already made (tests).
    #[cfg(test)]
    pub fn with_sources(src: Arc<WildSources>) -> Self {
        WildBook { src: Some(src), ..Default::default() }
    }

    /// The drive words due this frame at map pixel `me` and wall clock `wall_ms`.
    pub fn drive(&mut self, arena2: Option<&Path>, me: Option<(f64, f64)>, wall_ms: f64) -> Vec<DriveWord> {
        if self.src.is_none() {
            self.src = arena2.and_then(sources);
        }
        let Some(src) = self.src.clone() else { return Vec::new() };
        let mut out = Vec::new();
        // zoneHallsHost.js activeOf: the day's picks over the zone's mask, again when the day turns
        // shortcut: the relay's shared clock skew (_wdunSkew) is not heard; the wall clock is read.
        let day = (wall_ms / WDUN_DAY_MS).floor();
        if let Some(mask) = src.mask.as_ref().filter(|_| self.day != Some(day)) {
            self.day = Some(day);
            // shortcut: `free` is the index's places and their neighbours; the sea and wet ground
            // (zoneHallsHost.js ground) are not asked. Ask them when the continent's bake is read.
            let mut taken = Vec::new();
            for l in &src.locations {
                if let Some((x, y)) = pixel_of(l) {
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            taken.push((x + dx as f64, y + dy as f64));
                        }
                    }
                }
            }
            let set: std::collections::HashSet<(i64, i64)> = taken.iter().map(|&(x, y)| (x as i64, y as i64)).collect();
            let free = |x: f64, y: f64| !set.contains(&(x as i64, y as i64));
            self.halls =
                dfo_arena::wild::halls::wild_hall_picks(mask, &free, day, dfo_arena::wild::halls::WILD_HALL_POOL_MAX);
            // bands: the day's halls told to the build (places.rs asks `hall_stands` in _locationToBuild's order)
            if let Ok(mut h) = DAY_HALLS.lock() {
                *h = self.halls.iter().map(|h| (h.x as i64, h.y as i64)).collect();
            }
            out.push(DriveWord::HallsPick {
                mask: mask.clone(),
                taken,
                day,
                pool_max: dfo_arena::wild::halls::WILD_HALL_POOL_MAX,
            });
        }
        let Some((fx, fy)) = me else { return out };
        let (x, y) = (fx.floor() as i64, fy.floor() as i64);
        if self.last == Some((x, y)) {
            return out;
        }
        // bands: the land a spawn's gates read (spawnGroundPlace.js spawnAt: the climate, the ruin's plateau); while it
        // loads the pixel is asked again next frame. No data folder (tests) reads no land and gates nothing.
        let land = arena2.map(crate::hosts::tv_wild::land);
        if matches!(land, Some(None)) {
            return out;
        }
        self.last = Some((x, y));
        let place = src.place_at(x, y);
        // zoneHallsHost.js standIn: a hall on a pixel inside the zone, never over a place it did not make
        let hall = src
            .mask
            .as_ref()
            .filter(|m| wild_inside(Some(m), fx, fy))
            .and_then(|_| dfo_arena::wild::halls::wild_hall_at(&self.halls, x as f64, y as f64));
        if hall.is_some() && src.location_at(x, y).is_none() {
            let templates = hall_templates(&src);
            if let Some(t) = dfo_worldrules::spawned::pick_template(templates.len(), WDUN_SALT, x as f64, y as f64)
                .and_then(|i| templates.get(i))
            {
                out.push(DriveWord::HallStand {
                    template: (*t).clone(),
                    salt: WDUN_SALT,
                    px: x as f64,
                    py: y as f64,
                    place,
                    map_id: Some(spawned_hall_map_id(x, y)),
                });
            }
            return out;
        }
        // spawnGroundHost.js _spawnCloneAt, asked where the roll stands a spawn on a pixel no place holds
        // (spawnGroundHost.js tvLocationAt: online, no place in the index, spawnsDungeon)
        let salt = dfo_worldrules::spawned::WORLD_SALT;
        if src.location_at(x, y).is_none()
            && dfo_worldrules::spawned::spawns_dungeon(
                salt,
                fx.floor(),
                fy.floor(),
                dfo_worldrules::spawned::ANY_SPAWN_CHANCE,
            )
            && land.flatten().is_none_or(|land| {
                dfo_rulesl::ground_place::spawn_at(&SpawnReads { src: &src, land }, x as i32, y as i32, false)
            })
        {
            let main = src.main.clone();
            let locations: Vec<Value> = src.locations.iter().filter(|l| !is_main(l, &main)).cloned().collect();
            out.push(DriveWord::SpawnAt { locations, main, salt, px: x as f64, py: y as f64, place });
        }
        out
    }
}

/// spawnGroundHost.js's handles to the spawn law (spawnGroundPlace.js createSpawnGroundPlace) over the book's sources
/// and the land: the open zone's mask, the climate, the ruin's plateau (spawnedDungeons.js plateauDry, dfo-rulesab)
/// and, past the Bay, a place standing first (tamrielPlacesHost.js placeOnPixel, the places bake's).
// shortcut: no road network reaches the client (`terrainGen.roads()` is null), so no path test; the clocks are the
// spawn ledger's, asked by the caller (spawn_at runs with `clocks` false).
struct SpawnReads<'a> {
    src: &'a WildSources,
    land: &'a crate::hosts::tv_wild::Land,
}

impl dfo_rulesl::ground_place::SpawnWorld for SpawnReads<'_> {
    fn ether_sea(&self) -> bool {
        true
    }
    fn in_open_zone(&self, px: i32, py: i32) -> bool {
        self.src.mask.as_ref().is_some_and(|m| wild_inside(Some(m), f64::from(px), f64::from(py)))
    }
    fn climate(&self, px: i32, py: i32) -> i32 {
        self.land.climate(i64::from(px), i64::from(py))
    }
    fn plateau_dry(&self, px: i32, py: i32) -> bool {
        dfo_rulesab::spawn_ground::plateau_dry(&self.land.ground, i64::from(px), i64::from(py))
    }
    fn spawn_gone(&self, _: i32, _: i32) -> bool {
        false
    }
    fn path_free(&self, _: i32, _: i32) -> Option<bool> {
        None
    }
    fn place_at(&self, px: i32, py: i32) -> bool {
        crate::hosts::tv_wild::bake_place_at(px, py)
    }
}

fn is_main(l: &Value, main: &[f64]) -> bool {
    l.pointer("/mapTableData/mapId").and_then(Value::as_f64).is_some_and(|m| main.contains(&m))
}

fn pixel_of(l: &Value) -> Option<(f64, f64)> {
    let lo = l.pointer("/mapTableData/longitude")?.as_i64()? as i32;
    let la = l.pointer("/mapTableData/latitude")?.as_i64()? as i32;
    let (x, y) = longitude_latitude_to_map_pixel(lo, la);
    Some((f64::from(x), f64::from(y)))
}

/// zoneHallsHost.js `standOf`'s pool: spawnTemplates over the index (no main story dungeon), wildHallTemplateOk's.
fn hall_templates(src: &WildSources) -> Vec<&Value> {
    let main = &src.main;
    let idx = dfo_worldrules::spawned::spawn_templates(&src.locations, &|id: &Value| {
        id.as_f64().is_some_and(|m| main.contains(&m))
    });
    idx.into_iter()
        .map(|i| &src.locations[i])
        .filter(|l| dfo_arena::wild::halls::wild_hall_template_ok(Some(l)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(mask: Option<WildMask>) -> Arc<WildSources> {
        let loc = json!({ "name": "Crypt", "hasDungeon": true, "mapTableData": { "mapId": 5, "longitude": 0, "latitude": 0 },
            "exterior": { "exteriorData": { "x": 1 } }, "dungeon": { "blocks": [{ "blockName": "B.RDB" }] } });
        Arc::new(WildSources { locations: vec![loc], at: HashMap::new(), main: vec![], maps: None, land: None, mask })
    }

    #[test]
    fn hall_map_id_on_its_lane_past_the_bay() {
        let id = spawned_hall_map_id(2500, -300) as u32;
        assert_eq!(id >> 28, WDUN_WORLD_LANE);
        assert_ne!(spawned_hall_map_id(2500, -300), spawned_hall_map_id(-300, 2500));
    }

    #[test]
    fn a_spawn_pixel_drives_spawn_at_past_the_bay() {
        let s = src(None);
        let salt = dfo_worldrules::spawned::WORLD_SALT;
        // a pixel past the Bay (x > 1000) the roll stands a spawn on
        let (x, y) = (1000..4000)
            .flat_map(|x| (0..40).map(move |y| (x, y)))
            .find(|&(x, y)| {
                dfo_worldrules::spawned::spawns_dungeon(
                    salt,
                    x as f64,
                    y as f64,
                    dfo_worldrules::spawned::ANY_SPAWN_CHANCE,
                )
            })
            .expect("a spawn pixel");
        assert!(!dfo_terrain::in_bay(x, y));
        let mut b = WildBook::with_sources(s);
        let w = b.drive(None, Some((f64::from(x), f64::from(y))), 0.0);
        assert!(matches!(w.last(), Some(DriveWord::SpawnAt { px, .. }) if *px == f64::from(x)));
        assert!(b.drive(None, Some((f64::from(x), f64::from(y))), 0.0).is_empty(), "once a pixel");
    }

    #[test]
    fn halls_picked_once_a_day() {
        let mut spec = dfo_arena::wild::mask::MaskSpec::new(40, 40);
        let all = |_: i64, _: i64| true;
        spec.ox = 2000;
        spec.oy = 600;
        spec.cell = 4;
        spec.in_zone = Some(&all);
        let mask = dfo_arena::wild::mask::build_wild_mask(&spec);
        let mut b = WildBook::with_sources(src(Some(mask)));
        let w = b.drive(None, None, 3.0 * WDUN_DAY_MS);
        assert!(matches!(w.as_slice(), [DriveWord::HallsPick { day, .. }] if *day == 3.0));
        assert!(b.drive(None, None, 3.5 * WDUN_DAY_MS).is_empty());
        assert_eq!(b.drive(None, None, 4.0 * WDUN_DAY_MS).len(), 1);
    }

    #[test]
    fn place_past_the_bay_without_a_trace_has_no_region() {
        let p = src(None).place_at(3000, 2000);
        assert_eq!(p["regionIndex"], json!(-1));
    }

    #[test]
    fn the_sources_off_arena2() {
        let Some(a2) = dfo_assets::arena2_path() else { return };
        let s = make_sources(Path::new(&a2));
        assert!(s.locations.len() > 1000, "the index holds every place");
        let m = s.mask.as_ref().expect("the trace makes the zone");
        assert!(m.inside.contains(&1), "Cyrodiil has cells");
        assert!(m.ox > 1000 || m.oy > 500, "Cyrodiil lies past the Bay");
        let (cx, cy) = (m.ox + m.cell * m.width as i64 / 2, m.oy + m.cell * m.height as i64 / 2);
        let p = s.place_at(cx, cy);
        assert!(p["regionIndex"].as_i64().unwrap_or(-1) >= 62, "a province's region past the Bay: {p}");
    }

    /// spawnGroundPlace.js spawnAt's gates over the land: a roll on the open sea or on wet ground stands no spawn, on
    /// the Bay and past it; the plateau's dry test is dfo-rulesab's.
    #[test]
    fn a_spawn_roll_on_wet_ground_stands_none() {
        use dfo_rulesl::ground_place::SpawnWorld;
        let Some(a2) = dfo_assets::arena2_path() else { return };
        let a2 = Path::new(&a2);
        let started = std::time::Instant::now();
        let land = loop {
            if let Some(l) = crate::hosts::tv_wild::land(a2) {
                break l;
            }
            if started.elapsed().as_secs() > 120 {
                return eprintln!("skipped: no continent");
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        let s = src(None);
        let salt = dfo_worldrules::spawned::WORLD_SALT;
        for (xs, ys) in [(0..1000, 0..500), (1000..3000, -400..0)] {
            let rolls: Vec<(i32, i32)> = ys
                .flat_map(|y| xs.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    dfo_worldrules::spawned::spawns_dungeon(
                        salt,
                        x.into(),
                        y.into(),
                        dfo_worldrules::spawned::ANY_SPAWN_CHANCE,
                    )
                })
                .take(400)
                .collect();
            let wet =
                rolls.iter().find(|&&(x, y)| land.climate(x.into(), y.into()) == dfo_assets::maps::climates::OCEAN);
            let &(wx, wy) = wet.expect("a roll on the sea");
            let mut b = WildBook::with_sources(s.clone());
            let w = b.drive(Some(a2), Some((f64::from(wx), f64::from(wy))), 0.0);
            assert!(!w.iter().any(|d| matches!(d, DriveWord::SpawnAt { .. })), "sea at ({wx}, {wy})");
            let dry = rolls.iter().find(|&&(x, y)| {
                SpawnReads { src: &s, land }.climate(x, y) != dfo_assets::maps::climates::OCEAN
                    && dfo_rulesab::spawn_ground::plateau_dry(&land.ground, x.into(), y.into())
                    && !crate::hosts::tv_wild::bake_place_at(x, y)
            });
            let &(dx, dy) = dry.expect("a roll on dry ground");
            let w = b.drive(Some(a2), Some((f64::from(dx), f64::from(dy))), 0.0);
            assert!(w.iter().any(|d| matches!(d, DriveWord::SpawnAt { .. })), "dry at ({dx}, {dy})");
        }
    }
}
