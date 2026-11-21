//! The Imperial City on the far ring's horizon and its slices asked ahead (src/scenes/capitalSkyline.js
//! `createCapitalSkyline`, src/scenes/capitalPrebuild.js `sweep`, both swept by tamrielSweepsHost.js
//! `sweepCapitalPixels`). The skyline's picks are dfo-hosts `land::skyline::Skyline`; the slices' silhouettes
//! (`imperialLandmarkMesh`) are made once, all 625, on a worker thread, so the frame only lifts and hands them in, a
//! SKYLINE_BUDGET_MS share a frame. The prebuild's picks are dfo-hosts `land::town::prebuild_wanted`.
//!
//! The city's centre pixel is the places bake's (`ports::PortsHost::capital_centre`). Seams: the far ring's ground
//! grid (farRing.js `groundAt`) is the caller's, None until the app builds the far ring's relief; the prebuild's slice
//! worker (imperialPrebuildWorker.js) is not in the app, so the wanted slices are kept for it and not built.

use std::time::{Duration, Instant};

use dfo_hosts::land::skyline::{lifted, Skyline, SkylineFrame};
use dfo_hosts::land::town::{prebuild_wanted, Slice, IMPERIAL_SPAN, PREBUILD_REACH};
use dfo_render::far_landmarks::{landmark_distance, LandmarkInput, LandmarkMesh};
use dfo_scene::impostor::{imperial_landmark_mesh, LandmarkMesh as SliceMesh};
use dfo_terrain::sampler::TERRAIN_SIZE;

use super::draw::LandmarkFeed;
use super::workers::LandWorker;

/// capitalSkyline.js SKYLINE_BUDGET_MS: a frame's share of lifting and handing in the landmarks.
pub const SKYLINE_BUDGET: Duration = Duration::from_millis(3);

/// Every slice's silhouette, by slice (None: nothing stands there).
type Made = Vec<Option<SliceMesh>>;

/// The far ring's ground grid (farRing.js `_ringY`): one height a pixel, `side` a row, round `base`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RingGround {
    /// Another id is another ring (the JS's ring object).
    pub id: u64,
    pub base: [i32; 2],
    pub radius: i32,
    pub side: usize,
    pub ground: Vec<f64>,
}

impl RingGround {
    /// farRing.js `groundAt(px, py)`: None off the grid.
    pub fn at(&self, px: i32, py: i32) -> Option<f64> {
        let (i, j) = (px - self.base[0] + self.radius, py - self.base[1] + self.radius);
        let (i, j) = (usize::try_from(i).ok()?, usize::try_from(j).ok()?);
        (i < self.side && j < self.side).then(|| self.ground.get(j * self.side + i).copied()).flatten()
    }
}

/// What the sweeps' frame reads: the traveller's pixel, the city's centre pixel and the far ring.
pub struct SkylineIn<'a> {
    pub current: Option<[i32; 2]>,
    pub centre: Option<[i32; 2]>,
    pub ring: Option<&'a RingGround>,
}

#[derive(Default)]
pub struct SkylineHost {
    sky: Skyline,
    worker: Option<LandWorker<(), (), Made>>,
    made: Option<Made>,
    /// capitalPrebuild's wanted slices about the traveller (its worker's ask), and the pixel and heading they were
    /// read for.
    pub prebuild: Vec<Slice>,
    prebuild_at: Option<([i32; 2], [i32; 2])>,
    heading: Option<(i32, i32)>,
}

impl SkylineHost {
    /// The silhouettes are asked of their worker once, the first frame the city is in reach.
    fn ask_made(&mut self) {
        if self.made.is_some() {
            return;
        }
        if self.worker.is_none() {
            self.worker = LandWorker::spawn("dfo-skyline", |()| {
                (0..IMPERIAL_SPAN * IMPERIAL_SPAN).map(imperial_landmark_mesh).collect()
            });
            if let Some(w) = self.worker.as_mut() {
                w.post((), ());
            }
        }
        if let Some((_, made)) = self.worker.as_mut().and_then(|w| w.take().pop()) {
            self.made = Some(made);
            self.worker = None;
        }
    }

    /// capitalPrebuild.js `sweep`: the wanted slices read again when the traveller's pixel or the city's moves, let go
    /// out of PREBUILD_REACH.
    fn sweep_prebuild(&mut self, cur: Option<[i32; 2]>, centre: Option<[i32; 2]>) {
        let (Some(cur), Some(centre)) = (cur, centre) else {
            self.prebuild.clear();
            self.prebuild_at = None;
            return;
        };
        if (cur[0] - centre[0]).abs().max((cur[1] - centre[1]).abs()) > PREBUILD_REACH {
            self.prebuild.clear();
            self.prebuild_at = None;
            return;
        }
        if let Some((was, c)) = self.prebuild_at {
            if was == cur && c == centre {
                return;
            }
            if c == centre {
                self.heading = Some(((cur[0] - was[0]).signum(), (cur[1] - was[1]).signum()));
            }
        }
        self.prebuild_at = Some((cur, centre));
        self.prebuild = prebuild_wanted(cur[0], cur[1], centre[0], centre[1], self.heading);
    }

