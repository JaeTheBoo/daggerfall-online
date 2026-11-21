//! A raided town's places (src/scenes/raidSitesHost.js `createRaidSites`): its square, where the Standard is held and
//! the refugees are bound, and the refugees' way to it from the town's edge along its own walk grid (dfo-society
//! `lw_town_paths::find_town_path`, the same cells every client walks).
//!
//! CLIENT-DECIDES in the JS: the Standard-Bearer and the refugees stood by this page (`standBearer`, `standRefugee`).
//! Here they are the server's; this host only answers where.
//! A town's streets are the living town's places, else dfo-rulesl `raid_sites::grid_streets` over its grid
//! ([`grid_town`]); `reachable` is dfo-rulesl's over them.

use dfo_rulesl::raid_sites::{self, grid_streets, nav_of, street_edge_cell, Streets};
use dfo_society::lw_town_paths::{find_town_path, path_line, NavGrid, PathOpts, PathScratch};
use dfo_society::town_tables::NAV_CELL;

/// raidSitesHost.js RAID_WAY_EXPANSIONS: the refugees' way search's cells.
pub const RAID_WAY_EXPANSIONS: f64 = 30_000.0;

/// A raided town as the host builds it: its walk grid, its square's cell, its edge cell on each side (0 north,
/// 1 east, 2 south, 3 west) and its frame's map into the scene.
pub struct RaidTown<'a> {
    pub nav: &'a dyn NavGrid,
    pub square: [i64; 2],
    pub edges: [Option<[i64; 2]>; 4],
    /// Location-frame metres (x, y) to the scene's (x, z).
    pub to_scene: &'a dyn Fn(f64, f64) -> [f64; 2],
    /// The town's streets (None: every spot is reached).
    pub streets: Option<&'a Streets>,
}

/// `gridStreets(nav)` where the living town names no streets: the streets, then each side's edge cell
/// (`streetEdgeCell`), the refugees' starts.
pub fn grid_town(nav: &dyn NavGrid) -> Option<(Streets, [Option<[i64; 2]>; 4])> {
    let (w, h) = (nav.width(), nav.height());
    let s = grid_streets(&nav_of(w, h, |x, y| nav.weight_at(x, y)))?;
    let edges = [0, 1, 2, 3].map(|side| street_edge_cell(w, h, &s.label, s.id, side));
    Some((s, edges))
}

/// A stood town's walk grid, copied for its raid's places (the living world takes the build's own), and its location
/// frame's scene origin (x, z).
pub struct TownGrid {
    w: usize,
    h: usize,
    weights: Vec<f32>,
    pub origin: [f64; 2],
}

impl TownGrid {
    pub fn copy(g: &dyn NavGrid, origin: [f64; 2]) -> TownGrid {
        let (w, h) = (g.width(), g.height());
        let weights = (0..h as i64).flat_map(|y| (0..w as i64).map(move |x| g.weight_at(x, y) as f32)).collect();
        TownGrid { w, h, weights, origin }
    }
}

impl NavGrid for TownGrid {
    fn width(&self) -> usize {
        self.w
    }
    fn height(&self) -> usize {
        self.h
    }
    fn weight_at(&self, x: i64, y: i64) -> f64 {
        let ok = (0..self.w as i64).contains(&x) && (0..self.h as i64).contains(&y);
        if ok {
            f64::from(self.weights[y as usize * self.w + x as usize])
        } else {
            0.0
        }
    }
}

/// A raid's places in its town: its key, the square (scene) and the refugees' way in from each side.
#[derive(Clone, Debug, PartialEq)]
pub struct RaidPlaces {
    pub key: String,
    pub square: [f64; 3],
    pub ways: [Option<Vec<[f64; 3]>>; 4],
}

#[derive(Default)]
pub struct RaidSites {
    scratch: PathScratch,
}

