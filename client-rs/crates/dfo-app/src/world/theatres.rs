//! pkg-worldhosts: the theatres past the Bay (src/scenes/gate/gateLanes.js createTheatreGateScans, eventTheatres.js):
//! each province lane's gate scan (dfo-events `TheatreGateScanner`) over the places past the Bay (the Arena places
//! stood live on the trace, world/tamriel_places.rs, and the places bake's countryside: worldPlaces' sources), on the land trace (crate::world::tamriel_trace: worldGrid.js
//! `theatreAt` is provinceKeyAt over bayToPicture). Made once, off the frame's thread; the dragon's site
//! (`groundIn`) and the season's lanes (`laneSites`) read them.
//!
//! shortcuts, named: every lane's scan is made whole at load (the JS warms one at a time in idle moments); a square's
//! ground is the theatres' scans cut to the square (the JS scans the square's own towns); `blocked` is
//! theatreGateSite.js's: the Ghostfence's line (dfo-rulesj GhostfenceFrame::on), Red Mountain's lava
//! (RedMountainFrame::lava_in) and a spawned dungeon's pixel (dfo-worldrules spawns_dungeon). The fence and the
//! mountain are the bake's, else both stood on the live trace. The countryside's places have no names.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Receiver;

use dfo_events::gate::site::{world_pixel_of_key, TheatreGateScan, TheatreGateScanner, TheatrePlace, TheatreWorld};
use dfo_scene::places::PlacesBake;
use dfo_trades::pass::world::TheatreScan;
use serde_json::json;

use super::tamriel_trace::TamrielTrace;

/// worldGrid.js theatreAt: the Bay's lane 0, a province's its THEATRE_KEYS index, -1 at sea or off the trace.
pub fn theatre_at(t: &TamrielTrace, px: i64, py: i64) -> i64 {
    if dfo_terrain::in_bay(px as i32, py as i32) {
        return 0;
    }
    let (x, y) = t.fit.bay_to_picture(px as f64 + 0.5, py as f64 + 0.5);
    let key = t.law.province_key_at(x, y);
    key.and_then(|k| dfo_society::town_tables::THEATRE_KEYS.iter().position(|q| *q == k)).map_or(-1, |i| i as i64)
}

/// worldGrid.js areaAt past the Bay: the theatre's slot in its district.
pub fn area_at(t: &TamrielTrace, px: i64, py: i64) -> i64 {
    dfo_travel::world::area_at(px, py, |_, _| -1, &|x, y| theatre_at(t, x, y))
}

struct World<'a> {
    trace: &'a TamrielTrace,
    fence: Option<&'a dfo_rulesj::ghostfence::GhostfenceFrame>,
    mountain: Option<&'a dfo_rulesj::red_mountain::RedMountainFrame>,
    theatre: i64,
    places: &'a HashSet<(i64, i64)>,
}

impl TheatreWorld for World<'_> {
    fn place_at(&self, x: i64, y: i64) -> bool {
        self.places.contains(&(x, y))
    }
    fn in_theatre(&self, x: i64, y: i64) -> bool {
        theatre_at(self.trace, x, y) == self.theatre
    }
    fn area_at(&self, x: i64, y: i64) -> Option<i64> {
        Some(area_at(self.trace, x, y))
    }
    fn wet(&self, x: i64, y: i64) -> bool {
        theatre_at(self.trace, x, y) < 0
    }
    fn blocked(&self, x: i64, y: i64) -> bool {
        use dfo_worldrules::spawned::{spawns_dungeon, ANY_SPAWN_CHANCE, WORLD_SALT};
        self.fence.is_some_and(|f| f.on(x, y))
            || self.mountain.is_some_and(|m| m.lava_in(x, y))
            || spawns_dungeon(WORLD_SALT, x as f64, y as f64, ANY_SPAWN_CHANCE)
    }
}

/// The places past the Bay as the scans read them: (name, pixel, location type).
fn places_of(bake: &PlacesBake, stood: &[dfo_scene::places::ArenaPlace]) -> Vec<(String, i64, i64, f64)> {
    let arena = stood.iter().map(|p| {
        let kind = dfo_ruleso::arena_places::arena_kind_type(&p.kind).unwrap_or(2.0);
        (p.name.clone(), i64::from(p.bx), i64::from(p.by), kind)
    });
    let country =
        bake.country.iter().map(|(&(x, y), c)| (String::new(), i64::from(x), i64::from(y), f64::from(c.kind)));
    arena.chain(country).collect()
}