    /// The frame's sweep: `landmarks` (the far ring pass's list) let go or handed in, a budget's worth; `origin` the
    /// scene's origin pixel and `built` whether the stream stands a pixel (a built pixel's landmark is not drawn:
    /// farRing.js `_landmarksNow`).
    pub fn sweep(
        &mut self,
        f: &SkylineIn,
        origin: Option<(i32, i32)>,
        built: impl Fn(i32, i32) -> bool,
        landmarks: &mut Vec<LandmarkFeed>,
    ) {
        self.sweep_prebuild(f.current, f.centre);
        let reach = matches!((f.current, f.centre), (Some(c), Some(p))
            if (c[0] - p[0]).abs().max((c[1] - p[1]).abs()) <= dfo_hosts::land::skyline::SKYLINE_REACH);
        if reach && f.ring.is_some() {
            self.ask_made();
        }
        let ground = |px: i32, py: i32| f.ring.and_then(|r| r.at(px, py));
        let frame = SkylineFrame {
            ring: f.ring.map(|r| (r.id, r.base)),
            current: f.current,
            // the slices are made before any is asked: until then the city stands nowhere
            centre: f.centre.filter(|_| self.made.is_some()),
            alive: true,
            ground: &ground,
        };
        let made = &self.made;
        let t0 = Instant::now();
        let has = |s: i32| made.as_ref().and_then(|m| m.get(s as usize)).is_some_and(Option::is_some);
        let out = self.sky.sweep(&frame, || t0.elapsed() < SKYLINE_BUDGET, has);
        if out.drop_all {
            landmarks.clear();
        }
        for l in out.add {
            let Some(m) = made.as_ref().and_then(|m| m.get(l.slice as usize)).and_then(Option::as_ref) else {
                continue;
            };
            let input = LandmarkInput {
                positions: lifted(&m.positions, l.y as f32, l.foot as f32),
                indices: Some(m.indices.clone()),
                normals: Some(m.normals.clone()),
                colors: Some(m.colors.clone()),
            };
            let mesh = LandmarkMesh::new(l.pixel[0], l.pixel[1], input, Some(format!("imperial:{}", l.slice)));
            landmarks.push(LandmarkFeed { mesh, origin: [0.0; 3], distance: 0.0, shown: false });
        }
        // each landmark placed for this frame's scene and ordered for the traveller
        let (Some(o), Some(cur)) = (origin, f.current) else {
            landmarks.iter_mut().for_each(|l| l.shown = false);
            return;
        };
        for l in landmarks.iter_mut() {
            let (px, py) = (l.mesh.px, l.mesh.py);
            l.mesh.reorder(cur[0], cur[1]);
            l.origin = [((px - o.0) as f64 * TERRAIN_SIZE) as f32, 0.0, ((o.1 - py) as f64 * TERRAIN_SIZE) as f32];
            l.distance = landmark_distance(px as f64, py as f64, cur[0] as f64, cur[1] as f64);
            l.shown = !built(px, py);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(base: [i32; 2], radius: i32) -> RingGround {
        let side = (2 * radius + 1) as usize;
        RingGround { id: 1, base, radius, side, ground: vec![10.0; side * side] }
    }

    #[test]
    fn the_ring_reads_its_own_grid_only() {
        let r = ring([100, 100], 2);
        assert_eq!(r.at(100, 100), Some(10.0));
        assert_eq!(r.at(98, 102), Some(10.0));
        assert_eq!(r.at(97, 100), None);
        assert_eq!(r.at(100, 103), None);
    }

    #[test]
    fn the_city_stands_once_its_slices_are_made_and_goes_out_of_reach() {
        let r = ring([1000, 200], 48);
        let mut h = SkylineHost::default();
        let mut lm = Vec::new();
        let at = |cur: [i32; 2]| SkylineIn { current: Some(cur), centre: Some([1000, 200]), ring: Some(&r) };
        let until = Instant::now() + Duration::from_secs(30);
        while lm.is_empty() && Instant::now() < until {
            h.sweep(&at([1000, 230]), Some((1000, 230)), |_, _| false, &mut lm);
            std::thread::yield_now();
        }
        assert!(!lm.is_empty(), "the worker's slices landed and some stood");
        let first = &lm[0];
        assert!(first.shown && first.mesh.key.starts_with("imperial:"));
        assert_eq!(first.origin[0], ((first.mesh.px - 1000) as f64 * TERRAIN_SIZE) as f32);
        assert!(h.prebuild.is_empty(), "the prebuild's reach is the city's half span and a ring or two");
        h.sweep(&at([1000, 210]), Some((1000, 210)), |x, y| (x, y) == (1000, 200), &mut lm);
        assert_eq!(h.prebuild.first().map(|s| s.near), Some(true));
        assert!(lm.iter().all(|l| l.shown != ((l.mesh.px, l.mesh.py) == (1000, 200))), "a built pixel's is hidden");
        h.sweep(&at([1200, 200]), Some((1200, 200)), |_, _| false, &mut lm);
        assert!(lm.is_empty() && h.prebuild.is_empty(), "out of reach, all let go");
    }

    #[test]
    fn no_centre_no_city() {
        let r = ring([0, 0], 4);
        let mut h = SkylineHost::default();
        let mut lm = Vec::new();
        h.sweep(
            &SkylineIn { current: Some([0, 0]), centre: None, ring: Some(&r) },
            Some((0, 0)),
            |_, _| false,
            &mut lm,
        );
        assert!(lm.is_empty() && h.worker.is_none());
    }
}
