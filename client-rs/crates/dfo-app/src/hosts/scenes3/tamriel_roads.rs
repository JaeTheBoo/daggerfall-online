//! The roads past the Bay in the world host (src/scenes/tamrielRoadsHost.js `createTamrielRoadsHost`): a build of the
//! regions with land started when what stands past the Bay moved, the regions nearest the player asked first as they
//! walk, each region told as it lands, and whether a box of pixels is this build's whole. The bookkeeping is dfo-hosts
//! `land::sweeps` (RoadBuild, the region lattice).
//!
//! The order the regions are asked in is dfo-rulesl `roads_client::near_order` (the client's `near`).
//! The road worker (world/tamrielRoadsClient.js `pump`) is [`TamrielRoadsHost::pump`]: the queue's nearest region asked
//! of a [`RoadsWorker`] thread whenever none is building, its layer merged into [`TamrielRoadsHost::layer`] as it lands.
//! The build starts once its inputs are read ([`TamrielRoadsHost::boot`], [`super::roads_feed::prepare`] on a thread
//! of its own); each region is laid by dfo-rulesr (world/tamrielRoads.js tamrielRegionSteps and the router of
//! world/road/roadNetwork.js) on the worker. The layer is handed out read-only ([`TamrielRoadsHost::past`]).

use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

use dfo_hosts::land::sweeps::{region_at, region_grid, Grid, RoadBuild};
use dfo_rulesc::systems::travel::land_pieces::{self as pieces, ExactPieces, LandRuns};
use dfo_rulesl::roads_client::near_order;
use dfo_terrain::arena_roads::{merge_arena_roads, ArenaLayer};

use super::roads_feed::{joins_layer, lay_region, prepare, Prepared};
use super::workers::LandWorker;

/// The road worker: (build, region) keys, a region's grid in, its layer and its core's land out (or why it could not
/// be built).
pub type RoadsWorker = LandWorker<(u32, [i32; 2]), Grid, Result<(ArenaLayer, Option<LandRuns>), String>>;

#[derive(Default)]
pub struct TamrielRoadsHost {
    pub build: RoadBuild,
    lattice: Option<[i32; 2]>,
    at: Option<[i32; 2]>,
    /// The region the worker is asked to lay first (`roadsClient.near`): the queue's nearest the player.
    pub near: Option<[i32; 2]>,
    /// The regions still to land, nearest the player first.
    pub queue: Vec<Grid>,
    /// Regions still to land (the worker's count).
    pub pending: usize,
    /// The road worker (None until the build's inputs are read).
    pub worker: Option<RoadsWorker>,
    /// The roads past the Bay landed so far, every region's layer merged (the crossings' joins first).
    pub layer: Arc<ArenaLayer>,
    /// Moves each time the layer does, so a reader knows to take it again; `handed` the epoch last handed out.
    pub epoch: u32,
    handed: u32,
    /// The land's pieces of this build, a region at a time (landPieces.js EXACT-PIECES: resetExactPieces, then
    /// addExactPieces as each lands); None before a build.
    pub pieces: Option<ExactPieces>,
    /// The inputs being read, off the main thread; `booted` once asked.
    prep: Option<Receiver<Result<Prepared, String>>>,
    booted: bool,
}

impl TamrielRoadsHost {
    /// A build over the regions with land (`start`): `origin` the lattice's north-west pixel, `regions` its (i, j)s.
    pub fn start(&mut self, origin: [i32; 2], regions: &[[i32; 2]]) -> u32 {
        self.lattice = Some(origin);
        self.at = None;
        self.pending = regions.len();
        let grids: Vec<Grid> = regions.iter().map(|r| region_grid(origin, r[0], r[1])).collect();
        self.queue = grids.clone();
        self.build.start(grids)
    }

    /// The build's inputs asked once, on a thread of its own, when the game's data is at hand (the JS host's `start`
    /// waits for the places that stand the same way). `player` orders the regions, nearest first.
    pub fn boot(&mut self, arena2: Option<&Path>, player: Option<(i32, i32)>) {
        let Some(arena2) = arena2.filter(|_| !self.booted) else { return };
        self.booted = true;
        let (tx, rx) = channel();
        let arena2 = arena2.to_path_buf();
        let run = move || drop(tx.send(prepare(&arena2, player)));
        match std::thread::Builder::new().name("dfo-roads-start".into()).spawn(run) {
            Ok(_) => self.prep = Some(rx),
            Err(e) => eprintln!("dfo-app: the roads past the Bay are not laid ({e})"),
        }
    }

    /// The inputs landed: the layer reset to the crossings' joins, the build started over the regions and the worker
    /// stood to lay them.
    fn ready(&mut self) {
        let Some(rx) = self.prep.as_ref() else { return };
        let Ok(got) = rx.try_recv() else { return };
        self.prep = None;
        let p = match got {
            Ok(p) => p,
            Err(e) => return eprintln!("dfo-app: the roads past the Bay are not laid ({e})"),
        };
        self.layer = Arc::new(joins_layer(&p.world));
        self.epoch = self.epoch.wrapping_add(1);
        self.start(p.origin, &p.regions);
        let l = p.world.lattice;
        let lattice =
            pieces::Lattice { x0: f64::from(l.x0), y0: f64::from(l.y0), cols: l.cols.into(), rows: l.rows.into() };
        let regions: Vec<pieces::Region> = p
            .regions
            .iter()
            .map(|&[i, j]| {
                let r = dfo_rulesr::tamriel_roads::region_of(&l, i, j);
                pieces::Region { i: i.into(), j: j.into(), core: r.core.map(f64::from) }
            })
            .collect();
        self.pieces = Some(ExactPieces::reset(lattice, &regions));
        let world = Arc::new(p.world);
        self.worker = LandWorker::spawn("dfo-roads", move |g: Grid| lay_region(&world, g));
    }

