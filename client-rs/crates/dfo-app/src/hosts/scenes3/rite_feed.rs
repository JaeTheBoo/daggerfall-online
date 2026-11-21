//! The Bay lane's breach for the rite (src/scenes/world.js `gateScanOf` and the `createGateLanes` it hands
//! src/scenes/gate/gateLanes.js): the Bay's gate pixels scanned a slice a frame once the relay's clock is read, the
//! lane's omen (dfo-events `GateOmen`) stepped on the relay's clock, and its site handed to the rite host while the
//! circle stands (riteHost.js `frame`'s `riteStands`). The omen's lines are said on the HUD.
//!
//! The lanes past the Bay ([`LaneGate`]) step their own omens over their theatres' whole scans (world/theatres.rs),
//! and the rite stands at the gate nearest the player (`nearCurrent`, [`near_current`]).
//! Seams: the local hour of a line (`localTime`, "?" in its stead) is not read.

use std::time::{Duration, Instant};

use dfo_assets::maps::{MapsFile, REGION_NAMES};
use dfo_assets::woods::WoodsFile;
use dfo_events::gate::clock::gate_lane_open;
use dfo_events::gate::law::{gate_lane_of, GATE_LANES};
use dfo_events::gate::omen::{GateOmen, OmenCurrent, OmenHost, OMEN_SETTLE_MS};
use dfo_events::gate::rite::rite_stands;
use dfo_events::gate::site::{
    find_gate_site, find_theatre_gate_site, theatre_gate_areas, BayMaps, GateScan, GateScanner, GateSite, MapRow,
    TheatreGateScan,
};
use dfo_scene::build::read_arena2;
use dfo_scenerules::scenes::gate::gate_lanes::BAY_THEATRE;
use dfo_worldrules::spawned::{spawns_dungeon, ANY_SPAWN_CHANCE, WORLD_SALT};

use super::rite::RiteSite;

/// A slice of the scan a frame may take (the page's idle slice).
const SCAN_SLICE: Duration = Duration::from_millis(2);

/// The Bay's map as the scan reads it: MAPS.BSA, its climates and politics, and WOODS.WLD's heights.
struct Bay {
    maps: MapsFile<'static>,
    regions: Vec<Option<(Vec<MapRow>, Vec<String>)>>,
    heights: Vec<u8>,
}

impl Bay {
    fn load(arena2: &std::path::Path) -> Result<Bay, String> {
        // the map's bytes are read once and kept for the program's life (MapsFile borrows them)
        let bytes: &'static [u8] = Box::leak(read_arena2(arena2, "MAPS.BSA")?.into_boxed_slice());
        let (climate, politic) = (read_arena2(arena2, "CLIMATE.PAK")?, read_arena2(arena2, "POLITIC.PAK")?);
        let maps = MapsFile::new(bytes, &climate, &politic).map_err(|e| e.0)?;
        let woods = read_arena2(arena2, "WOODS.WLD")?;
        let heights = WoodsFile::new(&woods).map_err(|e| e.0)?.height_map;
        let regions = (0..maps.region_count())
            .map(|r| {
                let reg = maps.region(r).ok()?;
                let rows = reg
                    .map_table
                    .iter()
                    .map(|m| MapRow { map_id: f64::from(m.map_id), location_type: f64::from(m.location_type) })
                    .collect();
                Some((rows, reg.map_names))
            })
            .collect();
        Ok(Bay { maps, regions, heights })
    }
}

// BAY-OWN: the Bay lane's scan is MAPS.BSA's own 1000 x 500 grid (gateSite.js); the lanes past it are the theatres'.
impl BayMaps for Bay {
    fn region_count(&self) -> usize {
        self.regions.len()
    }
    fn region(&self, r: usize) -> Option<(Vec<MapRow>, Vec<String>)> {
        self.regions.get(r).cloned().flatten()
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
        // BAY-OWN: WOODS.WLD's heights are the Bay's own grid
        Some(self.heights.get(y * 1000 + x).map_or(0.0, |&b| f64::from(b)))
    }
    fn spawns_dungeon(&self, x: usize, y: usize) -> bool {
        spawns_dungeon(WORLD_SALT, x as f64, y as f64, ANY_SPAWN_CHANCE)
    }
}

