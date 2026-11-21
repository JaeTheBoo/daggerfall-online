//! The sweeps over the built pixels past the Bay (src/scenes/tamrielSweepsHost.js `createTamrielSweeps`): when Arena's
//! places, the capitals, the player's capital ring or the roads move, which standing pixels are built again behind
//! their views, near ones at the queue's head. The picks are dfo-hosts `land::sweeps`.
//!
//! capitalPrebuild's picks (the slices wanted ahead, the first ready build) are dfo-hosts `land::town`.
//! Seams: the stream's built pixels and its queue are the caller's (handed in as [`BuiltPixel`]s, answered as a
//! [`Sweep`]); `capitalSkyline` (the skyline's meshes) and the prebuild's worker posts are not stood.

use dfo_hosts::land::sweeps::{arena_again, capital_again, capital_lod, roads_stale, BuiltPixel};
use dfo_hosts::land::town::{first_ready, prebuild_wanted, Slice};

/// The pixels a sweep asks built again: `near` at the queue's head, `far` at its back.
#[derive(Debug, Default, PartialEq)]
pub struct Sweep {
    pub near: Vec<[i32; 2]>,
    pub far: Vec<[i32; 2]>,
}

#[derive(Default)]
pub struct SweepsHost {
    /// The player's pixel the capital ring was last measured from.
    current: Option<[i32; 2]>,
    /// The roads' epoch: bumped each time the road layer lands.
    pub roads_epoch: u32,
}

impl SweepsHost {
    /// `sweepArenaPixels`: Arena's places moved.
    pub fn arena(
        &self,
        built: &[BuiltPixel],
        in_bay: impl Fn(i32, i32) -> bool,
        slot_now: impl Fn(i32, i32) -> Option<String>,
    ) -> Sweep {
        Sweep { far: arena_again(built, in_bay, slot_now), ..Sweep::default() }
    }

    /// `sweepCapitalPixels`: the capitals moved; `moved` and `rolled_land` the countryside's own move.
    pub fn capitals(
        &self,
        built: &[BuiltPixel],
        in_bay: impl Fn(i32, i32) -> bool,
        capital_on: impl Fn(i32, i32) -> bool,
        moved: bool,
        rolled_land: bool,
    ) -> Sweep {
        Sweep { far: capital_again(built, in_bay, capital_on, moved, rolled_land), ..Sweep::default() }
    }

    /// `sweepCapitalLod`: the player stepped to pixel `at`; slices that cross the near ring are built again.
    pub fn capital_lod(&mut self, built: &[BuiltPixel], at: [i32; 2], owes: impl Fn(i32, i32) -> bool) -> Sweep {
        if self.current == Some(at) {
            return Sweep::default();
        }
        self.current = Some(at);
        let (near, far) = capital_lod(built, self.current, owes);
        Sweep { near, far }
    }

    /// capitalPrebuild `sweep`: the city's slices to build ahead about the player at `at`, the city's centre `centre`,
    /// `heading` the step's sign.
    pub fn prebuild(&self, at: [i32; 2], centre: [i32; 2], heading: Option<(i32, i32)>) -> Vec<Slice> {
        prebuild_wanted(at[0], at[1], centre[0], centre[1], heading)
    }

    /// capitalPrebuild `firstReady`: of the `n` queued pixels, the first whose pieces are all to hand, and the pieces
    /// the next ones owe (`owing(i)`, `built(i)` whether pixel i stands already).
    pub fn first_ready(
        &self,
        n: usize,
        owing: impl Fn(usize) -> Vec<String>,
        built: impl Fn(usize) -> bool,
    ) -> (Option<usize>, Vec<String>) {
        first_ready(n, owing, built)
    }

    /// `arenaRoadsLanded`: a new road layer; `touches` whether it reaches a pixel, `reset` whether it was laid anew,
    /// `wall_ready` whether a town wall there waited for its roads.
    pub fn roads_landed(
        &mut self,
        built: &[BuiltPixel],
        touches: impl Fn(i32, i32) -> bool,
        reset: bool,
        wall_ready: impl Fn(i32, i32) -> bool,
    ) -> Sweep {
        self.roads_epoch += 1;
        let e = self.roads_epoch;
        let far = built
            .iter()
            .filter(|p| roads_stale(p, e, touches(p.px, p.py), reset, wall_ready(p.px, p.py)))
            .map(|p| [p.px, p.py])
            .collect();
        Sweep { far, ..Sweep::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(x: i32, near: Option<bool>) -> BuiltPixel {
        BuiltPixel { px: x, py: 40, capital_near: near, ..BuiltPixel::default() }
    }

    #[test]
    fn the_capital_ring_follows_the_player_and_new_roads_rebuild_what_they_reach() {
        let mut h = SweepsHost::default();
        let built = [px(1200, Some(false)), px(1210, Some(true))];
        let s = h.capital_lod(&built, [1200, 40], |_, _| false);
        assert_eq!(s, Sweep { near: vec![[1200, 40]], far: vec![[1210, 40]] });
        assert_eq!(h.capital_lod(&built, [1200, 40], |_, _| false), Sweep::default(), "same pixel, no sweep");
        let r = h.roads_landed(&built, |x, _| x == 1210, false, |_, _| false);
        assert_eq!(r.far, vec![[1210, 40]]);
        let ahead = h.prebuild([0, 0], [0, 0], None);
        assert_eq!(ahead.first().map(|s| s.near), Some(true), "the player's own slice first, near");
        assert_eq!(h.first_ready(2, |i| if i == 0 { vec!["b:X".into()] } else { vec![] }, |_| false).0, Some(1));
    }
}
