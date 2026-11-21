//! What the world frame's online hosts read off the live place rather than the offline `--scene` samples: Windfall's
//! day (src/scenes/windfallHost.js reads the player's pixel, its climate and the shared clock) and the Starfall's
//! stars of the night (src/scenes/starfall/starfallHost.js `nightSites` and `placeOf`, over the gate's scan of the
//! Bay, src/scenes/world.js `gateScanOf`, made a slice a frame).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use dfo_assets::maps::{MapsFile, REGION_NAMES};
use dfo_assets::woods::WoodsFile;
use dfo_events::gate::law::{gate_at, gate_phase};
use dfo_events::gate::site::{find_gate_site, BayMaps, GateScan, GateScanner, MapRow};
use dfo_events::starfall::law::{star_in_window, star_night_at};
use dfo_events::starfall::sites::{find_star_sites, BayScan, StarSite, Town};
use dfo_hosts::events::starfall::StarInSky;
use dfo_hosts::windfall_model::DebugMode;
use dfo_net::scene_feed::{SceneBook, StarKey};
use dfo_travel::clock::shared_classic_minutes;
use dfo_worldrules::spawned::{spawns_dungeon, ANY_SPAWN_CHANCE, WORLD_SALT};

use crate::world::wind::WindDay;

/// Windfall's day on the shared clock at `wall_ms` over world pixel `pixel` of MAPS climate `climate`: the
/// climate's nature set, the mod in its own Auto mode and no gust asked.
// shortcut: the wall clock stands for the relay's (NetWorld keeps its offset private); read it once it is public.
pub fn wind_day(climate: i32, pixel: (i32, i32), wall_ms: f64) -> WindDay {
    WindDay {
        climate,
        nature_archive: dfo_assets::maps::world_climate_settings(climate).nature_set,
        map_pixel: pixel,
        minutes: shared_classic_minutes(wall_ms),
        mode: DebugMode::Auto,
        gust_test: false,
        heading: None,
    }
}

/// MAPS.BSA, CLIMATE.PAK, POLITIC.PAK and WOODS.WLD, read once for the scan.
struct BayBytes {
    maps: [Vec<u8>; 3],
    woods: Vec<u8>,
}

/// The Bay's map as the gate's scan reads it (world.js hands `gateScanner` the maps and WOODS' heights).
struct AppBay<'a> {
    maps: &'a MapsFile<'a>,
    woods: &'a WoodsFile<'a>,
}

impl BayMaps for AppBay<'_> {
    fn region_count(&self) -> usize {
        self.maps.region_count()
    }
    fn region(&self, r: usize) -> Option<(Vec<MapRow>, Vec<String>)> {
        let reg = self.maps.region(r).ok()?;
        let rows = reg
            .map_table
            .iter()
            .map(|e| MapRow { map_id: f64::from(e.map_id), location_type: f64::from(e.location_type) })
            .collect();
        Some((rows, reg.map_names))
    }
    fn climate_index(&self, x: usize, y: usize) -> f64 {
        f64::from(self.maps.climate_index(x as i32, y as i32))
    }
    fn politic_index(&self, x: usize, y: usize) -> f64 {
        f64::from(self.maps.politic_index(x as i32, y as i32))
    }
    fn region_index_at(&self, x: usize, y: usize) -> f64 {
        f64::from(self.maps.region_index_at(x as i32, y as i32))
    }
    fn height_at(&self, x: usize, y: usize) -> Option<f64> {
        Some(f64::from(self.woods.height_map_value(x as i32, y as i32)))
    }
    fn spawns_dungeon(&self, x: usize, y: usize) -> bool {
        // shortcut: the world's own salt; a relay that names another (world.js `_spawnSalt`) is not read yet.
        spawns_dungeon(WORLD_SALT, x as f64, y as f64, ANY_SPAWN_CHANCE)
    }
}

