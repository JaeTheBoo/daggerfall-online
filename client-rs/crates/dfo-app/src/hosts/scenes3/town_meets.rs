//! The towns a pixel's ground meets (src/scenes/townMeetsHost.js `createTownMeets`): each Bay town of its 3 x 3 with
//! its outline, kept while the same place stands there, handed to the terrain so a pixel's ground meets a neighbour
//! town's walls. The keep and the 3 x 3 are dfo-hosts `land::town`.
//!
//! The place a pixel's ground is shaped for is dfo-rulesl `ground_place::ground_location_at` ([`ground_place_at`]);
//! blockAhead's pick of the neighbour towns to read ahead is [`TownMeetsHost::ahead`].
//! blockAhead's worker is [`meets_worker`]: each Bay neighbour of the player's pixel has its place read and, where it
//! meets a town, its outline laid (dfo-terrain `town::set_town_tiles`) off the frame's thread; [`TownMeetsHost::step`]
//! keeps the answers. Seam: the pixel build's kernel that reads the outlines (world/terrain/townMeet.js) is not ported.

use dfo_hosts::land::town::{meets_town, neighbour_towns, towns_about, TownFacts, TownMeets};
use dfo_rulesl::ground_place::{ground_location_at, GroundPlace, SpawnWorld};
use dfo_terrain::in_bay;
use std::collections::HashSet;
use std::path::PathBuf;

use super::workers::LandWorker;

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

/// A neighbour pixel's read: the place's map id and its town's outline (None where it meets no town), None for no place.
pub type MeetRead = Option<(i64, Option<Outline>)>;
/// blockAhead's worker: Bay pixels in, their reads out.
pub type MeetsWorker = LandWorker<(i32, i32), (i32, i32), MeetRead>;

/// blockAhead's worker over the game's data: a Bay pixel's place (its map row) and, where it meets a town, the outline
/// its own build stamps (terrainTiles setLocationTiles' shape).
pub fn meets_worker(arena2: PathBuf) -> Option<MeetsWorker> {
    let mut blocks: Option<Vec<u8>> = None;
    LandWorker::spawn("dfo-town-meets", move |(px, py): (i32, i32)| {
        let place = dfo_intent::Place::Exterior { px, py, region: String::new(), location: String::new() };
        let loc = crate::places::bay_row(&arena2, &place).ok().flatten()?;
        let facts = TownFacts {
            has_exterior: true,
            location_type: u8::try_from(loc.map_table_data.location_type).ok(),
            spawned: false,
            capital: false,
        };
        let key = i64::from(loc.map_table_data.map_id);
        if !meets_town(&facts) {
            return Some((key, None));
        }
        let bytes =
            blocks.get_or_insert_with(|| dfo_scene::build::read_arena2(&arena2, "BLOCKS.BSA").unwrap_or_default());
        let file = dfo_assets::blocks::BlocksFile::new(bytes).ok()?;
        let mut tiles = vec![0u8; 128 * 128];
        let shape = dfo_terrain::town::set_town_tiles(&loc, &file, &mut tiles).and_then(|(_, s)| s);
        Some((key, shape))
    })
}

#[derive(Default)]
pub struct TownMeetsHost {
    kept: TownMeets<Option<i64>, Outline>,
    /// blockAhead's worker (None offline of the game's data).
    pub worker: Option<MeetsWorker>,
    /// The pixels whose read is kept, about the player's pixel (let go past its 5 x 5).
    read: HashSet<(i32, i32)>,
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

    /// blockAhead `ahead` each frame: the worker's reads kept, those past the player's 5 x 5 let go, and the Bay
    /// neighbours of the player's pixel `at` not read yet asked.
    pub fn step(&mut self, at: Option<(i32, i32)>) {
        let Some(w) = self.worker.as_mut() else { return };
        for ((x, y), read) in w.take() {
            let (key, shape) = read.map_or((None, None), |(k, s)| (Some(k), s));
            self.kept.outline_at(x, y, key, |_| shape);
            self.read.insert((x, y));
        }
        let Some((px, py)) = at else { return };
        let near = |&(x, y): &(i32, i32)| (x - px).abs() <= 2 && (y - py).abs() <= 2;
        w.let_go(near);
        self.read.retain(near);
        for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
            let p = (px + dx, py + dy);
            if (dx, dy) != (0, 0) && in_bay(p.0, p.1) && !self.read.contains(&p) && !w.asked(&p) {
                w.post(p, p);
            }
        }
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

    #[test]
    fn the_worker_reads_the_neighbours_ahead_and_about_keeps_them() {
        let mut h = TownMeetsHost {
            worker: LandWorker::spawn("test", |(x, _): (i32, i32)| (x == 101).then(|| (9, Some(vec![7u8])))),
            ..Default::default()
        };
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while h.read.len() < 8 && std::time::Instant::now() < until {
            h.step(Some((100, 50)));
            std::thread::yield_now();
        }
        assert_eq!(h.read.len(), 8, "the eight Bay neighbours read");
        let town = TownFacts { has_exterior: true, location_type: Some(0), spawned: false, capital: false };
        let place = |x: i32, _: i32| (x == 101).then_some(Place { key: 9, facts: town });
        let a = h.about(100, 50, None, place, |_| panic!("read ahead, not on the frame"));
        assert_eq!(a, Some(vec![(101, 49, vec![7]), (101, 50, vec![7]), (101, 51, vec![7])]));
        h.step(Some((300, 50)));
        assert!(h.read.is_empty(), "let go past the 5 x 5");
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
