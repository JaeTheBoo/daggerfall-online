//! The roads past the Bay in the world host (src/scenes/tamrielRoadsHost.js `createTamrielRoadsHost`): a build of the
//! regions with land started when what stands past the Bay moved, the regions nearest the player asked first as they
//! walk, each region told as it lands, and whether a box of pixels is this build's whole. The bookkeeping is dfo-hosts
//! `land::sweeps` (RoadBuild, the region lattice).
//!
//! The order the regions are asked in is dfo-rulesl `roads_client::near_order` (the client's `near`).
//! The road worker (world/tamrielRoadsClient.js `pump`) is [`TamrielRoadsHost::pump`]: the queue's nearest region asked
//! of a [`RoadsWorker`] thread whenever none is building, its layer merged into [`TamrielRoadsHost::layer`] as it lands.
//! Seam: the region's build itself (world/tamrielRoads.js tamrielRegionSteps, the router of world/road/roadNetwork.js)
//! is not ported, so the app stands no worker and starts no build.

use dfo_hosts::land::sweeps::{region_at, region_grid, Grid, RoadBuild};
use dfo_rulesl::roads_client::near_order;
use dfo_terrain::arena_roads::{merge_arena_roads, ArenaLayer};

use super::workers::LandWorker;

/// The road worker: (build, region) keys, a region's grid in, its layer out (or why it could not be built).
pub type RoadsWorker = LandWorker<(u32, [i32; 2]), Grid, Result<ArenaLayer, String>>;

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
    /// The road worker (None: the region build is not ported).
    pub worker: Option<RoadsWorker>,
    /// The roads past the Bay landed so far, every region's layer merged.
    pub layer: ArenaLayer,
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

    /// `frame(player)`: the build re-ordered as the player goes (their map pixel).
    pub fn frame(&mut self, player: Option<(i32, i32)>) {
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
                Ok(l) => {
                    if let Some(g) = self.landed(build, region) {
                        merge_arena_roads(&mut self.layer, &l);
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
                Ok(l)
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