/// The live trace as the zones' land: its provinces and fit, no relief.
struct TraceLand<'a>(&'a TamrielTrace);

impl dfo_rulesg::biomes::BiomeLand for TraceLand<'_> {
    fn version(&self) -> u64 {
        1
    }
    fn fit(&self) -> dfo_rulesg::biomes::Fit {
        let f = self.0.fit;
        dfo_rulesg::biomes::Fit { ox: f.ox, oy: f.oy, ppu: f.ppu }
    }
    fn province_key_at(&self, px: f64, py: f64) -> Option<&'static str> {
        self.0.law.province_key_at(px, py)
    }
}

/// The fence and Red Mountain the gates keep off: the bake's, else both stood on the live trace.
fn frames(
    trace: &TamrielTrace,
) -> (Option<dfo_rulesj::ghostfence::GhostfenceFrame>, Option<dfo_rulesj::red_mountain::RedMountainFrame>) {
    // the bake's fence and its Red Mountain; else both stood on the live trace's provinces
    match crate::hosts::exterior2::ghostfence::fence_of_bake() {
        Some(f) => {
            use dfo_rulesg::biomes::{AuthoredLand, Fit};
            let c = dfo_terrain::continent::Continent::load_default().ok();
            let land = c.map(|c| AuthoredLand { fit: Fit { ox: c.fit.0, oy: c.fit.1, ppu: c.fit.2 } });
            (Some(f), land.and_then(|l| dfo_rulesj::red_mountain::RedMountainFrame::stand(&l)))
        }
        None => {
            let rm = dfo_rulesj::red_mountain::RedMountainFrame::stand(&TraceLand(trace));
            (rm.as_ref().map(dfo_rulesj::ghostfence::GhostfenceFrame::new), rm)
        }
    }
}

/// Every province lane's gate scan over `places` on `trace` (eventTheatres.js's warm scans).
pub fn gate_scans(trace: &TamrielTrace, places: &[(String, i64, i64, f64)]) -> Vec<TheatreGateScan> {
    let (fence, mountain) = frames(trace);
    let at: HashSet<(i64, i64)> = places.iter().map(|p| (p.1, p.2)).collect();
    dfo_ruleso::event_theatres::province_event_lanes()
        .filter_map(|t| {
            let towns: Vec<TheatrePlace> = places
                .iter()
                .filter(|p| theatre_at(trace, p.1, p.2) == t)
                .map(|p| TheatrePlace {
                    name: p.0.clone(),
                    px: p.1,
                    py: p.2,
                    area: area_at(trace, p.1, p.2),
                    kind: p.3,
                })
                .collect();
            let w = World { trace, fence: fence.as_ref(), mountain: mountain.as_ref(), theatre: t, places: &at };
            TheatreGateScanner::new(t).step(&towns, &w, None).cloned()
        })
        .collect()
}

/// A gate scan as the passes read it.
fn pass_scan(g: &TheatreGateScan) -> TheatreScan {
    TheatreScan {
        theatre: g.theatre,
        by_area: g.by_area.iter().map(|(a, ks)| (*a, ks.iter().map(|&k| k as i64).collect())).collect(),
        towns: g
            .towns
            .iter()
            .map(|t| json!({ "name": t.name, "px": t.px, "py": t.py, "region": t.region, "area": t.area }))
            .collect(),
        town_of: g.town_of.iter().map(|(&k, &t)| (k, t)).collect(),
    }
}

/// Every province lane's scan over `places` on `trace`.
#[allow(dead_code)]
pub fn scan_all(trace: &TamrielTrace, places: &[(String, i64, i64, f64)]) -> Vec<TheatreScan> {
    gate_scans(trace, places).iter().map(pass_scan).collect()
}

/// The theatres' scans, loaded once off the frame's thread.
#[derive(Default)]
pub struct Theatres {
    rx: Option<Receiver<Result<Vec<TheatreGateScan>, String>>>,
    asked: bool,
    pub scans: Vec<TheatreScan>,
    /// The gate scans the passes' scans were cut from (the Starfall's province stars read them, world/theatre_stars.rs).
    pub gates: Vec<TheatreGateScan>,
}