/// The gate's scan as the star sites read it: the pixels by the Bay's own id, and each pixel's town.
fn star_scan(g: &GateScan) -> BayScan {
    let town = |t: &dfo_events::gate::site::GateTown| Town {
        name: t.name.clone(),
        px: t.px,
        py: t.py,
        region: t.region,
        area: t.area,
    };
    BayScan {
        by_region: g.by_region.iter().map(|(&r, ids)| (r, ids.iter().map(|&id| id as i64).collect())).collect(),
        towns: g.towns.iter().map(town).collect(),
        town_at: g
            .town_at
            .iter()
            .enumerate()
            .filter(|(_, &t)| t >= 0)
            .map(|(i, &t)| (i as i64, i64::from(t)))
            .collect(),
    }
}

/// The Starfall's nights over the Bay, found once the gate's scan is whole.
// shortcut: the Bay's stars only; a province's (findTheatreStarSites over a theatre's warm scan) waits on the theatres.
pub struct StarNights {
    arena2: Option<PathBuf>,
    bytes: Option<Option<BayBytes>>,
    scanner: GateScanner,
    scan: Option<(GateScan, BayScan)>,
    nights: BTreeMap<i64, Vec<StarSite>>,
}

/// The scan's share of a frame, ms (world.js warms it in the page's idle moments).
pub const SCAN_SLICE_MS: f64 = 4.0;

impl StarNights {
    pub fn new(arena2: Option<PathBuf>) -> StarNights {
        StarNights { arena2, bytes: None, scanner: GateScanner::new(), scan: None, nights: BTreeMap::new() }
    }

    /// `warmGateScan`: a slice of the scan's rows, SCAN_SLICE_MS at most; whether the scan is whole.
    pub fn warm(&mut self) -> bool {
        if self.scan.is_some() {
            return true;
        }
        let arena2 = self.arena2.clone();
        let bytes = self.bytes.get_or_insert_with(|| {
            let a = arena2?;
            let maps = crate::places::maps_bytes(&a).map_err(|e| eprintln!("dfo-app: no stars ({e})")).ok()?;
            let woods = dfo_scene::build::read_arena2(&a, "WOODS.WLD").ok()?;
            Some(BayBytes { maps, woods })
        });
        let Some(b) = bytes else { return false };
        let [m, c, p] = &b.maps;
        let (Ok(maps), Ok(woods)) = (MapsFile::new(m, c, p), WoodsFile::new(&b.woods)) else { return false };
        let start = Instant::now();
        let mut more = || start.elapsed().as_secs_f64() * 1000.0 < SCAN_SLICE_MS;
        let done = self.scanner.step(&AppBay { maps: &maps, woods: &woods }, &mut more).cloned();
        self.scan = done.map(|g| {
            let s = star_scan(&g);
            (g, s)
        });
        self.scan.is_some()
    }

    /// `sitesOf(n)`: the Bay's stars of night `n` inside the festival, kept two nights.
    fn sites_of(&mut self, n: i64) -> &[StarSite] {
        let Some((gate, scan)) = &self.scan else { return &[] };
        let found = self.nights.entry(n).or_insert_with(|| {
            let gate_site_of = |day: f64| find_gate_site(day, gate, &REGION_NAMES).map(|s| (s.px, s.py));
            find_star_sites(n as f64, scan, &gate_site_of).into_iter().filter(|s| star_in_window(s.n, s.k)).collect()
        });
        found.as_slice()
    }

    /// The rite's site (riteHost.js `omen()`, world.js `gateOmen.nearCurrent()`): the Bay gate's of the day the
    /// clock is about at `t` (ms, the shared clock), while its omen stands, None before the scan is whole.
    /// `fell_at(day)` the relay's word of that day's kill (gateLink.js `fellAt`).
    // shortcut: only the Bay's lane.
    pub fn rite_site(&self, t: f64, fell_at: &dyn Fn(f64) -> Option<f64>) -> Option<super::rite::RiteSite> {
        let (gate, _) = self.scan.as_ref()?;
        let g = gate_at(t, 0.0);
        if matches!(gate_phase(Some(&g), t, fell_at(g.day)), "quiet" | "gone") {
            return None;
        }
        let s = find_gate_site(g.day, gate, &REGION_NAMES)?;
        Some(super::rite::RiteSite { day: g.day, px: s.px, py: s.py, near: s.near })
    }