/// The omen's host for one frame: the relay's clock, the scan (finished when a site is asked before it is whole, as
/// `gateScanOf()` does), the rite's broken word, and the lines said.
struct Host<'a> {
    now: f64,
    bay: &'a Bay,
    scanner: &'a mut GateScanner,
    scan: &'a mut Option<GateScan>,
    broken: &'a dyn Fn(f64, f64, f64) -> bool,
    says: &'a mut Vec<String>,
}

impl OmenHost for Host<'_> {
    fn now(&self) -> f64 {
        self.now
    }
    fn site(&mut self, day: f64) -> Option<GateSite> {
        if self.scan.is_none() {
            *self.scan = self.scanner.step(self.bay, &mut || true).cloned();
        }
        find_gate_site(day, self.scan.as_ref()?, &REGION_NAMES)
    }
    fn say(&mut self, text: &str, _day: f64) {
        self.says.push(text.to_owned());
    }
    fn rite_broken(&self, day: f64, site: &GateSite) -> bool {
        (self.broken)(day, site.px, site.py)
    }
}

/// The Bay lane's gate: its scan and its omen.
pub struct BayGate {
    bay: Bay,
    scanner: GateScanner,
    scan: Option<GateScan>,
    omen: GateOmen,
}

impl BayGate {
    pub fn load(arena2: &std::path::Path) -> Result<BayGate, String> {
        Ok(BayGate {
            bay: Bay::load(arena2)?,
            scanner: GateScanner::new(),
            scan: None,
            omen: GateOmen::new(OMEN_SETTLE_MS, BAY_THEATRE as f64),
        })
    }

    // pkg-worldhosts: the Bay's scan, once whole (src/scenes/dragonHost.js reads the same `_gateScan` for its sites)
    pub fn scan(&self) -> Option<&GateScan> {
        self.scan.as_ref()
    }

    /// The Bay lane's omen as its last frame saw it (gateOmen.js `current()`): its times, phase and day site.
    pub fn current(&self) -> Option<&dfo_events::gate::omen::OmenCurrent> {
        self.omen.current()
    }

    /// The Sigil Broker's cage site (gateOmen.js cageSite), from the omen to the Wrath's midnight. // pkg-panels-trade
    pub fn cage_site(&mut self, now: f64) -> Option<(f64, f64, f64)> {
        let (mut says, no) = (Vec::new(), |_: f64, _: f64, _: f64| false);
        let mut host = Host {
            now,
            bay: &self.bay,
            scanner: &mut self.scanner,
            scan: &mut self.scan,
            broken: &no,
            says: &mut says,
        };
        self.omen.cage_site(&mut host) // pkg-panels-trade
    }

    /// The notice board's gate card (world.js noticeGateCard): the map mark's state, near the site. // pkg-panels-open
    pub fn notice_card(&mut self, now: f64) -> Option<(String, String)> {
        let (mut says, no) = (Vec::new(), |_: f64, _: f64, _: f64| false);
        let near = self.omen.current()?.site.as_ref()?.near.clone();
        let host = Host {
            now,
            bay: &self.bay,
            scanner: &mut self.scanner,
            scan: &mut self.scan,
            broken: &no,
            says: &mut says,
        };
        let mark = self.omen.map_mark(&host)?;
        gate_notice_card(&mark.label, &near) // pkg-panels-open
    }

    /// One frame at the relay's clock `now` (ms): a slice of the scan, the omen's frame (its lines into `says`), and
    /// the rite's site while its circle stands. `broken(day, px, py)` the hub's word of a broken rite, `fell_at(day)`
    /// the relay's word of that day's kill (gateLink.js `fellAt`): a felled gate's rite ends with its collapse.
    pub fn frame(
        &mut self,
        now: f64,
        broken: &dyn Fn(f64, f64, f64) -> bool,
        fell_at: &dyn Fn(f64) -> Option<f64>,
        says: &mut Vec<String>,
    ) -> Option<RiteSite> {
        if self.scan.is_none() {
            let until = Instant::now() + SCAN_SLICE;
            self.scan = self.scanner.step(&self.bay, &mut || Instant::now() < until).cloned();
        }
        let mut host = Host { now, bay: &self.bay, scanner: &mut self.scanner, scan: &mut self.scan, broken, says };
        rite_site_of(self.omen.frame(&mut host)?, now, fell_at)
    }
}