impl Theatres {
    /// Ask the load once (the trace and the places bake under `arena2`).
    pub fn ask(&mut self, arena2: Option<&std::path::Path>) {
        let Some(a) = arena2.filter(|_| !std::mem::replace(&mut self.asked, true)) else { return };
        let (tx, rx) = std::sync::mpsc::channel();
        let a = a.to_path_buf();
        std::thread::spawn(move || {
            let got = TamrielTrace::load(&a).and_then(|t| {
                let mut bake = PlacesBake::load_default()?;
                bake.capitals = super::tamriel_places::capital_pins(&t, &bake);
                let stood = super::tamriel_places::arena_places(&t, &bake);
                Ok(gate_scans(&t, &places_of(&bake, &stood)))
            });
            let _ = tx.send(got);
        });
        self.rx = Some(rx);
    }

    /// A landed load becomes the scans (said once when it would not load).
    pub fn take(&mut self) {
        let Some(got) = self.rx.as_ref().and_then(|rx| rx.try_recv().ok()) else { return };
        self.rx = None;
        match got {
            Ok(g) => {
                self.scans = g.iter().map(pass_scan).collect();
                self.gates = g;
            }
            Err(e) => eprintln!("dfo-app: the theatres past the Bay were not scanned ({e})"),
        }
    }

    /// `groundIn(x0, y0, side)`: the scans' pixels in the square, None before they are made.
    pub fn ground_in(&self, x0: f64, y0: f64, side: f64) -> Option<TheatreScan> {
        if self.scans.is_empty() {
            return None;
        }
        let inside = |k: i64| {
            let (x, y) = world_pixel_of_key(k);
            let (x, y) = (x as f64, y as f64);
            x >= x0 && y >= y0 && x < x0 + side && y < y0 + side
        };
        let mut out = TheatreScan { theatre: -1, ..Default::default() };
        for s in &self.scans {
            let base = out.towns.len();
            out.towns.extend(s.towns.iter().cloned());
            for (a, ks) in &s.by_area {
                let keep: Vec<i64> = ks.iter().copied().filter(|k| inside(*k)).collect();
                if !keep.is_empty() {
                    out.by_area.push((*a, keep));
                }
            }
            let of: HashMap<i64, usize> =
                s.town_of.iter().filter(|(k, _)| inside(**k)).map(|(k, t)| (*k, base + t)).collect();
            out.town_of.extend(of);
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_past_the_bay_holds_only_its_own_pixels() {
        let k = dfo_events::gate::site::world_pixel_key(1210, -40);
        let far = dfo_events::gate::site::world_pixel_key(1500, -40);
        let scan = TheatreScan {
            theatre: 3,
            by_area: vec![(70, vec![k, far])],
            towns: vec![json!({ "name": "Ash" })],
            town_of: [(k, 0)].into_iter().collect(),
        };
        let t = Theatres { scans: vec![scan], ..Default::default() };
        let g = t.ground_in(1200.0, -50.0, 32.0).expect("made");
        assert_eq!(g.by_area, vec![(70, vec![k])]);
        assert_eq!(g.town_of.get(&k), Some(&0));
        assert!(Theatres::default().ground_in(0.0, 0.0, 8.0).is_none());
    }

    /// On the live trace the fence and the mountain stand, and a pixel on the fence's line is blocked.
    #[test]
    fn the_live_frames_block_the_fence_line() {
        let Some(a) = dfo_assets::arena2_path() else { return eprintln!("skipped: no ARENA2") };
        let Ok(trace) = TamrielTrace::load(&a) else { return eprintln!("skipped: no trace") };
        let rm = dfo_rulesj::red_mountain::RedMountainFrame::stand(&TraceLand(&trace)).expect("Red Mountain stands");
        let fence = dfo_rulesj::ghostfence::GhostfenceFrame::new(&rm);
        let places = HashSet::new();
        let w = World { trace: &trace, fence: Some(&fence), mountain: Some(&rm), theatre: 0, places: &places };
        let &(x, y) = fence.band.iter().next().expect("a line");
        assert!(!dfo_terrain::in_bay(x as i32, y as i32), "the fence stands past the Bay");
        assert!(w.blocked(x, y));
        let (fx, fy) = frames(&trace);
        assert!(fx.is_some() && fy.is_some());
    }
}
