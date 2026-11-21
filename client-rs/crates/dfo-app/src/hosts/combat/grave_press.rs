//! A press on a graveyard's headstone (src/scenes/worldModes.js's activation ladder, its `grave:` arm, into
//! searchPartyHost.js `activateGrave`): the eye's ray meets a stone's box, a stone past the body's reach says the
//! refusal, and a stone in reach is searched. The search itself is the party host's ([`super::social`]).
// shortcut: the Info mode's epitaph (randomEpitaph) is not said; a press always searches. Upgrade with the
// interaction mode's word.

use dfo_intent::{Intent, Place};
use dfo_rulesf::systems::searchables::{search_reach_for, Aabb};

use crate::hosts::interior::doors::{ray_aabb, RAY_DISTANCE};

/// What a press asked: a stone searched (its pixel and number), or the too-far line.
#[derive(Clone, Debug, PartialEq)]
pub enum GravePress {
    Search { px: i64, py: i64, n: i64 },
    TooFar,
}

/// The presses taken since the party host last stepped.
#[derive(Default)]
pub struct GravePresses {
    pub pending: Vec<GravePress>,
}

impl GravePresses {
    /// The press under the crosshair: an Activate whose ray meets a stone (nearest first) is taken here; every other
    /// intent passes on. `graves` the place's stone boxes; `feet` the body the reach is measured from.
    pub fn take(
        &mut self,
        intents: Vec<Intent>,
        place: Option<&Place>,
        graves: &[([f64; 3], [f64; 3])],
        eye: [f64; 3],
        dir: [f64; 3],
        feet: [f64; 3],
    ) -> Vec<Intent> {
        let Some(Place::Exterior { px, py, .. }) = place else { return intents };
        if graves.is_empty() || !intents.contains(&Intent::Activate) {
            return intents;
        }
        let hit = graves
            .iter()
            .enumerate()
            .filter_map(|(n, b)| ray_aabb(eye, dir, *b).filter(|&d| d <= RAY_DISTANCE).map(|d| (d, n, b)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((d, n, b)) = hit else { return intents };
        let reach = search_reach_for(Some(&Aabb { min: b.0, max: b.1 }), Some(feet), Some(eye[1]));
        self.pending.push(if d > reach {
            GravePress::TooFar
        } else {
            GravePress::Search { px: i64::from(*px), py: i64::from(*py), n: n as i64 }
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
        let mut g = GravePresses::default();
        let left =
            g.take(vec![Intent::Activate], Some(&street), &graves, [4.0, 0.8, 0.0], [1.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
        assert!(left.is_empty());
        assert_eq!(g.pending, vec![GravePress::Search { px: -150, py: 1912, n: 0 }]);
        let far =
            g.take(vec![Intent::Activate], Some(&street), &graves[1..], [0.0, 0.8, 0.0], [1.0, 0.0, 0.0], [0.0; 3]);
        assert!(far.is_empty());
        assert_eq!(g.pending[1], GravePress::TooFar);
        let miss = g.take(vec![Intent::Activate], Some(&street), &graves, [0.0, 0.8, 0.0], [0.0, 0.0, 1.0], [0.0; 3]);
        assert_eq!(miss, vec![Intent::Activate], "a miss passes the press on");
    }
}
