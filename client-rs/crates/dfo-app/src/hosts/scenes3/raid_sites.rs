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

#[derive(Default)]
pub struct RaidSites {
    scratch: PathScratch,
}

impl RaidSites {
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
    }
}