    /// `nightSites(t)` read by `book` at `t` (ms, the shared clock), each placed (`placeOf`) in the scene whose
    /// origin is pixel `origin`'s corner, on `ground` where it is built (`known`), else at the origin's height.
    pub fn stars(
        &mut self,
        book: &SceneBook,
        t: f64,
        origin: (i32, i32),
        ground: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Vec<StarInSky> {
        let n = star_night_at(t) as i64;
        self.nights.retain(|&k, _| k >= n - 2);
        let mut sites: Vec<StarSite> = self.sites_of(n - 1).to_vec();
        sites.extend_from_slice(self.sites_of(n));
        sites
            .iter()
            .filter_map(|s| {
                let [x, z] = star_heart(s, origin);
                let y = ground(x, z);
                book.star(StarKey::from(s), [x, y.unwrap_or(0.0), z], y.is_some(), t)
            })
            .collect()
    }
}

// pkg-winrows-timers
impl StarNights {
    /// world.js timersSource `gateOmen.current().site`: the Bay gate's site of the day the clock is about at `t` (ms,
    /// the shared clock) while its omen stands (`{ day, px, py, near, place }`), None before the scan is whole.
    // shortcut: the Bay's lane alone (each province lane's `gates` rows wait on the theatres' scans).
    pub fn gate_site(&self, t: f64, fell_at: Option<f64>) -> Option<serde_json::Value> {
        let (gate, _) = self.scan.as_ref()?;
        let g = gate_at(t, 0.0);
        if matches!(gate_phase(Some(&g), t, fell_at), "quiet" | "gone") {
            return None;
        }
        let s = find_gate_site(g.day, gate, &REGION_NAMES)?;
        Some(serde_json::json!({ "day": g.day, "px": s.px, "py": s.py, "near": s.near, "place": s.place }))
    }

