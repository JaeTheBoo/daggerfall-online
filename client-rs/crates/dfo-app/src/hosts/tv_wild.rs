//! The travel view's roaming bands and sea raiders (src/scenes/world.js `travelViewBands`, `bandOk`, `bandMake`,
//! `bandPlace`, `travelViewRaiders`, `tvRaidOpen`, `tvRaidSea`; src/scenes/travelViewMarks.js TV7 and OWS3): the
//! bands about the traveller (dfo-rulesc `bands_near`) and the raiders (dfo-events `raiders_near`), each drawn where a
//! peer's chase says it is (the region chase's `peer_chase`, heard by [`RegionChase`]) or else where it wanders.
//!
//! The land they read is the Bay's WOODS.WLD with the continent round it (`tvWater`), the Bay's places and the places
//! bake past it (`_bandPlacePixels`, `bandGroundPastBay`), made once off the game's data on a worker thread.
//!
//! Departures, named: this client runs no chase of its own (`_bandChase`, `tvRaid.chase`), so no mark is a chase and
//! none is held at the edge; no raider stands as a ship of the sea (`naval.raiderShipOf`).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use dfo_assets::maps::{climates, longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::woods::WoodsFile;
use dfo_events::raid::sea::{
    pixel_of_native, raiders_near, Raider, RaiderPlace, NATIVE_PIXEL, RAIDER_LABEL, RAIDER_REACH_PX,
};
use dfo_rulesc::systems::travel::bands::{
    band_label, band_level_of, band_make_seed, band_pixel_of, band_size_of, bands_near, wander_at, Band, BAND_LIFE_MS,
    BAND_REACH_PX,
};
use dfo_rulesc::systems::travel::seeded_rng;
use dfo_rulesy::country::WATER_BYTE;
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::TERRAIN_SIZE;

use crate::hosts::windows::region_chase::RegionChase;

/// world.js TV_RAID_LIST_MS: how often (real ms) the sails about the traveller are read again.
pub const TV_RAID_LIST_MS: f64 = 500.0;
/// A band's or a raider's mark floats this far over the ground, m (tvSceneKept's lift).
pub const TV_WILD_LIFT: f64 = 2.0;

/// The land the bands and the raiders read.
pub struct Land {
    pub ground: GroundWoods<'static>,
    pub maps: &'static MapsFile<'static>,
    /// world.js `_bandPlacePixels`: every MAPS.BSA place's pixel (a band never stands on one).
    places: HashSet<(i64, i64)>,
}

impl Land {
    fn load(arena2: &Path) -> Option<Self> {
        let leak = |b: Vec<u8>| -> &'static [u8] { Box::leak(b.into_boxed_slice()) };
        let [m, c, p] = crate::places::maps_bytes(arena2).ok()?;
        let maps: &'static MapsFile<'static> = Box::leak(Box::new(MapsFile::new(leak(m), &c, &p).ok()?));
        let woods = WoodsFile::new(leak(dfo_scene::build::read_arena2(arena2, "WOODS.WLD").ok()?)).ok()?;
        let woods: &'static WoodsFile<'static> = Box::leak(Box::new(woods));
        let continent: &'static Continent = Box::leak(Box::new(Continent::load_default().ok()?));
        let mut places = HashSet::new();
        for r in 0..maps.region_count() {
            let Ok(reg) = maps.region(r) else { continue };
            for e in &reg.map_table {
                let (x, y) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                places.insert((i64::from(x), i64::from(y)));
            }
        }
        Some(Land { ground: GroundWoods { bay: woods, continent }, maps, places })
    }

    /// world.js `tvWater`: the pixel's height byte at or under the water's.
    pub fn water(&self, px: i64, py: i64) -> bool {
        f64::from(self.ground.height_map_value(px as i32, py as i32)) <= WATER_BYTE
    }

    pub fn climate(&self, px: i64, py: i64) -> i32 {
        self.ground.climate(self.maps, px as i32, py as i32)
    }

    /// world.js `bandOk` on a native point: the Bay's map or the Eltheric Ocean's box, or the land past the Bay off its
    /// places (`bandGroundPastBay`), never water nor a place's pixel.
    pub fn band_ok(&self, x: f64, z: f64) -> bool {
        let (px, py) = pixel_of_native(x, z);
        let (px, py) = (px as i64, py as i64);
        let (xi, yi) = (px as i32, py as i32);
        let bay_or_ether = dfo_terrain::in_bay(xi, yi) || dfo_terrain::ether::in_ether(xi, yi);
        // shortcut: past the Bay the biome is taken to answer and the place is the bake's (its live countryside is
        // not asked); ask tamrielFauna's biome and the live roll when the travel view reads them.
        let past = || {
            let traced = crate::places::places_bake().is_some();
            dfo_rulesc::systems::tamriel_fauna::band_ground_past_bay(traced, true, bake_place_at(xi, yi), false, "")
        };
        (bay_or_ether || past()) && !self.water(px, py) && !self.places.contains(&(px, py))
    }