impl RaidSites {
    /// The raid `key`'s square and ways in the stood town `g` (None where its grid has no streets).
    // CLIENT-DECIDES in the JS: the Standard-Bearer at the square and the refugees on these ways are stood by the
    // page; here they are kept as places only, for the server's own to stand on.
    pub fn places(&mut self, key: &str, g: &TownGrid, ground: &dyn Fn(f64, f64) -> f64) -> Option<RaidPlaces> {
        let (streets, edges) = grid_town(g)?;
        let o = g.origin;
        let to_scene = move |x: f64, y: f64| [o[0] + x, o[1] + y];
        let t = RaidTown { nav: g, square: streets.square, edges, to_scene: &to_scene, streets: Some(&streets) };
        let ways = [0, 1, 2, 3].map(|side| self.way(&t, side, ground));
        Some(RaidPlaces { key: key.to_owned(), square: self.square(&t, ground), ways })
    }

    /// `square(raid)`: the town's square in the scene.
    pub fn square(&self, t: &RaidTown, ground: &dyn Fn(f64, f64) -> f64) -> [f64; 3] {
        let s = (t.to_scene)((t.square[0] as f64 + 0.5) * NAV_CELL, (t.square[1] as f64 + 0.5) * NAV_CELL);
        [s[0], ground(s[0], s[1]), s[1]]
    }

    /// `reachable(spot, from)`: a raid's monster at `spot_local` (the town's frame, None off its grid) walks to
    /// `from_local` (None in no town or another).
    pub fn reachable(&self, t: &RaidTown, spot_local: Option<[f64; 2]>, from_local: Option<[f64; 2]>) -> bool {
        raid_sites::reachable(t.nav.width(), t.nav.height(), t.streets, spot_local, from_local)
    }

    /// `way(side, raid)`: from the town's edge on `side` to its square, scene points, or None.
    pub fn way(&mut self, t: &RaidTown, side: i32, ground: &dyn Fn(f64, f64) -> f64) -> Option<Vec<[f64; 3]>> {
        let start = t.edges[side.rem_euclid(4) as usize]?;
        let opts = PathOpts { max_expansions: RAID_WAY_EXPANSIONS, ..PathOpts::default() };
        let cells = find_town_path(t.nav, &mut self.scratch, start, t.square, opts)?;
        if cells.len() < 2 {
            return None;
        }
        Some(
            path_line(&cells)
                .pts
                .iter()
                .map(|p| {
                    let s = (t.to_scene)(p[0], p[1]);
                    [s[0], ground(s[0], s[1]), s[1]]
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Open;
    impl NavGrid for Open {
        fn width(&self) -> usize {
            8
        }
        fn height(&self) -> usize {
            8
        }
        fn weight_at(&self, _x: i64, _y: i64) -> f64 {
            1.0
        }
    }

    #[test]
    fn the_refugees_walk_from_the_edge_to_the_square() {
        let to_scene = |x: f64, y: f64| [x, -y];
        let (streets, edges) = grid_town(&Open).expect("an open grid is all street");
        assert_eq!(streets.square, [4, 4]);
        let t = RaidTown { nav: &Open, square: streets.square, edges, to_scene: &to_scene, streets: Some(&streets) };
        assert!(t.edges[0].is_some());
        let mut s = RaidSites::default();
        assert!(s.reachable(&t, Some([2.0, 2.0]), None), "a street cell reaches the town's streets");
        assert!(!s.reachable(&t, Some([-5.0, -5.0]), None), "off the streets");
        let way = s.way(&t, 0, &|_, _| 2.0).expect("a way on an open grid");
        assert_eq!(way.last().copied(), Some(s.square(&t, &|_, _| 2.0)));
        let t = RaidTown { edges: [None; 4], ..t };
        assert!(s.way(&t, 1, &|_, _| 0.0).is_none(), "no edge on that side");
        let g = TownGrid::copy(&Open, [100.0, 200.0]);
        let p = s.places("r1", &g, &|_, _| 2.0).expect("an open town's places");
        let c = (4.5) * NAV_CELL;
        assert_eq!(p.square, [100.0 + c, 2.0, 200.0 + c]);
        assert!(p.ways[0].as_ref().is_some_and(|w| w.last() == Some(&p.square)));
    }
}
