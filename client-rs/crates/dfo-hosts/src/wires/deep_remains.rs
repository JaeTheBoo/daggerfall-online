//! Port of src/scenes/livingWorld/deepRemains.js: the fallen of a dive laid in its dungeon. Each remains the trips
//! left there is laid at its place (where the dive's route has its fall, else the resting place its key deals among
//! the dungeon's spots) - at once on the way in, else only beyond DEEP_LAY_M of the player - and told when the player
//! comes near. A pile taken from is spent for good. The piles themselves are the dungeon host's.

use dfo_society::lw_seed::{lw_seed, text_seed};
use dfo_society::town_js::hypot;
use std::collections::{HashMap, HashSet};

/// How near the player comes to know the remains (m).
pub const DEEP_NOTICE_M: f64 = 4.0;
/// After the way in, remains are laid only this far from the player (m).
pub const DEEP_LAY_M: f64 = 15.0;
/// The pace the fallen of one dive lie apart at its stop (m).
pub const DEEP_APART_M: f64 = 1.5;

/// `restAt(key, n)`: the resting place a fallen's key deals among `n` (none for none).
pub fn rest_at(key: &str, n: usize) -> Option<usize> {
    (n > 0).then(|| lw_seed(&[f64::from(text_seed(key)), f64::from(0x72657374_u32)]) as usize % n)
}

/// One fallen of a trip as `apartOf` reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Fallen {
    pub id: Option<String>,
    pub inside: bool,
    pub hand: bool,
}

/// `apartOf(r)`: the metres off the dive's shared stop remains `id` lie at, side by side in the order the deep took
/// them; 0 for one alone.
pub fn apart_of(id: Option<&str>, fallen: &[Fallen]) -> f64 {
    let fell: Vec<&Fallen> = fallen.iter().filter(|f| f.inside && !f.hand).collect();
    match fell.iter().position(|f| f.id.as_deref() == id) {
        Some(i) => (i as f64 - (fell.len() as f64 - 1.0) / 2.0) * DEEP_APART_M,
        None => 0.0,
    }
}

/// The dungeon's side of the remains: whether one is spent in this character's world, laying a pile, whether a pile
/// still lies at a place, what a pile holds, a load's pile kept for a key. `P` is the host's pile handle.
pub trait DeepDungeon<P> {
    fn laid(&self, key: &str) -> bool;
    fn mark(&mut self, key: &str);
    fn lay(&mut self, key: &str, feet: [f64; 3]) -> Option<P>;
    fn there(&self, feet: [f64; 3]) -> bool;
    fn count(&self, _pile: &P) -> Option<f64> {
        None
    }
    fn pile_of(&self, _key: &str) -> Option<P> {
        None
    }
}

/// A remains handed in: its key, the fallen's name and town, and the stop the dive's route has its fall at.
#[derive(Clone, Debug, PartialEq)]
pub struct Remains {
    pub key: String,
    pub name: String,
    pub town: Option<String>,
    pub place: Option<[f64; 3]>,
}

/// `createDeepRemains`'s state: those told and the piles laid this visit.
pub struct DeepRemains<P> {
    told: Vec<String>,
    told_set: HashSet<String>,
    here: HashMap<String, (P, f64)>,
    arriving: bool,
}

impl<P> Default for DeepRemains<P> {
    fn default() -> Self {
        DeepRemains { told: Vec::new(), told_set: HashSet::new(), here: HashMap::new(), arriving: true }
    }
}