    /// world.js `tvRaidOpen`: a raider's birth, on the open sea - the Ocean's climate and every pixel about it water.
    pub fn raid_open(&self, px: f64, py: f64) -> bool {
        let (px, py) = (px as i64, py as i64);
        if !dfo_rulesh::world_lanes::on_world_sea(px, py, true) || self.climate(px, py) != climates::OCEAN {
            return false;
        }
        (-1..=1).all(|dy| (-1..=1).all(|dx| self.water(px + dx, py + dy)))
    }

    /// world.js `tvRaidSea`: a native point on the water, its square's four corners water.
    // shortcut: the kernel's own ground there (kernelSea.js, landforms over sampleKernel) is not asked; the square's
    // corners stand for it until createKernelSea is ported.
    pub fn raid_sea(&self, x: f64, z: f64) -> bool {
        let (px, py) = pixel_of_native(x, z);
        let (px, py) = (px as i64, py as i64);
        let water = |x: i64, y: i64| self.water(x, y);
        dfo_rulesh::world_lanes::on_world_sea(px, py, true)
            && dfo_rulesh::world_lanes::square_corners_all(&water, px, py)
    }
}

/// tamrielPlacesHost.js `placeOnPixel` off the places bake: a capital's span, an Arena place or the countryside's row
/// stands on the pixel past the Bay.
pub fn bake_place_at(px: i32, py: i32) -> bool {
    crate::places::places_bake().is_some_and(|b| {
        b.capital_on(px, py).is_some() || b.arena_on(px, py).is_some() || b.country.contains_key(&(px, py))
    })
}

type Made = Arc<OnceLock<Option<Land>>>;

/// The land for a data folder, made once on a worker thread (the continent reads for seconds): None until it is done
/// or where the files will not load.
pub fn land(arena2: &Path) -> Option<&'static Land> {
    static ONE: OnceLock<Mutex<Vec<(PathBuf, &'static Made)>>> = OnceLock::new();
    let cell: &'static Made = {
        let mut m = ONE.get_or_init(Default::default).lock().ok()?;
        if let Some((_, c)) = m.iter().find(|(p, _)| p == arena2) {
            c
        } else {
            let c: &'static Made = Box::leak(Box::default());
            m.push((arena2.to_path_buf(), c));
            let (c2, p) = (c.clone(), arena2.to_path_buf());
            std::thread::spawn(move || {
                let _ = c2.set(Land::load(&p));
            });
            c
        }
    };
    cell.get().and_then(Option::as_ref)
}