/// The rite's site at a gate's state while its circle stands (riteHost.js `frame`'s `riteStands`).
pub fn rite_site_of(c: &OmenCurrent, now: f64, fell_at: &dyn Fn(f64) -> Option<f64>) -> Option<RiteSite> {
    let s = c.site.as_ref()?;
    let day = s.day;
    (day.fract() == 0.0 && rite_stands(day, now, fell_at(day))).then(|| RiteSite {
        day,
        px: s.px,
        py: s.py,
        near: s.near.clone(),
    })
}

/// A province lane's omen host for one frame: its theatre's whole scan answers its own gates' sites
/// (gateLanes.js `siteOf`: findTheatreGateSite over the lane's scan).
struct LaneHost<'a> {
    now: f64,
    scan: &'a TheatreGateScan,
    broken: &'a dyn Fn(f64, f64, f64) -> bool,
    says: &'a mut Vec<String>,
}

impl OmenHost for LaneHost<'_> {
    fn now(&self) -> f64 {
        self.now
    }
    fn site(&mut self, day: f64) -> Option<GateSite> {
        if gate_lane_of(day) as i64 != self.scan.theatre {
            return None;
        }
        find_theatre_gate_site(day, self.scan, &dfo_trades::pass::world::area_name)
    }
    fn say(&mut self, text: &str, _day: f64) {
        self.says.push(text.to_owned());
    }
    fn rite_broken(&self, day: f64, site: &GateSite) -> bool {
        (self.broken)(day, site.px, site.py)
    }
}

/// A province lane's gate (gateLanes.js createGateLanes' `omenOf` past the Bay): its theatre's whole scan and its omen.
pub struct LaneGate {
    scan: TheatreGateScan,
    omen: GateOmen,
}

impl LaneGate {
    /// The lanes past the Bay that stand a gate (gateLanes.js `wanted` and `theatres()`): a theatre on an open lane
    /// whose scan offers gate ground.
    pub fn stand(scans: &[TheatreGateScan]) -> Vec<LaneGate> {
        (scans.iter())
            .filter(|s| s.theatre != BAY_THEATRE && (s.theatre as f64) < GATE_LANES)
            .filter(|s| gate_lane_open(s.theatre as f64) && !theatre_gate_areas(s).is_empty())
            .map(|s| LaneGate { scan: s.clone(), omen: GateOmen::new(OMEN_SETTLE_MS, s.theatre as f64) })
            .collect()
    }

    /// The lane's theatre.
    pub fn theatre(&self) -> i64 {
        self.scan.theatre
    }

    /// The lane's gate as its last frame saw it (gateOmen.js `current()`).
    pub fn current(&self) -> Option<&OmenCurrent> {
        self.omen.current()
    }

    /// One frame of the lane's omen at the relay's clock `now` (its lines into `says`).
    pub fn frame(&mut self, now: f64, broken: &dyn Fn(f64, f64, f64) -> bool, says: &mut Vec<String>) {
        let mut host = LaneHost { now, scan: &self.scan, broken, says };
        self.omen.frame(&mut host);
    }
}

/// gateLanes.js `nearCurrent`: of the Bay's gate and the lanes', the one with a site nearest pixel `here` (the Bay's
/// first, and the Bay's where no pixel is known).
pub fn near_current<'a>(
    bay: Option<&'a OmenCurrent>,
    lanes: impl IntoIterator<Item = &'a OmenCurrent>,
    here: Option<(i32, i32)>,
) -> Option<&'a OmenCurrent> {
    let mut best: Option<(&OmenCurrent, f64)> = None;
    let all = bay.map(|c| (true, c)).into_iter().chain(lanes.into_iter().map(|c| (false, c)));
    for (is_bay, c) in all {
        let Some(s) = c.site.as_ref() else { continue };
        let d = match here {
            Some((x, y)) if s.px.is_finite() => (s.px - f64::from(x)).hypot(s.py - f64::from(y)),
            _ if is_bay => 0.0,
            _ => f64::INFINITY,
        };
        if best.is_none_or(|(_, bd)| d < bd) {
            best = Some((c, d));
        }
    }
    best.map(|(c, _)| c).or(bay)
}

