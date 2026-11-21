//! A press on a graveyard's headstone (src/scenes/worldModes.js's activation ladder, its `grave:` arm, into
//! searchPartyHost.js `activateGrave`): the eye's ray meets a stone's box, a stone past the body's reach says the
//! refusal, a stone in reach is searched, and in the Info mode its epitaph is read instead. The search itself is the
//! party host's ([`super::social`]).

use dfo_intent::{Intent, Place};
use dfo_rulesf::systems::searchables::{search_reach_for, Aabb};

use crate::hosts::interior::doors::{ray_aabb, RAY_DISTANCE};
use crate::places::StoneBox;

/// What a press asked: a stone searched (its pixel and number), or the too-far line.
#[derive(Clone, Debug, PartialEq)]
pub enum GravePress {
    Search {
        px: i64,
        py: i64,
        n: i64,
    },
    TooFar,
    /// The Info mode's line (gravestoneLore.js randomEpitaph), said in the town talk.
    Epitaph(&'static str),
}

/// The presses taken since the party host last stepped.
#[derive(Default)]
pub struct GravePresses {
    pub pending: Vec<GravePress>,
}

impl GravePresses {
    /// The press under the crosshair: an Activate whose ray meets a stone (nearest first) is taken here; every other
    /// intent passes on. `yards` each graveyard's pixel and its stone boxes (the place's own and the ring's);
    /// `feet` the body the reach is measured from; `info` the Info mode; `roll` the epitaph's pick (0..1).
    #[allow(clippy::too_many_arguments)]
    pub fn take(
        &mut self,
        intents: Vec<Intent>,
        place: Option<&Place>,
        yards: &[((i32, i32), &[StoneBox])],
        eye: [f64; 3],
        dir: [f64; 3],
        feet: [f64; 3],
        info: bool,
        roll: f64,
    ) -> Vec<Intent> {
        if !matches!(place, Some(Place::Exterior { .. })) || !intents.contains(&Intent::Activate) {
            return intents;
        }
        let hit = yards
            .iter()
            .flat_map(|(p, g)| g.iter().enumerate().map(move |(n, b)| (*p, n, b)))
            .filter_map(|(p, n, b)| ray_aabb(eye, dir, *b).filter(|&d| d <= RAY_DISTANCE).map(|d| (d, p, n, b)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((d, (px, py), n, b)) = hit else { return intents };
        let reach = search_reach_for(Some(&Aabb { min: b.0, max: b.1 }), Some(feet), Some(eye[1]));
        self.pending.push(if d > reach {
            GravePress::TooFar
        } else if info {
            // CLIENT-DECIDES: flavour only, the line a stone reads
            match dfo_sysa::gravestone_lore::random_epitaph(roll) {
                Some(t) => GravePress::Epitaph(t),
                None => return intents,
            }
        } else {
            GravePress::Search { px: i64::from(px), py: i64::from(py), n: n as i64 }
        });
        intents.into_iter().filter(|i| *i != Intent::Activate).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_on_a_stone_in_reach_searches_it_and_one_past_reach_is_too_far() {
        let street = Place::Exterior { px: -150, py: 1912, region: String::new(), location: String::new() };
        let graves = [([5.0, 0.0, -0.3], [5.6, 1.0, 0.3]), ([10.0, 0.0, -0.3], [10.6, 1.0, 0.3])];
        let ring = [([5.0, 0.0, 2.7], [5.6, 1.0, 3.3])];
        let yards: [((i32, i32), &[StoneBox]); 2] = [((-150, 1912), &graves), ((-149, 1912), &ring)];
        let act = || vec![Intent::Activate];
        let mut g = GravePresses::default();
        let left = g.take(act(), Some(&street), &yards, [4.0, 0.8, 0.0], [1.0, 0.0, 0.0], [4.0, 0.0, 0.0], false, 0.0);
        assert!(left.is_empty());
        assert_eq!(g.pending, vec![GravePress::Search { px: -150, py: 1912, n: 0 }]);
        let far: [((i32, i32), &[StoneBox]); 1] = [((-150, 1912), &graves[1..])];
        assert!(g.take(act(), Some(&street), &far, [0.0, 0.8, 0.0], [1.0, 0.0, 0.0], [0.0; 3], false, 0.0).is_empty());
        assert_eq!(g.pending[1], GravePress::TooFar);
        let miss = g.take(act(), Some(&street), &yards, [0.0, 0.8, 0.0], [0.0, 0.0, 1.0], [0.0; 3], false, 0.0);
        assert_eq!(miss, act(), "a miss passes the press on");
        // a stone of the ring's next graveyard is keyed to its own pixel
        g.take(act(), Some(&street), &yards, [4.0, 0.8, 3.0], [1.0, 0.0, 0.0], [4.0, 0.0, 3.0], false, 0.0);
        assert_eq!(g.pending[2], GravePress::Search { px: -149, py: 1912, n: 0 });
        // the Info mode reads the stone
        g.take(act(), Some(&street), &yards, [4.0, 0.8, 0.0], [1.0, 0.0, 0.0], [4.0, 0.0, 0.0], true, 0.0);
        assert!(matches!(g.pending[3], GravePress::Epitaph(t) if !t.is_empty()));
    }
}