    /// The layer landed so far, read-only: the map's paths past the Bay and the hosts that keep off the roads
    /// (the season's fissures, the dragons' landings) read it as the JS reads keptArenaRoadsHost.
    pub fn past(&self) -> Arc<ArenaLayer> {
        self.layer.clone()
    }

    /// `past` handed to `into` when the layer moved since it was last handed.
    pub fn hand_past(&mut self, into: &mut Option<Arc<ArenaLayer>>) {
        if self.handed != self.epoch {
            self.handed = self.epoch;
            *into = Some(self.past());
        }
    }

    /// `frame(player)`: the build re-ordered as the player goes (their map pixel).
    pub fn frame(&mut self, player: Option<(i32, i32)>) {
        self.ready();
        let (Some(o), Some((x, y))) = (self.lattice, player) else { return };
        let r = region_at(o, x, y);
        if self.at != Some(r) {
            self.at = Some(r);
            let core = |g: &Grid| [g.x0, g.y0, g.x1, g.y1].map(f64::from);
            near_order(&mut self.queue, core, f64::from(x), f64::from(y));
            self.near = self.queue.first().map(|g| g.region);
        }
    }

    /// A region of build `build` landed: the grid its layer and places may move (`onRegion`), None for an old build's.
    pub fn landed(&mut self, build: u32, region: [i32; 2]) -> Option<Grid> {
        let g = self.build.landed(build, region)?;
        self.queue.retain(|q| q.region != region);
        self.pending = self.pending.saturating_sub(1);
        self.build.asked |= self.pending == 0;
        Some(g)
    }

    /// The worker's pump each frame: its answers landed in the order asked (an old build's dropped), then the queue's
    /// nearest region asked when nothing is building. Answers the grids that landed.
    pub fn pump(&mut self) -> Vec<Grid> {
        let Some(w) = self.worker.as_mut() else { return Vec::new() };
        let b = self.build.build;
        w.let_go(|k| k.0 == b);
        let answers = w.take();
        let mut out = Vec::new();
        for ((build, region), layer) in answers {
            match layer {
                Ok((l, land)) => {
                    if let Some(g) = self.landed(build, region) {
                        if let Some(p) = self.pieces.as_mut() {
                            p.add(i64::from(region[0]), i64::from(region[1]), land);
                        }
                        merge_arena_roads(Arc::make_mut(&mut self.layer), &l);
                        self.epoch = self.epoch.wrapping_add(1);
                        out.push(g);
                    }
                }
                Err(e) => {
                    eprintln!("dfo-app: road region ({}, {}) could not be built: {e}", region[0], region[1]);
                    self.queue.retain(|q| q.region != region);
                }
            }
        }
        if let (Some(w), Some(g)) = (self.worker.as_mut(), self.queue.first()) {
            if w.pending() == 0 {
                w.post((b, g.region), *g);
            }
        }
        out
    }

    /// `landedIn(x0, y0, x1, y1)`.
    pub fn landed_in(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        self.build.landed_in(x0, y0, x1, y1, self.pending)
    }
}

/// The read the season's and the dragons' hosts take of the roads (keptArenaRoadsHost: `build()` and `landedIn`).
impl dfo_ruleso::lane_sites::PastRoads for TamrielRoadsHost {
    fn build(&self) -> f64 {
        f64::from(self.build.build)
    }
    fn landed_in(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> bool {
        let c = |v: i64| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        TamrielRoadsHost::landed_in(self, c(x0), c(y0), c(x1), c(y1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_past_the_bay_is_whole_once_its_regions_land() {
        let mut h = TamrielRoadsHost::default();
        assert!(h.landed_in(10, 10, 20, 20), "the Bay's own always is");
        assert!(!h.landed_in(1000, 10, 1050, 20), "no build yet");
        let b = h.start([-2000, -1000], &[[3, 3], [4, 3]]);
        h.frame(Some((1020, 15)));
        assert_eq!(h.near, Some([3, 3]));
        assert!(!h.landed_in(1000, 10, 1050, 20));
        assert_eq!(h.queue.iter().map(|g| g.region).collect::<Vec<_>>(), vec![[3, 3], [4, 3]]);
        h.frame(Some((1300, 15)));
        assert_eq!(h.near, Some([4, 3]), "the region nearer the player asked first");
        assert!(h.landed(b, [3, 3]).is_some());
        assert_eq!(h.queue.len(), 1);
        assert!(h.landed_in(1000, 10, 1050, 20), "its one region landed");
        assert!(h.landed(b + 1, [4, 3]).is_none(), "another build's");
    }

    #[test]
    fn the_worker_lays_the_nearest_region_first_and_its_roads_land() {
        let mut h = TamrielRoadsHost {
            worker: LandWorker::spawn("test", |g: Grid| {
                let mut l = ArenaLayer::default();
                l.roads.set(dfo_terrain::arena_roads::beyond_key(g.x0 + 150, g.y0 + 150), 1);
                Ok((l, None))
            }),
            ..Default::default()
        };
        assert!(h.pump().is_empty(), "no build, nothing asked");
        h.start([-2000, -1000], &[[3, 3], [4, 3]]);
        h.frame(Some((1300, 15)));
        let mut landed = Vec::new();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while landed.len() < 2 && std::time::Instant::now() < until {
            landed.extend(h.pump().into_iter().map(|g| g.region));
            std::thread::yield_now();
        }
        assert_eq!(landed, vec![[4, 3], [3, 3]], "the player's region first");
        assert!(h.layer.touches(450, -50), "region (3, 3)'s road landed");
        assert_eq!(h.pending, 0);
    }
}