/// world.js noticeGateCard's words: where, then the countdown's state ("Near Copperham. Opens in 4:07."). // pkg-panels-open
pub fn gate_notice_card(label: &str, near: &str) -> Option<(String, String)> {
    if near.is_empty() {
        return None;
    }
    let state = label.strip_prefix("Dagon's Breach").unwrap_or(label);
    let state = state.strip_prefix(" - ").unwrap_or(state);
    let mut c = state.chars();
    let body = match c.next() {
        Some(f) => format!("Near {near}. {}{}.", f.to_uppercase(), c.as_str()),
        None => format!("Near {near}."),
    };
    Some(("Dagon's Breach".into(), body))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(px: f64, py: f64) -> OmenCurrent {
        let site = GateSite {
            day: 3.0,
            region: 0.0,
            area: None,
            theatre: None,
            region_name: String::new(),
            px,
            py,
            town: None,
            spot: [0.0; 2],
            ring: dfo_events::gate::law::OmenRing { cx: px, cy: py, r: 1.0, gx: px, gy: py },
            near: String::new(),
            place: String::new(),
        };
        OmenCurrent { t: dfo_events::gate::law::gate_times(3.0), phase: "omen", site: Some(site) }
    }

    #[test]
    fn the_rite_takes_the_nearest_gate_and_the_bay_s_where_no_pixel_is_known() {
        let (bay, lane) = (at(400.0, 200.0), at(2400.0, 1500.0));
        // a pixel past the Bay, by the lane's gate
        let near = near_current(Some(&bay), [&lane], Some((2390, 1490)));
        assert_eq!(near.and_then(|c| c.site.as_ref()).map(|s| s.px), Some(2400.0));
        let near = near_current(Some(&bay), [&lane], Some((410, 200)));
        assert_eq!(near.and_then(|c| c.site.as_ref()).map(|s| s.px), Some(400.0));
        let near = near_current(Some(&bay), [&lane], None);
        assert_eq!(near.and_then(|c| c.site.as_ref()).map(|s| s.px), Some(400.0));
        // without the Bay's gate, a lane's stands even where no pixel is known (gateLanes.js `!best`)
        let near = near_current(None, [&lane], None);
        assert_eq!(near.and_then(|c| c.site.as_ref()).map(|s| s.px), Some(2400.0));
    }

    #[test]
    fn the_gate_card_says_where_and_its_state() {
        let c = gate_notice_card("Dagon's Breach - opens in 4:07", "Copperham");
        assert_eq!(c, Some(("Dagon's Breach".into(), "Near Copperham. Opens in 4:07.".into())));
        assert_eq!(gate_notice_card("Dagon's Breach", "X").unwrap().1, "Near X.");
    }

    #[test]
    fn the_bay_scan_finds_a_site_and_the_rite_stands_from_its_omen() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let mut g = BayGate::load(&a).expect("the Bay's map");
        let (start, hour) = (1.9e12, 3.6e6);
        let mut says = Vec::new();
        let no = |_: f64, _: f64, _: f64| false;
        let unheard = |_: f64| None;
        assert_eq!(g.frame(start, &no, &unheard, &mut says), None, "the omen settles first");
        let (at, site) = (1..24 * 40)
            .find_map(|h| {
                let at = start + f64::from(h) * hour;
                g.frame(at, &no, &unheard, &mut says).map(|s| (at, s))
            })
            .expect("a breach within forty days");
        assert!(rite_stands(site.day, at, None));
        assert!(site.px > 0.0 && site.px < 1000.0 && site.py > 0.0 && site.py < 500.0, "on the Bay's grid");
        assert!(!site.near.is_empty() && !says.is_empty(), "the omen names its place");
        assert!(g.scan.is_some(), "a site asked finishes the scan");
    }
}
