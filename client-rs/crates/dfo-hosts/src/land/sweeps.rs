//! The stream's bookkeeping past the Bay: the roads' build (src/scenes/tamrielRoadsHost.js: which regions are laid, whether
//! a box of pixels is this build's whole) and the sweeps that build a standing pixel again (src/scenes/tamrielSweepsHost.js:
//! Arena's places moved, a capital stands where none did, the Imperial City's near and far views, roads that landed).
//! The road worker, the region scan and the rebuild queue are the host's; these are the picks.

use std::collections::HashSet;

/// src/world/tamriel/tamrielFrame.js BAY_W and BAY_H.
pub const BAY_W: i32 = 1000;
pub const BAY_H: i32 = 500;
/// src/world/tamrielRoads.js: a region's apron and its core's size, pixels.
pub const REGION_APRON: i32 = 100;
pub const REGION_CORE_W: i32 = 800;
pub const REGION_CORE_H: i32 = 300;
/// src/world/imperialBlocks.js: a capital slice is built near within NEAR_RING of the player, kept near NEAR_SLACK further.
pub const NEAR_RING: i32 = 1;
pub const NEAR_SLACK: i32 = 1;

/// regionLattice: the north-west Bay pixel of the regions' lattice over the continent's frame.
pub fn region_lattice_origin(frame_x0: f64, frame_y0: f64) -> [i32; 2] {
    [frame_x0.floor() as i32, frame_y0.floor() as i32]
}

/// regionAt: the region whose core holds pixel (x, y).
pub fn region_at(origin: [i32; 2], x: i32, y: i32) -> [i32; 2] {
    [(x - origin[0]).div_euclid(REGION_CORE_W), (y - origin[1]).div_euclid(REGION_CORE_H)]
}

/// A region's grid: its core and the apron its roads may reach, x0 <= x < x1, y0 <= y < y1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub region: [i32; 2],
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

/// The grid of region (i, j) on the lattice at `origin`.
pub fn region_grid(origin: [i32; 2], i: i32, j: i32) -> Grid {
    let (cx, cy) = (origin[0] + i * REGION_CORE_W, origin[1] + j * REGION_CORE_H);
    Grid {
        region: [i, j],
        x0: cx - REGION_APRON,
        y0: cy - REGION_APRON,
        x1: cx + REGION_CORE_W + REGION_APRON,
        y1: cy + REGION_CORE_H + REGION_APRON,
    }
}

fn on_bay_box(x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
    x0 >= 0 && y0 >= 0 && x1 <= BAY_W && y1 <= BAY_H
}

/// One build of the roads past the Bay: its number, its regions' grids and which have landed.
#[derive(Default)]
pub struct RoadBuild {
    /// The build's number, 0 before the first.
    pub build: u32,
    grids: Vec<Grid>,
    done: HashSet<[i32; 2]>,
    /// The worker answered for every region asked.
    pub asked: bool,
}

impl RoadBuild {
    /// A new build over these grids: nothing of it landed.
    pub fn start(&mut self, grids: Vec<Grid>) -> u32 {
        self.build += 1;
        self.grids = grids;
        self.done.clear();
        self.asked = false;
        self.build
    }

    /// A region of build `build` landed: its grid, the pixels its layer and places may move (None for an old build's).
    pub fn landed(&mut self, build: u32, region: [i32; 2]) -> Option<Grid> {
        let g = *self.grids.iter().find(|g| g.region == region)?;
        if build != self.build {
            return None;
        }
        self.done.insert(region);
        Some(g)
    }

    /// landedIn: whether the land past the Bay on the box is this build's whole (the Bay's own always is).
    pub fn landed_in(&self, x0: i32, y0: i32, x1: i32, y1: i32, pending: usize) -> bool {
        if on_bay_box(x0, y0, x1, y1) {
            return true;
        }
        if self.build == 0 {
            return false;
        }
        if self.asked && pending == 0 {
            return true;
        }
        self.grids.iter().all(|g| {
            let (ax, ay, bx, by) = (x0.max(g.x0), y0.max(g.y0), x1.min(g.x1), y1.min(g.y1));
            ax >= bx || ay >= by || self.done.contains(&g.region) || on_bay_box(ax, ay, bx, by)
        })
    }
}

/// A built pixel as the sweeps read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuiltPixel {
    pub px: i32,
    pub py: i32,
    /// The Arena place it was built with: "province|id|port", or None.
    pub arena_slot: Option<String>,
    /// Whether a capital stood on it as it built, and whether it was an Arena place.
    pub had_capital: bool,
    pub had_arena: bool,
    /// The capital view it was built in: Some(true) near, Some(false) far, None not a capital slice.
    pub capital_near: Option<bool>,
    /// The roads' epoch it was posted under, and whether the roads painted it.
    pub roads_epoch: u32,
    pub roads_painted: bool,
}

/// sweepArenaPixels: the built pixels past the Bay whose Arena place is not the one standing now.
pub fn arena_again(
    built: &[BuiltPixel],
    in_bay: impl Fn(i32, i32) -> bool,
    slot_now: impl Fn(i32, i32) -> Option<String>,
) -> Vec<[i32; 2]> {
    built.iter().filter(|p| !in_bay(p.px, p.py) && slot_now(p.px, p.py) != p.arena_slot).map(|p| [p.px, p.py]).collect()
}

