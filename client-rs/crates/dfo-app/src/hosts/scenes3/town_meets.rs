//! The towns a pixel's ground meets (src/scenes/townMeetsHost.js `createTownMeets`): each Bay town of its 3 x 3 with
//! its outline, kept while the same place stands there, handed to the terrain so a pixel's ground meets a neighbour
//! town's walls. The keep and the 3 x 3 are dfo-hosts `land::town`.
//!
//! The place a pixel's ground is shaped for is dfo-rulesl `ground_place::ground_location_at` ([`ground_place_at`]);
//! blockAhead's pick of the neighbour towns to read ahead is [`TownMeetsHost::ahead`].
//! Seams: the town's outline (terrainTiles setLocationTiles) is the caller's; blockAhead's worker asks and waits are
//! not stood (no block worker in the app).

use dfo_hosts::land::town::{meets_town, neighbour_towns, towns_about, TownFacts, TownMeets};
use dfo_rulesl::ground_place::{ground_location_at, GroundPlace, SpawnWorld};
use dfo_terrain::in_bay;

/// A pixel's town outline (terrainTiles' 128 x 128 shape).
pub type Outline = Vec<u8>;

/// A place as the meets read it: its key (the map id) and its facts.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub key: i64,
    pub facts: TownFacts,
}

/// `groundLocationAt(px, py)`: the place standing on the pixel (`stood`), else online the roll's spawn (`spawn`).
pub fn ground_place_at(
    world: &dyn SpawnWorld,
    online: bool,
    px: i32,
    py: i32,
    stood: impl Fn(i32, i32) -> Option<Place>,
    spawn: impl Fn(i32, i32) -> Option<Place>,
) -> Option<Place> {
    let here = stood(px, py);
    match ground_location_at(world, online, px, py, here.is_some()) {
        GroundPlace::Stood => here,
        GroundPlace::Spawn => spawn(px, py),
        GroundPlace::None => None,
    }
}

#[derive(Default)]
pub struct TownMeetsHost {
    kept: TownMeets<Option<i64>, Outline>,
}

impl TownMeetsHost {
    /// `about(px, py, own)`: `place_at` the place standing on a pixel, `outline` its town's shape.
    pub fn about(
        &mut self,
        px: i32,
        py: i32,
        own: Option<Outline>,
        place_at: impl Fn(i32, i32) -> Option<Place>,
        outline: impl Fn(&Place) -> Option<Outline>,
    ) -> Option<Vec<(i32, i32, Outline)>> {
        towns_about(px, py, own, in_bay, |x, y| {
            let p = place_at(x, y);
            self.kept
                .outline_at(x, y, p.map(|p| p.key), |_| p.filter(|p| meets_town(&p.facts)).and_then(|p| outline(&p)))
        })
    }

    /// blockAhead `townsAbout(px, py)`: the Bay neighbours whose place meets a town and whose outline is not kept yet.
    pub fn ahead(&self, px: i32, py: i32, place_at: impl Fn(i32, i32) -> Option<Place>) -> Vec<(i32, i32, Place)> {
        let wants =
            |x, y| place_at(x, y).is_some_and(|p| meets_town(&p.facts) && !self.kept.outline_kept(x, y, &Some(p.key)));
        neighbour_towns(px, py, in_bay, wants)
            .into_iter()
            .filter_map(|(x, y)| place_at(x, y).map(|p| (x, y, p)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_neighbour_town_is_met_and_read_once() {
        let mut h = TownMeetsHost::default();
        let town = TownFacts { has_exterior: true, location_type: Some(0), spawned: false, capital: false };
        let place = |x: i32, y: i32| (x == 101 && y == 50).then_some(Place { key: 9, facts: town });
        let reads = std::cell::Cell::new(0);
        let shape = |_: &Place| {
            reads.set(reads.get() + 1);
            Some(vec![1u8])
        };
        let a = h.about(100, 50, None, place, shape).expect("a town east");
        assert_eq!(a, vec![(101, 50, vec![1])]);
        h.about(100, 50, None, place, shape);
        assert_eq!(reads.get(), 1, "kept while the same place stands");
        assert!(h.about(1500, 50, None, place, shape).is_none(), "past the Bay no town meets");
        assert!(h.ahead(100, 50, place).is_empty(), "its outline is kept: nothing to read ahead");
        assert_eq!(h.ahead(102, 51, place).len(), 0, "kept from any side");
        let fresh = TownMeetsHost::default();
        assert_eq!(fresh.ahead(100, 50, place).iter().map(|t| (t.0, t.1)).collect::<Vec<_>>(), vec![(101, 50)]);
    }

    struct Land;
    impl SpawnWorld for Land {
        fn ether_sea(&self) -> bool {
            false
        }
        fn in_open_zone(&self, _: i32, _: i32) -> bool {
            false
        }
        fn climate(&self, _: i32, _: i32) -> i32 {
            0
        }
        fn plateau_dry(&self, _: i32, _: i32) -> bool {
            true
        }
        fn spawn_gone(&self, _: i32, _: i32) -> bool {
            false
        }
        fn path_free(&self, _: i32, _: i32) -> Option<bool> {
            None
        }
        fn place_at(&self, _: i32, _: i32) -> bool {
            false
        }
    }

    #[test]
    fn the_ground_place_is_what_stands_else_none_offline() {
        let town = Place { key: 3, facts: TownFacts::default() };
        assert_eq!(ground_place_at(&Land, false, 5, 5, |_, _| Some(town), |_, _| None).map(|p| p.key), Some(3));
        assert!(ground_place_at(&Land, false, 5, 5, |_, _| None, |_, _| Some(town)).is_none(), "offline no spawn");
    }
}