/// A mark the travel view draws: key, label, scene point, kind.
pub type WildMark = (String, String, [f64; 3], &'static str);

/// What a frame's marks read: the traveller's pixel, the scene's origin pixel, the bands' and the raiders' clocks
/// (`bandNowMs`, `raidNowMs`), the real clock (`performance.now()`) and whether the bands and the raiders show.
#[derive(Clone, Copy, Debug)]
pub struct WildAsk {
    pub at: (i32, i32),
    pub origin: (i32, i32),
    pub band_ms: f64,
    pub raid_ms: f64,
    pub now: f64,
    pub online: bool,
    pub bands: bool,
    pub raiders: bool,
}

#[derive(Default)]
pub struct TvWild {
    /// `tvBandSeen`: the bands' pixel, life and night they were listed for, and the list with each one's make.
    seen: Option<((f64, f64), f64, bool, Vec<(Band, Option<String>)>)>,
    /// `tvRaid.at` and `tvRaid.list`.
    raids: Option<(f64, Vec<(Raider, RaiderPlace)>)>,
}

impl TvWild {
    /// `travelViewBands`: the bands about the traveller, listed again when the pixel or the life turns.
    fn bands(&mut self, land: &Land, a: &WildAsk) -> &[(Band, Option<String>)] {
        let at = band_pixel_of(f64::from(a.at.0), f64::from(a.at.1));
        let life = (a.band_ms / BAND_LIFE_MS).floor();
        if self.seen.as_ref().is_none_or(|s| s.0 != at || s.1 != life) {
            // world.js bandNight: the sky's night at the life's middle (online the relay's clock; offline the same
            // clock stands for the game's sky).
            let mid = life * BAND_LIFE_MS + BAND_LIFE_MS / 2.0;
            let night = match self.seen.as_ref().filter(|s| s.1 == life) {
                Some(s) => s.2,
                None => {
                    let m = dfo_events::starfall::night::sky_classic_minutes(mid).rem_euclid(1440.0);
                    !(360.0..=1080.0).contains(&m)
                }
            };
            let mut ok = |x: f64, z: f64| land.band_ok(x, z);
            let list = bands_near(at, a.band_ms, night, &mut ok, BAND_REACH_PX);
            let list = list.into_iter().map(|b| (band_make(land, &b, a.online), b)).map(|(m, b)| (b, m)).collect();
            self.seen = Some((at, life, night, list));
        }
        self.seen.as_ref().map_or(&[], |s| &s.3)
    }

    /// `travelViewRaiders`: the raiders about the traveller at the shared clock, read again each TV_RAID_LIST_MS.
    fn raiders(&mut self, land: &Land, a: &WildAsk) -> &[(Raider, RaiderPlace)] {
        if self.raids.as_ref().is_none_or(|r| a.now - r.0 >= TV_RAID_LIST_MS) {
            let (mut open, mut sea) = (|x: f64, y: f64| land.raid_open(x, y), |x: f64, z: f64| land.raid_sea(x, z));
            let (x, y) = (f64::from(a.at.0), f64::from(a.at.1));
            self.raids = Some((a.now, raiders_near(x, y, a.raid_ms, &mut open, &mut sea, RAIDER_REACH_PX)));
        }
        self.raids.as_ref().map_or(&[], |r| &r.1)
    }

    /// travelViewMarks.js TV7 and OWS3: each band with its kind and number where it walks, each raider within the
    /// grid's `reach` where it sails; one a peer's chase holds, where they say it is. Spent ones are not marked.
    pub fn marks(
        &mut self,
        land: &Land,
        rc: &mut RegionChase,
        a: &WildAsk,
        reach: i32,
        ground: impl Fn(f64, f64) -> Option<f64>,
        feet_y: f64,
    ) -> Vec<WildMark> {
        let scene = |x: f64, z: f64| {
            let mx = (x / NATIVE_PIXEL - f64::from(a.origin.0)) * TERRAIN_SIZE;
            let mz = (f64::from(a.origin.1) - 499.0 + z / NATIVE_PIXEL) * TERRAIN_SIZE;
            [mx, ground(mx, mz).unwrap_or(feet_y) + TV_WILD_LIFT, mz]
        };
        let mut out = Vec::new();
        if a.bands {
            let bands: Vec<(Band, Option<String>)> = self.bands(land, a).to_vec();
            for (b, label) in bands {
                let Some(label) = label else { continue };
                if rc.band_books.spent.contains(&b.id) {
                    continue;
                }
                // bandPlace: a peer's chase, else its wander
                let (x, z) = match rc.peer_chase(true, &b.id, a.now) {
                    Some(h) => (h.x, h.z),
                    None => {
                        let w = wander_at(&b, a.band_ms, &mut |x, z| land.band_ok(x, z));
                        (w.x, w.z)
                    }
                };
                out.push((format!("band:{}", b.id), label, scene(x, z), "band"));
            }
        }
        if a.raiders {
            let me = (f64::from(a.at.0), f64::from(a.at.1));
            let raids: Vec<(Raider, RaiderPlace)> = self.raiders(land, a).to_vec();
            for (r, p) in raids {
                if rc.raid_books.spent.contains(&r.id) {
                    continue;
                }
                let (x, z) = rc.peer_chase(false, &r.id, a.now).map_or((p.x, p.z), |h| (h.x, h.z));
                let (px, py) = pixel_of_native(x, z);
                if (px - me.0).abs().max((py - me.1).abs()) > f64::from(reach.max(1)) {
                    continue;
                }
                out.push((format!("raid:{}", r.id), RAIDER_LABEL.into(), scene(x, z), "raider ship"));
            }
        }
        out
    }
}

/// world.js `bandMake`: the band's label off its themed group, rolled from its birthplace's table at the band's own
/// level online (each viewer's offline), its night and its own number; None where nothing rolls.
// shortcut: the fauna band past the Bay (`maps.getFaunaBand`) and the open zone's x4 pack (`wildBornHere`, exteriorFoes.js WILD_PACK_MULT) are not
// read; the climate's table and the band's own number stand. Read them when the travel view has the zone's mask.
fn band_make(land: &Land, b: &Band, online: bool) -> Option<String> {
    let (px, py) = pixel_of_native(b.born.0, b.born.1);
    let ctx = dfo_sysa::encounters::EncounterCtx {
        climate_index: Some(f64::from(land.climate(px as i64, py as i64))),
        player_level: online.then(|| band_level_of(b)),
        in_location_rect: false,
        game_minutes: if b.night { 0.0 } else { 720.0 },
        ..Default::default()
    };
    let table = dfo_rulesd::systems::camp_encounters::classic_table;
    let mut rolls = seeded_rng(band_make_seed(b));
    let hit =
        dfo_rulesd::systems::camp_encounters::roll_group_composition(&ctx, Some(band_size_of(b)), &table, &mut rolls)?;
    let first = *hit.mobile_types.first()?;
    let name = dfo_arena::arena::ladder::enemy_display_name(first);
    Some(band_label(name, hit.mobile_types.len() as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land() -> Option<&'static Land> {
        let a = dfo_assets::arena2_path()?;
        let started = std::time::Instant::now();
        loop {
            if let Some(l) = super::land(&a) {
                return Some(l);
            }
            if started.elapsed().as_secs() > 120 {
                return None;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    fn ask(at: (i32, i32), ms: f64) -> WildAsk {
        WildAsk { at, origin: at, band_ms: ms, raid_ms: ms, now: 0.0, online: true, bands: true, raiders: true }
    }

    /// Bands stand on the land about the traveller, on the Bay and past it, each labelled; none where they are off.
    #[test]
    fn bands_walk_the_land_on_the_bay_and_past_it() {
        let Some(l) = land() else { return eprintln!("skipped: no ARENA2 or continent") };
        for at in [(200, 200), (1400, -200)] {
            let mut found = 0;
            for life in 0..6 {
                let mut w = TvWild::default();
                let a = ask(at, f64::from(life) * BAND_LIFE_MS + 1000.0);
                let marks = w.marks(l, &mut RegionChase::default(), &a, 3, |_, _| None, 0.0);
                for (key, label, p, kind) in &marks {
                    if *kind == "band" {
                        assert!(key.starts_with("band:b") && !label.is_empty(), "{key} {label}");
                        assert!(p[1] == TV_WILD_LIFT);
                        found += 1;
                    }
                }
                let off = WildAsk { bands: false, raiders: false, ..a };
                assert!(w.marks(l, &mut RegionChase::default(), &off, 3, |_, _| None, 0.0).is_empty());
            }
            assert!(found > 0, "no band in six lives about {at:?}");
        }
    }

    /// A band a peer's chase holds is drawn where the peer said; one spent is not drawn.
    #[test]
    fn a_peer_chase_places_the_band_and_a_spent_one_goes() {
        let Some(l) = land() else { return eprintln!("skipped: no ARENA2 or continent") };
        let (at, ms) = ((200, 200), 1000.0);
        let mut w = TvWild::default();
        let lives = (0..12).map(|k| ask(at, ms + f64::from(k) * BAND_LIFE_MS));
        let found = lives.into_iter().find_map(|a| {
            let m = TvWild::default().marks(l, &mut RegionChase::default(), &a, 3, |_, _| None, 0.0);
            m.into_iter().find(|m| m.3 == "band").map(|m| (m.0, a))
        });
        let Some((key, a)) = found else { return eprintln!("skipped: no band about the pixel") };
        let id = key.trim_start_matches("band:").to_string();
        let mut rc = RegionChase::default();
        let (x, z) = (f64::from(at.0) * NATIVE_PIXEL + 5.0, (499.0 - f64::from(at.1)) * NATIVE_PIXEL + 7.0);
        rc.bands
            .insert(id.clone(), dfo_rulesc::systems::travel::region_chase::PeerChase { from: "p".into(), hold: 1e9 });
        rc.band_books.marks.insert(id.clone(), crate::hosts::windows::region_chase::Heard { x, z, at: 0.0 });
        let m = w.marks(l, &mut rc, &a, 3, |_, _| None, 0.0);
        let p = m.iter().find(|m| m.0 == key).expect("the band still marked").2;
        let want = [
            (x / NATIVE_PIXEL - f64::from(at.0)) * TERRAIN_SIZE,
            (f64::from(at.1) - 499.0 + z / NATIVE_PIXEL) * TERRAIN_SIZE,
        ];
        assert!((p[0] - want[0]).abs() < 1e-6 && (p[2] - want[1]).abs() < 1e-6, "{p:?} {want:?}");
        rc.band_books.spent.insert(id);
        assert!(!w.marks(l, &mut rc, &a, 3, |_, _| None, 0.0).iter().any(|m| m.0 == key), "spent");
    }

    /// The raiders sail only on the open sea; a land pixel is no birth.
    #[test]
    fn raiders_are_born_on_the_open_sea_only() {
        let Some(l) = land() else { return eprintln!("skipped: no ARENA2 or continent") };
        // Daggerfall's city pixel is land; the Iliac Bay's open water south-west of it is sea.
        assert!(!l.raid_open(207.0, 213.0));
        let sea = (0..500).flat_map(|y| (0..1000).map(move |x| (x, y))).find(|&(x, y)| l.raid_open(x as f64, y as f64));
        let (sx, sy) = sea.expect("some open sea on the Bay");
        assert!(l.water(sx as i64, sy as i64));
    }
}