    /// starfallHost.js `timerRows()` at `t` (ms, the shared clock): each star of the night before, this night and
    /// the next standing undecided to its deadline, and the next fall, in the player's theatre `lane` alone
    /// (`myLane`). `decided(key)` the hub's or the ledger's word. Empty while the festival stands down.
    // shortcut: the Bay's stars only (lane 0); a province's theatre lists none until its scan is warm here.
    pub fn timer_rows(&mut self, t: f64, lane: f64, decided: &dyn Fn(&str) -> bool) -> Vec<serde_json::Value> {
        use dfo_events::starfall::client::{star_timer_rows, StarSiteRef};
        if !dfo_hosts::events::starfall::starfall_stands(t) || lane != 0.0 {
            return Vec::new();
        }
        let n = star_night_at(t) as i64;
        self.nights.retain(|&k, _| k >= n - 2);
        let mut sites: Vec<StarSite> = Vec::new();
        for m in [n - 1, n, n + 1] {
            sites.extend_from_slice(self.sites_of(m));
        }
        let refs: Vec<StarSiteRef> = sites
            .iter()
            .map(|s| StarSiteRef { n: s.n, k: s.k, px: s.px, py: s.py, coven: s.coven, near: s.near.clone() })
            .collect();
        star_timer_rows(&refs, t, decided).iter().filter_map(|r| serde_json::to_value(r).ok()).collect()
    }
}

/// `placeOf`'s (x, z): the site's pixel corner in the scene (`pixelTranslation`) and its spot in the pixel.
fn star_heart(s: &StarSite, origin: (i32, i32)) -> [f64; 2] {
    let size = dfo_terrain::TERRAIN_SIZE;
    let corner = [(s.px - f64::from(origin.0)) * size, (f64::from(origin.1) - s.py) * size];
    [corner[0] + s.spot[0], corner[1] + s.spot[1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_reads_the_pixel_its_climate_and_the_shared_clock() {
        // TAMRIEL-WIDE: a pixel past the Bay keeps its own key.
        let d = wind_day(231, (1210, -40), 1.8e12);
        assert_eq!(d.map_pixel, (1210, -40));
        assert_eq!(d.nature_archive, 504, "temperate woodland");
        assert_eq!(d.minutes, shared_classic_minutes(1.8e12));
        assert_eq!(wind_day(225, (0, 0), 0.0).nature_archive, 503, "a desert's flora");
        assert!(!d.gust_test);
    }

    #[test]
    fn the_gate_scan_reads_as_the_star_scan_and_a_star_stands_in_its_pixel() {
        use dfo_events::gate::site::GateTown;
        let town = GateTown { name: "Daggerfall".into(), px: 207.0, py: 213.0, region: 17.0, area: None };
        let mut town_at = vec![-1; 1000 * 500];
        town_at[213 * 1000 + 209] = 0;
        let g = GateScan { by_region: BTreeMap::from([(17, vec![213_209.0])]), towns: vec![town], town_at };
        let s = star_scan(&g);
        assert_eq!(s.by_region[&17], vec![213_209]);
        assert_eq!(s.town_at, std::collections::HashMap::from([(213_209, 0)]));
        assert_eq!(s.towns[0].name, "Daggerfall");
        let size = dfo_terrain::TERRAIN_SIZE;
        let coven = dfo_events::starfall::coven::star_coven_of(0.0, 0.0).expect("the Bay's coven");
        let site = |px: f64, py: f64| StarSite {
            n: 0.0,
            k: 0.0,
            lane: None,
            region: 17.0,
            region_name: "Daggerfall",
            coven,
            px,
            py,
            town: None,
            near: String::new(),
            spot: [10.0, 20.0],
            times: dfo_events::starfall::law::star_times(0.0, 0.0),
        };
        // the pixel north of the origin's runs +z; TAMRIEL-WIDE: a pixel past the Bay is placed the same way
        assert_eq!(star_heart(&site(208.0, 212.0), (207, 213)), [size + 10.0, size + 20.0]);
        assert_eq!(star_heart(&site(1210.0, -40.0), (1210, -40)), [10.0, 20.0]);
    }

    #[test]
    fn the_bay_scan_warms_in_slices_and_finds_the_nights_stars_and_the_gate() {
        let Some(a) = dfo_assets::arena2_path() else {
            eprintln!("skipped: no ARENA2 (set ARENA2_PATH)");
            return;
        };
        let mut s = StarNights::new(Some(a));
        let mut slices = 0;
        while !s.warm() {
            slices += 1;
            assert!(slices < 100_000, "the scan ends");
        }
        assert!(slices > 1, "the scan is made a slice a frame");
        let (gate, scan) = s.scan.as_ref().expect("a whole scan");
        assert!(!gate.by_region.is_empty() && !scan.towns.is_empty());
        // inside the festival some night has stars, and a gate's omen stands on some hour
        let t0 = dfo_events::starfall::law::FESTIVALS[0].0;
        let n0 = star_night_at(t0) as i64;
        assert!((n0..n0 + 200).any(|n| !s.sites_of(n).is_empty()), "some night has stars");
        let g = gate_at(t0, 0.0);
        let unheard = |_: f64| None;
        let rite = s.rite_site(g.omen_at + 1000.0, &unheard).expect("the omen stands its rite");
        assert_eq!(rite.day, g.day);
        assert!(s.rite_site(g.omen_at - 1000.0, &unheard).is_none(), "quiet before the omen");
        // a kill heard ends the circle once the gate's collapse is over, before its wrath would
        let fell = |d: f64| (d == g.day).then_some(g.open_at);
        let after = g.open_at + dfo_events::gate::law::GATE_COLLAPSE_MS + 1.0;
        assert!(after < g.wrath_at && s.rite_site(after, &unheard).is_some());
        assert!(s.rite_site(after, &fell).is_none(), "a felled gate's rite is gone");
    }
}