/// sweepCapitalPixels: past the Bay, a pixel where a capital stands now and none stood (or the reverse); once the land
/// has `moved` with the countryside or the lairs rolled, every other pixel but Arena's places too.
pub fn capital_again(
    built: &[BuiltPixel],
    in_bay: impl Fn(i32, i32) -> bool,
    capital_on: impl Fn(i32, i32) -> bool,
    moved: bool,
    rolled_land: bool,
) -> Vec<[i32; 2]> {
    built
        .iter()
        .filter(|p| !in_bay(p.px, p.py))
        .filter(|p| {
            let cap = capital_on(p.px, p.py);
            (moved && rolled_land && !cap && !p.had_capital && !p.had_arena) || cap != p.had_capital
        })
        .map(|p| [p.px, p.py])
        .collect()
}

/// capitalNear: whether a slice is built near the player's pixel `current` (kept near a ring further).
pub fn capital_near(px: i32, py: i32, current: Option<[i32; 2]>, was_near: bool) -> bool {
    let c = current.unwrap_or([px, py]);
    let d = (px - c[0]).abs().max((py - c[1]).abs());
    d <= NEAR_RING || (was_near && d <= NEAR_RING + NEAR_SLACK)
}

/// sweepCapitalLod: the capital slices to build again near (first, at the queue's head) and far (last); a pixel owed
/// a build behind its view is skipped.
pub fn capital_lod(
    built: &[BuiltPixel],
    current: Option<[i32; 2]>,
    owes: impl Fn(i32, i32) -> bool,
) -> (Vec<[i32; 2]>, Vec<[i32; 2]>) {
    let (mut near, mut far) = (Vec::new(), Vec::new());
    for p in built {
        let Some(was) = p.capital_near else { continue };
        if owes(p.px, p.py) {
            continue;
        }
        let want = capital_near(p.px, p.py, current, was);
        if want != was {
            if want { &mut near } else { &mut far }.push([p.px, p.py]);
        }
    }
    (near, far)
}

/// arenaRoadsStale: a pixel posted under an older roads epoch that the new layer reaches (or, the layer reset, that
/// the roads painted), or a town wall that waited for its roads.
pub fn roads_stale(p: &BuiltPixel, epoch: u32, touches: bool, reset: bool, wall_ready: bool) -> bool {
    (p.roads_epoch < epoch && ((reset && p.roads_painted) || touches)) || wall_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_and_their_landing() {
        let o = region_lattice_origin(-1200.5, -300.0);
        assert_eq!(o, [-1201, -300]);
        assert_eq!(region_at(o, -1201, -300), [0, 0]);
        assert_eq!(region_at(o, 0, 0), [1, 1]);
        assert_eq!(region_at(o, -1202, 0), [-1, 1]);
        let g = region_grid(o, 0, 0);
        assert_eq!((g.x0, g.y0, g.x1, g.y1), (-1301, -400, -301, 100));
        let mut b = RoadBuild::default();
        assert!(b.landed_in(0, 0, 10, 10, 1));
        assert!(!b.landed_in(-10, 0, 10, 10, 1));
        let n = b.start(vec![g, region_grid(o, 1, 0)]);
        assert!(!b.landed_in(-1000, -10, -900, 0, 2));
        assert_eq!(b.landed(n, [0, 0]), Some(g));
        assert!(b.landed_in(-1000, -10, -900, 0, 1));
        assert!(!b.landed_in(-1000, -10, -450, 0, 1));
        assert_eq!(b.landed(n - 1, [1, 0]), None);
        b.asked = true;
        assert!(b.landed_in(-1000, -10, -450, 0, 0));
    }

    #[test]
    fn sweeps_pick_their_pixels() {
        let in_bay = |x: i32, y: i32| (0..BAY_W).contains(&x) && (0..BAY_H).contains(&y);
        let p = |px, slot: Option<&str>| BuiltPixel {
            px,
            py: -5,
            arena_slot: slot.map(String::from),
            ..Default::default()
        };
        let built = [p(-1, Some("3|7|false")), p(-2, None), BuiltPixel { px: 5, py: 5, ..Default::default() }];
        let now = |x: i32, _| if x == -1 { Some("3|7|true".to_string()) } else { None };
        assert_eq!(arena_again(&built, in_bay, now), vec![[-1, -5]]);
        assert_eq!(capital_again(&built, in_bay, |x, _| x == -2, false, false), vec![[-2, -5]]);
        assert_eq!(capital_again(&built, in_bay, |_, _| false, true, true).len(), 2);
        assert!(capital_near(10, 10, Some([12, 10]), true));
        assert!(!capital_near(10, 10, Some([12, 10]), false));
        let slices = [
            BuiltPixel { px: 10, py: 10, capital_near: Some(false), ..Default::default() },
            BuiltPixel { px: 20, py: 10, capital_near: Some(true), ..Default::default() },
        ];
        assert_eq!(capital_lod(&slices, Some([10, 11]), |_, _| false), (vec![[10, 10]], vec![[20, 10]]));
        assert_eq!(capital_lod(&slices, Some([10, 11]), |_, _| true), (vec![], vec![]));
        let r = BuiltPixel { roads_epoch: 1, roads_painted: true, ..Default::default() };
        assert!(roads_stale(&r, 2, false, true, false));
        assert!(!roads_stale(&r, 2, false, false, false));
        assert!(!roads_stale(&r, 1, true, true, false));
    }
}
