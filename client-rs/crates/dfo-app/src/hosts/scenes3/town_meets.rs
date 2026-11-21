//! The towns a pixel's ground meets (src/scenes/townMeetsHost.js `createTownMeets`): each Bay town of its 3 x 3 with
//! its outline, kept while the same place stands there, handed to the terrain so a pixel's ground meets a neighbour
//! town's walls. The keep and the 3 x 3 are dfo-hosts `land::town`.
//!
//! Seams: the place standing on a pixel (`groundLocationAt`) and its outline (terrainTiles setLocationTiles) are the
//! caller's; blockAhead's read-ahead of a town's files is not stood.

use dfo_hosts::land::town::{meets_town, towns_about, TownFacts, TownMeets};
use dfo_terrain::in_bay;

/// A pixel's town outline (terrainTiles' 128 x 128 shape).
pub type Outline = Vec<u8>;

/// A place as the meets read it: its key (the map id) and its facts.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub key: i64,
    pub facts: TownFacts,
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
    }
}