impl<P> DeepRemains<P> {
    /// One beat: each remains not yet spent laid at its place, one taken from marked spent, one near the player
    /// told. Answers the lines to say.
    pub fn frame(
        &mut self,
        dungeon: &mut dyn DeepDungeon<P>,
        remains: &[Remains],
        spots: &[[f64; 3]],
        feet: Option<[f64; 3]>,
    ) -> Vec<String> {
        let mut say = Vec::new();
        for r in remains {
            let at = r.place.or_else(|| rest_at(&r.key, spots.len()).map(|i| spots[i]));
            let Some(at) = at else { continue };
            let away = feet.is_none_or(|f| hypot(at[0] - f[0], at[2] - f[2]) > DEEP_LAY_M);
            if !dungeon.laid(&r.key) && !self.here.contains_key(&r.key) {
                if let Some(kept) = dungeon.pile_of(&r.key) {
                    let n = dungeon.count(&kept).unwrap_or(0.0);
                    self.here.insert(r.key.clone(), (kept, n));
                }
            }
            if !dungeon.laid(&r.key) && !self.here.contains_key(&r.key) {
                if !(self.arriving || away) {
                    continue;
                }
                let Some(pile) = dungeon.lay(&r.key, at) else { continue };
                let n = dungeon.count(&pile).unwrap_or(0.0);
                self.here.insert(r.key.clone(), (pile, n));
            }
            if let Some((pile, n)) = self.here.get(&r.key) {
                if !dungeon.laid(&r.key) && (!dungeon.there(at) || dungeon.count(pile).unwrap_or(*n) < *n) {
                    dungeon.mark(&r.key);
                }
            }
            let Some(f) = feet else { continue };
            if self.told_set.contains(&r.key)
                || hypot(at[0] - f[0], at[2] - f[2]) > DEEP_NOTICE_M
                || (at[1] - f[1]).abs() > 3.0
                || !dungeon.there(at)
            {
                continue;
            }
            self.told_set.insert(r.key.clone());
            self.told.push(r.key.clone());
            say.push(match r.town.as_deref().filter(|t| !t.is_empty()) {
                Some(town) => format!("The remains of {}, of {town}.", r.name),
                None => format!("The remains of {}.", r.name),
            });
        }
        if feet.is_some() {
            self.arriving = false;
        }
        say
    }

    /// The remains told this visit.
    pub fn told(&self) -> &[String] {
        &self.told
    }

    pub fn clear(&mut self) {
        *self = DeepRemains::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Dun {
        spent: HashSet<String>,
        piles: HashMap<String, ([f64; 3], f64)>,
    }

    impl DeepDungeon<String> for Dun {
        fn laid(&self, key: &str) -> bool {
            self.spent.contains(key)
        }
        fn mark(&mut self, key: &str) {
            self.spent.insert(key.into());
        }
        fn lay(&mut self, key: &str, feet: [f64; 3]) -> Option<String> {
            self.piles.insert(key.into(), (feet, 3.0));
            Some(key.into())
        }
        fn there(&self, feet: [f64; 3]) -> bool {
            self.piles.values().any(|p| p.0 == feet)
        }
        fn count(&self, pile: &String) -> Option<f64> {
            self.piles.get(pile).map(|p| p.1)
        }
    }

    #[test]
    fn laid_far_told_near_spent_when_taken() {
        let mut d = Dun::default();
        let mut dr = DeepRemains::default();
        let r = |k: &str, at: [f64; 3]| Remains {
            key: k.into(),
            name: "Ann".into(),
            town: Some("Wayrest".into()),
            place: Some(at),
        };
        let near = r("a", [1.0, 0.0, 0.0]);
        // after the way in, one under the player's eyes waits
        dr.frame(&mut d, &[], &[], Some([0.0; 3]));
        assert!(dr.frame(&mut d, std::slice::from_ref(&near), &[], Some([0.0; 3])).is_empty());
        assert!(d.piles.is_empty());
        let far = r("b", [30.0, 0.0, 0.0]);
        dr.frame(&mut d, std::slice::from_ref(&far), &[], Some([0.0; 3]));
        assert!(d.piles.contains_key("b"));
        assert_eq!(
            dr.frame(&mut d, std::slice::from_ref(&far), &[], Some([29.0, 0.0, 0.0])),
            vec!["The remains of Ann, of Wayrest."]
        );
        d.piles.get_mut("b").unwrap().1 = 2.0;
        dr.frame(&mut d, &[far], &[], Some([29.0, 0.0, 0.0]));
        assert!(d.spent.contains("b"));
        assert_eq!(rest_at("x", 0), None);
        let f = |id: &str| Fallen { id: Some(id.into()), inside: true, hand: false };
        assert_eq!(apart_of(Some("c"), &[f("a"), f("b"), f("c")]), DEEP_APART_M);
    }
}
